//! Coerced primitive text only. Handles and results never borrow host runtime state.
use crate::{Error, Grouping, NumberFormat, Options, ResolvedLocale, metadata, registry::Registry};
use formatjs_intl_pluralrules::mathematical::MathematicalValue;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice, str,
};

pub struct NumberRegistry(Registry);
pub struct NumberHandle(NumberFormat);
pub struct NumberResolution(ResolvedLocale);
#[repr(C)]
pub struct NumberBytes {
    pub data: *mut u8,
    pub len: usize,
}
#[repr(C)]
pub struct NumberSlice {
    pub data: *const u8,
    pub len: usize,
}
#[repr(C)]
pub struct NumberOptions {
    pub style: u8,
    pub currency: NumberSlice,
    pub currency_display: u8,
    pub currency_sign: u8,
    pub unit: NumberSlice,
    pub unit_display: u8,
    pub notation: u8,
    pub compact_display: u8,
    pub use_grouping: u8,
    pub sign_display: u8,
    pub rounding_mode: u8,
    pub rounding_priority: u8,
    pub trailing_zero_display: u8,
    pub minimum_integer_digits: i16,
    pub minimum_fraction_digits: i16,
    pub maximum_fraction_digits: i16,
    pub minimum_significant_digits: i16,
    pub maximum_significant_digits: i16,
    pub rounding_increment: i16,
}
#[repr(C)]
pub struct NumberResolved {
    pub locale: NumberSlice,
    pub numbering_system: NumberSlice,
    pub currency: NumberSlice,
    pub unit: NumberSlice,
    pub style: u8,
    pub currency_display: u8,
    pub currency_sign: u8,
    pub unit_display: u8,
    pub use_grouping: u8,
    pub notation: u8,
    pub compact_display: u8,
    pub sign_display: u8,
    pub rounding_mode: u8,
    pub rounding_priority: u8,
    pub trailing_zero_display: u8,
    pub minimum_integer_digits: u8,
    pub minimum_fraction_digits: i16,
    pub maximum_fraction_digits: i16,
    pub minimum_significant_digits: i16,
    pub maximum_significant_digits: i16,
    pub rounding_increment: u16,
}
impl NumberSlice {
    const EMPTY: Self = Self {
        data: ptr::null(),
        len: 0,
    };
    fn from_str(text: &str) -> Self {
        Self {
            data: text.as_ptr(),
            len: text.len(),
        }
    }
}
impl NumberBytes {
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
        Error::Type(_) => 4,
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
unsafe fn output(value: Value, out: *mut NumberBytes) {
    unsafe { output_bytes(value.to_string().into_bytes(), out) };
}
unsafe fn output_bytes(value: Vec<u8>, out: *mut NumberBytes) {
    let data = value.into_boxed_slice();
    let len = data.len();
    unsafe {
        out.write(NumberBytes {
            data: Box::into_raw(data).cast::<u8>(),
            len,
        });
    }
}
fn options(value: Value) -> Result<Options, i32> {
    let mut object = value.as_object().cloned().ok_or(2)?;
    if object.contains_key("localeMatcher") || object.contains_key("numberingSystem") {
        return Err(2);
    }
    let mut number = |key: &str| -> Result<Option<f64>, i32> {
        object
            .remove(key)
            .map(|value| match value {
                Value::Number(value) => value.as_f64().ok_or(2),
                Value::String(value) => match value.as_str() {
                    "NaN" => Ok(f64::NAN),
                    "Infinity" => Ok(f64::INFINITY),
                    "-Infinity" => Ok(f64::NEG_INFINITY),
                    _ => Err(2),
                },
                _ => Err(2),
            })
            .transpose()
    };
    // JSON cannot carry nonfinite Numbers; preserve them until active precision
    // validation. Inactive fraction/significant options must remain lazy.
    let minimum_integer = number("minimumIntegerDigits")?;
    let minimum_fraction = number("minimumFractionDigits")?;
    let maximum_fraction = number("maximumFractionDigits")?;
    let minimum_significant = number("minimumSignificantDigits")?;
    let maximum_significant = number("maximumSignificantDigits")?;
    let increment = number("roundingIncrement")?;
    let mut options: Options = serde_json::from_value(Value::Object(object)).map_err(|_| 2)?;
    options.digits.minimum_integer_digits = minimum_integer;
    options.digits.minimum_fraction_digits = minimum_fraction;
    options.digits.maximum_fraction_digits = maximum_fraction;
    options.digits.minimum_significant_digits = minimum_significant;
    options.digits.maximum_significant_digits = maximum_significant;
    options.digits.rounding_increment = increment;
    Ok(options)
}

/// Status: 0 success, 1 RangeError/data error, 2 invalid ABI input, 3 panic,
/// 4 TypeError. Successful handles and bytes belong to the caller.
/// # Safety
/// Out is writable. Registry mutation requires exclusive access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_registry_create(out: *mut *mut NumberRegistry) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    guarded(|| {
        unsafe {
            out.write(Box::into_raw(Box::new(NumberRegistry(Registry::initial()))));
        }
        Ok(())
    })
}
/// # Safety
/// Registry live and exclusively borrowed; input readable for len bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_registry_load(
    registry: *mut NumberRegistry,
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
#[derive(Deserialize)]
struct UnitUpdate {
    locale: String,
    data: Value,
}
/// Extend shared units, including records held by existing formatters.
/// # Safety
/// Registry live; input readable for len bytes. No concurrent registry mutation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_registry_units(
    registry: *const NumberRegistry,
    data: *const u8,
    len: usize,
) -> i32 {
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let update: UnitUpdate =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        unsafe { &(*registry).0 }
            .add_unit_data(&update.locale, &update.data.to_string())
            .map_err(status)
    })
}
/// Return current locales plus static currency digits and sanctioned units.
/// # Safety
/// Registry live; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_registry_info(
    registry: *const NumberRegistry,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let registry = unsafe { &(*registry).0 };
        let metadata = metadata::load().map_err(status)?;
        unsafe {
            output(
                json!({"available":registry.available_locales(),"default":registry.default_locale(),"currencyDigits":metadata.currency_digits,"units":metadata.units}),
                out,
            );
        }
        Ok(())
    })
}
#[derive(Deserialize)]
struct ResolveRequest {
    locales: Vec<String>,
    #[serde(default)]
    options: ResolveOptions,
}
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ResolveOptions {
    locale_matcher: Option<String>,
    numbering_system: Option<String>,
}
/// Capture locale resolution before later option getters can replace registry data.
/// # Safety
/// Registry live; input readable for len bytes; out writable. Destroy handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_resolve(
    registry: *const NumberRegistry,
    data: *const u8,
    len: usize,
    out: *mut *mut NumberHandle,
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
        let request: ResolveRequest =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let options = Options {
            locale_matcher: request.options.locale_matcher,
            numbering_system: request.options.numbering_system,
            ..Default::default()
        };
        let model = unsafe { &(*registry).0 }
            .create(&request.locales, &options)
            .map_err(status)?;
        unsafe {
            out.write(Box::into_raw(Box::new(NumberHandle(model))));
        }
        Ok(())
    })
}
/// Configure formatting from a captured locale. Does not consult registry again.
/// # Safety
/// Resolved handle live; input readable for len bytes; out writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_create(
    resolved: *const NumberHandle,
    data: *const u8,
    len: usize,
    out: *mut *mut NumberHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if resolved.is_null() {
        return 2;
    }
    guarded(|| {
        let value: Value = serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let options = options(value)?;
        let model = unsafe { &(*resolved).0 }
            .reconfigure(&options)
            .map_err(status)?;
        unsafe {
            out.write(Box::into_raw(Box::new(NumberHandle(model))));
        }
        Ok(())
    })
}
#[derive(Deserialize)]
struct SupportedRequest {
    locales: Vec<String>,
    lookup: Option<bool>,
}
/// # Safety
/// Registry live; input readable for len bytes; out writable. Free result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_supported(
    registry: *const NumberRegistry,
    data: *const u8,
    len: usize,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let request: SupportedRequest =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let locales = formatjs_intl_getcanonicallocales::get_canonical_locales(&request.locales)
            .map_err(|_| 1)?;
        let available = unsafe { &(*registry).0 }.available_locales();
        let supported = formatjs_intl_locale::matcher::filter(
            available,
            &locales,
            request.lookup.unwrap_or(true),
        )
        .map_err(|_| 1)?;
        unsafe {
            output(json!(supported), out);
        }
        Ok(())
    })
}
#[derive(Deserialize)]
struct NumericInput {
    text: String,
    #[serde(default)]
    bigint: bool,
    #[serde(default)]
    string: bool,
}
impl NumericInput {
    fn mathematical(&self) -> MathematicalValue {
        MathematicalValue::from_input(&self.text, self.bigint, self.string)
    }
}
#[derive(Deserialize)]
#[serde(tag = "method", rename_all = "camelCase")]
enum Query {
    ResolvedOptions,
    Format {
        value: NumericInput,
    },
    FormatToParts {
        value: NumericInput,
    },
    FormatRange {
        start: NumericInput,
        end: NumericInput,
    },
    FormatRangeToParts {
        start: NumericInput,
        end: NumericInput,
    },
}
/// Host already performed ToPrimitive and rejected Symbols/undefined range endpoints.
/// # Safety
/// Handle live; input readable for len bytes; out writable. Free result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_query(
    handle: *const NumberHandle,
    data: *const u8,
    len: usize,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let query: Query = serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let model = unsafe { &(*handle).0 };
        let result = match query {
            Query::ResolvedOptions => {
                serde_json::to_value(model.resolved_options()).map_err(|_| 2)?
            }
            Query::Format { value } => {
                json!(model.format_value(&value.mathematical()).map_err(status)?)
            }
            Query::FormatToParts { value } => json!(
                model
                    .format_value_to_parts(&value.mathematical())
                    .map_err(status)?
            ),
            Query::FormatRange { start, end } => json!(
                model
                    .format_range_values(&start.mathematical(), &end.mathematical())
                    .map_err(status)?
            ),
            Query::FormatRangeToParts { start, end } => json!(
                model
                    .format_range_values_to_parts(&start.mathematical(), &end.mathematical())
                    .map_err(status)?
            ),
        };
        unsafe {
            output(result, out);
        }
        Ok(())
    })
}
unsafe fn with_locale_slices<T>(
    locales: *const NumberSlice,
    len: usize,
    f: impl FnOnce(&[&str]) -> Result<T, i32>,
) -> Result<T, i32> {
    if len == 0 {
        return f(&[]);
    }
    if locales.is_null() {
        return Err(2);
    }
    let items = unsafe { slice::from_raw_parts(locales, len) };
    if len <= 8 {
        let mut stack = [""; 8];
        for (slot, item) in stack.iter_mut().zip(items.iter()) {
            *slot = unsafe { input(item.data, item.len)? };
        }
        return f(&stack[..len]);
    }
    let mut owned = Vec::with_capacity(len);
    for item in items {
        owned.push(unsafe { input(item.data, item.len)? });
    }
    f(&owned)
}

