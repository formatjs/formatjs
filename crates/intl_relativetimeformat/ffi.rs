//! Owned handles and JSON results; no JS values or runtime pointers cross Rust.
use crate::{Options, RelativeTimeFormat, Resolution, registry::Registry};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice, str,
};
pub struct RelativeRegistry(Registry);
pub struct RelativeHandle(RelativeTimeFormat);
pub struct RelativeResolution(Resolution);
#[repr(C)]
pub struct RelativeBytes {
    pub data: *mut u8,
    pub len: usize,
}
impl RelativeBytes {
    const EMPTY: Self = Self {
        data: ptr::null_mut(),
        len: 0,
    };
}
#[repr(C)]
pub struct RelativeLocaleSlice {
    pub data: *const u8,
    pub len: usize,
}
#[repr(C)]
pub struct RelativeResolvedOptions {
    pub locale_ptr: *const u8,
    pub locale_len: usize,
    pub numbering_system_ptr: *const u8,
    pub numbering_system_len: usize,
    /// 0 = long, 1 = short, 2 = narrow
    pub style: u8,
    /// 0 = always, 1 = auto
    pub numeric: u8,
}
impl RelativeResolvedOptions {
    const EMPTY: Self = Self {
        locale_ptr: ptr::null(),
        locale_len: 0,
        numbering_system_ptr: ptr::null(),
        numbering_system_len: 0,
        style: 0,
        numeric: 0,
    };
}
unsafe fn read_locale_slices(
    locales: *const RelativeLocaleSlice,
    locale_count: usize,
) -> Result<Vec<String>, i32> {
    if locale_count > 0 && locales.is_null() {
        return Err(2);
    }
    if locale_count > (isize::MAX as usize) / std::mem::size_of::<RelativeLocaleSlice>() {
        return Err(2);
    }
    let mut requested = Vec::with_capacity(locale_count);
    if locale_count > 0 {
        let slices = unsafe { slice::from_raw_parts(locales, locale_count) };
        for item in slices {
            requested.push(unsafe { input(item.data, item.len)? }.to_owned());
        }
    }
    Ok(requested)
}
fn pack_parts(parts: &[crate::Part]) -> Result<Vec<u8>, i32> {
    let count = u32::try_from(parts.len()).map_err(|_| 2)?;
    let mut total = 4usize;
    for part in parts {
        total += 6 + part.kind.len() + part.unit.map_or(0, str::len) + part.value.len();
    }
    let mut buf = Vec::with_capacity(total);
    buf.extend_from_slice(&count.to_le_bytes());
    for part in parts {
        let kind_len = u8::try_from(part.kind.len()).map_err(|_| 2)?;
        let unit = part.unit.unwrap_or("");
        let unit_len = u8::try_from(unit.len()).map_err(|_| 2)?;
        let val_len = u32::try_from(part.value.len()).map_err(|_| 2)?;
        buf.push(kind_len);
        buf.push(unit_len);
        buf.extend_from_slice(&val_len.to_le_bytes());
        buf.extend_from_slice(part.kind.as_bytes());
        buf.extend_from_slice(unit.as_bytes());
        buf.extend_from_slice(part.value.as_bytes());
    }
    Ok(buf)
}
fn guarded(call: impl FnOnce() -> Result<(), i32>) -> i32 {
    catch_unwind(AssertUnwindSafe(call))
        .map(|result| result.err().unwrap_or(0))
        .unwrap_or(3)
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
fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, i32> {
    // Serialize structs directly: relative number parts create type/value/unit
    // in that order. Passing through Value would alphabetize unit before value.
    serde_json::to_vec(value).map_err(|_| 2)
}
unsafe fn output(value: Vec<u8>, out: *mut RelativeBytes) {
    let value = value.into_boxed_slice();
    let len = value.len();
    unsafe {
        out.write(RelativeBytes {
            data: Box::into_raw(value).cast::<u8>(),
            len,
        });
    }
}
/// Status: 0 success, 1 RangeError/data error, 2 invalid ABI input, 3 panic.
/// Successful handles and byte results belong to the caller.
/// # Safety
/// Out writable. Registry mutation requires exclusive access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_registry_create(out: *mut *mut RelativeRegistry) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    guarded(|| {
        unsafe {
            out.write(Box::into_raw(Box::new(RelativeRegistry(
                Registry::initial(),
            ))));
        }
        Ok(())
    })
}
/// # Safety
/// Registry live and exclusively borrowed; input readable for len bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_registry_load(
    registry: *mut RelativeRegistry,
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
            .map_err(|_| 1)
    })
}
/// # Safety
/// Registry live; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_registry_info(
    registry: *const RelativeRegistry,
    out: *mut RelativeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(RelativeBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let registry = unsafe { &(*registry).0 };
        let bytes = encode(
            &json!({"available":registry.available_locales(),"default":registry.default_locale()}),
        )?;
        unsafe {
            output(bytes, out);
        }
        Ok(())
    })
}
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct LocaleOptions {
    locale_matcher: Option<String>,
    numbering_system: Option<String>,
}
#[derive(Deserialize)]
struct ResolveRequest {
    locales: Vec<String>,
    #[serde(default)]
    options: LocaleOptions,
}
fn resolve(registry: &Registry, request: &str) -> Result<Resolution, i32> {
    let request: ResolveRequest = serde_json::from_str(request).map_err(|_| 2)?;
    let options = Options {
        locale_matcher: request.options.locale_matcher,
        numbering_system: request.options.numbering_system,
        ..Default::default()
    };
    registry.resolve(&request.locales, &options).map_err(|_| 1)
}

