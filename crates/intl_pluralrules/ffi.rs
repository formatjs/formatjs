//! Owned PluralRules handles for JSI. Only coerced primitives cross this ABI;
//! no runtime pointers, JS values or C++ exceptions enter Rust.

use crate::{
    Error, digits,
    instance::{Options, PluralRules},
    registry::Registry,
};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::{
    borrow::Cow,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice, str,
};

pub struct PluralRegistry(Registry);
pub struct PluralHandle(PluralRules);

#[repr(C)]
pub struct PluralBytes {
    pub data: *mut u8,
    pub len: usize,
}
#[repr(C)]
pub struct PluralLocaleSlice {
    pub data: *const u8,
    pub len: usize,
}
#[repr(C)]
pub struct PluralOptions {
    pub kind: u8,
    pub notation: u8,
    pub compact_display: u8,
    pub rounding_mode: u8,
    pub rounding_priority: u8,
    pub trailing_zero_display: u8,
    pub minimum_integer_digits: u8,
    pub digit_flags: u8,
    pub minimum_fraction_digits: u8,
    pub maximum_fraction_digits: u8,
    pub minimum_significant_digits: u8,
    pub maximum_significant_digits: u8,
    pub rounding_increment: u16,
}
impl PluralBytes {
    const EMPTY: Self = Self {
        data: ptr::null_mut(),
        len: 0,
    };
}

fn guarded(call: impl FnOnce() -> Result<(), i32>) -> i32 {
    catch_unwind(AssertUnwindSafe(call))
        .map(|value| value.err().unwrap_or(0))
        .unwrap_or(3)
}
fn status(error: Error) -> i32 {
    match error {
        Error::Digits(digits::Error::Type(_)) => 4,
        _ => 1,
    }
}
unsafe fn input<'a>(data: *const u8, len: usize) -> Result<&'a str, i32> {
    if len > isize::MAX as usize {
        return Err(2);
    }
    if data.is_null() {
        return if len == 0 { Ok("") } else { Err(2) };
    }
    str::from_utf8(unsafe { slice::from_raw_parts(data, len) }).map_err(|_| 2)
}
unsafe fn output(value: Value, out: *mut PluralBytes) {
    unsafe { output_raw_bytes(value.to_string().into_bytes().into_boxed_slice(), out) };
}
unsafe fn output_raw_bytes(bytes: Box<[u8]>, out: *mut PluralBytes) {
    let len = bytes.len();
    let data = Box::into_raw(bytes).cast::<u8>();
    unsafe {
        out.write(PluralBytes { data, len });
    }
}

unsafe fn read_locales(
    locales: *const PluralLocaleSlice,
    locales_len: usize,
) -> Result<Vec<String>, i32> {
    if locales_len > isize::MAX as usize / std::mem::size_of::<PluralLocaleSlice>()
        || (locales_len != 0 && locales.is_null())
    {
        return Err(2);
    }
    if locales_len == 0 {
        return Ok(Vec::new());
    }
    let items = unsafe { slice::from_raw_parts(locales, locales_len) };
    let mut requested = Vec::with_capacity(locales_len);
    for item in items {
        requested.push(unsafe { input(item.data, item.len)? }.to_owned());
    }
    Ok(requested)
}

fn typed_options(raw: &PluralOptions) -> Result<Options, i32> {
    let kind = match raw.kind {
        0 => "cardinal",
        1 => "ordinal",
        _ => return Err(1),
    };
    let notation = match raw.notation {
        0 => "standard",
        1 => "scientific",
        2 => "engineering",
        3 => "compact",
        _ => return Err(1),
    };
    let compact_display = match raw.compact_display {
        0 => "short",
        1 => "long",
        _ => return Err(1),
    };
    let rounding_mode = match raw.rounding_mode {
        0 => "ceil",
        1 => "floor",
        2 => "expand",
        3 => "trunc",
        4 => "halfCeil",
        5 => "halfFloor",
        6 => "halfExpand",
        7 => "halfTrunc",
        8 => "halfEven",
        _ => return Err(1),
    };
    let rounding_priority = match raw.rounding_priority {
        0 => "auto",
        1 => "morePrecision",
        2 => "lessPrecision",
        _ => return Err(1),
    };
    let trailing_zero_display = match raw.trailing_zero_display {
        0 => "auto",
        1 => "stripIfInteger",
        2 => "stripToMinimum",
        _ => return Err(1),
    };
    Ok(Options {
        kind: Some(kind.to_owned()),
        notation: Some(notation.to_owned()),
        compact_display: Some(compact_display.to_owned()),
        digits: digits::Options {
            minimum_integer_digits: Some(f64::from(raw.minimum_integer_digits)),
            minimum_fraction_digits: (raw.digit_flags & 1 != 0)
                .then(|| f64::from(raw.minimum_fraction_digits)),
            maximum_fraction_digits: (raw.digit_flags & 2 != 0)
                .then(|| f64::from(raw.maximum_fraction_digits)),
            minimum_significant_digits: (raw.digit_flags & 4 != 0)
                .then(|| f64::from(raw.minimum_significant_digits)),
            maximum_significant_digits: (raw.digit_flags & 8 != 0)
                .then(|| f64::from(raw.maximum_significant_digits)),
            rounding_increment: Some(f64::from(raw.rounding_increment)),
            rounding_mode: Some(rounding_mode.to_owned()),
            rounding_priority: Some(rounding_priority.to_owned()),
            trailing_zero_display: Some(trailing_zero_display.to_owned()),
        },
    })
}

