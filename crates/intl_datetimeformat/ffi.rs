//! Thread-bound owned handles. Callback contexts stay opaque to Rust.
use crate::ffi_input::Value;
use crate::{
    DateTimeFormat, Error, Runtime,
    calendar::{CalendarFields, CalendarProvider},
    data::{HourCycle, LocaleData},
    fields::{Components, FractionalDigits, NumericWidth, TextWidth, Width, ZoneWidth},
    instance::Construction,
    matching::Style,
    pattern::Source,
    registry::{Resolution, ResolutionOptions},
    render::{Part, PartKind},
    selection::{DateLocaleMode, Options, Snapshot},
    timezone::TimeZone,
};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    ffi::c_void,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
    rc::Rc,
    slice, str,
    sync::Arc,
};

thread_local! {
    static FORMAT_SCRATCH: RefCell<String> = RefCell::new(String::with_capacity(128));
}

pub struct DateTimeRegistry(Runtime);
impl DateTimeRegistry {
    pub fn runtime(&self) -> Runtime {
        self.0.clone()
    }
}
pub struct DateTimeHandle(Rc<DateTimeFormat>);
pub struct DateTimeConstruction {
    construction: Option<Construction>,
    phase: Phase,
}
enum Phase {
    Begun,
    Resolved {
        resolution: Resolution,
        locale: Arc<LocaleData>,
        hour12: Option<bool>,
    },
    Zoned {
        resolution: Resolution,
        locale: Arc<LocaleData>,
        hour12: Option<bool>,
        zone: TimeZone,
    },
    Captured {
        snapshot: Snapshot,
        zone: TimeZone,
    },
    Finished,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeBytes {
    pub data: *mut u8,
    pub len: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeSlice {
    pub data: *const u8,
    pub len: usize,
}
impl DateTimeSlice {
    fn from_str(text: &str) -> Self {
        Self {
            data: text.as_ptr(),
            len: text.len(),
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeResolveOptions {
    /// 0 = best fit (default), 1 = lookup
    pub locale_matcher: u8,
    /// 0 = unset, 1 = false, 2 = true
    pub hour12: u8,
    /// 0 = unset, 1 = h11, 2 = h12, 3 = h23, 4 = h24
    pub hour_cycle: u8,
    /// Non-zero when locales were already canonicalized by JS.
    pub already_canonical: u8,
    /// Empty slice means unset.
    pub calendar: DateTimeSlice,
    /// Empty slice means unset.
    pub numbering_system: DateTimeSlice,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeComponents {
    /// 0 = unset, 1 = narrow, 2 = short, 3 = long
    pub weekday: u8,
    /// 0 = unset, 1 = narrow, 2 = short, 3 = long
    pub era: u8,
    /// 0 = unset, 1 = 2-digit, 2 = numeric
    pub year: u8,
    /// 0 = unset, 1 = 2-digit, 2 = numeric, 3 = narrow, 4 = short, 5 = long
    pub month: u8,
    /// 0 = unset, 1 = 2-digit, 2 = numeric
    pub day: u8,
    /// 0 = unset, 1 = narrow, 2 = short, 3 = long
    pub day_period: u8,
    /// 0 = unset, 1 = 2-digit, 2 = numeric
    pub hour: u8,
    /// 0 = unset, 1 = 2-digit, 2 = numeric
    pub minute: u8,
    /// 0 = unset, 1 = 2-digit, 2 = numeric
    pub second: u8,
    /// 0 = unset, 1..=3 = fractionalSecondDigits
    pub fractional_second_digits: u8,
    /// 0 = unset, 1 = long, 2 = short, 3 = longOffset, 4 = shortOffset, 5 = longGeneric, 6 = shortGeneric
    pub time_zone_name: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeResolved {
    pub locale: DateTimeSlice,
    pub calendar: DateTimeSlice,
    pub numbering_system: DateTimeSlice,
    pub time_zone: DateTimeSlice,
    /// 0 = unset, 1 = h11, 2 = h12, 3 = h23, 4 = h24
    pub hour_cycle: u8,
    /// 0 = unset, 1 = false, 2 = true
    pub hour12: u8,
    pub components: DateTimeComponents,
    /// 0 = unset, 1 = full, 2 = long, 3 = medium, 4 = short
    pub date_style: u8,
    /// 0 = unset, 1 = full, 2 = long, 3 = medium, 4 = short
    pub time_style: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateTimeCreateOptions {
    /// 0 = best fit (default), 1 = basic
    pub format_matcher: u8,
    /// 0 = unset, 1 = full, 2 = long, 3 = medium, 4 = short
    pub date_style: u8,
    /// 0 = unset, 1 = full, 2 = long, 3 = medium, 4 = short
    pub time_style: u8,
    /// 0 = false, non-zero = true
    pub zoned_locale: u8,
    /// 0 = unset, 1 = all, 2 = date, 3 = time
    pub date_locale: u8,
}
impl DateTimeBytes {
    const EMPTY: Self = Self {
        data: ptr::null_mut(),
        len: 0,
    };
}
#[repr(C)]
pub struct DateTimeBorrowed {
    pub data: *const u8,
    pub len: usize,
}
pub type CalendarCall = unsafe extern "C" fn(*mut c_void, i64, *mut DateTimeBorrowed) -> i32;
pub type CalendarRelease = unsafe extern "C" fn(*mut c_void);
struct CallbackContext {
    context: *mut c_void,
    release: Option<unsafe extern "C" fn(*mut c_void)>,
}
impl Drop for CallbackContext {
    fn drop(&mut self) {
        if let Some(release) = self.release {
            unsafe { release(self.context) }
        }
    }
}
struct Callback {
    context: CallbackContext,
    call: CalendarCall,
}
impl CalendarProvider for Callback {
    fn date_from_time(&self, milliseconds: i64) -> Result<CalendarFields, Error> {
        let mut out = DateTimeBorrowed {
            data: ptr::null(),
            len: 0,
        };
        if unsafe { (self.call)(self.context.context, milliseconds, &mut out) } != 0 {
            return Err(Error::CalendarCallback);
        }
        let text = unsafe { input(out.data, out.len) }.map_err(|_| Error::InvalidLocaleData)?;
        serde_json::from_str(text).map_err(|_| Error::InvalidLocaleData)
    }
}
pub(crate) fn status(error: Error) -> i32 {
    match error {
        Error::CalendarCallback => 5,
        Error::StyleComponents
        | Error::TemporalMismatch
        | Error::TemporalTypeMismatch
        | Error::UnsupportedTemporal => 4,
        _ => 1,
    }
}
pub(crate) fn guarded(call: impl FnOnce() -> Result<(), i32>) -> i32 {
    catch_unwind(AssertUnwindSafe(call))
        .map(|result| result.err().unwrap_or(0))
        .unwrap_or(3)
}
/// # Safety
/// Input readable for len bytes for the returned borrow.
pub unsafe fn input<'a>(data: *const u8, len: usize) -> Result<&'a str, i32> {
    if len > isize::MAX as usize {
        return Err(2);
    }
    if data.is_null() {
        return if len == 0 { Ok("") } else { Err(2) };
    }
    str::from_utf8(unsafe { slice::from_raw_parts(data, len) }).map_err(|_| 2)
}
fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, i32> {
    serde_json::to_vec(value).map_err(|_| 2)
}
unsafe fn output(value: Vec<u8>, out: *mut DateTimeBytes) {
    let value = value.into_boxed_slice();
    let len = value.len();
    unsafe {
        out.write(DateTimeBytes {
            data: Box::into_raw(value).cast::<u8>(),
            len,
        });
    }
}
unsafe fn output_slice(bytes: &[u8], out: *mut DateTimeBytes) {
    let value: Box<[u8]> = Box::from(bytes);
    let len = value.len();
    unsafe {
        out.write(DateTimeBytes {
            data: Box::into_raw(value).cast::<u8>(),
            len,
        });
    }
}
fn format_with_scratch(
    out: *mut DateTimeBytes,
    f: impl FnOnce(&mut String) -> Result<(), Error>,
) -> Result<(), i32> {
    FORMAT_SCRATCH.with(|cell| {
        if let Ok(mut buf) = cell.try_borrow_mut() {
            buf.clear();
            f(&mut buf).map_err(status)?;
            unsafe {
                output_slice(buf.as_bytes(), out);
            }
            if buf.capacity() > 4096 {
                *buf = String::with_capacity(128);
            }
            Ok(())
        } else {
            let mut buf = String::with_capacity(64);
            f(&mut buf).map_err(status)?;
            unsafe {
                output(buf.into_bytes(), out);
            }
            Ok(())
        }
    })
}
fn format_with_scratch_into(
    stack_buf: *mut u8,
    stack_cap: usize,
    out_len: *mut usize,
    overflow: *mut DateTimeBytes,
    f: impl FnOnce(&mut String) -> Result<(), Error>,
) -> Result<(), i32> {
    FORMAT_SCRATCH.with(|cell| {
        if let Ok(mut buf) = cell.try_borrow_mut() {
            buf.clear();
            f(&mut buf).map_err(status)?;
            let bytes = buf.as_bytes();
            let len = bytes.len();
            if len <= stack_cap {
                unsafe {
                    if len > 0 {
                        ptr::copy_nonoverlapping(bytes.as_ptr(), stack_buf, len);
                    }
                    out_len.write(len);
                }
            } else {
                unsafe {
                    output_slice(bytes, overflow);
                    out_len.write(len);
                }
            }
            if buf.capacity() > 4096 {
                *buf = String::with_capacity(128);
            }
            Ok(())
        } else {
            let mut buf = String::with_capacity(64);
            f(&mut buf).map_err(status)?;
            let len = buf.len();
            if len <= stack_cap {
                unsafe {
                    if len > 0 {
                        ptr::copy_nonoverlapping(buf.as_ptr(), stack_buf, len);
                    }
                    out_len.write(len);
                }
            } else {
                unsafe {
                    output(buf.into_bytes(), overflow);
                    out_len.write(len);
                }
            }
            Ok(())
        }
    })
}
unsafe fn request<T: serde::de::DeserializeOwned>(data: *const u8, len: usize) -> Result<T, i32> {
    serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)
}
/// # Safety
/// Out writable. All handles and callbacks remain on their creating thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_registry_create(out: *mut *mut DateTimeRegistry) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    guarded(|| {
        unsafe {
            out.write(Box::into_raw(Box::new(
                DateTimeRegistry(Runtime::initial()),
            )));
        }
        Ok(())
    })
}
/// Kind 0 base locale, 1 calendar locale patch, 2 timezone transitions.
/// # Safety
/// Registry live; input readable. No simultaneous handle mutation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_registry_load(
    registry: *const DateTimeRegistry,
    kind: u32,
    data: *const u8,
    len: usize,
) -> i32 {
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let runtime = unsafe { (&*registry).runtime() };
        let text = unsafe { input(data, len)? };
        match kind {
            0 => runtime.add_locale_data(text),
            1 => runtime.add_calendar_locale_data(text),
            2 => runtime.time_zones().load_json(text),
            _ => return Err(2),
        }
        .map_err(status)
    })
}
/// # Safety
/// Registry live; out writable. Free successful bytes once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_registry_info(
    registry: *const DateTimeRegistry,
    out: *mut DateTimeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DateTimeBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let runtime = unsafe { (&*registry).runtime() };
        let value = runtime.info().map_err(status)?;
        unsafe {
            output(encode(&value)?, out);
        }
        Ok(())
    })
}
/// # Safety
/// Registry live; out writable. Free successful bytes once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_registry_calendars(
    registry: *const DateTimeRegistry,
    out: *mut DateTimeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DateTimeBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let runtime = unsafe { (&*registry).runtime() };
        unsafe {
            output(encode(&runtime.available_calendars())?, out);
        }
        Ok(())
    })
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RegistryZone {
    Host {
        #[serde(rename = "hostTimeZone")]
        name: String,
    },
    Override(Option<String>),
}
/// Return 0 for an available zone, 1 for an unavailable zone.
/// # Safety
/// Registry live; input readable for len bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_registry_has_zone(
    registry: *const DateTimeRegistry,
    data: *const u8,
    len: usize,
) -> i32 {
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let runtime = unsafe { (&*registry).runtime() };
        runtime
            .time_zones()
            .resolve(unsafe { input(data, len)? })
            .map(|_| ())
            .map_err(status)
    })
}