unsafe fn typed_options<'a>(
    opts: &'a NumberOptions,
) -> Result<crate::options::TypedOptions<'a>, i32> {
    let currency = if opts.currency.len == 0 {
        None
    } else {
        Some(unsafe { input(opts.currency.data, opts.currency.len)? })
    };
    let unit = if opts.unit.len == 0 {
        None
    } else {
        Some(unsafe { input(opts.unit.data, opts.unit.len)? })
    };
    Ok(crate::options::TypedOptions {
        style: opts.style,
        currency,
        currency_display: opts.currency_display,
        currency_sign: opts.currency_sign,
        unit,
        unit_display: opts.unit_display,
        notation: opts.notation,
        compact_display: opts.compact_display,
        use_grouping: opts.use_grouping,
        sign_display: opts.sign_display,
        rounding_mode: opts.rounding_mode,
        rounding_priority: opts.rounding_priority,
        trailing_zero_display: opts.trailing_zero_display,
        minimum_integer_digits: opts.minimum_integer_digits,
        minimum_fraction_digits: opts.minimum_fraction_digits,
        maximum_fraction_digits: opts.maximum_fraction_digits,
        minimum_significant_digits: opts.minimum_significant_digits,
        maximum_significant_digits: opts.maximum_significant_digits,
        rounding_increment: opts.rounding_increment,
    })
}