/// Capture the resolved locale data before host option getters can reload it.
/// # Safety
/// Registry live; input readable for len bytes; out writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_resolve_snapshot(
    registry: *const RelativeRegistry,
    data: *const u8,
    len: usize,
    out: *mut *mut RelativeResolution,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let resolution = resolve(unsafe { &(*registry).0 }, unsafe { input(data, len)? })?;
        unsafe { out.write(Box::into_raw(Box::new(RelativeResolution(resolution)))) };
        Ok(())
    })
}

/// Fix locale/nu before the host reads style and numeric. Does not retain fields.
/// # Safety
/// Registry live; input readable for len bytes; out writable. Free output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_resolve(
    registry: *const RelativeRegistry,
    data: *const u8,
    len: usize,
    out: *mut RelativeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(RelativeBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let resolution = resolve(unsafe { &(*registry).0 }, unsafe { input(data, len)? })?;
        unsafe {
            output(encode(&resolution)?, out);
        }
        Ok(())
    })
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct FormatOptions {
    style: Option<String>,
    numeric: Option<String>,
}
impl From<FormatOptions> for Options {
    fn from(options: FormatOptions) -> Self {
        Self {
            style: options.style,
            numeric: options.numeric,
            ..Default::default()
        }
    }
}

/// Construct a formatter from retained locale data and style/numeric options.
/// # Safety
/// Snapshot live; input readable for len bytes; out writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_create_from_snapshot(
    snapshot: *const RelativeResolution,
    data: *const u8,
    len: usize,
    out: *mut *mut RelativeHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if snapshot.is_null() {
        return 2;
    }
    guarded(|| {
        let options: FormatOptions =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let resolution = unsafe { &(*snapshot).0 };
        let data = resolution.data.clone().ok_or(2)?;
        let model = RelativeTimeFormat::new(data, resolution, &options.into()).map_err(|_| 1)?;
        unsafe { out.write(Box::into_raw(Box::new(RelativeHandle(model)))) };
        Ok(())
    })
}

/// # Safety
/// Destroy a live snapshot once. Null is allowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_snapshot_destroy(snapshot: *mut RelativeResolution) {
    if !snapshot.is_null() {
        unsafe { drop(Box::from_raw(snapshot)) };
    }
}

