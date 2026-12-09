mod lzma1;

#[doc(hidden)]
pub fn compress_lzma1(input: &[u8]) -> Vec<u8> {
    lzma1::compress(input)
}

use ciborium::value::Value;
use formatjs_intl_data::{TAG_DEFLATE, TAG_DELETE, TAG_LAZY_MERGE, TAG_POOL_REF};
use icu_plurals::provider::PluralRulesData;
use serde::de::DeserializeOwned;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    error::Error,
    fs,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const POOL_MIN_BYTES: usize = 256;
const SINGLETON_POOL_MIN_BYTES: usize = 1024;
const POOL_FAST_CHUNK_TARGET_BYTES: usize = 128 * 1024;
const POOL_LARGE_CHUNK_TARGET_BYTES: usize = 256 * 1024;
const POOL_LARGE_ENTRY_MIN_BYTES: usize = 1024;
const LZMA_MIN_SAVINGS_BYTES: usize = 512;
const POOL_MAX_DELTA_DEPTH: u8 = 4;
const LOCALE_MAX_DELTA_DEPTH: u8 = 2;
const DEFLATE_LEVEL: u8 = 10;

fn canonical(tag: &str) -> Result<String> {
    formatjs_intl_getcanonicallocales::canonicalize_locale(tag)
        .map_err(|error| error.to_string().into())
}

pub fn select_locale(available: &[String], requested: &str) -> Result<String> {
    let requested = canonical(requested)?;
    let language = requested.split('-').next().ok_or("Missing language")?;
    let candidates: Vec<_> = available
        .iter()
        .filter(|tag| tag.split('-').next() == Some(language))
        .cloned()
        .collect();
    formatjs_intl_locale::matcher::best_fit(&candidates, &[requested.clone()])
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("No locale data for {requested}").into())
}

fn compile(value: &mut Value) -> Result<()> {
    match value {
        Value::Map(entries) => {
            let pack = entries
                .iter()
                .any(|(key, _)| matches!(key, Value::Text(name) if name == "locale"));
            for (key, value) in entries {
                if pack && matches!(key, Value::Text(name) if name == "compactExponents") {
                    if let Value::Map(styles) = value {
                        for (_, exponents) in styles {
                            if let Value::Map(exponents) = exponents {
                                for (key, _) in exponents {
                                    if let Value::Text(text) = key {
                                        *key = Value::Integer(text.parse::<i16>()?.into());
                                    }
                                }
                            }
                        }
                    }
                } else if pack
                    && matches!(key, Value::Text(key) if key == "cardinal" || key == "ordinal")
                    && matches!(value, Value::Map(_))
                {
                    let json: serde_json::Value = value.deserialized()?;
                    let text = serde_json::to_string(&json)?;
                    let rules: PluralRulesData<'_> = serde_json::from_str(&text)?;
                    *value = Value::Map(
                        [
                            ("zero", &rules.zero),
                            ("one", &rules.one),
                            ("two", &rules.two),
                            ("few", &rules.few),
                            ("many", &rules.many),
                        ]
                        .into_iter()
                        .map(|(name, rule)| {
                            Ok((Value::Text(name.into()), Value::serialized(rule)?))
                        })
                        .collect::<Result<Vec<_>>>()?,
                    );
                } else {
                    compile(value)?;
                }
            }
        }
        Value::Array(values) => {
            for value in values {
                compile(value)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn encode_cbor(value: &Value) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    ciborium::ser::into_writer(value, &mut bytes)?;
    Ok(bytes)
}

fn encode_maybe_deflate(value: &Value) -> Result<Vec<u8>> {
    let raw = encode_cbor(value)?;
    if raw.len() < 64 {
        return Ok(raw);
    }
    let compressed = miniz_oxide::deflate::compress_to_vec(&raw, DEFLATE_LEVEL);
    let tagged = Value::Tag(TAG_DEFLATE, Box::new(Value::Bytes(compressed)));
    let wrapped = encode_cbor(&tagged)?;
    if wrapped.len() < raw.len() {
        Ok(wrapped)
    } else {
        Ok(raw)
    }
}

fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Map(am), Value::Map(bm)) => {
            if am.len() != bm.len() {
                return false;
            }
            if am.len() > 16 {
                let mut index: HashMap<&str, &Value> = HashMap::with_capacity(bm.len());
                let mut all_text = true;
                for (k, v) in bm {
                    if let Value::Text(s) = k {
                        index.insert(s.as_str(), v);
                    } else {
                        all_text = false;
                        break;
                    }
                }
                if all_text {
                    return am.iter().all(|(k, v)| match k {
                        Value::Text(s) => {
                            index.get(s.as_str()).is_some_and(|bv| values_equal(v, bv))
                        }
                        _ => false,
                    });
                }
            }
            am.iter().all(|(ak, av)| {
                bm.iter()
                    .any(|(bk, bv)| values_equal(ak, bk) && values_equal(av, bv))
            })
        }
        (Value::Array(aa), Value::Array(ba)) => {
            aa.len() == ba.len() && aa.iter().zip(ba).all(|(x, y)| values_equal(x, y))
        }
        (Value::Tag(ta, va), Value::Tag(tb, vb)) => ta == tb && values_equal(va, vb),
        _ => a == b,
    }
}

fn find_parent(locale: &str, index_by_locale: &HashMap<String, usize>) -> Option<usize> {
    let mut current = locale;
    while let Some(pos) = current.rfind('-') {
        current = &current[..pos];
        if let Some(&idx) = index_by_locale.get(current) {
            return Some(idx);
        }
    }
    None
}

