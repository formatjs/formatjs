//! Owned Locale records for Hermes. Only coerced strings/JSON cross this ABI;
//! JS coercion, brands and option access order stay in the binding.

use std::borrow::Cow;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::{ptr, slice, str};

use serde::Deserialize;

use crate::{BorrowedLocaleOptions, Locale, validate_option};

pub struct LocaleHandle(Locale);

#[repr(C)]
pub struct LocaleBytes {
    pub data: *mut u8,
    pub len: usize,
}

impl LocaleBytes {
    const EMPTY: Self = Self {
        data: ptr::null_mut(),
        len: 0,
    };
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RawOptions<'a> {
    #[serde(borrow)]
    language: Option<Cow<'a, str>>,
    #[serde(borrow)]
    script: Option<Cow<'a, str>>,
    #[serde(borrow)]
    region: Option<Cow<'a, str>>,
    #[serde(borrow)]
    variants: Option<Cow<'a, str>>,
    #[serde(borrow)]
    calendar: Option<Cow<'a, str>>,
    #[serde(borrow)]
    collation: Option<Cow<'a, str>>,
    #[serde(borrow)]
    first_day_of_week: Option<Cow<'a, str>>,
    #[serde(borrow)]
    hour_cycle: Option<Cow<'a, str>>,
    #[serde(borrow)]
    case_first: Option<Cow<'a, str>>,
    numeric: Option<bool>,
    #[serde(borrow)]
    numbering_system: Option<Cow<'a, str>>,
}

#[derive(Deserialize)]
#[serde(tag = "method", rename_all = "camelCase")]
enum Query {
    Properties,
    Maximize,
    Minimize,
    Calendars {
        available: Option<Vec<String>>,
    },
    HourCycles,
    NumberingSystems {
        #[serde(rename = "defaultNumberingSystem")]
        default_numbering_system: Option<String>,
    },
    Collations {
        #[serde(rename = "globalCollations")]
        global_collations: Vec<String>,
        matched: bool,
        accepted: Vec<String>,
    },
    TimeZones,
    TextInfo,
    WeekInfo,
}

unsafe fn input<'a>(data: *const u8, len: usize) -> Result<&'a str, ()> {
    if len > isize::MAX as usize {
        return Err(());
    }
    if data.is_null() {
        return if len == 0 { Ok("") } else { Err(()) };
    }
    str::from_utf8(unsafe { slice::from_raw_parts(data, len) }).map_err(|_| ())
}

fn push_json_ascii_str(out: &mut Vec<u8>, value: &str) {
    out.push(b'"');
    out.extend_from_slice(value.as_bytes());
    out.push(b'"');
}

fn push_json_opt_ascii_str(out: &mut Vec<u8>, value: Option<&str>) {
    match value {
        Some(v) => push_json_ascii_str(out, v),
        None => out.extend_from_slice(b"null"),
    }
}