#[derive(Deserialize)]
struct CreateRequest {
    resolution: Resolution,
    #[serde(default)]
    options: FormatOptions,
}
/// Read current fields after host option getters, using the earlier resolution.
/// Result owns its data independently of the registry and input buffers.
/// # Safety
/// Registry live; input readable for len bytes; out writable. Destroy handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_create(
    registry: *const RelativeRegistry,
    data: *const u8,
    len: usize,
    out: *mut *mut RelativeHandle,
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
        let request: CreateRequest =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let model = unsafe { &(*registry).0 }
            .create_resolved(&request.resolution, &request.options.into())
            .map_err(|_| 1)?;
        unsafe {
            out.write(Box::into_raw(Box::new(RelativeHandle(model))));
        }
        Ok(())
    })
}
/// # Safety
/// Registry live; input readable JSON locale request; out writable. Free once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_supported(
    registry: *const RelativeRegistry,
    data: *const u8,
    len: usize,
    out: *mut RelativeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(RelativeBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let request: formatjs_intl_locale::matcher::FilterRequest =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let (requested, lookup) = request.into_parts();
        let requested =
            formatjs_intl_getcanonicallocales::get_canonical_locales(&requested).map_err(|_| 1)?;
        let locales = unsafe { &(*registry).0 }.available_locales();
        let supported =
            formatjs_intl_locale::matcher::filter(locales, &requested, lookup).map_err(|_| 1)?;
        unsafe {
            output(encode(&supported)?, out);
        }
        Ok(())
    })
}
#[derive(Deserialize)]
#[serde(tag = "method", rename_all = "camelCase")]
enum Query {
    ResolvedOptions,
    Format { value: String, unit: Vec<u16> },
    FormatToParts { value: String, unit: Vec<u16> },
}
/// Host performs ToNumber then ToString, including BigInt/Symbol rejection.
/// Unit UTF-16 preserves lone surrogates for RangeError rather than ABI failure.
/// # Safety
/// Handle live; input readable for len bytes; out writable. Free output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_query(
    handle: *const RelativeHandle,
    data: *const u8,
    len: usize,
    out: *mut RelativeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(RelativeBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let query: Query = serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let model = unsafe { &(*handle).0 };
        let bytes = match query {
            Query::ResolvedOptions => encode(model.resolved_options())?,
            Query::Format { value, unit } => encode(
                &model
                    .format(&value, &String::from_utf16(&unit).map_err(|_| 1)?)
                    .map_err(|_| 1)?,
            )?,
            Query::FormatToParts { value, unit } => encode(
                &model
                    .format_to_parts(&value, &String::from_utf16(&unit).map_err(|_| 1)?)
                    .map_err(|_| 1)?,
            )?,
        };
        unsafe {
            output(bytes, out);
        }
        Ok(())
    })
}

/// Format pre-coerced numeric text and UTF-16 unit without JSON on the hot path.
/// # Safety
/// Handle live; value and unit readable for their lengths; out writable.
/// Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_format(
    handle: *const RelativeHandle,
    value: *const u8,
    value_len: usize,
    unit: *const u16,
    unit_len: usize,
    out: *mut RelativeBytes,
) -> i32 {
    unsafe { formatted(handle, value, value_len, unit, unit_len, out, false) }
}

/// Format parts from pre-coerced numeric text and UTF-16 unit; output is JSON.
/// # Safety
/// Handle live; value and unit readable for their lengths; out writable.
/// Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_format_to_parts(
    handle: *const RelativeHandle,
    value: *const u8,
    value_len: usize,
    unit: *const u16,
    unit_len: usize,
    out: *mut RelativeBytes,
) -> i32 {
    unsafe { formatted(handle, value, value_len, unit, unit_len, out, true) }
}

/// Format a pre-coerced number without JS numeric-text allocation.
/// # Safety
/// Handle live; unit readable for its length; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_format_number(
    handle: *const RelativeHandle,
    value: f64,
    unit: *const u16,
    unit_len: usize,
    out: *mut RelativeBytes,
) -> i32 {
    unsafe { formatted_number(handle, value, unit, unit_len, out, false) }
}

/// Format number parts without JS numeric-text allocation; output remains JSON.
/// # Safety
/// Same handle, unit and output ownership contract as formatjs_relative_format_number.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_format_to_parts_number(
    handle: *const RelativeHandle,
    value: f64,
    unit: *const u16,
    unit_len: usize,
    out: *mut RelativeBytes,
) -> i32 {
    unsafe { formatted_number(handle, value, unit, unit_len, out, true) }
}

unsafe fn formatted_number(
    handle: *const RelativeHandle,
    value: f64,
    unit: *const u16,
    unit_len: usize,
    out: *mut RelativeBytes,
    parts: bool,
) -> i32 {
    unsafe {
        formatted_value(handle, unit, unit_len, out, parts, || {
            Ok(RelativeValue::Number(value))
        })
    }
}

enum RelativeValue<'a> {
    Text(&'a str),
    Number(f64),
}

unsafe fn formatted(
    handle: *const RelativeHandle,
    value: *const u8,
    value_len: usize,
    unit: *const u16,
    unit_len: usize,
    out: *mut RelativeBytes,
    parts: bool,
) -> i32 {
    unsafe {
        formatted_value(handle, unit, unit_len, out, parts, || {
            input(value, value_len).map(RelativeValue::Text)
        })
    }
}

