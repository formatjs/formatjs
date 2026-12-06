use formatjs_intl_numberformat::ffi::*;
use serde_json::{Value, json};
use std::{ptr, slice};

const EN: &str = include_str!(env!("FORMATJS_NUMBER_EN"));
struct Registry(*mut NumberRegistry);
impl Registry {
    fn new() -> Self {
        let mut out = ptr::null_mut();
        assert_eq!(unsafe { formatjs_number_registry_create(&mut out) }, 0);
        assert!(!out.is_null());
        Self(out)
    }
    fn load(&self, value: &str) -> i32 {
        unsafe { formatjs_number_registry_load(self.0, value.as_ptr(), value.len()) }
    }
    fn resolve(&self, request: Value) -> Result<Handle, i32> {
        let request = request.to_string();
        let mut out = ptr::null_mut();
        let status =
            unsafe { formatjs_number_resolve(self.0, request.as_ptr(), request.len(), &mut out) };
        handle(status, out)
    }
}
impl Drop for Registry {
    fn drop(&mut self) {
        unsafe {
            formatjs_number_registry_destroy(self.0);
        }
    }
}
struct Handle(*mut NumberHandle);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            formatjs_number_destroy(self.0);
        }
    }
}
fn handle(status: i32, out: *mut NumberHandle) -> Result<Handle, i32> {
    if status == 0 {
        assert!(!out.is_null());
        Ok(Handle(out))
    } else {
        assert!(out.is_null());
        Err(status)
    }
}
impl Handle {
    fn create(&self, options: Value) -> Result<Self, i32> {
        let options = options.to_string();
        let mut out = ptr::null_mut();
        let status =
            unsafe { formatjs_number_create(self.0, options.as_ptr(), options.len(), &mut out) };
        handle(status, out)
    }
    fn query(&self, query: Value) -> Result<Value, i32> {
        let query = query.to_string();
        let mut out = NumberBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        let status =
            unsafe { formatjs_number_query(self.0, query.as_ptr(), query.len(), &mut out) };
        if status != 0 {
            assert!(out.data.is_null());
            assert_eq!(out.len, 0);
            return Err(status);
        }
        Ok(unsafe { decoded(out) })
    }
    fn format(&self, text: &str, bigint: bool) -> Value {
        self.query(json!({"method":"format","value":{"text":text,"bigint":bigint}}))
            .unwrap()
    }
}
unsafe fn decoded(value: NumberBytes) -> Value {
    let result =
        serde_json::from_slice(unsafe { slice::from_raw_parts(value.data, value.len) }).unwrap();
    unsafe {
        formatjs_number_bytes_free(value);
    }
    result
}
fn loaded() -> (Registry, Handle) {
    let registry = Registry::new();
    assert_eq!(registry.load(EN), 0);
    let seed = registry.resolve(json!({"locales":["en"]})).ok().unwrap();
    (registry, seed)
}
#[test]
fn abi_resolution_owns_locale_before_later_registrations_and_input_release() {
    let registry = Registry::new();
    assert_eq!(registry.resolve(json!({"locales":["en"]})).err(), Some(1));
    {
        let input = EN.to_owned();
        assert_eq!(registry.load(&input), 0);
    }
    let seed = registry.resolve(json!({"locales":["en"]})).ok().unwrap();
    let mut replacement: Value = serde_json::from_str(EN).unwrap();
    replacement["data"]["numbers"]["symbols"]["latn"]["decimal"] = json!(",");
    assert_eq!(registry.load(&replacement.to_string()), 0);
    let newer = registry.resolve(json!({"locales":["en"]})).ok().unwrap();
    let arab = registry
        .resolve(json!({"locales":["en-u-nu-arab"]}))
        .ok()
        .unwrap();
    let arab = arab
        .create(json!({"maximumFractionDigits":2}))
        .ok()
        .unwrap();
    assert_eq!(arab.format("1.5", false), json!("١٫٥"));
    let options = arab.query(json!({"method":"resolvedOptions"})).unwrap();
    assert_eq!(options["locale"], json!("en-u-nu-arab"));
    assert_eq!(options["numberingSystem"], json!("arab"));
    drop(registry);
    let original = seed
        .create(json!({"maximumFractionDigits":2}))
        .ok()
        .unwrap();
    drop(seed);
    assert_eq!(original.format("1.5", false), json!("1.5"));
    assert_eq!(newer.format("1.5", false), json!("1,5"));
}
#[test]
fn abi_mathematical_inputs_preserve_radix_decimals_bigints_and_number_clamps() {
    let (_registry, seed) = loaded();
    let model = seed
        .create(json!({"useGrouping":false,"maximumFractionDigits":3}))
        .ok()
        .unwrap();
    for (text, expected) in [
        (" 0x20000000000001 ", "9007199254740993"),
        ("9007199254740993.125", "9007199254740993.125"),
        ("0b101", "5"),
        ("\u{feff}0o17\u{2029}", "15"),
        ("-1e-99999", "-0"),
        ("1e99999", "∞"),
        ("0xwat", "NaN"),
        ("-0", "-0"),
        ("  ", "0"),
    ] {
        assert_eq!(model.format(text, false), json!(expected), "{text}");
    }
    let huge = "9".repeat(400);
    assert_eq!(model.format(&huge, true), json!(huge));
    assert_eq!(model.format(&huge, false), json!("∞"));
}
#[test]
fn abi_precision_keeps_inactive_nonfinite_options_and_distinguishes_errors() {
    let (_registry, seed) = loaded();
    let model = seed
        .create(json!({"maximumSignificantDigits":2,"minimumFractionDigits":"NaN"}))
        .ok()
        .unwrap();
    assert_eq!(model.format("1.234", false), json!("1.2"));
    for options in [
        json!({"minimumFractionDigits":"NaN"}),
        json!({"minimumIntegerDigits":"Infinity"}),
        json!({"currency":"US\n"}),
        json!({"unit":"MILE"}),
        json!({"roundingIncrement":3}),
    ] {
        assert_eq!(seed.create(options).err(), Some(1));
    }
    for options in [json!({"style":"currency"}), json!({"style":"unit"})] {
        assert_eq!(seed.create(options).err(), Some(4));
    }
    assert_eq!(
        seed.create(json!({"minimumIntegerDigits":"oops"})).err(),
        Some(2)
    );
    assert_eq!(
        seed.create(json!({"numberingSystem":"arab"})).err(),
        Some(2)
    );
}
#[test]
fn abi_unit_updates_reach_existing_instances_without_replacing_number_data() {
    let (registry, seed) = loaded();
    let model = seed
        .create(json!({"style":"unit","unit":"meter","unitDisplay":"long"}))
        .ok()
        .unwrap();
    assert_eq!(model.format("2", false), json!("2 meters"));
    let update = json!({"locale":"en","data":{"simple":{"meter":{"long":{"one":"{0} rod","other":"{0} rods"},"short":{"other":"{0} r"},"narrow":{"other":"{0}r"}}},"compound":{}}}).to_string();
    assert_eq!(
        unsafe { formatjs_number_registry_units(registry.0, update.as_ptr(), update.len()) },
        0
    );
    assert_eq!(model.format("2", false), json!("2 rods"));
    drop(registry);
    assert_eq!(model.format("1", false), json!("1 rod"));
}
#[test]
fn abi_ranges_and_parts_keep_sources_and_reject_nan() {
    let (_registry, model) = loaded();
    let parts = model
        .query(json!({"method":"formatRangeToParts","start":{"text":"1"},"end":{"text":"2"}}))
        .unwrap();
    assert_eq!(
        parts,
        json!([
            {"type":"integer","value":"1","source":"startRange"},
            {"type":"literal","value":"–","source":"shared"},
            {"type":"integer","value":"2","source":"endRange"}
        ])
    );
    assert_eq!(
        model.query(json!({"method":"formatRange","start":{"text":"invalid"},"end":{"text":"2"}})),
        Err(1)
    );
    let scientific = model.create(json!({"notation":"scientific"})).ok().unwrap();
    let parts = scientific
        .query(json!({"method":"formatToParts","value":{"text":"1234"}}))
        .unwrap();
    assert_eq!(
        parts,
        json!([
            {"type":"integer","value":"1"},{"type":"decimal","value":"."},
            {"type":"fraction","value":"234"},{"type":"exponentSeparator","value":"E"},
            {"type":"exponentInteger","value":"3"}
        ])
    );
}
#[test]
fn abi_support_and_protocol_validation_return_owned_or_empty_results() {
    let (registry, model) = loaded();
    let request = json!({"locales":["en-US-u-nu-arab","fr","EN-us-u-nu-arab"]}).to_string();
    let mut out = NumberBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe { formatjs_number_supported(registry.0, request.as_ptr(), request.len(), &mut out) },
        0
    );
    assert_eq!(unsafe { decoded(out) }, json!(["en-US-u-nu-arab"]));
    assert_eq!(model.query(json!({"method":"unknown"})), Err(2));
    assert_eq!(
        model.query(json!({"method":"format","value":{"text":123}})),
        Err(2)
    );
    out = NumberBytes {
        data: ptr::dangling_mut(),
        len: 42,
    };
    assert_eq!(
        unsafe { formatjs_number_query(ptr::null(), ptr::null(), 0, &mut out) },
        2
    );
    assert!(out.data.is_null());
    assert_eq!(out.len, 0);
    let invalid = [0xff];
    assert_eq!(
        unsafe { formatjs_number_query(model.0, invalid.as_ptr(), 1, &mut out) },
        2
    );
    assert!(out.data.is_null());
    assert_eq!(out.len, 0);
    assert_eq!(
        unsafe { formatjs_number_query(model.0, ptr::null(), usize::MAX, &mut out) },
        2
    );
    assert_eq!(
        unsafe { formatjs_number_registry_create(ptr::null_mut()) },
        2
    );
}
fn decode_packed_parts(bytes: NumberBytes) -> Vec<(String, String, u8)> {
    let buf = unsafe { slice::from_raw_parts(bytes.data, bytes.len) };
    let mut off = 0usize;
    let count = u32::from_le_bytes(buf[off..off + 4].try_into().unwrap()) as usize;
    off += 4;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let kind_len = buf[off] as usize;
        let source = buf[off + 1];
        off += 2;
        let val_len = u32::from_le_bytes(buf[off..off + 4].try_into().unwrap()) as usize;
        off += 4;
        let kind = std::str::from_utf8(&buf[off..off + kind_len])
            .unwrap()
            .to_owned();
        off += kind_len;
        let val = std::str::from_utf8(&buf[off..off + val_len])
            .unwrap()
            .to_owned();
        off += val_len;
        out.push((kind, val, source));
    }
    assert_eq!(off, buf.len());
    unsafe { formatjs_number_bytes_free(bytes) };
    out
}
fn default_number_options() -> NumberOptions {
    NumberOptions {
        style: 0,
        currency: NumberSlice {
            data: ptr::null(),
            len: 0,
        },
        currency_display: 0,
        currency_sign: 0,
        unit: NumberSlice {
            data: ptr::null(),
            len: 0,
        },
        unit_display: 0,
        notation: 0,
        compact_display: 0,
        use_grouping: 0,
        sign_display: 0,
        rounding_mode: 0,
        rounding_priority: 0,
        trailing_zero_display: 0,
        rounding_increment: -1,
        minimum_integer_digits: -1,
        minimum_fraction_digits: -1,
        maximum_fraction_digits: -1,
        minimum_significant_digits: -1,
        maximum_significant_digits: -1,
    }
}
#[test]
fn abi_typed_create_and_packed_format_to_parts_match_json_abi() {
    let registry = Registry::new();
    assert_eq!(registry.load(EN), 0);
    let en = NumberSlice {
        data: b"en".as_ptr(),
        len: 2,
    };
    let mut default_handle = ptr::null_mut();
    assert_eq!(
        unsafe { formatjs_number_create_default_typed(registry.0, &en, 1, &mut default_handle) },
        0
    );
    let default_handle = Handle(default_handle);
    let mut parts_bytes = NumberBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe { formatjs_number_format_to_parts_f64(default_handle.0, 1234.5, &mut parts_bytes) },
        0
    );
    assert_eq!(
        decode_packed_parts(parts_bytes),
        vec![
            ("integer".into(), "1".into(), 0),
            ("group".into(), ",".into(), 0),
            ("integer".into(), "234".into(), 0),
            ("decimal".into(), ".".into(), 0),
            ("fraction".into(), "5".into(), 0),
        ]
    );
    let huge = "9007199254740993";
    let mut input_parts = NumberBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe {
            formatjs_number_format_to_parts_input(
                default_handle.0,
                huge.as_ptr(),
                huge.len(),
                true,
                false,
                &mut input_parts,
            )
        },
        0
    );
    let joined: String = decode_packed_parts(input_parts)
        .into_iter()
        .map(|(_, value, _)| value)
        .collect();
    assert_eq!(joined, "9,007,199,254,740,993");
    let mut resolution = ptr::null_mut();
    assert_eq!(
        unsafe {
            formatjs_number_resolve_typed(
                registry.0,
                &en,
                1,
                false,
                ptr::null(),
                0,
                &mut resolution,
            )
        },
        0
    );
    assert!(!resolution.is_null());
    // Overwriting registry after resolve must not affect the already-resolved snapshot.
    let mut replacement: Value = serde_json::from_str(EN).unwrap();
    replacement["data"]["numbers"]["symbols"]["latn"]["decimal"] = json!(",");
    assert_eq!(registry.load(&replacement.to_string()), 0);
    let mut opts = default_number_options();
    opts.style = 2; // currency
    opts.currency = NumberSlice {
        data: b"USD".as_ptr(),
        len: 3,
    };
    let mut currency_handle = ptr::null_mut();
    assert_eq!(
        unsafe { formatjs_number_create_typed(resolution, &opts, &mut currency_handle) },
        0
    );
    let currency_handle = Handle(currency_handle);
    assert_eq!(currency_handle.format("12.5", false), json!("$12.50"));
    // Missing currency with currency style returns TypeError (4).
    opts.currency = NumberSlice {
        data: ptr::null(),
        len: 0,
    };
    let mut err_handle = ptr::null_mut();
    assert_eq!(
        unsafe { formatjs_number_create_typed(resolution, &opts, &mut err_handle) },
        4
    );
    assert!(err_handle.is_null());
    unsafe { formatjs_number_resolution_destroy(resolution) };
}

