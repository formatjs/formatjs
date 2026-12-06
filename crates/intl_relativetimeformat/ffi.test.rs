use formatjs_intl_relativetimeformat::ffi::*;
use serde_json::{Value, json};
use std::{ptr, slice};
const EN: &str = include_str!(env!("FORMATJS_RELATIVE_EN"));
struct Registry(*mut RelativeRegistry);
impl Registry {
    fn new() -> Self {
        let mut out = ptr::null_mut();
        assert_eq!(unsafe { formatjs_relative_registry_create(&mut out) }, 0);
        assert!(!out.is_null());
        Self(out)
    }
    fn load(&self, data: &str) -> i32 {
        unsafe { formatjs_relative_registry_load(self.0, data.as_ptr(), data.len()) }
    }
    fn resolve(&self, request: Value) -> Result<Value, i32> {
        let request = request.to_string();
        let mut out = RelativeBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        let status =
            unsafe { formatjs_relative_resolve(self.0, request.as_ptr(), request.len(), &mut out) };
        if status != 0 {
            assert!(out.data.is_null());
            assert_eq!(out.len, 0);
            return Err(status);
        }
        Ok(serde_json::from_str(&unsafe { owned(out) }).unwrap())
    }
    fn create(&self, resolution: &Value, options: Value) -> Result<Handle, i32> {
        let request = json!({"resolution":resolution,"options":options}).to_string();
        let mut out = ptr::null_mut();
        let status =
            unsafe { formatjs_relative_create(self.0, request.as_ptr(), request.len(), &mut out) };
        if status == 0 {
            assert!(!out.is_null());
            Ok(Handle(out))
        } else {
            assert!(out.is_null());
            Err(status)
        }
    }
}
impl Drop for Registry {
    fn drop(&mut self) {
        unsafe {
            formatjs_relative_registry_destroy(self.0);
        }
    }
}
struct Handle(*mut RelativeHandle);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            formatjs_relative_destroy(self.0);
        }
    }
}
unsafe fn owned(value: RelativeBytes) -> String {
    let text =
        String::from_utf8(unsafe { slice::from_raw_parts(value.data, value.len) }.to_owned())
            .unwrap();
    unsafe {
        formatjs_relative_bytes_free(value);
    }
    text
}
impl Handle {
    fn raw(&self, query: Value) -> Result<String, i32> {
        let mut query = query;
        if let Some(unit) = query["unit"].as_str() {
            let units: Vec<u16> = unit.encode_utf16().collect();
            query["unit"] = json!(units);
        }
        let query = query.to_string();
        let mut out = RelativeBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        let status =
            unsafe { formatjs_relative_query(self.0, query.as_ptr(), query.len(), &mut out) };
        if status != 0 {
            assert!(out.data.is_null());
            assert_eq!(out.len, 0);
            return Err(status);
        }
        Ok(unsafe { owned(out) })
    }
    fn query(&self, query: Value) -> Result<Value, i32> {
        self.raw(query)
            .map(|text| serde_json::from_str(&text).unwrap())
    }
}
fn loaded() -> (Registry, Value) {
    let registry = Registry::new();
    assert_eq!(registry.load(EN), 0);
    let resolution = registry.resolve(json!({"locales":["en"]})).unwrap();
    (registry, resolution)
}

