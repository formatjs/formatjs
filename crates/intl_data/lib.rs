mod lzma1;

#[doc(hidden)]
pub fn decompress_lzma1_up_to(input: &[u8], limit: usize) -> Result<Vec<u8>, String> {
    lzma1::decompress_up_to(input, limit)
}

pub use ciborium::value::Value;
use serde::de::DeserializeOwned;
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    marker::PhantomData,
    sync::{Arc, OnceLock},
};

pub const TAG_DEFLATE: u64 = 40000;
pub const TAG_POOL_REF: u64 = 40001;
pub const TAG_DELETE: u64 = 40002;
pub const TAG_LAZY_MERGE: u64 = 40003;

const DEFLATE_TAG_PREFIX: [u8; 3] = [0xd9, (TAG_DEFLATE >> 8) as u8, (TAG_DEFLATE & 0xff) as u8];
const MAX_POOL_DEPTH: usize = 32;
const MAX_CBOR_DEPTH: usize = 128;

/// Controls how `resolve_filtered` handles each UTF-8 map key encountered while
/// reading compiled CBOR payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAction {
    /// Decode this entire value subtree without further key filtering.
    DecodeAll,
    /// Decode this value and continue applying the filter to its map entries.
    Descend,
    /// Skip this value's raw CBOR bytes and omit the key from the map.
    Skip,
    /// Skip this value's raw CBOR bytes (preserving `TAG_DELETE` markers for
    /// parent-chain merges) and store `Value::Null` so callers can detect key presence.
    KeyOnly,
}

/// ECMA-402 §§9–9.1 require well-formed fallback tags. Strip extensions as a unit.
/// https://tc39.es/ecma402/#sec-internal-slots
pub fn locale_fallback_base(tag: &str) -> Option<&str> {
    tag.as_bytes()
        .windows(3)
        .position(|part| part[0] == b'-' && part[2] == b'-')
        .map(|start| &tag[..start])
}

enum PoolStorage {
    Flat {
        data: &'static [u8],
        offsets: &'static [u32],
    },
    Chunked {
        data: &'static [u8],
        chunk_offsets: &'static [u32],
        entry_meta: &'static [u64],
        locale_base: u32,
        locale_parents: &'static [u32],
    },
}

pub struct Pool {
    storage: PoolStorage,
}
impl Pool {
    pub const fn new(data: &'static [u8], offsets: &'static [u32]) -> Self {
        Self {
            storage: PoolStorage::Flat { data, offsets },
        }
    }
    pub const fn new_chunked(
        data: &'static [u8],
        chunk_offsets: &'static [u32],
        entry_meta: &'static [u64],
    ) -> Self {
        Self {
            storage: PoolStorage::Chunked {
                data,
                chunk_offsets,
                entry_meta,
                locale_base: 0,
                locale_parents: &[],
            },
        }
    }
    pub const fn new_chunked_with_locales(
        data: &'static [u8],
        chunk_offsets: &'static [u32],
        entry_meta: &'static [u64],
        locale_base: u32,
        locale_parents: &'static [u32],
    ) -> Self {
        Self {
            storage: PoolStorage::Chunked {
                data,
                chunk_offsets,
                entry_meta,
                locale_base,
                locale_parents,
            },
        }
    }
    fn locale_parent(&self, entry: u32) -> Option<u32> {
        match self.storage {
            PoolStorage::Chunked {
                locale_base,
                locale_parents,
                ..
            } => {
                let idx = entry.checked_sub(locale_base)? as usize;
                let parent = *locale_parents.get(idx)?;
                (parent != u32::MAX).then_some(parent)
            }
            PoolStorage::Flat { .. } => None,
        }
    }
    fn with_entry_bytes_cached<R>(
        &self,
        index: usize,
        cache: &mut Option<(usize, Vec<u8>)>,
        f: impl FnOnce(&[u8]) -> Result<R, String>,
    ) -> Result<R, String> {
        match self.storage {
            PoolStorage::Flat { data, offsets } => {
                let start = *offsets
                    .get(index)
                    .ok_or_else(|| format!("Invalid compiled pool index {index}"))?
                    as usize;
                let end = *offsets
                    .get(index + 1)
                    .ok_or_else(|| format!("Invalid compiled pool end {index}"))?
                    as usize;
                let slice = data
                    .get(start..end)
                    .ok_or_else(|| format!("Invalid compiled pool slice {start}..{end}"))?;
                f(slice)
            }
            PoolStorage::Chunked {
                data,
                chunk_offsets,
                entry_meta,
                ..
            } => {
                let meta = *entry_meta
                    .get(index)
                    .ok_or_else(|| format!("Invalid compiled pool index {index}"))?;
                let chunk_id = (meta >> 48) as usize;
                let start = ((meta >> 24) & 0xFF_FFFF) as usize;
                let len = (meta & 0xFF_FFFF) as usize;
                let end = start
                    .checked_add(len)
                    .ok_or_else(|| format!("Compiled pool entry overflow {index}"))?;
                if let Some((cached_id, inflated)) = cache.as_ref()
                    && *cached_id == chunk_id
                    && let Some(slice) = inflated.get(start..end)
                {
                    return f(slice);
                }
                let chunk_start = *chunk_offsets
                    .get(chunk_id)
                    .ok_or_else(|| format!("Invalid compiled pool chunk {chunk_id}"))?
                    as usize;
                let chunk_end = *chunk_offsets
                    .get(chunk_id + 1)
                    .ok_or_else(|| format!("Invalid compiled pool chunk end {chunk_id}"))?
                    as usize;
                let chunk = data.get(chunk_start..chunk_end).ok_or_else(|| {
                    format!("Invalid compiled pool chunk slice {chunk_start}..{chunk_end}")
                })?;
                let Some((&flag, payload)) = chunk.split_first() else {
                    return Err(format!("Empty compiled pool chunk {chunk_id}"));
                };
                match flag {
                    0 => {
                        let slice = payload.get(start..end).ok_or_else(|| {
                            format!("Invalid raw pool entry slice {start}..{end}")
                        })?;
                        f(slice)
                    }
                    1 => {
                        let inflated =
                            miniz_oxide::inflate::decompress_to_vec(payload).map_err(|error| {
                                format!("Compiled pool chunk inflate failed: {error}")
                            })?;
                        let slice = inflated.get(start..end).ok_or_else(|| {
                            format!("Invalid inflated pool entry slice {start}..{end}")
                        })?;
                        let result = f(slice);
                        *cache = Some((chunk_id, inflated));
                        result
                    }
                    2 => {
                        let inflated = lzma1::decompress_up_to(payload, end).map_err(|error| {
                            format!("Compiled pool chunk lzma decompress failed: {error}")
                        })?;
                        let slice = inflated.get(start..end).ok_or_else(|| {
                            format!("Invalid inflated pool entry slice {start}..{end}")
                        })?;
                        let result = f(slice);
                        if inflated.len() <= 64 * 1024 {
                            *cache = Some((chunk_id, inflated));
                        }
                        result
                    }
                    _ => Err(format!("Invalid compiled pool chunk flag {flag}")),
                }
            }
        }
    }
    /// If `value` is a `TAG_POOL_REF` or deferred merge layer, decode its direct
    /// CBOR entry without expanding nested pool references inside it.
    pub fn resolve_one(&self, value: &Value) -> Result<Option<Value>, String> {
        let source = PoolSource::static_pool(self);
        match value {
            Value::Tag(TAG_POOL_REF, inner) => {
                let decoded = resolve_pool_entry(inner, Some(&source))?;
                resolve_one_shallow(decoded, Some(&source), 1).map(Some)
            }
            Value::Tag(TAG_LAZY_MERGE, _) => {
                resolve_one_shallow(value.clone(), Some(&source), 0).map(Some)
            }
            _ => Ok(None),
        }
    }
    /// Like `resolve_one`, but applies `filter` (rooted at `path`) when decoding
    /// any referenced pool entry.
    pub fn resolve_one_filtered(
        &self,
        value: &Value,
        path: &[&str],
        filter: &mut dyn FnMut(&[&str]) -> KeyAction,
    ) -> Result<Option<Value>, String> {
        let source = PoolSource::static_pool(self);
        let mut owned_path: Vec<String> = path.iter().map(|s| (*s).to_owned()).collect();
        match value {
            Value::Tag(TAG_POOL_REF, inner) => {
                let decoded =
                    resolve_pool_entry_filtered(inner, Some(&source), &mut owned_path, filter)?;
                resolve_one_shallow_filtered(decoded, Some(&source), 1, &mut owned_path, filter)
                    .map(Some)
            }
            Value::Tag(TAG_LAZY_MERGE, _) => resolve_one_shallow_filtered(
                value.clone(),
                Some(&source),
                0,
                &mut owned_path,
                filter,
            )
            .map(Some),
            _ => Ok(None),
        }
    }
}

