use ciborium::Value;
use formatjs_intl_data::{
    Compiled, Data, Pool, TAG_DEFLATE, TAG_DELETE, TAG_POOL_REF, decode, expand_and_deserialize,
    refresh_locale_data,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, RwLock},
};

fn cbor_bytes(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    ciborium::into_writer(value, &mut out).unwrap();
    out
}

fn deflate_cbor(value: &Value) -> Vec<u8> {
    let raw = cbor_bytes(value);
    let compressed = miniz_oxide::deflate::compress_to_vec(&raw, 6);
    cbor_bytes(&Value::Tag(TAG_DEFLATE, Box::new(Value::Bytes(compressed))))
}

static NUMBERS: Compiled<RwLock<Vec<u32>>> = Compiled::new(&[0x81, 0x01]);

#[test]
fn compiled_bytes_share_records_only_within_one_registry() {
    let first = Data::compiled(&NUMBERS);
    let alias = first.clone();
    let second = Data::compiled(&NUMBERS);
    let original = first.get().unwrap();
    original.write().unwrap().push(2);
    assert!(Arc::ptr_eq(&original, &alias.get().unwrap()));
    assert_eq!(*alias.get().unwrap().read().unwrap(), vec![1, 2]);
    assert_eq!(*second.get().unwrap().read().unwrap(), vec![1]);
}

#[test]
fn malformed_truncated_and_trailing_records_reject() {
    for bytes in [&[0xff][..], &[0x82, 0x01][..], &[0x81, 0x01, 0x00][..]] {
        assert!(decode::<Vec<u32>>(bytes).is_err());
    }
    assert_eq!(decode::<Vec<u32>>(&[0x81, 0x01]).unwrap(), vec![1]);
}

#[test]
fn reloading_a_pack_refreshes_only_its_undecoded_aliases() {
    static UNDECODABLE: Compiled<Vec<u32>> = Compiled::new(&[0xff]);
    let pack = Data::compiled(&UNDECODABLE);
    let mut locales = BTreeMap::from([
        ("aa-DJ".to_owned(), pack.clone()),
        ("aa".to_owned(), pack),
        ("aa-ET".to_owned(), Data::compiled(&UNDECODABLE)),
    ]);
    let replacement = Data::Owned(Arc::new(vec![2]));
    refresh_locale_data(&mut locales, "aa-DJ", &replacement);
    assert_eq!(*locales["aa"].get().unwrap(), [2]);
    assert_eq!(*locales["aa-DJ"].get().unwrap(), [2]);
    assert!(locales["aa-ET"].get().is_err());
}

#[test]
fn decode_inflates_deflate_envelope_and_rejects_corrupt_stream() {
    let val = Value::Array(vec![Value::Integer(1.into()), Value::Integer(42.into())]);
    let bytes = deflate_cbor(&val);
    assert_eq!(decode::<Vec<u32>>(&bytes).unwrap(), vec![1, 42]);

    let bad = cbor_bytes(&Value::Tag(
        TAG_DEFLATE,
        Box::new(Value::Bytes(vec![0xff, 0xff, 0xff])),
    ));
    assert!(decode::<Vec<u32>>(&bad).is_err());
}

