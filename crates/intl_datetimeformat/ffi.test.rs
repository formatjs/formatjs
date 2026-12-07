use formatjs_intl_datetimeformat::ffi::*;
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    ptr,
    rc::Rc,
};
const EN: &str = include_str!(env!("FORMATJS_DATETIME_EN"));
struct Registry(*mut DateTimeRegistry);
impl Registry {
    fn new() -> Self {
        unsafe {
            let mut raw = ptr::null_mut();
            assert_eq!(formatjs_datetime_registry_create(&mut raw), 0);
            let result = Self(raw);
            assert_eq!(result.load(0, EN), 0);
            result
        }
    }
    fn load(&self, kind: u32, text: &str) -> i32 {
        unsafe { formatjs_datetime_registry_load(self.0, kind, text.as_ptr(), text.len()) }
    }
}
impl Drop for Registry {
    fn drop(&mut self) {
        unsafe { formatjs_datetime_registry_destroy(self.0) }
    }
}
struct Construction(*mut DateTimeConstruction);
impl Construction {
    fn begin(registry: &Registry) -> Self {
        unsafe {
            let mut raw = ptr::null_mut();
            assert_eq!(formatjs_datetime_begin(registry.0, &mut raw), 0);
            Self(raw)
        }
    }
    fn resolve(&self, options: Value) -> i32 {
        let text = json!({"locales":["en"],"options":options}).to_string();
        unsafe { formatjs_datetime_resolve(self.0, text.as_ptr(), text.len()) }
    }
    fn zone(&self, zone: Value) -> i32 {
        let text = zone.to_string();
        unsafe { formatjs_datetime_zone(self.0, text.as_ptr(), text.len()) }
    }
    fn capture(&self, options: Value) -> i32 {
        let text = options.to_string();
        unsafe { formatjs_datetime_capture(self.0, text.as_ptr(), text.len()) }
    }
    fn finish(&self, options: Value) -> Result<Handle, i32> {
        let text = options.to_string();
        unsafe {
            let mut raw = ptr::null_mut();
            let status = formatjs_datetime_create(self.0, text.as_ptr(), text.len(), &mut raw);
            if status == 0 {
                Ok(Handle(Rc::new(Cell::new(raw))))
            } else {
                assert!(raw.is_null());
                Err(status)
            }
        }
    }
}
impl Drop for Construction {
    fn drop(&mut self) {
        unsafe { formatjs_datetime_construction_destroy(self.0) }
    }
}
struct Handle(Rc<Cell<*mut DateTimeHandle>>);
impl Handle {
    fn query(&self, value: Value) -> Result<String, i32> {
        let text = value.to_string();
        unsafe {
            let mut bytes = DateTimeBytes {
                data: ptr::null_mut(),
                len: 0,
            };
            let status =
                formatjs_datetime_query(self.0.get(), text.as_ptr(), text.len(), &mut bytes);
            if status != 0 {
                assert!(bytes.data.is_null());
                assert_eq!(bytes.len, 0);
                return Err(status);
            }
            let value = std::str::from_utf8(std::slice::from_raw_parts(bytes.data, bytes.len))
                .unwrap()
                .to_owned();
            formatjs_datetime_bytes_free(bytes);
            Ok(value)
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { formatjs_datetime_destroy(self.0.replace(ptr::null_mut())) }
    }
}
fn formatter(registry: &Registry, early: Value, components: Value) -> Handle {
    let construction = Construction::begin(registry);
    assert_eq!(construction.resolve(early), 0);
    assert_eq!(construction.zone(json!("UTC")), 0);
    assert_eq!(construction.capture(components), 0);
    construction.finish(json!({})).ok().unwrap()
}
#[test]
fn historical_zone_names_and_offset_seconds_match_icu() {
    let registry = Registry::new();
    assert_eq!(
        registry.load(2, include_str!(env!("FORMATJS_HISTORICAL_TIMEZONES"))),
        0
    );
    let mut count = 0;
    for row in include_str!(env!("FORMATJS_HISTORICAL_TIMEZONE_ORACLE")).lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let [zone, epoch, width, expected] = fields.as_slice() else {
            panic!("Invalid ICU row: {row}")
        };
        let construction = Construction::begin(&registry);
        assert_eq!(construction.resolve(json!({"timeZoneName": width})), 0);
        assert_eq!(construction.zone(json!(zone)), 0);
        assert_eq!(construction.capture(json!({"timeZoneName": width})), 0);
        let handle = construction.finish(json!({})).ok().unwrap();
        let output = handle
            .query(json!({"op":"parts","value":{"type":"number","value":epoch}}))
            .unwrap();
        let parts: Value = serde_json::from_str(&output).unwrap();
        let name = parts
            .as_array()
            .unwrap()
            .iter()
            .find(|part| part["type"] == "timeZoneName")
            .unwrap();
        assert_eq!(name["value"], *expected, "ICU row: {row}");
        count += 1;
    }
    assert_eq!(count, 64);
}

