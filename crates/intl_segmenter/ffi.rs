//! Owned UTF-16 segment tables and independent cursors. No runtime pointers cross Rust.
use crate::{Cursor, Granularity, LocaleMatcher, Options, SegmentData, Segmenter, Segments};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice, str,
};

pub struct SegmenterHandle(Segmenter);
pub struct SegmentsHandle(Segments);
pub struct CursorHandle(Cursor);
#[repr(C)]
pub struct SegmenterBytes {
    pub data: *mut u8,
    pub len: usize,
}
#[repr(C)]
pub struct SegmenterSpan {
    pub start: usize,
    pub end: usize,
    pub word_like: i32,
}

fn write_span(value: Option<SegmentData<'_>>, out: *mut SegmenterSpan) -> i32 {
    let Some(value) = value else {
        return 1;
    };
    unsafe {
        out.write(SegmenterSpan {
            start: value.index,
            end: value.index + value.segment.len(),
            word_like: value.is_word_like.map(i32::from).unwrap_or(-1),
        });
    }
    0
}

impl SegmenterBytes {
    const EMPTY: Self = Self {
        data: ptr::null_mut(),
        len: 0,
    };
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
unsafe fn output(value: Value, out: *mut SegmenterBytes) {
    let bytes = value.to_string().into_bytes().into_boxed_slice();
    let len = bytes.len();
    unsafe {
        out.write(SegmenterBytes {
            data: Box::into_raw(bytes).cast::<u8>(),
            len,
        });
    }
}
fn record(value: Option<SegmentData<'_>>) -> Value {
    let Some(value) = value else {
        return Value::Null;
    };
    // The host retains the original JS input and creates each ordinary record.
    // Units preserve lone surrogates without UTF-8 replacement or JSON escapes.
    let mut result = json!({"segment":value.segment,"index":value.index});
    if let Some(word) = value.is_word_like {
        result["isWordLike"] = json!(word);
    }
    result
}
#[derive(Deserialize)]
struct MatchRequest {
    requested: Vec<String>,
    #[serde(default)]
    lookup: bool,
    #[serde(default)]
    supported: bool,
}

/// Match canonical tags against static Segmenter locales. Status: 0 success,
/// 1 invalid locale/options/data, 2 invalid ABI input, 3 caught panic.
/// # Safety
/// Input is readable for len bytes; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segmenter_match(
    data: *const u8,
    len: usize,
    out: *mut SegmenterBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(SegmenterBytes::EMPTY);
    }
    guarded(|| {
        let request: MatchRequest =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let result = if request.supported {
            let requested =
                formatjs_intl_getcanonicallocales::get_canonical_locales(&request.requested)
                    .map_err(|_| 1)?;
            json!(
                formatjs_intl_locale::matcher::filter(
                    crate::available_locales(),
                    &requested,
                    request.lookup,
                )
                .map_err(|_| 1)?
            )
        } else {
            let options = Options {
                locale_matcher: if request.lookup {
                    crate::LocaleMatcher::Lookup
                } else {
                    crate::LocaleMatcher::BestFit
                },
                ..Default::default()
            };
            json!(
                Segmenter::new(&request.requested, &options)
                    .map_err(|_| 1)?
                    .resolved_options()
                    .locale
            )
        };
        unsafe {
            output(result, out);
        }
        Ok(())
    })
}

/// Construct from a negotiated locale and already coerced options. Borrows nothing.
/// # Safety
/// Strings readable for lengths; out writable. Destroy successful handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segmenter_create(
    locale: *const u8,
    locale_len: usize,
    data: *const u8,
    len: usize,
    out: *mut *mut SegmenterHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    guarded(|| {
        let locale = unsafe { input(locale, locale_len)? }.to_owned();
        let value: Value = serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        if !value.is_object() {
            return Err(2);
        }
        let options: Options = serde_json::from_value(value).map_err(|_| 1)?;
        let model = Segmenter::new(&[locale], &options).map_err(|_| 1)?;
        unsafe {
            out.write(Box::into_raw(Box::new(SegmenterHandle(model))));
        }
        Ok(())
    })
}