enum PoolSource<'a> {
    Static {
        pool: &'a Pool,
        cache: RefCell<Option<(usize, Vec<u8>)>>,
    },
    Slices(&'a [&'a [u8]]),
}
impl<'a> PoolSource<'a> {
    fn static_pool(pool: &'a Pool) -> Self {
        Self::Static {
            pool,
            cache: RefCell::new(None),
        }
    }
    fn with_entry_bytes<R>(
        &self,
        index: usize,
        f: impl FnOnce(&[u8]) -> Result<R, String>,
    ) -> Result<R, String> {
        match self {
            Self::Static { pool, cache } => {
                let mut guard = cache.borrow_mut();
                pool.with_entry_bytes_cached(index, &mut guard, f)
            }
            Self::Slices(entries) => {
                let slice = entries
                    .get(index)
                    .copied()
                    .ok_or_else(|| format!("Invalid compiled pool index {index}"))?;
                f(slice)
            }
        }
    }
}

#[derive(Clone, Copy)]
enum CompiledSource {
    Slice(&'static [u8]),
    PoolEntry(u32),
}

fn resolve_pool_locale(
    pool: &'static Pool,
    entry: u32,
    depth: usize,
    cache: &mut Option<(usize, Vec<u8>)>,
) -> Result<Value, String> {
    if depth > MAX_POOL_DEPTH {
        return Err("Compiled locale parent chain too deep".into());
    }
    let patch = pool.with_entry_bytes_cached(entry as usize, cache, decode_value)?;
    match pool.locale_parent(entry) {
        Some(parent) => {
            let mut base = resolve_pool_locale(pool, parent, depth + 1, cache)?;
            merge_value(&mut base, patch);
            Ok(base)
        }
        None => Ok(patch),
    }
}

fn resolve_pool_locale_filtered(
    pool: &'static Pool,
    entry: u32,
    depth: usize,
    path: &mut Vec<String>,
    filter: &mut dyn FnMut(&[&str]) -> KeyAction,
    cache: &mut Option<(usize, Vec<u8>)>,
) -> Result<Value, String> {
    if depth > MAX_POOL_DEPTH {
        return Err("Compiled locale parent chain too deep".into());
    }
    let patch = pool.with_entry_bytes_cached(entry as usize, cache, |bytes| {
        decode_filtered_value(bytes, path, filter)
    })?;
    match pool.locale_parent(entry) {
        Some(parent) => {
            let mut base =
                resolve_pool_locale_filtered(pool, parent, depth + 1, path, filter, cache)?;
            merge_value(&mut base, patch);
            Ok(base)
        }
        None => Ok(patch),
    }
}

pub struct Compiled<T: 'static> {
    source: CompiledSource,
    parent: Option<&'static Compiled<T>>,
    pool: Option<&'static Pool>,
    marker: PhantomData<fn() -> T>,
}
impl<T: DeserializeOwned + 'static> Compiled<T> {
    pub const fn new(bytes: &'static [u8]) -> Self {
        Self {
            source: CompiledSource::Slice(bytes),
            parent: None,
            pool: None,
            marker: PhantomData,
        }
    }
    pub const fn with_context(
        bytes: &'static [u8],
        parent: Option<&'static Self>,
        pool: Option<&'static Pool>,
    ) -> Self {
        Self {
            source: CompiledSource::Slice(bytes),
            parent,
            pool,
            marker: PhantomData,
        }
    }
    pub const fn from_pool(entry: u32, pool: &'static Pool) -> Self {
        Self {
            source: CompiledSource::PoolEntry(entry),
            parent: None,
            pool: Some(pool),
            marker: PhantomData,
        }
    }
    pub const fn pool(&self) -> Option<&'static Pool> {
        self.pool
    }
    fn resolve_raw(&self) -> Result<Value, String> {
        match self.source {
            CompiledSource::Slice(bytes) => {
                let patch = decode_value(bytes)?;
                match self.parent {
                    Some(parent) => {
                        let mut base = parent.resolve_raw()?;
                        merge_value(&mut base, patch);
                        Ok(base)
                    }
                    None => Ok(patch),
                }
            }
            CompiledSource::PoolEntry(entry) => {
                let pool = self
                    .pool
                    .ok_or_else(|| "Missing pool for compiled locale entry".to_owned())?;
                let mut cache = None;
                resolve_pool_locale(pool, entry, 0, &mut cache)
            }
        }
    }
    /// Resolve the parent chain into a CBOR `Value` without expanding pool references
    /// in untouched subtrees. Callers can split out large optional sections and expand
    /// them lazily with `expand_and_deserialize`.
    pub fn resolve_unexpanded(&self) -> Result<Value, String> {
        self.resolve_raw()
    }
    /// Resolve the parent chain into a CBOR `Value`, skipping or recording key-only
    /// entries at the raw CBOR byte level according to `filter`.
    pub fn resolve_filtered(
        &self,
        filter: &mut dyn FnMut(&[&str]) -> KeyAction,
    ) -> Result<Value, String> {
        let mut path = Vec::new();
        self.resolve_raw_filtered(&mut path, filter)
    }
    fn resolve_raw_filtered(
        &self,
        path: &mut Vec<String>,
        filter: &mut dyn FnMut(&[&str]) -> KeyAction,
    ) -> Result<Value, String> {
        match self.source {
            CompiledSource::Slice(bytes) => {
                let patch = decode_filtered_value(bytes, path, filter)?;
                match self.parent {
                    Some(parent) => {
                        let mut base = parent.resolve_raw_filtered(path, filter)?;
                        merge_value(&mut base, patch);
                        Ok(base)
                    }
                    None => Ok(patch),
                }
            }
            CompiledSource::PoolEntry(entry) => {
                let pool = self
                    .pool
                    .ok_or_else(|| "Missing pool for compiled locale entry".to_owned())?;
                let mut cache = None;
                resolve_pool_locale_filtered(pool, entry, 0, path, filter, &mut cache)
            }
        }
    }
    pub fn decode_owned(&self) -> Result<T, String> {
        let value = self.resolve_unexpanded()?;
        expand_and_deserialize(value, self.pool)
    }
    pub fn get(&self) -> Result<Arc<T>, String> {
        self.decode_owned().map(Arc::new)
    }
}