fn decode_packed_strings(buffer: NumberBytes) -> Vec<String> {
    let bytes = unsafe {
        if buffer.len == 0 {
            &[]
        } else {
            slice::from_raw_parts(buffer.data, buffer.len)
        }
    };
    let mut cursor = 0usize;
    let count = u32::from_le_bytes(bytes[cursor..cursor + 4].try_into().unwrap()) as usize;
    cursor += 4;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let len = u32::from_le_bytes(bytes[cursor..cursor + 4].try_into().unwrap()) as usize;
        cursor += 4;
        out.push(
            std::str::from_utf8(&bytes[cursor..cursor + len])
                .unwrap()
                .to_owned(),
        );
        cursor += len;
    }
    unsafe { formatjs_number_bytes_free(buffer) };
    out
}

fn decode_utf8(buffer: NumberBytes) -> String {
    let text = unsafe {
        if buffer.len == 0 {
            String::new()
        } else {
            std::str::from_utf8(slice::from_raw_parts(buffer.data, buffer.len))
                .unwrap()
                .to_owned()
        }
    };
    unsafe { formatjs_number_bytes_free(buffer) };
    text
}

fn slice_str(s: NumberSlice) -> &'static str {
    if s.len == 0 {
        ""
    } else {
        unsafe { std::str::from_utf8(slice::from_raw_parts(s.data, s.len)).unwrap() }
    }
}