fn format_f64<'a>(value: f64, buf: &'a mut [u8; 24]) -> Cow<'a, str> {
    if value.is_nan() {
        return Cow::Borrowed("NaN");
    }
    if value == f64::INFINITY {
        return Cow::Borrowed("Infinity");
    }
    if value == f64::NEG_INFINITY {
        return Cow::Borrowed("-Infinity");
    }
    if value == 0.0 {
        return if value.is_sign_negative() {
            Cow::Borrowed("-0")
        } else {
            Cow::Borrowed("0")
        };
    }
    if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        let n = value as i64;
        let negative = n < 0;
        let mut u = if negative { n.unsigned_abs() } else { n as u64 };
        let mut pos = buf.len();
        while u > 0 {
            pos -= 1;
            buf[pos] = b'0' + (u % 10) as u8;
            u /= 10;
        }
        if negative {
            pos -= 1;
            buf[pos] = b'-';
        }
        return Cow::Borrowed(unsafe { str::from_utf8_unchecked(&buf[pos..]) });
    }
    Cow::Owned(value.to_string())
}

fn number(object: &Map<String, Value>, name: &str) -> Result<Option<f64>, i32> {
    let Some(value) = object.get(name) else {
        return Ok(None);
    };
    // JSON cannot encode non-finite Numbers. The private host protocol uses
    // these three strings after ToNumber; inactive digit options stay lazy.
    Ok(Some(match value {
        Value::Number(number) => number.as_f64().ok_or(2)?,
        Value::String(value) if value == "NaN" => f64::NAN,
        Value::String(value) if value == "Infinity" => f64::INFINITY,
        Value::String(value) if value == "-Infinity" => f64::NEG_INFINITY,
        _ => return Err(2),
    }))
}
fn string(object: &Map<String, Value>, name: &str) -> Result<Option<String>, i32> {
    object
        .get(name)
        .map(|value| value.as_str().map(str::to_owned).ok_or(2))
        .transpose()
}
fn options(json: &str) -> Result<Options, i32> {
    let value: Value = serde_json::from_str(json).map_err(|_| 2)?;
    let object = value.as_object().ok_or(2)?;
    Ok(Options {
        kind: string(object, "type")?,
        notation: string(object, "notation")?,
        compact_display: string(object, "compactDisplay")?,
        digits: digits::Options {
            minimum_integer_digits: number(object, "minimumIntegerDigits")?,
            minimum_fraction_digits: number(object, "minimumFractionDigits")?,
            maximum_fraction_digits: number(object, "maximumFractionDigits")?,
            minimum_significant_digits: number(object, "minimumSignificantDigits")?,
            maximum_significant_digits: number(object, "maximumSignificantDigits")?,
            rounding_increment: number(object, "roundingIncrement")?,
            rounding_mode: string(object, "roundingMode")?,
            rounding_priority: string(object, "roundingPriority")?,
            trailing_zero_display: string(object, "trailingZeroDisplay")?,
        },
    })
}

/// Status: 0 success, 1 RangeError/data error, 2 invalid ABI input, 3 panic,
/// 4 TypeError. Successful handles belong to caller and must be destroyed once.
/// # Safety
/// `out` is writable. Registry mutation requires exclusive access to its handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_registry_create(out: *mut *mut PluralRegistry) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    guarded(|| {
        unsafe {
            out.write(Box::into_raw(Box::new(PluralRegistry(Registry::initial()))));
        }
        Ok(())
    })
}

/// Load one pack atomically. Uses the same status codes as registry_create.
/// # Safety
/// `registry` is live and exclusively borrowed; data is readable for len bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_registry_load(
    registry: *mut PluralRegistry,
    data: *const u8,
    len: usize,
) -> i32 {
    if registry.is_null() {
        return 2;
    }
    guarded(|| unsafe {
        (&mut *registry)
            .0
            .add_locale_data(input(data, len)?)
            .map_err(status)
    })
}