pub fn expand_and_deserialize<T: DeserializeOwned>(
    mut value: Value,
    pool: Option<&'static Pool>,
) -> Result<T, String> {
    if let Some(pool) = pool {
        let source = PoolSource::static_pool(pool);
        expand_pool(&mut value, Some(&source), 0)?;
    }
    value.deserialized().map_err(|error| error.to_string())
}

pub fn expand_pool_value(value: &mut Value, pool: Option<&'static Pool>) -> Result<(), String> {
    if let Some(pool) = pool {
        let source = PoolSource::static_pool(pool);
        expand_pool(value, Some(&source), 0)?;
    }
    Ok(())
}

pub fn expand_pool_value_filtered(
    value: &mut Value,
    pool: Option<&'static Pool>,
    path: &[&str],
    filter: &mut dyn FnMut(&[&str]) -> KeyAction,
) -> Result<(), String> {
    if let Some(pool) = pool {
        let source = PoolSource::static_pool(pool);
        let mut owned_path: Vec<String> = path.iter().map(|s| (*s).to_owned()).collect();
        expand_pool_filtered(value, Some(&source), 0, &mut owned_path, filter)?;
    }
    Ok(())
}

pub struct Lazy<T: 'static> {
    data: &'static Compiled<T>,
    value: OnceLock<Result<Arc<T>, String>>,
}
pub enum Data<T: 'static> {
    Owned(Arc<T>),
    Compiled(Arc<Lazy<T>>),
}
impl<T> Clone for Data<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Owned(value) => Self::Owned(value.clone()),
            Self::Compiled(value) => Self::Compiled(value.clone()),
        }
    }
}
impl<T: DeserializeOwned> Data<T> {
    pub fn compiled(data: &'static Compiled<T>) -> Self {
        Self::Compiled(Arc::new(Lazy {
            data,
            value: OnceLock::new(),
        }))
    }
    pub fn get(&self) -> Result<Arc<T>, String> {
        match self {
            Self::Owned(value) => Ok(value.clone()),
            Self::Compiled(value) => value.value.get_or_init(|| value.data.get()).clone(),
        }
    }
}