#[test]
fn abi_snapshot_can_outlive_the_registry() {
    let (registry, _) = loaded();
    let request = br#"{"locales":["en"]}"#;
    let mut snapshot = ptr::null_mut();
    assert_eq!(
        unsafe {
            formatjs_relative_resolve_snapshot(
                registry.0,
                request.as_ptr(),
                request.len(),
                &mut snapshot,
            )
        },
        0
    );
    drop(registry);
    let options = b"{}";
    let mut model = ptr::null_mut();
    let status = unsafe {
        formatjs_relative_create_from_snapshot(
            snapshot,
            options.as_ptr(),
            options.len(),
            &mut model,
        )
    };
    unsafe { formatjs_relative_snapshot_destroy(snapshot) };
    assert_eq!(status, 0);
    let model = Handle(model);
    let result = model
        .raw(json!({"method":"format","value":"2","unit":"day"}))
        .unwrap();
    assert_eq!(
        serde_json::from_str::<String>(&result).unwrap(),
        "in 2 days"
    );
}
#[test]
fn abi_reads_fields_after_resolution_and_owns_records_after_registry_release() {
    let (registry, resolution) = loaded();
    let old = registry.create(&resolution, json!({})).ok().unwrap();
    let arab = registry
        .resolve(json!({"locales":["en-u-nu-arab"]}))
        .unwrap();
    {
        let mut pack: Value = serde_json::from_str(EN).unwrap();
        pack["data"]["day"]["future"]["other"] = json!("later {0} days");
        assert_eq!(registry.load(&pack.to_string()), 0);
    }
    let new = registry.create(&arab, json!({})).ok().unwrap();
    drop(registry);
    let query = json!({"method":"format","value":"2","unit":"days"});
    assert_eq!(old.query(query.clone()).unwrap(), json!("in 2 days"));
    assert_eq!(new.query(query).unwrap(), json!("later ٢ days"));
    assert_eq!(
        new.query(json!({"method":"resolvedOptions"})).unwrap(),
        json!({"locale":"en-u-nu-arab","style":"long","numeric":"always","numberingSystem":"arab"})
    );
}
#[test]
fn abi_parts_keep_property_order_and_named_forms_omit_unit() {
    let (registry, resolution) = loaded();
    let model = registry.create(&resolution, json!({})).ok().unwrap();
    assert_eq!(
        model
            .raw(json!({"method":"formatToParts","value":"2","unit":"day"}))
            .unwrap(),
        r#"[{"type":"literal","value":"in "},{"type":"integer","value":"2","unit":"day"},{"type":"literal","value":" days"}]"#
    );
    let auto = registry
        .create(&resolution, json!({"numeric":"auto"}))
        .ok()
        .unwrap();
    assert_eq!(
        auto.query(json!({"method":"formatToParts","value":"-0","unit":"day"}))
            .unwrap(),
        json!([{"type":"literal","value":"today"}])
    );
    assert_eq!(
        model
            .query(json!({"method":"format","value":"-0","unit":"day"}))
            .unwrap(),
        json!("0 days ago")
    );
    assert_eq!(
        model
            .query(json!({"method":"format","value":"1e+21","unit":"seconds"}))
            .unwrap(),
        json!("in 1,000,000,000,000,000,000,000 seconds")
    );
}
#[test]
fn direct_format_preserves_negative_zero_and_rejects_unpaired_unit() {
    let (registry, resolution) = loaded();
    let model = registry.create(&resolution, json!({})).unwrap();
    let unit: Vec<u16> = "day".encode_utf16().collect();
    let mut out = RelativeBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe {
            formatjs_relative_format(
                model.0,
                b"-0".as_ptr(),
                2,
                unit.as_ptr(),
                unit.len(),
                &mut out,
            )
        },
        0
    );
    assert_eq!(unsafe { owned(out) }, "0 days ago");
    let invalid = [0xd800];
    let mut out = RelativeBytes {
        data: ptr::dangling_mut(),
        len: 99,
    };
    assert_eq!(
        unsafe {
            formatjs_relative_format(model.0, b"1".as_ptr(), 1, invalid.as_ptr(), 1, &mut out)
        },
        1
    );
    assert!(out.data.is_null());
    assert_eq!(out.len, 0);
    assert_eq!(
        unsafe {
            formatjs_relative_format(
                model.0,
                b"1".as_ptr(),
                1,
                invalid.as_ptr(),
                isize::MAX as usize,
                &mut out,
            )
        },
        2
    );
    assert!(out.data.is_null());
}
#[test]
fn direct_parts_match_query_and_preserve_error_statuses() {
    let (registry, resolution) = loaded();
    for options in [json!({}), json!({"numeric":"auto","style":"narrow"})] {
        let model = registry.create(&resolution, options).unwrap();
        for (value, unit) in [
            ("-0", vec![100, 97, 121]),
            ("-1234.5", "days".encode_utf16().collect()),
            ("1e+21", "seconds".encode_utf16().collect()),
            ("-1", "day".encode_utf16().collect()),
            ("Infinity", "day".encode_utf16().collect()),
            ("1", vec![0xd800]),
            ("1", vec![]),
            ("1", "milliseconds".encode_utf16().collect()),
        ] {
            let expected = model.query(json!({"method":"formatToParts","value":value,"unit":unit}));
            let mut out = RelativeBytes {
                data: ptr::dangling_mut(),
                len: 99,
            };
            let status = unsafe {
                formatjs_relative_format_to_parts(
                    model.0,
                    value.as_ptr(),
                    value.len(),
                    unit.as_ptr(),
                    unit.len(),
                    &mut out,
                )
            };
            if status == 0 {
                let actual: Value = serde_json::from_str(&unsafe { owned(out) }).unwrap();
                assert_eq!(Ok(actual), expected, "{value} {unit:?}");
            } else {
                assert_eq!(expected, Err(status), "{value} {unit:?}");
                assert!(out.data.is_null());
                assert_eq!(out.len, 0);
            }
        }
        let mut out = RelativeBytes {
            data: ptr::dangling_mut(),
            len: 99,
        };
        assert_eq!(
            unsafe {
                formatjs_relative_format_to_parts(
                    model.0,
                    b"1".as_ptr(),
                    1,
                    ptr::null(),
                    1,
                    &mut out,
                )
            },
            2
        );
        assert!(out.data.is_null());
        assert_eq!(out.len, 0);
        assert_eq!(
            unsafe {
                formatjs_relative_format_to_parts(
                    model.0,
                    b"1".as_ptr(),
                    1,
                    ptr::null(),
                    0,
                    ptr::null_mut(),
                )
            },
            2
        );
    }
}
#[test]
fn abi_errors_leave_outputs_empty_and_reject_invalid_options() {
    let registry = Registry::new();
    assert_eq!(registry.resolve(json!({"locales":["en"]})), Err(1));
    assert_eq!(registry.load(EN), 0);
    let resolution = registry.resolve(json!({"locales":["en"]})).unwrap();
    for options in [json!({"style":"bad"}), json!({"numeric":"bad"})] {
        assert_eq!(registry.create(&resolution, options).err(), Some(1));
    }
    let model = registry.create(&resolution, json!({})).ok().unwrap();
    for query in [
        json!({"method":"format","value":"NaN","unit":"day"}),
        json!({"method":"format","value":"Infinity","unit":"day"}),
        json!({"method":"formatToParts","value":"1","unit":"DAY"}),
    ] {
        assert_eq!(model.query(query), Err(1));
    }
    assert_eq!(
        model.query(json!({"method":"format","value":"1","unit":[55296]})),
        Err(1)
    );
    assert_eq!(
        model.query(json!({"method":"format","value":"1","unit":[65536]})),
        Err(2)
    );
    assert_eq!(model.query(json!({"method":"unknown"})), Err(2));
    assert_eq!(
        model.query(json!({"method":"format","value":1,"unit":"day"})),
        Err(2)
    );
    let mut out = RelativeBytes {
        data: ptr::dangling_mut(),
        len: 42,
    };
    assert_eq!(
        unsafe { formatjs_relative_query(ptr::null(), ptr::null(), 0, &mut out) },
        2
    );
    assert!(out.data.is_null());
    assert_eq!(out.len, 0);
    assert_eq!(
        unsafe { formatjs_relative_query(model.0, ptr::null(), usize::MAX, &mut out) },
        2
    );
    let invalid = [0xff];
    assert_eq!(
        unsafe { formatjs_relative_query(model.0, invalid.as_ptr(), 1, &mut out) },
        2
    );
    assert!(out.data.is_null());
    assert_eq!(out.len, 0);
    assert_eq!(
        unsafe { formatjs_relative_registry_create(ptr::null_mut()) },
        2
    );
}
#[test]
fn abi_supported_locales_and_failed_load_preserve_registry_state() {
    let (registry, resolution) = loaded();
    assert_eq!(
        registry.load(r#"{"formatVersion":1,"locale":"fr","data":{}}"#),
        1
    );
    let input = json!(["en-US-u-nu-arab", "fr", "EN-us-u-nu-arab"]).to_string();
    let mut out = RelativeBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe { formatjs_relative_supported(registry.0, input.as_ptr(), input.len(), &mut out) },
        0
    );
    assert_eq!(
        serde_json::from_str::<Value>(&unsafe { owned(out) }).unwrap(),
        json!(["en-US-u-nu-arab"])
    );
    assert_eq!(
        registry
            .create(&resolution, json!({}))
            .ok()
            .unwrap()
            .query(json!({"method":"format","value":"1","unit":"day"}))
            .unwrap(),
        json!("in 1 day")
    );
}