#[test]
fn staged_abi_orders_phases_and_preserves_initial_timezone_names() {
    let registry = Registry::new();
    let pack = json!({"abbrvs":"X","offsets":"1e0","zones":["Test/Original|,0,0,0"]}).to_string();
    assert_eq!(registry.load(2, &pack), 0);
    let construction = Construction::begin(&registry);
    assert_eq!(construction.zone(json!("UTC")), 2);
    assert_eq!(
        registry.load(2, &pack.replace("Test/Original", "Test/Replacement")),
        0
    );
    assert_eq!(construction.resolve(json!({"hour12":false})), 0);
    assert_eq!(construction.resolve(json!({})), 2);
    assert_eq!(construction.zone(json!("Test/Replacement")), 1);
    assert_eq!(construction.zone(json!("Test/Original")), 0);
    assert_eq!(
        construction.capture(json!({"hour":"numeric","minute":"2-digit","hour12":true})),
        0
    );
    let handle = construction.finish(json!({})).ok().unwrap();
    let text = handle.query(json!({"op":"resolved"})).unwrap();
    let resolved: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(resolved["timeZone"], "Test/Original");
    assert_eq!(resolved["hourCycle"], "h23");
    assert_eq!(resolved["hour12"], false);
    let keys = [
        "locale",
        "calendar",
        "numberingSystem",
        "timeZone",
        "hourCycle",
        "hour12",
        "hour",
        "minute",
    ];
    let positions = keys.map(|key| text.find(&format!("\"{key}\":")).unwrap());
    assert!(positions.windows(2).all(|window| window[0] < window[1]));
    assert_eq!(construction.capture(json!({})), 2);
}
#[test]
fn default_zone_uses_loaded_host_alias_before_utc() {
    let registry = Registry::new();
    let host = r#"{"hostTimeZone":"europe/uzhgorod"}"#;
    assert_eq!(
        unsafe { formatjs_datetime_registry_zone(registry.0, host.as_ptr(), host.len()) },
        0
    );
    for (zones, expected, hour) in [
        (vec!["Europe/Uzhgorod|,0,0,0"], "Europe/Uzhgorod", "02"),
        (
            vec!["Europe/Uzhgorod|,0,0,0", "Europe/Kyiv|,0,1,0"],
            "Europe/Kyiv",
            "03",
        ),
        (vec![], "UTC", "00"),
    ] {
        let pack = json!({"abbrvs":"EET","offsets":"5k0|8c0","zones":zones}).to_string();
        assert_eq!(registry.load(2, &pack), 0);
        let construction = Construction::begin(&registry);
        assert_eq!(construction.resolve(json!({"hourCycle":"h23"})), 0);
        assert_eq!(construction.zone(Value::Null), 0);
        assert_eq!(construction.capture(json!({"hour":"numeric"})), 0);
        let handle = construction.finish(json!({})).ok().unwrap();
        let resolved: Value =
            serde_json::from_str(&handle.query(json!({"op":"resolved"})).unwrap()).unwrap();
        assert_eq!(resolved["timeZone"], expected);
        let value = handle
            .query(json!({"op":"format","value":{"type":"number","value":"0"}}))
            .unwrap();
        assert_eq!(serde_json::from_str::<String>(&value).unwrap(), hour);
    }
}

