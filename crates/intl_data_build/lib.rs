use ciborium::value::Value;
use formatjs_intl_data::{TAG_DEFLATE, TAG_DELETE, TAG_LAZY_MERGE, TAG_POOL_REF};
use icu_plurals::provider::PluralRulesData;
use serde::de::DeserializeOwned;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    error::Error,
    fs,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const POOL_MIN_BYTES: usize = 256;
const POOL_CHUNK_TARGET_BYTES: usize = 16 * 1024;
const POOL_MAX_DELTA_DEPTH: u8 = 4;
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
                                intern_maps(v, counts, pool_ids, pool_values, count)?;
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
                    intern_maps(v, counts, pool_ids, pool_values, parent_count)?;
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                intern_maps(item, counts, pool_ids, pool_values, 0)?;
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

    let mut out = Vec::new();
    for (k, tv) in target_entries {
        let pos = match (&base_text_index, k) {
            (Some(map), Value::Text(s)) => map.get(s.as_str()).copied(),
            _ => base_entries.iter().position(|(bk, _)| bk == k),
        };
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

fn pack_chunked_pool(entries: &[Vec<u8>]) -> Result<(Vec<u8>, Vec<u32>, Vec<u64>)> {
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by(|&a, &b| {
        let pa = &entries[a][..entries[a].len().min(16)];
        let pb = &entries[b][..entries[b].len().min(16)];
        pa.cmp(pb)
            .then(entries[a].len().cmp(&entries[b].len()))
            .then(a.cmp(&b))
    });

    let mut pool_blob = Vec::new();
    let mut chunk_offsets: Vec<u32> = vec![0];
    let mut entry_meta: Vec<u64> = vec![0; entries.len()];
    let mut chunk_buf: Vec<u8> = Vec::new();
    let mut chunk_id: usize = 0;

    let flush_chunk = |chunk_buf: &mut Vec<u8>,
                       pool_blob: &mut Vec<u8>,
                       chunk_offsets: &mut Vec<u32>|
     -> Result<()> {
        if chunk_buf.is_empty() {
            return Ok(());
        }
        let compressed = miniz_oxide::deflate::compress_to_vec(chunk_buf, DEFLATE_LEVEL);
        if compressed.len() < chunk_buf.len() {
            pool_blob.push(1);
            pool_blob.extend_from_slice(&compressed);
        } else {
            pool_blob.push(0);
            pool_blob.extend_from_slice(chunk_buf);
        }
        chunk_offsets.push(u32::try_from(pool_blob.len()).map_err(|_| "Pool exceeds 4 GiB")?);
        chunk_buf.clear();
        Ok(())
    };

    for idx in order {
        let entry = &entries[idx];
        if !chunk_buf.is_empty() && chunk_buf.len() + entry.len() > POOL_CHUNK_TARGET_BYTES {
            flush_chunk(&mut chunk_buf, &mut pool_blob, &mut chunk_offsets)?;
            chunk_id += 1;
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
    flush_chunk(&mut chunk_buf, &mut pool_blob, &mut chunk_offsets)?;

    Ok((pool_blob, chunk_offsets, entry_meta))
}

pub fn generate<T: DeserializeOwned>() -> Result<()> {
    generate_with_keys::<T>(None)
}

pub fn generate_with_keys<T: DeserializeOwned>(
    keys_for: Option<fn(&T) -> Vec<&str>>,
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
    let mut diffs: Vec<Value> = Vec::with_capacity(order.len());
    for (index, locale) in order.iter().enumerate() {
        let mut parent = find_parent(locale, &index_by_locale);
        let diff = match parent {
            Some(parent_idx) => diff_value(&full_values[parent_idx], &full_values[index]),
            None => {
                if let Some(en_idx) = en_index
                    && en_idx < index
                {
                    let candidate = diff_value(&full_values[en_idx], &full_values[index]);
                    let full_len = encode_cbor(&full_values[index])?.len();
                    let diff_len = encode_cbor(&candidate)?.len();
                    if diff_len * 100 < full_len * 90 {
                        parent = Some(en_idx);
                        candidate
                    } else {
                        full_values[index].clone()
                    }
                } else {
                    full_values[index].clone()
                }
            }
        };
        index_by_locale.insert(locale.clone(), index);
        parents.push(parent);
        diffs.push(diff);
    }

    let mut counts: HashMap<Vec<u8>, usize> = HashMap::new();
    for diff in &diffs {
        count_maps(diff, &mut counts)?;
    }
    counts.retain(|_, count| *count >= 2);

    let mut pool_ids: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut pool_values: Vec<Value> = Vec::new();
    for diff in &mut diffs {
        intern_maps(diff, &counts, &mut pool_ids, &mut pool_values, 0)?;
    }
    drop(counts);
    drop(pool_ids);

    let pool_entries = delta_encode_pool(&pool_values)?;
    drop(pool_values);

    let mut encoded_locales: Vec<Vec<u8>> = Vec::with_capacity(order.len());
    for diff in &diffs {
        encoded_locales.push(encode_maybe_deflate(diff)?);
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

    let mut unique_keys: Vec<Vec<String>> = Vec::new();
    let mut key_ids: HashMap<Vec<String>, usize> = HashMap::new();
    let mut locale_key_ids: Vec<u16> = Vec::with_capacity(order.len());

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
    source.push_str("pub fn initialize(registry: &mut crate::registry::Registry) {\n");
    source.push_str("    if LOCALES.is_empty() {\n        return;\n    }\n");
    source.push_str("    let mut aliases = Vec::new();\n");
    source.push_str("    for (index, line) in LOCALE_META.split('\\n').enumerate() {\n");
    source.push_str("        let mut parts = line.split('\\t');\n");
    source.push_str("        let locale = parts.next().unwrap();\n");
    source.push_str("        aliases.clear();\n");
    source.push_str("        aliases.extend(parts);\n");
    source.push_str(&format!(
        "        registry.add_compiled(locale, &aliases, LOCALES[index]{keys_arg});\n"
    ));
    source.push_str("    }\n");
    source.push_str("}\n");
    fs::write(module, source)?;
    Ok(())
}