/// JSON string sets an override; null clears it. An object with hostTimeZone
/// updates the host default while retaining any override.
/// # Safety
/// Registry live; input readable for len bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_registry_zone(
    registry: *const DateTimeRegistry,
    data: *const u8,
    len: usize,
) -> i32 {
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let runtime = unsafe { (&*registry).runtime() };
        match unsafe { request(data, len)? } {
            RegistryZone::Host { name } => {
                runtime.time_zones().set_host_time_zone(name);
                Ok(())
            }
            RegistryZone::Override(value) => runtime
                .time_zones()
                .set_default_time_zone(value.as_deref())
                .map_err(status),
        }
    })
}
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct SupportedOptions {
    locale_matcher: Option<String>,
}
#[derive(Deserialize)]
struct Supported {
    locales: Vec<String>,
    #[serde(default)]
    options: SupportedOptions,
}
/// # Safety
/// Registry live; input readable; out writable. Free successful bytes once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_supported(
    registry: *const DateTimeRegistry,
    data: *const u8,
    len: usize,
    out: *mut DateTimeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DateTimeBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let runtime = unsafe { (&*registry).runtime() };
        let request: Supported = unsafe { request(data, len)? };
        let values = runtime
            .supported_locales(&request.locales, request.options.locale_matcher.as_deref())
            .map_err(status)?;
        unsafe {
            output(encode(&values)?, out);
        }
        Ok(())
    })
}
/// Context transfers on entry when release is supplied, including rejected calls.
/// Callback output is borrowed until its next invocation; nonzero means foreign failure.
/// # Safety
/// Registry live; name readable. Call/release never unwind and stay on this thread.
/// Callback output remains readable until the next callback or release.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_registry_calendar(
    registry: *const DateTimeRegistry,
    name: *const u8,
    len: usize,
    context: *mut c_void,
    call: Option<unsafe extern "C" fn(*mut c_void, i64, *mut DateTimeBorrowed) -> i32>,
    release: Option<unsafe extern "C" fn(*mut c_void)>,
) -> i32 {
    let context = CallbackContext { context, release };
    if registry.is_null() || call.is_none() {
        return 2;
    }
    guarded(|| {
        let runtime = unsafe { (&*registry).runtime() };
        let name = unsafe { input(name, len)? }.to_owned();
        let call = call.ok_or(2)?;
        runtime.register_calendar(name, Arc::new(Callback { context, call }));
        Ok(())
    })
}
/// Capture timezone availability before host locale/option coercion.
/// # Safety
/// Registry live; out writable. Destroy successful construction once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_begin(
    registry: *const DateTimeRegistry,
    out: *mut *mut DateTimeConstruction,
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
        let runtime = unsafe { (&*registry).runtime() };
        let value = DateTimeConstruction {
            construction: Some(runtime.begin()),
            phase: Phase::Begun,
        };
        unsafe {
            out.write(Box::into_raw(Box::new(value)));
        }
        Ok(())
    })
}
#[derive(Deserialize)]
struct Resolve {
    locales: Vec<String>,
    #[serde(default)]
    options: ResolutionOptions,
}
/// # Safety
/// Construction live and exclusive, still begun; input readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_resolve(
    handle: *mut DateTimeConstruction,
    data: *const u8,
    len: usize,
) -> i32 {
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let request: Resolve = unsafe { request(data, len)? };
        let handle = unsafe { &mut *handle };
        if !matches!(handle.phase, Phase::Begun) {
            return Err(2);
        }
        // ECMA-402 §11.1.2 step 13 retains the resolved record across option reads.
        // https://tc39.es/ecma402/#sec-createdatetimeformat
        let (resolution, locale) = handle
            .construction
            .as_ref()
            .ok_or(2)?
            .resolve_with_data(&request.locales, &request.options)
            .map_err(status)?;
        handle.phase = Phase::Resolved {
            resolution,
            locale,
            hour12: request.options.hour12,
        };
        Ok(())
    })
}
/// # Safety
/// Construction live and exclusive, already resolved; input JSON string/null readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_zone(
    handle: *mut DateTimeConstruction,
    data: *const u8,
    len: usize,
) -> i32 {
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let value: Option<String> = unsafe { request(data, len)? };
        let handle = unsafe { &mut *handle };
        if !matches!(handle.phase, Phase::Resolved { .. }) {
            return Err(2);
        }
        // ECMA-402 §11.1.2 steps 19–21 validate and retain the resolved zone.
        // https://tc39.es/ecma402/#sec-createdatetimeformat
        let zone = handle
            .construction
            .as_ref()
            .ok_or(2)?
            .time_zone(value.as_deref())
            .map_err(status)?;
        let Phase::Resolved {
            resolution,
            locale,
            hour12,
        } = std::mem::replace(&mut handle.phase, Phase::Finished)
        else {
            return Err(2);
        };
        handle.phase = Phase::Zoned {
            resolution,
            locale,
            hour12,
            zone,
        };
        Ok(())
    })
}
/// Load formats from the resolved record before the host reads late options.
/// # Safety
/// Construction live and exclusive, already zoned; component JSON readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_capture(
    handle: *mut DateTimeConstruction,
    data: *const u8,
    len: usize,
) -> i32 {
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let mut components: Components = unsafe { request(data, len)? };
        let handle = unsafe { &mut *handle };
        if !matches!(handle.phase, Phase::Zoned { .. }) {
            return Err(2);
        }
        let Phase::Zoned {
            resolution,
            locale,
            hour12,
            zone,
        } = std::mem::replace(&mut handle.phase, Phase::Finished)
        else {
            return Err(2);
        };
        components.hour12 = hour12;
        match Snapshot::from_locale(locale.clone(), resolution.clone(), components) {
            Ok(snapshot) => {
                handle.phase = Phase::Captured { snapshot, zone };
                Ok(())
            }
            Err(error) => {
                handle.phase = Phase::Zoned {
                    resolution,
                    locale,
                    hour12,
                    zone,
                };
                Err(status(error))
            }
        }
    })
}
#[derive(Deserialize)]
struct CreateOptions {
    #[serde(flatten)]
    options: Options,
    #[serde(default, rename = "zonedLocale")]
    zoned_locale: bool,
    #[serde(default, rename = "dateLocale")]
    date_locale: Option<crate::selection::DateLocaleMode>,
}
/// A valid finalization attempt consumes construction state, even when options fail.
/// # Safety
/// Construction live and exclusive, already captured; late options readable; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_create(
    handle: *mut DateTimeConstruction,
    data: *const u8,
    len: usize,
    out: *mut *mut DateTimeHandle,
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
        let options: CreateOptions = unsafe { request(data, len)? };
        let handle = unsafe { &mut *handle };
        if !matches!(handle.phase, Phase::Captured { .. }) {
            return Err(2);
        }
        let Phase::Captured { snapshot, zone } =
            std::mem::replace(&mut handle.phase, Phase::Finished)
        else {
            return Err(2);
        };
        let configuration = snapshot
            .select_with_date_locale(&options.options, options.date_locale)
            .map_err(status)?
            .with_zoned_locale(options.zoned_locale);
        let value = handle
            .construction
            .take()
            .ok_or(2)?
            .finish(configuration, zone);
        unsafe {
            out.write(Box::into_raw(Box::new(DateTimeHandle(Rc::new(value)))));
        }
        Ok(())
    })
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum TransitionDirection {
    Next,
    Previous,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
enum Query {
    Resolved {},
    Format {
        value: Value,
    },
    Parts {
        value: Value,
    },
    Range {
        first: Value,
        second: Value,
    },
    RangeParts {
        first: Value,
        second: Value,
    },
    TemporalTimeZone {
        instant: String,
        #[serde(default)]
        direction: Option<TransitionDirection>,
    },
}
/// # Safety
/// Handle live on entry; input readable; out writable. Reentrant destruction is allowed.
/// Free successful bytes once. Foreign callback failures return status 5.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_query(
    handle: *const DateTimeHandle,
    data: *const u8,
    len: usize,
    out: *mut DateTimeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DateTimeBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let formatter = unsafe { (&*handle).0.clone() };
        let query: Query = unsafe { request(data, len)? };
        let bytes = match query {
            Query::Resolved {} => encode(&formatter.resolved_options())?,
            Query::Format { value } => {
                encode(&formatter.format(&value.into_value()?).map_err(status)?)?
            }
            Query::Parts { value } => encode(
                &formatter
                    .format_to_parts(&value.into_value()?)
                    .map_err(status)?,
            )?,
            Query::Range { first, second } => encode(
                &formatter
                    .format_range(&first.into_value()?, &second.into_value()?)
                    .map_err(status)?,
            )?,
            Query::RangeParts { first, second } => encode(
                &formatter
                    .format_range_to_parts(&first.into_value()?, &second.into_value()?)
                    .map_err(status)?,
            )?,
            Query::TemporalTimeZone { instant, direction } => {
                const INSTANT_LIMIT_NS: i128 = 8_640_000_000_000_000_000_000;
                let instant = instant.parse::<i128>().map_err(|_| 2)?;
                if !(-INSTANT_LIMIT_NS..=INSTANT_LIMIT_NS).contains(&instant) {
                    return Err(2);
                }
                match direction {
                    None => encode(&formatter.time_zone_offset_nanoseconds(instant).to_string())?,
                    Some(direction) => encode(
                        &formatter
                            .time_zone_transition(
                                instant,
                                matches!(direction, TransitionDirection::Next),
                            )
                            .map(|value| value.to_string()),
                    )?,
                }
            }
        };
        unsafe {
            output(bytes, out);
        }
        Ok(())
    })
}
/// Fast path for formatting a numeric timestamp directly to raw UTF-8 bytes without JSON.
/// # Safety
/// Handle live on entry; out writable. Reentrant destruction is allowed.
/// Free successful bytes once. Foreign callback failures return status 5.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_format_number(
    handle: *const DateTimeHandle,
    value: f64,
    out: *mut DateTimeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DateTimeBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let formatter = unsafe { (&*handle).0.clone() };
        format_with_scratch(out, |buf| formatter.format_number_into(value, buf))
    })
}