#[test]
fn abi_validates_inputs_and_retains_formatter_after_registry_destruction() {
    unsafe {
        assert_eq!(formatjs_datetime_registry_create(ptr::null_mut()), 2);
        let mut bytes = DateTimeBytes {
            data: 1usize as *mut u8,
            len: 99,
        };
        assert_eq!(
            formatjs_datetime_query(ptr::null(), ptr::null(), 0, &mut bytes),
            2
        );
        assert!(bytes.data.is_null());
        assert_eq!(bytes.len, 0);
        assert_eq!(
            formatjs_datetime_registry_load(ptr::null(), 0, ptr::null(), usize::MAX),
            2
        );
    }
    let registry = Registry::new();
    assert_eq!(registry.load(8, EN), 2);
    assert_eq!(registry.load(0, "{bad"), 1);
    let handle = formatter(&registry, json!({}), json!({"year":"numeric"}));
    drop(registry);
    assert_eq!(
        handle
            .query(json!({"op":"format","value":{"type":"number","value":"0"}}))
            .unwrap(),
        "\"1970\""
    );
    assert_eq!(
        handle.query(json!({"op":"format","value":{"type":"number","value":"NaN"}})),
        Err(1)
    );
    assert_eq!(
        handle.query(json!({"op":"format","value":{"type":"zoned"}})),
        Err(4)
    );
    assert_eq!(handle.query(json!({"op":"unknown"})), Err(2));
    assert_eq!(handle.query(json!({"op":"format","value":{"type":"plain","kind":"PlainDate","iso":"2024-02-30[u-ca=iso8601]"}})),Err(1));
}
#[test]
fn abi_plain_values_preserve_nanoseconds_and_date_noon() {
    let registry = Registry::new();
    let handle = formatter(
        &registry,
        json!({}),
        json!({"hour":"2-digit","minute":"2-digit","second":"2-digit","fractionalSecondDigits":3}),
    );
    let plain=handle.query(json!({"op":"format","value":{"type":"plain","kind":"PlainDateTime","iso":"1969-12-31T23:59:59.999999999[u-ca=iso8601]"}})).unwrap();
    let epoch=handle.query(json!({"op":"format","value":{"type":"epoch","kind":"PlainDateTime","value":"-1","calendar":"iso8601"}})).unwrap();
    assert_eq!(plain, epoch);
    let date = formatter(
        &registry,
        json!({}),
        json!({"year":"numeric","month":"long","day":"numeric"}),
    );
    assert_eq!(date.query(json!({"op":"format","value":{"type":"plain","kind":"PlainDate","iso":"2024-02-29[u-ca=iso8601]"}})).unwrap(),"\"February 29, 2024\"");
    let construction = Construction::begin(&registry);
    assert_eq!(construction.resolve(json!({})), 0);
    assert_eq!(construction.zone(Value::Null), 0);
    assert_eq!(construction.capture(json!({"year":"numeric"})), 0);
    assert!(matches!(
        construction.finish(json!({"dateStyle":"short"})),
        Err(4)
    ));
    assert!(matches!(construction.finish(json!({})), Err(2)));
}

