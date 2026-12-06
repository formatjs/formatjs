//! Owned DisplayNames handles for JSI. Only coerced primitives cross this ABI;
//! no runtime pointers, JS values or C++ exceptions enter Rust.

use crate::{
    DisplayNames, Error, Fallback, LanguageDisplay, Options, Style, Type, registry::Registry,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice, str,
};

pub struct DisplayRegistry(Registry);
pub struct DisplayHandle(DisplayNames);
pub struct DisplaySnapshot(crate::registry::LocaleSnapshot);

#[repr(C)]
pub struct DisplayBytes {
    pub data: *mut u8,
    pub len: usize,
}
impl DisplayBytes {
    const EMPTY: Self = Self {
        data: ptr::null_mut(),
        len: 0,
    };
}

#[repr(C)]
pub struct DisplayLocaleSlice {
    pub data: *const u8,
    pub len: usize,
}

#[repr(C)]
pub struct DisplayOptions {
    /// 0 = long, 1 = short, 2 = narrow
    pub style: u8,
    /// 0 = language, 1 = region, 2 = script, 3 = currency, 4 = calendar, 5 = dateTimeField
    pub kind: u8,
    /// 0 = code, 1 = none
    pub fallback: u8,
    /// 0 = dialect, 1 = standard
    pub language_display: u8,
}

#[repr(C)]
pub struct DisplayResolvedOptions {
    pub locale_ptr: *const u8,
    pub locale_len: usize,
    /// 0 = long, 1 = short, 2 = narrow
    pub style: u8,
    /// 0 = language, 1 = region, 2 = script, 3 = currency, 4 = calendar, 5 = dateTimeField
    pub kind: u8,
    /// 0 = code, 1 = none
    pub fallback: u8,
    /// 0 = dialect, 1 = standard (only emitted in JS when kind == 0)
    pub language_display: u8,
}
impl DisplayResolvedOptions {
    const EMPTY: Self = Self {
        locale_ptr: ptr::null(),
        locale_len: 0,
        style: 0,
        kind: 0,
        fallback: 0,
        language_display: 0,
    };
}

fn decode_display_options(raw: &DisplayOptions) -> Result<Options, i32> {
    let style = match raw.style {
        0 => Style::Long,
        1 => Style::Short,
        2 => Style::Narrow,
        _ => return Err(2),
    };
    let kind = match raw.kind {
        0 => Type::Language,
        1 => Type::Region,
        2 => Type::Script,
        3 => Type::Currency,
        4 => Type::Calendar,
        5 => Type::DateTimeField,
        _ => return Err(2),
    };
    let fallback = match raw.fallback {
        0 => Fallback::Code,
        1 => Fallback::None,
        _ => return Err(2),
    };
    let language_display = match raw.language_display {
        0 => LanguageDisplay::Dialect,
        1 => LanguageDisplay::Standard,
        _ => return Err(2),
    };
    Ok(Options {
        kind,
        style,
        fallback,
        language_display,
    })
}

unsafe fn output_utf8(text: String, out: *mut DisplayBytes) {
    let bytes = text.into_bytes().into_boxed_slice();
    let len = bytes.len();
    let data = Box::into_raw(bytes).cast::<u8>();
    unsafe {
        out.write(DisplayBytes { data, len });
    }
}

fn guarded(call: impl FnOnce() -> Result<(), i32>) -> i32 {
    catch_unwind(AssertUnwindSafe(call))
        .map(|value| value.err().unwrap_or(0))
        .unwrap_or(3)
}
fn status(_: Error) -> i32 {
    1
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
unsafe fn output(value: Value, out: *mut DisplayBytes) {
    let bytes = value.to_string().into_bytes().into_boxed_slice();
    let len = bytes.len();
    let data = Box::into_raw(bytes).cast::<u8>();
    unsafe {
        out.write(DisplayBytes { data, len });
    }
}

fn options(json: &str) -> Result<Options, i32> {
    let value: Value = serde_json::from_str(json).map_err(|_| 2)?;
    if !value.is_object() {
        return Err(2);
    }
    if value.get("type").is_none() {
        return Err(4);
    }
    serde_json::from_value(value).map_err(|_| 1)
}

/// Status: 0 success, 1 RangeError/data error, 2 invalid ABI input, 3 panic.
/// 4 TypeError for missing type. Handles belong to caller; destroy exactly once.
/// # Safety
/// `out` is writable. Registry mutation requires exclusive access to its handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_registry_create(out: *mut *mut DisplayRegistry) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    guarded(|| {
        unsafe {
            out.write(Box::into_raw(Box::new(
                DisplayRegistry(Registry::initial()),
            )));
        }
        Ok(())
    })
}