unsafe fn formatted_value<'a>(
    handle: *const RelativeHandle,
    unit: *const u16,
    unit_len: usize,
    out: *mut RelativeBytes,
    parts: bool,
    value: impl FnOnce() -> Result<RelativeValue<'a>, i32>,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(RelativeBytes::EMPTY) };
    if handle.is_null()
        || unit_len > isize::MAX as usize / std::mem::size_of::<u16>()
        || (unit_len != 0 && unit.is_null())
    {
        return 2;
    }
    guarded(|| {
        let value = value()?;
        let unit = if unit_len == 0 {
            &[][..]
        } else {
            unsafe { slice::from_raw_parts(unit, unit_len) }
        };
        let mut ascii = [0u8; 8];
        if unit.len() > ascii.len() {
            return Err(1);
        }
        for (out, value) in ascii.iter_mut().zip(unit) {
            *out = u8::try_from(*value).map_err(|_| 1)?;
        }
        let unit = str::from_utf8(&ascii[..unit.len()]).map_err(|_| 1)?;
        let model = unsafe { &(*handle).0 };
        let bytes = match (parts, value) {
            (false, RelativeValue::Text(value)) => {
                model.format(value, unit).map_err(|_| 1)?.into_bytes()
            }
            (true, RelativeValue::Text(value)) => {
                encode(&model.format_to_parts(value, unit).map_err(|_| 1)?)?
            }
            (false, RelativeValue::Number(value)) => model
                .format_number(value, unit)
                .map_err(|_| 1)?
                .into_bytes(),
            (true, RelativeValue::Number(value)) => {
                encode(&model.format_to_parts_number(value, unit).map_err(|_| 1)?)?
            }
        };
        unsafe { output(bytes, out) };
        Ok(())
    })
}

/// Typed single-call constructor for default options (`options === undefined`).
/// `locales` must already be canonicalized by `Intl.getCanonicalLocales`.
/// # Safety
/// Registry live; `locales` readable for `locale_count` entries when non-zero; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_create_default_typed(
    registry: *const RelativeRegistry,
    locales: *const RelativeLocaleSlice,
    locale_count: usize,
    out: *mut *mut RelativeHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locale_slices(locales, locale_count)? };
        let resolution = unsafe { &(*registry).0 }
            .resolve_canonical(&requested, false, None)
            .map_err(|_| 1)?;
        let data = resolution.data.clone().ok_or(2)?;
        let model = RelativeTimeFormat::new_validated(data, &resolution, "long", "always")
            .map_err(|_| 1)?;
        unsafe { out.write(Box::into_raw(Box::new(RelativeHandle(model)))) };
        Ok(())
    })
}

/// Typed variant of `formatjs_relative_resolve_snapshot` avoiding JSON serialization.
/// `locales` must already be canonicalized by `Intl.getCanonicalLocales`.
/// # Safety
/// Registry live; `locales` and optional `numbering_system` readable for their lengths; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_resolve_snapshot_typed(
    registry: *const RelativeRegistry,
    locales: *const RelativeLocaleSlice,
    locale_count: usize,
    lookup: bool,
    numbering_system: *const u8,
    numbering_system_len: usize,
    out: *mut *mut RelativeResolution,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locale_slices(locales, locale_count)? };
        let nu = if numbering_system.is_null() && numbering_system_len == 0 {
            None
        } else {
            Some(unsafe { input(numbering_system, numbering_system_len)? })
        };
        let resolution = unsafe { &(*registry).0 }
            .resolve_canonical(&requested, lookup, nu)
            .map_err(|_| 1)?;
        unsafe { out.write(Box::into_raw(Box::new(RelativeResolution(resolution)))) };
        Ok(())
    })
}

/// Typed variant of `formatjs_relative_create_from_snapshot` avoiding JSON serialization.
/// `style`: 0 = long, 1 = short, 2 = narrow. `numeric`: 0 = always, 1 = auto.
/// # Safety
/// Snapshot live; `out` writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_create_from_snapshot_typed(
    snapshot: *const RelativeResolution,
    style: u8,
    numeric: u8,
    out: *mut *mut RelativeHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if snapshot.is_null() {
        return 2;
    }
    guarded(|| {
        let style = match style {
            0 => "long",
            1 => "short",
            2 => "narrow",
            _ => return Err(2),
        };
        let numeric = match numeric {
            0 => "always",
            1 => "auto",
            _ => return Err(2),
        };
        let resolution = unsafe { &(*snapshot).0 };
        let data = resolution.data.clone().ok_or(2)?;
        let model =
            RelativeTimeFormat::new_validated(data, resolution, style, numeric).map_err(|_| 1)?;
        unsafe { out.write(Box::into_raw(Box::new(RelativeHandle(model)))) };
        Ok(())
    })
}