#[test]
fn temporal_inputs_match_independent_icu_locale_profiles() {
    use formatjs_intl_datetimeformat::{
        DateTimeValue, Runtime,
        fields::Components,
        registry::ResolutionOptions,
        selection::{Kind, Options},
    };
    let runtime = Runtime::default();
    for data in [
        EN,
        include_str!(env!("FORMATJS_DATETIME_DE")),
        include_str!(env!("FORMATJS_DATETIME_FR")),
        include_str!(env!("FORMATJS_DATETIME_JA")),
    ] {
        runtime.add_locale_data(data).unwrap();
    }
    runtime
        .time_zones()
        .load_json(include_str!(env!("FORMATJS_DATETIME_TZ")))
        .unwrap();
    let mut count = 0;
    for line in include_str!(env!("FORMATJS_TEMPORAL_LOCALE_ORACLE"))
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let cells: Vec<_> = line.split('\t').collect();
        let [kind, locale, zone, milliseconds, raw_options, expected, _] = cells.as_slice() else {
            panic!("Invalid ICU row: {line}")
        };
        let options: Value = serde_json::from_str(raw_options).unwrap();
        let construction = runtime.begin();
        let early: ResolutionOptions = serde_json::from_value(options.clone()).unwrap();
        let resolution = construction.resolve(&[(*locale).into()], &early).unwrap();
        let effective_zone = if *kind == "ZonedDateTime" {
            Some(*zone)
        } else {
            options.get("timeZone").and_then(Value::as_str)
        };
        let zone = construction.time_zone(effective_zone).unwrap();
        let components: Components = serde_json::from_value(options.clone()).unwrap();
        let late: Options = serde_json::from_value(options).unwrap();
        let config = construction
            .capture(resolution, components)
            .unwrap()
            .select(&late)
            .unwrap();
        let formatter = construction.finish(config, zone);
        let instant = matches!(*kind, "Instant" | "ZonedDateTime");
        let kind: Kind =
            serde_json::from_value(json!(if instant { "Instant" } else { kind })).unwrap();
        let value = DateTimeValue::Temporal {
            kind,
            calendar: (!instant && kind != Kind::PlainTime).then(|| "gregory".into()),
            epoch_nanoseconds: milliseconds.parse::<i128>().unwrap() * 1_000_000,
        };
        assert_eq!(
            formatter.format(&value).unwrap(),
            *expected,
            "ICU row: {line}"
        );
        count += 1;
    }
    assert_eq!(count, 768);
}
struct CallbackState {
    registry: *const DateTimeRegistry,
    calls: Rc<RefCell<Vec<(i32, i64)>>>,
    releases: Rc<Cell<usize>>,
    response: RefCell<Vec<u8>>,
    replace: Cell<bool>,
    fail: bool,
    year: i32,
    destroy: Option<Rc<Cell<*mut DateTimeHandle>>>,
}
unsafe extern "C" fn callback(context: *mut c_void, time: i64, out: *mut DateTimeBorrowed) -> i32 {
    let state = unsafe { &*(context as *const CallbackState) };
    state.calls.borrow_mut().push((state.year, time));
    if let Some(handle) = &state.destroy {
        unsafe { formatjs_datetime_destroy(handle.replace(ptr::null_mut())) };
    }
    if state.replace.replace(false) {
        let next = Box::new(CallbackState {
            registry: state.registry,
            calls: state.calls.clone(),
            releases: state.releases.clone(),
            response: RefCell::new(Vec::new()),
            replace: Cell::new(false),
            fail: false,
            year: 4000,
            destroy: None,
        });
        let status = unsafe {
            formatjs_datetime_registry_calendar(
                state.registry,
                b"custom".as_ptr(),
                6,
                Box::into_raw(next).cast(),
                Some(callback),
                Some(release),
            )
        };
        if status != 0 {
            return status;
        }
    }
    if state.fail {
        return 9;
    }
    let mut bytes = state.response.borrow_mut();
    *bytes = serde_json::to_vec(&json!({"era":"AD","year":state.year,"month":0,"day":1})).unwrap();
    unsafe {
        out.write(DateTimeBorrowed {
            data: bytes.as_ptr(),
            len: bytes.len(),
        });
    }
    0
}
unsafe extern "C" fn release(context: *mut c_void) {
    let state = unsafe { Box::from_raw(context as *mut CallbackState) };
    state.releases.set(state.releases.get() + 1);
}
fn custom(registry: &Registry) {
    let mut data: Value = serde_json::from_str(EN).unwrap();
    data["data"]["formats"] = json!({"gregory":{"yMMMMd":"MMMM d, y"}});
    let patch=json!({"locale":"en","calendar":"custom","data":data["data"],"formats":{"yMMMMd":"MMMM d, y"}}).to_string();
    assert_eq!(registry.load(1, &patch), 0);
}
#[test]
fn abi_callbacks_can_replace_providers_and_release_contexts_once() {
    let registry = Registry::new();
    custom(&registry);
    let calls = Rc::new(RefCell::new(Vec::new()));
    let releases = Rc::new(Cell::new(0));
    let state = Box::new(CallbackState {
        registry: registry.0,
        calls: calls.clone(),
        releases: releases.clone(),
        response: RefCell::new(Vec::new()),
        replace: Cell::new(true),
        fail: false,
        year: 3000,
        destroy: None,
    });
    assert_eq!(
        unsafe {
            formatjs_datetime_registry_calendar(
                registry.0,
                b"custom".as_ptr(),
                6,
                Box::into_raw(state).cast(),
                Some(callback),
                Some(release),
            )
        },
        0
    );
    let handle = formatter(
        &registry,
        json!({"calendar":"custom"}),
        json!({"year":"numeric","month":"long","day":"numeric"}),
    );
    let text=handle.query(json!({"op":"range","first":{"type":"number","value":"0"},"second":{"type":"number","value":"86400000"}})).unwrap();
    assert!(text.contains("3000") && text.contains("4000"));
    assert_eq!(*calls.borrow(), [(3000, 0), (4000, 86_400_000)]);
    assert_eq!(releases.get(), 1);
    drop(registry);
    assert_eq!(releases.get(), 1);
    drop(handle);
    assert_eq!(releases.get(), 2);
}
#[test]
fn abi_keeps_query_alive_after_reentrant_handle_destruction_and_distinguishes_callback_errors() {
    let registry = Registry::new();
    custom(&registry);
    let releases = Rc::new(Cell::new(0));
    let calls = Rc::new(RefCell::new(Vec::new()));
    let cell = Rc::new(Cell::new(ptr::null_mut()));
    let state = Box::new(CallbackState {
        registry: registry.0,
        calls: calls.clone(),
        releases: releases.clone(),
        response: RefCell::new(Vec::new()),
        replace: Cell::new(false),
        fail: false,
        year: 3000,
        destroy: Some(cell.clone()),
    });
    assert_eq!(
        unsafe {
            formatjs_datetime_registry_calendar(
                registry.0,
                b"custom".as_ptr(),
                6,
                Box::into_raw(state).cast(),
                Some(callback),
                Some(release),
            )
        },
        0
    );
    let handle = formatter(
        &registry,
        json!({"calendar":"custom"}),
        json!({"year":"numeric"}),
    );
    let mut handle = handle;
    cell.set(handle.0.replace(ptr::null_mut()));
    handle.0 = cell.clone();
    let text = handle
        .query(json!({"op":"format","value":{"type":"number","value":"0"}}))
        .unwrap();
    assert!(text.contains("3000"));
    assert!(cell.get().is_null());
    let state = Box::new(CallbackState {
        registry: registry.0,
        calls,
        releases: releases.clone(),
        response: RefCell::new(Vec::new()),
        replace: Cell::new(false),
        fail: true,
        year: 4000,
        destroy: None,
    });
    assert_eq!(
        unsafe {
            formatjs_datetime_registry_calendar(
                registry.0,
                b"custom".as_ptr(),
                6,
                Box::into_raw(state).cast(),
                Some(callback),
                Some(release),
            )
        },
        0
    );
    let failure = formatter(
        &registry,
        json!({"calendar":"custom"}),
        json!({"year":"numeric"}),
    );
    assert_eq!(
        failure.query(json!({"op":"format","value":{"type":"number","value":"0"}})),
        Err(5)
    );
    drop(failure);
    drop(handle);
    drop(registry);
    assert_eq!(releases.get(), 2);
}

