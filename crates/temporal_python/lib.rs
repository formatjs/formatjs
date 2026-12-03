use formatjs_temporal::calendar::MonthCode;
use formatjs_temporal::{
    CalendarName, CalendarRef, DateFields, DateTimeFields, DateTimeUnit, Disambiguation,
    Duration as CoreDuration, DurationFields, Error as TemporalError, Instant as CoreInstant,
    IsoDateTime, Now as CoreNow, OffsetOption, Overflow, PlainDate as CorePlainDate,
    PlainDateTime as CorePlainDateTime, PlainMonthDay as CorePlainMonthDay,
    PlainTime as CorePlainTime, PlainYearMonth as CorePlainYearMonth, Precision, ResolvedTimeZone,
    RoundingMode, SystemClock, TemporalContext, TimeFields, TimeUnit, TimeZone, TimeZoneName,
    TransitionDirection, YearMonthUnit, ZonedDateTime as CoreZonedDateTime, ZonedFields,
    ZonedFormatOptions, ZonedParseOptions, ZonedWithOptions,
};
use pyo3::basic::CompareOp;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyAny, PyDict};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::str::FromStr;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

static CONTEXT: OnceLock<TemporalContext<'static>> = OnceLock::new();

fn context() -> PyResult<TemporalContext<'static>> {
    if let Some(ctx) = CONTEXT.get() {
        return Ok(*ctx);
    }
    let ctx = TemporalContext::compiled().map_err(to_py_err)?;
    let _ = CONTEXT.set(ctx);
    Ok(ctx)
}

fn to_py_err(error: TemporalError) -> PyErr {
    PyValueError::new_err(error.to_string())
}

fn resolve_calendar(calendar: &str) -> PyResult<CalendarRef<'static>> {
    context()?.calendars().resolve(calendar).map_err(to_py_err)
}

fn resolve_time_zone(time_zone: &str) -> PyResult<ResolvedTimeZone<'static>> {
    context()?
        .time_zones()
        .resolve(time_zone)
        .map_err(to_py_err)
}

fn parse_time_unit(value: &str) -> PyResult<TimeUnit> {
    TimeUnit::from_str(value).map_err(to_py_err)
}

fn parse_datetime_unit(value: &str) -> PyResult<DateTimeUnit> {
    DateTimeUnit::from_str(value).map_err(to_py_err)
}

fn parse_year_month_unit(value: &str) -> PyResult<YearMonthUnit> {
    match value.strip_suffix('s').unwrap_or(value) {
        "year" => Ok(YearMonthUnit::Year),
        "month" => Ok(YearMonthUnit::Month),
        _ => Err(PyValueError::new_err(format!(
            "invalid year-month unit: {value}"
        ))),
    }
}

fn parse_rounding_mode(value: &str) -> PyResult<RoundingMode> {
    RoundingMode::from_str(value).map_err(to_py_err)
}

fn parse_overflow(value: &str) -> PyResult<Overflow> {
    match value {
        "constrain" => Ok(Overflow::Constrain),
        "reject" => Ok(Overflow::Reject),
        _ => Err(PyValueError::new_err(format!("invalid overflow: {value}"))),
    }
}

fn parse_disambiguation(value: &str) -> PyResult<Disambiguation> {
    match value {
        "compatible" => Ok(Disambiguation::Compatible),
        "earlier" => Ok(Disambiguation::Earlier),
        "later" => Ok(Disambiguation::Later),
        "reject" => Ok(Disambiguation::Reject),
        _ => Err(PyValueError::new_err(format!(
            "invalid disambiguation: {value}"
        ))),
    }
}

fn parse_offset_option(value: &str) -> PyResult<OffsetOption> {
    match value {
        "prefer" => Ok(OffsetOption::Prefer),
        "use" => Ok(OffsetOption::Use),
        "ignore" => Ok(OffsetOption::Ignore),
        "reject" => Ok(OffsetOption::Reject),
        _ => Err(PyValueError::new_err(format!(
            "invalid offset option: {value}"
        ))),
    }
}

fn parse_calendar_name(value: &str) -> PyResult<CalendarName> {
    match value {
        "auto" => Ok(CalendarName::Auto),
        "always" => Ok(CalendarName::Always),
        "never" => Ok(CalendarName::Never),
        "critical" => Ok(CalendarName::Critical),
        _ => Err(PyValueError::new_err(format!(
            "invalid calendar_name: {value}"
        ))),
    }
}

fn parse_time_zone_name(value: &str) -> PyResult<TimeZoneName> {
    match value {
        "auto" => Ok(TimeZoneName::Auto),
        "never" => Ok(TimeZoneName::Never),
        "critical" => Ok(TimeZoneName::Critical),
        _ => Err(PyValueError::new_err(format!(
            "invalid time_zone_name: {value}"
        ))),
    }
}

fn parse_transition_direction(value: &str) -> PyResult<TransitionDirection> {
    match value {
        "next" => Ok(TransitionDirection::Next),
        "previous" => Ok(TransitionDirection::Previous),
        _ => Err(PyValueError::new_err(format!("invalid direction: {value}"))),
    }
}

fn parse_precision(
    fractional_second_digits: Option<&Bound<'_, PyAny>>,
    smallest_unit: Option<&str>,
    allow_minute: bool,
) -> PyResult<Precision> {
    if let Some(unit) = smallest_unit {
        return match unit.strip_suffix('s').unwrap_or(unit) {
            "minute" if allow_minute => Ok(Precision::Minute),
            "second" => Ok(Precision::Digits(0)),
            "millisecond" => Ok(Precision::Digits(3)),
            "microsecond" => Ok(Precision::Digits(6)),
            "nanosecond" => Ok(Precision::Digits(9)),
            _ => Err(PyValueError::new_err(format!(
                "invalid smallest_unit: {unit}"
            ))),
        };
    }
    let Some(digits) = fractional_second_digits else {
        return Ok(Precision::Auto);
    };
    if digits.is_none() {
        return Ok(Precision::Auto);
    }
    if let Ok(text) = digits.extract::<&str>() {
        if text == "auto" {
            return Ok(Precision::Auto);
        }
        return Err(PyValueError::new_err(format!(
            "invalid fractional_second_digits: {text}"
        )));
    }
    let count = digits.extract::<i64>()?;
    if !(0..=9).contains(&count) {
        return Err(PyValueError::new_err(
            "fractional_second_digits must be 'auto' or an integer between 0 and 9",
        ));
    }
    Ok(Precision::Digits(count as u8))
}

fn format_month_code(code: MonthCode) -> String {
    if code.leap {
        format!("M{:02}L", code.number)
    } else {
        format!("M{:02}", code.number)
    }
}

fn parse_month_code(value: &str) -> PyResult<MonthCode> {
    let bytes = value.as_bytes();
    if bytes.len() != 3 && bytes.len() != 4 {
        return Err(PyValueError::new_err(format!(
            "invalid month_code: {value}"
        )));
    }
    if bytes[0] != b'M' || !bytes[1].is_ascii_digit() || !bytes[2].is_ascii_digit() {
        return Err(PyValueError::new_err(format!(
            "invalid month_code: {value}"
        )));
    }
    let leap = if bytes.len() == 4 {
        if bytes[3] != b'L' {
            return Err(PyValueError::new_err(format!(
                "invalid month_code: {value}"
            )));
        }
        true
    } else {
        false
    };
    let number = (bytes[1] - b'0') * 10 + (bytes[2] - b'0');
    if number == 0 {
        return Err(PyValueError::new_err(format!(
            "invalid month_code: {value}"
        )));
    }
    Ok(MonthCode { number, leap })
}

