//! Coerced primitives only. Owned models/output never borrow JS or C++ runtime state.
use crate::{CaseFirst, Collator, LocaleMatcher, Options, Sensitivity, Usage};
use serde::Deserialize;
use serde_json::Value;
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice, str,
};
pub struct CollatorHandle(Collator);
#[repr(C)]
pub struct CollatorBytes {
    pub data: *mut u8,
    pub len: usize,
}
impl CollatorBytes {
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
unsafe fn input<'a>(data: *const u8, len: usize) -> Result<&'a str, i32> {
    if len > isize::MAX as usize {
        return Err(2);
    }
    if data.is_null() {
        return if len == 0 { Ok("") } else { Err(2) };
    }
    str::from_utf8(unsafe { slice::from_raw_parts(data, len) }).map_err(|_| 2)
}
unsafe fn utf16<'a>(data: *const u16, len: usize) -> Result<&'a [u16], i32> {
    if len > isize::MAX as usize / size_of::<u16>() {
        return Err(2);
    }
    if len == 0 {
        return Ok(&[]);
    }
    if data.is_null() || !data.is_aligned() {
        return Err(2);
    }
    Ok(unsafe { slice::from_raw_parts(data, len) })
}
unsafe fn output(value: Value, out: *mut CollatorBytes) {
    let data = value.to_string().into_bytes().into_boxed_slice();
    let len = data.len();
    unsafe {
        out.write(CollatorBytes {
            data: Box::into_raw(data).cast::<u8>(),
            len,
        });
    }
}
#[derive(Deserialize)]
struct Request {
    locales: Vec<String>,
    #[serde(default)]
    options: Options,
}
fn model(request: &str) -> Result<Collator, i32> {
    let request: Request = serde_json::from_str(request).map_err(|_| 2)?;
    Collator::new(&request.locales, &request.options).map_err(|_| 1)
}
/// Resolve locale-dependent defaults before the host reads sensitivity/punctuation.
/// Status: 0 success, 1 invalid locale/options/data, 2 invalid ABI input, 3 panic.
/// # Safety
/// Input readable for len; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_collator_resolve(
    data: *const u8,
    len: usize,
    out: *mut CollatorBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(CollatorBytes::EMPTY);
    }
    guarded(|| {
        let model = model(unsafe { input(data, len)? })?;
        unsafe {
            output(
                serde_json::to_value(model.resolved_options()).map_err(|_| 2)?,
                out,
            );
        }
        Ok(())
    })
}
/// Create a complete immutable instance after host option reads finish.
/// # Safety
/// Input readable for len; out writable. Destroy successful handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_collator_create(
    data: *const u8,
    len: usize,
    out: *mut *mut CollatorHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    guarded(|| {
        let model = model(unsafe { input(data, len)? })?;
        unsafe {
            out.write(Box::into_raw(Box::new(CollatorHandle(model))));
        }
        Ok(())
    })
}
/// Filter canonical requested tags using the shared TS support profile.
/// # Safety
/// Input readable for len; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_collator_supported(
    data: *const u8,
    len: usize,
    out: *mut CollatorBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(CollatorBytes::EMPTY);
    }
    guarded(|| {
        let request: formatjs_intl_locale::matcher::FilterRequest =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let (requested, lookup) = request.into_parts();
        let requested =
            formatjs_intl_getcanonicallocales::get_canonical_locales(&requested).map_err(|_| 1)?;
        let supported = formatjs_intl_locale::matcher::filter(
            crate::available_locales().map_err(|_| 1)?,
            &requested,
            lookup,
        )
        .map_err(|_| 1)?;
        unsafe {
            output(serde_json::to_value(supported).map_err(|_| 2)?, out);
        }
        Ok(())
    })
}
#[derive(Deserialize)]
#[serde(tag = "method", rename_all = "camelCase")]
enum Query {
    ResolvedOptions,
    Compare { left: Vec<u16>, right: Vec<u16> },
}
/// Compare original UTF-16 units, including lone surrogates, or return fresh options.
/// # Safety
/// Model live; input readable for len; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_collator_query(
    handle: *const CollatorHandle,
    data: *const u8,
    len: usize,
    out: *mut CollatorBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(CollatorBytes::EMPTY);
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
            Query::Compare { left, right } => {
                serde_json::to_value(model.compare(&left, &right)).map_err(|_| 2)?
            }
        };
        unsafe {
            output(result, out);
        }
        Ok(())
    })
}
/// Compare borrowed UTF-16 without allocating JSON requests or results.
/// Status: 0 success, 2 invalid ABI input, 3 panic. Errors leave out as zero.
/// # Safety
/// Handle null or live; out null or writable. Valid-size, aligned, non-null
/// input buffers must be readable for their lengths for the duration of the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_collator_compare(
    handle: *const CollatorHandle,
    left: *const u16,
    left_len: usize,
    right: *const u16,
    right_len: usize,
    out: *mut i8,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(0) };
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let left = unsafe { utf16(left, left_len)? };
        let right = unsafe { utf16(right, right_len)? };
        let order = unsafe { (*handle).0.compare(left, right) };
        unsafe { out.write(order) };
        Ok(())
    })
}
/// # Safety
/// Handle null or live and owned, with no outstanding borrows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_collator_destroy(handle: *mut CollatorHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Bytes empty or an unreleased result from this module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_collator_bytes_free(value: CollatorBytes) {
    if !value.data.is_null() {
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(value.data, value.len)) });
    }
}