#[test]
fn abi_yearmonth_uses_reference_dates_beyond_numeric_timeclip() {
    let registry = Registry::new();
    let handle = formatter(
        &registry,
        json!({"calendar":"iso8601"}),
        json!({"year":"numeric","month":"long"}),
    );
    let text=handle.query(json!({"op":"format","value":{"type":"plain","kind":"PlainYearMonth","iso":"+275760-09-30[u-ca=iso8601]"}})).unwrap();
    assert_eq!(text, "\"275760 September\"");
    assert_eq!(
        handle.query(json!({"op":"format","value":{"type":"number","value":"8640001468800000"}})),
        Err(1)
    );
}

#[test]
fn abi_supported_locales_reads_only_its_matcher_option() {
    let registry = Registry::new();
    let request = r#"{"locales":["EN-us","zz","en-us","en"],"options":{"localeMatcher":"lookup","calendar":7,"hour12":[]}}"#;
    unsafe {
        let mut bytes = DateTimeBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(
            formatjs_datetime_supported(registry.0, request.as_ptr(), request.len(), &mut bytes),
            0
        );
        let values: Value =
            serde_json::from_slice(std::slice::from_raw_parts(bytes.data, bytes.len)).unwrap();
        assert_eq!(values, json!(["en-US", "en"]));
        formatjs_datetime_bytes_free(bytes);
        let invalid = request.replace("lookup", "invalid");
        assert_eq!(
            formatjs_datetime_supported(registry.0, invalid.as_ptr(), invalid.len(), &mut bytes),
            1
        );
        assert!(bytes.data.is_null());
        assert_eq!(bytes.len, 0);
    }
}

#[test]
fn host_records_validate_installation_and_kind_then_release_construction() {
    unsafe {
        let registry = Registry::new();
        let construction = Construction::begin(&registry);
        let raw = construction.0;
        std::mem::forget(construction);
        let mut records = ptr::null_mut();
        let mut other = ptr::null_mut();
        assert_eq!(formatjs_datetime_records_create(&mut records), 0);
        assert_eq!(formatjs_datetime_records_create(&mut other), 0);
        let mut ticket = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_records_construction(records, raw, &mut ticket),
            0
        );
        let mut found = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_records_get_construction(records, ticket, &mut found),
            0
        );
        assert_eq!(found, raw);
        assert_eq!(
            formatjs_datetime_records_get_construction(other, ticket, &mut found),
            2
        );
        assert!(found.is_null());
        let mut formatter = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_records_get_formatter(records, ticket, &mut formatter),
            2
        );
        assert!(formatter.is_null());
        assert_eq!(
            formatjs_datetime_records_release_construction(records, ticket),
            0
        );
        assert_eq!(
            formatjs_datetime_records_release_construction(records, ticket),
            0
        );
        assert_eq!(
            formatjs_datetime_records_get_construction(records, ticket, &mut found),
            0
        );
        assert!(found.is_null());
        let ticket = Box::from_raw(ticket);
        std::thread::spawn(move || formatjs_datetime_ticket_destroy(Box::into_raw(ticket)))
            .join()
            .unwrap();
        assert_eq!(formatjs_datetime_records_drain(records), 0);
        formatjs_datetime_records_destroy(records);
        formatjs_datetime_records_destroy(other);
    }
}

#[test]
fn abi_warm_formatter_reads_replacement_locale_names() {
    let registry = Registry::new();
    let handle = formatter(
        &registry,
        json!({}),
        json!({"year":"numeric","month":"long","day":"numeric"}),
    );
    let query = json!({"op":"format","value":{"type":"number","value":"0"}});
    assert!(handle.query(query.clone()).unwrap().contains("January"));
    let mut data: Value = serde_json::from_str(EN).unwrap();
    data["data"]["month"]["long"][0] = json!("Changed");
    assert_eq!(registry.load(0, &data.to_string()), 0);
    assert!(handle.query(query).unwrap().contains("Changed"));
}