/// Fast path for `format` writing into a caller-provided stack buffer when output fits.
/// If output exceeds `stack_cap`, `overflow` is populated and must be freed once.
/// # Safety
/// Handle live on entry; `stack_buf` writable for `stack_cap` bytes; `out_len` and `overflow` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_format_number_into(
    handle: *const DateTimeHandle,
    value: f64,
    stack_buf: *mut u8,
    stack_cap: usize,
    out_len: *mut usize,
    overflow: *mut DateTimeBytes,
) -> i32 {
    if out_len.is_null() || overflow.is_null() || (stack_cap > 0 && stack_buf.is_null()) {
        return 2;
    }
    unsafe {
        out_len.write(0);
        overflow.write(DateTimeBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let formatter = unsafe { (&*handle).0.clone() };
        format_with_scratch_into(stack_buf, stack_cap, out_len, overflow, |buf| {
            formatter.format_number_into(value, buf)
        })
    })
}

/// Fast path for `formatRange` writing into a caller-provided stack buffer when output fits.
/// If output exceeds `stack_cap`, `overflow` is populated and must be freed once.
/// # Safety
/// Handle live on entry; `stack_buf` writable for `stack_cap` bytes; `out_len` and `overflow` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_format_range_numbers_into(
    handle: *const DateTimeHandle,
    first: f64,
    second: f64,
    stack_buf: *mut u8,
    stack_cap: usize,
    out_len: *mut usize,
    overflow: *mut DateTimeBytes,
) -> i32 {
    if out_len.is_null() || overflow.is_null() || (stack_cap > 0 && stack_buf.is_null()) {
        return 2;
    }
    unsafe {
        out_len.write(0);
        overflow.write(DateTimeBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let formatter = unsafe { (&*handle).0.clone() };
        format_with_scratch_into(stack_buf, stack_cap, out_len, overflow, |buf| {
            formatter.format_range_numbers_into(first, second, buf)
        })
    })
}