#[repr(C)]
pub struct CollatorSlice {
    pub data: *const u8,
    pub len: usize,
}

#[repr(C)]
pub struct CollatorOptions {
    /// 0 = sort, 1 = search.
    pub usage: u8,
    /// 0 = best fit, 1 = lookup.
    pub locale_matcher: u8,
    pub collation: *const u8,
    pub collation_len: usize,
    /// 0 = unspecified, 1 = false, 2 = true.
    pub numeric: u8,
    /// 0 = unspecified, 1 = upper, 2 = lower, 3 = false.
    pub case_first: u8,
    /// 0 = unspecified, 1 = base, 2 = accent, 3 = case, 4 = variant.
    pub sensitivity: u8,
    /// 0 = unspecified, 1 = false, 2 = true.
    pub ignore_punctuation: u8,
}

#[repr(C)]
pub struct CollatorResolved {
    pub locale: *const u8,
    pub locale_len: usize,
    pub collation: *const u8,
    pub collation_len: usize,
    /// 0 = sort, 1 = search.
    pub usage: u8,
    /// 0 = base, 1 = accent, 2 = case, 3 = variant.
    pub sensitivity: u8,
    /// 0 = false, 1 = true.
    pub ignore_punctuation: u8,
    /// 0 = false, 1 = true.
    pub numeric: u8,
    /// 0 = upper, 1 = lower, 2 = false.
    pub case_first: u8,
}

unsafe fn read_locales(
    locales: *const CollatorSlice,
    locales_len: usize,
) -> Result<Vec<String>, i32> {
    if locales_len == 0 {
        return Ok(Vec::new());
    }
    if locales.is_null() || locales_len > isize::MAX as usize / size_of::<CollatorSlice>() {
        return Err(2);
    }
    let items = unsafe { slice::from_raw_parts(locales, locales_len) };
    let mut out = Vec::with_capacity(locales_len);
    for item in items {
        out.push(unsafe { input(item.data, item.len)? }.to_owned());
    }
    Ok(out)
}

fn pack_strings(values: &[String]) -> Vec<u8> {
    let mut total = 4usize;
    for value in values {
        total += 4 + value.len();
    }
    let mut buf = Vec::with_capacity(total);
    buf.extend_from_slice(&(values.len() as u32).to_le_bytes());
    for value in values {
        buf.extend_from_slice(&(value.len() as u32).to_le_bytes());
        buf.extend_from_slice(value.as_bytes());
    }
    buf
}

unsafe fn write_bytes(bytes: Vec<u8>, out: *mut CollatorBytes) {
    let data = bytes.into_boxed_slice();
    let len = data.len();
    unsafe {
        out.write(CollatorBytes {
            data: Box::into_raw(data).cast::<u8>(),
            len,
        });
    }
}

