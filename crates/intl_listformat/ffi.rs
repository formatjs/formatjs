//! Owned ListFormat handles for JSI. Only coerced primitives cross this ABI;
//! no runtime pointers, JS values or C++ exceptions enter Rust.

use crate::{Error, ListFormat, Options, Style, Type, registry::Registry};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    borrow::Cow,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice, str,
};

pub struct ListRegistry(Registry);
pub struct ListHandle(ListFormat);
pub struct ListSnapshot(crate::registry::LocaleSnapshot);

#[repr(C)]
pub struct ListBytes {
    pub data: *mut u8,
    pub len: usize,
}
#[repr(C)]
pub struct ListSlice {
    pub data: *const u16,
    pub len: usize,
}
#[repr(C)]
pub struct ListLocaleSlice {
    pub data: *const u8,
    pub len: usize,
}
#[repr(C)]
pub struct ListUnits {
    pub data: *mut u16,
    pub len: usize,
}
#[repr(C)]
pub struct ListResolvedOptions {
    pub locale_ptr: *const u8,
    pub locale_len: usize,
    pub kind: u8,
    pub style: u8,
}
impl ListResolvedOptions {
    const EMPTY: Self = Self {
        locale_ptr: ptr::null(),
        locale_len: 0,
        kind: 0,
        style: 0,
    };
}
impl ListUnits {
    const EMPTY: Self = Self {
        data: ptr::null_mut(),
        len: 0,
    };
}
impl ListBytes {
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
unsafe fn output(value: Value, out: *mut ListBytes) {
    let bytes = value.to_string().into_bytes().into_boxed_slice();
    let len = bytes.len();
    let data = Box::into_raw(bytes).cast::<u8>();
    unsafe {
        out.write(ListBytes { data, len });
    }
}

fn options(json: &str) -> Result<Options, i32> {
    let value: Value = serde_json::from_str(json).map_err(|_| 2)?;
    if !value.is_object() {
        return Err(2);
    }
    serde_json::from_value(value).map_err(|_| 1)
}

/// Status: 0 success, 1 RangeError/data error, 2 invalid ABI input, 3 panic.
/// Successful handles belong to caller and must be destroyed once.
/// # Safety
/// `out` is writable. Registry mutation requires exclusive access to its handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_registry_create(out: *mut *mut ListRegistry) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    guarded(|| {
        unsafe {
            out.write(Box::into_raw(Box::new(ListRegistry(Registry::initial()))));
        }
        Ok(())
    })
}

/// Load one pack atomically. Uses the same status codes as registry_create.
/// # Safety
/// `registry` is live and exclusively borrowed; data is readable for len bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_registry_load(
    registry: *mut ListRegistry,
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
pub unsafe extern "C" fn formatjs_list_registry_info(
    registry: *const ListRegistry,
    out: *mut ListBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ListBytes::EMPTY);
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
pub unsafe extern "C" fn formatjs_list_create(
    registry: *const ListRegistry,
    locale: *const u8,
    locale_len: usize,
    data: *const u8,
    len: usize,
    out: *mut *mut ListHandle,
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
            out.write(Box::into_raw(Box::new(ListHandle(rules))));
        }
        Ok(())
    })
}

/// Negotiate canonical requested tags and create with default type/style.
/// # Safety
/// Registry is live; JSON bytes are readable; out writable. Free the handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_create_default(
    registry: *const ListRegistry,
    data: *const u8,
    len: usize,
    out: *mut *mut ListHandle,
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
        let requested: Vec<String> =
            serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)?;
        let registry = unsafe { &(*registry).0 };
        let locale = registry.negotiate(&requested, false).map_err(status)?;
        let rules = registry
            .create(&locale, &Options::default())
            .map_err(status)?;
        unsafe {
            out.write(Box::into_raw(Box::new(ListHandle(rules))));
        }
        Ok(())
    })
}

#[derive(Deserialize)]
#[serde(tag = "method", rename_all = "camelCase")]
enum Query {
    ResolvedOptions,
    JoinPlan,
    Format { list: Vec<Vec<u16>> },
    FormatToParts { list: Vec<Vec<u16>> },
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
pub unsafe extern "C" fn formatjs_list_capture(
    registry: *const ListRegistry,
    data: *const u8,
    len: usize,
    out: *mut *mut ListSnapshot,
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
        unsafe { out.write(Box::into_raw(Box::new(ListSnapshot(snapshot)))) };
        Ok(())
    })
}

/// # Safety
/// Snapshot live; options readable; out writable. Destroy the new handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_create_from_snapshot(
    snapshot: *const ListSnapshot,
    data: *const u8,
    len: usize,
    out: *mut *mut ListHandle,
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
        unsafe { out.write(Box::into_raw(Box::new(ListHandle(model)))) };
        Ok(())
    })
}