unsafe fn optional_slice(value: DateTimeSlice) -> Result<Option<String>, i32> {
    if value.len == 0 {
        return Ok(None);
    }
    Ok(Some(unsafe { input(value.data, value.len)? }.to_owned()))
}

unsafe fn read_locales(
    locales: *const DateTimeSlice,
    locales_len: usize,
) -> Result<Vec<String>, i32> {
    if locales_len == 0 {
        return Ok(Vec::new());
    }
    if locales.is_null() || locales_len > isize::MAX as usize / std::mem::size_of::<DateTimeSlice>()
    {
        return Err(2);
    }
    let items = unsafe { slice::from_raw_parts(locales, locales_len) };
    let mut out = Vec::with_capacity(locales_len);
    for item in items {
        out.push(unsafe { input(item.data, item.len)? }.to_owned());
    }
    Ok(out)
}

fn decode_text_width(code: u8) -> Result<Option<TextWidth>, i32> {
    match code {
        0 => Ok(None),
        1 => Ok(Some(TextWidth::Narrow)),
        2 => Ok(Some(TextWidth::Short)),
        3 => Ok(Some(TextWidth::Long)),
        _ => Err(1),
    }
}

fn decode_numeric_width(code: u8) -> Result<Option<NumericWidth>, i32> {
    match code {
        0 => Ok(None),
        1 => Ok(Some(NumericWidth::TwoDigit)),
        2 => Ok(Some(NumericWidth::Numeric)),
        _ => Err(1),
    }
}

fn decode_month_width(code: u8) -> Result<Option<Width>, i32> {
    match code {
        0 => Ok(None),
        1 => Ok(Some(Width::TwoDigit)),
        2 => Ok(Some(Width::Numeric)),
        3 => Ok(Some(Width::Narrow)),
        4 => Ok(Some(Width::Short)),
        5 => Ok(Some(Width::Long)),
        _ => Err(1),
    }
}

fn decode_zone_width(code: u8) -> Result<Option<ZoneWidth>, i32> {
    match code {
        0 => Ok(None),
        1 => Ok(Some(ZoneWidth::Long)),
        2 => Ok(Some(ZoneWidth::Short)),
        3 => Ok(Some(ZoneWidth::LongOffset)),
        4 => Ok(Some(ZoneWidth::ShortOffset)),
        5 => Ok(Some(ZoneWidth::LongGeneric)),
        6 => Ok(Some(ZoneWidth::ShortGeneric)),
        _ => Err(1),
    }
}

fn decode_style(code: u8) -> Result<Option<String>, i32> {
    match code {
        0 => Ok(None),
        1 => Ok(Some("full".to_owned())),
        2 => Ok(Some("long".to_owned())),
        3 => Ok(Some("medium".to_owned())),
        4 => Ok(Some("short".to_owned())),
        _ => Err(1),
    }
}

fn decode_date_locale(code: u8) -> Result<Option<DateLocaleMode>, i32> {
    match code {
        0 => Ok(None),
        1 => Ok(Some(DateLocaleMode::All)),
        2 => Ok(Some(DateLocaleMode::Date)),
        3 => Ok(Some(DateLocaleMode::Time)),
        _ => Err(1),
    }
}