fn diff_value(base: &Value, target: &Value) -> Value {
    let (Value::Map(base_entries), Value::Map(target_entries)) = (base, target) else {
        return target.clone();
    };
    let mut base_text_index: Option<HashMap<&str, usize>> =
        if base_entries.len() > 16 && target_entries.len() > 4 {
            let mut map = HashMap::with_capacity(base_entries.len());
            for (idx, (k, _)) in base_entries.iter().enumerate() {
                if let Value::Text(s) = k {
                    map.insert(s.as_str(), idx);
                }
            }
            Some(map)
        } else {
            None
        };
    let mut target_text_keys: Option<HashMap<&str, ()>> = if base_entries.len() > 16 {
        let mut map = HashMap::with_capacity(target_entries.len());
        for (k, _) in target_entries {
            if let Value::Text(s) = k {
                map.insert(s.as_str(), ());
            }
        }
        Some(map)
    } else {
        None
    };

    let mut out = Vec::new();
    for (k, tv) in target_entries {
        let pos = match (&base_text_index, k) {
            (Some(map), Value::Text(s)) => map.get(s.as_str()).copied(),
            _ => base_entries.iter().position(|(bk, _)| bk == k),
        };
        match pos {
            Some(idx) => {
                let bv = &base_entries[idx].1;
                if bv != tv {
                    out.push((k.clone(), diff_value(bv, tv)));
                }
            }
            None => out.push((k.clone(), tv.clone())),
        }
    }
    for (bk, _) in base_entries {
        let exists = match (&target_text_keys, bk) {
            (Some(map), Value::Text(s)) => map.contains_key(s.as_str()),
            _ => target_entries.iter().any(|(tk, _)| tk == bk),
        };
        if !exists {
            out.push((bk.clone(), Value::Tag(TAG_DELETE, Box::new(Value::Null))));
        }
    }
    let _ = (&mut base_text_index, &mut target_text_keys);
    Value::Map(out)
}