#[test]
fn typed_resolved_supported_and_range() {
    let registry = Registry::new();
    assert_eq!(registry.load(EN), 0);
    let en = NumberSlice {
        data: b"en-US".as_ptr(),
        len: 5,
    };
    let requested = [
        NumberSlice {
            data: b"fr-FR".as_ptr(),
            len: 5,
        },
        NumberSlice {
            data: b"en-US".as_ptr(),
            len: 5,
        },
    ];
    let mut supported_buf = NumberBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe {
            formatjs_number_supported_typed(
                registry.0,
                requested.as_ptr(),
                requested.len(),
                false,
                &mut supported_buf,
            )
        },
        0
    );
    assert_eq!(
        decode_packed_strings(supported_buf),
        vec!["en-US".to_owned()]
    );

    let mut resolution = ptr::null_mut();
    assert_eq!(
        unsafe {
            formatjs_number_resolve_typed(
                registry.0,
                &en,
                1,
                false,
                ptr::null(),
                0,
                &mut resolution,
            )
        },
        0
    );
    let mut opts = default_number_options();
    opts.style = 2; // currency
    opts.currency = NumberSlice {
        data: b"USD".as_ptr(),
        len: 3,
    };
    let mut raw = ptr::null_mut();
    assert_eq!(
        unsafe { formatjs_number_create_typed(resolution, &opts, &mut raw) },
        0
    );
    unsafe { formatjs_number_resolution_destroy(resolution) };
    let handle = Handle(raw);

    let empty = || NumberSlice {
        data: ptr::null(),
        len: 0,
    };
    let mut resolved = NumberResolved {
        locale: empty(),
        numbering_system: empty(),
        currency: empty(),
        unit: empty(),
        style: 0,
        currency_display: 0,
        currency_sign: 0,
        unit_display: 0,
        use_grouping: 0,
        notation: 0,
        compact_display: 0,
        sign_display: 0,
        rounding_mode: 0,
        rounding_priority: 0,
        trailing_zero_display: 0,
        minimum_integer_digits: 0,
        minimum_fraction_digits: -1,
        maximum_fraction_digits: -1,
        minimum_significant_digits: -1,
        maximum_significant_digits: -1,
        rounding_increment: 0,
    };
    assert_eq!(
        unsafe { formatjs_number_resolved_typed(handle.0, &mut resolved) },
        0
    );
    assert_eq!(slice_str(resolved.locale), "en-US");
    assert_eq!(slice_str(resolved.numbering_system), "latn");
    assert_eq!(slice_str(resolved.currency), "USD");
    assert_eq!(slice_str(resolved.unit), "");
    assert_eq!(resolved.style, 2); // currency
    assert_eq!(resolved.minimum_integer_digits, 1);
    assert_eq!(resolved.minimum_fraction_digits, 2);
    assert_eq!(resolved.maximum_fraction_digits, 2);
    assert_eq!(resolved.rounding_increment, 1);

    let mut range_buf = NumberBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe { formatjs_number_format_range_f64(handle.0, 3.0, 5.0, &mut range_buf) },
        0
    );
    assert_eq!(decode_utf8(range_buf), "$3.00 – $5.00");

    let mut nan_buf = NumberBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe { formatjs_number_format_range_f64(handle.0, f64::NAN, 5.0, &mut nan_buf) },
        1
    );

    let start = "100";
    let end = "250";
    let mut input_range_buf = NumberBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe {
            formatjs_number_format_range_input(
                handle.0,
                start.as_ptr(),
                start.len(),
                true,
                false,
                end.as_ptr(),
                end.len(),
                true,
                false,
                &mut input_range_buf,
            )
        },
        0
    );
    assert_eq!(decode_utf8(input_range_buf), "$100.00 – $250.00");

    let mut parts_buf = NumberBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe { formatjs_number_format_range_to_parts_f64(handle.0, 3.0, 5.0, &mut parts_buf) },
        0
    );
    let parts = decode_packed_parts(parts_buf);
    let joined: String = parts.iter().map(|(_, value, _)| value.as_str()).collect();
    assert_eq!(joined, "$3.00 – $5.00");
    assert!(parts.iter().any(|(_, _, source)| *source == 1));
    assert!(parts.iter().any(|(_, _, source)| *source == 2));

    let mut input_parts_buf = NumberBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe {
            formatjs_number_format_range_to_parts_input(
                handle.0,
                start.as_ptr(),
                start.len(),
                true,
                false,
                end.as_ptr(),
                end.len(),
                true,
                false,
                &mut input_parts_buf,
            )
        },
        0
    );
    let input_joined: String = decode_packed_parts(input_parts_buf)
        .into_iter()
        .map(|(_, value, _)| value)
        .collect();
    assert_eq!(input_joined, "$100.00 – $250.00");
}