fn part_kind_id(kind: PartKind) -> u8 {
    match kind {
        PartKind::Literal => 0,
        PartKind::Weekday => 1,
        PartKind::Era => 2,
        PartKind::Year => 3,
        PartKind::Month => 4,
        PartKind::Day => 5,
        PartKind::DayPeriod => 6,
        PartKind::Hour => 7,
        PartKind::Minute => 8,
        PartKind::Second => 9,
        PartKind::FractionalSecond => 10,
        PartKind::TimeZoneName => 11,
        PartKind::RelatedYear => 12,
        PartKind::YearName => 13,
        PartKind::Unknown => 14,
    }
}

fn part_source_id(source: Option<Source>) -> u8 {
    match source {
        None => 0,
        Some(Source::StartRange) => 1,
        Some(Source::Shared) => 2,
        Some(Source::EndRange) => 3,
    }
}

fn pack_parts(parts: &[Part]) -> Result<Vec<u8>, i32> {
    let count = u32::try_from(parts.len()).map_err(|_| 3)?;
    let mut cap = 4usize;
    for part in parts {
        cap = cap.saturating_add(6 + part.value.len());
    }
    let mut buf = Vec::with_capacity(cap);
    buf.extend_from_slice(&count.to_le_bytes());
    for part in parts {
        let len = u32::try_from(part.value.len()).map_err(|_| 3)?;
        buf.push(part_kind_id(part.kind));
        buf.push(part_source_id(part.source));
        buf.extend_from_slice(&len.to_le_bytes());
        buf.extend_from_slice(part.value.as_bytes());
    }
    Ok(buf)
}

/// Typed fast path for default construction when no options object or Temporal input is given.
/// # Safety
/// Registry live on entry; locales slice readable when `locales_len > 0`; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_create_default_typed(
    registry: *const DateTimeRegistry,
    locales: *const DateTimeSlice,
    locales_len: usize,
    already_canonical: u8,
    date_locale: u8,
    out: *mut *mut DateTimeHandle,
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
        let locales = unsafe { read_locales(locales, locales_len)? };
        let date_locale = decode_date_locale(date_locale)?;
        let construction = unsafe { (&*registry).0.begin() };
        let (resolution, locale) = construction
            .resolve_with_data_canonical(
                &locales,
                &ResolutionOptions::default(),
                already_canonical != 0,
            )
            .map_err(status)?;
        let zone = construction.time_zone(None).map_err(status)?;
        let snapshot =
            Snapshot::from_locale(locale, resolution, Components::default()).map_err(status)?;
        let configuration = snapshot
            .select_with_date_locale(&Options::default(), date_locale)
            .map_err(status)?;
        let value = construction.finish(configuration, zone);
        unsafe {
            out.write(Box::into_raw(Box::new(DateTimeHandle(Rc::new(value)))));
        }
        Ok(())
    })
}

/// Fused drain + default construction + record insertion returning both ticket and borrowed handle.
/// # Safety
/// Registry and records live on runtime thread; locales readable when `locales_len > 0`;
/// `out_ticket` and `out_handle` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_create_default_recorded(
    registry: *const DateTimeRegistry,
    records: *mut DateTimeRecords,
    locales: *const DateTimeSlice,
    locales_len: usize,
    already_canonical: u8,
    date_locale: u8,
    out_ticket: *mut *mut DateTimeTicket,
    out_handle: *mut *mut DateTimeHandle,
) -> i32 {
    if out_ticket.is_null() || out_handle.is_null() {
        return 2;
    }
    unsafe {
        out_ticket.write(ptr::null_mut());
        out_handle.write(ptr::null_mut());
    }
    if registry.is_null() || records.is_null() {
        return 2;
    }
    guarded(|| {
        let records = unsafe { &mut *records };
        records.0.drain();
        let locales = unsafe { read_locales(locales, locales_len)? };
        let date_locale = decode_date_locale(date_locale)?;
        let construction = unsafe { (&*registry).0.begin() };
        let (resolution, locale) = construction
            .resolve_with_data_canonical(
                &locales,
                &ResolutionOptions::default(),
                already_canonical != 0,
            )
            .map_err(status)?;
        let zone = construction.time_zone(None).map_err(status)?;
        let snapshot =
            Snapshot::from_locale(locale, resolution, Components::default()).map_err(status)?;
        let configuration = snapshot
            .select_with_date_locale(&Options::default(), date_locale)
            .map_err(status)?;
        let value = construction.finish(configuration, zone);
        let handle = Rc::new(DateTimeHandle(Rc::new(value)));
        let handle_ptr = Rc::as_ptr(&handle).cast_mut();
        let ticket = records.0.insert(HostRecord::Formatter(handle))?;
        unsafe {
            out_ticket.write(Box::into_raw(Box::new(DateTimeTicket(ticket))));
            out_handle.write(handle_ptr);
        }
        Ok(())
    })
}