#[test]
fn abi_temporal_timezone_query_returns_offsets_and_transitions() {
    let registry = Registry::new();
    assert_eq!(
        registry.load(
            2,
            r#"{"abbrvs":"EST|EDT","offsets":"-dw0|-b40","zones":["America/New_York|,0,0,0|2s,1,1,1|5k,0,0,0"]}"#
        ),
        0
    );
    let construction = Construction::begin(&registry);
    assert_eq!(construction.resolve(json!({})), 0);
    assert_eq!(construction.zone(json!("America/New_York")), 0);
    assert_eq!(construction.capture(json!({})), 0);
    let handle = construction.finish(json!({})).ok().unwrap();
    assert_eq!(
        handle
            .query(json!({"op":"temporalTimeZone","instant":"50000000000"}))
            .unwrap(),
        r#""-18000000000000""#
    );
    assert_eq!(
        handle
            .query(json!({"op":"temporalTimeZone","instant":"150000000000"}))
            .unwrap(),
        r#""-14400000000000""#
    );
    assert_eq!(
        handle
            .query(json!({"op":"temporalTimeZone","instant":"50000000000","direction":"next"}))
            .unwrap(),
        r#""100000000000""#
    );
    assert_eq!(
        handle
            .query(json!({"op":"temporalTimeZone","instant":"250000000000","direction":"previous"}))
            .unwrap(),
        r#""200000000000""#
    );
    assert_eq!(
        handle
            .query(json!({"op":"temporalTimeZone","instant":"250000000000","direction":"next"}))
            .unwrap(),
        "null"
    );
}

fn slice_of(value: &str) -> DateTimeSlice {
    DateTimeSlice {
        data: value.as_ptr(),
        len: value.len(),
    }
}

fn empty_slice() -> DateTimeSlice {
    DateTimeSlice {
        data: ptr::null(),
        len: 0,
    }
}

fn decode_packed_parts(bytes: &[u8]) -> Vec<(u8, u8, String)> {
    let count = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
    let mut offset = 4usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let kind = bytes[offset];
        let source = bytes[offset + 1];
        let len = u32::from_le_bytes(bytes[offset + 2..offset + 6].try_into().unwrap()) as usize;
        offset += 6;
        let value = std::str::from_utf8(&bytes[offset..offset + len])
            .unwrap()
            .to_owned();
        offset += len;
        out.push((kind, source, value));
    }
    assert_eq!(offset, bytes.len());
    out
}

fn empty_components() -> DateTimeComponents {
    DateTimeComponents {
        weekday: 0,
        era: 0,
        year: 0,
        month: 0,
        day: 0,
        day_period: 0,
        hour: 0,
        minute: 0,
        second: 0,
        fractional_second_digits: 0,
        time_zone_name: 0,
    }
}