fn properties_json(locale: &Locale) -> Vec<u8> {
    let mut out = Vec::with_capacity(224 + locale.as_str().len() * 2);
    out.extend_from_slice(br#"{"locale":"#);
    push_json_ascii_str(&mut out, locale.as_str());
    out.extend_from_slice(br#","baseName":"#);
    push_json_ascii_str(&mut out, locale.base_name_str());
    out.extend_from_slice(br#","language":"#);
    push_json_ascii_str(&mut out, locale.language());
    out.extend_from_slice(br#","script":"#);
    push_json_opt_ascii_str(&mut out, locale.script());
    out.extend_from_slice(br#","region":"#);
    push_json_opt_ascii_str(&mut out, locale.region());
    out.extend_from_slice(br#","variants":"#);
    push_json_opt_ascii_str(&mut out, locale.variants_str());
    out.extend_from_slice(br#","calendar":"#);
    push_json_opt_ascii_str(&mut out, locale.keyword("ca"));
    out.extend_from_slice(br#","collation":"#);
    push_json_opt_ascii_str(&mut out, locale.keyword("co"));
    out.extend_from_slice(br#","hourCycle":"#);
    push_json_opt_ascii_str(&mut out, locale.keyword("hc"));
    out.extend_from_slice(br#","caseFirst":"#);
    push_json_opt_ascii_str(&mut out, locale.keyword("kf"));
    out.extend_from_slice(if locale.numeric() {
        br#","numeric":true,"numberingSystem":"#
    } else {
        br#","numeric":false,"numberingSystem":"#
    });
    push_json_opt_ascii_str(&mut out, locale.keyword("nu"));
    out.extend_from_slice(br#","firstDayOfWeek":"#);
    push_json_opt_ascii_str(&mut out, locale.keyword("fw"));
    out.push(b'}');
    out
}

fn transform_json(locale: &Locale, minimize: bool) -> Vec<u8> {
    let lsr = if minimize {
        Locale::minimized_lsr(locale.lsr)
    } else {
        Locale::maximized_lsr(locale.lsr)
    };
    let mut out = Vec::with_capacity(locale.as_str().len() + 12);
    out.push(b'"');
    locale.write_with_lsr(lsr, &mut out);
    out.push(b'"');
    out
}

fn hour_cycles_json(locale: &Locale) -> Vec<u8> {
    match locale.hour_cycles_slice() {
        Ok(value) => {
            let mut out = Vec::with_capacity(value.len() + 4);
            out.push(b'[');
            push_json_ascii_str(&mut out, value);
            out.push(b']');
            out
        }
        Err(values) => {
            let mut out = Vec::with_capacity(values.len() * 6 + 2);
            out.push(b'[');
            for (i, &value) in values.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                push_json_ascii_str(&mut out, value);
            }
            out.push(b']');
            out
        }
    }
}

fn time_zones_json(locale: &Locale) -> Vec<u8> {
    let Some(raw) = locale.time_zones_raw() else {
        return b"null".to_vec();
    };
    if raw.is_empty() {
        return b"[]".to_vec();
    }
    let write_slice = |slice: &[&str]| {
        let cap: usize = slice.iter().map(|s| s.len() + 3).sum::<usize>() + 2;
        let mut out = Vec::with_capacity(cap);
        out.push(b'[');
        for (i, &value) in slice.iter().enumerate() {
            if i > 0 {
                out.push(b',');
            }
            push_json_ascii_str(&mut out, value);
        }
        out.push(b']');
        out
    };
    if raw.windows(2).all(|w| w[0] < w[1]) {
        write_slice(raw)
    } else {
        let mut sorted: Vec<&str> = raw.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        write_slice(&sorted)
    }
}

fn text_info_json(locale: &Locale) -> Vec<u8> {
    match locale.text_direction() {
        Some("ltr") => br#"{"direction":"ltr"}"#.to_vec(),
        Some("rtl") => br#"{"direction":"rtl"}"#.to_vec(),
        Some(dir) => {
            let mut out = Vec::with_capacity(16 + dir.len());
            out.extend_from_slice(br#"{"direction":"#);
            push_json_ascii_str(&mut out, dir);
            out.push(b'}');
            out
        }
        None => b"{}".to_vec(),
    }
}

fn week_info_json(locale: &Locale) -> Vec<u8> {
    let (first_day, weekend) = locale.week_info_raw();
    let mut out = Vec::with_capacity(32);
    out.extend_from_slice(br#"{"firstDay":"#);
    out.push(b'0' + first_day);
    out.extend_from_slice(br#","weekend":["#);
    for (i, &day) in weekend.iter().enumerate() {
        if i > 0 {
            out.push(b',');
        }
        out.push(b'0' + day);
    }
    out.extend_from_slice(b"]}");
    out
}

/// Returns 0 on success, 1 for invalid locale/options, 2 for invalid ABI input,
/// 3 on panic. `options` is a JSON object of already-coerced LocaleOptions.
///
/// # Safety
/// Inputs point to readable UTF-8 bytes for their lengths; `out` is writable.
/// Successful handle belongs to caller; destroy exactly once after last query.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_locale_create(
    tag: *const u8,
    tag_len: usize,
    options: *const u8,
    options_len: usize,
    out: *mut *mut LocaleHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    catch_unwind(AssertUnwindSafe(|| {
        let (Ok(tag), Ok(options)) = (unsafe { input(tag, tag_len) }, unsafe {
            input(options, options_len)
        }) else {
            return 2;
        };
        let locale = if options == "{}" {
            Locale::from_tag(tag)
        } else {
            let Ok(raw) = serde_json::from_str::<RawOptions<'_>>(options) else {
                return 2;
            };
            let borrowed = BorrowedLocaleOptions {
                language: raw.language.as_deref(),
                script: raw.script.as_deref(),
                region: raw.region.as_deref(),
                variants: raw.variants.as_deref(),
                calendar: raw.calendar.as_deref(),
                collation: raw.collation.as_deref(),
                first_day_of_week: raw.first_day_of_week.as_deref(),
                hour_cycle: raw.hour_cycle.as_deref(),
                case_first: raw.case_first.as_deref(),
                numeric: raw.numeric,
                numbering_system: raw.numbering_system.as_deref(),
            };
            Locale::from_tag_and_options(tag, &borrowed)
        };
        let Ok(locale) = locale else {
            return 1;
        };
        unsafe {
            out.write(Box::into_raw(Box::new(LocaleHandle(locale))));
        }
        0
    }))
    .unwrap_or(3)
}

/// Transform an existing record without re-entering the JS constructor.
///
/// # Safety
/// `handle` is live and `out` is writable. Destroy a successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_locale_transform(
    handle: *const LocaleHandle,
    kind: u32,
    out: *mut *mut LocaleHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe { out.write(ptr::null_mut()) };
    if handle.is_null() || kind > 1 {
        return 2;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let locale = &unsafe { &*handle }.0;
        let transformed = if kind == 0 {
            locale.maximize()
        } else {
            locale.minimize()
        };
        unsafe { out.write(Box::into_raw(Box::new(LocaleHandle(transformed)))) };
        0
    }))
    .unwrap_or(3)
}

/// Validate each coerced string option before JS reads the next property.
/// Uses the same status codes as `formatjs_locale_create`.
///
/// # Safety
/// Both inputs point to readable bytes for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_locale_validate(
    name: *const u8,
    name_len: usize,
    value: *const u8,
    value_len: usize,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        let (Ok(name), Ok(value)) = (unsafe { input(name, name_len) }, unsafe {
            input(value, value_len)
        }) else {
            return 2;
        };
        if validate_option(name, value).is_ok() {
            0
        } else {
            1
        }
    }))
    .unwrap_or(3)
}

/// Query an immutable record; each result owns fresh JSON bytes. Formatter
/// observations belong to this call, so later locale-data loading is visible.
/// Absent scalar properties encode null; JS exposes them as undefined.
///
/// # Safety
/// `handle` is live; `query` points to readable bytes; `out` is writable.
/// Keep handle alive throughout this call. Free successful output exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_locale_query(
    handle: *const LocaleHandle,
    query: *const u8,
    query_len: usize,
    out: *mut LocaleBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(LocaleBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(query) = (unsafe { input(query, query_len) }) else {
            return 2;
        };
        let locale = &unsafe { &*handle }.0;
        let bytes = match query {
            r#"{"method":"properties"}"# => Ok(properties_json(locale)),
            r#"{"method":"maximize"}"# => Ok(transform_json(locale, false)),
            r#"{"method":"minimize"}"# => Ok(transform_json(locale, true)),
            r#"{"method":"hourCycles"}"# => Ok(hour_cycles_json(locale)),
            r#"{"method":"timeZones"}"# => Ok(time_zones_json(locale)),
            r#"{"method":"textInfo"}"# => Ok(text_info_json(locale)),
            r#"{"method":"weekInfo"}"# => Ok(week_info_json(locale)),
            r#"{"method":"calendars","available":null}"# => {
                serde_json::to_vec(&locale.calendars_with_support(None))
            }
            _ => {
                let Ok(parsed) = serde_json::from_str::<Query>(query) else {
                    return 2;
                };
                match parsed {
                    Query::Properties => Ok(properties_json(locale)),
                    Query::Maximize => Ok(transform_json(locale, false)),
                    Query::Minimize => Ok(transform_json(locale, true)),
                    Query::Calendars { available } => {
                        serde_json::to_vec(&locale.calendars_with_support(available.as_deref()))
                    }
                    Query::HourCycles => Ok(hour_cycles_json(locale)),
                    Query::NumberingSystems {
                        default_numbering_system,
                    } => serde_json::to_vec(
                        &locale.numbering_systems(default_numbering_system.as_deref()),
                    ),
                    Query::Collations {
                        global_collations,
                        matched,
                        accepted,
                    } => serde_json::to_vec(&locale.collations(
                        &global_collations,
                        matched,
                        |value| accepted.iter().any(|candidate| candidate == value),
                    )),
                    Query::TimeZones => Ok(time_zones_json(locale)),
                    Query::TextInfo => Ok(text_info_json(locale)),
                    Query::WeekInfo => Ok(week_info_json(locale)),
                }
            }
        };
        let Ok(bytes) = bytes else {
            return 3;
        };
        let mut bytes = bytes.into_boxed_slice();
        unsafe {
            out.write(LocaleBytes {
                data: bytes.as_mut_ptr(),
                len: bytes.len(),
            });
        }
        std::mem::forget(bytes);
        0
    }))
    .unwrap_or(3)
}

