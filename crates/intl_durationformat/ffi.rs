//! Owned, synchronized native dependency contexts. Hosts supply coerced values.
use crate::{
    Configuration, Display, Duration, DurationFormat, Error, LocaleResolution, Options, Part,
    PreparedUnit, RenderError, Renderer, ResolutionOptions, Style, Unit, UnitOptions, UnitResolver,
    UnitStyle, available_locales, supported_locales,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice, str,
    sync::{Arc, Mutex},
};

type Context = Arc<Mutex<Renderer>>;
pub struct DurationRegistry(Context);
pub struct DurationHandle {
    context: Context,
    formatter: DurationFormat,
}
pub struct DurationConstruction {
    context: Context,
    resolution: LocaleResolution,
    phase: Phase,
}
enum Phase {
    Style,
    Units(Units),
    Finished,
}
struct Units {
    style: Style,
    resolver: UnitResolver,
    values: [UnitOptions; 10],
    next: usize,
    prepared: Option<PreparedUnit>,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DurationBytes {
    pub data: *mut u8,
    pub len: usize,
}
impl DurationBytes {
    const EMPTY: Self = Self {
        data: ptr::null_mut(),
        len: 0,
    };
}
#[repr(C)]
pub struct DurationValue {
    pub values: [f64; 10],
    pub defined: u16,
}
fn guarded(call: impl FnOnce() -> Result<(), i32>) -> i32 {
    catch_unwind(AssertUnwindSafe(call))
        .map(|result| result.err().unwrap_or(0))
        .unwrap_or(3)
}
fn error(error: Error) -> i32 {
    if error == Error::EmptyDuration { 4 } else { 1 }
}
fn render_error(error: RenderError) -> i32 {
    use formatjs_intl_listformat::Error as List;
    use formatjs_intl_numberformat::Error as Number;
    match error {
        RenderError::Number(Number::MissingLocale)
        | RenderError::List(List::MissingLocale)
        | RenderError::InvalidParts => 5,
        RenderError::Number(Number::Type(_)) => 4,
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
unsafe fn request<T: DeserializeOwned>(data: *const u8, len: usize) -> Result<T, i32> {
    serde_json::from_str(unsafe { input(data, len)? }).map_err(|_| 2)
}
unsafe fn choice<T: DeserializeOwned>(data: *const u8, len: usize) -> Result<Option<T>, i32> {
    let value: Option<String> = unsafe { request(data, len)? };
    value
        .map(|value| serde_json::from_value(serde_json::Value::String(value)).map_err(|_| 1))
        .transpose()
}
unsafe fn output(value: &impl Serialize, out: *mut DurationBytes) -> Result<(), i32> {
    let value = serde_json::to_vec(value).map_err(|_| 3)?.into_boxed_slice();
    let len = value.len();
    unsafe {
        out.write(DurationBytes {
            data: Box::into_raw(value).cast::<u8>(),
            len,
        });
    }
    Ok(())
}
unsafe fn bytes_out(out: *mut DurationBytes) -> Result<(), i32> {
    if out.is_null() {
        return Err(2);
    }
    unsafe {
        out.write(DurationBytes::EMPTY);
    }
    Ok(())
}
#[derive(Deserialize)]
struct ResolveRequest {
    locales: Vec<String>,
    #[serde(default)]
    options: ResolutionOptions,
}

/// # Safety
/// Out writable; destroy successful handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_registry_create(out: *mut *mut DurationRegistry) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    guarded(|| {
        unsafe {
            out.write(Box::into_raw(Box::new(DurationRegistry(Arc::new(
                Mutex::new(Renderer::initial()),
            )))));
        }
        Ok(())
    })
}
/// Kind 0 NumberFormat pack, 1 ListFormat pack. Cache snapshots survive replacement.
/// # Safety
/// Registry live; input readable for len bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_registry_load(
    registry: *const DurationRegistry,
    kind: u32,
    data: *const u8,
    len: usize,
) -> i32 {
    if registry.is_null() {
        return 2;
    }
    guarded(|| unsafe {
        let data = input(data, len)?;
        let mut context = (*registry).0.lock().map_err(|_| 3)?;
        match kind {
            0 => context.add_number_data(data),
            1 => context.add_list_data(data),
            _ => return Err(2),
        }
        .map_err(render_error)
    })
}
/// # Safety
/// Registry live; JSON {locale,data} readable for len bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_registry_units(
    registry: *const DurationRegistry,
    data: *const u8,
    len: usize,
) -> i32 {
    if registry.is_null() {
        return 2;
    }
    #[derive(Deserialize)]
    struct Request {
        locale: String,
        data: serde_json::Value,
    }
    guarded(|| unsafe {
        let request: Request = request(data, len)?;
        (*registry)
            .0
            .lock()
            .map_err(|_| 3)?
            .add_number_unit_data(&request.locale, &request.data.to_string())
            .map_err(render_error)
    })
}
/// # Safety
/// Out writable; free successful byte result once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_info(out: *mut DurationBytes) -> i32 {
    if unsafe { bytes_out(out) }.is_err() {
        return 2;
    }
    #[derive(Serialize)]
    struct Info {
        available: &'static [String],
        default: &'static str,
    }
    guarded(|| unsafe {
        output(
            &Info {
                available: available_locales().map_err(error)?,
                default: "en",
            },
            out,
        )
    })
}
/// # Safety
/// JSON {locales,options} readable; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_supported(
    data: *const u8,
    len: usize,
    out: *mut DurationBytes,
) -> i32 {
    if unsafe { bytes_out(out) }.is_err() {
        return 2;
    }
    guarded(|| unsafe {
        let request: ResolveRequest = request(data, len)?;
        output(
            &supported_locales(&request.locales, &request.options).map_err(error)?,
            out,
        )
    })
}
/// Resolve locale/nu before the host reads style and unit getters.
/// # Safety
/// Registry live, JSON {locales,options} readable, out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_begin(
    registry: *const DurationRegistry,
    data: *const u8,
    len: usize,
    out: *mut *mut DurationConstruction,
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
    guarded(|| unsafe {
        let request: ResolveRequest = request(data, len)?;
        let context = (*registry).0.clone();
        let resolution = context
            .lock()
            .map_err(|_| 3)?
            .resolve_locale(&request.locales, &request.options)
            .map_err(error)?;
        out.write(Box::into_raw(Box::new(DurationConstruction {
            context,
            resolution,
            phase: Phase::Style,
        })));
        Ok(())
    })
}
/// # Safety
/// Construction exclusively borrowed; JSON string or null readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_style(
    construction: *mut DurationConstruction,
    data: *const u8,
    len: usize,
) -> i32 {
    if construction.is_null() {
        return 2;
    }
    guarded(|| unsafe {
        let construction = &mut *construction;
        if !matches!(construction.phase, Phase::Style) {
            return Err(2);
        }
        let style = choice::<Style>(data, len)?.unwrap_or_default();
        construction.phase = Phase::Units(Units {
            style,
            resolver: UnitResolver::new(style),
            values: [UnitOptions {
                style: UnitStyle::Short,
                display: Display::Auto,
            }; 10],
            next: 0,
            prepared: None,
        });
        Ok(())
    })
}
/// Validate style before the corresponding display getter. Units use canonical order.
/// # Safety
/// Construction exclusively borrowed; JSON string or null readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_unit_style(
    construction: *mut DurationConstruction,
    index: u32,
    data: *const u8,
    len: usize,
) -> i32 {
    if construction.is_null() {
        return 2;
    }
    guarded(|| unsafe {
        let Phase::Units(units) = &mut (*construction).phase else {
            return Err(2);
        };
        if index as usize != units.next || units.prepared.is_some() {
            return Err(2);
        }
        let unit = *Unit::ALL.get(units.next).ok_or(2)?;
        units.prepared = Some(
            units
                .resolver
                .prepare(unit, choice(data, len)?)
                .map_err(error)?,
        );
        Ok(())
    })
}
/// # Safety
/// Construction exclusively borrowed; JSON string or null readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_unit_display(
    construction: *mut DurationConstruction,
    index: u32,
    data: *const u8,
    len: usize,
) -> i32 {
    if construction.is_null() {
        return 2;
    }
    guarded(|| unsafe {
        let Phase::Units(units) = &mut (*construction).phase else {
            return Err(2);
        };
        if index as usize != units.next {
            return Err(2);
        }
        let prepared = units.prepared.ok_or(2)?;
        let value = units
            .resolver
            .finish(prepared, choice(data, len)?)
            .map_err(error)?;
        *units.values.get_mut(units.next).ok_or(2)? = value;
        units.prepared = None;
        units.next += 1;
        Ok(())
    })
}
/// Fractional digits are read last; successful construction cannot finish again.
/// # Safety
/// Construction exclusively borrowed; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_finish(
    construction: *mut DurationConstruction,
    has_fractional_digits: u8,
    fractional_digits: f64,
    out: *mut *mut DurationHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if construction.is_null() || has_fractional_digits > 1 {
        return 2;
    }
    guarded(|| unsafe {
        let construction = &mut *construction;
        let Phase::Units(units) = &construction.phase else {
            return Err(2);
        };
        if units.next != Unit::ALL.len() || units.prepared.is_some() {
            return Err(2);
        }
        let configuration = Configuration {
            style: units.style,
            units: units.values,
            fractional_digits: crate::options::fractional_digits(
                (has_fractional_digits == 1).then_some(fractional_digits),
            )
            .map_err(error)?,
        };
        let formatter =
            DurationFormat::from_resolution(construction.resolution.clone(), configuration)
                .map_err(error)?;
        let handle = DurationHandle {
            context: construction.context.clone(),
            formatter,
        };
        construction.phase = Phase::Finished;
        out.write(Box::into_raw(Box::new(handle)));
        Ok(())
    })
}
/// # Safety
/// Handle live; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_resolved(
    handle: *const DurationHandle,
    out: *mut DurationBytes,
) -> i32 {
    if unsafe { bytes_out(out) }.is_err() {
        return 2;
    }
    if handle.is_null() {
        return 2;
    }
    guarded(|| unsafe { output((*handle).formatter.resolved_options(), out) })
}
/// Values use Unit::ALL order; undefined fields have clear bits in defined.
/// # Safety
/// Handle and value live; out writable. Mode 0 string, 1 parts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_format(
    handle: *const DurationHandle,
    value: *const DurationValue,
    mode: u32,
    out: *mut DurationBytes,
) -> i32 {
    if unsafe { bytes_out(out) }.is_err() {
        return 2;
    }
    if handle.is_null() || value.is_null() || mode > 1 {
        return 2;
    }
    guarded(|| unsafe {
        let value = &*value;
        if value.defined & !0x3ff != 0 {
            return Err(2);
        }
        let duration = Duration::from_numbers(std::array::from_fn(|index| {
            (value.defined & (1 << index) != 0).then_some(value.values[index])
        }))
        .map_err(error)?;
        let handle = &*handle;
        let mut context = handle.context.lock().map_err(|_| 3)?;
        if mode == 0 {
            output(
                &handle
                    .formatter
                    .format(&mut context, &duration)
                    .map_err(render_error)?,
                out,
            )
        } else {
            output(
                &handle
                    .formatter
                    .format_to_parts(&mut context, &duration)
                    .map_err(render_error)?,
                out,
            )
        }
    })
}
/// # Safety
/// Null or live registry owned by caller; free once without concurrent access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_registry_destroy(registry: *mut DurationRegistry) {
    if !registry.is_null() {
        unsafe {
            drop(Box::from_raw(registry));
        }
    }
}
/// # Safety
/// Null or live construction owned by caller; free once without concurrent access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_construction_destroy(
    construction: *mut DurationConstruction,
) {
    if !construction.is_null() {
        unsafe {
            drop(Box::from_raw(construction));
        }
    }
}
/// # Safety
/// Null or live handle owned by caller; free once without concurrent access.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_destroy(handle: *mut DurationHandle) {
    if !handle.is_null() {
        unsafe {
            drop(Box::from_raw(handle));
        }
    }
}
/// # Safety
/// Unmodified successful byte result, freed exactly once; null/zero allowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_bytes_free(bytes: DurationBytes) {
    if !bytes.data.is_null() {
        unsafe {
            drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
                bytes.data, bytes.len,
            )));
        }
    }
}