#[test]
fn parent_diff_merges_deletes_and_expands_nested_pool_refs() {
    let map = |entries: Vec<(&str, Value)>| -> Value {
        Value::Map(
            entries
                .into_iter()
                .map(|(k, v)| (Value::Text(k.to_owned()), v))
                .collect(),
        )
    };
    let pool_ref = |idx: u32| Value::Tag(TAG_POOL_REF, Box::new(Value::Integer(idx.into())));

    // Pool entry 0: inner shared map
    let e0 = deflate_cbor(&map(vec![("leaf", Value::Text("shared".into()))]));
    // Pool entry 1: outer map referencing pool entry 0
    let e1 = cbor_bytes(&map(vec![
        ("inner", pool_ref(0)),
        ("keep", Value::Text("base".into())),
        ("drop_me", Value::Text("gone".into())),
    ]));
    // Pool entry 2: pooled patch map
    let e2 = deflate_cbor(&map(vec![
        ("keep", Value::Text("overridden".into())),
        ("drop_me", Value::Tag(TAG_DELETE, Box::new(Value::Null))),
    ]));

    let mut blob = Vec::new();
    let mut offsets = vec![0u32];
    for entry in [&e0, &e1, &e2] {
        blob.extend_from_slice(entry);
        offsets.push(blob.len() as u32);
    }
    let pool: &'static Pool = Box::leak(Box::new(Pool::new(
        Box::leak(blob.into_boxed_slice()),
        Box::leak(offsets.into_boxed_slice()),
    )));

    let parent_bytes: &'static [u8] = Box::leak(
        deflate_cbor(&map(vec![
            ("section", pool_ref(1)),
            ("unchanged", Value::Text("from_parent".into())),
        ]))
        .into_boxed_slice(),
    );
    let child_bytes: &'static [u8] = Box::leak(
        deflate_cbor(&map(vec![
            ("section", pool_ref(2)),
            ("added", Value::Text("from_child".into())),
        ]))
        .into_boxed_slice(),
    );

    type Rec = BTreeMap<String, Value>;
    let parent: &'static Compiled<Rec> = Box::leak(Box::new(Compiled::with_context(
        parent_bytes,
        None,
        Some(pool),
    )));
    let child: &'static Compiled<Rec> = Box::leak(Box::new(Compiled::with_context(
        child_bytes,
        Some(parent),
        Some(pool),
    )));

    let decoded = Data::compiled(child).get().unwrap();
    assert_eq!(
        decoded.get("unchanged"),
        Some(&Value::Text("from_parent".into()))
    );
    assert_eq!(
        decoded.get("added"),
        Some(&Value::Text("from_child".into()))
    );
    let section = match decoded.get("section") {
        Some(Value::Map(entries)) => entries,
        other => panic!("expected map, got {other:?}"),
    };
    let section_map: BTreeMap<String, Value> = section
        .iter()
        .map(|(k, v)| (k.as_text().unwrap().to_owned(), v.clone()))
        .collect();
    assert_eq!(
        section_map.get("keep"),
        Some(&Value::Text("overridden".into()))
    );
    assert!(!section_map.contains_key("drop_me"));
    assert_eq!(
        section_map.get("inner"),
        Some(&map(vec![("leaf", Value::Text("shared".into()))]))
    );
}

#[test]
fn invalid_pool_refs_and_cycles_error() {
    let pool_ref = |idx: u32| Value::Tag(TAG_POOL_REF, Box::new(Value::Integer(idx.into())));
    let self_ref = cbor_bytes(&pool_ref(0));
    let len = self_ref.len() as u32;
    let pool: &'static Pool = Box::leak(Box::new(Pool::new(
        Box::leak(self_ref.into_boxed_slice()),
        Box::leak(vec![0u32, len].into_boxed_slice()),
    )));

    let cyclic_bytes: &'static [u8] = Box::leak(cbor_bytes(&pool_ref(0)).into_boxed_slice());
    let cyclic: &'static Compiled<Value> = Box::leak(Box::new(Compiled::with_context(
        cyclic_bytes,
        None,
        Some(pool),
    )));
    assert!(Data::compiled(cyclic).get().is_err());

    let oob_bytes: &'static [u8] = Box::leak(cbor_bytes(&pool_ref(99)).into_boxed_slice());
    let oob: &'static Compiled<Value> = Box::leak(Box::new(Compiled::with_context(
        oob_bytes,
        None,
        Some(pool),
    )));
    assert!(Data::compiled(oob).get().is_err());
}

