use formatjs_intl_displaynames::ffi::*;
use serde_json::{Value, json};
use std::{ptr, slice};

fn pack(name: &str) -> String {
    let language = json!({"long":{"en":name},"short":{},"narrow":{}});
    let empty = json!({"long":{},"short":{},"narrow":{}});
    json!({"formatVersion":1,"locale":"en","data":{"types":{"language":{"dialect":language,"standard":language},"region":empty,"script":empty,"currency":empty,"calendar":empty,"dateTimeField":empty},"patterns":{"locale":"{0} ({1})"}}}).to_string()
}
fn empty() -> DisplayBytes {
    DisplayBytes {
        data: ptr::null_mut(),
        len: 0,
    }
}
unsafe fn decoded(bytes: DisplayBytes) -> Value {
    let result =
        serde_json::from_slice(unsafe { slice::from_raw_parts(bytes.data, bytes.len) }).unwrap();
    unsafe { formatjs_display_bytes_free(bytes) };
    result
}

#[test]
fn owned_instances_survive_replacement_and_registry_destruction() {
    unsafe {
        let mut registry = ptr::null_mut();
        assert_eq!(formatjs_display_registry_create(&mut registry), 0);
        let source = pack("English");
        assert_eq!(
            formatjs_display_registry_load(registry, source.as_ptr(), source.len()),
            0
        );
        drop(source);
        let options = br#"{"type":"language","fallback":"none"}"#;
        let mut handle = ptr::null_mut();
        assert_eq!(
            formatjs_display_create(
                registry,
                b"en".as_ptr(),
                2,
                options.as_ptr(),
                options.len(),
                &mut handle
            ),
            0
        );
        let source = pack("changed");
        assert_eq!(
            formatjs_display_registry_load(registry, source.as_ptr(), source.len()),
            0
        );
        formatjs_display_registry_destroy(registry);
        for (query, expected) in [
            (r#"{"method":"of","code":[101,110]}"#, json!("English")),
            (r#"{"method":"of","code":[122,122]}"#, Value::Null),
            (
                r#"{"method":"resolvedOptions"}"#,
                json!({"locale":"en","style":"long","type":"language","fallback":"none","languageDisplay":"dialect"}),
            ),
        ] {
            let mut out = empty();
            assert_eq!(
                formatjs_display_query(handle, query.as_ptr(), query.len(), &mut out),
                0
            );
            assert_eq!(decoded(out), expected);
        }
        formatjs_display_destroy(handle);
    }
}

#[test]
fn malformed_utf16_is_a_range_error_and_invalid_abi_clears_output() {
    unsafe {
        let mut registry = ptr::null_mut();
        assert_eq!(formatjs_display_registry_create(&mut registry), 0);
        assert_eq!(
            formatjs_display_registry_load(registry, [255].as_ptr(), 1),
            2
        );
        let source = pack("English");
        assert_eq!(
            formatjs_display_registry_load(registry, source.as_ptr(), source.len()),
            0
        );
        let mut handle = ptr::null_mut();
        assert_eq!(
            formatjs_display_create(registry, b"en".as_ptr(), 2, b"{}".as_ptr(), 2, &mut handle),
            4
        );
        assert!(handle.is_null());
        let options = br#"{"type":"language"}"#;
        assert_eq!(
            formatjs_display_create(
                registry,
                b"en".as_ptr(),
                2,
                options.as_ptr(),
                options.len(),
                &mut handle
            ),
            0
        );
        for (query, status) in [
            (r#"{"method":"of","code":[55296]}"#, 1),
            (r#"{"method":"of","code":[56320]}"#, 1),
            (r#"{"method":"of","code":[101,110,10]}"#, 1),
            (r#"{"method":"of","code":[65536]}"#, 2),
            (r#"{"method":"of","code":"en"}"#, 2),
        ] {
            let mut out = DisplayBytes {
                data: ptr::dangling_mut(),
                len: 99,
            };
            assert_eq!(
                formatjs_display_query(handle, query.as_ptr(), query.len(), &mut out),
                status
            );
            assert!(out.data.is_null());
            assert_eq!(out.len, 0);
        }
        let mut out = empty();
        assert_eq!(
            formatjs_display_query(handle, ptr::null(), usize::MAX, &mut out),
            2
        );
        formatjs_display_destroy(handle);
        formatjs_display_registry_destroy(registry);
        formatjs_display_destroy(ptr::null_mut());
        formatjs_display_registry_destroy(ptr::null_mut());
        formatjs_display_bytes_free(empty());
    }
}

#[test]
fn typed_capture_create_and_of_utf16_match_json_bridge() {
    unsafe {
        let mut registry = ptr::null_mut();
        assert_eq!(formatjs_display_registry_create(&mut registry), 0);
        let source = pack("English");
        assert_eq!(
            formatjs_display_registry_load(registry, source.as_ptr(), source.len()),
            0
        );
        let locale = DisplayLocaleSlice {
            data: b"en".as_ptr(),
            len: 2,
        };
        let mut snapshot = ptr::null_mut();
        assert_eq!(
            formatjs_display_capture_typed(registry, &locale, 1, false, &mut snapshot),
            0
        );
        assert!(!snapshot.is_null());

        // Invalid kind (99) returns ABI error status 2.
        let bad_opts = DisplayOptions {
            style: 0,
            kind: 99,
            fallback: 0,
            language_display: 0,
        };
        let mut bad_handle = ptr::null_mut();
        assert_eq!(
            formatjs_display_create_from_snapshot_typed(snapshot, &bad_opts, &mut bad_handle),
            2
        );
        assert!(bad_handle.is_null());

        // kind=0 (language), style=0 (long), fallback=1 (none), language_display=0 (dialect)
        let opts = DisplayOptions {
            style: 0,
            kind: 0,
            fallback: 1,
            language_display: 0,
        };
        let mut handle = ptr::null_mut();
        assert_eq!(
            formatjs_display_create_from_snapshot_typed(snapshot, &opts, &mut handle),
            0
        );
        formatjs_display_snapshot_destroy(snapshot);
        formatjs_display_registry_destroy(registry);

        let en: [u16; 2] = [101, 110];
        let mut out = empty();
        assert_eq!(
            formatjs_display_of_utf16(handle, en.as_ptr(), en.len(), &mut out),
            0
        );
        let text = String::from_utf8(slice::from_raw_parts(out.data, out.len).to_vec()).unwrap();
        formatjs_display_bytes_free(out);
        assert_eq!(text, "English");

        // Unknown code with fallback=none returns status 5 (undefined).
        let zz: [u16; 2] = [122, 122];
        let mut out = empty();
        assert_eq!(
            formatjs_display_of_utf16(handle, zz.as_ptr(), zz.len(), &mut out),
            5
        );
        assert!(out.data.is_null() && out.len == 0);

        // Lone surrogate returns status 1 (RangeError).
        let lone: [u16; 1] = [0xD800];
        let mut out = empty();
        assert_eq!(
            formatjs_display_of_utf16(handle, lone.as_ptr(), lone.len(), &mut out),
            1
        );
        assert!(out.data.is_null() && out.len == 0);

        formatjs_display_destroy(handle);
    }
}

#[test]
fn typed_resolved_options_and_supported_typed_match_json_bridge() {
    unsafe {
        let mut registry = ptr::null_mut();
        assert_eq!(formatjs_display_registry_create(&mut registry), 0);
        let source = pack("English");
        assert_eq!(
            formatjs_display_registry_load(registry, source.as_ptr(), source.len()),
            0
        );
        let locale = DisplayLocaleSlice {
            data: b"en".as_ptr(),
            len: 2,
        };
        let mut snapshot = ptr::null_mut();
        assert_eq!(
            formatjs_display_capture_typed(registry, &locale, 1, false, &mut snapshot),
            0
        );

        // language type -> language_display present (standard = 1)
        let lang_opts = DisplayOptions {
            style: 1,            // short
            kind: 0,             // language
            fallback: 1,         // none
            language_display: 1, // standard
        };
        let mut lang_handle = ptr::null_mut();
        assert_eq!(
            formatjs_display_create_from_snapshot_typed(snapshot, &lang_opts, &mut lang_handle),
            0
        );
        let mut resolved: DisplayResolvedOptions = std::mem::zeroed();
        assert_eq!(
            formatjs_display_resolved_options(ptr::null(), &mut resolved),
            2
        );
        assert_eq!(
            formatjs_display_resolved_options(lang_handle, ptr::null_mut()),
            2
        );
        assert_eq!(
            formatjs_display_resolved_options(lang_handle, &mut resolved),
            0
        );
        assert_eq!(
            std::str::from_utf8(slice::from_raw_parts(
                resolved.locale_ptr,
                resolved.locale_len
            ))
            .unwrap(),
            "en"
        );
        assert_eq!(resolved.style, 1);
        assert_eq!(resolved.kind, 0);
        assert_eq!(resolved.fallback, 1);
        assert_eq!(resolved.language_display, 1);

        // region type -> language_display omitted (255)
        let region_opts = DisplayOptions {
            style: 0,            // long
            kind: 1,             // region
            fallback: 0,         // code
            language_display: 0, // ignored
        };
        let mut region_handle = ptr::null_mut();
        assert_eq!(
            formatjs_display_create_from_snapshot_typed(snapshot, &region_opts, &mut region_handle),
            0
        );
        assert_eq!(
            formatjs_display_resolved_options(region_handle, &mut resolved),
            0
        );
        assert_eq!(resolved.kind, 1);
        assert_eq!(resolved.language_display, 255);

        // supportedLocalesOf typed
        let req = [
            DisplayLocaleSlice {
                data: b"en-US".as_ptr(),
                len: 5,
            },
            DisplayLocaleSlice {
                data: b"zz".as_ptr(),
                len: 2,
            },
        ];
        let mut flags = [9u8; 2];
        assert_eq!(
            formatjs_display_registry_supported_typed(
                registry,
                req.as_ptr(),
                req.len(),
                true,
                flags.as_mut_ptr()
            ),
            0
        );
        assert_eq!(flags, [1, 0]);
        assert_eq!(
            formatjs_display_registry_supported_typed(
                registry,
                req.as_ptr(),
                req.len(),
                false,
                flags.as_mut_ptr()
            ),
            0
        );
        assert_eq!(flags, [1, 0]);
        assert_eq!(
            formatjs_display_registry_supported_typed(
                registry,
                ptr::null(),
                0,
                false,
                ptr::null_mut()
            ),
            0
        );
        assert_eq!(
            formatjs_display_registry_supported_typed(
                ptr::null(),
                req.as_ptr(),
                1,
                false,
                flags.as_mut_ptr()
            ),
            2
        );

        formatjs_display_destroy(lang_handle);
        formatjs_display_destroy(region_handle);
        formatjs_display_snapshot_destroy(snapshot);
        formatjs_display_registry_destroy(registry);
    }
}