/// # Safety
/// `handle` is null or an unfreed successful create result, with no live queries.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_locale_destroy(handle: *mut LocaleHandle) {
    if !handle.is_null() {
        unsafe {
            drop(Box::from_raw(handle));
        }
    }
}

/// # Safety
/// `bytes` is an unfreed successful query result or {null, 0}. Preserve its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_locale_bytes_free(bytes: LocaleBytes) {
    if !bytes.data.is_null() {
        unsafe {
            drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
                bytes.data, bytes.len,
            )));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocaleSlice {
    pub data: *const u8,
    pub len: usize,
}

#[repr(C)]
pub struct LocaleOptionsC {
    pub language: LocaleSlice,
    pub script: LocaleSlice,
    pub region: LocaleSlice,
    pub variants: LocaleSlice,
    pub calendar: LocaleSlice,
    pub collation: LocaleSlice,
    pub first_day_of_week: LocaleSlice,
    pub hour_cycle: LocaleSlice,
    pub case_first: LocaleSlice,
    pub numbering_system: LocaleSlice,
    /// 0 = unspecified, 1 = false, 2 = true.
    pub numeric: u8,
}

#[repr(C)]
pub struct LocaleWeekInfo {
    pub first_day: u8,
    pub weekend_len: u8,
    pub weekend: [u8; 7],
}