unsafe fn read_locales(
    locales: *const ListLocaleSlice,
    locales_len: usize,
) -> Result<Vec<String>, i32> {
    if locales_len > isize::MAX as usize / std::mem::size_of::<ListLocaleSlice>()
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

/// Typed zero-JSON default constructor: negotiates requested locales (best-fit)
/// and constructs a ListFormat with default type (`conjunction`) and style (`long`).
/// # Safety
/// Registry is live; `locales` is readable for `locales_len` entries; `out` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_create_default_typed(
    registry: *const ListRegistry,
    locales: *const ListLocaleSlice,
    locales_len: usize,
    out: *mut *mut ListHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locales(locales, locales_len)? };
        let registry = unsafe { &(*registry).0 };
        let locale = registry.negotiate(&requested, false).map_err(status)?;
        let rules = registry
            .create(&locale, &Options::default())
            .map_err(status)?;
        unsafe { out.write(Box::into_raw(Box::new(ListHandle(rules)))) };
        Ok(())
    })
}

/// Typed zero-JSON locale snapshot capture.
/// # Safety
/// Registry is live; `locales` is readable for `locales_len` entries; `out` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_capture_typed(
    registry: *const ListRegistry,
    locales: *const ListLocaleSlice,
    locales_len: usize,
    lookup: bool,
    out: *mut *mut ListSnapshot,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locales(locales, locales_len)? };
        let registry = unsafe { &(*registry).0 };
        let locale = registry.negotiate(&requested, lookup).map_err(status)?;
        let snapshot = registry.capture(&locale).map_err(status)?;
        unsafe { out.write(Box::into_raw(Box::new(ListSnapshot(snapshot)))) };
        Ok(())
    })
}

/// Typed zero-JSON constructor from a captured locale snapshot.
/// `list_type`: 0 = Conjunction, 1 = Disjunction, 2 = Unit.
/// `style`: 0 = Long, 1 = Short, 2 = Narrow.
/// # Safety
/// Snapshot is live; `out` is writable. Destroy the new handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_create_from_snapshot_typed(
    snapshot: *const ListSnapshot,
    list_type: u8,
    style: u8,
    out: *mut *mut ListHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if snapshot.is_null() {
        return 2;
    }
    guarded(|| {
        let kind = match list_type {
            0 => Type::Conjunction,
            1 => Type::Disjunction,
            2 => Type::Unit,
            _ => return Err(1),
        };
        let style = match style {
            0 => Style::Long,
            1 => Style::Short,
            2 => Style::Narrow,
            _ => return Err(1),
        };
        let options = Options { kind, style };
        let model = unsafe { (*snapshot).0.clone() }
            .create(&options)
            .map_err(status)?;
        unsafe { out.write(Box::into_raw(Box::new(ListHandle(model)))) };
        Ok(())
    })
}

/// # Safety
/// Destroy a live snapshot once. Null is allowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_snapshot_destroy(snapshot: *mut ListSnapshot) {
    if !snapshot.is_null() {
        unsafe { drop(Box::from_raw(snapshot)) };
    }
}

/// Match already canonicalized requested tags against currently loaded data.
/// # Safety
/// Registry is live; input bytes readable; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_registry_match(
    registry: *const ListRegistry,
    data: *const u8,
    len: usize,
    out: *mut ListBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ListBytes::EMPTY);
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

/// Query an immutable instance. List elements and output values use UTF-16
/// unit arrays; JSON never decodes application strings as Unicode scalar text.
/// # Safety
/// Handle is live; query bytes readable; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_query(
    handle: *const ListHandle,
    data: *const u8,
    len: usize,
    out: *mut ListBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ListBytes::EMPTY);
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
            Query::JoinPlan => serde_json::to_value(rules.join_plan()).map_err(|_| 2)?,
            Query::Format { list } => json!(rules.format(&list)),
            Query::FormatToParts { list } => json!(rules.format_to_parts(&list)),
        };
        unsafe {
            output(result, out);
        }
        Ok(())
    })
}

unsafe fn list_values<'a>(
    items: *const ListSlice,
    len: usize,
    inline: &'a mut [&'a [u16]; 8],
) -> Result<Cow<'a, [&'a [u16]]>, i32> {
    if len > isize::MAX as usize / std::mem::size_of::<ListSlice>() || (len != 0 && items.is_null())
    {
        return Err(2);
    }
    let items = if len == 0 {
        &[][..]
    } else {
        unsafe { slice::from_raw_parts(items, len) }
    };
    let read = |item: &ListSlice| {
        if item.len > isize::MAX as usize / std::mem::size_of::<u16>()
            || (item.len != 0 && item.data.is_null())
        {
            return Err(2);
        }
        let units = if item.len == 0 {
            &[][..]
        } else {
            unsafe { slice::from_raw_parts(item.data, item.len) }
        };
        Ok(units)
    };
    if len <= inline.len() {
        for (slot, item) in inline.iter_mut().zip(items) {
            *slot = read(item)?;
        }
        Ok(Cow::Borrowed(&inline[..len]))
    } else {
        let mut values = Vec::with_capacity(len);
        for item in items {
            values.push(read(item)?);
        }
        Ok(Cow::Owned(values))
    }
}