/// Refresh inferred locale entries still using the reloaded pack.
/// Shared payloads already held by existing formatters remain valid.
pub fn refresh_locale_data<T>(
    locales: &mut BTreeMap<String, Data<T>>,
    locale: &str,
    replacement: &Data<T>,
) {
    let Some(previous) = locales.get(locale).cloned() else {
        return;
    };
    for data in locales.values_mut() {
        let same_source = match (&previous, &*data) {
            (Data::Owned(left), Data::Owned(right)) => Arc::ptr_eq(left, right),
            (Data::Compiled(left), Data::Compiled(right)) => Arc::ptr_eq(left, right),
            _ => false,
        };
        if same_source {
            *data = replacement.clone();
        }
    }
}

fn read_exact_cbor<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    let mut input = bytes;
    let value = ciborium::de::from_reader(&mut input).map_err(|error| error.to_string())?;
    if !input.is_empty() {
        return Err("Trailing compiled locale data".into());
    }
    Ok(value)
}

fn cbor_byte_slice(bytes: &[u8]) -> Option<&[u8]> {
    let (&head, rest) = bytes.split_first()?;
    if head >> 5 != 2 {
        return None;
    }
    let (len, payload) = match head & 0x1f {
        n @ 0..=23 => (usize::from(n), rest),
        24 => {
            let (&n, tail) = rest.split_first()?;
            (usize::from(n), tail)
        }
        25 => {
            let (n, tail) = rest.split_at_checked(2)?;
            (usize::from(u16::from_be_bytes([n[0], n[1]])), tail)
        }
        26 => {
            let (n, tail) = rest.split_at_checked(4)?;
            (
                usize::try_from(u32::from_be_bytes([n[0], n[1], n[2], n[3]])).ok()?,
                tail,
            )
        }
        27 => {
            let (n, tail) = rest.split_at_checked(8)?;
            (
                usize::try_from(u64::from_be_bytes([
                    n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7],
                ]))
                .ok()?,
                tail,
            )
        }
        _ => return None,
    };
    (payload.len() == len).then_some(payload)
}

fn inflate_tagged(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if let Some(rest) = bytes.strip_prefix(&DEFLATE_TAG_PREFIX)
        && let Some(compressed) = cbor_byte_slice(rest)
    {
        return miniz_oxide::inflate::decompress_to_vec(compressed)
            .map_err(|error| format!("Compiled locale inflate failed: {error}"));
    }
    let value: Value = read_exact_cbor(bytes)?;
    match value {
        Value::Tag(TAG_DEFLATE, inner) => match *inner {
            Value::Bytes(compressed) => miniz_oxide::inflate::decompress_to_vec(&compressed)
                .map_err(|error| format!("Compiled locale inflate failed: {error}")),
            _ => Err("Invalid deflate payload in compiled locale data".into()),
        },
        _ => Err("Invalid deflate tag in compiled locale data".into()),
    }
}

fn decode_value(bytes: &[u8]) -> Result<Value, String> {
    if bytes.starts_with(&DEFLATE_TAG_PREFIX) {
        let inflated = inflate_tagged(bytes)?;
        read_exact_cbor(&inflated)
    } else {
        read_exact_cbor(bytes)
    }
}

fn resolve_pool_entry(inner: &Value, pool: Option<&PoolSource<'_>>) -> Result<Value, String> {
    let Value::Integer(raw) = inner else {
        return Err("Invalid compiled pool reference".into());
    };
    let index = usize::try_from(i128::from(*raw))
        .map_err(|_| "Compiled pool reference out of range".to_owned())?;
    let pool = pool.ok_or_else(|| "Missing compiled locale pool".to_owned())?;
    pool.with_entry_bytes(index, decode_value)
}

fn is_deferred(value: &Value) -> bool {
    matches!(value, Value::Tag(TAG_POOL_REF | TAG_LAZY_MERGE, _))
}

fn append_lazy_layer(layers: &mut Vec<Value>, patch: Value) {
    match patch {
        Value::Tag(TAG_LAZY_MERGE, patch_inner) => match *patch_inner {
            Value::Array(patch_layers) => layers.extend(patch_layers),
            other => layers.push(Value::Tag(TAG_LAZY_MERGE, Box::new(other))),
        },
        other => layers.push(other),
    }
}

fn push_lazy_merge(base: &mut Value, patch: Value) {
    if let Value::Tag(TAG_LAZY_MERGE, inner) = base
        && let Value::Array(layers) = inner.as_mut()
    {
        append_lazy_layer(layers, patch);
        return;
    }
    let prev = std::mem::replace(base, Value::Null);
    let mut layers = vec![prev];
    append_lazy_layer(&mut layers, patch);
    *base = Value::Tag(TAG_LAZY_MERGE, Box::new(Value::Array(layers)));
}

fn resolve_one_shallow(
    value: Value,
    pool: Option<&PoolSource<'_>>,
    depth: usize,
) -> Result<Value, String> {
    if depth > MAX_POOL_DEPTH {
        return Err("Compiled locale pool nesting limit exceeded".into());
    }
    match value {
        Value::Tag(TAG_POOL_REF, inner) => {
            let decoded = resolve_pool_entry(&inner, pool)?;
            resolve_one_shallow(decoded, pool, depth + 1)
        }
        Value::Tag(TAG_LAZY_MERGE, inner) => {
            let Value::Array(layers) = *inner else {
                return Err("Invalid lazy merge payload".into());
            };
            let mut iter = layers.into_iter();
            let Some(first) = iter.next() else {
                return Err("Empty lazy merge payload".into());
            };
            let mut acc = resolve_one_shallow(first, pool, depth + 1)?;
            for layer in iter {
                let resolved_layer = resolve_one_shallow(layer, pool, depth + 1)?;
                merge_value(&mut acc, resolved_layer);
            }
            Ok(acc)
        }
        other => Ok(other),
    }
}