fn count_maps(value: &Value, counts: &mut HashMap<Vec<u8>, usize>) -> Result<()> {
    match value {
        Value::Map(entries) => {
            for (_, v) in entries {
                count_maps(v, counts)?;
            }
            if entries.len() >= 2 {
                let bytes = encode_cbor(value)?;
                if bytes.len() >= POOL_MIN_BYTES {
                    *counts.entry(bytes).or_insert(0) += 1;
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                count_maps(item, counts)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn intern_maps(
    value: &mut Value,
    counts: &HashMap<Vec<u8>, usize>,
    pool_ids: &mut HashMap<Vec<u8>, usize>,
    pool_values: &mut Vec<Value>,
    parent_count: usize,
    depth: usize,
    intern_singletons: bool,
) -> Result<()> {
    match value {
        Value::Map(entries) => {
            if entries.len() >= 2 {
                let bytes = encode_cbor(value)?;
                if bytes.len() >= POOL_MIN_BYTES {
                    let count = counts.get(&bytes).copied().unwrap_or(0);
                    if count >= 2 && (parent_count == 0 || count > parent_count) {
                        if let Some(&id) = pool_ids.get(&bytes) {
                            *value = Value::Tag(TAG_POOL_REF, Box::new(Value::Integer(id.into())));
                            return Ok(());
                        }
                        if let Value::Map(inner_entries) = value {
                            for (_, v) in inner_entries {
                                intern_maps(
                                    v,
                                    counts,
                                    pool_ids,
                                    pool_values,
                                    count,
                                    depth + 1,
                                    intern_singletons,
                                )?;
                            }
                        }
                        let id = pool_values.len();
                        pool_ids.insert(bytes, id);
                        pool_values.push(value.clone());
                        *value = Value::Tag(TAG_POOL_REF, Box::new(Value::Integer(id.into())));
                        return Ok(());
                    }
                }
            }
            if let Value::Map(inner_entries) = value {
                for (_, v) in inner_entries {
                    intern_maps(
                        v,
                        counts,
                        pool_ids,
                        pool_values,
                        parent_count,
                        depth + 1,
                        intern_singletons,
                    )?;
                }
            }
            if intern_singletons
                && depth >= 2
                && let Value::Map(inner_entries) = value
                && inner_entries.len() >= 4
            {
                let post_bytes = encode_cbor(value)?;
                if post_bytes.len() >= SINGLETON_POOL_MIN_BYTES {
                    let id = pool_values.len();
                    pool_values.push(value.clone());
                    *value = Value::Tag(TAG_POOL_REF, Box::new(Value::Integer(id.into())));
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                intern_maps(
                    item,
                    counts,
                    pool_ids,
                    pool_values,
                    0,
                    depth + 1,
                    intern_singletons,
                )?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn is_deferred_tag(value: &Value) -> bool {
    matches!(value, Value::Tag(TAG_POOL_REF | TAG_LAZY_MERGE, _))
}

fn try_diff_pool_entry(base: &Value, target: &Value) -> Option<Value> {
    let (Value::Map(base_entries), Value::Map(target_entries)) = (base, target) else {
        return None;
    };
    let mut base_text_index: Option<HashMap<&str, usize>> =
        if base_entries.len() > 16 && target_entries.len() > 4 {
            let mut map = HashMap::with_capacity(base_entries.len());
            for (idx, (k, _)) in base_entries.iter().enumerate() {
                if let Value::Text(s) = k {
                    map.insert(s.as_str(), idx);
                }
            }
            Some(map)
        } else {
            None
        };
    let mut target_text_keys: Option<HashMap<&str, ()>> = if base_entries.len() > 16 {
        let mut map = HashMap::with_capacity(target_entries.len());
        for (k, _) in target_entries {
            if let Value::Text(s) = k {
                map.insert(s.as_str(), ());
            }
        }
        Some(map)
    } else {
        None
    };

    let mut last_base_pos: Option<usize> = None;
    let mut seen_new_key = false;
    let mut out = Vec::new();
    for (k, tv) in target_entries {
        let pos = match (&base_text_index, k) {
            (Some(map), Value::Text(s)) => map.get(s.as_str()).copied(),
            _ => base_entries.iter().position(|(bk, _)| bk == k),
        };
        // Preserve exact map key insertion order (required by order-sensitive maps
        // like DateTimeFormat's RawPatterns where best-fit tie-breaks by order).
        match pos {
            Some(idx) => {
                if seen_new_key || last_base_pos.is_some_and(|prev| idx <= prev) {
                    return None;
                }
                last_base_pos = Some(idx);
            }
            None => {
                seen_new_key = true;
            }
        }
        if matches!(tv, Value::Tag(TAG_DELETE, _)) {
            if let Some(idx) = pos
                && &base_entries[idx].1 == tv
            {
                continue;
            }
            return None;
        }
        match pos {
            Some(idx) => {
                let bv = &base_entries[idx].1;
                if bv == tv {
                    continue;
                }
                if matches!(bv, Value::Map(_)) && matches!(tv, Value::Map(_)) {
                    out.push((k.clone(), try_diff_pool_entry(bv, tv)?));
                } else if (is_deferred_tag(bv) || is_deferred_tag(tv))
                    && (matches!(bv, Value::Map(_))
                        || matches!(tv, Value::Map(_))
                        || is_deferred_tag(bv)
                        || is_deferred_tag(tv))
                {
                    return None;
                } else {
                    out.push((k.clone(), tv.clone()));
                }
            }
            None => out.push((k.clone(), tv.clone())),
        }
    }
    for (bk, _) in base_entries {
        let exists = match (&target_text_keys, bk) {
            (Some(map), Value::Text(s)) => map.contains_key(s.as_str()),
            _ => target_entries.iter().any(|(tk, _)| tk == bk),
        };
        if !exists {
            out.push((bk.clone(), Value::Tag(TAG_DELETE, Box::new(Value::Null))));
        }
    }
    let _ = (&mut base_text_index, &mut target_text_keys);
    Some(Value::Map(out))
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn sample_map_kv_hashes(value: &Value) -> Result<Vec<(String, u64)>> {
    let Value::Map(entries) = value else {
        return Ok(Vec::new());
    };
    let mut keyed: Vec<(u64, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(idx, (k, _))| match k {
            Value::Text(s) => Some((fnv1a_64(s.as_bytes()), idx)),
            _ => None,
        })
        .collect();
    if keyed.is_empty() {
        return Ok(Vec::new());
    }
    let max_samples = 32usize;
    if keyed.len() > max_samples {
        keyed.select_nth_unstable(max_samples);
        keyed.truncate(max_samples);
    }
    let mut samples = Vec::with_capacity(keyed.len());
    for (_, idx) in keyed {
        if let (Value::Text(k), v) = &entries[idx] {
            let v_bytes = encode_cbor(v)?;
            samples.push((k.clone(), fnv1a_64(&v_bytes)));
        }
    }
    Ok(samples)
}

fn delta_encode_pool(pool_values: &[Value]) -> Result<Vec<Vec<u8>>> {
    let n = pool_values.len();
    let mut raw_cbor: Vec<Vec<u8>> = Vec::with_capacity(n);
    for value in pool_values {
        raw_cbor.push(encode_cbor(value)?);
    }
    let mut final_cbor = raw_cbor.clone();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| raw_cbor[b].len().cmp(&raw_cbor[a].len()).then(a.cmp(&b)));

    let mut depth = vec![0u8; n];
    let mut inverted: HashMap<(String, u64), Vec<usize>> = HashMap::new();

    for &idx in &order {
        if raw_cbor[idx].len() < POOL_MIN_BYTES {
            continue;
        }
        let samples = sample_map_kv_hashes(&pool_values[idx])?;
        if samples.is_empty() {
            continue;
        }
        let mut hits: HashMap<usize, usize> = HashMap::new();
        for key in &samples {
            if let Some(parents) = inverted.get(key) {
                for &p in parents {
                    if depth[p] < POOL_MAX_DELTA_DEPTH {
                        *hits.entry(p).or_insert(0) += 1;
                    }
                }
            }
        }
        let mut candidates: Vec<(usize, usize)> = hits.into_iter().collect();
        candidates.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

        let mut best: Option<(usize, Vec<u8>)> = None;
        let mut best_len = raw_cbor[idx].len();
        for (parent_id, _) in candidates.into_iter().take(8) {
            let Some(diff) = try_diff_pool_entry(&pool_values[parent_id], &pool_values[idx]) else {
                continue;
            };
            let wrapped = Value::Tag(
                TAG_LAZY_MERGE,
                Box::new(Value::Array(vec![
                    Value::Tag(TAG_POOL_REF, Box::new(Value::Integer(parent_id.into()))),
                    diff,
                ])),
            );
            let encoded = encode_cbor(&wrapped)?;
            if encoded.len() + 16 < best_len {
                best_len = encoded.len();
                best = Some((parent_id, encoded));
            }
        }
        if let Some((parent_id, encoded)) = best {
            depth[idx] = depth[parent_id] + 1;
            final_cbor[idx] = encoded;
        }
        if depth[idx] < POOL_MAX_DELTA_DEPTH {
            for key in samples {
                inverted.entry(key).or_default().push(idx);
            }
        }
    }

    Ok(final_cbor)
}

fn collect_locale_kv_pairs<'a>(
    prefix: &str,
    value: &'a Value,
    depth: usize,
    out: &mut Vec<(u64, String, &'a Value)>,
) {
    let Value::Map(entries) = value else {
        return;
    };
    for (k, v) in entries {
        let Value::Text(key) = k else {
            continue;
        };
        if depth == 0 && key == "locale" {
            continue;
        }
        let path = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}/{key}")
        };
        if depth < 2 && matches!(v, Value::Map(_)) {
            collect_locale_kv_pairs(&path, v, depth + 1, out);
        } else {
            out.push((fnv1a_64(path.as_bytes()), path, v));
        }
    }
}

fn sample_locale_hashes(value: &Value) -> Result<Vec<(String, u64)>> {
    let mut keyed = Vec::new();
    collect_locale_kv_pairs("", value, 0, &mut keyed);
    if keyed.is_empty() {
        return Ok(Vec::new());
    }
    let max_samples = 48usize;
    if keyed.len() > max_samples {
        keyed.select_nth_unstable_by_key(max_samples, |item| item.0);
        keyed.truncate(max_samples);
    }
    let mut samples = Vec::with_capacity(keyed.len());
    for (_, path, val) in keyed {
        let bytes = encode_cbor(val)?;
        samples.push((path, fnv1a_64(&bytes)));
    }
    Ok(samples)
}

fn pack_chunked_pool(entries: &[Vec<u8>]) -> Result<(Vec<u8>, Vec<u32>, Vec<u64>)> {
    pack_chunked_pool_with_locales(entries, &[], &[], &[])
}

fn pool_sort_key(bytes: &[u8]) -> (u8, &[u8]) {
    let Some(&head) = bytes.first() else {
        return (0, bytes);
    };
    // Skip CBOR map length header so maps with the same first key group together
    // regardless of entry count (e.g. 250-key vs 260-key maps).
    if head >> 5 == 5 {
        let skip = match head & 0x1f {
            0..=23 => 1,
            24 => 2,
            25 => 3,
            26 => 5,
            27 => 9,
            _ => 1,
        };
        let rest = bytes.get(skip..).unwrap_or(bytes);
        return (1, &rest[..rest.len().min(20)]);
    }
    (0, &bytes[..bytes.len().min(20)])
}

fn sample_shingles(bytes: &[u8]) -> HashSet<u64> {
    let mut set = HashSet::new();
    if bytes.len() < 12 {
        set.insert(fnv1a_64(bytes));
        return set;
    }
    let step = (bytes.len() / 128).max(1);
    let mut off = 0;
    while off + 12 <= bytes.len() {
        set.insert(fnv1a_64(&bytes[off..off + 12]));
        off += step;
    }
    set
}

fn order_large_by_similarity(indices: &[usize], pool_entries: &[Vec<u8>]) -> Vec<usize> {
    if indices.len() < 4 || indices.len() > 2048 {
        return indices.to_vec();
    }
    let shingles: Vec<HashSet<u64>> = indices
        .iter()
        .map(|&idx| sample_shingles(&pool_entries[idx]))
        .collect();
    let mut used = vec![false; indices.len()];
    let mut result = Vec::with_capacity(indices.len());
    let mut cur = (0..indices.len())
        .max_by_key(|&k| {
            (
                pool_entries[indices[k]].len(),
                std::cmp::Reverse(indices[k]),
            )
        })
        .unwrap_or(0);
    used[cur] = true;
    result.push(indices[cur]);
    for _ in 1..indices.len() {
        let mut best_k = None;
        let mut best_score = 0usize;
        for k in 0..indices.len() {
            if used[k] {
                continue;
            }
            let overlap = shingles[cur]
                .iter()
                .filter(|h| shingles[k].contains(*h))
                .count();
            if best_k.is_none() || overlap > best_score {
                best_score = overlap;
                best_k = Some(k);
            }
        }
        let next = best_k.unwrap();
        used[next] = true;
        result.push(indices[next]);
        cur = next;
    }
    result
}

fn pack_chunked_pool_with_locales(
    pool_entries: &[Vec<u8>],
    locale_entries: &[Vec<u8>],
    locale_tags: &[String],
    locale_parents: &[Option<usize>],
) -> Result<(Vec<u8>, Vec<u32>, Vec<u64>)> {
    let pool_len = pool_entries.len();
    let total_len = pool_len + locale_entries.len();

    let mut pool_order: Vec<usize> = (0..pool_len).collect();
    pool_order.sort_by(|&a, &b| {
        pool_sort_key(&pool_entries[a])
            .cmp(&pool_sort_key(&pool_entries[b]))
            .then(pool_entries[a].len().cmp(&pool_entries[b].len()))
            .then(a.cmp(&b))
    });
    let mut small_pool_order = Vec::new();
    let mut large_pool_order = Vec::new();
    for idx in pool_order {
        if pool_entries[idx].len() >= POOL_LARGE_ENTRY_MIN_BYTES {
            large_pool_order.push(idx);
        } else {
            small_pool_order.push(idx);
        }
    }
    let large_pool_order = order_large_by_similarity(&large_pool_order, pool_entries);

    let root_ancestor = |mut idx: usize| -> usize {
        while let Some(p) = locale_parents[idx] {
            idx = p;
        }
        idx
    };
    let mut locale_order: Vec<usize> = (0..locale_entries.len()).collect();
    locale_order.sort_by(|&a, &b| {
        root_ancestor(a)
            .cmp(&root_ancestor(b))
            .then_with(|| locale_tags[a].cmp(&locale_tags[b]))
            .then(a.cmp(&b))
    });

    let mut pool_blob = Vec::new();
    let mut chunk_offsets: Vec<u32> = vec![0];
    let mut entry_meta: Vec<u64> = vec![0; total_len];
    let mut chunk_buf: Vec<u8> = Vec::new();
    let mut chunk_id: usize = 0;

    let flush_chunk = |chunk_buf: &mut Vec<u8>,
                       allow_lzma: bool,
                       pool_blob: &mut Vec<u8>,
                       chunk_offsets: &mut Vec<u32>,
                       chunk_id: &mut usize|
     -> Result<()> {
        if chunk_buf.is_empty() {
            return Ok(());
        }
        let deflated = miniz_oxide::deflate::compress_to_vec(chunk_buf, DEFLATE_LEVEL);
        let lzma = allow_lzma.then(|| lzma1::compress(chunk_buf));
        let use_lzma = lzma.as_ref().is_some_and(|l| {
            l.len() < chunk_buf.len()
                && l.len() + LZMA_MIN_SAVINGS_BYTES <= deflated.len()
                && l.len() * 100 <= deflated.len() * 92
        });
        if use_lzma {
            pool_blob.push(2);
            pool_blob.extend_from_slice(lzma.as_ref().unwrap());
        } else if deflated.len() < chunk_buf.len() {
            pool_blob.push(1);
            pool_blob.extend_from_slice(&deflated);
        } else {
            pool_blob.push(0);
            pool_blob.extend_from_slice(chunk_buf);
        }
        chunk_offsets.push(u32::try_from(pool_blob.len()).map_err(|_| "Pool exceeds 4 GiB")?);
        chunk_buf.clear();
        *chunk_id += 1;
        Ok(())
    };

    // Tier 1: large pool entries (>= 4 KiB) packed in 256 KiB similarity-clustered
    // chunks with LZMA1 when it meaningfully beats deflate.
    for idx in large_pool_order {
        let entry = &pool_entries[idx];
        if !chunk_buf.is_empty() && chunk_buf.len() + entry.len() > POOL_LARGE_CHUNK_TARGET_BYTES {
            flush_chunk(
                &mut chunk_buf,
                true,
                &mut pool_blob,
                &mut chunk_offsets,
                &mut chunk_id,
            )?;
        }
        if chunk_id > 0xFFFF {
            return Err("Pool exceeds 65535 chunks".into());
        }
        let start = chunk_buf.len();
        if start > 0xFF_FFFF || entry.len() > 0xFF_FFFF {
            return Err("Pool entry exceeds 16 MiB".into());
        }
        entry_meta[idx] = ((chunk_id as u64) << 48) | ((start as u64) << 24) | (entry.len() as u64);
        chunk_buf.extend_from_slice(entry);
    }
    flush_chunk(
        &mut chunk_buf,
        true,
        &mut pool_blob,
        &mut chunk_offsets,
        &mut chunk_id,
    )?;

    // Tier 2: small pool entries (< 1 KiB) packed in 128 KiB chunks with LZMA1
    // when it meaningfully beats deflate.
    for idx in small_pool_order {
        let entry = &pool_entries[idx];
        if !chunk_buf.is_empty() && chunk_buf.len() + entry.len() > POOL_FAST_CHUNK_TARGET_BYTES {
            flush_chunk(
                &mut chunk_buf,
                true,
                &mut pool_blob,
                &mut chunk_offsets,
                &mut chunk_id,
            )?;
        }
        if chunk_id > 0xFFFF {
            return Err("Pool exceeds 65535 chunks".into());
        }
        let start = chunk_buf.len();
        if start > 0xFF_FFFF || entry.len() > 0xFF_FFFF {
            return Err("Pool entry exceeds 16 MiB".into());
        }
        entry_meta[idx] = ((chunk_id as u64) << 48) | ((start as u64) << 24) | (entry.len() as u64);
        chunk_buf.extend_from_slice(entry);
    }
    flush_chunk(
        &mut chunk_buf,
        true,
        &mut pool_blob,
        &mut chunk_offsets,
        &mut chunk_id,
    )?;

    // Tier 3: top-level locale entries in 128 KiB chunks with LZMA1 when it
    // meaningfully beats deflate (runtime stops decoding early at entry end).
    for loc_idx in locale_order {
        let entry = &locale_entries[loc_idx];
        if !chunk_buf.is_empty() && chunk_buf.len() + entry.len() > POOL_FAST_CHUNK_TARGET_BYTES {
            flush_chunk(
                &mut chunk_buf,
                true,
                &mut pool_blob,
                &mut chunk_offsets,
                &mut chunk_id,
            )?;
        }
        if chunk_id > 0xFFFF {
            return Err("Pool exceeds 65535 chunks".into());
        }
        let start = chunk_buf.len();
        if start > 0xFF_FFFF || entry.len() > 0xFF_FFFF {
            return Err("Pool entry exceeds 16 MiB".into());
        }
        entry_meta[pool_len + loc_idx] =
            ((chunk_id as u64) << 48) | ((start as u64) << 24) | (entry.len() as u64);
        chunk_buf.extend_from_slice(entry);
    }
    flush_chunk(
        &mut chunk_buf,
        true,
        &mut pool_blob,
        &mut chunk_offsets,
        &mut chunk_id,
    )?;

    Ok((pool_blob, chunk_offsets, entry_meta))
}

pub fn generate<T: DeserializeOwned>() -> Result<()> {
    generate_with_keys::<T>(None)
}

pub fn generate_with_keys<T: DeserializeOwned>(
    keys_for: Option<fn(&T) -> Vec<&str>>,
) -> Result<()> {
    generate_with_keys_and_transform::<T>(keys_for, None)
}

pub fn generate_with_keys_and_transform<T: DeserializeOwned>(
    keys_for: Option<fn(&T) -> Vec<&str>>,
    transform: Option<fn(&mut serde_json::Value) -> Result<()>>,
) -> Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 && args[0].starts_with('@') {
        args = fs::read_to_string(&args[0][1..])?
            .lines()
            .map(str::to_owned)
            .collect();
    }
    if args.len() % 2 != 0 {
        return Err("Expected flag/value pairs".into());
    }
    let mut inputs = Vec::new();
    let mut patches = Vec::new();
    let mut known = Vec::new();
    let mut locales = Vec::new();
    let mut module = None;
    let mut packs = None;
    let mut data_type = None;
    for pair in args.chunks_exact(2) {
        match pair[0].as_str() {
            "--input" => inputs.push(PathBuf::from(&pair[1])),
            "--patch" => patches.push(PathBuf::from(&pair[1])),
            "--locale" => locales.push(pair[1].clone()),
            "--known-locale" => known.push(canonical(&pair[1])?),
            "--module" => module = Some(PathBuf::from(&pair[1])),
            "--packs" => packs = Some(PathBuf::from(&pair[1])),
            "--type" => data_type = Some(pair[1].clone()),
            _ => return Err(format!("Unknown flag {}", pair[0]).into()),
        }
    }
    let module = module.ok_or("--module required")?;
    let packs = packs.ok_or("--packs required")?;
    let data_type = data_type.ok_or("--type required")?;
    if locales.is_empty() {
        return Err("At least one locale required".into());
    }
    let mut available = BTreeMap::new();
    for path in inputs {
        let text = fs::read_to_string(&path)?;
        let value: serde_json::Value = serde_json::from_str(&text)?;
        let locale = canonical(value["locale"].as_str().ok_or("Missing locale")?)?;
        let aliases = value["aliases"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|a| a.as_str().map(str::to_owned))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let aliases = aliases
            .iter()
            .map(|tag| canonical(tag))
            .collect::<Result<Vec<_>>>()?;
        available.insert(locale, (path, aliases));
    }
    let mut aliases = BTreeMap::new();
    for (locale, (_, tags)) in &available {
        for tag in tags {
            if !available.contains_key(tag) {
                aliases.entry(tag.clone()).or_insert_with(|| locale.clone());
            }
        }
    }
    let names: Vec<_> = available.keys().chain(aliases.keys()).cloned().collect();
    if known.is_empty() {
        known = names.clone();
    }
    let default = available
        .keys()
        .find(|tag| tag.as_str() == "en")
        .or_else(|| available.keys().next())
        .ok_or("No locale data inputs")?
        .clone();
    let mut selected = BTreeSet::new();
    for requested in &locales {
        if requested == "*" {
            selected.extend(available.keys().cloned());
        } else {
            select_locale(&known, requested)?;
            let requested = canonical(requested)?;
            let matched = select_locale(&names, &requested).or_else(|_| {
                formatjs_intl_locale::matcher::best_fit(&names, &[requested])
                    .map_err(|error| -> Box<dyn Error> { error.to_string().into() })
                    .map(|matched| matched.unwrap_or_else(|| default.clone()))
            })?;
            selected.insert(aliases.get(&matched).unwrap_or(&matched).clone());
        }
    }
    let mut calendar_patches: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for path in patches {
        let patch: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path)?)?;
        let locale = canonical(patch["locale"].as_str().ok_or("Missing patch locale")?)?;
        if selected.contains(&locale) {
            calendar_patches.entry(locale).or_default().push(path);
        }
    }
    fs::create_dir_all(&packs)?;

    let mut order: Vec<_> = selected.into_iter().collect();
    // Sort parents before children while keeping "en" first.
    order.sort_by_key(|tag| (tag.matches('-').count(), tag != "en", tag.clone()));

    let mut full_values: Vec<Value> = Vec::with_capacity(order.len());
    let mut keys_list: Vec<Option<Vec<String>>> = Vec::with_capacity(order.len());
    for locale in &order {
        let (input, _) = &available[locale];
        let mut json: serde_json::Value = serde_json::from_str(&fs::read_to_string(input)?)?;
        json["locale"] = locale.clone().into();
        for patch_path in calendar_patches.remove(locale).into_iter().flatten() {
            let patch: serde_json::Value = serde_json::from_str(&fs::read_to_string(&patch_path)?)?;
            let calendar = patch["calendar"].as_str().ok_or("Missing patch calendar")?;
            json["data"]["calendarData"][calendar] = patch["data"].clone();
            json["data"]["formats"][calendar] = patch["formats"].clone();
            let preferences = json["data"]["ca"]
                .as_array_mut()
                .ok_or("Missing calendar preferences")?;
            if !preferences.iter().any(|value| value == calendar) {
                preferences.push(calendar.into());
            }
        }
        if let Some(transform) = transform {
            transform(&mut json)?;
        }
        let text = serde_json::to_string(&json)?;
        let data: T = serde_json::from_str(&text).map_err(|e| format!("{locale}: {e}"))?;
        let keys = keys_for.map(|f| f(&data).into_iter().map(str::to_owned).collect());
        let mut value = Value::serialized(&json)?;
        compile(&mut value)?;
        full_values.push(value);
        keys_list.push(keys);
    }
    drop(calendar_patches);

    let en_index = order.iter().position(|tag| tag == "en");
    let mut index_by_locale: HashMap<String, usize> = HashMap::with_capacity(order.len());
    let mut parents: Vec<Option<usize>> = Vec::with_capacity(order.len());
    let mut locale_depth: Vec<u8> = Vec::with_capacity(order.len());
    let mut root_inverted: HashMap<(String, u64), Vec<usize>> = HashMap::new();
    let mut diffs: Vec<Value> = Vec::with_capacity(order.len());
    for (index, locale) in order.iter().enumerate() {
        let mut parent = find_parent(locale, &index_by_locale);
        let diff = match parent {
            Some(parent_idx) => diff_value(&full_values[parent_idx], &full_values[index]),
            None => {
                let samples = sample_locale_hashes(&full_values[index])?;
                let mut hits: HashMap<usize, usize> = HashMap::new();
                for key in &samples {
                    if let Some(cands) = root_inverted.get(key) {
                        for &cand in cands {
                            if locale_depth[cand] < LOCALE_MAX_DELTA_DEPTH {
                                *hits.entry(cand).or_insert(0) += 1;
                            }
                        }
                    }
                }
                let mut candidates: Vec<(usize, usize)> = hits.into_iter().collect();
                candidates.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                let mut cand_indices: Vec<usize> =
                    candidates.into_iter().take(8).map(|(c, _)| c).collect();
                if let Some(en_idx) = en_index
                    && en_idx < index
                    && locale_depth[en_idx] < LOCALE_MAX_DELTA_DEPTH
                    && !cand_indices.contains(&en_idx)
                {
                    cand_indices.push(en_idx);
                }

                let full_len = encode_cbor(&full_values[index])?.len();
                let mut best: Option<(usize, Value, usize)> = None;
                for cand_idx in cand_indices {
                    let candidate = diff_value(&full_values[cand_idx], &full_values[index]);
                    let diff_len = encode_cbor(&candidate)?.len();
                    if diff_len * 100 < full_len * 90
                        && best.as_ref().is_none_or(|(_, _, b_len)| diff_len < *b_len)
                    {
                        best = Some((cand_idx, candidate, diff_len));
                    }
                }
                let (chosen_depth, chosen_diff) = match best {
                    Some((cand_idx, candidate, _)) => {
                        parent = Some(cand_idx);
                        (locale_depth[cand_idx] + 1, candidate)
                    }
                    None => (0, full_values[index].clone()),
                };
                if chosen_depth < LOCALE_MAX_DELTA_DEPTH {
                    for key in samples {
                        root_inverted.entry(key).or_default().push(index);
                    }
                }
                chosen_diff
            }
        };
        let depth = parent.map_or(0, |p| locale_depth[p].saturating_add(1));
        index_by_locale.insert(locale.clone(), index);
        parents.push(parent);
        locale_depth.push(depth);
        diffs.push(diff);
    }
    drop(root_inverted);

    let use_pooled_locales = order.len() > 1;
    let mut counts: HashMap<Vec<u8>, usize> = HashMap::new();
    for diff in &diffs {
        count_maps(diff, &mut counts)?;
    }
    counts.retain(|_, count| *count >= 2);

    let mut pool_ids: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut pool_values: Vec<Value> = Vec::new();
    for diff in &mut diffs {
        intern_maps(
            diff,
            &counts,
            &mut pool_ids,
            &mut pool_values,
            0,
            0,
            use_pooled_locales,
        )?;
    }
    drop(counts);
    drop(pool_ids);

    let pool_entries = delta_encode_pool(&pool_values)?;
    drop(pool_values);

    let mut encoded_locales: Vec<Vec<u8>> = Vec::with_capacity(order.len());
    for diff in &diffs {
        if use_pooled_locales {
            encoded_locales.push(encode_cbor(diff)?);
        } else {
            encoded_locales.push(encode_maybe_deflate(diff)?);
        }
    }
    drop(diffs);

    // Validate lossless round-trip decoding for every compiled locale.
    let pool_slices: Vec<&[u8]> = pool_entries.iter().map(Vec::as_slice).collect();
    for (index, locale) in order.iter().enumerate() {
        let mut chain_indices = vec![index];
        let mut cur = parents[index];
        while let Some(p) = cur {
            chain_indices.push(p);
            cur = parents[p];
        }
        chain_indices.reverse();
        let chain: Vec<&[u8]> = chain_indices
            .iter()
            .map(|&idx| encoded_locales[idx].as_slice())
            .collect();
        let resolved = formatjs_intl_data::resolve_chain(&chain, &pool_slices)
            .map_err(|e| format!("Compiled {locale}: {e}"))?;
        if !values_equal(&resolved, &full_values[index]) {
            return Err(format!("Compiled {locale}: lossless round-trip mismatch").into());
        }
        let _: T = resolved
            .deserialized()
            .map_err(|e| format!("Compiled {locale}: {e}"))?;
    }
    drop(full_values);

    let pack_dir_name = Path::new(packs.file_name().ok_or("Missing pack directory")?);
    let mut source = String::new();
    let mut unique_keys: Vec<Vec<String>> = Vec::new();
    let mut key_ids: HashMap<Vec<String>, usize> = HashMap::new();
    let mut locale_key_ids: Vec<u16> = Vec::with_capacity(order.len());

    if use_pooled_locales {
        let pool_base = u32::try_from(pool_entries.len()).map_err(|_| "Pool exceeds u32")?;
        let (pool_blob, chunk_offsets, entry_meta) =
            pack_chunked_pool_with_locales(&pool_entries, &encoded_locales, &order, &parents)?;
        fs::write(packs.join("pool.bin"), &pool_blob)?;
        let pool_relative = pack_dir_name.join("pool.bin");
        let locale_parents_u32: Vec<u32> = parents
            .iter()
            .map(|p| match p {
                Some(parent_idx) => pool_base + (*parent_idx as u32),
                None => u32::MAX,
            })
            .collect();
        source.push_str(&format!(
            "static POOL_CHUNK_OFFSETS: &[u32] = &{chunk_offsets:?};\n"
        ));
        source.push_str(&format!(
            "static POOL_ENTRY_META: &[u64] = &{entry_meta:?};\n"
        ));
        source.push_str(&format!(
            "static POOL_LOCALE_PARENTS: &[u32] = &{locale_parents_u32:?};\n"
        ));
        source.push_str(&format!(
            "static POOL: formatjs_intl_data::Pool = formatjs_intl_data::Pool::new_chunked_with_locales(include_bytes!({:?}), POOL_CHUNK_OFFSETS, POOL_ENTRY_META, {pool_base}, POOL_LOCALE_PARENTS);\n",
            pool_relative.to_str().ok_or("Invalid pool path")?
        ));
        for index in 0..order.len() {
            if let Some(keys) = &keys_list[index] {
                let key_id = match key_ids.get(keys) {
                    Some(&id) => id,
                    None => {
                        let id = unique_keys.len();
                        unique_keys.push(keys.clone());
                        key_ids.insert(keys.clone(), id);
                        source.push_str(&format!("static KEYS_{id}: &[&str] = &{keys:?};\n"));
                        id
                    }
                };
                locale_key_ids.push(u16::try_from(key_id).map_err(|_| "Too many unique key sets")?);
            }
        }
        source.push_str(&format!(
            "static LOCALES: [formatjs_intl_data::Compiled<{data_type}>; {}] = [",
            order.len()
        ));
        for index in 0..order.len() {
            if index > 0 {
                source.push(',');
            }
            let entry = pool_base + (index as u32);
            source.push_str(&format!(
                "formatjs_intl_data::Compiled::from_pool({entry}, &POOL)"
            ));
        }
        source.push_str("];\n");
    } else {
        let has_pool = !pool_entries.is_empty();
        if has_pool {
            let (pool_blob, chunk_offsets, entry_meta) = pack_chunked_pool(&pool_entries)?;
            fs::write(packs.join("pool.bin"), &pool_blob)?;
            let pool_relative = pack_dir_name.join("pool.bin");
            source.push_str(&format!(
                "static POOL_CHUNK_OFFSETS: &[u32] = &{chunk_offsets:?};\n"
            ));
            source.push_str(&format!(
                "static POOL_ENTRY_META: &[u64] = &{entry_meta:?};\n"
            ));
            source.push_str(&format!(
                "static POOL: formatjs_intl_data::Pool = formatjs_intl_data::Pool::new_chunked(include_bytes!({:?}), POOL_CHUNK_OFFSETS, POOL_ENTRY_META);\n",
                pool_relative.to_str().ok_or("Invalid pool path")?
            ));
        }

        for (index, locale) in order.iter().enumerate() {
            let filename = format!("{locale}.cbor");
            fs::write(packs.join(&filename), &encoded_locales[index])?;
            let relative = pack_dir_name.join(filename);
            let rel_str = relative.to_str().ok_or("Invalid path")?;
            if parents[index].is_none() && !has_pool {
                source.push_str(&format!(
                    "static LOCALE_{index}: formatjs_intl_data::Compiled<{data_type}> = formatjs_intl_data::Compiled::new(include_bytes!({rel_str:?}));\n"
                ));
            } else {
                let parent_expr = match parents[index] {
                    Some(p) => format!("Some(&LOCALE_{p})"),
                    None => "None".to_owned(),
                };
                let pool_expr = if has_pool { "Some(&POOL)" } else { "None" };
                source.push_str(&format!(
                    "static LOCALE_{index}: formatjs_intl_data::Compiled<{data_type}> = formatjs_intl_data::Compiled::with_context(include_bytes!({rel_str:?}), {parent_expr}, {pool_expr});\n"
                ));
            }
            if let Some(keys) = &keys_list[index] {
                let key_id = match key_ids.get(keys) {
                    Some(&id) => id,
                    None => {
                        let id = unique_keys.len();
                        unique_keys.push(keys.clone());
                        key_ids.insert(keys.clone(), id);
                        source.push_str(&format!("static KEYS_{id}: &[&str] = &{keys:?};\n"));
                        id
                    }
                };
                locale_key_ids.push(u16::try_from(key_id).map_err(|_| "Too many unique key sets")?);
            }
        }

        source.push_str(&format!(
            "static LOCALES: &[&'static formatjs_intl_data::Compiled<{data_type}>] = &["
        ));
        for index in 0..order.len() {
            if index > 0 {
                source.push(',');
            }
            source.push_str(&format!("&LOCALE_{index}"));
        }
        source.push_str("];\n");
    }

    let meta_lines: Vec<String> = order
        .iter()
        .map(|locale| {
            let aliases = &available[locale].1;
            if aliases.is_empty() {
                locale.clone()
            } else {
                let mut line = String::from(locale.as_str());
                for alias in aliases {
                    line.push('\t');
                    line.push_str(alias);
                }
                line
            }
        })
        .collect();
    let meta_blob = meta_lines.join("\n");
    source.push_str(&format!("static LOCALE_META: &str = {meta_blob:?};\n"));

    if keys_for.is_some() && unique_keys.len() > 1 {
        source.push_str("static KEYS_TABLE: &[&'static [&'static str]] = &[");
        for id in 0..unique_keys.len() {
            if id > 0 {
                source.push(',');
            }
            source.push_str(&format!("KEYS_{id}"));
        }
        source.push_str("];\n");
        source.push_str(&format!(
            "static KEY_INDICES: &[u16] = &{locale_key_ids:?};\n"
        ));
    }

    let keys_arg = match (keys_for.is_some(), unique_keys.len()) {
        (false, _) => String::new(),
        (true, 1) => ", KEYS_0".to_owned(),
        (true, _) => ", KEYS_TABLE[KEY_INDICES[index] as usize]".to_owned(),
    };
    let locale_ref = if use_pooled_locales {
        "&LOCALES[index]"
    } else {
        "LOCALES[index]"
    };
    source.push_str("pub fn initialize(registry: &mut crate::registry::Registry) {\n");
    source.push_str("    if LOCALES.is_empty() {\n        return;\n    }\n");
    source.push_str("    let mut aliases = Vec::new();\n");
    source.push_str("    for (index, line) in LOCALE_META.split('\\n').enumerate() {\n");
    source.push_str("        let mut parts = line.split('\\t');\n");
    source.push_str("        let locale = parts.next().unwrap();\n");
    source.push_str("        aliases.clear();\n");
    source.push_str("        aliases.extend(parts);\n");
    source.push_str(&format!(
        "        registry.add_compiled(locale, &aliases, {locale_ref}{keys_arg});\n"
    ));
    source.push_str("    }\n");
    source.push_str("}\n");
    fs::write(module, source)?;
    Ok(())
}
