use formatjs_intl_datetimeformat::{
    DateTimeFormat, DateTimeValue, Error as DateTimeError, Runtime as DateTimeRuntime,
    fields::{Components, FractionalDigits, NumericWidth, TextWidth, Width, ZoneWidth},
    registry::ResolutionOptions as DateTimeResolutionOptions,
    selection::{Kind as TemporalKind, Options as DateTimeSelectionOptions},
};
use formatjs_intl_displaynames::{
    Options as DisplayNamesOptions, registry::Registry as DisplayNamesRegistry,
};
use formatjs_intl_durationformat::{
    Duration, DurationFormat, Options as DurationOptions, Renderer as DurationRenderer,
    ResolutionOptions as DurationResolutionOptions,
};
use formatjs_intl_listformat::{
    Options as ListFormatOptions, registry::Registry as ListFormatRegistry,
};
use formatjs_intl_numberformat::{
    Options as NumberFormatOptions, registry::Registry as NumberFormatRegistry,
};
use formatjs_intl_pluralrules::{
    instance::Options as PluralRulesOptions, registry::Registry as PluralRulesRegistry,
};
use formatjs_intl_relativetimeformat::{
    Options as RelativeTimeFormatOptions, registry::Registry as RelativeTimeFormatRegistry,
};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{
    PyAny, PyBool, PyDate, PyDateTime, PyDelta, PyDict, PyFloat, PyInt, PyString, PyTime, PyType,
};
use pythonize::{depythonize, pythonize};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::sync::OnceLock;

pub(crate) fn number_registry() -> &'static NumberFormatRegistry {
    static REGISTRY: OnceLock<NumberFormatRegistry> = OnceLock::new();
    REGISTRY.get_or_init(NumberFormatRegistry::with_compiled_data)
}

fn relative_time_registry() -> &'static RelativeTimeFormatRegistry {
    static REGISTRY: OnceLock<RelativeTimeFormatRegistry> = OnceLock::new();
    REGISTRY.get_or_init(RelativeTimeFormatRegistry::with_compiled_data)
}

pub(crate) fn plural_registry() -> &'static PluralRulesRegistry {
    static REGISTRY: OnceLock<PluralRulesRegistry> = OnceLock::new();
    REGISTRY.get_or_init(PluralRulesRegistry::with_compiled_data)
}

fn list_registry() -> &'static ListFormatRegistry {
    static REGISTRY: OnceLock<ListFormatRegistry> = OnceLock::new();
    REGISTRY.get_or_init(ListFormatRegistry::with_compiled_data)
}

fn display_names_registry() -> &'static DisplayNamesRegistry {
    static REGISTRY: OnceLock<DisplayNamesRegistry> = OnceLock::new();
    REGISTRY.get_or_init(DisplayNamesRegistry::with_compiled_data)
}

thread_local! {
    static DATETIME_RUNTIME: DateTimeRuntime = DateTimeRuntime::with_compiled_data();
    static DURATION_RENDERER: RefCell<DurationRenderer> =
        RefCell::new(DurationRenderer::with_compiled_data());
}

fn value_err(error: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(error.to_string())
}