fn format_offset_nanoseconds(offset_ns: i128) -> String {
    let sign = if offset_ns < 0 { '-' } else { '+' };
    let abs = offset_ns.unsigned_abs();
    let total_seconds = abs / 1_000_000_000;
    let subsec = abs % 1_000_000_000;
    let hours = total_seconds / 3_600;
    let minutes = (total_seconds % 3_600) / 60;
    let seconds = total_seconds % 60;
    if seconds == 0 && subsec == 0 {
        format!("{sign}{hours:02}:{minutes:02}")
    } else if subsec == 0 {
        format!("{sign}{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        let mut frac = format!("{subsec:09}");
        while frac.ends_with('0') {
            frac.pop();
        }
        format!("{sign}{hours:02}:{minutes:02}:{seconds:02}.{frac}")
    }
}

fn ordering_to_i8(ordering: std::cmp::Ordering) -> i8 {
    match ordering {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

fn hash_value<T: Hash>(value: &T) -> isize {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish() as isize
}

fn compare_ordering(ordering: std::cmp::Ordering, op: CompareOp) -> bool {
    match op {
        CompareOp::Lt => ordering.is_lt(),
        CompareOp::Le => ordering.is_le(),
        CompareOp::Eq => ordering.is_eq(),
        CompareOp::Ne => ordering.is_ne(),
        CompareOp::Gt => ordering.is_gt(),
        CompareOp::Ge => ordering.is_ge(),
    }
}

struct HostClock;

impl SystemClock for HostClock {
    fn epoch_nanoseconds(&self) -> i128 {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(d) => d.as_nanos() as i128,
            Err(e) => -(e.duration().as_nanos() as i128),
        }
    }
}

fn default_host_time_zone() -> PyResult<ResolvedTimeZone<'static>> {
    let host = std::env::var("TZ").ok().filter(|v| !v.is_empty());
    Ok(context()?.time_zones().system(host.as_deref()))
}

// ============================================================================
// Duration
// ============================================================================

#[pyclass(frozen, module = "temporal._native")]
#[derive(Clone, Copy)]
pub struct Duration {
    inner: CoreDuration,
}

#[pymethods]
impl Duration {
    #[new]
    #[pyo3(signature = (
        years = 0,
        months = 0,
        weeks = 0,
        days = 0,
        hours = 0,
        minutes = 0,
        seconds = 0,
        milliseconds = 0,
        microseconds = 0,
        nanoseconds = 0,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        years: i128,
        months: i128,
        weeks: i128,
        days: i128,
        hours: i128,
        minutes: i128,
        seconds: i128,
        milliseconds: i128,
        microseconds: i128,
        nanoseconds: i128,
    ) -> PyResult<Self> {
        let inner = CoreDuration::new([
            years,
            months,
            weeks,
            days,
            hours,
            minutes,
            seconds,
            milliseconds,
            microseconds,
            nanoseconds,
        ])
        .map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[classmethod]
    fn from_str(_cls: &Bound<'_, pyo3::types::PyType>, text: &str) -> PyResult<Self> {
        let inner = CoreDuration::from_str(text).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn years(&self) -> i128 {
        self.inner.fields()[0]
    }
    #[getter]
    fn months(&self) -> i128 {
        self.inner.fields()[1]
    }
    #[getter]
    fn weeks(&self) -> i128 {
        self.inner.fields()[2]
    }
    #[getter]
    fn days(&self) -> i128 {
        self.inner.fields()[3]
    }
    #[getter]
    fn hours(&self) -> i128 {
        self.inner.fields()[4]
    }
    #[getter]
    fn minutes(&self) -> i128 {
        self.inner.fields()[5]
    }
    #[getter]
    fn seconds(&self) -> i128 {
        self.inner.fields()[6]
    }
    #[getter]
    fn milliseconds(&self) -> i128 {
        self.inner.fields()[7]
    }
    #[getter]
    fn microseconds(&self) -> i128 {
        self.inner.fields()[8]
    }
    #[getter]
    fn nanoseconds(&self) -> i128 {
        self.inner.fields()[9]
    }
    #[getter]
    fn sign(&self) -> i8 {
        self.inner.sign()
    }
    #[getter]
    fn blank(&self) -> bool {
        self.inner.sign() == 0
    }

    fn negated(&self) -> Self {
        Self {
            inner: self.inner.negated(),
        }
    }

    fn abs(&self) -> Self {
        Self {
            inner: self.inner.abs(),
        }
    }

    #[pyo3(signature = (
        *,
        years = None,
        months = None,
        weeks = None,
        days = None,
        hours = None,
        minutes = None,
        seconds = None,
        milliseconds = None,
        microseconds = None,
        nanoseconds = None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn with_fields(
        &self,
        years: Option<i128>,
        months: Option<i128>,
        weeks: Option<i128>,
        days: Option<i128>,
        hours: Option<i128>,
        minutes: Option<i128>,
        seconds: Option<i128>,
        milliseconds: Option<i128>,
        microseconds: Option<i128>,
        nanoseconds: Option<i128>,
    ) -> PyResult<Self> {
        let inner = self
            .inner
            .with_fields(DurationFields {
                years,
                months,
                weeks,
                days,
                hours,
                minutes,
                seconds,
                milliseconds,
                microseconds,
                nanoseconds,
            })
            .map_err(to_py_err)?;
        Ok(Self { inner })
    }

    fn add(&self, other: &Self) -> PyResult<Self> {
        Ok(Self {
            inner: self.inner.checked_add(other.inner).map_err(to_py_err)?,
        })
    }

    fn subtract(&self, other: &Self) -> PyResult<Self> {
        Ok(Self {
            inner: self
                .inner
                .checked_subtract(other.inner)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (
        *,
        smallest_unit = None,
        largest_unit = None,
        rounding_increment = 1,
        rounding_mode = "halfExpand",
        relative_to = None,
    ))]
    fn round(
        &self,
        smallest_unit: Option<&str>,
        largest_unit: Option<&str>,
        rounding_increment: u32,
        rounding_mode: &str,
        relative_to: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        if smallest_unit.is_none() && largest_unit.is_none() {
            return Err(PyValueError::new_err(
                "at least one of smallest_unit or largest_unit is required",
            ));
        }
        let smallest = match smallest_unit {
            Some(u) => parse_datetime_unit(u)?,
            None => DateTimeUnit::Nanosecond,
        };
        let default_largest = self.default_largest_unit();
        let largest = match largest_unit {
            Some("auto") | None => default_largest.min(smallest),
            Some(u) => parse_datetime_unit(u)?,
        };
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = match relative_to {
            None => self
                .inner
                .round(largest, smallest, rounding_increment, mode)
                .map_err(to_py_err)?,
            Some(anchor) => {
                if let Ok(zdt) = anchor.extract::<PyRef<'_, ZonedDateTime>>() {
                    zdt.inner
                        .round_duration(self.inner, largest, smallest, rounding_increment, mode)
                        .map_err(to_py_err)?
                } else if let Ok(pd) = anchor.extract::<PyRef<'_, PlainDate>>() {
                    pd.inner
                        .round_duration(self.inner, largest, smallest, rounding_increment, mode)
                        .map_err(to_py_err)?
                } else if let Ok(pdt) = anchor.extract::<PyRef<'_, PlainDateTime>>() {
                    pdt.inner
                        .date()
                        .round_duration(self.inner, largest, smallest, rounding_increment, mode)
                        .map_err(to_py_err)?
                } else {
                    return Err(PyTypeError::new_err(
                        "relative_to must be ZonedDateTime, PlainDate, or PlainDateTime",
                    ));
                }
            }
        };
        Ok(Self { inner })
    }

    #[pyo3(signature = (unit, *, relative_to = None))]
    fn total(&self, unit: &str, relative_to: Option<&Bound<'_, PyAny>>) -> PyResult<f64> {
        let unit = parse_datetime_unit(unit)?;
        match relative_to {
            None => {
                if unit == DateTimeUnit::Day {
                    self.inner.total_days().map_err(to_py_err)
                } else if let Some(tu) = datetime_unit_to_time_unit(unit) {
                    self.inner.total(tu).map_err(to_py_err)
                } else {
                    Err(PyValueError::new_err(
                        "relative_to is required for calendar units (year, month, week)",
                    ))
                }
            }
            Some(anchor) => {
                if let Ok(zdt) = anchor.extract::<PyRef<'_, ZonedDateTime>>() {
                    zdt.inner
                        .total_duration(self.inner, unit)
                        .map_err(to_py_err)
                } else if let Ok(pd) = anchor.extract::<PyRef<'_, PlainDate>>() {
                    pd.inner.total_duration(self.inner, unit).map_err(to_py_err)
                } else if let Ok(pdt) = anchor.extract::<PyRef<'_, PlainDateTime>>() {
                    pdt.inner
                        .date()
                        .total_duration(self.inner, unit)
                        .map_err(to_py_err)
                } else {
                    Err(PyTypeError::new_err(
                        "relative_to must be ZonedDateTime, PlainDate, or PlainDateTime",
                    ))
                }
            }
        }
    }

    #[staticmethod]
    #[pyo3(signature = (one, two, *, relative_to = None))]
    fn compare(one: &Self, two: &Self, relative_to: Option<&Bound<'_, PyAny>>) -> PyResult<i8> {
        let ord = match relative_to {
            None => one.inner.compare_time(two.inner).map_err(to_py_err)?,
            Some(anchor) => {
                if let Ok(zdt) = anchor.extract::<PyRef<'_, ZonedDateTime>>() {
                    zdt.inner
                        .compare_durations(one.inner, two.inner)
                        .map_err(to_py_err)?
                } else if let Ok(pd) = anchor.extract::<PyRef<'_, PlainDate>>() {
                    pd.inner
                        .compare_durations(one.inner, two.inner)
                        .map_err(to_py_err)?
                } else if let Ok(pdt) = anchor.extract::<PyRef<'_, PlainDateTime>>() {
                    pdt.inner
                        .date()
                        .compare_durations(one.inner, two.inner)
                        .map_err(to_py_err)?
                } else {
                    return Err(PyTypeError::new_err(
                        "relative_to must be ZonedDateTime, PlainDate, or PlainDateTime",
                    ));
                }
            }
        };
        Ok(ordering_to_i8(ord))
    }

    fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let f = self.inner.fields();
        let dict = PyDict::new(py);
        dict.set_item("years", f[0])?;
        dict.set_item("months", f[1])?;
        dict.set_item("weeks", f[2])?;
        dict.set_item("days", f[3])?;
        dict.set_item("hours", f[4])?;
        dict.set_item("minutes", f[5])?;
        dict.set_item("seconds", f[6])?;
        dict.set_item("milliseconds", f[7])?;
        dict.set_item("microseconds", f[8])?;
        dict.set_item("nanoseconds", f[9])?;
        Ok(dict)
    }

    #[pyo3(signature = (
        *,
        fractional_second_digits = None,
        smallest_unit = None,
        rounding_mode = "trunc",
    ))]
    fn to_string(
        &self,
        fractional_second_digits: Option<&Bound<'_, PyAny>>,
        smallest_unit: Option<&str>,
        rounding_mode: &str,
    ) -> PyResult<String> {
        let precision = parse_precision(fractional_second_digits, smallest_unit, false)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let formatted = self.inner.format(precision, mode).map_err(to_py_err)?;
        Ok(formatted.to_string())
    }

    fn __str__(&self) -> String {
        self.inner.to_string()
    }

    fn __repr__(&self) -> String {
        format!("Duration('{}')", self.inner)
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.inner == other.inner
    }

    fn __hash__(&self) -> isize {
        hash_value(&self.inner.fields())
    }

    fn __neg__(&self) -> Self {
        self.negated()
    }

    fn __abs__(&self) -> Self {
        self.abs()
    }

    fn __add__(&self, other: &Self) -> PyResult<Self> {
        self.add(other)
    }

    fn __sub__(&self, other: &Self) -> PyResult<Self> {
        self.subtract(other)
    }
}