fn merge_value(base: &mut Value, patch: Value) {
    if is_deferred(&patch) {
        if matches!(base, Value::Map(_)) || is_deferred(base) {
            push_lazy_merge(base, patch);
        } else {
            *base = patch;
        }
        return;
    }
    let Value::Map(patch_entries) = patch else {
        *base = patch;
        return;
    };
    if is_deferred(base) {
        push_lazy_merge(base, Value::Map(patch_entries));
        return;
    }
    let Value::Map(base_entries) = base else {
        *base = Value::Map(patch_entries);
        return;
    };
    let mut text_index: Option<HashMap<String, usize>> =
        if base_entries.len() > 16 && patch_entries.len() > 4 {
            let mut map = HashMap::with_capacity(base_entries.len());
            for (idx, (k, _)) in base_entries.iter().enumerate() {
                if let Value::Text(s) = k {
                    map.insert(s.clone(), idx);
                }
            }
            Some(map)
        } else {
            None
        };
    let mut deleted_mask: Option<Vec<bool>> = None;
    for (key, val) in patch_entries {
        let pos = match (&text_index, &key) {
            (Some(map), Value::Text(s)) => map.get(s).copied(),
            _ => base_entries.iter().position(|(k, _)| *k == key),
        };
        if matches!(val, Value::Tag(TAG_DELETE, _)) {
            if let Some(idx) = pos {
                let mask = deleted_mask.get_or_insert_with(|| vec![false; base_entries.len()]);
                if idx < mask.len() {
                    mask[idx] = true;
                }
            }
        } else if let Some(idx) = pos {
            if let Some(mask) = &mut deleted_mask
                && idx < mask.len()
            {
                mask[idx] = false;
            }
            merge_value(&mut base_entries[idx].1, val);
        } else {
            let new_idx = base_entries.len();
            if let (Some(map), Value::Text(s)) = (&mut text_index, &key) {
                map.insert(s.clone(), new_idx);
            }
            base_entries.push((key, val));
            if let Some(mask) = &mut deleted_mask {
                mask.push(false);
            }
        }
    }
    if let Some(mask) = deleted_mask {
        let mut idx = 0usize;
        base_entries.retain(|_| {
            let keep = !mask.get(idx).copied().unwrap_or(false);
            idx += 1;
            keep
        });
    }
}