fn depythonize_options<T: Default + for<'de> Deserialize<'de>>(
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<T> {
    match options {
        Some(dict) if !dict.is_empty() => depythonize(dict.as_any()).map_err(value_err),
        _ => Ok(T::default()),
    }
}

fn to_py<T: Serialize>(py: Python<'_>, value: &T) -> PyResult<Py<PyAny>> {
    pythonize(py, value).map(Bound::unbind).map_err(value_err)
}

fn is_decimal(value: &Bound<'_, PyAny>) -> PyResult<bool> {
    static DECIMAL: PyOnceLock<Py<PyType>> = PyOnceLock::new();
    value.is_instance(DECIMAL.import(value.py(), "decimal", "Decimal")?)
}

// The largest exponent Python's default decimal context produces. Formatting writes out
// every digit, so a literal like Decimal("1e999999999") would exhaust memory.
const MAX_DECIMAL_EXPONENT: u64 = 999_999;

fn decimal_string_from_python(value: &Bound<'_, PyAny>) -> PyResult<String> {
    // str() may add a sign, an "s" prefix, or a payload to NaN.
    if value.call_method0("is_nan")?.extract()? {
        return Ok("NaN".to_owned());
    }
    // adjusted() is 0 for infinities.
    let exponent = value.call_method0("adjusted")?.extract::<i64>()?;
    if exponent.unsigned_abs() > MAX_DECIMAL_EXPONENT {
        return Err(PyValueError::new_err("Decimal exponent is out of range"));
    }
    // Plain notation keeps every digit, and the plural rules parser rejects "1E+3".
    value.call_method1("__format__", ("f",))?.extract()
}

pub(crate) fn number_string(number: f64) -> String {
    if number.is_nan() {
        return "NaN".to_owned();
    }
    if number.is_infinite() {
        return if number.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
        .to_owned();
    }
    if number == 0.0 && number.is_sign_negative() {
        return "-0".to_owned();
    }
    number.to_string()
}

fn number_string_from_python(value: &Bound<'_, PyAny>) -> PyResult<String> {
    if value.is_instance_of::<PyBool>() {
        return Err(PyTypeError::new_err(
            "number value must be int, float, Decimal, or str, not bool",
        ));
    }
    if value.is_instance_of::<PyInt>() {
        return Ok(value.str()?.to_str()?.to_owned());
    }
    if value.is_instance_of::<PyFloat>() {
        return Ok(number_string(value.extract()?));
    }
    if value.is_instance_of::<PyString>() {
        return value.extract::<String>();
    }
    if is_decimal(value)? {
        return decimal_string_from_python(value);
    }
    Err(PyTypeError::new_err(
        "number value must be int, float, Decimal, or str",
    ))
}

fn f64_from_python(value: &Bound<'_, PyAny>, name: &str) -> PyResult<f64> {
    if value.is_instance_of::<PyBool>() {
        return Err(PyTypeError::new_err(format!(
            "{name} must be int or float, not bool"
        )));
    }
    value
        .extract::<f64>()
        .map_err(|_| PyTypeError::new_err(format!("{name} must be int or float")))
}

pub(crate) const MICROSECONDS_PER_DAY: i64 = 86_400_000_000;

// Howard Hinnant's civil-to-days algorithm (days since 1970-01-01).
pub(crate) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let adjusted_year = year - i64::from(month <= 2);
    let era = adjusted_year.div_euclid(400);
    let yoe = adjusted_year - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn days_from_python_date(value: &Bound<'_, PyAny>) -> PyResult<i64> {
    Ok(days_from_civil(
        value.getattr("year")?.extract()?,
        value.getattr("month")?.extract()?,
        value.getattr("day")?.extract()?,
    ))
}

fn microseconds_of_day(value: &Bound<'_, PyAny>) -> PyResult<i64> {
    let hour = value.getattr("hour")?.extract::<i64>()?;
    let minute = value.getattr("minute")?.extract::<i64>()?;
    let second = value.getattr("second")?.extract::<i64>()?;
    let microsecond = value.getattr("microsecond")?.extract::<i64>()?;
    Ok((hour * 3_600 + minute * 60 + second) * 1_000_000 + microsecond)
}

fn microseconds_from_delta(value: &Bound<'_, PyAny>) -> PyResult<i64> {
    let days = value.getattr("days")?.extract::<i64>()?;
    let seconds = value.getattr("seconds")?.extract::<i64>()?;
    let microseconds = value.getattr("microseconds")?.extract::<i64>()?;
    Ok((days * 86_400 + seconds) * 1_000_000 + microseconds)
}

pub(crate) fn plain_value(kind: TemporalKind, epoch_microseconds: i64) -> DateTimeValue {
    DateTimeValue::Temporal {
        kind,
        calendar: None,
        epoch_nanoseconds: i128::from(epoch_microseconds) * 1_000,
    }
}

fn wall_microseconds(value: &Bound<'_, PyDateTime>) -> PyResult<i64> {
    Ok(days_from_python_date(value.as_any())? * MICROSECONDS_PER_DAY + microseconds_of_day(value)?)
}

pub(crate) fn aware_epoch_milliseconds(value: &Bound<'_, PyDateTime>) -> PyResult<Option<f64>> {
    // Python treats a datetime as naive when utcoffset() is None, even with tzinfo set.
    let offset = value.call_method0("utcoffset")?;
    if offset.is_none() {
        return Ok(None);
    }
    // timestamp() is a float too coarse for microseconds in far years, and the
    // formatter truncates toward zero, so floor to whole milliseconds here.
    let microseconds = wall_microseconds(value)? - microseconds_from_delta(&offset)?;
    Ok(Some(microseconds.div_euclid(1_000) as f64))
}

// Aware datetimes and epoch numbers are instants, shown in the formatter's zone.
// Plain dates, plain times and naive datetimes have no zone, so their fields must not shift.
fn datetime_value_from_python(value: &Bound<'_, PyAny>) -> PyResult<DateTimeValue> {
    // datetime subclasses date, so it has to be checked first.
    if let Ok(dt) = value.cast::<PyDateTime>() {
        if let Some(epoch_milliseconds) = aware_epoch_milliseconds(dt)? {
            return Ok(DateTimeValue::Number(epoch_milliseconds));
        }
        return Ok(plain_value(
            TemporalKind::PlainDateTime,
            wall_microseconds(dt)?,
        ));
    }
    if let Ok(d) = value.cast::<PyDate>() {
        return Ok(plain_value(
            TemporalKind::PlainDate,
            days_from_python_date(d.as_any())? * MICROSECONDS_PER_DAY,
        ));
    }
    if let Ok(time) = value.cast::<PyTime>() {
        // Without a date the offset may be unknown (ZoneInfo) and conversion is ambiguous.
        if !time.getattr("tzinfo")?.is_none() {
            return Err(PyValueError::new_err(
                "time value must not have tzinfo; combine it with a date into an aware datetime",
            ));
        }
        return Ok(plain_value(
            TemporalKind::PlainTime,
            microseconds_of_day(time)?,
        ));
    }
    if value.is_instance_of::<PyBool>() {
        return Err(PyTypeError::new_err(
            "date/time value must be date, datetime, time, int, or float, not bool",
        ));
    }
    if let Ok(ms) = value.extract::<f64>() {
        return Ok(DateTimeValue::Number(ms));
    }
    Err(PyTypeError::new_err(
        "date/time value must be date, datetime, time, int, or float",
    ))
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PyDateTimeOptions {
    calendar: Option<String>,
    numbering_system: Option<String>,
    time_zone: Option<String>,
    hour12: Option<bool>,
    hour_cycle: Option<String>,
    weekday: Option<TextWidth>,
    era: Option<TextWidth>,
    year: Option<NumericWidth>,
    month: Option<Width>,
    day: Option<NumericWidth>,
    day_period: Option<TextWidth>,
    hour: Option<NumericWidth>,
    minute: Option<NumericWidth>,
    second: Option<NumericWidth>,
    fractional_second_digits: Option<FractionalDigits>,
    time_zone_name: Option<ZoneWidth>,
    date_style: Option<String>,
    time_style: Option<String>,
    format_matcher: Option<String>,
}

pub(crate) fn validate_time_zone(time_zone: &str) -> PyResult<()> {
    DATETIME_RUNTIME.with(|runtime| {
        runtime
            .time_zones()
            .resolve(time_zone)
            .map(|_| ())
            .map_err(value_err)
    })
}

fn build_datetime_formatter(
    locale: &str,
    default_time_zone: Option<&str>,
    options: Option<&Bound<'_, PyDict>>,
    default_to_time: bool,
) -> PyResult<DateTimeFormat> {
    let parsed = depythonize_options(options)?;
    create_datetime_formatter(locale, default_time_zone, parsed, default_to_time).map_err(value_err)
}

pub(crate) fn create_datetime_formatter(
    locale: &str,
    default_time_zone: Option<&str>,
    mut parsed: PyDateTimeOptions,
    default_to_time: bool,
) -> Result<DateTimeFormat, DateTimeError> {
    if default_to_time
        && parsed.hour.is_none()
        && parsed.minute.is_none()
        && parsed.second.is_none()
        && parsed.time_style.is_none()
        && parsed.date_style.is_none()
    {
        parsed.hour = Some(NumericWidth::Numeric);
        parsed.minute = Some(NumericWidth::Numeric);
    }
    // Temporal PlainDateTime defaults to date and time; keep naive datetimes on the
    // date-only default that aware datetimes and epoch numbers get.
    if parsed.weekday.is_none()
        && parsed.year.is_none()
        && parsed.month.is_none()
        && parsed.day.is_none()
        && parsed.day_period.is_none()
        && parsed.hour.is_none()
        && parsed.minute.is_none()
        && parsed.second.is_none()
        && parsed.fractional_second_digits.is_none()
        && parsed.date_style.is_none()
        && parsed.time_style.is_none()
    {
        parsed.year = Some(NumericWidth::Numeric);
        parsed.month = Some(Width::Numeric);
        parsed.day = Some(NumericWidth::Numeric);
    }

    let resolution_options = DateTimeResolutionOptions {
        locale_matcher: None,
        calendar: parsed.calendar,
        numbering_system: parsed.numbering_system,
        hour_cycle: parsed.hour_cycle,
        hour12: parsed.hour12,
    };
    let components = Components {
        month_standalone: None,
        weekday_standalone: None,
        weekday: parsed.weekday,
        era: parsed.era,
        year: parsed.year,
        month: parsed.month,
        day: parsed.day,
        day_period: parsed.day_period,
        hour: parsed.hour,
        minute: parsed.minute,
        second: parsed.second,
        fractional_second_digits: parsed.fractional_second_digits,
        time_zone_name: parsed.time_zone_name,
        hour12: parsed.hour12,
    };
    let selection_options = DateTimeSelectionOptions {
        format_matcher: parsed.format_matcher,
        date_style: parsed.date_style,
        time_style: parsed.time_style,
    };
    let effective_time_zone = parsed.time_zone.as_deref().or(default_time_zone);

    DATETIME_RUNTIME.with(|runtime| {
        let construction = runtime.begin();
        let resolution = construction.resolve(&[locale.to_owned()], &resolution_options)?;
        let zone = construction.time_zone(effective_time_zone)?;
        let snapshot = construction.capture(resolution, components)?;
        let configuration = snapshot.select(&selection_options)?;
        Ok(construction.finish(configuration, zone))
    })
}

pub(crate) fn format_number(
    locale: &str,
    value: &Bound<'_, PyAny>,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<String> {
    let value = number_string_from_python(value)?;
    let options: NumberFormatOptions = depythonize_options(options)?;
    let formatter = number_registry()
        .create(&[locale.to_owned()], &options)
        .map_err(value_err)?;
    formatter.format(&value).map_err(value_err)
}

pub(crate) fn format_number_to_parts(
    py: Python<'_>,
    locale: &str,
    value: &Bound<'_, PyAny>,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<Py<PyAny>> {
    let value = number_string_from_python(value)?;
    let options: NumberFormatOptions = depythonize_options(options)?;
    let formatter = number_registry()
        .create(&[locale.to_owned()], &options)
        .map_err(value_err)?;
    let parts = formatter.format_to_parts(&value).map_err(value_err)?;
    to_py(py, &parts)
}

pub(crate) fn format_date(
    locale: &str,
    default_time_zone: Option<&str>,
    value: &Bound<'_, PyAny>,
    options: Option<&Bound<'_, PyDict>>,
    default_to_time: bool,
) -> PyResult<String> {
    let value = datetime_value_from_python(value)?;
    let formatter = build_datetime_formatter(locale, default_time_zone, options, default_to_time)?;
    formatter.format(&value).map_err(value_err)
}

pub(crate) fn format_date_to_parts(
    py: Python<'_>,
    locale: &str,
    default_time_zone: Option<&str>,
    value: &Bound<'_, PyAny>,
    options: Option<&Bound<'_, PyDict>>,
    default_to_time: bool,
) -> PyResult<Py<PyAny>> {
    let value = datetime_value_from_python(value)?;
    let formatter = build_datetime_formatter(locale, default_time_zone, options, default_to_time)?;
    let parts = formatter.format_to_parts(&value).map_err(value_err)?;
    to_py(py, &parts)
}

pub(crate) fn format_date_time_range(
    locale: &str,
    default_time_zone: Option<&str>,
    start: &Bound<'_, PyAny>,
    end: &Bound<'_, PyAny>,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<String> {
    let start = datetime_value_from_python(start)?;
    let end = datetime_value_from_python(end)?;
    // Plain times have no date fields, so they take format_time's defaults.
    let default_to_time = matches!(
        start,
        DateTimeValue::Temporal {
            kind: TemporalKind::PlainTime,
            ..
        }
    );
    let formatter = build_datetime_formatter(locale, default_time_zone, options, default_to_time)?;
    formatter.format_range(&start, &end).map_err(value_err)
}

pub(crate) fn format_relative_time(
    locale: &str,
    value: &Bound<'_, PyAny>,
    unit: &str,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<String> {
    let value = f64_from_python(value, "relative time value")?;
    let options: RelativeTimeFormatOptions = depythonize_options(options)?;
    let formatter = relative_time_registry()
        .create(&[locale.to_owned()], &options)
        .map_err(value_err)?;
    formatter.format_number(value, unit).map_err(value_err)
}

pub(crate) fn format_plural(
    locale: &str,
    value: &Bound<'_, PyAny>,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<&'static str> {
    let value = number_string_from_python(value)?;
    let options: PluralRulesOptions = depythonize_options(options)?;
    let registry = plural_registry();
    let resolved = registry
        .negotiate(&[locale.to_owned()], false)
        .map_err(value_err)?;
    let formatter = registry.create(&resolved, &options).map_err(value_err)?;
    formatter.select(&value).map_err(value_err)
}

#[derive(Serialize)]
struct ListPart {
    #[serde(rename = "type")]
    kind: &'static str,
    value: String,
}

pub(crate) fn format_list(
    locale: &str,
    values: Vec<String>,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<String> {
    let options: ListFormatOptions = depythonize_options(options)?;
    let registry = list_registry();
    let resolved = registry
        .negotiate(&[locale.to_owned()], false)
        .map_err(value_err)?;
    let formatter = registry.create(&resolved, &options).map_err(value_err)?;
    let utf16_values: Vec<Vec<u16>> = values
        .iter()
        .map(|item| item.encode_utf16().collect())
        .collect();
    Ok(String::from_utf16_lossy(&formatter.format(&utf16_values)))
}

pub(crate) fn format_list_to_parts(
    py: Python<'_>,
    locale: &str,
    values: Vec<String>,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<Py<PyAny>> {
    let options: ListFormatOptions = depythonize_options(options)?;
    let registry = list_registry();
    let resolved = registry
        .negotiate(&[locale.to_owned()], false)
        .map_err(value_err)?;
    let formatter = registry.create(&resolved, &options).map_err(value_err)?;
    let utf16_values: Vec<Vec<u16>> = values
        .iter()
        .map(|item| item.encode_utf16().collect())
        .collect();
    let parts: Vec<ListPart> = formatter
        .format_to_parts(&utf16_values)
        .into_iter()
        .map(|part| ListPart {
            kind: part.kind,
            value: String::from_utf16_lossy(&part.value),
        })
        .collect();
    to_py(py, &parts)
}

pub(crate) fn format_display_name(
    locale: &str,
    value: &str,
    options: &Bound<'_, PyDict>,
) -> PyResult<Option<String>> {
    let options: DisplayNamesOptions = depythonize(options.as_any()).map_err(value_err)?;
    let registry = display_names_registry();
    let resolved = registry
        .negotiate(&[locale.to_owned()], false)
        .map_err(value_err)?;
    let formatter = registry.create(&resolved, &options).map_err(value_err)?;
    formatter.of(value).map_err(value_err)
}

fn duration_from_python(value: &Bound<'_, PyAny>) -> PyResult<Duration> {
    if let Ok(delta) = value.cast::<PyDelta>() {
        let days = delta.getattr("days")?.extract::<i128>()?;
        let seconds = delta.getattr("seconds")?.extract::<i128>()?;
        let microseconds = delta.getattr("microseconds")?.extract::<i128>()?;
        let total_us = (days * 86_400 + seconds) * 1_000_000 + microseconds;

        let d = total_us / 86_400_000_000;
        let rem = total_us % 86_400_000_000;
        let h = rem / 3_600_000_000;
        let rem = rem % 3_600_000_000;
        let m = rem / 60_000_000;
        let rem = rem % 60_000_000;
        let s = rem / 1_000_000;
        let rem = rem % 1_000_000;
        let ms = rem / 1_000;
        let us = rem % 1_000;
        return Duration::from_integers([0, 0, 0, d, h, m, s, ms, us, 0]).map_err(value_err);
    }
    let dict = value
        .cast::<PyDict>()
        .map_err(|_| PyTypeError::new_err("duration value must be a mapping or timedelta"))?;
    const UNITS: [&str; 10] = [
        "years",
        "months",
        "weeks",
        "days",
        "hours",
        "minutes",
        "seconds",
        "milliseconds",
        "microseconds",
        "nanoseconds",
    ];
    let mut numbers = [None; 10];
    for (key, item) in dict.iter() {
        let key = key
            .extract::<String>()
            .map_err(|_| PyTypeError::new_err("duration keys must be strings"))?;
        let Some(index) = UNITS.iter().position(|unit| *unit == key) else {
            return Err(PyValueError::new_err(format!(
                "unknown duration field: {key}"
            )));
        };
        if !item.is_none() {
            numbers[index] = Some(f64_from_python(&item, &key)?);
        }
    }
    Duration::from_numbers(numbers).map_err(value_err)
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct CombinedDurationOptions {
    numbering_system: Option<String>,
    #[serde(flatten)]
    format: DurationOptions,
}

pub(crate) fn format_duration(
    locale: &str,
    value: &Bound<'_, PyAny>,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<String> {
    let duration = duration_from_python(value)?;
    let parsed: CombinedDurationOptions = depythonize_options(options)?;
    let resolution_options = DurationResolutionOptions {
        locale_matcher: None,
        numbering_system: parsed.numbering_system,
    };
    DURATION_RENDERER.with(|cell| {
        let mut renderer = cell.borrow_mut();
        let formatter = DurationFormat::new(
            &mut renderer,
            &[locale.to_owned()],
            &resolution_options,
            &parsed.format,
        )
        .map_err(value_err)?;
        formatter
            .format(&mut renderer, &duration)
            .map_err(value_err)
    })
}

pub(crate) fn format_duration_to_parts(
    py: Python<'_>,
    locale: &str,
    value: &Bound<'_, PyAny>,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<Py<PyAny>> {
    let duration = duration_from_python(value)?;
    let parsed: CombinedDurationOptions = depythonize_options(options)?;
    let resolution_options = DurationResolutionOptions {
        locale_matcher: None,
        numbering_system: parsed.numbering_system,
    };
    let parts = DURATION_RENDERER.with(|cell| {
        let mut renderer = cell.borrow_mut();
        let formatter = DurationFormat::new(
            &mut renderer,
            &[locale.to_owned()],
            &resolution_options,
            &parsed.format,
        )
        .map_err(value_err)?;
        formatter
            .format_to_parts(&mut renderer, &duration)
            .map_err(value_err)
    })?;
    to_py(py, &parts)
}