#[repr(C)]
pub struct DurationSlice {
    pub data: *const u8,
    pub len: usize,
}

#[repr(C)]
pub struct DurationOptions {
    /// 0 = best fit, 1 = lookup.
    pub locale_matcher: u8,
    pub numbering_system: *const u8,
    pub numbering_system_len: usize,
    /// 0 = long, 1 = short, 2 = narrow, 3 = digital.
    pub style: u8,
    /// 0 = unspecified, 1 = long, 2 = short, 3 = narrow, 4 = numeric, 5 = 2-digit.
    pub unit_styles: [u8; 10],
    /// 0 = unspecified, 1 = always, 2 = auto.
    pub unit_displays: [u8; 10],
    /// 0 = unspecified, 1 = specified.
    pub has_fractional_digits: u8,
    pub fractional_digits: f64,
}

#[repr(C)]
pub struct DurationResolved {
    pub locale: *const u8,
    pub locale_len: usize,
    pub numbering_system: *const u8,
    pub numbering_system_len: usize,
    /// 0 = long, 1 = short, 2 = narrow, 3 = digital.
    pub style: u8,
    /// 0 = long, 1 = short, 2 = narrow, 3 = numeric, 4 = 2-digit.
    pub unit_styles: [u8; 10],
    /// 0 = always, 1 = auto.
    pub unit_displays: [u8; 10],
    /// -1 = undefined, 0..=9 = value.
    pub fractional_digits: i8,
}