#[test]
fn numeric_entry_points_match_js_number_text_and_error_statuses() {
    let (registry, resolution) = loaded();
    let unit: Vec<u16> = "day".encode_utf16().collect();
    for options in [json!({}), json!({"numeric":"auto","style":"narrow"})] {
        let model = registry.create(&resolution, options).unwrap();
        for (value, text) in [
            (0.0, "0"),
            (-0.0, "-0"),
            (1.0, "1"),
            (-1.0, "-1"),
            (1.2345, "1.2345"),
            (1.2345000000000002, "1.2345000000000002"),
            (1.2344999999999997, "1.2344999999999997"),
            (-1234.5, "-1234.5"),
            (1e-6, "0.000001"),
            (1e-7, "1e-7"),
            (1e20, "100000000000000000000"),
            (1e21, "1e+21"),
            (f64::from_bits(1), "5e-324"),
            (-f64::from_bits(1), "-5e-324"),
            (f64::MIN_POSITIVE, "2.2250738585072014e-308"),
            (f64::MAX, "1.7976931348623157e+308"),
            (f64::NAN, "NaN"),
            (f64::INFINITY, "Infinity"),
            (f64::NEG_INFINITY, "-Infinity"),
        ] {
            for parts in [false, true] {
                let mut legacy = RelativeBytes {
                    data: ptr::dangling_mut(),
                    len: 99,
                };
                let mut numeric = RelativeBytes {
                    data: ptr::dangling_mut(),
                    len: 99,
                };
                let old = if parts {
                    formatjs_relative_format_to_parts
                } else {
                    formatjs_relative_format
                };
                let new = if parts {
                    formatjs_relative_format_to_parts_number
                } else {
                    formatjs_relative_format_number
                };
                let expected = unsafe {
                    old(
                        model.0,
                        text.as_ptr(),
                        text.len(),
                        unit.as_ptr(),
                        unit.len(),
                        &mut legacy,
                    )
                };
                let actual =
                    unsafe { new(model.0, value, unit.as_ptr(), unit.len(), &mut numeric) };
                assert_eq!(actual, expected, "{text}: parts={parts}");
                if actual == 0 {
                    assert_eq!(
                        unsafe { owned(numeric) },
                        unsafe { owned(legacy) },
                        "{text}: parts={parts}"
                    );
                } else {
                    assert!(numeric.data.is_null() && legacy.data.is_null());
                    assert_eq!((numeric.len, legacy.len), (0, 0));
                }
            }
        }
        for call in [
            formatjs_relative_format_number,
            formatjs_relative_format_to_parts_number,
        ] {
            let invalid = [0xd800];
            let mut out = RelativeBytes {
                data: ptr::dangling_mut(),
                len: 99,
            };
            assert_eq!(
                unsafe { call(model.0, 1.0, invalid.as_ptr(), invalid.len(), &mut out) },
                1
            );
            assert!(out.data.is_null() && out.len == 0);
            assert_eq!(
                unsafe {
                    call(
                        model.0,
                        f64::NAN,
                        invalid.as_ptr(),
                        isize::MAX as usize,
                        &mut out,
                    )
                },
                2
            );
            assert!(out.data.is_null() && out.len == 0);
            assert_eq!(
                unsafe { call(ptr::null(), 1.0, unit.as_ptr(), unit.len(), &mut out) },
                2
            );
            assert!(out.data.is_null() && out.len == 0);
            assert_eq!(
                unsafe { call(model.0, 1.0, unit.as_ptr(), unit.len(), ptr::null_mut()) },
                2
            );
        }
    }
}