/// Fused drain + resolve + zone + capture + create + record insertion in one FFI call.
/// # Safety
/// Registry and records live on runtime thread; locales/options/components/create_options readable;
/// `zone_data` readable when `has_zone != 0`; `out_ticket` and `out_handle` writable.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn formatjs_datetime_create_full_recorded(
    registry: *const DateTimeRegistry,
    records: *mut DateTimeRecords,
    locales: *const DateTimeSlice,
    locales_len: usize,
    resolve_options: *const DateTimeResolveOptions,
    zone_data: *const u8,
    zone_len: usize,
    has_zone: u8,
    components: *const DateTimeComponents,
    create_options: *const DateTimeCreateOptions,
    out_ticket: *mut *mut DateTimeTicket,
    out_handle: *mut *mut DateTimeHandle,
) -> i32 {
    if out_ticket.is_null() || out_handle.is_null() {
        return 2;
    }
    unsafe {
        out_ticket.write(ptr::null_mut());
        out_handle.write(ptr::null_mut());
    }
    if registry.is_null()
        || records.is_null()
        || resolve_options.is_null()
        || components.is_null()
        || create_options.is_null()
    {
        return 2;
    }
    guarded(|| {
        let records = unsafe { &mut *records };
        records.0.drain();
        let locales = unsafe { read_locales(locales, locales_len)? };
        let opts = unsafe { *resolve_options };
        let locale_matcher = match opts.locale_matcher {
            0 => Some("best fit".to_owned()),
            1 => Some("lookup".to_owned()),
            _ => return Err(1),
        };
        let hour12 = match opts.hour12 {
            0 => None,
            1 => Some(false),
            2 => Some(true),
            _ => return Err(1),
        };
        let hour_cycle = match opts.hour_cycle {
            0 => None,
            1 => Some("h11".to_owned()),
            2 => Some("h12".to_owned()),
            3 => Some("h23".to_owned()),
            4 => Some("h24".to_owned()),
            _ => return Err(1),
        };
        let res_opts = ResolutionOptions {
            locale_matcher,
            calendar: unsafe { optional_slice(opts.calendar)? },
            numbering_system: unsafe { optional_slice(opts.numbering_system)? },
            hour_cycle,
            hour12,
        };
        let construction = unsafe { (&*registry).0.begin() };
        let (resolution, locale) = construction
            .resolve_with_data_canonical(&locales, &res_opts, opts.already_canonical != 0)
            .map_err(status)?;
        let zone = if has_zone != 0 {
            let text = unsafe { input(zone_data, zone_len)? };
            construction.time_zone(Some(text)).map_err(status)?
        } else {
            construction.time_zone(None).map_err(status)?
        };
        let raw_comp = unsafe { *components };
        let fractional_second_digits = match raw_comp.fractional_second_digits {
            0 => None,
            value => Some(FractionalDigits::try_from(value).map_err(|_| 1)?),
        };
        let parsed = Components {
            month_standalone: None,
            weekday_standalone: None,
            weekday: decode_text_width(raw_comp.weekday)?,
            era: decode_text_width(raw_comp.era)?,
            year: decode_numeric_width(raw_comp.year)?,
            month: decode_month_width(raw_comp.month)?,
            day: decode_numeric_width(raw_comp.day)?,
            day_period: decode_text_width(raw_comp.day_period)?,
            hour: decode_numeric_width(raw_comp.hour)?,
            minute: decode_numeric_width(raw_comp.minute)?,
            second: decode_numeric_width(raw_comp.second)?,
            fractional_second_digits,
            time_zone_name: decode_zone_width(raw_comp.time_zone_name)?,
            hour12,
        };
        if let Err(error) = locale.calendar(&resolution.calendar) {
            return Err(status(error));
        }
        let snapshot = Snapshot::from_locale(locale, resolution, parsed).map_err(status)?;
        let raw_create = unsafe { *create_options };
        let format_matcher = match raw_create.format_matcher {
            0 => Some("best fit".to_owned()),
            1 => Some("basic".to_owned()),
            _ => return Err(1),
        };
        let late = Options {
            format_matcher,
            date_style: decode_style(raw_create.date_style)?,
            time_style: decode_style(raw_create.time_style)?,
        };
        let date_locale = decode_date_locale(raw_create.date_locale)?;
        let configuration = snapshot
            .select_with_date_locale(&late, date_locale)
            .map_err(status)?
            .with_zoned_locale(raw_create.zoned_locale != 0);
        let value = construction.finish(configuration, zone);
        let handle = Rc::new(DateTimeHandle(Rc::new(value)));
        let handle_ptr = Rc::as_ptr(&handle).cast_mut();
        let ticket = records.0.insert(HostRecord::Formatter(handle))?;
        unsafe {
            out_ticket.write(Box::into_raw(Box::new(DateTimeTicket(ticket))));
            out_handle.write(handle_ptr);
        }
        Ok(())
    })
}

/// Typed `begin + resolve` in one FFI call without JSON.
/// # Safety
/// Registry live; locales readable when `locales_len > 0`; options readable; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_begin_resolve_typed(
    registry: *const DateTimeRegistry,
    locales: *const DateTimeSlice,
    locales_len: usize,
    options: *const DateTimeResolveOptions,
    out: *mut *mut DateTimeConstruction,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if registry.is_null() || options.is_null() {
        return 2;
    }
    guarded(|| {
        let locales = unsafe { read_locales(locales, locales_len)? };
        let opts = unsafe { *options };
        let locale_matcher = match opts.locale_matcher {
            0 => Some("best fit".to_owned()),
            1 => Some("lookup".to_owned()),
            _ => return Err(1),
        };
        let hour12 = match opts.hour12 {
            0 => None,
            1 => Some(false),
            2 => Some(true),
            _ => return Err(1),
        };
        let hour_cycle = match opts.hour_cycle {
            0 => None,
            1 => Some("h11".to_owned()),
            2 => Some("h12".to_owned()),
            3 => Some("h23".to_owned()),
            4 => Some("h24".to_owned()),
            _ => return Err(1),
        };
        let resolve_options = ResolutionOptions {
            locale_matcher,
            calendar: unsafe { optional_slice(opts.calendar)? },
            numbering_system: unsafe { optional_slice(opts.numbering_system)? },
            hour_cycle,
            hour12,
        };
        let construction = unsafe { (&*registry).0.begin() };
        let (resolution, locale) = construction
            .resolve_with_data_canonical(&locales, &resolve_options, opts.already_canonical != 0)
            .map_err(status)?;
        unsafe {
            out.write(Box::into_raw(Box::new(DateTimeConstruction {
                construction: Some(construction),
                phase: Phase::Resolved {
                    resolution,
                    locale,
                    hour12,
                },
            })));
        }
        Ok(())
    })
}

/// Typed `zone` phase without JSON.
/// # Safety
/// Construction live and exclusive, already resolved; zone readable when `has_zone != 0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_zone_typed(
    handle: *mut DateTimeConstruction,
    zone: *const u8,
    zone_len: usize,
    has_zone: u8,
) -> i32 {
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let value = if has_zone != 0 {
            Some(unsafe { input(zone, zone_len)? })
        } else {
            None
        };
        let handle = unsafe { &mut *handle };
        if !matches!(handle.phase, Phase::Resolved { .. }) {
            return Err(2);
        }
        let resolved_zone = handle
            .construction
            .as_ref()
            .ok_or(2)?
            .time_zone(value)
            .map_err(status)?;
        let Phase::Resolved {
            resolution,
            locale,
            hour12,
        } = std::mem::replace(&mut handle.phase, Phase::Finished)
        else {
            return Err(2);
        };
        handle.phase = Phase::Zoned {
            resolution,
            locale,
            hour12,
            zone: resolved_zone,
        };
        Ok(())
    })
}

/// Typed `capture` phase without JSON.
/// # Safety
/// Construction live and exclusive, already zoned; components readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_capture_typed(
    handle: *mut DateTimeConstruction,
    components: *const DateTimeComponents,
) -> i32 {
    if handle.is_null() || components.is_null() {
        return 2;
    }
    guarded(|| {
        let raw = unsafe { *components };
        let fractional_second_digits = match raw.fractional_second_digits {
            0 => None,
            value => Some(FractionalDigits::try_from(value).map_err(|_| 1)?),
        };
        let mut parsed = Components {
            month_standalone: None,
            weekday_standalone: None,
            weekday: decode_text_width(raw.weekday)?,
            era: decode_text_width(raw.era)?,
            year: decode_numeric_width(raw.year)?,
            month: decode_month_width(raw.month)?,
            day: decode_numeric_width(raw.day)?,
            day_period: decode_text_width(raw.day_period)?,
            hour: decode_numeric_width(raw.hour)?,
            minute: decode_numeric_width(raw.minute)?,
            second: decode_numeric_width(raw.second)?,
            fractional_second_digits,
            time_zone_name: decode_zone_width(raw.time_zone_name)?,
            hour12: None,
        };
        let handle = unsafe { &mut *handle };
        let Phase::Zoned {
            locale, resolution, ..
        } = &handle.phase
        else {
            return Err(2);
        };
        if let Err(error) = locale.calendar(&resolution.calendar) {
            return Err(status(error));
        }
        let Phase::Zoned {
            resolution,
            locale,
            hour12,
            zone,
        } = std::mem::replace(&mut handle.phase, Phase::Finished)
        else {
            return Err(2);
        };
        parsed.hour12 = hour12;
        let snapshot = Snapshot::from_locale(locale, resolution, parsed).map_err(status)?;
        handle.phase = Phase::Captured { snapshot, zone };
        Ok(())
    })
}