unsafe fn output_units(result: Vec<u16>, out: *mut ListUnits) {
    let result = result.into_boxed_slice();
    let len = result.len();
    unsafe {
        out.write(ListUnits {
            data: Box::into_raw(result).cast(),
            len,
        })
    };
}

/// Format validated string values without JSON or Unicode scalar conversion.
/// # Safety
/// Handle is live; items and their UTF-16 slices are readable; out writable.
/// Free successful output exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_format(
    handle: *const ListHandle,
    items: *const ListSlice,
    len: usize,
    out: *mut ListUnits,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ListUnits::EMPTY) };
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let mut inline = [&[][..]; 8];
        let values = unsafe { list_values(items, len, &mut inline)? };
        let result = unsafe { &(*handle).0 }.format_borrowed(&values);
        unsafe { output_units(result, out) };
        Ok(())
    })
}

/// Return parts as UTF-16 records: kind, high length, low length, value units.
/// # Safety
/// Same input and output ownership contract as formatjs_list_format.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_parts(
    handle: *const ListHandle,
    items: *const ListSlice,
    len: usize,
    out: *mut ListUnits,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ListUnits::EMPTY) };
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let mut inline = [&[][..]; 8];
        let values = unsafe { list_values(items, len, &mut inline)? };
        let parts = unsafe { &(*handle).0 }.format_to_parts_borrowed(&values);
        let mut result = Vec::new();
        for part in parts {
            let len = u32::try_from(part.value.len()).map_err(|_| 2)?;
            result.extend_from_slice(&[
                if part.kind == "element" { 0 } else { 1 },
                (len >> 16) as u16,
                len as u16,
            ]);
            result.extend(part.value);
        }
        unsafe { output_units(result, out) };
        Ok(())
    })
}

/// Return resolved options without JSON or allocation.
/// `locale_ptr` borrows from `handle` and stays valid while `handle` is live.
/// `kind`: 0 = Conjunction, 1 = Disjunction, 2 = Unit.
/// `style`: 0 = Long, 1 = Short, 2 = Narrow.
/// # Safety
/// `handle` is live; `out` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_resolved_options(
    handle: *const ListHandle,
    out: *mut ListResolvedOptions,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ListResolvedOptions::EMPTY) };
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let rules = unsafe { &(*handle).0 };
        let locale = rules.locale();
        let options = rules.options();
        let kind = match options.kind {
            Type::Conjunction => 0,
            Type::Disjunction => 1,
            Type::Unit => 2,
        };
        let style = match options.style {
            Style::Long => 0,
            Style::Short => 1,
            Style::Narrow => 2,
        };
        unsafe {
            out.write(ListResolvedOptions {
                locale_ptr: locale.as_ptr(),
                locale_len: locale.len(),
                kind,
                style,
            });
        }
        Ok(())
    })
}

/// Filter canonical requested locales against currently loaded data without JSON.
/// Writes 1 for supported and 0 for unsupported into `out_flags[0..locales_len]`.
/// # Safety
/// `registry` is live; `locales` is readable for `locales_len` entries;
/// `out_flags` is writable for `locales_len` bytes when `locales_len > 0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_registry_supported_typed(
    registry: *const ListRegistry,
    locales: *const ListLocaleSlice,
    locales_len: usize,
    lookup: bool,
    out_flags: *mut u8,
) -> i32 {
    if registry.is_null() || (locales_len != 0 && out_flags.is_null()) {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locales(locales, locales_len)? };
        let flags = if locales_len == 0 {
            &mut [][..]
        } else {
            unsafe { slice::from_raw_parts_mut(out_flags, locales_len) }
        };
        if requested.is_empty() {
            return Ok(());
        }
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
/// Value is empty or an unreleased result from formatjs_list_format.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_units_free(value: ListUnits) {
    if !value.data.is_null() {
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(value.data, value.len)) });
    }
}

/// # Safety
/// Registry is null or a live owned handle. No call may still borrow it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_registry_destroy(handle: *mut ListRegistry) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Instance is null or a live owned handle. No call may still borrow it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_destroy(handle: *mut ListHandle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) });
    }
}
/// # Safety
/// Value is empty or an unreleased result returned by this module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_list_bytes_free(value: ListBytes) {
    if !value.data.is_null() {
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(value.data, value.len)) });
    }
}