/// Create a complete immutable Collator instance from typed C ABI options.
/// Status: 0 success, 1 invalid locale/options/data, 2 invalid ABI input, 3 panic.
/// # Safety
/// Locales/options readable; out writable. Destroy successful handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_collator_create_typed(
    locales: *const CollatorSlice,
    locales_len: usize,
    options: *const CollatorOptions,
    out: *mut *mut CollatorHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if options.is_null() {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locales(locales, locales_len)? };
        let raw = unsafe { &*options };
        let usage = match raw.usage {
            0 => Usage::Sort,
            1 => Usage::Search,
            _ => return Err(2),
        };
        let locale_matcher = match raw.locale_matcher {
            0 => LocaleMatcher::BestFit,
            1 => LocaleMatcher::Lookup,
            _ => return Err(2),
        };
        let collation = if raw.collation.is_null() {
            if raw.collation_len != 0 {
                return Err(2);
            }
            None
        } else {
            Some(unsafe { input(raw.collation, raw.collation_len)? }.to_owned())
        };
        let numeric = match raw.numeric {
            0 => None,
            1 => Some(false),
            2 => Some(true),
            _ => return Err(2),
        };
        let case_first = match raw.case_first {
            0 => None,
            1 => Some(CaseFirst::Upper),
            2 => Some(CaseFirst::Lower),
            3 => Some(CaseFirst::False),
            _ => return Err(2),
        };
        let sensitivity = match raw.sensitivity {
            0 => None,
            1 => Some(Sensitivity::Base),
            2 => Some(Sensitivity::Accent),
            3 => Some(Sensitivity::Case),
            4 => Some(Sensitivity::Variant),
            _ => return Err(2),
        };
        let ignore_punctuation = match raw.ignore_punctuation {
            0 => None,
            1 => Some(false),
            2 => Some(true),
            _ => return Err(2),
        };
        let opts = Options {
            usage,
            locale_matcher,
            collation,
            numeric,
            case_first,
            sensitivity,
            ignore_punctuation,
        };
        let model = Collator::new(&requested, &opts).map_err(|_| 1)?;
        unsafe {
            out.write(Box::into_raw(Box::new(CollatorHandle(model))));
        }
        Ok(())
    })
}

/// Borrow resolved options directly from a live Collator handle without JSON allocation.
/// Status: 0 success, 2 invalid ABI input, 3 panic.
/// # Safety
/// Handle live; out writable. Returned pointers borrow from handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_collator_resolved_typed(
    handle: *const CollatorHandle,
    out: *mut CollatorResolved,
) -> i32 {
    if out.is_null() || handle.is_null() {
        return 2;
    }
    guarded(|| {
        let resolved = unsafe { (*handle).0.resolved_options_ref() };
        unsafe {
            out.write(CollatorResolved {
                locale: resolved.locale.as_ptr(),
                locale_len: resolved.locale.len(),
                collation: resolved.collation.as_ptr(),
                collation_len: resolved.collation.len(),
                usage: match resolved.usage {
                    Usage::Sort => 0,
                    Usage::Search => 1,
                },
                sensitivity: match resolved.sensitivity {
                    Sensitivity::Base => 0,
                    Sensitivity::Accent => 1,
                    Sensitivity::Case => 2,
                    Sensitivity::Variant => 3,
                },
                ignore_punctuation: u8::from(resolved.ignore_punctuation),
                numeric: u8::from(resolved.numeric),
                case_first: match resolved.case_first {
                    CaseFirst::Upper => 0,
                    CaseFirst::Lower => 1,
                    CaseFirst::False => 2,
                },
            });
        }
        Ok(())
    })
}

/// Filter canonical requested tags without JSON serialization; returns packed LE u32 count + len-prefixed UTF-8 strings.
/// Status: 0 success, 1 invalid locale/data, 2 invalid ABI input, 3 panic.
/// # Safety
/// Locales readable; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_collator_supported_typed(
    locales: *const CollatorSlice,
    locales_len: usize,
    lookup: u8,
    out: *mut CollatorBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(CollatorBytes::EMPTY);
    }
    if lookup > 1 {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locales(locales, locales_len)? };
        let requested =
            formatjs_intl_getcanonicallocales::get_canonical_locales(&requested).map_err(|_| 1)?;
        let supported = formatjs_intl_locale::matcher::filter(
            crate::available_locales().map_err(|_| 1)?,
            &requested,
            lookup == 1,
        )
        .map_err(|_| 1)?;
        unsafe {
            write_bytes(pack_strings(&supported), out);
        }
        Ok(())
    })
}