/// Return fresh resolved options JSON.
/// # Safety
/// Handle live; out writable. Free output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segmenter_resolved(
    handle: *const SegmenterHandle,
    out: *mut SegmenterBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(SegmenterBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        unsafe {
            output(
                serde_json::to_value((&*handle).0.resolved_options()).map_err(|_| 2)?,
                out,
            );
        }
        Ok(())
    })
}

/// Copy JSON UTF-16 units into an immutable segment table. Surrogates remain raw.
/// # Safety
/// Model live; input readable for len bytes; out writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segmenter_segment(
    handle: *const SegmenterHandle,
    data: *const u8,
    len: usize,
    out: *mut *mut SegmentsHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let units: Vec<u16> = serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let segments = unsafe { (&*handle).0.segment(units) };
        unsafe {
            out.write(Box::into_raw(Box::new(SegmentsHandle(segments))));
        }
        Ok(())
    })
}

/// Copy UTF-16 units into an immutable segment table. Surrogates remain raw.
/// # Safety
/// Model live; data readable for len units; out writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segmenter_segment_units(
    handle: *const SegmenterHandle,
    data: *const u16,
    len: usize,
    out: *mut *mut SegmentsHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if handle.is_null()
        || len > isize::MAX as usize / std::mem::size_of::<u16>()
        || (data.is_null() && len != 0)
    {
        return 2;
    }
    guarded(|| {
        let units = if len == 0 {
            Vec::new()
        } else {
            unsafe { slice::from_raw_parts(data, len) }.to_vec()
        };
        let segments = unsafe { (&*handle).0.segment(units) };
        unsafe {
            out.write(Box::into_raw(Box::new(SegmentsHandle(segments))));
        }
        Ok(())
    })
}

/// Query a validated nonnegative UTF-16 index; past-end returns JSON null.
/// # Safety
/// Handle live; out writable. Free output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segments_containing(
    handle: *const SegmentsHandle,
    index: usize,
    out: *mut SegmenterBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(SegmenterBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        unsafe {
            output(record((&*handle).0.containing(index)), out);
        }
        Ok(())
    })
}

/// Return UTF-16 boundaries without serializing segment text.
/// # Safety
/// Handle live; out writable. Status 1 means no containing segment.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segments_containing_span(
    handle: *const SegmentsHandle,
    index: usize,
    out: *mut SegmenterSpan,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return 2;
    }
    guarded(|| {
        let status = write_span(unsafe { (&*handle).0.containing(index) }, out);
        if status == 0 { Ok(()) } else { Err(status) }
    })
}

/// Create an independent owned cursor, retaining its immutable table.
/// # Safety
/// Segments live; out writable. Destroy result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segments_cursor(
    handle: *const SegmentsHandle,
    out: *mut *mut CursorHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        unsafe {
            out.write(Box::into_raw(Box::new(CursorHandle((&*handle).0.cursor()))));
        }
        Ok(())
    })
}

/// Advance once. JSON null denotes stable exhaustion; only this cursor mutates.
/// # Safety
/// Cursor live and exclusively borrowed; out writable. Free output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segment_cursor_next(
    handle: *mut CursorHandle,
    out: *mut SegmenterBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(SegmenterBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        unsafe {
            output(record((&mut *handle).0.next_record()), out);
        }
        Ok(())
    })
}

/// Advance cursor and return UTF-16 boundaries. Status 1 means exhaustion.
/// # Safety
/// Cursor live and exclusively borrowed; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segment_cursor_next_span(
    handle: *mut CursorHandle,
    out: *mut SegmenterSpan,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return 2;
    }
    guarded(|| {
        let status = write_span(unsafe { (&mut *handle).0.next_record() }, out);
        if status == 0 { Ok(()) } else { Err(status) }
    })
}