#[test]
fn typed_create_and_packed_parts_match_json_bridge() {
    let (registry, _) = loaded();
    let locale = RelativeLocaleSlice {
        data: b"en".as_ptr(),
        len: 2,
    };
    let mut default_handle = ptr::null_mut();
    assert_eq!(
        unsafe {
            formatjs_relative_create_default_typed(registry.0, &locale, 1, &mut default_handle)
        },
        0
    );
    let default_model = Handle(default_handle);

    let mut snapshot = ptr::null_mut();
    assert_eq!(
        unsafe {
            formatjs_relative_resolve_snapshot_typed(
                registry.0,
                &locale,
                1,
                false,
                ptr::null(),
                0,
                &mut snapshot,
            )
        },
        0
    );
    let mut custom_handle = ptr::null_mut();
    // style=1 (short), numeric=1 (auto)
    assert_eq!(
        unsafe { formatjs_relative_create_from_snapshot_typed(snapshot, 1, 1, &mut custom_handle) },
        0
    );
    unsafe { formatjs_relative_snapshot_destroy(snapshot) };
    let custom_model = Handle(custom_handle);

    let unit: Vec<u16> = "day".encode_utf16().collect();
    for (model, val) in [(&default_model, 2.0_f64), (&custom_model, -1.0_f64)] {
        let mut raw_fmt = RelativeBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(
            unsafe {
                formatjs_relative_format_number(
                    model.0,
                    val,
                    unit.as_ptr(),
                    unit.len(),
                    &mut raw_fmt,
                )
            },
            0
        );
        let fmt = unsafe { owned(raw_fmt) };
        let expected_fmt = model
            .query(json!({"method":"format","value":val.to_string(),"unit":"day"}))
            .unwrap();
        assert_eq!(json!(fmt), expected_fmt);

        let mut packed = RelativeBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(
            unsafe {
                formatjs_relative_format_to_parts_number_packed(
                    model.0,
                    val,
                    unit.as_ptr(),
                    unit.len(),
                    &mut packed,
                )
            },
            0
        );
        let bytes = unsafe { slice::from_raw_parts(packed.data, packed.len) };
        let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
        let mut pos = 4usize;
        let mut decoded = Vec::with_capacity(count);
        for _ in 0..count {
            let type_len = bytes[pos] as usize;
            let unit_len = bytes[pos + 1] as usize;
            let val_len = u32::from_le_bytes(bytes[pos + 2..pos + 6].try_into().unwrap()) as usize;
            pos += 6;
            let kind = std::str::from_utf8(&bytes[pos..pos + type_len]).unwrap();
            pos += type_len;
            let u = std::str::from_utf8(&bytes[pos..pos + unit_len]).unwrap();
            pos += unit_len;
            let v = std::str::from_utf8(&bytes[pos..pos + val_len]).unwrap();
            pos += val_len;
            if unit_len > 0 {
                decoded.push(json!({"type": kind, "value": v, "unit": u}));
            } else {
                decoded.push(json!({"type": kind, "value": v}));
            }
        }
        assert_eq!(pos, bytes.len());
        unsafe { formatjs_relative_bytes_free(packed) };
        let expected_parts = model
            .query(json!({"method":"formatToParts","value":val.to_string(),"unit":"day"}))
            .unwrap();
        assert_eq!(Value::Array(decoded), expected_parts);
    }
}