unsafe fn read_locales(
    locales: *const DurationSlice,
    locales_len: usize,
) -> Result<Vec<String>, i32> {
    if locales_len == 0 {
        return Ok(Vec::new());
    }
    if locales.is_null() || locales_len > isize::MAX as usize / size_of::<DurationSlice>() {
        return Err(2);
    }
    let items = unsafe { slice::from_raw_parts(locales, locales_len) };
    let mut out = Vec::with_capacity(locales_len);
    for item in items {
        out.push(unsafe { input(item.data, item.len)? }.to_owned());
    }
    Ok(out)
}

unsafe fn write_raw_bytes(bytes: Vec<u8>, out: *mut DurationBytes) {
    let data = bytes.into_boxed_slice();
    let len = data.len();
    unsafe {
        out.write(DurationBytes {
            data: Box::into_raw(data).cast::<u8>(),
            len,
        });
    }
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

fn part_type_code(kind: &str) -> u8 {
    match kind {
        "literal" => 0,
        "integer" => 1,
        "group" => 2,
        "decimal" => 3,
        "fraction" => 4,
        "minusSign" => 5,
        "plusSign" => 6,
        "unit" => 7,
        "nan" => 8,
        "infinity" => 9,
        "compact" => 10,
        "exponentSeparator" => 11,
        "exponentMinusSign" => 12,
        "exponentInteger" => 13,
        "percentSign" => 14,
        "currency" => 15,
        "approximatelySign" => 16,
        _ => 255,
    }
}

fn part_unit_code(unit: Option<&str>) -> u8 {
    match unit {
        None => 0,
        Some("year") => 1,
        Some("month") => 2,
        Some("week") => 3,
        Some("day") => 4,
        Some("hour") => 5,
        Some("minute") => 6,
        Some("second") => 7,
        Some("millisecond") => 8,
        Some("microsecond") => 9,
        Some("nanosecond") => 10,
        Some(_) => 255,
    }
}

fn pack_parts(parts: &[Part]) -> Vec<u8> {
    let mut total = 4usize;
    for part in parts {
        total += 6 + part.value.len();
    }
    let mut buf = Vec::with_capacity(total);
    buf.extend_from_slice(&(parts.len() as u32).to_le_bytes());
    for part in parts {
        let type_code = part_type_code(part.kind);
        let unit_code = part_unit_code(part.unit);
        buf.push(type_code);
        if type_code == 255 {
            buf.extend_from_slice(&(part.kind.len() as u32).to_le_bytes());
            buf.extend_from_slice(part.kind.as_bytes());
        }
        buf.push(unit_code);
        if unit_code == 255 {
            let unit = part.unit.unwrap_or("");
            buf.extend_from_slice(&(unit.len() as u32).to_le_bytes());
            buf.extend_from_slice(unit.as_bytes());
        }
        buf.extend_from_slice(&(part.value.len() as u32).to_le_bytes());
        buf.extend_from_slice(part.value.as_bytes());
    }
    buf
}

fn decode_unit_style(code: u8) -> Result<Option<UnitStyle>, i32> {
    match code {
        0 => Ok(None),
        1 => Ok(Some(UnitStyle::Long)),
        2 => Ok(Some(UnitStyle::Short)),
        3 => Ok(Some(UnitStyle::Narrow)),
        4 => Ok(Some(UnitStyle::Numeric)),
        5 => Ok(Some(UnitStyle::TwoDigit)),
        _ => Err(2),
    }
}

fn decode_display(code: u8) -> Result<Option<Display>, i32> {
    match code {
        0 => Ok(None),
        1 => Ok(Some(Display::Always)),
        2 => Ok(Some(Display::Auto)),
        _ => Err(2),
    }
}

fn decode_options(raw: &DurationOptions) -> Result<Options, i32> {
    let style = match raw.style {
        0 => Style::Long,
        1 => Style::Short,
        2 => Style::Narrow,
        3 => Style::Digital,
        _ => return Err(2),
    };
    if raw.has_fractional_digits > 1 {
        return Err(2);
    }
    Ok(Options {
        style,
        years: decode_unit_style(raw.unit_styles[0])?,
        years_display: decode_display(raw.unit_displays[0])?,
        months: decode_unit_style(raw.unit_styles[1])?,
        months_display: decode_display(raw.unit_displays[1])?,
        weeks: decode_unit_style(raw.unit_styles[2])?,
        weeks_display: decode_display(raw.unit_displays[2])?,
        days: decode_unit_style(raw.unit_styles[3])?,
        days_display: decode_display(raw.unit_displays[3])?,
        hours: decode_unit_style(raw.unit_styles[4])?,
        hours_display: decode_display(raw.unit_displays[4])?,
        minutes: decode_unit_style(raw.unit_styles[5])?,
        minutes_display: decode_display(raw.unit_displays[5])?,
        seconds: decode_unit_style(raw.unit_styles[6])?,
        seconds_display: decode_display(raw.unit_displays[6])?,
        milliseconds: decode_unit_style(raw.unit_styles[7])?,
        milliseconds_display: decode_display(raw.unit_displays[7])?,
        microseconds: decode_unit_style(raw.unit_styles[8])?,
        microseconds_display: decode_display(raw.unit_displays[8])?,
        nanoseconds: decode_unit_style(raw.unit_styles[9])?,
        nanoseconds_display: decode_display(raw.unit_displays[9])?,
        fractional_digits: (raw.has_fractional_digits == 1).then_some(raw.fractional_digits),
    })
}

unsafe fn decode_resolution_options(
    locale_matcher: u8,
    numbering_system: *const u8,
    numbering_system_len: usize,
) -> Result<ResolutionOptions, i32> {
    let locale_matcher = match locale_matcher {
        0 => Some("best fit".to_owned()),
        1 => Some("lookup".to_owned()),
        _ => return Err(2),
    };
    let numbering_system = if numbering_system.is_null() {
        if numbering_system_len != 0 {
            return Err(2);
        }
        None
    } else {
        Some(unsafe { input(numbering_system, numbering_system_len)? }.to_owned())
    };
    Ok(ResolutionOptions {
        locale_matcher,
        numbering_system,
    })
}

/// Resolve locale and numberingSystem before reading style/unit option getters.
/// Status: 0 success, 1 invalid locale/options/data, 2 invalid ABI input, 3 panic.
/// # Safety
/// Registry live; locales and numbering_system readable; out writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_begin_typed(
    registry: *const DurationRegistry,
    locales: *const DurationSlice,
    locales_len: usize,
    locale_matcher: u8,
    numbering_system: *const u8,
    numbering_system_len: usize,
    out: *mut *mut DurationConstruction,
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
    guarded(|| unsafe {
        let requested = read_locales(locales, locales_len)?;
        let resolution_options =
            decode_resolution_options(locale_matcher, numbering_system, numbering_system_len)?;
        let context = (*registry).0.clone();
        let resolution = context
            .lock()
            .map_err(|_| 3)?
            .resolve_locale(&requested, &resolution_options)
            .map_err(error)?;
        out.write(Box::into_raw(Box::new(DurationConstruction {
            context,
            resolution,
            phase: Phase::Style,
        })));
        Ok(())
    })
}