impl Duration {
    fn default_largest_unit(&self) -> DateTimeUnit {
        let f = self.inner.fields();
        const UNITS: [DateTimeUnit; 10] = [
            DateTimeUnit::Year,
            DateTimeUnit::Month,
            DateTimeUnit::Week,
            DateTimeUnit::Day,
            DateTimeUnit::Hour,
            DateTimeUnit::Minute,
            DateTimeUnit::Second,
            DateTimeUnit::Millisecond,
            DateTimeUnit::Microsecond,
            DateTimeUnit::Nanosecond,
        ];
        for (idx, unit) in UNITS.iter().enumerate() {
            if f[idx] != 0 {
                return *unit;
            }
        }
        DateTimeUnit::Nanosecond
    }
}

fn datetime_unit_to_time_unit(unit: DateTimeUnit) -> Option<TimeUnit> {
    match unit {
        DateTimeUnit::Hour => Some(TimeUnit::Hour),
        DateTimeUnit::Minute => Some(TimeUnit::Minute),
        DateTimeUnit::Second => Some(TimeUnit::Second),
        DateTimeUnit::Millisecond => Some(TimeUnit::Millisecond),
        DateTimeUnit::Microsecond => Some(TimeUnit::Microsecond),
        DateTimeUnit::Nanosecond => Some(TimeUnit::Nanosecond),
        _ => None,
    }
}

// ============================================================================
// Instant
// ============================================================================

#[pyclass(frozen, module = "temporal._native")]
#[derive(Clone, Copy)]
pub struct Instant {
    inner: CoreInstant,
}

#[pymethods]
impl Instant {
    #[new]
    fn new(epoch_nanoseconds: i128) -> PyResult<Self> {
        Ok(Self {
            inner: CoreInstant::from_epoch_nanoseconds(epoch_nanoseconds).map_err(to_py_err)?,
        })
    }

    #[classmethod]
    fn from_epoch_nanoseconds(
        _cls: &Bound<'_, pyo3::types::PyType>,
        value: i128,
    ) -> PyResult<Self> {
        Self::new(value)
    }

    #[classmethod]
    fn from_epoch_milliseconds(
        _cls: &Bound<'_, pyo3::types::PyType>,
        value: i64,
    ) -> PyResult<Self> {
        Ok(Self {
            inner: CoreInstant::from_epoch_milliseconds(value).map_err(to_py_err)?,
        })
    }

    #[classmethod]
    fn from_str(_cls: &Bound<'_, pyo3::types::PyType>, text: &str) -> PyResult<Self> {
        Ok(Self {
            inner: CoreInstant::from_str(text).map_err(to_py_err)?,
        })
    }

    #[getter]
    fn epoch_nanoseconds(&self) -> i128 {
        self.inner.epoch_nanoseconds()
    }

    #[getter]
    fn epoch_milliseconds(&self) -> i64 {
        self.inner.epoch_milliseconds()
    }

    fn add(&self, duration: &Duration) -> PyResult<Self> {
        Ok(Self {
            inner: self.inner.checked_add(duration.inner).map_err(to_py_err)?,
        })
    }