/// Return current available/default locales as fresh owned JSON bytes.
/// # Safety
/// `registry` is live; `out` is writable. Free successful output exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_registry_info(
    registry: *const PluralRegistry,
    out: *mut PluralBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(PluralBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let registry = unsafe { &(*registry).0 };
        unsafe {
            output(
                json!({"available":registry.available_locales(),"default":registry.default_locale()}),
                out,
            );
        }
        Ok(())
    })
}

/// Create from an already negotiated AvailableLocales entry and coerced options.
/// The resulting instance does not borrow its registry or input buffers.
/// # Safety
/// Registry is live; string inputs are readable for their lengths; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_create(
    registry: *const PluralRegistry,
    locale: *const u8,
    locale_len: usize,
    data: *const u8,
    len: usize,
    out: *mut *mut PluralHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let locale = unsafe { input(locale, locale_len)? };
        let options = options(unsafe { input(data, len)? })?;
        let rules = unsafe { (*registry).0.create(locale, &options) }.map_err(status)?;
        unsafe {
            out.write(Box::into_raw(Box::new(PluralHandle(rules))));
        }
        Ok(())
    })
}

#[derive(Deserialize)]
#[serde(tag = "method", rename_all = "camelCase")]
enum Query {
    ResolvedOptions,
    Select {
        value: String,
        #[serde(default)]
        mathematical: bool,
        #[serde(default)]
        bigint: bool,
        #[serde(default)]
        string: bool,
    },
    SelectRange {
        start: String,
        end: String,
        #[serde(default)]
        mathematical: bool,
        #[serde(default, rename = "startBigint")]
        start_bigint: bool,
        #[serde(default, rename = "endBigint")]
        end_bigint: bool,
        #[serde(default, rename = "startString")]
        start_string: bool,
        #[serde(default, rename = "endString")]
        end_string: bool,
    },
}

#[derive(Deserialize)]
struct MatchRequest {
    requested: Vec<String>,
    #[serde(default)]
    lookup: bool,
    #[serde(default)]
    supported: bool,
}

/// Match already canonicalized requested tags against currently loaded data.
/// # Safety
/// Registry is live; input bytes readable; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_registry_match(
    registry: *const PluralRegistry,
    data: *const u8,
    len: usize,
    out: *mut PluralBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(PluralBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let request: MatchRequest =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let registry = unsafe { &(*registry).0 };
        let result = if request.supported {
            json!(
                formatjs_intl_locale::matcher::filter(
                    registry.available_locales(),
                    &request.requested,
                    request.lookup,
                )
                .map_err(|_| 1)?
            )
        } else {
            json!(
                registry
                    .negotiate(&request.requested, request.lookup)
                    .map_err(status)?
            )
        };
        unsafe {
            output(result, out);
        }
        Ok(())
    })
}

/// Query an immutable instance. Selection receives normalized decimals or
/// primitive text with mathematical=true; outputs are fresh owned JSON bytes.
/// # Safety
/// Handle is live; query bytes readable; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_query(
    handle: *const PluralHandle,
    data: *const u8,
    len: usize,
    out: *mut PluralBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(PluralBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let query: Query = serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let rules = unsafe { &(*handle).0 };
        let result = match query {
            Query::ResolvedOptions => {
                serde_json::to_value(rules.resolved_options()).map_err(|_| 2)?
            }
            Query::Select {
                value,
                mathematical,
                bigint,
                string,
            } => json!(
                if mathematical {
                    rules.select_input(&value, bigint, string)
                } else {
                    rules.select(&value)
                }
                .map_err(status)?
            ),
            Query::SelectRange {
                start,
                end,
                mathematical,
                start_bigint,
                end_bigint,
                start_string,
                end_string,
            } => {
                json!(
                    if mathematical {
                        rules.select_range_input(
                            &start,
                            &end,
                            start_bigint,
                            end_bigint,
                            start_string,
                            end_string,
                        )
                    } else {
                        rules.select_range(&start, &end)
                    }
                    .map_err(status)?
                )
            }
        };
        unsafe {
            output(result, out);
        }
        Ok(())
    })
}

/// Select a plural category from the already coerced mathematical text.
/// # Safety
/// Handle is live; value bytes readable; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_select(
    handle: *const PluralHandle,
    value: *const u8,
    len: usize,
    bigint: bool,
    out: *mut u8,
) -> i32 {
    unsafe { formatjs_plural_select_input(handle, value, len, bigint, false, out) }
}

/// Select with the original primitive kind, retaining numeric-string precision.
/// # Safety
/// Handle live; input readable for len bytes; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_select_input(
    handle: *const PluralHandle,
    value: *const u8,
    len: usize,
    bigint: bool,
    string: bool,
    out: *mut u8,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(255) };
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let value = unsafe { input(value, len)? };
        let category = unsafe { &(*handle).0 }
            .select_input(value, bigint, string)
            .map_err(status)?;
        unsafe { out.write(category_index(category)?) };
        Ok(())
    })
}