/// Finish a DurationFormat construction from pre-resolved locale and typed options.
/// Status: 0 success, 1 invalid options, 2 invalid ABI input, 3 panic.
/// # Safety
/// Construction exclusively borrowed; options readable; out writable. Destroy handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_finish_typed(
    construction: *mut DurationConstruction,
    options: *const DurationOptions,
    out: *mut *mut DurationHandle,
) -> i32 {
    if out.is_null() {
        return 2;
    }
    unsafe {
        out.write(ptr::null_mut());
    }
    if construction.is_null() || options.is_null() {
        return 2;
    }
    guarded(|| unsafe {
        let construction = &mut *construction;
        if !matches!(construction.phase, Phase::Style) {
            return Err(2);
        }
        let opts = decode_options(&*options)?;
        let configuration = Configuration::new(&opts).map_err(error)?;
        let formatter =
            DurationFormat::from_resolution(construction.resolution.clone(), configuration)
                .map_err(error)?;
        let handle = DurationHandle {
            context: construction.context.clone(),
            formatter,
        };
        construction.phase = Phase::Finished;
        out.write(Box::into_raw(Box::new(handle)));
        Ok(())
    })
}

/// Construct a DurationFormat directly from typed C ABI options in a single FFI call.
/// Status: 0 success, 1 invalid locale/options/data, 2 invalid ABI input, 3 panic.
/// # Safety
/// Registry live; locales/options readable; out writable. Destroy handle once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_create_typed(
    registry: *const DurationRegistry,
    locales: *const DurationSlice,
    locales_len: usize,
    options: *const DurationOptions,
    out: *mut *mut DurationHandle,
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
    guarded(|| unsafe {
        let requested = read_locales(locales, locales_len)?;
        let raw = &*options;
        let resolution_options = decode_resolution_options(
            raw.locale_matcher,
            raw.numbering_system,
            raw.numbering_system_len,
        )?;
        let opts = decode_options(raw)?;
        let context = (*registry).0.clone();
        let formatter = {
            let mut renderer = context.lock().map_err(|_| 3)?;
            DurationFormat::new(&mut renderer, &requested, &resolution_options, &opts)
                .map_err(error)?
        };
        out.write(Box::into_raw(Box::new(DurationHandle {
            context,
            formatter,
        })));
        Ok(())
    })
}