fn expand_pool(
    value: &mut Value,
    pool: Option<&PoolSource<'_>>,
    depth: usize,
) -> Result<(), String> {
    if depth > MAX_POOL_DEPTH {
        return Err("Compiled locale pool nesting limit exceeded".into());
    }
    match value {
        Value::Tag(TAG_POOL_REF | TAG_LAZY_MERGE, _) => {
            let taken = std::mem::replace(value, Value::Null);
            let mut expanded = resolve_one_shallow(taken, pool, depth)?;
            expand_pool(&mut expanded, pool, depth + 1)?;
            *value = expanded;
        }
        Value::Map(entries) => {
            for (_, v) in entries {
                expand_pool(v, pool, depth)?;
            }
        }
        Value::Array(items) => {
            for item in items {
                expand_pool(item, pool, depth)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Resolve a chain of parent-to-child encoded locale patches against a slice pool.
/// Used by build-time validation to verify lossless round-trip decoding.
pub fn resolve_chain(chain: &[&[u8]], pool_entries: &[&[u8]]) -> Result<Value, String> {
    let pool = (!pool_entries.is_empty()).then_some(PoolSource::Slices(pool_entries));
    let Some((first, rest)) = chain.split_first() else {
        return Err("Empty compiled locale chain".into());
    };
    let mut base = decode_value(first)?;
    for patch_bytes in rest {
        let patch = decode_value(patch_bytes)?;
        merge_value(&mut base, patch);
    }
    expand_pool(&mut base, pool.as_ref(), 0)?;
    Ok(base)
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    if bytes.starts_with(&DEFLATE_TAG_PREFIX) {
        let inflated = inflate_tagged(bytes)?;
        read_exact_cbor(&inflated)
    } else {
        read_exact_cbor(bytes)
    }
}

fn read_cbor_head(bytes: &[u8], pos: &mut usize) -> Result<(u8, Option<u64>), String> {
    let &first = bytes
        .get(*pos)
        .ok_or_else(|| "Unexpected EOF in CBOR header".to_owned())?;
    *pos += 1;
    let major = first >> 5;
    let ai = first & 0x1f;
    let val = match ai {
        0..=23 => Some(u64::from(ai)),
        24 => {
            let &b = bytes
                .get(*pos)
                .ok_or_else(|| "Unexpected EOF in CBOR u8".to_owned())?;
            *pos += 1;
            Some(u64::from(b))
        }
        25 => {
            let slice = bytes
                .get(*pos..*pos + 2)
                .ok_or_else(|| "Unexpected EOF in CBOR u16".to_owned())?;
            *pos += 2;
            Some(u64::from(u16::from_be_bytes([slice[0], slice[1]])))
        }
        26 => {
            let slice = bytes
                .get(*pos..*pos + 4)
                .ok_or_else(|| "Unexpected EOF in CBOR u32".to_owned())?;
            *pos += 4;
            Some(u64::from(u32::from_be_bytes([
                slice[0], slice[1], slice[2], slice[3],
            ])))
        }
        27 => {
            let slice = bytes
                .get(*pos..*pos + 8)
                .ok_or_else(|| "Unexpected EOF in CBOR u64".to_owned())?;
            *pos += 8;
            Some(u64::from_be_bytes([
                slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
            ]))
        }
        31 => None,
        _ => return Err("Invalid CBOR additional info".into()),
    };
    Ok((major, val))
}

fn skip_cbor_item(bytes: &[u8], pos: &mut usize, depth: usize) -> Result<(), String> {
    if depth > MAX_CBOR_DEPTH {
        return Err("CBOR nesting limit exceeded".into());
    }
    let (major, arg) = read_cbor_head(bytes, pos)?;
    match major {
        0 | 1 | 7 => Ok(()),
        2 | 3 => match arg {
            Some(len) => {
                let len = usize::try_from(len).map_err(|_| "CBOR length overflow".to_owned())?;
                let end = pos
                    .checked_add(len)
                    .ok_or_else(|| "CBOR length overflow".to_owned())?;
                if end > bytes.len() {
                    return Err("Unexpected EOF in CBOR string".into());
                }
                *pos = end;
                Ok(())
            }
            None => {
                while bytes.get(*pos) != Some(&0xff) {
                    skip_cbor_item(bytes, pos, depth + 1)?;
                }
                *pos += 1;
                Ok(())
            }
        },
        4 => match arg {
            Some(len) => {
                for _ in 0..len {
                    skip_cbor_item(bytes, pos, depth + 1)?;
                }
                Ok(())
            }
            None => {
                while bytes.get(*pos) != Some(&0xff) {
                    skip_cbor_item(bytes, pos, depth + 1)?;
                }
                *pos += 1;
                Ok(())
            }
        },
        5 => match arg {
            Some(len) => {
                for _ in 0..len {
                    skip_cbor_item(bytes, pos, depth + 1)?;
                    skip_cbor_item(bytes, pos, depth + 1)?;
                }
                Ok(())
            }
            None => {
                while bytes.get(*pos) != Some(&0xff) {
                    skip_cbor_item(bytes, pos, depth + 1)?;
                    skip_cbor_item(bytes, pos, depth + 1)?;
                }
                *pos += 1;
                Ok(())
            }
        },
        6 => skip_cbor_item(bytes, pos, depth + 1),
        _ => Err("Invalid CBOR major type".into()),
    }
}

fn is_delete_tag_at(bytes: &[u8], pos: usize) -> bool {
    let mut probe = pos;
    matches!(read_cbor_head(bytes, &mut probe), Ok((6, Some(TAG_DELETE))))
}

fn decode_cbor_item(bytes: &[u8], pos: &mut usize) -> Result<Value, String> {
    let mut slice = bytes
        .get(*pos..)
        .ok_or_else(|| "Unexpected EOF in CBOR item".to_owned())?;
    let start_len = slice.len();
    let value: Value = ciborium::de::from_reader(&mut slice).map_err(|error| error.to_string())?;
    *pos += start_len - slice.len();
    Ok(value)
}

fn try_read_cbor_text<'a>(bytes: &'a [u8], pos: &mut usize) -> Result<Option<&'a str>, String> {
    let saved = *pos;
    let (major, arg) = read_cbor_head(bytes, pos)?;
    if major != 3 {
        *pos = saved;
        return Ok(None);
    }
    let Some(len) = arg else {
        *pos = saved;
        return Ok(None);
    };
    let len = usize::try_from(len).map_err(|_| "CBOR text length overflow".to_owned())?;
    let end = pos
        .checked_add(len)
        .ok_or_else(|| "CBOR text length overflow".to_owned())?;
    let slice = bytes
        .get(*pos..end)
        .ok_or_else(|| "Unexpected EOF in CBOR text".to_owned())?;
    let text = std::str::from_utf8(slice).map_err(|error| error.to_string())?;
    *pos = end;
    Ok(Some(text))
}

fn decode_filtered_at<'a>(
    bytes: &'a [u8],
    pos: &mut usize,
    path: &mut Vec<&'a str>,
    filter: &mut dyn FnMut(&[&str]) -> KeyAction,
    depth: usize,
) -> Result<Value, String> {
    if depth > MAX_CBOR_DEPTH {
        return Err("CBOR nesting limit exceeded".into());
    }
    let &first = bytes
        .get(*pos)
        .ok_or_else(|| "Unexpected EOF in CBOR value".to_owned())?;
    if first >> 5 == 6 {
        let saved = *pos;
        if let Ok((6, Some(TAG_LAZY_MERGE))) = read_cbor_head(bytes, pos) {
            let (arr_major, arr_len) = read_cbor_head(bytes, pos)?;
            if arr_major != 4 {
                return Err("Invalid lazy merge payload".into());
            }
            let mut layers = Vec::new();
            match arr_len {
                Some(count) => {
                    for _ in 0..count {
                        layers.push(decode_filtered_at(bytes, pos, path, filter, depth + 1)?);
                    }
                }
                None => {
                    while bytes.get(*pos) != Some(&0xff) {
                        layers.push(decode_filtered_at(bytes, pos, path, filter, depth + 1)?);
                    }
                    *pos += 1;
                }
            }
            return Ok(Value::Tag(TAG_LAZY_MERGE, Box::new(Value::Array(layers))));
        }
        *pos = saved;
        return decode_cbor_item(bytes, pos);
    }
    if first >> 5 != 5 {
        return decode_cbor_item(bytes, pos);
    }
    let (_, len) = read_cbor_head(bytes, pos)?;
    let mut entries = Vec::new();
    let decode_entry = |bytes: &'a [u8],
                        pos: &mut usize,
                        path: &mut Vec<&'a str>,
                        filter: &mut dyn FnMut(&[&str]) -> KeyAction,
                        entries: &mut Vec<(Value, Value)>|
     -> Result<(), String> {
        if let Some(key) = try_read_cbor_text(bytes, pos)? {
            path.push(key);
            let action = filter(path);
            let result = match action {
                KeyAction::Skip => {
                    skip_cbor_item(bytes, pos, depth + 1)?;
                    Ok(())
                }
                KeyAction::KeyOnly => {
                    let val = if is_delete_tag_at(bytes, *pos) {
                        decode_cbor_item(bytes, pos)?
                    } else {
                        skip_cbor_item(bytes, pos, depth + 1)?;
                        Value::Null
                    };
                    entries.push((Value::Text(key.to_owned()), val));
                    Ok(())
                }
                KeyAction::DecodeAll => {
                    let val = decode_cbor_item(bytes, pos)?;
                    entries.push((Value::Text(key.to_owned()), val));
                    Ok(())
                }
                KeyAction::Descend => {
                    let val = decode_filtered_at(bytes, pos, path, filter, depth + 1)?;
                    entries.push((Value::Text(key.to_owned()), val));
                    Ok(())
                }
            };
            path.pop();
            result
        } else {
            let key = decode_cbor_item(bytes, pos)?;
            let val = decode_cbor_item(bytes, pos)?;
            entries.push((key, val));
            Ok(())
        }
    };
    match len {
        Some(count) => {
            for _ in 0..count {
                decode_entry(bytes, pos, path, filter, &mut entries)?;
            }
        }
        None => {
            while bytes.get(*pos) != Some(&0xff) {
                decode_entry(bytes, pos, path, filter, &mut entries)?;
            }
            *pos += 1;
        }
    }
    Ok(Value::Map(entries))
}

fn decode_filtered_bytes(
    bytes: &[u8],
    prefix: &[String],
    filter: &mut dyn FnMut(&[&str]) -> KeyAction,
) -> Result<Value, String> {
    let mut pos = 0;
    let mut path: Vec<&str> = prefix.iter().map(String::as_str).collect();
    let value = decode_filtered_at(bytes, &mut pos, &mut path, filter, 0)?;
    if pos != bytes.len() {
        return Err("Trailing compiled locale data".into());
    }
    Ok(value)
}

fn decode_filtered_value(
    bytes: &[u8],
    prefix: &[String],
    filter: &mut dyn FnMut(&[&str]) -> KeyAction,
) -> Result<Value, String> {
    if bytes.starts_with(&DEFLATE_TAG_PREFIX) {
        let inflated = inflate_tagged(bytes)?;
        decode_filtered_bytes(&inflated, prefix, filter)
    } else {
        decode_filtered_bytes(bytes, prefix, filter)
    }
}

fn resolve_pool_entry_filtered(
    inner: &Value,
    pool: Option<&PoolSource<'_>>,
    prefix: &[String],
    filter: &mut dyn FnMut(&[&str]) -> KeyAction,
) -> Result<Value, String> {
    let Value::Integer(raw) = inner else {
        return Err("Invalid compiled pool reference".into());
    };
    let index = usize::try_from(i128::from(*raw))
        .map_err(|_| "Compiled pool reference out of range".to_owned())?;
    let pool = pool.ok_or_else(|| "Missing compiled locale pool".to_owned())?;
    pool.with_entry_bytes(index, |bytes| decode_filtered_value(bytes, prefix, filter))
}

fn resolve_one_shallow_filtered(
    value: Value,
    pool: Option<&PoolSource<'_>>,
    depth: usize,
    prefix: &mut Vec<String>,
    filter: &mut dyn FnMut(&[&str]) -> KeyAction,
) -> Result<Value, String> {
    if depth > MAX_POOL_DEPTH {
        return Err("Compiled locale pool nesting limit exceeded".into());
    }
    match value {
        Value::Tag(TAG_POOL_REF, inner) => {
            let decoded = resolve_pool_entry_filtered(&inner, pool, prefix, filter)?;
            resolve_one_shallow_filtered(decoded, pool, depth + 1, prefix, filter)
        }
        Value::Tag(TAG_LAZY_MERGE, inner) => {
            let Value::Array(layers) = *inner else {
                return Err("Invalid lazy merge payload".into());
            };
            let mut iter = layers.into_iter();
            let Some(first) = iter.next() else {
                return Err("Empty lazy merge payload".into());
            };
            let mut acc = resolve_one_shallow_filtered(first, pool, depth + 1, prefix, filter)?;
            for layer in iter {
                let resolved_layer =
                    resolve_one_shallow_filtered(layer, pool, depth + 1, prefix, filter)?;
                merge_value(&mut acc, resolved_layer);
            }
            Ok(acc)
        }
        other => Ok(other),
    }
}

fn expand_pool_filtered(
    value: &mut Value,
    pool: Option<&PoolSource<'_>>,
    depth: usize,
    path: &mut Vec<String>,
    filter: &mut dyn FnMut(&[&str]) -> KeyAction,
) -> Result<(), String> {
    if depth > MAX_POOL_DEPTH {
        return Err("Compiled locale pool nesting limit exceeded".into());
    }
    match value {
        Value::Tag(TAG_POOL_REF | TAG_LAZY_MERGE, _) => {
            let taken = std::mem::replace(value, Value::Null);
            let mut expanded = resolve_one_shallow_filtered(taken, pool, depth, path, filter)?;
            expand_pool_filtered(&mut expanded, pool, depth + 1, path, filter)?;
            *value = expanded;
        }
        Value::Map(entries) => {
            for (k, v) in entries {
                if let Value::Text(key) = k {
                    path.push(key.clone());
                    let refs: Vec<&str> = path.iter().map(String::as_str).collect();
                    match filter(&refs) {
                        KeyAction::Descend => {
                            expand_pool_filtered(v, pool, depth, path, filter)?;
                        }
                        KeyAction::DecodeAll => {
                            expand_pool(v, pool, depth)?;
                        }
                        KeyAction::Skip | KeyAction::KeyOnly => {}
                    }
                    path.pop();
                } else {
                    expand_pool(v, pool, depth)?;
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                expand_pool(item, pool, depth)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Compact, immutable sorted string-to-string map backed by a single UTF-8 buffer
/// and a packed `u32` offset table. Avoids `BTreeMap` 544-byte leaf nodes and
/// per-entry `String` heap allocations in read-only CLDR locale tables.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactStrMap {
    data: Box<str>,
    offsets: Box<[u32]>,
}

impl CompactStrMap {
    pub fn len(&self) -> usize {
        self.offsets.len() / 2
    }

    pub fn is_empty(&self) -> bool {
        self.offsets.is_empty()
    }

    #[inline]
    fn key_at(&self, index: usize) -> &str {
        let start = self.offsets[2 * index] as usize;
        let end = self.offsets[2 * index + 1] as usize;
        &self.data[start..end]
    }

    #[inline]
    fn value_at(&self, index: usize) -> &str {
        let start = self.offsets[2 * index + 1] as usize;
        let end = self.offsets[2 * index + 2] as usize;
        &self.data[start..end]
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        let len = self.len();
        if len == 0 {
            return None;
        }
        if len <= 8 {
            for i in 0..len {
                if self.key_at(i) == key {
                    return Some(self.value_at(i));
                }
            }
            return None;
        }
        let mut lo = 0;
        let mut hi = len;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match self.key_at(mid).cmp(key) {
                std::cmp::Ordering::Equal => return Some(self.value_at(mid)),
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
            }
        }
        None
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        (0..self.len()).map(|i| (self.key_at(i), self.value_at(i)))
    }

    pub fn range_from(&self, start: &str) -> impl Iterator<Item = (&str, &str)> {
        let len = self.len();
        let mut lo = 0;
        let mut hi = len;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.key_at(mid) < start {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        (lo..len).map(|i| (self.key_at(i), self.value_at(i)))
    }

    pub fn values(&self) -> impl Iterator<Item = &str> {
        (0..self.len()).map(|i| self.value_at(i))
    }

    fn from_sorted_entries(entries: Vec<(String, String)>) -> Result<Self, &'static str> {
        if entries.is_empty() {
            return Ok(Self::default());
        }
        let total_bytes: usize = entries.iter().map(|(k, v)| k.len() + v.len()).sum();
        if total_bytes > u32::MAX as usize {
            return Err("CompactStrMap exceeds 4 GiB");
        }
        let mut data = String::with_capacity(total_bytes);
        let mut offsets = Vec::with_capacity(entries.len() * 2 + 1);
        offsets.push(0);
        for (k, v) in entries {
            data.push_str(&k);
            offsets.push(data.len() as u32);
            data.push_str(&v);
            offsets.push(data.len() as u32);
        }
        Ok(Self {
            data: data.into_boxed_str(),
            offsets: offsets.into_boxed_slice(),
        })
    }
}

impl<'de> serde::Deserialize<'de> for CompactStrMap {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = CompactStrMap;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a string map")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Self::Value, A::Error> {
                let mut entries: Vec<(String, String)> =
                    Vec::with_capacity(map.size_hint().unwrap_or(0));
                while let Some((k, v)) = map.next_entry::<String, String>()? {
                    if entries
                        .last()
                        .is_none_or(|(last, _)| last.as_str() < k.as_str())
                    {
                        entries.push((k, v));
                    } else {
                        match entries.binary_search_by(|(existing, _)| existing.cmp(&k)) {
                            Ok(idx) => entries[idx].1 = v,
                            Err(idx) => entries.insert(idx, (k, v)),
                        }
                    }
                }
                CompactStrMap::from_sorted_entries(entries).map_err(serde::de::Error::custom)
            }
        }
        deserializer.deserialize_map(Visitor)
    }
}

/// Compact, immutable sorted string-keyed map backed by a single boxed slice.
/// Avoids `BTreeMap` 11-slot leaf-node over-allocation and B-tree rebalancing codegen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactMap<V> {
    entries: Box<[(Box<str>, V)]>,
}