unsafe fn opt_slice<'a>(slice_in: LocaleSlice) -> Result<Option<&'a str>, ()> {
    if slice_in.data.is_null() {
        return if slice_in.len == 0 { Ok(None) } else { Err(()) };
    }
    Ok(Some(unsafe { input(slice_in.data, slice_in.len)? }))
}

fn push_opt_str(buf: &mut Vec<u8>, value: Option<&str>) {
    match value {
        None => buf.extend_from_slice(&u32::MAX.to_le_bytes()),
        Some(text) => {
            buf.extend_from_slice(&(text.len() as u32).to_le_bytes());
            buf.extend_from_slice(text.as_bytes());
        }
    }
}

/// Construct a Locale directly from typed C ABI options (null options means tag-only).
/// Status: 0 success, 1 invalid tag/options, 2 invalid ABI input, 3 panic.
/// # Safety
/// `tag` readable for `tag_len`; `options` null or readable; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_locale_create_typed(
    tag: *const u8,
    tag_len: usize,
    options: *const LocaleOptionsC,
    out: *mut *mut LocaleHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(tag) = (unsafe { input(tag, tag_len) }) else {
            return 2;
        };
        let locale = if options.is_null() {
            Locale::from_tag(tag)
        } else {
            let raw = unsafe { &*options };
            let numeric = match raw.numeric {
                0 => None,
                1 => Some(false),
                2 => Some(true),
                _ => return 2,
            };
            let (
                Ok(language),
                Ok(script),
                Ok(region),
                Ok(variants),
                Ok(calendar),
                Ok(collation),
                Ok(first_day_of_week),
                Ok(hour_cycle),
                Ok(case_first),
                Ok(numbering_system),
            ) = (
                unsafe { opt_slice(raw.language) },
                unsafe { opt_slice(raw.script) },
                unsafe { opt_slice(raw.region) },
                unsafe { opt_slice(raw.variants) },
                unsafe { opt_slice(raw.calendar) },
                unsafe { opt_slice(raw.collation) },
                unsafe { opt_slice(raw.first_day_of_week) },
                unsafe { opt_slice(raw.hour_cycle) },
                unsafe { opt_slice(raw.case_first) },
                unsafe { opt_slice(raw.numbering_system) },
            )
            else {
                return 2;
            };
            let opts = BorrowedLocaleOptions {
                language,
                script,
                region,
                variants,
                calendar,
                collation,
                first_day_of_week,
                hour_cycle,
                case_first,
                numeric,
                numbering_system,
            };
            Locale::from_tag_and_options(tag, &opts)
        };
        let Ok(locale) = locale else {
            return 1;
        };
        unsafe {
            out.write(Box::into_raw(Box::new(LocaleHandle(locale))));
        }
        0
    }))
    .unwrap_or(3)
}