/// Borrow resolved options directly from a live DurationFormat handle without JSON allocation.
/// Status: 0 success, 2 invalid ABI input, 3 panic.
/// # Safety
/// Handle live; out writable. Returned pointers borrow from handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_resolved_typed(
    handle: *const DurationHandle,
    out: *mut DurationResolved,
) -> i32 {
    if handle.is_null() || out.is_null() {
        return 2;
    }
    guarded(|| unsafe {
        let resolved = (*handle).formatter.resolved_options();
        let mut unit_styles = [0u8; 10];
        let mut unit_displays = [0u8; 10];
        for (i, unit_opt) in resolved.configuration.units.iter().enumerate() {
            unit_styles[i] = match unit_opt.style {
                UnitStyle::Long => 0,
                UnitStyle::Short => 1,
                UnitStyle::Narrow => 2,
                UnitStyle::Numeric | UnitStyle::Fractional => 3,
                UnitStyle::TwoDigit => 4,
            };
            unit_displays[i] = match unit_opt.display {
                Display::Always => 0,
                Display::Auto => 1,
            };
        }
        out.write(DurationResolved {
            locale: resolved.locale.as_ptr(),
            locale_len: resolved.locale.len(),
            numbering_system: resolved.numbering_system.as_ptr(),
            numbering_system_len: resolved.numbering_system.len(),
            style: match resolved.configuration.style {
                Style::Long => 0,
                Style::Short => 1,
                Style::Narrow => 2,
                Style::Digital => 3,
            },
            unit_styles,
            unit_displays,
            fractional_digits: resolved
                .configuration
                .fractional_digits
                .map(|d| d as i8)
                .unwrap_or(-1),
        });
        Ok(())
    })
}