fn format_f64_with<T>(
    model: &NumberFormat,
    value: f64,
    f: impl FnOnce(&NumberFormat, &str) -> Result<T, Error>,
) -> Result<T, Error> {
    if value.is_nan() {
        f(model, "NaN")
    } else if value.is_infinite() {
        f(
            model,
            if value.is_sign_negative() {
                "-Infinity"
            } else {
                "Infinity"
            },
        )
    } else if value == 0.0 {
        f(model, if value.is_sign_negative() { "-0" } else { "0" })
    } else {
        let abs = value.abs();
        let text = if !(1e-6..1e21).contains(&abs) {
            format!("{value:e}")
        } else {
            value.to_string()
        };
        f(model, &text)
    }
}

fn encode_parts(parts: &[crate::Part]) -> Vec<u8> {
    let mut cap = 4;
    for part in parts {
        cap += 6 + part.kind.len() + part.value.len();
    }
    let mut buf = Vec::with_capacity(cap);
    buf.extend_from_slice(&(parts.len() as u32).to_le_bytes());
    for part in parts {
        debug_assert!(part.kind.len() <= u8::MAX as usize);
        buf.push(part.kind.len() as u8);
        let source_id = match part.source {
            None => 0u8,
            Some("shared") => 1,
            Some("startRange") => 2,
            Some("endRange") => 3,
            Some(_) => 0,
        };
        buf.push(source_id);
        buf.extend_from_slice(&(part.value.len() as u32).to_le_bytes());
        buf.extend_from_slice(part.kind.as_bytes());
        buf.extend_from_slice(part.value.as_bytes());
    }
    buf
}