/// Typed `create` phase without JSON.
/// # Safety
/// Construction live and exclusive, already captured; options readable; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_create_typed(
    handle: *mut DateTimeConstruction,
    options: *const DateTimeCreateOptions,
    out: *mut *mut DateTimeHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if handle.is_null() || options.is_null() {
        return 2;
    }
    guarded(|| {
        let raw = unsafe { *options };
        let format_matcher = match raw.format_matcher {
            0 => Some("best fit".to_owned()),
            1 => Some("basic".to_owned()),
            _ => return Err(1),
        };
        let late = Options {
            format_matcher,
            date_style: decode_style(raw.date_style)?,
            time_style: decode_style(raw.time_style)?,
        };
        let date_locale = decode_date_locale(raw.date_locale)?;
        let handle = unsafe { &mut *handle };
        if !matches!(handle.phase, Phase::Captured { .. }) {
            return Err(2);
        }
        let Phase::Captured { snapshot, zone } =
            std::mem::replace(&mut handle.phase, Phase::Finished)
        else {
            return Err(2);
        };
        let configuration = snapshot
            .select_with_date_locale(&late, date_locale)
            .map_err(status)?
            .with_zoned_locale(raw.zoned_locale != 0);
        let value = handle
            .construction
            .take()
            .ok_or(2)?
            .finish(configuration, zone);
        unsafe {
            out.write(Box::into_raw(Box::new(DateTimeHandle(Rc::new(value)))));
        }
        Ok(())
    })
}

/// Fast path for `formatToParts` on a numeric timestamp returning packed binary parts.
/// Wire format: `[u32 count][u8 kind_id, u8 source_id, u32 val_len, val_bytes]...`.
/// # Safety
/// Handle live on entry; out writable. Reentrant destruction is allowed.
/// Free successful bytes once. Foreign callback failures return status 5.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_format_to_parts_number(
    handle: *const DateTimeHandle,
    value: f64,
    out: *mut DateTimeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DateTimeBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let formatter = unsafe { (&*handle).0.clone() };
        let parts = formatter
            .format_to_parts(&crate::DateTimeValue::Number(value))
            .map_err(status)?;
        let bytes = pack_parts(&parts)?;
        unsafe {
            output(bytes, out);
        }
        Ok(())
    })
}

/// Fast path for `formatRange` on numeric timestamps returning raw UTF-8 bytes without JSON.
/// # Safety
/// Handle live on entry; out writable. Reentrant destruction is allowed.
/// Free successful bytes once. Foreign callback failures return status 5.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_format_range_numbers(
    handle: *const DateTimeHandle,
    first: f64,
    second: f64,
    out: *mut DateTimeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DateTimeBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let formatter = unsafe { (&*handle).0.clone() };
        format_with_scratch(out, |buf| {
            formatter.format_range_numbers_into(first, second, buf)
        })
    })
}

/// Fast path for `formatRangeToParts` on numeric timestamps returning packed binary parts.
/// Wire format: `[u32 count][u8 kind_id, u8 source_id, u32 val_len, val_bytes]...`.
/// # Safety
/// Handle live on entry; out writable. Reentrant destruction is allowed.
/// Free successful bytes once. Foreign callback failures return status 5.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_format_range_to_parts_numbers(
    handle: *const DateTimeHandle,
    first: f64,
    second: f64,
    out: *mut DateTimeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DateTimeBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| {
        let formatter = unsafe { (&*handle).0.clone() };
        let parts = formatter
            .format_range_to_parts(
                &crate::DateTimeValue::Number(first),
                &crate::DateTimeValue::Number(second),
            )
            .map_err(status)?;
        let bytes = pack_parts(&parts)?;
        unsafe {
            output(bytes, out);
        }
        Ok(())
    })
}
/// # Safety
/// Construction null or live and uniquely owned. Do not reuse after destruction.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_construction_destroy(handle: *mut DateTimeConstruction) {
    if !handle.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
            drop(Box::from_raw(handle));
        }));
    }
}
/// # Safety
/// Formatter null or live and uniquely owned. Do not reuse after destruction.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_destroy(handle: *mut DateTimeHandle) {
    if !handle.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
            drop(Box::from_raw(handle));
        }));
    }
}
/// # Safety
/// Registry null or live and uniquely owned. Do not reuse after destruction.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_registry_destroy(handle: *mut DateTimeRegistry) {
    if !handle.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
            drop(Box::from_raw(handle));
        }));
    }
}
/// # Safety
/// Bytes empty or allocated by this ABI and not previously freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_bytes_free(value: DateTimeBytes) {
    if !value.data.is_null() && value.len <= isize::MAX as usize {
        unsafe {
            drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
                value.data, value.len,
            )));
        }
    }
}

pub struct DateTimeRecords(crate::handles::Records<HostRecord>);
pub struct DateTimeTicket(crate::handles::Ticket);
enum HostRecord {
    Construction(Option<Box<DateTimeConstruction>>),
    // Calendar callbacks may reenter while a formatter is borrowed. Moving table
    // entries must not create an exclusive reference to its live allocation.
    Formatter(Rc<DateTimeHandle>),
}

/// # Safety
/// Out is writable. Create/use/destroy records on the runtime thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_records_create(out: *mut *mut DateTimeRecords) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    guarded(|| {
        unsafe {
            out.write(Box::into_raw(Box::new(DateTimeRecords(
                crate::handles::Records::new(),
            ))))
        };
        Ok(())
    })
}

unsafe fn retain_record(
    records: *mut DateTimeRecords,
    record: HostRecord,
    out: *mut *mut DateTimeTicket,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if records.is_null() {
        return 2;
    }
    guarded(|| {
        let records = unsafe { &mut *records };
        let ticket = records.0.insert(record)?;
        unsafe { out.write(Box::into_raw(Box::new(DateTimeTicket(ticket)))) };
        Ok(())
    })
}

/// # Safety
/// Records/out live on the runtime thread. Takes construction ownership on entry,
/// including rejected calls. Ticket destruction may run on another thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_records_construction(
    records: *mut DateTimeRecords,
    value: *mut DateTimeConstruction,
    out: *mut *mut DateTimeTicket,
) -> i32 {
    if value.is_null() {
        return 2;
    }
    unsafe {
        retain_record(
            records,
            HostRecord::Construction(Some(Box::from_raw(value))),
            out,
        )
    }
}

/// # Safety
/// Same ownership/thread contract as formatjs_datetime_records_construction.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_records_formatter(
    records: *mut DateTimeRecords,
    value: *mut DateTimeHandle,
    out: *mut *mut DateTimeTicket,
) -> i32 {
    if value.is_null() {
        return 2;
    }
    unsafe {
        retain_record(
            records,
            HostRecord::Formatter(Rc::new(*Box::from_raw(value))),
            out,
        )
    }
}