/// # Safety
/// Handle null or live and owned, with no outstanding borrows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segmenter_destroy(handle: *mut SegmenterHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Handle null or live and owned, with no outstanding borrows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segments_destroy(handle: *mut SegmentsHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Handle null or live and owned, with no outstanding borrows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segment_cursor_destroy(handle: *mut CursorHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Bytes empty or an unreleased result from this module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segmenter_bytes_free(value: SegmenterBytes) {
    if !value.data.is_null() {
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(value.data, value.len)) });
    }
}

#[repr(C)]
pub struct SegmenterSlice {
    pub data: *const u8,
    pub len: usize,
}

#[repr(C)]
pub struct SegmenterResolved {
    pub locale: *const u8,
    pub locale_len: usize,
    /// 0 = grapheme, 1 = word, 2 = sentence.
    pub granularity: u8,
}

unsafe fn read_locales(
    locales: *const SegmenterSlice,
    locales_len: usize,
) -> Result<Vec<String>, i32> {
    if locales_len == 0 {
        return Ok(Vec::new());
    }
    if locales.is_null() || locales_len > isize::MAX as usize / size_of::<SegmenterSlice>() {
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

unsafe fn write_bytes(bytes: Vec<u8>, out: *mut SegmenterBytes) {
    let data = bytes.into_boxed_slice();
    let len = data.len();
    unsafe {
        out.write(SegmenterBytes {
            data: Box::into_raw(data).cast::<u8>(),
            len,
        });
    }
}

/// Construct a Segmenter directly from typed locale slices, matcher, and granularity.
/// Status: 0 success, 1 invalid locale/options/data, 2 invalid ABI input, 3 panic.
/// # Safety
/// Locales readable; out writable. Destroy successful handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segmenter_create_typed(
    locales: *const SegmenterSlice,
    locales_len: usize,
    lookup: u8,
    granularity: u8,
    out: *mut *mut SegmenterHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    let locale_matcher = match lookup {
        0 => LocaleMatcher::BestFit,
        1 => LocaleMatcher::Lookup,
        _ => return 2,
    };
    let granularity = match granularity {
        0 => Granularity::Grapheme,
        1 => Granularity::Word,
        2 => Granularity::Sentence,
        _ => return 2,
    };
    guarded(|| {
        let requested = unsafe { read_locales(locales, locales_len)? };
        let options = Options {
            locale_matcher,
            granularity,
        };
        let model = Segmenter::new(&requested, &options).map_err(|_| 1)?;
        unsafe {
            out.write(Box::into_raw(Box::new(SegmenterHandle(model))));
        }
        Ok(())
    })
}

/// Borrow resolved options directly from a live Segmenter handle without JSON allocation.
/// Status: 0 success, 2 invalid ABI input, 3 panic.
/// # Safety
/// Handle live; out writable. Returned locale pointer borrows from handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segmenter_resolved_typed(
    handle: *const SegmenterHandle,
    out: *mut SegmenterResolved,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return 2;
    }
    guarded(|| {
        let model = unsafe { &(*handle).0 };
        unsafe {
            out.write(SegmenterResolved {
                locale: model.locale.as_ptr(),
                locale_len: model.locale.len(),
                granularity: match model.granularity {
                    Granularity::Grapheme => 0,
                    Granularity::Word => 1,
                    Granularity::Sentence => 2,
                },
            });
        }
        Ok(())
    })
}

/// Filter canonical requested tags without JSON serialization; returns packed LE u32 count + len-prefixed UTF-8 strings.
/// Status: 0 success, 1 invalid locale, 2 invalid ABI input, 3 panic.
/// # Safety
/// Locales readable; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_segmenter_supported_typed(
    locales: *const SegmenterSlice,
    locales_len: usize,
    lookup: u8,
    out: *mut SegmenterBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(SegmenterBytes::EMPTY);
    }
    if lookup > 1 {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locales(locales, locales_len)? };
        let requested =
            formatjs_intl_getcanonicallocales::get_canonical_locales(&requested).map_err(|_| 1)?;
        let supported = formatjs_intl_locale::matcher::filter(
            crate::available_locales(),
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