#[test]
fn resolve_unexpanded_defers_pool_expansion_for_extracted_sections() {
    let map = |entries: Vec<(&str, Value)>| -> Value {
        Value::Map(
            entries
                .into_iter()
                .map(|(k, v)| (Value::Text(k.to_owned()), v))
                .collect(),
        )
    };
    let pool_ref = |idx: u32| Value::Tag(TAG_POOL_REF, Box::new(Value::Integer(idx.into())));

    let e0 = deflate_cbor(&map(vec![("nested", Value::Text("lazy_val".into()))]));
    let e1 = deflate_cbor(&map(vec![("eager", Value::Text("fast_val".into()))]));

    let mut blob = Vec::new();
    let mut offsets = vec![0u32];
    for entry in [&e0, &e1] {
        blob.extend_from_slice(entry);
        offsets.push(blob.len() as u32);
    }
    let pool: &'static Pool = Box::leak(Box::new(Pool::new(
        Box::leak(blob.into_boxed_slice()),
        Box::leak(offsets.into_boxed_slice()),
    )));

    let parent_bytes: &'static [u8] = Box::leak(
        deflate_cbor(&map(vec![("deferred", pool_ref(0)), ("kept", pool_ref(1))]))
            .into_boxed_slice(),
    );
    let parent: &'static Compiled<BTreeMap<String, Value>> = Box::leak(Box::new(
        Compiled::with_context(parent_bytes, None, Some(pool)),
    ));

    let unexpanded = parent.resolve_unexpanded().unwrap();
    let Value::Map(entries) = unexpanded else {
        panic!("expected map");
    };
    let mut deferred = None;
    let mut kept = None;
    for (k, v) in entries {
        match k.as_text() {
            Some("deferred") => deferred = Some(v),
            Some("kept") => kept = Some(v),
            _ => {}
        }
    }
    // Deferred entry is still an unexpanded pool ref until explicitly expanded.
    assert!(matches!(deferred, Some(Value::Tag(TAG_POOL_REF, _))));
    let deferred_map: BTreeMap<String, String> =
        expand_and_deserialize(deferred.unwrap(), parent.pool()).unwrap();
    assert_eq!(
        deferred_map.get("nested").map(String::as_str),
        Some("lazy_val")
    );

    let kept_map: BTreeMap<String, String> =
        expand_and_deserialize(kept.unwrap(), parent.pool()).unwrap();
    assert_eq!(kept_map.get("eager").map(String::as_str), Some("fast_val"));
}

#[test]
fn resolve_unexpanded_defers_patched_pool_refs() {
    let map = |pairs: Vec<(&str, Value)>| {
        Value::Map(
            pairs
                .into_iter()
                .map(|(k, v)| (Value::Text(k.into()), v))
                .collect(),
        )
    };
    let pool_ref = |idx: u32| Value::Tag(TAG_POOL_REF, Box::new(Value::Integer(idx.into())));
    let delete = || Value::Tag(TAG_DELETE, Box::new(Value::Null));

    // Pool entry 0: base calendar map; entry 1: invalid bytes to prove untouched pool ref isn't decoded.
    let e0 = deflate_cbor(&map(vec![
        ("a", Value::Text("parent_a".into())),
        ("b", Value::Text("parent_b".into())),
        ("c", Value::Text("parent_c".into())),
    ]));
    let e1 = vec![0xffu8, 0xffu8]; // Invalid CBOR: must not be decoded when untouched!

    let mut blob = Vec::new();
    let mut offsets = vec![0u32];
    for entry in [&e0, &e1] {
        blob.extend_from_slice(entry);
        offsets.push(blob.len() as u32);
    }
    let pool: &'static Pool = Box::leak(Box::new(Pool::new(
        Box::leak(blob.into_boxed_slice()),
        Box::leak(offsets.into_boxed_slice()),
    )));

    let parent_bytes: &'static [u8] = Box::leak(
        deflate_cbor(&map(vec![
            ("gregory", pool_ref(0)),
            ("unused", pool_ref(1)),
        ]))
        .into_boxed_slice(),
    );
    let child_bytes: &'static [u8] = Box::leak(
        deflate_cbor(&map(vec![
            (
                "gregory",
                map(vec![("b", Value::Text("child_b".into())), ("c", delete())]),
            ),
            ("unused", map(vec![("x", Value::Text("override".into()))])),
        ]))
        .into_boxed_slice(),
    );
    let parent: &'static Compiled<BTreeMap<String, Value>> = Box::leak(Box::new(
        Compiled::with_context(parent_bytes, None, Some(pool)),
    ));
    let child: &'static Compiled<BTreeMap<String, Value>> = Box::leak(Box::new(
        Compiled::with_context(child_bytes, Some(parent), Some(pool)),
    ));

    // resolve_unexpanded must succeed even though `unused` points to invalid CBOR pool entry 1.
    let unexpanded = child.resolve_unexpanded().unwrap();
    let Value::Map(entries) = unexpanded else {
        panic!("expected map");
    };
    let mut gregory = None;
    let mut unused = None;
    for (k, v) in entries {
        match k.as_text() {
            Some("gregory") => gregory = Some(v),
            Some("unused") => unused = Some(v),
            _ => {}
        }
    }
    assert!(unused.is_some());
    let gregory = gregory.unwrap();
    assert!(pool.resolve_one(&gregory).unwrap().is_some());
    let expanded: BTreeMap<String, String> = expand_and_deserialize(gregory, child.pool()).unwrap();
    assert_eq!(expanded.get("a").map(String::as_str), Some("parent_a"));
    assert_eq!(expanded.get("b").map(String::as_str), Some("child_b"));
    assert!(!expanded.contains_key("c"));
}