#[test]
fn typed_default_create_and_packed_parts_match_json_abi() {
    let registry = Registry::new();
    let en = slice_of("en");
    let handle = unsafe {
        let mut raw = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_create_default_typed(registry.0, &en, 1, 1, 0, &mut raw),
            0
        );
        Handle(Rc::new(Cell::new(raw)))
    };

    let epoch = 1700000000000.0_f64;
    let epoch_end = 1700500000000.0_f64;

    // formatToParts packed vs JSON
    let json_parts: Value = serde_json::from_str(
        &handle
            .query(json!({"op":"parts","value":{"type":"number","value":"1700000000000"}}))
            .unwrap(),
    )
    .unwrap();
    let packed_parts = unsafe {
        let mut out = DateTimeBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(
            formatjs_datetime_format_to_parts_number(handle.0.get(), epoch, &mut out),
            0
        );
        let decoded = decode_packed_parts(std::slice::from_raw_parts(out.data, out.len));
        formatjs_datetime_bytes_free(out);
        decoded
    };
    assert_eq!(packed_parts.len(), json_parts.as_array().unwrap().len());
    for ((_, source, value), expected) in packed_parts.iter().zip(json_parts.as_array().unwrap()) {
        assert_eq!(*source, 0);
        assert_eq!(value, expected["value"].as_str().unwrap());
    }

    // formatRange numeric vs JSON
    let json_range: String = serde_json::from_str(
        &handle
            .query(json!({
                "op":"range",
                "first":{"type":"number","value":"1700000000000"},
                "second":{"type":"number","value":"1700500000000"}
            }))
            .unwrap(),
    )
    .unwrap();
    let typed_range = unsafe {
        let mut out = DateTimeBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(
            formatjs_datetime_format_range_numbers(handle.0.get(), epoch, epoch_end, &mut out),
            0
        );
        let text = std::str::from_utf8(std::slice::from_raw_parts(out.data, out.len))
            .unwrap()
            .to_owned();
        formatjs_datetime_bytes_free(out);
        text
    };
    assert_eq!(typed_range, json_range);

    // formatRangeToParts packed vs JSON
    let json_range_parts: Value = serde_json::from_str(
        &handle
            .query(json!({
                "op":"rangeParts",
                "first":{"type":"number","value":"1700000000000"},
                "second":{"type":"number","value":"1700500000000"}
            }))
            .unwrap(),
    )
    .unwrap();
    let packed_range_parts = unsafe {
        let mut out = DateTimeBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(
            formatjs_datetime_format_range_to_parts_numbers(
                handle.0.get(),
                epoch,
                epoch_end,
                &mut out
            ),
            0
        );
        let decoded = decode_packed_parts(std::slice::from_raw_parts(out.data, out.len));
        formatjs_datetime_bytes_free(out);
        decoded
    };
    assert_eq!(
        packed_range_parts.len(),
        json_range_parts.as_array().unwrap().len()
    );
    for ((_, source, value), expected) in packed_range_parts
        .iter()
        .zip(json_range_parts.as_array().unwrap())
    {
        let expected_source = match expected["source"].as_str().unwrap() {
            "startRange" => 1,
            "shared" => 2,
            "endRange" => 3,
            other => panic!("unexpected source {other}"),
        };
        assert_eq!(*source, expected_source);
        assert_eq!(value, expected["value"].as_str().unwrap());
    }

    // NaN yields RangeError (status 1)
    unsafe {
        let mut out = DateTimeBytes {
            data: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(
            formatjs_datetime_format_to_parts_number(handle.0.get(), f64::NAN, &mut out),
            1
        );
        assert_eq!(
            formatjs_datetime_format_range_numbers(handle.0.get(), f64::NAN, epoch_end, &mut out),
            1
        );
        assert_eq!(
            formatjs_datetime_format_range_to_parts_numbers(
                handle.0.get(),
                epoch,
                f64::NAN,
                &mut out
            ),
            1
        );
    }
}

#[test]
fn typed_staged_create_handles_components_styles_and_errors() {
    let registry = Registry::new();
    let en = slice_of("en");
    let resolve = DateTimeResolveOptions {
        locale_matcher: 0,
        hour12: 0,
        hour_cycle: 3, // h23
        already_canonical: 1,
        calendar: empty_slice(),
        numbering_system: empty_slice(),
    };
    let components = DateTimeComponents {
        year: 2,   // numeric
        month: 5,  // long
        day: 2,    // numeric
        hour: 1,   // 2-digit
        minute: 1, // 2-digit
        ..empty_components()
    };
    let create = DateTimeCreateOptions {
        format_matcher: 0,
        date_style: 0,
        time_style: 0,
        zoned_locale: 0,
        date_locale: 0,
    };

    // Components path
    let handle = unsafe {
        let mut construction = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_begin_resolve_typed(registry.0, &en, 1, &resolve, &mut construction),
            0
        );
        let tz = "UTC";
        assert_eq!(
            formatjs_datetime_zone_typed(construction, tz.as_ptr(), tz.len(), 1),
            0
        );
        assert_eq!(
            formatjs_datetime_capture_typed(construction, &components),
            0
        );
        let mut raw = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_create_typed(construction, &create, &mut raw),
            0
        );
        formatjs_datetime_construction_destroy(construction);
        Handle(Rc::new(Cell::new(raw)))
    };
    let resolved: Value =
        serde_json::from_str(&handle.query(json!({"op":"resolved"})).unwrap()).unwrap();
    assert_eq!(resolved["hourCycle"], "h23");
    assert_eq!(resolved["year"], "numeric");
    assert_eq!(resolved["month"], "long");

    // Styles + components mutual exclusion -> TypeError (status 4)
    unsafe {
        let mut construction = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_begin_resolve_typed(registry.0, &en, 1, &resolve, &mut construction),
            0
        );
        assert_eq!(
            formatjs_datetime_zone_typed(construction, ptr::null(), 0, 0),
            0
        );
        assert_eq!(
            formatjs_datetime_capture_typed(construction, &components),
            0
        );
        let bad_create = DateTimeCreateOptions {
            format_matcher: 0,
            date_style: 1, // full
            time_style: 0,
            zoned_locale: 0,
            date_locale: 0,
        };
        let mut raw = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_create_typed(construction, &bad_create, &mut raw),
            4
        );
        assert!(raw.is_null());
        formatjs_datetime_construction_destroy(construction);
    }

    // Invalid timeZone -> RangeError (status 1)
    unsafe {
        let mut construction = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_begin_resolve_typed(registry.0, &en, 1, &resolve, &mut construction),
            0
        );
        let bad_tz = "Mars/Olympus_Mons";
        assert_eq!(
            formatjs_datetime_zone_typed(construction, bad_tz.as_ptr(), bad_tz.len(), 1),
            1
        );
        formatjs_datetime_construction_destroy(construction);
    }
}