fn category_index(category: &str) -> Result<u8, i32> {
    match category {
        "zero" => Ok(0),
        "one" => Ok(1),
        "two" => Ok(2),
        "few" => Ok(3),
        "many" => Ok(4),
        "other" => Ok(5),
        _ => Err(3),
    }
}

/// Select a range category from already coerced mathematical text.
/// Category order: zero, one, two, few, many, other. Errors leave out=255.
/// # Safety
/// Handle live; endpoint bytes readable for their lengths; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_select_range(
    handle: *const PluralHandle,
    start: *const u8,
    start_len: usize,
    start_bigint: bool,
    end: *const u8,
    end_len: usize,
    end_bigint: bool,
    out: *mut u8,
) -> i32 {
    unsafe {
        formatjs_plural_select_range_input(
            handle,
            start,
            start_len,
            start_bigint,
            false,
            end,
            end_len,
            end_bigint,
            false,
            out,
        )
    }
}

/// Select a range with each endpoint's original primitive kind.
/// # Safety
/// Handle live; endpoint bytes readable; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_select_range_input(
    handle: *const PluralHandle,
    start: *const u8,
    start_len: usize,
    start_bigint: bool,
    start_string: bool,
    end: *const u8,
    end_len: usize,
    end_bigint: bool,
    end_string: bool,
    out: *mut u8,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(255) };
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let start = unsafe { input(start, start_len)? };
        let end = unsafe { input(end, end_len)? };
        let category = unsafe { &(*handle).0 }
            .select_range_input(
                start,
                end,
                start_bigint,
                end_bigint,
                start_string,
                end_string,
            )
            .map_err(status)?;
        unsafe { out.write(category_index(category)?) };
        Ok(())
    })
}

/// Typed zero-JSON locale negotiation. Returns raw UTF-8 locale tag bytes (not JSON).
/// # Safety
/// Registry is live; `locales` readable for `locales_len` entries; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_registry_negotiate_typed(
    registry: *const PluralRegistry,
    locales: *const PluralLocaleSlice,
    locales_len: usize,
    lookup: bool,
    out: *mut PluralBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(PluralBytes::EMPTY) };
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locales(locales, locales_len)? };
        let registry = unsafe { &(*registry).0 };
        let matched = registry.negotiate(&requested, lookup).map_err(status)?;
        unsafe { output_raw_bytes(matched.into_bytes().into_boxed_slice(), out) };
        Ok(())
    })
}

/// Typed zero-JSON constructor from an already negotiated locale and optional typed options.
/// When `options` is null, uses `Options::default()`.
/// # Safety
/// Registry is live; locale readable; `options` null or readable; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_create_typed(
    registry: *const PluralRegistry,
    locale: *const u8,
    locale_len: usize,
    options: *const PluralOptions,
    out: *mut *mut PluralHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let locale = unsafe { input(locale, locale_len)? };
        let options = if options.is_null() {
            Options::default()
        } else {
            typed_options(unsafe { &*options })?
        };
        let rules = unsafe { (*registry).0.create(locale, &options) }.map_err(status)?;
        unsafe { out.write(Box::into_raw(Box::new(PluralHandle(rules)))) };
        Ok(())
    })
}

/// Select a plural category directly from an IEEE-754 `f64` without string conversion in JS.
/// # Safety
/// Handle is live; `out` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_select_number(
    handle: *const PluralHandle,
    value: f64,
    out: *mut u8,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(255) };
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let mut buf = [0u8; 24];
        let text = format_f64(value, &mut buf);
        let category = unsafe { &(*handle).0 }.select(&text).map_err(status)?;
        unsafe { out.write(category_index(category)?) };
        Ok(())
    })
}

/// Select a plural range category directly from two IEEE-754 `f64` endpoints.
/// # Safety
/// Handle is live; `out` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_select_range_numbers(
    handle: *const PluralHandle,
    start: f64,
    end: f64,
    out: *mut u8,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(255) };
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        if start.is_nan() || end.is_nan() {
            return Err(1);
        }
        let mut start_buf = [0u8; 24];
        let mut end_buf = [0u8; 24];
        let start_text = format_f64(start, &mut start_buf);
        let end_text = format_f64(end, &mut end_buf);
        let category = unsafe { &(*handle).0 }
            .select_range(&start_text, &end_text)
            .map_err(status)?;
        unsafe { out.write(category_index(category)?) };
        Ok(())
    })
}

/// # Safety
/// Registry is null or a live owned handle. No call may still borrow it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_registry_destroy(handle: *mut PluralRegistry) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Instance is null or a live owned handle. No call may still borrow it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_destroy(handle: *mut PluralHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Value is empty or an unreleased result returned by this module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_plural_bytes_free(value: PluralBytes) {
    if !value.data.is_null() {
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(value.data, value.len)) });
    }
}