    fn subtract(&self, duration: &Duration) -> PyResult<Self> {
        Ok(Self {
            inner: self
                .inner
                .checked_subtract(duration.inner)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "second",
        smallest_unit = "nanosecond",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn until(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_time_unit(largest_unit)?;
        let smallest = parse_time_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .until(other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "second",
        smallest_unit = "nanosecond",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn since(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_time_unit(largest_unit)?;
        let smallest = parse_time_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .since(other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (smallest_unit, *, rounding_increment = 1, rounding_mode = "halfExpand"))]
    fn round(
        &self,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Self> {
        let unit = parse_time_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        Ok(Self {
            inner: self
                .inner
                .round(unit, rounding_increment, mode)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (time_zone = "UTC"))]
    fn to_zoned_date_time_iso(&self, time_zone: &str) -> PyResult<ZonedDateTime> {
        let tz = resolve_time_zone(time_zone)?;
        let cal = resolve_calendar("iso8601")?;
        Ok(ZonedDateTime {
            inner: CoreZonedDateTime::new_in_calendar(self.inner, tz, cal),
        })
    }

    #[pyo3(signature = (
        *,
        time_zone = None,
        fractional_second_digits = None,
        smallest_unit = None,
        rounding_mode = "trunc",
    ))]
    fn to_string(
        &self,
        time_zone: Option<&str>,
        fractional_second_digits: Option<&Bound<'_, PyAny>>,
        smallest_unit: Option<&str>,
        rounding_mode: &str,
    ) -> PyResult<String> {
        let precision = parse_precision(fractional_second_digits, smallest_unit, true)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let offset_ns = match time_zone {
            Some(tz_id) => {
                let tz = resolve_time_zone(tz_id)?;
                Some(tz.offset_nanoseconds(self.inner) as i64)
            }
            None => None,
        };
        let formatted = self
            .inner
            .format(precision, mode, offset_ns)
            .map_err(to_py_err)?;
        Ok(formatted.to_string())
    }

    #[staticmethod]
    fn compare(one: &Self, two: &Self) -> i8 {
        ordering_to_i8(one.inner.cmp(&two.inner))
    }

    fn equals(&self, other: &Self) -> bool {
        self.inner == other.inner
    }

    fn __str__(&self) -> String {
        self.inner.to_string()
    }

    fn __repr__(&self) -> String {
        format!("Instant('{}')", self.inner)
    }

    fn __richcmp__(&self, other: &Self, op: CompareOp) -> bool {
        compare_ordering(self.inner.cmp(&other.inner), op)
    }

    fn __hash__(&self) -> isize {
        hash_value(&self.inner.epoch_nanoseconds())
    }
}

// ============================================================================
// PlainTime
// ============================================================================

#[pyclass(frozen, module = "temporal._native")]
#[derive(Clone, Copy)]
pub struct PlainTime {
    inner: CorePlainTime,
}

#[pymethods]
impl PlainTime {
    #[new]
    #[pyo3(signature = (hour = 0, minute = 0, second = 0, millisecond = 0, microsecond = 0, nanosecond = 0))]
    fn new(
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u32,
        microsecond: u32,
        nanosecond: u32,
    ) -> PyResult<Self> {
        if millisecond >= 1000 || microsecond >= 1000 || nanosecond >= 1000 {
            return Err(PyValueError::new_err(
                "millisecond, microsecond, and nanosecond must be in 0..1000",
            ));
        }
        let subsec = millisecond * 1_000_000 + microsecond * 1_000 + nanosecond;
        Ok(Self {
            inner: CorePlainTime::new(hour, minute, second, subsec).map_err(to_py_err)?,
        })
    }

    #[classmethod]
    fn from_str(_cls: &Bound<'_, pyo3::types::PyType>, text: &str) -> PyResult<Self> {
        Ok(Self {
            inner: CorePlainTime::from_str(text).map_err(to_py_err)?,
        })
    }

    #[getter]
    fn hour(&self) -> u8 {
        self.inner.fields().0
    }
    #[getter]
    fn minute(&self) -> u8 {
        self.inner.fields().1
    }
    #[getter]
    fn second(&self) -> u8 {
        self.inner.fields().2
    }
    #[getter]
    fn millisecond(&self) -> u32 {
        self.inner.fields().3 / 1_000_000
    }
    #[getter]
    fn microsecond(&self) -> u32 {
        (self.inner.fields().3 / 1_000) % 1_000
    }
    #[getter]
    fn nanosecond(&self) -> u32 {
        self.inner.fields().3 % 1_000
    }

    #[pyo3(signature = (
        *,
        hour = None,
        minute = None,
        second = None,
        millisecond = None,
        microsecond = None,
        nanosecond = None,
        overflow = "constrain",
    ))]
    #[allow(clippy::too_many_arguments)]
    fn with_fields(
        &self,
        hour: Option<i128>,
        minute: Option<i128>,
        second: Option<i128>,
        millisecond: Option<i128>,
        microsecond: Option<i128>,
        nanosecond: Option<i128>,
        overflow: &str,
    ) -> PyResult<Self> {
        let ov = parse_overflow(overflow)?;
        let inner = self
            .inner
            .with_fields(
                TimeFields {
                    hour,
                    minute,
                    second,
                    millisecond,
                    microsecond,
                    nanosecond,
                },
                ov,
            )
            .map_err(to_py_err)?;
        Ok(Self { inner })
    }

    fn add(&self, duration: &Duration) -> PyResult<Self> {
        Ok(Self {
            inner: self.inner.checked_add(duration.inner).map_err(to_py_err)?,
        })
    }

    fn subtract(&self, duration: &Duration) -> PyResult<Self> {
        Ok(Self {
            inner: self
                .inner
                .checked_subtract(duration.inner)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "hour",
        smallest_unit = "nanosecond",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn until(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_time_unit(largest_unit)?;
        let smallest = parse_time_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .until(other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "hour",
        smallest_unit = "nanosecond",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn since(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_time_unit(largest_unit)?;
        let smallest = parse_time_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .since(other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (smallest_unit, *, rounding_increment = 1, rounding_mode = "halfExpand"))]
    fn round(
        &self,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Self> {
        let unit = parse_time_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        Ok(Self {
            inner: self
                .inner
                .round(unit, rounding_increment, mode)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (
        *,
        fractional_second_digits = None,
        smallest_unit = None,
        rounding_mode = "trunc",
    ))]
    fn to_string(
        &self,
        fractional_second_digits: Option<&Bound<'_, PyAny>>,
        smallest_unit: Option<&str>,
        rounding_mode: &str,
    ) -> PyResult<String> {
        let precision = parse_precision(fractional_second_digits, smallest_unit, true)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let formatted = self.inner.format(precision, mode).map_err(to_py_err)?;
        Ok(formatted.to_string())
    }

    #[staticmethod]
    fn compare(one: &Self, two: &Self) -> i8 {
        ordering_to_i8(one.inner.cmp(&two.inner))
    }

    fn equals(&self, other: &Self) -> bool {
        self.inner == other.inner
    }

    fn __str__(&self) -> String {
        self.inner.to_string()
    }

    fn __repr__(&self) -> String {
        format!("PlainTime('{}')", self.inner)
    }

    fn __richcmp__(&self, other: &Self, op: CompareOp) -> bool {
        compare_ordering(self.inner.cmp(&other.inner), op)
    }

    fn __hash__(&self) -> isize {
        hash_value(&self.inner.nanoseconds())
    }
}

// ============================================================================
// PlainDate
// ============================================================================

#[pyclass(frozen, module = "temporal._native")]
#[derive(Clone, Copy)]
pub struct PlainDate {
    inner: CorePlainDate<CalendarRef<'static>>,
}

#[pymethods]
impl PlainDate {
    #[new]
    #[pyo3(signature = (year, month, day, calendar = "iso8601"))]
    fn new(year: i32, month: u8, day: u8, calendar: &str) -> PyResult<Self> {
        let iso = CorePlainDate::new(year, month, day).map_err(to_py_err)?;
        let cal = resolve_calendar(calendar)?;
        let inner = iso.with_calendar(cal).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[classmethod]
    fn from_str(_cls: &Bound<'_, pyo3::types::PyType>, text: &str) -> PyResult<Self> {
        let inner = context()?.parse_date(text).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn year(&self) -> PyResult<i32> {
        Ok(self.inner.calendar_fields().map_err(to_py_err)?.year)
    }
    #[getter]
    fn month(&self) -> PyResult<u8> {
        Ok(self.inner.calendar_fields().map_err(to_py_err)?.month)
    }
    #[getter]
    fn month_code(&self) -> PyResult<String> {
        Ok(format_month_code(
            self.inner.calendar_fields().map_err(to_py_err)?.month_code,
        ))
    }
    #[getter]
    fn day(&self) -> PyResult<u8> {
        Ok(self.inner.calendar_fields().map_err(to_py_err)?.day)
    }
    #[getter]
    fn calendar_id(&self) -> &'static str {
        self.inner.calendar_id()
    }
    #[getter]
    fn era(&self) -> PyResult<Option<&'static str>> {
        Ok(self.inner.era().map_err(to_py_err)?.map(|e| e.name))
    }
    #[getter]
    fn era_year(&self) -> PyResult<Option<i32>> {
        Ok(self.inner.era().map_err(to_py_err)?.map(|e| e.year))
    }
    #[getter]
    fn day_of_week(&self) -> u8 {
        self.inner.day_of_week()
    }
    #[getter]
    fn days_in_week(&self) -> u8 {
        self.inner.days_in_week()
    }
    #[getter]
    fn day_of_year(&self) -> PyResult<u16> {
        self.inner.day_of_year().map_err(to_py_err)
    }
    #[getter]
    fn days_in_month(&self) -> PyResult<u8> {
        self.inner.days_in_month().map_err(to_py_err)
    }
    #[getter]
    fn months_in_year(&self) -> PyResult<u8> {
        self.inner.months_in_year().map_err(to_py_err)
    }
    #[getter]
    fn days_in_year(&self) -> PyResult<u16> {
        self.inner.days_in_year().map_err(to_py_err)
    }
    #[getter]
    fn in_leap_year(&self) -> PyResult<bool> {
        self.inner.in_leap_year().map_err(to_py_err)
    }
    #[getter]
    fn week_of_year(&self) -> Option<u8> {
        self.inner.week_of_year().map(|(_, w)| w)
    }
    #[getter]
    fn year_of_week(&self) -> Option<i32> {
        self.inner.week_of_year().map(|(y, _)| y)
    }

    #[pyo3(signature = (
        *,
        year = None,
        month = None,
        month_code = None,
        day = None,
        era = None,
        era_year = None,
        overflow = "constrain",
    ))]
    #[allow(clippy::too_many_arguments)]
    fn with_fields(
        &self,
        year: Option<i32>,
        month: Option<i32>,
        month_code: Option<&str>,
        day: Option<i32>,
        era: Option<&str>,
        era_year: Option<i32>,
        overflow: &str,
    ) -> PyResult<Self> {
        let mc = month_code.map(parse_month_code).transpose()?;
        let ov = parse_overflow(overflow)?;
        let inner = self
            .inner
            .with_fields(
                DateFields {
                    year,
                    month,
                    month_code: mc,
                    day,
                    era,
                    era_year,
                },
                ov,
            )
            .map_err(to_py_err)?;
        Ok(Self { inner })
    }

    fn with_calendar(&self, calendar: &str) -> PyResult<Self> {
        let cal = resolve_calendar(calendar)?;
        Ok(Self {
            inner: self.inner.with_calendar(cal).map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (duration, *, overflow = "constrain"))]
    fn add(&self, duration: &Duration, overflow: &str) -> PyResult<Self> {
        let ov = parse_overflow(overflow)?;
        Ok(Self {
            inner: self
                .inner
                .checked_add(duration.inner, ov)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (duration, *, overflow = "constrain"))]
    fn subtract(&self, duration: &Duration, overflow: &str) -> PyResult<Self> {
        let ov = parse_overflow(overflow)?;
        Ok(Self {
            inner: self
                .inner
                .checked_subtract(duration.inner, ov)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "day",
        smallest_unit = "day",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn until(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_datetime_unit(largest_unit)?;
        let smallest = parse_datetime_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .until(other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "day",
        smallest_unit = "day",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn since(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_datetime_unit(largest_unit)?;
        let smallest = parse_datetime_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .since(other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (plain_time = None))]
    fn to_plain_date_time(&self, plain_time: Option<&PlainTime>) -> PyResult<PlainDateTime> {
        let t = plain_time
            .map(|pt| pt.inner)
            .unwrap_or_else(|| CorePlainTime::new(0, 0, 0, 0).unwrap());
        Ok(PlainDateTime {
            inner: self.inner.to_date_time(t).map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (time_zone, *, plain_time = None))]
    fn to_zoned_date_time(
        &self,
        time_zone: &str,
        plain_time: Option<&PlainTime>,
    ) -> PyResult<ZonedDateTime> {
        let tz = resolve_time_zone(time_zone)?;
        let t = plain_time.map(|pt| pt.inner);
        Ok(ZonedDateTime {
            inner: self.inner.to_zoned_date_time(tz, t).map_err(to_py_err)?,
        })
    }

    fn to_plain_year_month(&self) -> PyResult<PlainYearMonth> {
        let inner =
            CorePlainYearMonth::from_epoch_day_in(self.inner.epoch_day(), self.inner.calendar())
                .map_err(to_py_err)?;
        Ok(PlainYearMonth { inner })
    }

    fn to_plain_month_day(&self) -> PyResult<PlainMonthDay> {
        let inner =
            CorePlainMonthDay::from_epoch_day_in(self.inner.epoch_day(), self.inner.calendar())
                .map_err(to_py_err)?;
        Ok(PlainMonthDay { inner })
    }

    #[pyo3(signature = (*, calendar_name = "auto"))]
    fn to_string(&self, calendar_name: &str) -> PyResult<String> {
        let cn = parse_calendar_name(calendar_name)?;
        Ok(self.inner.format(cn).to_string())
    }

    fn equals(&self, other: &Self) -> bool {
        self.inner.equals(other.inner)
    }

    #[staticmethod]
    fn compare(one: &Self, two: &Self) -> i8 {
        ordering_to_i8(one.inner.compare(two.inner))
    }

    fn __str__(&self) -> String {
        self.inner.format(CalendarName::Auto).to_string()
    }

    fn __repr__(&self) -> String {
        format!("PlainDate('{}')", self.__str__())
    }

    fn __richcmp__(&self, other: &Self, op: CompareOp) -> bool {
        match op {
            CompareOp::Eq => self.inner.equals(other.inner),
            CompareOp::Ne => !self.inner.equals(other.inner),
            _ => compare_ordering(self.inner.compare(other.inner), op),
        }
    }

    fn __hash__(&self) -> isize {
        hash_value(&(self.inner.epoch_day(), self.inner.calendar_id()))
    }
}

// ============================================================================
// PlainDateTime
// ============================================================================

#[pyclass(frozen, module = "temporal._native")]
#[derive(Clone, Copy)]
pub struct PlainDateTime {
    inner: CorePlainDateTime<CalendarRef<'static>>,
}

#[pymethods]
impl PlainDateTime {
    #[new]
    #[pyo3(signature = (
        year,
        month,
        day,
        hour = 0,
        minute = 0,
        second = 0,
        millisecond = 0,
        microsecond = 0,
        nanosecond = 0,
        calendar = "iso8601",
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u32,
        microsecond: u32,
        nanosecond: u32,
        calendar: &str,
    ) -> PyResult<Self> {
        if millisecond >= 1000 || microsecond >= 1000 || nanosecond >= 1000 {
            return Err(PyValueError::new_err(
                "millisecond, microsecond, and nanosecond must be in 0..1000",
            ));
        }
        let subsec = millisecond * 1_000_000 + microsecond * 1_000 + nanosecond;
        let iso = CorePlainDateTime::new(IsoDateTime {
            year,
            month,
            day,
            hour,
            minute,
            second,
            nanosecond: subsec,
        })
        .map_err(to_py_err)?;
        let cal = resolve_calendar(calendar)?;
        let inner = iso.with_calendar(cal).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[classmethod]
    fn from_str(_cls: &Bound<'_, pyo3::types::PyType>, text: &str) -> PyResult<Self> {
        let inner = context()?.parse_date_time(text).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn year(&self) -> PyResult<i32> {
        Ok(self.inner.calendar_fields().map_err(to_py_err)?.year)
    }
    #[getter]
    fn month(&self) -> PyResult<u8> {
        Ok(self.inner.calendar_fields().map_err(to_py_err)?.month)
    }
    #[getter]
    fn month_code(&self) -> PyResult<String> {
        Ok(format_month_code(
            self.inner.calendar_fields().map_err(to_py_err)?.month_code,
        ))
    }
    #[getter]
    fn day(&self) -> PyResult<u8> {
        Ok(self.inner.calendar_fields().map_err(to_py_err)?.day)
    }
    #[getter]
    fn hour(&self) -> u8 {
        self.inner.fields().hour
    }
    #[getter]
    fn minute(&self) -> u8 {
        self.inner.fields().minute
    }
    #[getter]
    fn second(&self) -> u8 {
        self.inner.fields().second
    }
    #[getter]
    fn millisecond(&self) -> u32 {
        self.inner.fields().nanosecond / 1_000_000
    }
    #[getter]
    fn microsecond(&self) -> u32 {
        (self.inner.fields().nanosecond / 1_000) % 1_000
    }
    #[getter]
    fn nanosecond(&self) -> u32 {
        self.inner.fields().nanosecond % 1_000
    }
    #[getter]
    fn calendar_id(&self) -> &'static str {
        self.inner.calendar_id()
    }
    #[getter]
    fn era(&self) -> PyResult<Option<&'static str>> {
        Ok(self.inner.date().era().map_err(to_py_err)?.map(|e| e.name))
    }
    #[getter]
    fn era_year(&self) -> PyResult<Option<i32>> {
        Ok(self.inner.date().era().map_err(to_py_err)?.map(|e| e.year))
    }
    #[getter]
    fn day_of_week(&self) -> u8 {
        self.inner.date().day_of_week()
    }
    #[getter]
    fn days_in_week(&self) -> u8 {
        self.inner.date().days_in_week()
    }
    #[getter]
    fn day_of_year(&self) -> PyResult<u16> {
        self.inner.date().day_of_year().map_err(to_py_err)
    }
    #[getter]
    fn days_in_month(&self) -> PyResult<u8> {
        self.inner.date().days_in_month().map_err(to_py_err)
    }
    #[getter]
    fn months_in_year(&self) -> PyResult<u8> {
        self.inner.date().months_in_year().map_err(to_py_err)
    }
    #[getter]
    fn days_in_year(&self) -> PyResult<u16> {
        self.inner.date().days_in_year().map_err(to_py_err)
    }
    #[getter]
    fn in_leap_year(&self) -> PyResult<bool> {
        self.inner.date().in_leap_year().map_err(to_py_err)
    }
    #[getter]
    fn week_of_year(&self) -> Option<u8> {
        self.inner.date().week_of_year().map(|(_, w)| w)
    }
    #[getter]
    fn year_of_week(&self) -> Option<i32> {
        self.inner.date().week_of_year().map(|(y, _)| y)
    }

    #[pyo3(signature = (
        *,
        year = None,
        month = None,
        month_code = None,
        day = None,
        era = None,
        era_year = None,
        hour = None,
        minute = None,
        second = None,
        millisecond = None,
        microsecond = None,
        nanosecond = None,
        overflow = "constrain",
    ))]
    #[allow(clippy::too_many_arguments)]
    fn with_fields(
        &self,
        year: Option<i32>,
        month: Option<i32>,
        month_code: Option<&str>,
        day: Option<i32>,
        era: Option<&str>,
        era_year: Option<i32>,
        hour: Option<i128>,
        minute: Option<i128>,
        second: Option<i128>,
        millisecond: Option<i128>,
        microsecond: Option<i128>,
        nanosecond: Option<i128>,
        overflow: &str,
    ) -> PyResult<Self> {
        let mc = month_code.map(parse_month_code).transpose()?;
        let ov = parse_overflow(overflow)?;
        let inner = self
            .inner
            .with_fields(
                DateTimeFields {
                    date: DateFields {
                        year,
                        month,
                        month_code: mc,
                        day,
                        era,
                        era_year,
                    },
                    time: TimeFields {
                        hour,
                        minute,
                        second,
                        millisecond,
                        microsecond,
                        nanosecond,
                    },
                },
                ov,
            )
            .map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[pyo3(signature = (plain_time = None))]
    fn with_plain_time(&self, plain_time: Option<&PlainTime>) -> PyResult<Self> {
        let t = plain_time
            .map(|pt| pt.inner)
            .unwrap_or_else(|| CorePlainTime::new(0, 0, 0, 0).unwrap());
        Ok(Self {
            inner: self.inner.with_time(t).map_err(to_py_err)?,
        })
    }

    fn with_calendar(&self, calendar: &str) -> PyResult<Self> {
        let cal = resolve_calendar(calendar)?;
        Ok(Self {
            inner: self.inner.with_calendar(cal).map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (duration, *, overflow = "constrain"))]
    fn add(&self, duration: &Duration, overflow: &str) -> PyResult<Self> {
        let ov = parse_overflow(overflow)?;
        Ok(Self {
            inner: self
                .inner
                .checked_add(duration.inner, ov)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (duration, *, overflow = "constrain"))]
    fn subtract(&self, duration: &Duration, overflow: &str) -> PyResult<Self> {
        let ov = parse_overflow(overflow)?;
        Ok(Self {
            inner: self
                .inner
                .checked_subtract(duration.inner, ov)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "day",
        smallest_unit = "nanosecond",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn until(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_datetime_unit(largest_unit)?;
        let smallest = parse_datetime_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .until(other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "day",
        smallest_unit = "nanosecond",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn since(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_datetime_unit(largest_unit)?;
        let smallest = parse_datetime_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .since(other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (smallest_unit, *, rounding_increment = 1, rounding_mode = "halfExpand"))]
    fn round(
        &self,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Self> {
        let mode = parse_rounding_mode(rounding_mode)?;
        let unit = parse_datetime_unit(smallest_unit)?;
        let inner = if unit == DateTimeUnit::Day {
            if rounding_increment != 1 {
                return Err(PyValueError::new_err(
                    "rounding_increment must be 1 for day rounding",
                ));
            }
            self.inner.round_day(mode).map_err(to_py_err)?
        } else if let Some(tu) = datetime_unit_to_time_unit(unit) {
            self.inner
                .round(tu, rounding_increment, mode)
                .map_err(to_py_err)?
        } else {
            return Err(PyValueError::new_err(format!(
                "invalid smallest_unit for PlainDateTime.round: {smallest_unit}"
            )));
        };
        Ok(Self { inner })
    }

    fn to_plain_date(&self) -> PlainDate {
        PlainDate {
            inner: self.inner.date(),
        }
    }

    fn to_plain_time(&self) -> PlainTime {
        PlainTime {
            inner: self.inner.time(),
        }
    }

    #[pyo3(signature = (time_zone, *, disambiguation = "compatible"))]
    fn to_zoned_date_time(&self, time_zone: &str, disambiguation: &str) -> PyResult<ZonedDateTime> {
        let tz = resolve_time_zone(time_zone)?;
        let disambig = parse_disambiguation(disambiguation)?;
        let inner = CoreZonedDateTime::from_local_in_calendar(
            self.inner.fields(),
            tz,
            disambig,
            self.inner.calendar(),
        )
        .map_err(to_py_err)?;
        Ok(ZonedDateTime { inner })
    }

    #[pyo3(signature = (
        *,
        fractional_second_digits = None,
        smallest_unit = None,
        rounding_mode = "trunc",
        calendar_name = "auto",
    ))]
    fn to_string(
        &self,
        fractional_second_digits: Option<&Bound<'_, PyAny>>,
        smallest_unit: Option<&str>,
        rounding_mode: &str,
        calendar_name: &str,
    ) -> PyResult<String> {
        let precision = parse_precision(fractional_second_digits, smallest_unit, true)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let cn = parse_calendar_name(calendar_name)?;
        let formatted = self
            .inner
            .format(precision, mode)
            .map_err(to_py_err)?
            .with_calendar_name(cn);
        Ok(formatted.to_string())
    }

    fn equals(&self, other: &Self) -> bool {
        self.inner.equals(other.inner)
    }

    #[staticmethod]
    fn compare(one: &Self, two: &Self) -> i8 {
        ordering_to_i8(one.inner.compare(two.inner))
    }

    fn __str__(&self) -> String {
        self.inner
            .format(Precision::Auto, RoundingMode::Trunc)
            .map(|f| f.with_calendar_name(CalendarName::Auto).to_string())
            .unwrap_or_default()
    }

    fn __repr__(&self) -> String {
        format!("PlainDateTime('{}')", self.__str__())
    }

    fn __richcmp__(&self, other: &Self, op: CompareOp) -> bool {
        match op {
            CompareOp::Eq => self.inner.equals(other.inner),
            CompareOp::Ne => !self.inner.equals(other.inner),
            _ => compare_ordering(self.inner.compare(other.inner), op),
        }
    }

    fn __hash__(&self) -> isize {
        hash_value(&(self.inner.epoch_nanoseconds(), self.inner.calendar_id()))
    }
}

// ============================================================================
// PlainYearMonth
// ============================================================================

#[pyclass(frozen, module = "temporal._native")]
#[derive(Clone, Copy)]
pub struct PlainYearMonth {
    inner: CorePlainYearMonth<CalendarRef<'static>>,
}

#[pymethods]
impl PlainYearMonth {
    #[new]
    #[pyo3(signature = (year, month, calendar = "iso8601", reference_day = 1))]
    fn new(year: i32, month: u8, calendar: &str, reference_day: u8) -> PyResult<Self> {
        let iso = CorePlainYearMonth::new(year, month, reference_day).map_err(to_py_err)?;
        let cal = resolve_calendar(calendar)?;
        let inner = iso.with_calendar(cal).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[classmethod]
    fn from_str(_cls: &Bound<'_, pyo3::types::PyType>, text: &str) -> PyResult<Self> {
        let inner = context()?.parse_year_month(text).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn year(&self) -> PyResult<i32> {
        Ok(self.inner.calendar_fields().map_err(to_py_err)?.year)
    }
    #[getter]
    fn month(&self) -> PyResult<u8> {
        Ok(self.inner.calendar_fields().map_err(to_py_err)?.month)
    }
    #[getter]
    fn month_code(&self) -> PyResult<String> {
        Ok(format_month_code(
            self.inner.calendar_fields().map_err(to_py_err)?.month_code,
        ))
    }
    #[getter]
    fn calendar_id(&self) -> &'static str {
        self.inner.calendar_id()
    }
    #[getter]
    fn era(&self) -> PyResult<Option<&'static str>> {
        Ok(self.inner.era().map_err(to_py_err)?.map(|e| e.name))
    }
    #[getter]
    fn era_year(&self) -> PyResult<Option<i32>> {
        Ok(self.inner.era().map_err(to_py_err)?.map(|e| e.year))
    }
    #[getter]
    fn days_in_month(&self) -> PyResult<u8> {
        self.inner.days_in_month().map_err(to_py_err)
    }
    #[getter]
    fn months_in_year(&self) -> PyResult<u8> {
        self.inner.months_in_year().map_err(to_py_err)
    }
    #[getter]
    fn days_in_year(&self) -> PyResult<u16> {
        self.inner.days_in_year().map_err(to_py_err)
    }
    #[getter]
    fn in_leap_year(&self) -> PyResult<bool> {
        self.inner.in_leap_year().map_err(to_py_err)
    }

    #[pyo3(signature = (
        *,
        year = None,
        month = None,
        month_code = None,
        era = None,
        era_year = None,
        overflow = "constrain",
    ))]
    #[allow(clippy::too_many_arguments)]
    fn with_fields(
        &self,
        year: Option<i32>,
        month: Option<i32>,
        month_code: Option<&str>,
        era: Option<&str>,
        era_year: Option<i32>,
        overflow: &str,
    ) -> PyResult<Self> {
        let mc = month_code.map(parse_month_code).transpose()?;
        let ov = parse_overflow(overflow)?;
        let inner = self
            .inner
            .with_fields(
                DateFields {
                    year,
                    month,
                    month_code: mc,
                    day: None,
                    era,
                    era_year,
                },
                ov,
            )
            .map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[pyo3(signature = (duration, *, overflow = "constrain"))]
    fn add(&self, duration: &Duration, overflow: &str) -> PyResult<Self> {
        let ov = parse_overflow(overflow)?;
        Ok(Self {
            inner: self
                .inner
                .checked_add(duration.inner, ov)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (duration, *, overflow = "constrain"))]
    fn subtract(&self, duration: &Duration, overflow: &str) -> PyResult<Self> {
        let ov = parse_overflow(overflow)?;
        Ok(Self {
            inner: self
                .inner
                .checked_subtract(duration.inner, ov)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "year",
        smallest_unit = "month",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn until(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_year_month_unit(largest_unit)?;
        let smallest = parse_year_month_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .until(other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "year",
        smallest_unit = "month",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn since(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_year_month_unit(largest_unit)?;
        let smallest = parse_year_month_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .since(other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (day, *, overflow = "constrain"))]
    fn to_plain_date(&self, day: u8, overflow: &str) -> PyResult<PlainDate> {
        let ov = parse_overflow(overflow)?;
        Ok(PlainDate {
            inner: self.inner.to_plain_date(day, ov).map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (*, calendar_name = "auto"))]
    fn to_string(&self, calendar_name: &str) -> PyResult<String> {
        let cn = parse_calendar_name(calendar_name)?;
        Ok(self.inner.format(cn).to_string())
    }

    fn equals(&self, other: &Self) -> bool {
        self.inner.equals(other.inner)
    }

    #[staticmethod]
    fn compare(one: &Self, two: &Self) -> i8 {
        ordering_to_i8(one.inner.compare(two.inner))
    }

    fn __str__(&self) -> String {
        self.inner.format(CalendarName::Auto).to_string()
    }

    fn __repr__(&self) -> String {
        format!("PlainYearMonth('{}')", self.__str__())
    }

    fn __richcmp__(&self, other: &Self, op: CompareOp) -> bool {
        match op {
            CompareOp::Eq => self.inner.equals(other.inner),
            CompareOp::Ne => !self.inner.equals(other.inner),
            _ => compare_ordering(self.inner.compare(other.inner), op),
        }
    }

    fn __hash__(&self) -> isize {
        hash_value(&(self.inner.epoch_day(), self.inner.calendar_id()))
    }
}

// ============================================================================
// PlainMonthDay
// ============================================================================

#[pyclass(frozen, module = "temporal._native")]
#[derive(Clone, Copy)]
pub struct PlainMonthDay {
    inner: CorePlainMonthDay<CalendarRef<'static>>,
}

#[pymethods]
impl PlainMonthDay {
    #[new]
    #[pyo3(signature = (month, day, calendar = "iso8601", reference_year = 1972))]
    fn new(month: u8, day: u8, calendar: &str, reference_year: i32) -> PyResult<Self> {
        let iso = CorePlainMonthDay::new(month, day, reference_year).map_err(to_py_err)?;
        let cal = resolve_calendar(calendar)?;
        let inner = iso.with_calendar(cal).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[classmethod]
    fn from_str(_cls: &Bound<'_, pyo3::types::PyType>, text: &str) -> PyResult<Self> {
        let inner = context()?.parse_month_day(text).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn month_code(&self) -> PyResult<String> {
        Ok(format_month_code(
            self.inner.calendar_fields().map_err(to_py_err)?.month_code,
        ))
    }
    #[getter]
    fn day(&self) -> PyResult<u8> {
        Ok(self.inner.calendar_fields().map_err(to_py_err)?.day)
    }
    #[getter]
    fn calendar_id(&self) -> &'static str {
        self.inner.calendar_id()
    }

    #[pyo3(signature = (
        *,
        month = None,
        month_code = None,
        day = None,
        overflow = "constrain",
    ))]
    fn with_fields(
        &self,
        month: Option<i32>,
        month_code: Option<&str>,
        day: Option<i32>,
        overflow: &str,
    ) -> PyResult<Self> {
        let mc = month_code.map(parse_month_code).transpose()?;
        let ov = parse_overflow(overflow)?;
        let inner = self
            .inner
            .with_fields(
                DateFields {
                    year: None,
                    month,
                    month_code: mc,
                    day,
                    era: None,
                    era_year: None,
                },
                ov,
            )
            .map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[pyo3(signature = (year, *, overflow = "constrain"))]
    fn to_plain_date(&self, year: i32, overflow: &str) -> PyResult<PlainDate> {
        let ov = parse_overflow(overflow)?;
        Ok(PlainDate {
            inner: self.inner.to_plain_date(year, ov).map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (*, calendar_name = "auto"))]
    fn to_string(&self, calendar_name: &str) -> PyResult<String> {
        let cn = parse_calendar_name(calendar_name)?;
        Ok(self.inner.format(cn).to_string())
    }

    fn equals(&self, other: &Self) -> bool {
        self.inner.equals(other.inner)
    }

    fn __str__(&self) -> String {
        self.inner.format(CalendarName::Auto).to_string()
    }

    fn __repr__(&self) -> String {
        format!("PlainMonthDay('{}')", self.__str__())
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.inner.equals(other.inner)
    }

    fn __hash__(&self) -> isize {
        hash_value(&(self.inner.epoch_day(), self.inner.calendar_id()))
    }
}

// ============================================================================
// ZonedDateTime
// ============================================================================

#[pyclass(frozen, module = "temporal._native")]
#[derive(Clone)]
pub struct ZonedDateTime {
    inner: CoreZonedDateTime<ResolvedTimeZone<'static>, CalendarRef<'static>>,
}

#[pymethods]
impl ZonedDateTime {
    #[new]
    #[pyo3(signature = (epoch_nanoseconds, time_zone, calendar = "iso8601"))]
    fn new(epoch_nanoseconds: i128, time_zone: &str, calendar: &str) -> PyResult<Self> {
        let instant = CoreInstant::from_epoch_nanoseconds(epoch_nanoseconds).map_err(to_py_err)?;
        let tz = resolve_time_zone(time_zone)?;
        let cal = resolve_calendar(calendar)?;
        Ok(Self {
            inner: CoreZonedDateTime::new_in_calendar(instant, tz, cal),
        })
    }

    #[classmethod]
    #[pyo3(signature = (text, *, disambiguation = "compatible", offset = "reject"))]
    fn from_str(
        _cls: &Bound<'_, pyo3::types::PyType>,
        text: &str,
        disambiguation: &str,
        offset: &str,
    ) -> PyResult<Self> {
        let options = ZonedParseOptions {
            disambiguation: parse_disambiguation(disambiguation)?,
            offset: parse_offset_option(offset)?,
        };
        let inner = context()?.parse_zoned(text, options).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn epoch_nanoseconds(&self) -> i128 {
        self.inner.instant().epoch_nanoseconds()
    }
    #[getter]
    fn epoch_milliseconds(&self) -> i64 {
        self.inner.instant().epoch_milliseconds()
    }
    #[getter]
    fn time_zone_id(&self) -> String {
        self.inner.time_zone().identifier().to_string()
    }
    #[getter]
    fn calendar_id(&self) -> &'static str {
        self.inner.calendar_id()
    }
    #[getter]
    fn offset_nanoseconds(&self) -> i128 {
        self.inner
            .time_zone()
            .offset_nanoseconds(self.inner.instant())
    }
    #[getter]
    fn offset(&self) -> String {
        format_offset_nanoseconds(self.offset_nanoseconds())
    }
    #[getter]
    fn year(&self) -> PyResult<i32> {
        Ok(self.local_pdt()?.calendar_fields().map_err(to_py_err)?.year)
    }
    #[getter]
    fn month(&self) -> PyResult<u8> {
        Ok(self
            .local_pdt()?
            .calendar_fields()
            .map_err(to_py_err)?
            .month)
    }
    #[getter]
    fn month_code(&self) -> PyResult<String> {
        Ok(format_month_code(
            self.local_pdt()?
                .calendar_fields()
                .map_err(to_py_err)?
                .month_code,
        ))
    }
    #[getter]
    fn day(&self) -> PyResult<u8> {
        Ok(self.local_pdt()?.calendar_fields().map_err(to_py_err)?.day)
    }
    #[getter]
    fn hour(&self) -> PyResult<u8> {
        Ok(self.local_pdt()?.fields().hour)
    }
    #[getter]
    fn minute(&self) -> PyResult<u8> {
        Ok(self.local_pdt()?.fields().minute)
    }
    #[getter]
    fn second(&self) -> PyResult<u8> {
        Ok(self.local_pdt()?.fields().second)
    }
    #[getter]
    fn millisecond(&self) -> PyResult<u32> {
        Ok(self.local_pdt()?.fields().nanosecond / 1_000_000)
    }
    #[getter]
    fn microsecond(&self) -> PyResult<u32> {
        Ok((self.local_pdt()?.fields().nanosecond / 1_000) % 1_000)
    }
    #[getter]
    fn nanosecond(&self) -> PyResult<u32> {
        Ok(self.local_pdt()?.fields().nanosecond % 1_000)
    }
    #[getter]
    fn era(&self) -> PyResult<Option<&'static str>> {
        Ok(self
            .local_pdt()?
            .date()
            .era()
            .map_err(to_py_err)?
            .map(|e| e.name))
    }
    #[getter]
    fn era_year(&self) -> PyResult<Option<i32>> {
        Ok(self
            .local_pdt()?
            .date()
            .era()
            .map_err(to_py_err)?
            .map(|e| e.year))
    }
    #[getter]
    fn day_of_week(&self) -> PyResult<u8> {
        Ok(self.local_pdt()?.date().day_of_week())
    }
    #[getter]
    fn days_in_week(&self) -> PyResult<u8> {
        Ok(self.local_pdt()?.date().days_in_week())
    }
    #[getter]
    fn day_of_year(&self) -> PyResult<u16> {
        self.local_pdt()?.date().day_of_year().map_err(to_py_err)
    }
    #[getter]
    fn days_in_month(&self) -> PyResult<u8> {
        self.local_pdt()?.date().days_in_month().map_err(to_py_err)
    }
    #[getter]
    fn months_in_year(&self) -> PyResult<u8> {
        self.local_pdt()?.date().months_in_year().map_err(to_py_err)
    }
    #[getter]
    fn days_in_year(&self) -> PyResult<u16> {
        self.local_pdt()?.date().days_in_year().map_err(to_py_err)
    }
    #[getter]
    fn in_leap_year(&self) -> PyResult<bool> {
        self.local_pdt()?.date().in_leap_year().map_err(to_py_err)
    }
    #[getter]
    fn week_of_year(&self) -> PyResult<Option<u8>> {
        Ok(self.local_pdt()?.date().week_of_year().map(|(_, w)| w))
    }
    #[getter]
    fn year_of_week(&self) -> PyResult<Option<i32>> {
        Ok(self.local_pdt()?.date().week_of_year().map(|(y, _)| y))
    }
    #[getter]
    fn hours_in_day(&self) -> PyResult<f64> {
        self.inner.hours_in_day().map_err(to_py_err)
    }

    #[pyo3(signature = (
        *,
        year = None,
        month = None,
        month_code = None,
        day = None,
        era = None,
        era_year = None,
        hour = None,
        minute = None,
        second = None,
        millisecond = None,
        microsecond = None,
        nanosecond = None,
        offset_nanoseconds = None,
        disambiguation = "compatible",
        offset = "prefer",
        overflow = "constrain",
    ))]
    #[allow(clippy::too_many_arguments)]
    fn with_fields(
        &self,
        year: Option<i32>,
        month: Option<i32>,
        month_code: Option<&str>,
        day: Option<i32>,
        era: Option<&str>,
        era_year: Option<i32>,
        hour: Option<i128>,
        minute: Option<i128>,
        second: Option<i128>,
        millisecond: Option<i128>,
        microsecond: Option<i128>,
        nanosecond: Option<i128>,
        offset_nanoseconds: Option<i128>,
        disambiguation: &str,
        offset: &str,
        overflow: &str,
    ) -> PyResult<Self> {
        let mc = month_code.map(parse_month_code).transpose()?;
        let options = ZonedWithOptions {
            disambiguation: parse_disambiguation(disambiguation)?,
            offset: parse_offset_option(offset)?,
            overflow: parse_overflow(overflow)?,
        };
        let inner = self
            .inner
            .with_fields(
                ZonedFields {
                    date_time: DateTimeFields {
                        date: DateFields {
                            year,
                            month,
                            month_code: mc,
                            day,
                            era,
                            era_year,
                        },
                        time: TimeFields {
                            hour,
                            minute,
                            second,
                            millisecond,
                            microsecond,
                            nanosecond,
                        },
                    },
                    offset: offset_nanoseconds,
                },
                options,
            )
            .map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[pyo3(signature = (plain_time = None))]
    fn with_plain_time(&self, plain_time: Option<&PlainTime>) -> PyResult<Self> {
        Ok(Self {
            inner: self
                .inner
                .with_time(plain_time.map(|pt| pt.inner))
                .map_err(to_py_err)?,
        })
    }

    fn with_time_zone(&self, time_zone: &str) -> PyResult<Self> {
        let tz = resolve_time_zone(time_zone)?;
        Ok(Self {
            inner: self.inner.with_time_zone(tz),
        })
    }

    fn with_calendar(&self, calendar: &str) -> PyResult<Self> {
        let cal = resolve_calendar(calendar)?;
        Ok(Self {
            inner: self.inner.with_calendar(cal),
        })
    }

    fn start_of_day(&self) -> PyResult<Self> {
        Ok(Self {
            inner: self.inner.start_of_day().map_err(to_py_err)?,
        })
    }

    fn get_time_zone_transition(&self, direction: &str) -> PyResult<Option<Self>> {
        let dir = parse_transition_direction(direction)?;
        Ok(self.inner.transition(dir).map(|inner| Self { inner }))
    }

    #[pyo3(signature = (duration, *, overflow = "constrain"))]
    fn add(&self, duration: &Duration, overflow: &str) -> PyResult<Self> {
        let ov = parse_overflow(overflow)?;
        Ok(Self {
            inner: self
                .inner
                .checked_add(duration.inner, ov)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (duration, *, overflow = "constrain"))]
    fn subtract(&self, duration: &Duration, overflow: &str) -> PyResult<Self> {
        let ov = parse_overflow(overflow)?;
        Ok(Self {
            inner: self
                .inner
                .checked_subtract(duration.inner, ov)
                .map_err(to_py_err)?,
        })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "hour",
        smallest_unit = "nanosecond",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn until(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_datetime_unit(largest_unit)?;
        let smallest = parse_datetime_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .until(&other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (
        other,
        *,
        largest_unit = "hour",
        smallest_unit = "nanosecond",
        rounding_increment = 1,
        rounding_mode = "trunc",
    ))]
    fn since(
        &self,
        other: &Self,
        largest_unit: &str,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Duration> {
        let largest = parse_datetime_unit(largest_unit)?;
        let smallest = parse_datetime_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        let inner = self
            .inner
            .since(&other.inner, largest, smallest, rounding_increment, mode)
            .map_err(to_py_err)?;
        Ok(Duration { inner })
    }

    #[pyo3(signature = (smallest_unit, *, rounding_increment = 1, rounding_mode = "halfExpand"))]
    fn round(
        &self,
        smallest_unit: &str,
        rounding_increment: u32,
        rounding_mode: &str,
    ) -> PyResult<Self> {
        let unit = parse_datetime_unit(smallest_unit)?;
        let mode = parse_rounding_mode(rounding_mode)?;
        Ok(Self {
            inner: self
                .inner
                .round(unit, rounding_increment, mode)
                .map_err(to_py_err)?,
        })
    }

    fn to_instant(&self) -> Instant {
        Instant {
            inner: self.inner.instant(),
        }
    }

    fn to_plain_date_time(&self) -> PyResult<PlainDateTime> {
        Ok(PlainDateTime {
            inner: self.local_pdt()?,
        })
    }

    fn to_plain_date(&self) -> PyResult<PlainDate> {
        Ok(PlainDate {
            inner: self.local_pdt()?.date(),
        })
    }

    fn to_plain_time(&self) -> PyResult<PlainTime> {
        Ok(PlainTime {
            inner: self.local_pdt()?.time(),
        })
    }

    #[pyo3(signature = (
        *,
        fractional_second_digits = None,
        smallest_unit = None,
        rounding_mode = "trunc",
        offset = "auto",
        time_zone_name = "auto",
        calendar_name = "auto",
    ))]
    fn to_string(
        &self,
        fractional_second_digits: Option<&Bound<'_, PyAny>>,
        smallest_unit: Option<&str>,
        rounding_mode: &str,
        offset: &str,
        time_zone_name: &str,
        calendar_name: &str,
    ) -> PyResult<String> {
        let show_offset = match offset {
            "auto" => true,
            "never" => false,
            _ => {
                return Err(PyValueError::new_err(format!(
                    "invalid offset display: {offset}"
                )));
            }
        };
        let options = ZonedFormatOptions {
            precision: parse_precision(fractional_second_digits, smallest_unit, true)?,
            rounding_mode: parse_rounding_mode(rounding_mode)?,
            offset: show_offset,
            time_zone_name: parse_time_zone_name(time_zone_name)?,
            calendar_name: parse_calendar_name(calendar_name)?,
        };
        let formatted = self.inner.format(options).map_err(to_py_err)?;
        Ok(formatted.to_string())
    }

    fn equals(&self, other: &Self) -> bool {
        self.inner.instant() == other.inner.instant()
            && self.inner.time_zone() == other.inner.time_zone()
            && self.inner.calendar_id() == other.inner.calendar_id()
    }

    #[staticmethod]
    fn compare(one: &Self, two: &Self) -> i8 {
        ordering_to_i8(one.inner.instant().cmp(&two.inner.instant()))
    }

    fn __str__(&self) -> String {
        self.inner.to_string()
    }

    fn __repr__(&self) -> String {
        format!("ZonedDateTime('{}')", self.inner)
    }

    fn __richcmp__(&self, other: &Self, op: CompareOp) -> bool {
        match op {
            CompareOp::Eq => self.equals(other),
            CompareOp::Ne => !self.equals(other),
            _ => compare_ordering(self.inner.instant().cmp(&other.inner.instant()), op),
        }
    }

    fn __hash__(&self) -> isize {
        hash_value(&(
            self.inner.instant().epoch_nanoseconds(),
            self.inner.time_zone().primary_identifier(),
            self.inner.calendar_id(),
        ))
    }
}

impl ZonedDateTime {
    fn local_pdt(&self) -> PyResult<CorePlainDateTime<CalendarRef<'static>>> {
        self.inner.local().map_err(to_py_err)
    }
}

// ============================================================================
// Now
// ============================================================================

#[pyclass(frozen, module = "temporal._native")]
pub struct Now;

#[pymethods]
impl Now {
    #[staticmethod]
    fn time_zone_id() -> PyResult<String> {
        Ok(default_host_time_zone()?.identifier().to_string())
    }

    #[staticmethod]
    fn instant() -> Instant {
        Instant {
            inner: CoreNow::new(HostClock).instant(),
        }
    }

    #[staticmethod]
    #[pyo3(signature = (time_zone = None))]
    fn zoned_date_time_iso(time_zone: Option<&str>) -> PyResult<ZonedDateTime> {
        let tz = match time_zone {
            Some(id) => resolve_time_zone(id)?,
            None => default_host_time_zone()?,
        };
        let cal = resolve_calendar("iso8601")?;
        let instant = CoreNow::new(HostClock).instant();
        Ok(ZonedDateTime {
            inner: CoreZonedDateTime::new_in_calendar(instant, tz, cal),
        })
    }

    #[staticmethod]
    #[pyo3(signature = (time_zone = None))]
    fn plain_date_time_iso(time_zone: Option<&str>) -> PyResult<PlainDateTime> {
        Self::zoned_date_time_iso(time_zone)?.to_plain_date_time()
    }

    #[staticmethod]
    #[pyo3(signature = (time_zone = None))]
    fn plain_date_iso(time_zone: Option<&str>) -> PyResult<PlainDate> {
        Self::zoned_date_time_iso(time_zone)?.to_plain_date()
    }

    #[staticmethod]
    #[pyo3(signature = (time_zone = None))]
    fn plain_time_iso(time_zone: Option<&str>) -> PyResult<PlainTime> {
        Self::zoned_date_time_iso(time_zone)?.to_plain_time()
    }
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<Duration>()?;
    module.add_class::<Instant>()?;
    module.add_class::<PlainTime>()?;
    module.add_class::<PlainDate>()?;
    module.add_class::<PlainDateTime>()?;
    module.add_class::<PlainYearMonth>()?;
    module.add_class::<PlainMonthDay>()?;
    module.add_class::<ZonedDateTime>()?;
    module.add_class::<Now>()?;
    Ok(())
}