/// Typed locale resolution without JSON or constructing a throwaway NumberFormat.
/// # Safety
/// Registry live; locales readable for locales_len slices; numbering_system readable
/// for numbering_system_len bytes; out writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_resolve_typed(
    registry: *const NumberRegistry,
    locales: *const NumberSlice,
    locales_len: usize,
    lookup: bool,
    numbering_system: *const u8,
    numbering_system_len: usize,
    out: *mut *mut NumberResolution,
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
        let nu = if numbering_system_len == 0 {
            None
        } else {
            Some(unsafe { input(numbering_system, numbering_system_len)? })
        };
        let resolved = unsafe {
            with_locale_slices(locales, locales_len, |requested| {
                (*registry)
                    .0
                    .resolve_locale_slices(requested, lookup, nu, true)
                    .map_err(status)
            })?
        };
        unsafe {
            out.write(Box::into_raw(Box::new(NumberResolution(resolved))));
        }
        Ok(())
    })
}

/// Single-call typed constructor for default options (no options object).
/// # Safety
/// Registry live; locales readable for locales_len slices; out writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_create_default_typed(
    registry: *const NumberRegistry,
    locales: *const NumberSlice,
    locales_len: usize,
    out: *mut *mut NumberHandle,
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
        let resolved = unsafe {
            with_locale_slices(locales, locales_len, |requested| {
                (*registry)
                    .0
                    .resolve_locale_slices(requested, false, None, true)
                    .map_err(status)
            })?
        };
        let model =
            NumberFormat::into_formatter_typed(resolved, &crate::options::TypedOptions::DEFAULT)
                .map_err(status)?;
        unsafe {
            out.write(Box::into_raw(Box::new(NumberHandle(model))));
        }
        Ok(())
    })
}

/// Single-call typed constructor resolving locale and configuring options in one FFI call.
/// # Safety
/// Registry and opts live; locales readable for locales_len slices; nu readable for nu_len bytes; out writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_create_full_typed(
    registry: *const NumberRegistry,
    locales: *const NumberSlice,
    locales_len: usize,
    lookup: bool,
    numbering_system: *const u8,
    numbering_system_len: usize,
    opts: *const NumberOptions,
    out: *mut *mut NumberHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if registry.is_null() || opts.is_null() {
        return 2;
    }
    guarded(|| {
        let nu = if numbering_system_len == 0 {
            None
        } else {
            Some(unsafe { input(numbering_system, numbering_system_len)? })
        };
        let options = unsafe { typed_options(&*opts)? };
        let resolved = unsafe {
            with_locale_slices(locales, locales_len, |requested| {
                (*registry)
                    .0
                    .resolve_locale_slices(requested, lookup, nu, true)
                    .map_err(status)
            })?
        };
        let model = NumberFormat::into_formatter_typed(resolved, &options).map_err(status)?;
        unsafe {
            out.write(Box::into_raw(Box::new(NumberHandle(model))));
        }
        Ok(())
    })
}