fn slice_str(s: DateTimeSlice) -> &'static str {
    if s.len == 0 {
        ""
    } else {
        unsafe { std::str::from_utf8(std::slice::from_raw_parts(s.data, s.len)).unwrap() }
    }
}

fn decode_packed_strings(buffer: DateTimeBytes) -> Vec<String> {
    let bytes = unsafe {
        if buffer.len == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(buffer.data, buffer.len)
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
    unsafe { formatjs_datetime_bytes_free(buffer) };
    out
}

#[test]
fn typed_resolved_and_supported() {
    let registry = Registry::new();
    let en = DateTimeSlice {
        data: b"en-US".as_ptr(),
        len: 5,
    };
    let fr = DateTimeSlice {
        data: b"fr-FR".as_ptr(),
        len: 5,
    };
    let requested = [fr, en];
    let mut supported_buf = DateTimeBytes {
        data: ptr::null_mut(),
        len: 0,
    };
    assert_eq!(
        unsafe {
            formatjs_datetime_supported_typed(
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

    let resolve = DateTimeResolveOptions {
        locale_matcher: 0,
        calendar: DateTimeSlice {
            data: ptr::null(),
            len: 0,
        },
        numbering_system: DateTimeSlice {
            data: ptr::null(),
            len: 0,
        },
        hour12: 1, // false -> h23
        hour_cycle: 0,
        already_canonical: 0,
    };
    let components = DateTimeComponents {
        weekday: 0,
        era: 0,
        year: 2,  // numeric
        month: 5, // long
        day: 2,   // numeric
        day_period: 0,
        hour: 2,
        minute: 2,
        second: 0,
        fractional_second_digits: 0,
        time_zone_name: 0,
    };
    let create = DateTimeCreateOptions {
        format_matcher: 0,
        date_style: 0,
        time_style: 0,
        zoned_locale: 0,
        date_locale: 0,
    };
    let handle = unsafe {
        let mut construction = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_begin_resolve_typed(registry.0, &en, 1, &resolve, &mut construction),
            0
        );
        assert_eq!(
            formatjs_datetime_zone_typed(construction, ptr::null(), 0, 0),
            0
        );
        assert_eq!(
            formatjs_datetime_capture_typed(construction, &components),
            0
        );
        let mut raw = ptr::null_mut();
        assert_eq!(
            formatjs_datetime_create_typed(construction, &create, &mut raw),
            0
        );
        formatjs_datetime_construction_destroy(construction);
        Handle(Rc::new(Cell::new(raw)))
    };

    let empty = DateTimeSlice {
        data: ptr::null(),
        len: 0,
    };
    let mut resolved = DateTimeResolved {
        locale: empty,
        calendar: empty,
        numbering_system: empty,
        time_zone: empty,
        hour_cycle: 0,
        hour12: 0,
        components: DateTimeComponents {
            weekday: 0,
            era: 0,
            year: 0,
            month: 0,
            day: 0,
            day_period: 0,
            hour: 0,
            minute: 0,
            second: 0,
            fractional_second_digits: 0,
            time_zone_name: 0,
        },
        date_style: 0,
        time_style: 0,
    };
    assert_eq!(
        unsafe { formatjs_datetime_resolved_typed(handle.0.get(), &mut resolved) },
        0
    );
    assert_eq!(slice_str(resolved.locale), "en-US");
    assert_eq!(slice_str(resolved.calendar), "gregory");
    assert_eq!(slice_str(resolved.numbering_system), "latn");
    assert_eq!(slice_str(resolved.time_zone), "UTC");
    assert_eq!(resolved.hour_cycle, 3); // h23
    assert_eq!(resolved.hour12, 1); // false
    assert_eq!(resolved.components.year, 2); // numeric
    assert_eq!(resolved.components.month, 5); // long
    assert_eq!(resolved.components.day, 2); // numeric
    assert_eq!(resolved.components.hour, 1); // 2-digit in en h23 pattern
    assert_eq!(resolved.components.minute, 1); // 2-digit
    assert_eq!(resolved.date_style, 0);
    assert_eq!(resolved.time_style, 0);
}