/// Load one pack atomically. Uses the same status codes as registry_create.
/// # Safety
/// `registry` is live and exclusively borrowed; data is readable for len bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_registry_load(
    registry: *mut DisplayRegistry,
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
pub unsafe extern "C" fn formatjs_display_registry_info(
    registry: *const DisplayRegistry,
    out: *mut DisplayBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DisplayBytes::EMPTY);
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
pub unsafe extern "C" fn formatjs_display_create(
    registry: *const DisplayRegistry,
    locale: *const u8,
    locale_len: usize,
    data: *const u8,
    len: usize,
    out: *mut *mut DisplayHandle,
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
            out.write(Box::into_raw(Box::new(DisplayHandle(rules))));
        }
        Ok(())
    })
}

#[derive(Deserialize)]
#[serde(tag = "method", rename_all = "camelCase")]
enum Query {
    ResolvedOptions,
    Of { code: Vec<u16> },
}

#[derive(Deserialize)]
struct MatchRequest {
    requested: Vec<String>,
    #[serde(default)]
    lookup: bool,
    #[serde(default)]
    supported: bool,
}

/// ECMA-402 §9.2.7 step 6.c retains the resolved locale data.
/// https://tc39.es/ecma402/#sec-resolvelocale
/// # Safety
/// Registry live; input readable; out writable. Destroy the snapshot once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_capture(
    registry: *const DisplayRegistry,
    data: *const u8,
    len: usize,
    out: *mut *mut DisplaySnapshot,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let request: MatchRequest =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let registry = unsafe { &(*registry).0 };
        let locale = registry
            .negotiate(&request.requested, request.lookup)
            .map_err(status)?;
        let snapshot = registry.capture(&locale).map_err(status)?;
        unsafe { out.write(Box::into_raw(Box::new(DisplaySnapshot(snapshot)))) };
        Ok(())
    })
}

/// # Safety
/// Snapshot live; options readable; out writable. Destroy the new handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_create_from_snapshot(
    snapshot: *const DisplaySnapshot,
    data: *const u8,
    len: usize,
    out: *mut *mut DisplayHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if snapshot.is_null() {
        return 2;
    }
    guarded(|| {
        let options = options(unsafe { input(data, len)? })?;
        let model = unsafe { (*snapshot).0.clone() }
            .create(&options)
            .map_err(status)?;
        unsafe { out.write(Box::into_raw(Box::new(DisplayHandle(model)))) };
        Ok(())
    })
}

/// # Safety
/// Destroy a live snapshot once. Null is allowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_snapshot_destroy(snapshot: *mut DisplaySnapshot) {
    if !snapshot.is_null() {
        unsafe { drop(Box::from_raw(snapshot)) };
    }
}

/// Match already canonicalized requested tags against currently loaded data.
/// # Safety
/// Registry is live; input bytes readable; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_registry_match(
    registry: *const DisplayRegistry,
    data: *const u8,
    len: usize,
    out: *mut DisplayBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DisplayBytes::EMPTY);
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

/// Query an immutable instance. Code input uses UTF-16 units; malformed UTF-16
/// is an invalid code (RangeError), not malformed ABI JSON. Missing names return null.
/// # Safety
/// Handle is live; query bytes readable; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_query(
    handle: *const DisplayHandle,
    data: *const u8,
    len: usize,
    out: *mut DisplayBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DisplayBytes::EMPTY);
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
            Query::Of { code } => {
                let code = String::from_utf16(&code).map_err(|_| 1)?;
                json!(rules.of(&code).map_err(status)?)
            }
        };
        unsafe {
            output(result, out);
        }
        Ok(())
    })
}

/// Typed variant of `formatjs_display_capture` avoiding JSON serialization.
/// # Safety
/// Registry live; `locales` readable for `locale_count` elements when non-zero; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_capture_typed(
    registry: *const DisplayRegistry,
    locales: *const DisplayLocaleSlice,
    locale_count: usize,
    lookup: bool,
    out: *mut *mut DisplaySnapshot,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if registry.is_null() || (locale_count > 0 && locales.is_null()) {
        return 2;
    }
    if locale_count > (isize::MAX as usize) / std::mem::size_of::<DisplayLocaleSlice>() {
        return 2;
    }
    guarded(|| {
        let mut requested = Vec::with_capacity(locale_count);
        if locale_count > 0 {
            let slices = unsafe { slice::from_raw_parts(locales, locale_count) };
            for item in slices {
                requested.push(unsafe { input(item.data, item.len)? }.to_owned());
            }
        }
        let registry = unsafe { &(*registry).0 };
        let locale = registry.negotiate(&requested, lookup).map_err(status)?;
        let snapshot = registry.capture(&locale).map_err(status)?;
        unsafe { out.write(Box::into_raw(Box::new(DisplaySnapshot(snapshot)))) };
        Ok(())
    })
}