/// Configure formatting from a captured typed locale snapshot without JSON.
/// # Safety
/// Resolved and opts live; out writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_create_typed(
    resolved: *const NumberResolution,
    opts: *const NumberOptions,
    out: *mut *mut NumberHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if resolved.is_null() || opts.is_null() {
        return 2;
    }
    guarded(|| {
        let options = unsafe { typed_options(&*opts)? };
        let model = NumberFormat::from_resolved_typed(unsafe { &(*resolved).0 }, &options)
            .map_err(status)?;
        unsafe {
            out.write(Box::into_raw(Box::new(NumberHandle(model))));
        }
        Ok(())
    })
}

/// Fast path for formatting a JS number directly into a caller-provided UTF-8 stack buffer.
/// If the formatted output fits in `buf_cap`, writes bytes to `buf` and sets `*out_len = len`
/// while leaving `*overflow_out` empty. Otherwise sets `*out_len = 0` and writes owned bytes
/// into `*overflow_out` (caller must free with `formatjs_number_free_bytes`).
/// # Safety
/// Handle live; `buf` writable for `buf_cap` bytes if `buf_cap > 0`; `out_len` and `overflow_out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_format_f64_into(
    handle: *const NumberHandle,
    value: f64,
    buf: *mut u8,
    buf_cap: usize,
    out_len: *mut usize,
    overflow_out: *mut NumberBytes,
) -> i32 {
    if out_len.is_null() || overflow_out.is_null() {
        return 2;
    }
    unsafe {
        out_len.write(0);
        overflow_out.write(NumberBytes::EMPTY);
    }
    if handle.is_null() || (buf_cap > 0 && buf.is_null()) {
        return 2;
    }
    guarded(|| {
        let model = unsafe { &(*handle).0 };
        let dst = if buf_cap == 0 {
            &mut [][..]
        } else {
            unsafe { slice::from_raw_parts_mut(buf, buf_cap) }
        };
        match model.format_f64_into(value, dst).map_err(status)? {
            Ok(len) => unsafe {
                out_len.write(len);
            },
            Err(owned) => unsafe {
                output_bytes(owned.into_bytes(), overflow_out);
            },
        }
        Ok(())
    })
}

/// Fast path for formatting a JS number directly to raw UTF-8 bytes without JSON.
/// # Safety
/// Handle live; out writable. Free result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_format_f64(
    handle: *const NumberHandle,
    value: f64,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let model = unsafe { &(*handle).0 };
        let formatted = model.format_f64(value).map_err(status)?;
        unsafe {
            output_bytes(formatted.into_bytes(), out);
        }
        Ok(())
    })
}

/// Fast path for formatToParts on a JS number returning packed binary parts without JSON.
/// # Safety
/// Handle live; out writable. Free result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_format_to_parts_f64(
    handle: *const NumberHandle,
    value: f64,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let model = unsafe { &(*handle).0 };
        let parts = format_f64_with(model, value, NumberFormat::format_to_parts).map_err(status)?;
        unsafe {
            output_bytes(encode_parts(&parts), out);
        }
        Ok(())
    })
}

/// Fast path for formatToParts on coerced string/bigint input returning packed binary parts without JSON.
/// # Safety
/// Handle live; text readable for text_len bytes; out writable. Free result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_format_to_parts_input(
    handle: *const NumberHandle,
    text: *const u8,
    text_len: usize,
    bigint: bool,
    string: bool,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let text = unsafe { input(text, text_len)? };
        let model = unsafe { &(*handle).0 };
        let value = MathematicalValue::from_input(text, bigint, string);
        let parts = model.format_value_to_parts(&value).map_err(status)?;
        unsafe {
            output_bytes(encode_parts(&parts), out);
        }
        Ok(())
    })
}

fn encode_strings(values: &[String]) -> Vec<u8> {
    let mut cap = 4;
    for value in values {
        cap += 4 + value.len();
    }
    let mut buf = Vec::with_capacity(cap);
    buf.extend_from_slice(&(values.len() as u32).to_le_bytes());
    for value in values {
        buf.extend_from_slice(&(value.len() as u32).to_le_bytes());
        buf.extend_from_slice(value.as_bytes());
    }
    buf
}