/// Format a duration directly to raw UTF-8 bytes without JSON quoting/escaping.
/// # Safety
/// Handle and value live; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_format_utf8(
    handle: *const DurationHandle,
    value: *const DurationValue,
    out: *mut DurationBytes,
) -> i32 {
    if unsafe { bytes_out(out) }.is_err() {
        return 2;
    }
    if handle.is_null() || value.is_null() {
        return 2;
    }
    guarded(|| unsafe {
        let value = &*value;
        if value.defined & !0x3ff != 0 {
            return Err(2);
        }
        let duration = Duration::from_numbers(std::array::from_fn(|index| {
            (value.defined & (1 << index) != 0).then_some(value.values[index])
        }))
        .map_err(error)?;
        let handle = &*handle;
        let mut context = handle.context.lock().map_err(|_| 3)?;
        let formatted = handle
            .formatter
            .format(&mut context, &duration)
            .map_err(render_error)?;
        write_raw_bytes(formatted.into_bytes(), out);
        Ok(())
    })
}

/// Format a duration to packed binary parts without JSON serialization.
/// # Safety
/// Handle and value live; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_format_to_parts_packed(
    handle: *const DurationHandle,
    value: *const DurationValue,
    out: *mut DurationBytes,
) -> i32 {
    if unsafe { bytes_out(out) }.is_err() {
        return 2;
    }
    if handle.is_null() || value.is_null() {
        return 2;
    }
    guarded(|| unsafe {
        let value = &*value;
        if value.defined & !0x3ff != 0 {
            return Err(2);
        }
        let duration = Duration::from_numbers(std::array::from_fn(|index| {
            (value.defined & (1 << index) != 0).then_some(value.values[index])
        }))
        .map_err(error)?;
        let handle = &*handle;
        let mut context = handle.context.lock().map_err(|_| 3)?;
        let parts = handle
            .formatter
            .format_to_parts(&mut context, &duration)
            .map_err(render_error)?;
        write_raw_bytes(pack_parts(&parts), out);
        Ok(())
    })
}

/// Filter canonical requested tags without JSON serialization; returns packed LE u32 count + len-prefixed UTF-8 strings.
/// # Safety
/// Locales readable; out writable. Free successful output once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn formatjs_duration_supported_typed(
    locales: *const DurationSlice,
    locales_len: usize,
    lookup: u8,
    out: *mut DurationBytes,
) -> i32 {
    if unsafe { bytes_out(out) }.is_err() {
        return 2;
    }
    if lookup > 1 {
        return 2;
    }
    guarded(|| unsafe {
        let requested = read_locales(locales, locales_len)?;
        let opts = ResolutionOptions {
            locale_matcher: Some(if lookup == 1 { "lookup" } else { "best fit" }.to_owned()),
            numbering_system: None,
        };
        let supported = supported_locales(&requested, &opts).map_err(error)?;
        write_raw_bytes(pack_strings(&supported), out);
        Ok(())
    })
}