#[test]
fn typed_resolved_options_and_supported_typed_match_json_bridge() {
    let (registry, resolution) = loaded();
    let model = registry
        .create(&resolution, json!({"style":"short","numeric":"auto"}))
        .unwrap();
    let mut resolved: RelativeResolvedOptions = unsafe { std::mem::zeroed() };
    assert_eq!(
        unsafe { formatjs_relative_resolved_options(ptr::null(), &mut resolved) },
        2
    );
    assert_eq!(
        unsafe { formatjs_relative_resolved_options(model.0, ptr::null_mut()) },
        2
    );
    assert_eq!(
        unsafe { formatjs_relative_resolved_options(model.0, &mut resolved) },
        0
    );
    let loc = unsafe {
        std::str::from_utf8(slice::from_raw_parts(
            resolved.locale_ptr,
            resolved.locale_len,
        ))
        .unwrap()
    };
    let ns = unsafe {
        std::str::from_utf8(slice::from_raw_parts(
            resolved.numbering_system_ptr,
            resolved.numbering_system_len,
        ))
        .unwrap()
    };
    assert_eq!(loc, "en");
    assert_eq!(ns, "latn");
    assert_eq!(resolved.style, 1); // short
    assert_eq!(resolved.numeric, 1); // auto

    let req = [
        RelativeLocaleSlice {
            data: b"en-US".as_ptr(),
            len: 5,
        },
        RelativeLocaleSlice {
            data: b"zz".as_ptr(),
            len: 2,
        },
    ];
    let mut flags = [9u8; 2];
    assert_eq!(
        unsafe {
            formatjs_relative_supported_typed(
                registry.0,
                req.as_ptr(),
                req.len(),
                true,
                flags.as_mut_ptr(),
            )
        },
        0
    );
    assert_eq!(flags, [1, 0]);
    assert_eq!(
        unsafe {
            formatjs_relative_supported_typed(
                registry.0,
                req.as_ptr(),
                req.len(),
                false,
                flags.as_mut_ptr(),
            )
        },
        0
    );
    assert_eq!(flags, [1, 0]);
    assert_eq!(
        unsafe {
            formatjs_relative_supported_typed(registry.0, ptr::null(), 0, false, ptr::null_mut())
        },
        0
    );
    assert_eq!(
        unsafe {
            formatjs_relative_supported_typed(
                ptr::null(),
                req.as_ptr(),
                1,
                false,
                flags.as_mut_ptr(),
            )
        },
        2
    );
}