fn f64_as_text<'a>(value: f64, scratch: &'a mut String) -> &'a str {
    if value.is_nan() {
        "NaN"
    } else if value.is_infinite() {
        if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
    } else if value == 0.0 {
        if value.is_sign_negative() { "-0" } else { "0" }
    } else {
        let abs = value.abs();
        *scratch = if !(1e-6..1e21).contains(&abs) {
            format!("{value:e}")
        } else {
            value.to_string()
        };
        scratch.as_str()
    }
}

/// Zero-allocation typed `resolvedOptions()` borrowing strings from the live formatter.
/// # Safety
/// Handle live; out writable. Returned slices borrow from `handle` until it is destroyed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_resolved_typed(
    handle: *const NumberHandle,
    out: *mut NumberResolved,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return 2;
    }
    guarded(|| {
        let resolved = unsafe { &(*handle).0 }.resolved_options();
        let style = match resolved.style {
            "decimal" => 0,
            "percent" => 1,
            "currency" => 2,
            "unit" => 3,
            _ => 0,
        };
        let currency_display = match resolved.currency_display {
            None => 0,
            Some("symbol") => 1,
            Some("code") => 2,
            Some("narrowSymbol") => 3,
            Some("name") => 4,
            Some(_) => 0,
        };
        let currency_sign = match resolved.currency_sign {
            None => 0,
            Some("standard") => 1,
            Some("accounting") => 2,
            Some(_) => 0,
        };
        let unit_display = match resolved.unit_display {
            None => 0,
            Some("short") => 1,
            Some("narrow") => 2,
            Some("long") => 3,
            Some(_) => 0,
        };
        let use_grouping = match resolved.use_grouping {
            Grouping::Auto => 0,
            Grouping::Always => 1,
            Grouping::Min2 => 2,
            Grouping::Disabled => 3,
        };
        let notation = match resolved.notation {
            "standard" => 0,
            "scientific" => 1,
            "engineering" => 2,
            "compact" => 3,
            _ => 0,
        };
        let compact_display = match resolved.compact_display {
            None => 0,
            Some("short") => 1,
            Some("long") => 2,
            Some(_) => 0,
        };
        let sign_display = match resolved.sign_display {
            "auto" => 0,
            "never" => 1,
            "always" => 2,
            "exceptZero" => 3,
            "negative" => 4,
            _ => 0,
        };
        let opt_i16 = |value: Option<u8>| value.map_or(-1, i16::from);
        unsafe {
            out.write(NumberResolved {
                locale: NumberSlice::from_str(&resolved.locale),
                numbering_system: NumberSlice::from_str(&resolved.numbering_system),
                currency: resolved
                    .currency
                    .as_deref()
                    .map_or(NumberSlice::EMPTY, NumberSlice::from_str),
                unit: resolved
                    .unit
                    .as_deref()
                    .map_or(NumberSlice::EMPTY, NumberSlice::from_str),
                style,
                currency_display,
                currency_sign,
                unit_display,
                use_grouping,
                notation,
                compact_display,
                sign_display,
                rounding_mode: resolved.digits.rounding_mode_code(),
                rounding_priority: resolved.digits.rounding_priority_code(),
                trailing_zero_display: resolved.digits.trailing_zero_display_code(),
                minimum_integer_digits: resolved.digits.minimum_integer_digits(),
                minimum_fraction_digits: opt_i16(resolved.digits.minimum_fraction_digits()),
                maximum_fraction_digits: opt_i16(resolved.digits.maximum_fraction_digits()),
                minimum_significant_digits: opt_i16(resolved.digits.minimum_significant_digits()),
                maximum_significant_digits: opt_i16(resolved.digits.maximum_significant_digits()),
                rounding_increment: resolved.digits.rounding_increment(),
            });
        }
        Ok(())
    })
}