#[test]
fn chunked_pool_locales_resolve_parent_chain_and_filter() {
    let map = |entries: Vec<(&str, Value)>| {
        Value::Map(
            entries
                .into_iter()
                .map(|(k, v)| (Value::Text(k.into()), v))
                .collect(),
        )
    };
    let pool_ref = |id: u64| Value::Tag(TAG_POOL_REF, Box::new(Value::Integer(id.into())));
    let delete = || Value::Tag(TAG_DELETE, Box::new(Value::Null));

    // Entry 0: shared pool sub-map; Entry 1: parent locale; Entry 2: child locale.
    let entries = [
        cbor_bytes(&map(vec![
            ("x", Value::Text("shared_x".into())),
            ("y", Value::Text("shared_y".into())),
        ])),
        cbor_bytes(&map(vec![
            ("shared", pool_ref(0)),
            ("keep", Value::Text("from_parent".into())),
            ("drop_me", Value::Text("gone".into())),
            ("skip_me", Value::Text("ignored".into())),
        ])),
        cbor_bytes(&map(vec![
            ("keep", Value::Text("from_child".into())),
            ("drop_me", delete()),
        ])),
    ];

    let mut raw_chunk = Vec::new();
    let mut meta = Vec::new();
    for entry in &entries {
        let start = raw_chunk.len();
        raw_chunk.extend_from_slice(entry);
        meta.push(((start as u64) << 24) | (entry.len() as u64));
    }
    let compressed = miniz_oxide::deflate::compress_to_vec(&raw_chunk, 6);
    let mut blob = Vec::with_capacity(1 + compressed.len());
    blob.push(1);
    blob.extend_from_slice(&compressed);
    let chunk_offsets = vec![0u32, blob.len() as u32];
    let locale_parents = vec![u32::MAX, 1u32];

    let pool: &'static Pool = Box::leak(Box::new(Pool::new_chunked_with_locales(
        Box::leak(blob.into_boxed_slice()),
        Box::leak(chunk_offsets.into_boxed_slice()),
        Box::leak(meta.into_boxed_slice()),
        1,
        Box::leak(locale_parents.into_boxed_slice()),
    )));
    let child: Compiled<BTreeMap<String, Value>> = Compiled::from_pool(2, pool);

    let full = child.decode_owned().unwrap();
    assert_eq!(
        full.get("keep").and_then(Value::as_text),
        Some("from_child")
    );
    assert!(!full.contains_key("drop_me"));
    let shared = full.get("shared").unwrap().as_map().unwrap();
    assert_eq!(shared.len(), 2);

    let mut filter = |path: &[&str]| match path {
        ["skip_me"] => formatjs_intl_data::KeyAction::Skip,
        _ => formatjs_intl_data::KeyAction::DecodeAll,
    };
    let filtered = child.resolve_filtered(&mut filter).unwrap();
    let filtered_map = filtered.as_map().unwrap();
    assert!(
        !filtered_map
            .iter()
            .any(|(k, _)| k.as_text() == Some("skip_me"))
    );
}
