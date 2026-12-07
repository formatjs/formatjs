pub use ciborium::value::Value;
use serde::de::DeserializeOwned;
use std::{
    collections::{BTreeMap, HashMap},
    marker::PhantomData,
    sync::{Arc, OnceLock},
};

pub const TAG_DEFLATE: u64 = 40000;
pub const TAG_POOL_REF: u64 = 40001;
pub const TAG_DELETE: u64 = 40002;
const TAG_LAZY_MERGE: u64 = 40003;

const DEFLATE_TAG_PREFIX: [u8; 3] = [0xd9, (TAG_DEFLATE >> 8) as u8, (TAG_DEFLATE & 0xff) as u8];
const MAX_POOL_DEPTH: usize = 32;

/// ECMA-402 §§9–9.1 require well-formed fallback tags. Strip extensions as a unit.
/// https://tc39.es/ecma402/#sec-internal-slots
pub fn locale_fallback_base(tag: &str) -> Option<&str> {
    tag.as_bytes()
        .windows(3)
        .position(|part| part[0] == b'-' && part[2] == b'-')
        .map(|start| &tag[..start])
}

pub struct Pool {
    data: &'static [u8],
    offsets: &'static [u32],
}
impl Pool {
    pub const fn new(data: &'static [u8], offsets: &'static [u32]) -> Self {
        Self { data, offsets }
    }
    pub fn get(&self, index: usize) -> Result<&'static [u8], String> {
        let start = *self
            .offsets
            .get(index)
            .ok_or_else(|| format!("Invalid compiled pool index {index}"))?
            as usize;
        let end = *self
            .offsets
            .get(index + 1)
            .ok_or_else(|| format!("Invalid compiled pool end {index}"))?
            as usize;
        self.data
            .get(start..end)
            .ok_or_else(|| format!("Invalid compiled pool slice {start}..{end}"))
    }
    /// If `value` is a `TAG_POOL_REF` or deferred merge layer, decode its direct
    /// CBOR entry without expanding nested pool references inside it.
    pub fn resolve_one(&self, value: &Value) -> Result<Option<Value>, String> {
        let source = PoolSource::Static(self);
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
}

enum PoolSource<'a> {
    Static(&'a Pool),
    Slices(&'a [&'a [u8]]),
}
impl<'a> PoolSource<'a> {
    fn get(&self, index: usize) -> Result<&'a [u8], String> {
        match self {
            Self::Static(pool) => pool.get(index),
            Self::Slices(entries) => entries
                .get(index)
                .copied()
                .ok_or_else(|| format!("Invalid compiled pool index {index}")),
        }
    }
}

pub struct Compiled<T: 'static> {
    bytes: &'static [u8],
    parent: Option<&'static Compiled<T>>,
    pool: Option<&'static Pool>,
    marker: PhantomData<fn() -> T>,
}
impl<T: DeserializeOwned + 'static> Compiled<T> {
    pub const fn new(bytes: &'static [u8]) -> Self {
        Self {
            bytes,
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
            bytes,
            parent,
            pool,
            marker: PhantomData,
        }
    }
    pub const fn pool(&self) -> Option<&'static Pool> {
        self.pool
    }
    fn resolve_raw(&self) -> Result<Value, String> {
        let patch = decode_value(self.bytes)?;
        match self.parent {
            Some(parent) => {
                let mut base = parent.resolve_raw()?;
                merge_value(&mut base, patch);
                Ok(base)
            }
            None => Ok(patch),
        }
    }
    /// Resolve the parent chain into a CBOR `Value` without expanding pool references
    /// in untouched subtrees. Callers can split out large optional sections and expand
    /// them lazily with `expand_and_deserialize`.
    pub fn resolve_unexpanded(&self) -> Result<Value, String> {
        self.resolve_raw()
    }
    pub fn decode_owned(&self) -> Result<T, String> {
        if self.parent.is_none() && self.pool.is_none() {
            return decode(self.bytes);
        }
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
        let source = PoolSource::Static(pool);
        expand_pool(&mut value, Some(&source), 0)?;
    }
    value.deserialized().map_err(|error| error.to_string())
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
    decode_value(pool.get(index)?)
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
    let mut has_deletes = false;
    for (key, val) in patch_entries {
        let pos = match (&text_index, &key) {
            (Some(map), Value::Text(s)) => map.get(s).copied(),
            _ => base_entries.iter().position(|(k, _)| *k == key),
        };
        if matches!(val, Value::Tag(TAG_DELETE, _)) {
            if let Some(idx) = pos {
                base_entries[idx].1 = Value::Tag(TAG_DELETE, Box::new(Value::Null));
                has_deletes = true;
            }
        } else if let Some(idx) = pos {
            merge_value(&mut base_entries[idx].1, val);
        } else {
            let new_idx = base_entries.len();
            if let (Some(map), Value::Text(s)) = (&mut text_index, &key) {
                map.insert(s.clone(), new_idx);
            }
            base_entries.push((key, val));
        }
    }
    if has_deletes {
        base_entries.retain(|(_, v)| !matches!(v, Value::Tag(TAG_DELETE, _)));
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