/// Pack the 13 scalar Locale properties into a compact binary buffer without JSON.
/// Format: 1 byte numeric (0/1), followed by 12 length-prefixed UTF-8 strings (u32::MAX = null):
/// locale, baseName, language, script, region, variants, calendar, collation,
/// hourCycle, caseFirst, numberingSystem, firstDayOfWeek.
/// # Safety
/// `handle` live; `out` writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_locale_properties_packed(
    handle: *const LocaleHandle,
    out: *mut LocaleBytes,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(LocaleBytes::EMPTY);
    }
    if handle.is_null() {
        return 2;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let locale = &unsafe { &*handle }.0;
        let mut buf = Vec::with_capacity(128 + locale.as_str().len() * 2);
        buf.push(u8::from(locale.numeric()));
        push_opt_str(&mut buf, Some(locale.as_str()));
        push_opt_str(&mut buf, Some(locale.base_name_str()));
        push_opt_str(&mut buf, Some(locale.language()));
        push_opt_str(&mut buf, locale.script());
        push_opt_str(&mut buf, locale.region());
        push_opt_str(&mut buf, locale.variants_str());
        push_opt_str(&mut buf, locale.keyword("ca"));
        push_opt_str(&mut buf, locale.keyword("co"));
        push_opt_str(&mut buf, locale.keyword("hc"));
        push_opt_str(&mut buf, locale.keyword("kf"));
        push_opt_str(&mut buf, locale.keyword("nu"));
        push_opt_str(&mut buf, locale.keyword("fw"));
        let mut bytes = buf.into_boxed_slice();
        unsafe {
            out.write(LocaleBytes {
                data: bytes.as_mut_ptr(),
                len: bytes.len(),
            });
        }
        std::mem::forget(bytes);
        0
    }))
    .unwrap_or(3)
}

/// Return Locale text direction without JSON allocation.
/// Output: 0 = undefined, 1 = "ltr", 2 = "rtl".
/// # Safety
/// `handle` live; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_locale_text_info_typed(
    handle: *const LocaleHandle,
    out: *mut u8,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return 2;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let locale = &unsafe { &*handle }.0;
        let code = match locale.text_direction() {
            Some("ltr") => 1,
            Some("rtl") => 2,
            _ => 0,
        };
        unsafe {
            out.write(code);
        }
        0
    }))
    .unwrap_or(3)
}

/// Return Locale week info directly into a stack struct without JSON allocation.
/// # Safety
/// `handle` live; `out` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_locale_week_info_typed(
    handle: *const LocaleHandle,
    out: *mut LocaleWeekInfo,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return 2;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let locale = &unsafe { &*handle }.0;
        let (first_day, weekend_slice) = locale.week_info_raw();
        let mut weekend = [0u8; 7];
        let len = weekend_slice.len().min(7);
        weekend[..len].copy_from_slice(&weekend_slice[..len]);
        unsafe {
            out.write(LocaleWeekInfo {
                first_day,
                weekend_len: len as u8,
                weekend,
            });
        }
        0
    }))
    .unwrap_or(3)
}