/// Typed `supportedLocalesOf` returning packed UTF-8 strings without JSON.
/// # Safety
/// Registry live; locales readable for locales_len slices; out writable. Free output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_supported_typed(
    registry: *const NumberRegistry,
    locales: *const NumberSlice,
    locales_len: usize,
    lookup: bool,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let supported = unsafe {
            with_locale_slices(locales, locales_len, |requested| {
                let owned: Vec<String> = requested.iter().map(|tag| (*tag).to_owned()).collect();
                let available = (*registry).0.available_locales();
                formatjs_intl_locale::matcher::filter(available, &owned, lookup).map_err(|_| 1)
            })?
        };
        unsafe {
            output_bytes(encode_strings(&supported), out);
        }
        Ok(())
    })
}

/// Typed `formatRange` for JS numbers returning raw UTF-8 without JSON.
/// # Safety
/// Handle live; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_format_range_f64(
    handle: *const NumberHandle,
    start: f64,
    end: f64,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let model = unsafe { &(*handle).0 };
        let mut start_buf = String::new();
        let mut end_buf = String::new();
        let formatted = model
            .format_range(
                f64_as_text(start, &mut start_buf),
                f64_as_text(end, &mut end_buf),
            )
            .map_err(status)?;
        unsafe {
            output_bytes(formatted.into_bytes(), out);
        }
        Ok(())
    })
}

/// Typed `formatRange` for BigInt / decimal-string inputs returning raw UTF-8 without JSON.
/// # Safety
/// Handle live; start_text and end_text readable for their lengths; out writable. Free output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_format_range_input(
    handle: *const NumberHandle,
    start_text: *const u8,
    start_len: usize,
    start_bigint: bool,
    start_string: bool,
    end_text: *const u8,
    end_len: usize,
    end_bigint: bool,
    end_string: bool,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let start_text = unsafe { input(start_text, start_len)? };
        let end_text = unsafe { input(end_text, end_len)? };
        let model = unsafe { &(*handle).0 };
        let start = MathematicalValue::from_input(start_text, start_bigint, start_string);
        let end = MathematicalValue::from_input(end_text, end_bigint, end_string);
        let formatted = model.format_range_values(&start, &end).map_err(status)?;
        unsafe {
            output_bytes(formatted.into_bytes(), out);
        }
        Ok(())
    })
}

/// Typed `formatRangeToParts` for JS numbers returning packed binary parts without JSON.
/// # Safety
/// Handle live; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_format_range_to_parts_f64(
    handle: *const NumberHandle,
    start: f64,
    end: f64,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let model = unsafe { &(*handle).0 };
        let mut start_buf = String::new();
        let mut end_buf = String::new();
        let parts = model
            .format_range_to_parts(
                f64_as_text(start, &mut start_buf),
                f64_as_text(end, &mut end_buf),
            )
            .map_err(status)?;
        unsafe {
            output_bytes(encode_parts(&parts), out);
        }
        Ok(())
    })
}

/// Typed `formatRangeToParts` for BigInt / decimal-string inputs returning packed binary parts.
/// # Safety
/// Handle live; start_text and end_text readable for their lengths; out writable. Free output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_format_range_to_parts_input(
    handle: *const NumberHandle,
    start_text: *const u8,
    start_len: usize,
    start_bigint: bool,
    start_string: bool,
    end_text: *const u8,
    end_len: usize,
    end_bigint: bool,
    end_string: bool,
    out: *mut NumberBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(NumberBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let start_text = unsafe { input(start_text, start_len)? };
        let end_text = unsafe { input(end_text, end_len)? };
        let model = unsafe { &(*handle).0 };
        let start = MathematicalValue::from_input(start_text, start_bigint, start_string);
        let end = MathematicalValue::from_input(end_text, end_bigint, end_string);
        let parts = model
            .format_range_values_to_parts(&start, &end)
            .map_err(status)?;
        unsafe {
            output_bytes(encode_parts(&parts), out);
        }
        Ok(())
    })
}

/// # Safety
/// Resolution null or owned live instance; no outstanding borrows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_resolution_destroy(handle: *mut NumberResolution) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Registry null or owned live handle; no outstanding borrows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_registry_destroy(handle: *mut NumberRegistry) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Handle null or owned live instance; no outstanding borrows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_destroy(handle: *mut NumberHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Value empty or unreleased bytes returned by this module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_number_bytes_free(value: NumberBytes) {
    if !value.data.is_null() {
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(value.data, value.len)) });
    }
}