/// Typed variant of `formatjs_display_create_from_snapshot` avoiding JSON serialization.
/// # Safety
/// Snapshot and `options` live; `out` writable. Destroy the new handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_create_from_snapshot_typed(
    snapshot: *const DisplaySnapshot,
    options: *const DisplayOptions,
    out: *mut *mut DisplayHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if snapshot.is_null() || options.is_null() {
        return 2;
    }
    guarded(|| {
        let opts = decode_display_options(unsafe { &*options })?;
        let model = unsafe { (*snapshot).0.clone() }
            .create(&opts)
            .map_err(status)?;
        unsafe { out.write(Box::into_raw(Box::new(DisplayHandle(model)))) };
        Ok(())
    })
}

/// Direct UTF-16 `of(code)` avoiding JSON serialization/deserialization.
/// Status: 0 found (raw UTF-8 in `out`), 5 missing (`undefined`), 1 RangeError (invalid code or lone surrogate), 2 ABI error, 3 panic.
/// # Safety
/// Handle live; `code` readable for `code_len` UTF-16 units when non-zero; `out` writable. Free `out` when status == 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_of_utf16(
    handle: *const DisplayHandle,
    code: *const u16,
    code_len: usize,
    out: *mut DisplayBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(DisplayBytes::EMPTY) };
    if handle.is_null() || (code_len > 0 && code.is_null()) {
        return 2;
    }
    if code_len > (isize::MAX as usize) / std::mem::size_of::<u16>() {
        return 2;
    }
    guarded(|| {
        let units = if code_len == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(code, code_len) }
        };
        let text = String::from_utf16(units).map_err(|_| 1)?;
        let rules = unsafe { &(*handle).0 };
        match rules.of(&text).map_err(status)? {
            Some(name) => {
                unsafe { output_utf8(name, out) };
                Ok(())
            }
            None => Err(5),
        }
    })
}

/// Return resolved options without JSON or allocation.
/// `locale_ptr` borrows from `handle` and stays valid while `handle` is live.
/// # Safety
/// `handle` is live; `out` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_resolved_options(
    handle: *const DisplayHandle,
    out: *mut DisplayResolvedOptions,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(DisplayResolvedOptions::EMPTY) };
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let rules = unsafe { &(*handle).0 };
        let locale = rules.locale();
        let options = rules.options();
        let style = match options.style {
            Style::Long => 0,
            Style::Short => 1,
            Style::Narrow => 2,
        };
        let kind = match options.kind {
            Type::Language => 0,
            Type::Region => 1,
            Type::Script => 2,
            Type::Currency => 3,
            Type::Calendar => 4,
            Type::DateTimeField => 5,
        };
        let fallback = match options.fallback {
            Fallback::Code => 0,
            Fallback::None => 1,
        };
        let language_display = if kind == 0 {
            match options.language_display {
                LanguageDisplay::Dialect => 0,
                LanguageDisplay::Standard => 1,
            }
        } else {
            255
        };
        unsafe {
            out.write(DisplayResolvedOptions {
                locale_ptr: locale.as_ptr(),
                locale_len: locale.len(),
                style,
                kind,
                fallback,
                language_display,
            });
        }
        Ok(())
    })
}

/// Filter canonical requested locales against currently loaded data without JSON.
/// Writes 1 for supported and 0 for unsupported into `out_flags[0..locale_count]`.
/// # Safety
/// `registry` is live; `locales` is readable for `locale_count` elements when non-zero;
/// `out_flags` is writable for `locale_count` bytes when non-zero.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_registry_supported_typed(
    registry: *const DisplayRegistry,
    locales: *const DisplayLocaleSlice,
    locale_count: usize,
    lookup: bool,
    out_flags: *mut u8,
) -> i32 {
    if registry.is_null() || (locale_count > 0 && (locales.is_null() || out_flags.is_null())) {
        return 2;
    }
    if locale_count > (isize::MAX as usize) / std::mem::size_of::<DisplayLocaleSlice>() {
        return 2;
    }
    guarded(|| {
        if locale_count == 0 {
            return Ok(());
        }
        let slices = unsafe { slice::from_raw_parts(locales, locale_count) };
        let mut requested = Vec::with_capacity(locale_count);
        for item in slices {
            requested.push(unsafe { input(item.data, item.len)? }.to_owned());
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
/// Registry is null or a live owned handle. No call may still borrow it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_registry_destroy(handle: *mut DisplayRegistry) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Instance is null or a live owned handle. No call may still borrow it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_destroy(handle: *mut DisplayHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Value is empty or an unreleased result returned by this module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_display_bytes_free(value: DisplayBytes) {
    if !value.data.is_null() {
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(value.data, value.len)) });
    }
}