/// Format number parts into packed binary format:
/// `[u32 count]` followed by `count` records of
/// `[u8 type_len][u8 unit_len][u32 value_len][type_bytes][unit_bytes][value_bytes]`.
/// # Safety
/// Handle live; `unit` readable for `unit_len` UTF-16 units; `out` writable. Free output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_format_to_parts_number_packed(
    handle: *const RelativeHandle,
    value: f64,
    unit: *const u16,
    unit_len: usize,
    out: *mut RelativeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(RelativeBytes::EMPTY) };
    if handle.is_null()
        || unit_len > isize::MAX as usize / std::mem::size_of::<u16>()
        || (unit_len != 0 && unit.is_null())
    {
        return 2;
    }
    guarded(|| {
        let unit = if unit_len == 0 {
            &[][..]
        } else {
            unsafe { slice::from_raw_parts(unit, unit_len) }
        };
        let mut ascii = [0u8; 8];
        if unit.len() > ascii.len() {
            return Err(1);
        }
        for (dst, ch) in ascii.iter_mut().zip(unit) {
            *dst = u8::try_from(*ch).map_err(|_| 1)?;
        }
        let unit = str::from_utf8(&ascii[..unit.len()]).map_err(|_| 1)?;
        let model = unsafe { &(*handle).0 };
        let parts = model.format_to_parts_number(value, unit).map_err(|_| 1)?;
        let bytes = pack_parts(&parts)?;
        unsafe { output(bytes, out) };
        Ok(())
    })
}

/// Return resolved options without JSON or allocation.
/// `locale_ptr` and `numbering_system_ptr` borrow from `handle` and stay valid while live.
/// `style`: 0 = long, 1 = short, 2 = narrow.
/// `numeric`: 0 = always, 1 = auto.
/// # Safety
/// `handle` is live; `out` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_resolved_options(
    handle: *const RelativeHandle,
    out: *mut RelativeResolvedOptions,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(RelativeResolvedOptions::EMPTY) };
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let resolved = unsafe { &(*handle).0 }.resolved_options();
        let style = match resolved.style.as_str() {
            "long" => 0,
            "short" => 1,
            "narrow" => 2,
            _ => return Err(2),
        };
        let numeric = match resolved.numeric.as_str() {
            "always" => 0,
            "auto" => 1,
            _ => return Err(2),
        };
        unsafe {
            out.write(RelativeResolvedOptions {
                locale_ptr: resolved.locale.as_ptr(),
                locale_len: resolved.locale.len(),
                numbering_system_ptr: resolved.numbering_system.as_ptr(),
                numbering_system_len: resolved.numbering_system.len(),
                style,
                numeric,
            });
        }
        Ok(())
    })
}

/// Filter already-canonicalized requested locales without JSON.
/// Writes 1 for supported and 0 for unsupported into `out_flags[0..locale_count]`.
/// # Safety
/// `registry` is live; `locales` is readable for `locale_count` elements when non-zero;
/// `out_flags` is writable for `locale_count` bytes when non-zero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_supported_typed(
    registry: *const RelativeRegistry,
    locales: *const RelativeLocaleSlice,
    locale_count: usize,
    lookup: bool,
    out_flags: *mut u8,
) -> i32 {
    if registry.is_null() || (locale_count > 0 && out_flags.is_null()) {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locale_slices(locales, locale_count)? };
        if requested.is_empty() {
            return Ok(());
        }
        let flags = unsafe { slice::from_raw_parts_mut(out_flags, locale_count) };
        let available = unsafe { &(*registry).0 }.available_locales();
        let supported =
            formatjs_intl_locale::matcher::filter(available, &requested, lookup).map_err(|_| 1)?;
        let mut matched = 0usize;
        for (slot, tag) in flags.iter_mut().zip(&requested) {
            if matched < supported.len() && supported[matched] == *tag {
                *slot = 1;
                matched += 1;
            } else {
                *slot = 0;
            }
        }
        Ok(())
    })
}

/// # Safety
/// Registry null or live owned handle; no outstanding borrows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_registry_destroy(handle: *mut RelativeRegistry) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Instance null or live owned handle; no outstanding borrows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_destroy(handle: *mut RelativeHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Value empty or unreleased bytes returned by this module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_relative_bytes_free(value: RelativeBytes) {
    if !value.data.is_null() {
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(value.data, value.len)) });
    }
}