/// # Safety
/// Records/ticket live; out writable. Borrowed output lives until release/drain.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_records_get_construction(
    records: *mut DateTimeRecords,
    ticket: *const DateTimeTicket,
    out: *mut *mut DateTimeConstruction,
) -> i32 {
    if records.is_null() || ticket.is_null() || out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    guarded(|| {
        let records = unsafe { &mut *records };
        let HostRecord::Construction(value) = records.0.get(unsafe { &(*ticket).0 })? else {
            return Err(2);
        };
        unsafe {
            out.write(
                value
                    .as_deref_mut()
                    .map_or(ptr::null_mut(), |value| value as *mut _),
            )
        };
        Ok(())
    })
}

/// # Safety
/// Same borrowing/thread contract as formatjs_datetime_records_get_construction.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_records_get_formatter(
    records: *mut DateTimeRecords,
    ticket: *const DateTimeTicket,
    out: *mut *mut DateTimeHandle,
) -> i32 {
    if records.is_null() || ticket.is_null() || out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    guarded(|| {
        let records = unsafe { &mut *records };
        let HostRecord::Formatter(value) = records.0.get(unsafe { &(*ticket).0 })? else {
            return Err(2);
        };
        unsafe { out.write(Rc::as_ptr(value).cast_mut()) };
        Ok(())
    })
}

/// # Safety
/// Records/ticket live on the runtime thread. Repeated release is accepted.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_records_release_construction(
    records: *mut DateTimeRecords,
    ticket: *const DateTimeTicket,
) -> i32 {
    if records.is_null() || ticket.is_null() {
        return 2;
    }
    guarded(|| {
        let records = unsafe { &mut *records };
        let HostRecord::Construction(value) = records.0.get(unsafe { &(*ticket).0 })? else {
            return Err(2);
        };
        *value = None;
        Ok(())
    })
}

/// # Safety
/// Ticket is owned and destroyed exactly once. May run on a GC thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_ticket_destroy(ticket: *mut DateTimeTicket) {
    if !ticket.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(ticket)) }));
    }
}

/// # Safety
/// Records is owned and destroyed once on its creating runtime thread.
/// Outstanding tickets remain safe to destroy after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_records_destroy(records: *mut DateTimeRecords) {
    if !records.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(records)) }));
    }
}

/// # Safety
/// Records live on their creating runtime thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_records_drain(records: *mut DateTimeRecords) -> i32 {
    if records.is_null() {
        return 2;
    }
    guarded(|| {
        unsafe { (&mut *records).0.drain() };
        Ok(())
    })
}

fn encode_text_width(value: Option<TextWidth>) -> u8 {
    match value {
        None => 0,
        Some(TextWidth::Narrow) => 1,
        Some(TextWidth::Short) => 2,
        Some(TextWidth::Long) => 3,
    }
}

fn encode_numeric_width(value: Option<NumericWidth>) -> u8 {
    match value {
        None => 0,
        Some(NumericWidth::TwoDigit) => 1,
        Some(NumericWidth::Numeric) => 2,
    }
}

fn encode_month_width(value: Option<Width>) -> u8 {
    match value {
        None => 0,
        Some(Width::TwoDigit) => 1,
        Some(Width::Numeric) => 2,
        Some(Width::Narrow) => 3,
        Some(Width::Short) => 4,
        Some(Width::Long) => 5,
    }
}

fn encode_zone_width(value: Option<ZoneWidth>) -> u8 {
    match value {
        None => 0,
        Some(ZoneWidth::Long) => 1,
        Some(ZoneWidth::Short) => 2,
        Some(ZoneWidth::LongOffset) => 3,
        Some(ZoneWidth::ShortOffset) => 4,
        Some(ZoneWidth::LongGeneric) => 5,
        Some(ZoneWidth::ShortGeneric) => 6,
    }
}

fn encode_style(value: Option<Style>) -> u8 {
    match value {
        None => 0,
        Some(Style::Full) => 1,
        Some(Style::Long) => 2,
        Some(Style::Medium) => 3,
        Some(Style::Short) => 4,
    }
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

/// Zero-allocation typed `resolvedOptions()` borrowing strings from the live formatter.
/// # Safety
/// Handle live on its creating thread; out writable. Borrowed slices live while handle lives.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_resolved_typed(
    handle: *const DateTimeHandle,
    out: *mut DateTimeResolved,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return 2;
    }
    guarded(|| {
        let resolved = unsafe { (&*handle).0.resolved_options_ref() };
        let hour_cycle = match resolved.hour_cycle {
            None => 0,
            Some(HourCycle::H11) => 1,
            Some(HourCycle::H12) => 2,
            Some(HourCycle::H23) => 3,
            Some(HourCycle::H24) => 4,
        };
        let hour12 = match resolved.hour12 {
            None => 0,
            Some(false) => 1,
            Some(true) => 2,
        };
        let c = resolved.components;
        unsafe {
            out.write(DateTimeResolved {
                locale: DateTimeSlice::from_str(resolved.locale),
                calendar: DateTimeSlice::from_str(resolved.calendar),
                numbering_system: DateTimeSlice::from_str(resolved.numbering_system),
                time_zone: DateTimeSlice::from_str(resolved.time_zone),
                hour_cycle,
                hour12,
                components: DateTimeComponents {
                    weekday: encode_text_width(c.weekday),
                    era: encode_text_width(c.era),
                    year: encode_numeric_width(c.year),
                    month: encode_month_width(c.month),
                    day: encode_numeric_width(c.day),
                    day_period: encode_text_width(c.day_period),
                    hour: encode_numeric_width(c.hour),
                    minute: encode_numeric_width(c.minute),
                    second: encode_numeric_width(c.second),
                    fractional_second_digits: c.fractional_second_digits.map_or(0, u8::from),
                    time_zone_name: encode_zone_width(c.time_zone_name),
                },
                date_style: encode_style(resolved.date_style),
                time_style: encode_style(resolved.time_style),
            });
        }
        Ok(())
    })
}

/// Typed `supportedLocalesOf` returning packed UTF-8 strings without JSON.
/// # Safety
/// Registry live on its creating thread; locales readable for locales_len slices; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_datetime_supported_typed(
    registry: *const DateTimeRegistry,
    locales: *const DateTimeSlice,
    locales_len: usize,
    lookup: bool,
    out: *mut DateTimeBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(DateTimeBytes::EMPTY);
    }
    if registry.is_null() {
        return 2;
    }
    guarded(|| {
        let requested = unsafe { read_locales(locales, locales_len)? };
        let runtime = unsafe { &(*registry).0 };
        let matcher = if lookup {
            Some("lookup")
        } else {
            Some("best fit")
        };
        let supported = runtime
            .supported_locales(&requested, matcher)
            .map_err(status)?;
        unsafe {
            output(encode_strings(&supported), out);
        }
        Ok(())
    })
}