impl<V> Default for CompactMap<V> {
    fn default() -> Self {
        Self {
            entries: Box::new([]),
        }
    }
}

impl<V> CompactMap<V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, key: &str) -> Option<&V> {
        let len = self.entries.len();
        if len <= 8 {
            for (k, v) in &self.entries {
                if k.as_ref() == key {
                    return Some(v);
                }
            }
            return None;
        }
        self.entries
            .binary_search_by(|(k, _)| k.as_ref().cmp(key))
            .ok()
            .map(|idx| &self.entries[idx].1)
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn last_key_value(&self) -> Option<(&str, &V)> {
        self.entries.last().map(|(k, v)| (k.as_ref(), v))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        self.entries.iter().map(|(k, v)| (k.as_ref(), v))
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.entries.iter().map(|(_, v)| v)
    }
}

impl<V> std::ops::Index<&str> for CompactMap<V> {
    type Output = V;

    fn index(&self, key: &str) -> &Self::Output {
        self.get(key).expect("no entry found for key")
    }
}

impl<'de, V: serde::Deserialize<'de>> serde::Deserialize<'de> for CompactMap<V> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor<V>(PhantomData<V>);
        impl<'de, V: serde::Deserialize<'de>> serde::de::Visitor<'de> for Visitor<V> {
            type Value = CompactMap<V>;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a map")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Self::Value, A::Error> {
                let mut entries: Vec<(Box<str>, V)> =
                    Vec::with_capacity(map.size_hint().unwrap_or(0));
                while let Some((k, v)) = map.next_entry::<String, V>()? {
                    if entries
                        .last()
                        .is_none_or(|(last, _)| last.as_ref() < k.as_str())
                    {
                        entries.push((k.into_boxed_str(), v));
                    } else {
                        match entries
                            .binary_search_by(|(existing, _)| existing.as_ref().cmp(k.as_str()))
                        {
                            Ok(idx) => entries[idx].1 = v,
                            Err(idx) => entries.insert(idx, (k.into_boxed_str(), v)),
                        }
                    }
                }
                Ok(CompactMap {
                    entries: entries.into_boxed_slice(),
                })
            }
        }
        deserializer.deserialize_map(Visitor(PhantomData))
    }
}
