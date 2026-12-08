use crate::{
    Error,
    calendar::{CalendarFields, CalendarProvider},
    civil::CivilDateTime,
    data::{CalendarLocale, HourCycle, LocaleData, Metadata},
    fields::{Components, Field, TextWidth, Value, Width, ZoneWidth},
    numbers::NumberFormatters,
    pattern::{self, Source},
    registry::Registry,
    selection::{Configuration, Profile},
    timezone::{TimeZone, TimeZoneOffset, TimeZoneSnapshot},
};
use serde::Serialize;
use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

#[derive(Debug, Clone, Copy)]
pub(crate) enum PatternOp {
    Literal {
        start: u32,
        len: u32,
    },
    YearNumeric,
    YearTwoDigit,
    MonthNumeric,
    MonthTwoDigit,
    MonthText {
        width: TextWidth,
        standalone: bool,
    },
    DayNumeric,
    DayTwoDigit,
    WeekdayText {
        width: TextWidth,
        standalone: bool,
    },
    EraText {
        width: TextWidth,
    },
    HourNumeric {
        cycle: HourCycle,
    },
    HourTwoDigit {
        cycle: HourCycle,
    },
    MinuteNumeric,
    MinuteTwoDigit,
    SecondNumeric,
    SecondTwoDigit,
    FractionalSecond {
        divisor: u32,
    },
    AmPm,
    DayPeriod {
        width: TextWidth,
        zero_minute: bool,
        zero_second: bool,
        zero_nano: bool,
    },
    TimeZoneName {
        width: ZoneWidth,
    },
    RelatedYear,
    YearName,
    EmptyField {
        kind: PartKind,
    },
    Unknown {
        start: u32,
        len: u32,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct CompiledPattern {
    pub(crate) ops: Box<[PatternOp]>,
    pub(crate) literals: Box<str>,
    pub(crate) estimated_len: usize,
    pub(crate) range_last_field: Option<u8>,
    pub(crate) has_ampm: bool,
    pub(crate) has_day_period: bool,
}

impl CompiledPattern {
    pub(crate) fn compile(
        pattern: &str,
        format: Components,
        hour_cycle: Option<HourCycle>,
    ) -> Result<Self, Error> {
        Self::compile_with_context(pattern, pattern, format, hour_cycle)
    }

    pub(crate) fn compile_with_context(
        pattern: &str,
        context: &str,
        format: Components,
        hour_cycle: Option<HourCycle>,
    ) -> Result<Self, Error> {
        let (standalone_month, standalone_weekday) = standalone_flags(context, format)?;
        let cycle = hour_cycle.unwrap_or(HourCycle::H23);
        let mut ops = Vec::with_capacity(16);
        let mut literals = String::new();
        let mut range_last_field: Option<u8> = None;
        let mut has_ampm = false;
        let mut has_day_period = false;

        let push_literal = |s: &str, literals: &mut String| -> (u32, u32) {
            let start = literals.len() as u32;
            literals.push_str(s);
            (start, s.len() as u32)
        };

        for_each_token(pattern, |token| {
            match token {
                Token::Literal(value) => {
                    let (start, len) = push_literal(value, &mut literals);
                    ops.push(PatternOp::Literal { start, len });
                }
                Token::Field(name) => {
                    let field_rank: Option<u8> = match name {
                        "era" => Some(0),
                        "year" | "relatedYear" | "yearName" => Some(1),
                        "month" => Some(2),
                        "day" | "weekday" => Some(3),
                        "ampm" => {
                            has_ampm = true;
                            Some(4)
                        }
                        "dayPeriod" => {
                            has_day_period = true;
                            Some(5)
                        }
                        "hour" => Some(6),
                        "minute" => Some(7),
                        "second" => Some(8),
                        "fractionalSecondDigits" => Some(9),
                        _ => None,
                    };
                    if let Some(rank) = field_rank {
                        range_last_field =
                            Some(range_last_field.map_or(rank, |prev| prev.max(rank)));
                    }

                    let op = match name {
                        "fractionalSecondDigits" => {
                            let digits = format
                                .fractional_second_digits
                                .ok_or(Error::InvalidPattern)?;
                            let divisor = 10u32.pow(3 - u32::from(u8::from(digits)));
                            PatternOp::FractionalSecond { divisor }
                        }
                        "dayPeriod" => PatternOp::DayPeriod {
                            width: format.day_period.unwrap_or(TextWidth::Short),
                            zero_minute: format.hour.is_some() && format.minute.is_none(),
                            zero_second: format.hour.is_some() && format.second.is_none(),
                            zero_nano: format.hour.is_some()
                                && format.fractional_second_digits.is_none(),
                        },
                        "ampm" => PatternOp::AmPm,
                        "timeZoneName" => PatternOp::TimeZoneName {
                            width: format.time_zone_name.unwrap_or(ZoneWidth::Short),
                        },
                        "relatedYear" => PatternOp::RelatedYear,
                        "yearName" => PatternOp::YearName,
                        "year" => match format.get(Field::Year) {
                            Some(Value::Width(Width::Numeric)) => PatternOp::YearNumeric,
                            Some(Value::Width(Width::TwoDigit)) => PatternOp::YearTwoDigit,
                            _ => PatternOp::EmptyField {
                                kind: PartKind::Year,
                            },
                        },
                        "month" => match format.get(Field::Month) {
                            Some(Value::Width(Width::Numeric)) => PatternOp::MonthNumeric,
                            Some(Value::Width(Width::TwoDigit)) => PatternOp::MonthTwoDigit,
                            Some(Value::Width(Width::Narrow)) => PatternOp::MonthText {
                                width: TextWidth::Narrow,
                                standalone: standalone_month,
                            },
                            Some(Value::Width(Width::Short)) => PatternOp::MonthText {
                                width: TextWidth::Short,
                                standalone: standalone_month,
                            },
                            Some(Value::Width(Width::Long)) => PatternOp::MonthText {
                                width: TextWidth::Long,
                                standalone: standalone_month,
                            },
                            _ => PatternOp::EmptyField {
                                kind: PartKind::Month,
                            },
                        },
                        "day" => match format.get(Field::Day) {
                            Some(Value::Width(Width::Numeric)) => PatternOp::DayNumeric,
                            Some(Value::Width(Width::TwoDigit)) => PatternOp::DayTwoDigit,
                            _ => PatternOp::EmptyField {
                                kind: PartKind::Day,
                            },
                        },
                        "weekday" => match format.get(Field::Weekday) {
                            Some(Value::Width(Width::Narrow)) => PatternOp::WeekdayText {
                                width: TextWidth::Narrow,
                                standalone: standalone_weekday,
                            },
                            Some(Value::Width(Width::Short)) => PatternOp::WeekdayText {
                                width: TextWidth::Short,
                                standalone: standalone_weekday,
                            },
                            Some(Value::Width(Width::Long)) => PatternOp::WeekdayText {
                                width: TextWidth::Long,
                                standalone: standalone_weekday,
                            },
                            _ => PatternOp::EmptyField {
                                kind: PartKind::Weekday,
                            },
                        },
                        "era" => match format.get(Field::Era) {
                            Some(Value::Width(Width::Narrow)) => PatternOp::EraText {
                                width: TextWidth::Narrow,
                            },
                            Some(Value::Width(Width::Short)) => PatternOp::EraText {
                                width: TextWidth::Short,
                            },
                            Some(Value::Width(Width::Long)) => PatternOp::EraText {
                                width: TextWidth::Long,
                            },
                            _ => PatternOp::EmptyField {
                                kind: PartKind::Era,
                            },
                        },
                        "hour" => match format.get(Field::Hour) {
                            Some(Value::Width(Width::Numeric)) => PatternOp::HourNumeric { cycle },
                            Some(Value::Width(Width::TwoDigit)) => {
                                PatternOp::HourTwoDigit { cycle }
                            }
                            _ => PatternOp::EmptyField {
                                kind: PartKind::Hour,
                            },
                        },
                        "minute" => match format.get(Field::Minute) {
                            Some(Value::Width(Width::Numeric)) => PatternOp::MinuteNumeric,
                            Some(Value::Width(Width::TwoDigit)) => PatternOp::MinuteTwoDigit,
                            _ => PatternOp::EmptyField {
                                kind: PartKind::Minute,
                            },
                        },
                        "second" => match format.get(Field::Second) {
                            Some(Value::Width(Width::Numeric)) => PatternOp::SecondNumeric,
                            Some(Value::Width(Width::TwoDigit)) => PatternOp::SecondTwoDigit,
                            _ => PatternOp::EmptyField {
                                kind: PartKind::Second,
                            },
                        },
                        _ => {
                            let (start, len) = push_literal(name, &mut literals);
                            PatternOp::Unknown { start, len }
                        }
                    };
                    ops.push(op);
                }
            }
            Ok(())
        })?;

        Ok(Self {
            ops: ops.into_boxed_slice(),
            literals: literals.into_boxed_str(),
            estimated_len: pattern.len().max(32),
            range_last_field,
            has_ampm,
            has_day_period,
        })
    }

    #[inline]
    fn literal(&self, start: u32, len: u32) -> &str {
        &self.literals[start as usize..(start + len) as usize]
    }
}

#[derive(Clone, Copy)]
pub(crate) enum CalendarView<'a> {
    Gregorian(CivilDateTime),
    Custom(&'a CalendarFields),
}

impl<'a> CalendarView<'a> {
    #[inline]
    fn era(self) -> &'a str {
        match self {
            Self::Gregorian(civil) => {
                if civil.year < 1 {
                    "BC"
                } else {
                    "AD"
                }
            }
            Self::Custom(fields) => &fields.era,
        }
    }

    #[inline]
    fn year(self) -> i32 {
        match self {
            Self::Gregorian(civil) => civil.year,
            Self::Custom(fields) => fields.year,
        }
    }

    #[inline]
    fn month_1based(self) -> i32 {
        match self {
            Self::Gregorian(civil) => i32::from(civil.month),
            Self::Custom(fields) => i32::from(fields.month_number.unwrap_or(fields.month)) + 1,
        }
    }

    #[inline]
    fn month_0based(self) -> u8 {
        match self {
            Self::Gregorian(civil) => civil.month - 1,
            Self::Custom(fields) => fields.month,
        }
    }

    #[inline]
    fn month_name_index(self, month_1based: i32) -> usize {
        match self {
            Self::Gregorian(civil) => usize::from(civil.month - 1),
            Self::Custom(fields) => fields
                .month_name_index
                .map(usize::from)
                .unwrap_or_else(|| (month_1based - 1) as usize),
        }
    }

    #[inline]
    fn day(self) -> u8 {
        match self {
            Self::Gregorian(civil) => civil.day,
            Self::Custom(fields) => fields.day,
        }
    }

    #[inline]
    fn is_leap_month(self) -> bool {
        match self {
            Self::Gregorian(_) => false,
            Self::Custom(fields) => fields.leap_month == Some(true),
        }
    }

    #[inline]
    fn related_year(self) -> Option<i32> {
        match self {
            Self::Gregorian(_) => None,
            Self::Custom(fields) => fields.related_year,
        }
    }

    #[inline]
    fn year_name(self) -> Option<u8> {
        match self {
            Self::Gregorian(_) => None,
            Self::Custom(fields) => fields.year_name,
        }
    }
}

#[inline]
fn adjust_hour(mut hour: u8, cycle: HourCycle) -> i32 {
    match cycle {
        HourCycle::H11 => hour %= 12,
        HourCycle::H12 => {
            hour %= 12;
            if hour == 0 {
                hour = 12;
            }
        }
        HourCycle::H24 if hour == 0 => hour = 24,
        _ => {}
    }
    i32::from(hour)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PartKind {
    Literal,
    Weekday,
    Era,
    Year,
    Month,
    Day,
    DayPeriod,
    Hour,
    Minute,
    Second,
    FractionalSecond,
    TimeZoneName,
    RelatedYear,
    YearName,
    Unknown,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Part {
    #[serde(rename = "type")]
    pub kind: PartKind,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
}
enum Token<'a> {
    Literal(&'a str),
    Field(&'a str),
}
// ECMA-402 §§6.10 and 9.2.15 split pattern strings into literal and field parts.
// https://tc39.es/ecma402/#sec-pattern-string-types
// https://tc39.es/ecma402/#sec-partitionpattern
fn for_each_token<'a>(
    pattern: &'a str,
    mut f: impl FnMut(Token<'a>) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut next = 0;
    while let Some(open) = pattern[next..].find('{').map(|offset| next + offset) {
        let close = pattern[open..]
            .find('}')
            .map(|offset| open + offset)
            .ok_or(Error::InvalidPattern)?;
        if open > next {
            f(Token::Literal(&pattern[next..open]))?;
        }
        f(Token::Field(&pattern[open + 1..close]))?;
        next = close + 1;
    }
    if next < pattern.len() {
        f(Token::Literal(&pattern[next..]))?;
    }
    Ok(())
}

fn standalone_flags(context: &str, format: Components) -> Result<(bool, bool), Error> {
    if let (Some(month), Some(weekday)) = (format.month_standalone, format.weekday_standalone) {
        return Ok((month, weekday));
    }
    let mut has_month = false;
    let mut has_weekday = false;
    let mut other_date = false;
    let mut all_weekday_or_literal = true;
    for_each_token(context, |token| {
        if let Token::Field(field) = token {
            match field {
                "month" => {
                    has_month = true;
                    all_weekday_or_literal = false;
                }
                "weekday" => {
                    has_weekday = true;
                    other_date = true;
                }
                "day" | "year" | "relatedYear" | "yearName" | "era" => {
                    other_date = true;
                    all_weekday_or_literal = false;
                }
                _ => {
                    all_weekday_or_literal = false;
                }
            }
        }
        Ok(())
    })?;
    let standalone_month = format.month_standalone.unwrap_or(has_month && !other_date);
    let standalone_weekday = format
        .weekday_standalone
        .unwrap_or(has_weekday && all_weekday_or_literal);
    Ok((standalone_month, standalone_weekday))
}

// ECMA-402 §11.5.4 step 15.f.iv applies to every calendar.
// https://tc39.es/ecma402/#sec-formatdatetimepattern
fn display_year(year: i32) -> Result<i32, Error> {
    if year <= 0 {
        1_i32.checked_sub(year).ok_or(Error::InvalidDate)
    } else {
        Ok(year)
    }
}

#[derive(Clone)]
struct CachedZoneNames {
    width: ZoneWidth,
    // Index: (in_dst as usize) | ((epoch_nanoseconds < 0) as usize) << 1
    names: [Option<Box<str>>; 4],
}

#[derive(Clone)]
pub struct RenderData {
    locale: Arc<LocaleData>,
    calendar: Arc<CalendarLocale>,
    provider: Arc<dyn CalendarProvider>,
    numbers: Arc<NumberFormatters>,
    is_builtin_gregorian: bool,
    cached_zone_names: Option<CachedZoneNames>,
}
impl RenderData {
    // Retain records, then release registry borrows before invoking user providers.
    pub fn capture(
        registry: &Registry,
        config: &Configuration,
        profile: &Profile,
    ) -> Result<Self, Error> {
        Self::capture_cached(registry, config, profile, &OnceLock::new())
    }

    pub(crate) fn capture_cached(
        registry: &Registry,
        config: &Configuration,
        profile: &Profile,
        cache: &OnceLock<Arc<NumberFormatters>>,
    ) -> Result<Self, Error> {
        let locale = registry.get(&config.snapshot.resolution.data_locale)?;
        let calendar = locale.calendar(&config.snapshot.resolution.calendar)?;
        let provider = registry.calendar_provider(&config.snapshot.resolution.calendar)?;
        let is_builtin_gregorian = matches!(
            config.snapshot.resolution.calendar.as_str(),
            "gregory" | "iso8601"
        );
        let numbers = if let Some(numbers) = cache.get() {
            numbers.clone()
        } else {
            let numbers = Arc::new(config.snapshot.locale.numbers()?.formatters(
                &config.snapshot.resolution.locale,
                &config.snapshot.resolution.numbering_system,
                profile.components.fractional_second_digits,
            )?);
            let _ = cache.set(numbers.clone());
            numbers
        };
        Ok(Self {
            locale,
            calendar,
            provider,
            numbers,
            is_builtin_gregorian,
            cached_zone_names: None,
        })
    }

    pub(crate) fn warm_zone_names(&mut self, zone: &TimeZone, profile: &Profile) {
        let Ok(compiled) = profile.compiled() else {
            return;
        };
        let Some(width) = compiled.ops.iter().find_map(|op| match op {
            PatternOp::TimeZoneName { width } => Some(*width),
            _ => None,
        }) else {
            return;
        };
        if matches!(width, ZoneWidth::ShortOffset | ZoneWidth::LongOffset) {
            return;
        }
        let names = [
            self.resolve_time_zone_name_uncached(zone, width, false, 0)
                .map(Box::from),
            self.resolve_time_zone_name_uncached(zone, width, true, 0)
                .map(Box::from),
            self.resolve_time_zone_name_uncached(zone, width, false, -1)
                .map(Box::from),
            self.resolve_time_zone_name_uncached(zone, width, true, -1)
                .map(Box::from),
        ];
        self.cached_zone_names = Some(CachedZoneNames { width, names });
    }

    #[inline]
    pub(crate) fn is_builtin_gregorian(&self) -> bool {
        self.is_builtin_gregorian
    }

    #[inline]
    pub(crate) fn locale(&self) -> &Arc<LocaleData> {
        &self.locale
    }

    #[inline]
    pub(crate) fn calendar(&self) -> &Arc<CalendarLocale> {
        &self.calendar
    }

    pub fn format(
        &self,
        config: &Configuration,
        profile: &Profile,
        zones: &TimeZoneSnapshot,
        zone: &TimeZone,
        epoch_nanoseconds: i128,
        plain: bool,
    ) -> Result<Vec<Part>, Error> {
        let compiled = profile.compiled()?;
        if self.is_builtin_gregorian {
            let (civil, offset) = if plain {
                (
                    CivilDateTime::from_epoch_nanoseconds(epoch_nanoseconds)?,
                    TimeZoneOffset {
                        seconds: 0,
                        in_dst: false,
                    },
                )
            } else {
                zones.local_time(zone, epoch_nanoseconds)?
            };
            return self.format_compiled_to_parts(
                config,
                compiled,
                civil,
                CalendarView::Gregorian(civil),
                offset,
                epoch_nanoseconds,
                zone,
            );
        }
        let local = self.local_time(zones, zone, epoch_nanoseconds, plain)?;
        self.format_compiled_to_parts(
            config,
            compiled,
            local.civil,
            CalendarView::Custom(&local.fields),
            local.offset,
            local.epoch_nanoseconds,
            zone,
        )
    }

    pub fn format_to_string(
        &self,
        config: &Configuration,
        profile: &Profile,
        zones: &TimeZoneSnapshot,
        zone: &TimeZone,
        epoch_nanoseconds: i128,
        plain: bool,
    ) -> Result<String, Error> {
        let compiled = profile.compiled()?;
        if self.is_builtin_gregorian {
            let (civil, offset) = if plain {
                (
                    CivilDateTime::from_epoch_nanoseconds(epoch_nanoseconds)?,
                    TimeZoneOffset {
                        seconds: 0,
                        in_dst: false,
                    },
                )
            } else {
                zones.local_time(zone, epoch_nanoseconds)?
            };
            let mut out = String::with_capacity(compiled.estimated_len);
            self.append_compiled_to_string(
                config,
                compiled,
                civil,
                CalendarView::Gregorian(civil),
                offset,
                epoch_nanoseconds,
                zone,
                &mut out,
            )?;
            return Ok(out);
        }
        let local = self.local_time(zones, zone, epoch_nanoseconds, plain)?;
        let mut out = String::with_capacity(compiled.estimated_len);
        self.append_compiled_to_string(
            config,
            compiled,
            local.civil,
            CalendarView::Custom(&local.fields),
            local.offset,
            local.epoch_nanoseconds,
            zone,
            &mut out,
        )?;
        Ok(out)
    }

    #[inline]
    pub(crate) fn format_millis_to_string(
        &self,
        config: &Configuration,
        profile: &Profile,
        zone: &TimeZone,
        epoch_ms: i64,
        offset: TimeZoneOffset,
    ) -> Result<String, Error> {
        let compiled = profile.compiled()?;
        let mut out = String::with_capacity(compiled.estimated_len);
        self.format_millis_into(config, profile, zone, epoch_ms, offset, &mut out)?;
        Ok(out)
    }

    pub(crate) fn format_millis_into(
        &self,
        config: &Configuration,
        profile: &Profile,
        zone: &TimeZone,
        epoch_ms: i64,
        offset: TimeZoneOffset,
        out: &mut String,
    ) -> Result<(), Error> {
        let compiled = profile.compiled()?;
        let local_ms = epoch_ms
            .checked_add(i64::from(offset.seconds) * 1_000)
            .ok_or(Error::InvalidDate)?;
        let civil = CivilDateTime::from_epoch_millis(local_ms)?;
        let epoch_ns = i128::from(epoch_ms) * 1_000_000;
        if self.is_builtin_gregorian {
            self.append_compiled_to_string(
                config,
                compiled,
                civil,
                CalendarView::Gregorian(civil),
                offset,
                epoch_ns,
                zone,
                out,
            )
        } else {
            let fields = self.provider.date_from_time(local_ms)?;
            self.append_compiled_to_string(
                config,
                compiled,
                civil,
                CalendarView::Custom(&fields),
                offset,
                epoch_ns,
                zone,
                out,
            )
        }
    }

    #[inline]
    pub(crate) fn format_millis_to_parts(
        &self,
        config: &Configuration,
        profile: &Profile,
        zone: &TimeZone,
        epoch_ms: i64,
        offset: TimeZoneOffset,
    ) -> Result<Vec<Part>, Error> {
        let compiled = profile.compiled()?;
        let local_ms = epoch_ms
            .checked_add(i64::from(offset.seconds) * 1_000)
            .ok_or(Error::InvalidDate)?;
        let civil = CivilDateTime::from_epoch_millis(local_ms)?;
        let epoch_ns = i128::from(epoch_ms) * 1_000_000;
        if self.is_builtin_gregorian {
            self.format_compiled_to_parts(
                config,
                compiled,
                civil,
                CalendarView::Gregorian(civil),
                offset,
                epoch_ns,
                zone,
            )
        } else {
            let fields = self.provider.date_from_time(local_ms)?;
            self.format_compiled_to_parts(
                config,
                compiled,
                civil,
                CalendarView::Custom(&fields),
                offset,
                epoch_ns,
                zone,
            )
        }
    }

    #[inline]
    fn resolve_time_zone_name<'a>(
        &'a self,
        zone: &TimeZone,
        width: ZoneWidth,
        in_dst: bool,
        epoch_nanoseconds: i128,
    ) -> Option<&'a str> {
        if let Some(cached) = &self.cached_zone_names
            && cached.width == width
        {
            let idx = usize::from(in_dst) | (usize::from(epoch_nanoseconds < 0) << 1);
            return cached.names[idx].as_deref();
        }
        self.resolve_time_zone_name_uncached(zone, width, in_dst, epoch_nanoseconds)
    }

    fn resolve_time_zone_name_uncached<'a>(
        &'a self,
        zone: &TimeZone,
        width: ZoneWidth,
        in_dst: bool,
        epoch_nanoseconds: i128,
    ) -> Option<&'a str> {
        let data_zone = zone.data_identifier();
        let raw_zone_names = self.locale.time_zone_name(data_zone)?;
        let specific = match (width, in_dst) {
            (ZoneWidth::Long, false) => raw_zone_names.long_standard.as_deref(),
            (ZoneWidth::Long, true) => raw_zone_names.long_daylight.as_deref(),
            (ZoneWidth::Short, false) => raw_zone_names.short_standard.as_deref(),
            (ZoneWidth::Short, true) => raw_zone_names.short_daylight.as_deref(),
            _ => None,
        };
        if let Some(name) = specific.filter(|name| !name.is_empty()) {
            return Some(name);
        }
        if epoch_nanoseconds < 0 && data_zone != "UTC" {
            return None;
        }
        let generic = match width {
            ZoneWidth::ShortGeneric => raw_zone_names.short_generic.as_deref(),
            ZoneWidth::LongGeneric => raw_zone_names.long_generic.as_deref(),
            _ => None,
        };
        if let Some(name) = generic.filter(|name| !name.is_empty()) {
            return Some(name);
        }
        let names = match width {
            ZoneWidth::Short => raw_zone_names.short.as_ref(),
            ZoneWidth::Long => raw_zone_names.long.as_ref(),
            _ => None,
        }?;
        let name = names[usize::from(in_dst)].as_str();
        (!(name.is_empty() || in_dst && names[0] == names[1])).then_some(name)
    }

    #[allow(clippy::too_many_arguments)]
    fn append_compiled_to_string(
        &self,
        config: &Configuration,
        compiled: &CompiledPattern,
        civil: CivilDateTime,
        view: CalendarView<'_>,
        offset: TimeZoneOffset,
        epoch_nanoseconds: i128,
        zone: &TimeZone,
        out: &mut String,
    ) -> Result<(), Error> {
        let res_locale = config.snapshot.resolution.locale.as_str();
        let num_sys = config.snapshot.resolution.numbering_system.as_str();
        for &op in &compiled.ops {
            match op {
                PatternOp::Literal { start, len } => {
                    out.push_str(compiled.literal(start, len));
                }
                PatternOp::YearNumeric => {
                    self.numbers.write_numeric_with(
                        display_year(view.year())?,
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?;
                }
                PatternOp::YearTwoDigit => {
                    self.numbers.write_two_digit_with(
                        display_year(view.year())?,
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?;
                }
                PatternOp::MonthNumeric => {
                    let month = view.month_1based();
                    if view.is_leap_month()
                        && let Some(patterns) = &self.calendar.names.leap_month_patterns
                    {
                        let mut text = String::with_capacity(8);
                        self.numbers.write_numeric_with(
                            month,
                            &self.locale,
                            res_locale,
                            num_sys,
                            &mut text,
                        )?;
                        out.push_str(&patterns.numeric.replacen("{0}", &text, 1));
                    } else {
                        self.numbers.write_numeric_with(
                            month,
                            &self.locale,
                            res_locale,
                            num_sys,
                            out,
                        )?;
                    }
                }
                PatternOp::MonthTwoDigit => {
                    let month = view.month_1based();
                    if view.is_leap_month()
                        && let Some(patterns) = &self.calendar.names.leap_month_patterns
                    {
                        let mut text = String::with_capacity(8);
                        self.numbers.write_two_digit_with(
                            month,
                            &self.locale,
                            res_locale,
                            num_sys,
                            &mut text,
                        )?;
                        out.push_str(&patterns.numeric.replacen("{0}", &text, 1));
                    } else {
                        self.numbers.write_two_digit_with(
                            month,
                            &self.locale,
                            res_locale,
                            num_sys,
                            out,
                        )?;
                    }
                }
                PatternOp::MonthText { width, standalone } => {
                    let month = view.month_1based();
                    let names = if standalone {
                        self.calendar
                            .names
                            .month_standalone
                            .as_ref()
                            .unwrap_or(&self.calendar.names.month)
                    } else {
                        &self.calendar.names.month
                    };
                    let localized = names.get(width).get(view.month_name_index(month));
                    if view.is_leap_month()
                        && let Some(patterns) = &self.calendar.names.leap_month_patterns
                    {
                        let leap_pattern = if standalone {
                            patterns.standalone.get(width)
                        } else {
                            patterns.format.get(width)
                        };
                        if let Some(name) = localized {
                            out.push_str(&leap_pattern.replacen("{0}", name, 1));
                        } else {
                            out.push_str(&leap_pattern.replacen("{0}", &month.to_string(), 1));
                        }
                    } else if let Some(name) = localized {
                        out.push_str(name);
                    } else {
                        let _ = write!(out, "{month}");
                    }
                }
                PatternOp::DayNumeric => {
                    self.numbers.write_numeric_with(
                        i32::from(view.day()),
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?;
                }
                PatternOp::DayTwoDigit => {
                    self.numbers.write_two_digit_with(
                        i32::from(view.day()),
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?;
                }
                PatternOp::WeekdayText { width, standalone } => {
                    let names = if standalone {
                        self.locale
                            .metadata
                            .weekday_standalone
                            .as_ref()
                            .unwrap_or(&self.locale.metadata.weekday)
                    } else {
                        &self.locale.metadata.weekday
                    };
                    if let Some(name) = names.get(width).get(usize::from(civil.weekday)) {
                        out.push_str(name);
                    } else {
                        let _ = write!(out, "{}", civil.weekday);
                    }
                }
                PatternOp::EraText { width } => {
                    let era = view.era();
                    if let Some(name) = self.calendar.names.era.get(width).get(era) {
                        out.push_str(name);
                    } else {
                        out.push_str(era);
                    }
                }
                PatternOp::HourNumeric { cycle } => {
                    self.numbers.write_numeric_with(
                        adjust_hour(civil.hour, cycle),
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?;
                }
                PatternOp::HourTwoDigit { cycle } => {
                    self.numbers.write_two_digit_with(
                        adjust_hour(civil.hour, cycle),
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?;
                }
                PatternOp::MinuteNumeric => {
                    self.numbers.write_numeric_with(
                        i32::from(civil.minute),
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?;
                }
                PatternOp::MinuteTwoDigit => {
                    self.numbers.write_two_digit_with(
                        i32::from(civil.minute),
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?;
                }
                PatternOp::SecondNumeric => {
                    self.numbers.write_numeric_with(
                        i32::from(civil.second),
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?;
                }
                PatternOp::SecondTwoDigit => {
                    self.numbers.write_two_digit_with(
                        i32::from(civil.second),
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?;
                }
                PatternOp::FractionalSecond { divisor } => {
                    let value = (civil.nanosecond / 1_000_000) / divisor;
                    self.numbers.write_fractional(value, out)?;
                }
                PatternOp::AmPm => {
                    out.push_str(if civil.hour < 12 {
                        &self.locale.metadata.am
                    } else {
                        &self.locale.metadata.pm
                    });
                }
                PatternOp::DayPeriod {
                    width,
                    zero_minute,
                    zero_second,
                    zero_nano,
                } => {
                    let mut dp_civil = civil;
                    if zero_minute {
                        dp_civil.minute = 0;
                    }
                    if zero_second {
                        dp_civil.second = 0;
                    }
                    if zero_nano {
                        dp_civil.nanosecond = 0;
                    }
                    out.push_str(day_period_str(&self.locale.metadata, dp_civil, width));
                }
                PatternOp::TimeZoneName { width } => {
                    if let Some(name) =
                        self.resolve_time_zone_name(zone, width, offset.in_dst, epoch_nanoseconds)
                    {
                        out.push_str(name);
                    } else if let Some(offset_name) = self.offset_name(
                        config,
                        offset.seconds,
                        matches!(
                            width,
                            ZoneWidth::Long | ZoneWidth::LongGeneric | ZoneWidth::LongOffset
                        ),
                    )? {
                        out.push_str(&offset_name);
                    } else {
                        out.push_str(zone.identifier());
                    }
                }
                PatternOp::RelatedYear => match view.related_year() {
                    Some(year) => self.numbers.write_numeric_with(
                        year,
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?,
                    None => {
                        let nan = self.numbers.format_nan(&self.locale, res_locale, num_sys)?;
                        out.push_str(&nan);
                    }
                },
                PatternOp::YearName => {
                    let name = self.calendar.names.year_names.as_ref().and_then(|names| {
                        view.year_name()
                            .and_then(|index| names.get(usize::from(index)))
                    });
                    match name {
                        Some(name) => out.push_str(name),
                        None => self.numbers.write_numeric_with(
                            display_year(view.year())?,
                            &self.locale,
                            res_locale,
                            num_sys,
                            out,
                        )?,
                    }
                }
                PatternOp::EmptyField { .. } => {}
                PatternOp::Unknown { start, len } => {
                    let _ = write!(out, "{}:{epoch_nanoseconds}", compiled.literal(start, len));
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn format_compiled_to_parts(
        &self,
        config: &Configuration,
        compiled: &CompiledPattern,
        civil: CivilDateTime,
        view: CalendarView<'_>,
        offset: TimeZoneOffset,
        epoch_nanoseconds: i128,
        zone: &TimeZone,
    ) -> Result<Vec<Part>, Error> {
        let res_locale = config.snapshot.resolution.locale.as_str();
        let num_sys = config.snapshot.resolution.numbering_system.as_str();
        let mut result = Vec::with_capacity(compiled.ops.len());
        for &op in &compiled.ops {
            let (kind, value) = match op {
                PatternOp::Literal { start, len } => {
                    (PartKind::Literal, compiled.literal(start, len).to_owned())
                }
                PatternOp::YearNumeric => (
                    PartKind::Year,
                    self.numbers.numeric_with(
                        display_year(view.year())?,
                        &self.locale,
                        res_locale,
                        num_sys,
                    )?,
                ),
                PatternOp::YearTwoDigit => (
                    PartKind::Year,
                    self.numbers.two_digit_with(
                        display_year(view.year())?,
                        &self.locale,
                        res_locale,
                        num_sys,
                    )?,
                ),
                PatternOp::MonthNumeric => {
                    let month = view.month_1based();
                    let mut text =
                        self.numbers
                            .numeric_with(month, &self.locale, res_locale, num_sys)?;
                    if view.is_leap_month()
                        && let Some(patterns) = &self.calendar.names.leap_month_patterns
                    {
                        text = patterns.numeric.replacen("{0}", &text, 1);
                    }
                    (PartKind::Month, text)
                }
                PatternOp::MonthTwoDigit => {
                    let month = view.month_1based();
                    let mut text =
                        self.numbers
                            .two_digit_with(month, &self.locale, res_locale, num_sys)?;
                    if view.is_leap_month()
                        && let Some(patterns) = &self.calendar.names.leap_month_patterns
                    {
                        text = patterns.numeric.replacen("{0}", &text, 1);
                    }
                    (PartKind::Month, text)
                }
                PatternOp::MonthText { width, standalone } => {
                    let month = view.month_1based();
                    let names = if standalone {
                        self.calendar
                            .names
                            .month_standalone
                            .as_ref()
                            .unwrap_or(&self.calendar.names.month)
                    } else {
                        &self.calendar.names.month
                    };
                    let mut text = names
                        .get(width)
                        .get(view.month_name_index(month))
                        .cloned()
                        .unwrap_or_else(|| month.to_string());
                    if view.is_leap_month()
                        && let Some(patterns) = &self.calendar.names.leap_month_patterns
                    {
                        let leap_pattern = if standalone {
                            patterns.standalone.get(width)
                        } else {
                            patterns.format.get(width)
                        };
                        text = leap_pattern.replacen("{0}", &text, 1);
                    }
                    (PartKind::Month, text)
                }
                PatternOp::DayNumeric => (
                    PartKind::Day,
                    self.numbers.numeric_with(
                        i32::from(view.day()),
                        &self.locale,
                        res_locale,
                        num_sys,
                    )?,
                ),
                PatternOp::DayTwoDigit => (
                    PartKind::Day,
                    self.numbers.two_digit_with(
                        i32::from(view.day()),
                        &self.locale,
                        res_locale,
                        num_sys,
                    )?,
                ),
                PatternOp::WeekdayText { width, standalone } => {
                    let names = if standalone {
                        self.locale
                            .metadata
                            .weekday_standalone
                            .as_ref()
                            .unwrap_or(&self.locale.metadata.weekday)
                    } else {
                        &self.locale.metadata.weekday
                    };
                    let text = names
                        .get(width)
                        .get(usize::from(civil.weekday))
                        .cloned()
                        .unwrap_or_else(|| civil.weekday.to_string());
                    (PartKind::Weekday, text)
                }
                PatternOp::EraText { width } => {
                    let era = view.era();
                    let text = self
                        .calendar
                        .names
                        .era
                        .get(width)
                        .get(era)
                        .cloned()
                        .unwrap_or_else(|| era.to_owned());
                    (PartKind::Era, text)
                }
                PatternOp::HourNumeric { cycle } => (
                    PartKind::Hour,
                    self.numbers.numeric_with(
                        adjust_hour(civil.hour, cycle),
                        &self.locale,
                        res_locale,
                        num_sys,
                    )?,
                ),
                PatternOp::HourTwoDigit { cycle } => (
                    PartKind::Hour,
                    self.numbers.two_digit_with(
                        adjust_hour(civil.hour, cycle),
                        &self.locale,
                        res_locale,
                        num_sys,
                    )?,
                ),
                PatternOp::MinuteNumeric => (
                    PartKind::Minute,
                    self.numbers.numeric_with(
                        i32::from(civil.minute),
                        &self.locale,
                        res_locale,
                        num_sys,
                    )?,
                ),
                PatternOp::MinuteTwoDigit => (
                    PartKind::Minute,
                    self.numbers.two_digit_with(
                        i32::from(civil.minute),
                        &self.locale,
                        res_locale,
                        num_sys,
                    )?,
                ),
                PatternOp::SecondNumeric => (
                    PartKind::Second,
                    self.numbers.numeric_with(
                        i32::from(civil.second),
                        &self.locale,
                        res_locale,
                        num_sys,
                    )?,
                ),
                PatternOp::SecondTwoDigit => (
                    PartKind::Second,
                    self.numbers.two_digit_with(
                        i32::from(civil.second),
                        &self.locale,
                        res_locale,
                        num_sys,
                    )?,
                ),
                PatternOp::FractionalSecond { divisor } => {
                    let value = (civil.nanosecond / 1_000_000) / divisor;
                    (PartKind::FractionalSecond, self.numbers.fractional(value)?)
                }
                PatternOp::AmPm => (
                    PartKind::DayPeriod,
                    if civil.hour < 12 {
                        self.locale.metadata.am.clone()
                    } else {
                        self.locale.metadata.pm.clone()
                    },
                ),
                PatternOp::DayPeriod {
                    width,
                    zero_minute,
                    zero_second,
                    zero_nano,
                } => {
                    let mut dp_civil = civil;
                    if zero_minute {
                        dp_civil.minute = 0;
                    }
                    if zero_second {
                        dp_civil.second = 0;
                    }
                    if zero_nano {
                        dp_civil.nanosecond = 0;
                    }
                    (
                        PartKind::DayPeriod,
                        day_period_str(&self.locale.metadata, dp_civil, width).to_owned(),
                    )
                }
                PatternOp::TimeZoneName { width } => {
                    let value = if let Some(name) =
                        self.resolve_time_zone_name(zone, width, offset.in_dst, epoch_nanoseconds)
                    {
                        name.to_owned()
                    } else {
                        self.offset_name(
                            config,
                            offset.seconds,
                            matches!(
                                width,
                                ZoneWidth::Long | ZoneWidth::LongGeneric | ZoneWidth::LongOffset
                            ),
                        )?
                        .unwrap_or_else(|| zone.identifier().to_owned())
                    };
                    (PartKind::TimeZoneName, value)
                }
                PatternOp::RelatedYear => (
                    PartKind::RelatedYear,
                    match view.related_year() {
                        Some(year) => {
                            self.numbers
                                .numeric_with(year, &self.locale, res_locale, num_sys)?
                        }
                        None => self.numbers.format_nan(&self.locale, res_locale, num_sys)?,
                    },
                ),
                PatternOp::YearName => {
                    let name = self.calendar.names.year_names.as_ref().and_then(|names| {
                        view.year_name()
                            .and_then(|index| names.get(usize::from(index)))
                    });
                    let value = match name {
                        Some(name) => name.clone(),
                        None => self.numbers.numeric_with(
                            display_year(view.year())?,
                            &self.locale,
                            res_locale,
                            num_sys,
                        )?,
                    };
                    (PartKind::YearName, value)
                }
                PatternOp::EmptyField { kind } => (kind, String::new()),
                PatternOp::Unknown { start, len } => (
                    PartKind::Unknown,
                    format!("{}:{epoch_nanoseconds}", compiled.literal(start, len)),
                ),
            };
            result.push(Part {
                kind,
                value,
                source: None,
            });
        }
        Ok(result)
    }

    pub fn pattern_to_string(
        &self,
        config: &Configuration,
        profile: &Profile,
        pattern: &str,
        context: &str,
        local: &LocalTime,
        zone: &TimeZone,
        format: Components,
    ) -> Result<String, Error> {
        let mut out = String::with_capacity(pattern.len().max(32));
        self.append_pattern_to_string(
            config, profile, pattern, context, local, zone, format, &mut out,
        )?;
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    fn append_pattern_to_string(
        &self,
        config: &Configuration,
        profile: &Profile,
        pattern: &str,
        context: &str,
        local: &LocalTime,
        zone: &TimeZone,
        format: Components,
        out: &mut String,
    ) -> Result<(), Error> {
        let civil = local.civil;
        let fields = &local.fields;
        let TimeZoneOffset {
            seconds: offset_seconds,
            in_dst,
        } = local.offset;
        let res_locale = config.snapshot.resolution.locale.as_str();
        let num_sys = config.snapshot.resolution.numbering_system.as_str();
        let (standalone_month, standalone_weekday) = standalone_flags(context, format)?;
        for_each_token(pattern, |part| {
            match part {
                Token::Literal(value) => out.push_str(value),
                Token::Field("fractionalSecondDigits") => {
                    let digits = format
                        .fractional_second_digits
                        .ok_or(Error::InvalidPattern)?;
                    let value =
                        (civil.nanosecond / 1_000_000) / 10u32.pow(3 - u32::from(u8::from(digits)));
                    self.numbers.write_fractional(value, out)?;
                }
                Token::Field("dayPeriod") => {
                    out.push_str(day_period_with_format(
                        &self.locale.metadata,
                        civil,
                        format.day_period.unwrap_or(TextWidth::Short),
                        format,
                    ));
                }
                Token::Field("ampm") => {
                    out.push_str(if civil.hour < 12 {
                        &self.locale.metadata.am
                    } else {
                        &self.locale.metadata.pm
                    });
                }
                Token::Field("timeZoneName") => {
                    let width = format.time_zone_name.unwrap_or(ZoneWidth::Short);
                    if let Some(name) =
                        self.resolve_time_zone_name(zone, width, in_dst, local.epoch_nanoseconds)
                    {
                        out.push_str(name);
                    } else if let Some(offset_name) = self.offset_name(
                        config,
                        offset_seconds,
                        matches!(
                            width,
                            ZoneWidth::Long | ZoneWidth::LongGeneric | ZoneWidth::LongOffset
                        ),
                    )? {
                        out.push_str(&offset_name);
                    } else {
                        out.push_str(zone.identifier());
                    }
                }
                Token::Field("relatedYear") => match fields.related_year {
                    Some(year) => self.numbers.write_numeric_with(
                        year,
                        &self.locale,
                        res_locale,
                        num_sys,
                        out,
                    )?,
                    None => {
                        let nan = self.numbers.format_nan(&self.locale, res_locale, num_sys)?;
                        out.push_str(&nan);
                    }
                },
                Token::Field("yearName") => {
                    let name = self.calendar.names.year_names.as_ref().and_then(|names| {
                        fields
                            .year_name
                            .and_then(|index| names.get(usize::from(index)))
                    });
                    match name {
                        Some(name) => out.push_str(name),
                        None => self.numbers.write_numeric_with(
                            display_year(fields.year)?,
                            &self.locale,
                            res_locale,
                            num_sys,
                            out,
                        )?,
                    }
                }
                Token::Field(name) => {
                    let (field, value) = match name {
                        "weekday" => (Field::Weekday, i32::from(civil.weekday)),
                        "era" => (Field::Era, 0),
                        "year" => (Field::Year, display_year(fields.year)?),
                        "month" => (
                            Field::Month,
                            i32::from(fields.month_number.unwrap_or(fields.month)) + 1,
                        ),
                        "day" => (Field::Day, i32::from(fields.day)),
                        "hour" => (
                            Field::Hour,
                            adjust_hour(civil.hour, profile.hour_cycle.unwrap_or(HourCycle::H23)),
                        ),
                        "minute" => (Field::Minute, i32::from(civil.minute)),
                        "second" => (Field::Second, i32::from(civil.second)),
                        _ => {
                            let _ = write!(out, "{name}:{}", local.epoch_nanoseconds);
                            return Ok(());
                        }
                    };
                    let width = format.get(field);
                    if field == Field::Month && fields.leap_month == Some(true) {
                        if let Some(patterns) = &self.calendar.names.leap_month_patterns {
                            let mut text = String::with_capacity(16);
                            self.write_field_value(
                                config,
                                field,
                                width,
                                value,
                                fields,
                                standalone_month,
                                standalone_weekday,
                                &mut text,
                            )?;
                            let leap_pattern = match width {
                                Some(Value::Width(Width::Numeric | Width::TwoDigit)) => {
                                    &patterns.numeric
                                }
                                Some(Value::Width(width)) => {
                                    let width = match width {
                                        Width::Narrow => TextWidth::Narrow,
                                        Width::Short => TextWidth::Short,
                                        _ => TextWidth::Long,
                                    };
                                    if standalone_month {
                                        patterns.standalone.get(width)
                                    } else {
                                        patterns.format.get(width)
                                    }
                                }
                                _ => return Err(Error::InvalidPattern),
                            };
                            out.push_str(&leap_pattern.replacen("{0}", &text, 1));
                            return Ok(());
                        }
                    }
                    self.write_field_value(
                        config,
                        field,
                        width,
                        value,
                        fields,
                        standalone_month,
                        standalone_weekday,
                        out,
                    )?;
                }
            }
            Ok(())
        })?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn write_field_value(
        &self,
        config: &Configuration,
        field: Field,
        width: Option<Value>,
        value: i32,
        fields: &CalendarFields,
        standalone_month: bool,
        standalone_weekday: bool,
        out: &mut String,
    ) -> Result<(), Error> {
        let res_locale = config.snapshot.resolution.locale.as_str();
        let num_sys = config.snapshot.resolution.numbering_system.as_str();
        match width {
            Some(Value::Width(Width::Numeric)) => {
                self.numbers
                    .write_numeric_with(value, &self.locale, res_locale, num_sys, out)?
            }
            Some(Value::Width(Width::TwoDigit)) => {
                self.numbers
                    .write_two_digit_with(value, &self.locale, res_locale, num_sys, out)?
            }
            Some(Value::Width(width)) => {
                let width = match width {
                    Width::Narrow => TextWidth::Narrow,
                    Width::Short => TextWidth::Short,
                    _ => TextWidth::Long,
                };
                let localized = match field {
                    Field::Era => self.calendar.names.era.get(width).get(&fields.era),
                    Field::Month => {
                        let names = if standalone_month {
                            self.calendar
                                .names
                                .month_standalone
                                .as_ref()
                                .unwrap_or(&self.calendar.names.month)
                        } else {
                            &self.calendar.names.month
                        };
                        names.get(width).get(
                            fields
                                .month_name_index
                                .map(usize::from)
                                .unwrap_or_else(|| (value - 1) as usize),
                        )
                    }
                    _ => {
                        let names = if standalone_weekday {
                            self.locale
                                .metadata
                                .weekday_standalone
                                .as_ref()
                                .unwrap_or(&self.locale.metadata.weekday)
                        } else {
                            &self.locale.metadata.weekday
                        };
                        names.get(width).get(value as usize)
                    }
                };
                if let Some(name) = localized {
                    out.push_str(name);
                } else if field == Field::Era {
                    out.push_str(&fields.era);
                } else {
                    let _ = write!(out, "{value}");
                }
            }
            _ => {}
        }
        Ok(())
    }

    // ECMA-402 §11.5.11. https://tc39.es/ecma402/#sec-tolocaltime
    pub fn local_time(
        &self,
        zones: &TimeZoneSnapshot,
        zone: &TimeZone,
        epoch_nanoseconds: i128,
        plain: bool,
    ) -> Result<LocalTime, Error> {
        let plain_zone = if plain {
            Some(zones.resolve("+00:00")?)
        } else {
            None
        };
        let (civil, offset) =
            zones.local_time(plain_zone.as_ref().unwrap_or(zone), epoch_nanoseconds)?;
        let milliseconds = epoch_nanoseconds
            .checked_add(i128::from(offset.seconds) * 1_000_000_000)
            .ok_or(Error::InvalidDate)?
            .div_euclid(1_000_000);
        let fields = self
            .provider
            .date_from_time(i64::try_from(milliseconds).map_err(|_| Error::InvalidDate)?)?;
        Ok(LocalTime {
            epoch_nanoseconds,
            civil,
            fields,
            offset,
        })
    }

    // ECMA-402 §11.5.4. https://tc39.es/ecma402/#sec-formatdatetimepattern
    pub fn pattern(
        &self,
        config: &Configuration,
        profile: &Profile,
        pattern: &str,
        context: &str,
        local: &LocalTime,
        zone: &TimeZone,
        format: Components,
    ) -> Result<Vec<Part>, Error> {
        let civil = local.civil;
        let fields = &local.fields;
        let TimeZoneOffset {
            seconds: offset_seconds,
            in_dst,
        } = local.offset;
        let res_locale = config.snapshot.resolution.locale.as_str();
        let num_sys = config.snapshot.resolution.numbering_system.as_str();
        let (standalone_month, standalone_weekday) = standalone_flags(context, format)?;
        let mut result = Vec::new();
        for_each_token(pattern, |part| {
            let (kind, value) = match part {
                // ECMA-402 §11.5.4 step 15.b preserves the CLDR literal verbatim.
                // The pinned hanidec test expects ASCII space before AM. CLDR uses U+202F.
                // https://github.com/tc39/test262/issues/3711
                Token::Literal(value) => (PartKind::Literal, value.into()),
                Token::Field("fractionalSecondDigits") => {
                    // ECMA-402 §11.5.4 step 15.c truncates local milliseconds.
                    let digits = format
                        .fractional_second_digits
                        .ok_or(Error::InvalidPattern)?;
                    let value =
                        (civil.nanosecond / 1_000_000) / 10u32.pow(3 - u32::from(u8::from(digits)));
                    (PartKind::FractionalSecond, self.numbers.fractional(value)?)
                }
                // ECMA-402 §11.5.4 step 15.d selects the localized day period.
                // https://tc39.es/ecma402/#sec-formatdatetimepattern
                Token::Field("dayPeriod") => (
                    PartKind::DayPeriod,
                    day_period_with_format(
                        &self.locale.metadata,
                        civil,
                        format.day_period.unwrap_or(TextWidth::Short),
                        format,
                    )
                    .to_owned(),
                ),
                // ECMA-402 §11.5.4 step 15.g selects AM or PM from the local hour.
                // https://tc39.es/ecma402/#sec-formatdatetimepattern
                Token::Field("ampm") => (
                    PartKind::DayPeriod,
                    if civil.hour < 12 {
                        self.locale.metadata.am.clone()
                    } else {
                        self.locale.metadata.pm.clone()
                    },
                ),
                Token::Field("timeZoneName") => {
                    let width = format.time_zone_name.unwrap_or(ZoneWidth::Short);
                    let value = if let Some(name) =
                        self.resolve_time_zone_name(zone, width, in_dst, local.epoch_nanoseconds)
                    {
                        name.to_owned()
                    } else {
                        // ECMA-402 §11.5.4 step 15.e.iv falls back to [[TimeZone]].
                        // https://tc39.es/ecma402/#sec-formatdatetimepattern
                        self.offset_name(
                            config,
                            offset_seconds,
                            matches!(
                                width,
                                ZoneWidth::Long | ZoneWidth::LongGeneric | ZoneWidth::LongOffset
                            ),
                        )?
                        .unwrap_or_else(|| zone.identifier().to_owned())
                    };
                    (PartKind::TimeZoneName, value)
                }
                // ECMA-402 §11.5.4 step 15.h formats the related year.
                // https://tc39.es/ecma402/#sec-formatdatetimepattern
                Token::Field("relatedYear") => (
                    PartKind::RelatedYear,
                    match fields.related_year {
                        Some(year) => {
                            self.numbers
                                .numeric_with(year, &self.locale, res_locale, num_sys)?
                        }
                        None => self.numbers.format_nan(&self.locale, res_locale, num_sys)?,
                    },
                ),
                Token::Field("yearName") => {
                    // ECMA-402 §11.5.4 step 15.i requires a string. LDML uses
                    // the numeric year when the cyclic label is missing.
                    // https://tc39.es/ecma402/#sec-formatdatetimepattern
                    // https://unicode.org/reports/tr35/tr35-dates.html#Date_Field_Symbol_Table
                    let name = self.calendar.names.year_names.as_ref().and_then(|names| {
                        fields
                            .year_name
                            .and_then(|index| names.get(usize::from(index)))
                    });
                    let value = match name {
                        Some(name) => name.clone(),
                        None => self.numbers.numeric_with(
                            display_year(fields.year)?,
                            &self.locale,
                            res_locale,
                            num_sys,
                        )?,
                    };
                    (PartKind::YearName, value)
                }
                Token::Field(name) => {
                    let (field, kind, value) = match name {
                        "weekday" => (Field::Weekday, PartKind::Weekday, i32::from(civil.weekday)),
                        "era" => (Field::Era, PartKind::Era, 0),
                        "year" => (Field::Year, PartKind::Year, display_year(fields.year)?),
                        "month" => (
                            Field::Month,
                            PartKind::Month,
                            i32::from(fields.month_number.unwrap_or(fields.month)) + 1,
                        ),
                        "day" => (Field::Day, PartKind::Day, i32::from(fields.day)),
                        "hour" => (
                            Field::Hour,
                            PartKind::Hour,
                            adjust_hour(civil.hour, profile.hour_cycle.unwrap_or(HourCycle::H23)),
                        ),
                        "minute" => (Field::Minute, PartKind::Minute, i32::from(civil.minute)),
                        "second" => (Field::Second, PartKind::Second, i32::from(civil.second)),
                        _ => {
                            // ECMA-402 §11.5.4, step 15.j.
                            result.push(Part {
                                kind: PartKind::Unknown,
                                value: format!("{name}:{}", local.epoch_nanoseconds),
                                source: None,
                            });
                            return Ok(());
                        }
                    };
                    let width = format.get(field);
                    let mut text = match width {
                        Some(Value::Width(Width::Numeric)) => {
                            self.numbers
                                .numeric_with(value, &self.locale, res_locale, num_sys)?
                        }
                        Some(Value::Width(Width::TwoDigit)) => {
                            self.numbers
                                .two_digit_with(value, &self.locale, res_locale, num_sys)?
                        }
                        Some(Value::Width(width)) => {
                            let width = match width {
                                Width::Narrow => TextWidth::Narrow,
                                Width::Short => TextWidth::Short,
                                _ => TextWidth::Long,
                            };
                            match field {
                                Field::Era => self.calendar.names.era.get(width).get(&fields.era),
                                Field::Month => {
                                    let names = if standalone_month {
                                        self.calendar
                                            .names
                                            .month_standalone
                                            .as_ref()
                                            .unwrap_or(&self.calendar.names.month)
                                    } else {
                                        &self.calendar.names.month
                                    };
                                    names.get(width).get(
                                        fields
                                            .month_name_index
                                            .map(usize::from)
                                            .unwrap_or_else(|| (value - 1) as usize),
                                    )
                                }
                                _ => {
                                    let names = if standalone_weekday {
                                        self.locale
                                            .metadata
                                            .weekday_standalone
                                            .as_ref()
                                            .unwrap_or(&self.locale.metadata.weekday)
                                    } else {
                                        &self.locale.metadata.weekday
                                    };
                                    names.get(width).get(value as usize)
                                }
                            }
                            .cloned()
                            // ECMA-402 §11.5.4 step 15.f.x.i uses the field value
                            // when its localized representation is missing.
                            // https://tc39.es/ecma402/#sec-formatdatetimepattern
                            .unwrap_or_else(|| {
                                if field == Field::Era {
                                    fields.era.clone()
                                } else {
                                    value.to_string()
                                }
                            })
                        }
                        _ => String::new(),
                    };
                    if field == Field::Month && fields.leap_month == Some(true) {
                        if let Some(patterns) = &self.calendar.names.leap_month_patterns {
                            let pattern = match width {
                                Some(Value::Width(Width::Numeric | Width::TwoDigit)) => {
                                    &patterns.numeric
                                }
                                Some(Value::Width(width)) => {
                                    let width = match width {
                                        Width::Narrow => TextWidth::Narrow,
                                        Width::Short => TextWidth::Short,
                                        _ => TextWidth::Long,
                                    };
                                    if standalone_month {
                                        patterns.standalone.get(width)
                                    } else {
                                        patterns.format.get(width)
                                    }
                                }
                                _ => return Err(Error::InvalidPattern),
                            };
                            text = pattern.replacen("{0}", &text, 1);
                        }
                    }
                    (kind, text)
                }
            };
            result.push(Part {
                kind,
                value,
                source: None,
            });
            Ok(())
        })?;
        Ok(result)
    }

    // ECMA-402 §11.5.4 step 15.e.iv uses the localized time-zone representation.
    // Reuse the selected decimal digits and apply LDML short/long GMT widths.
    // https://tc39.es/ecma402/#sec-formatdatetimepattern
    // https://unicode.org/reports/tr35/tr35-dates.html#Time_Zone_Format_Terminology
    fn offset_name(
        &self,
        config: &Configuration,
        seconds: i32,
        long: bool,
    ) -> Result<Option<String>, Error> {
        let res_locale = config.snapshot.resolution.locale.as_str();
        let num_sys = config.snapshot.resolution.numbering_system.as_str();
        let absolute = seconds.unsigned_abs();
        let hours = absolute / 3600;
        let minute = absolute / 60 % 60;
        let second = absolute % 60;
        let gmt_format = &self.locale.metadata.gmt_format;
        let Some(pattern) = self
            .locale
            .metadata
            .hour_format
            .split(';')
            .nth(usize::from(seconds < 0))
        else {
            return Ok(None);
        };
        let Some(hour_end) = pattern.rfind('H').map(|index| index + 1) else {
            return Ok(None);
        };
        let minute_start = pattern.find('m');
        if !gmt_format.contains("{0}")
            || (long || minute != 0 || second != 0) && minute_start.is_none()
            || minute_start.is_some_and(|start| start < hour_end)
        {
            return Ok(None);
        }
        let mut pattern = pattern.to_owned();
        if let Some(start) = minute_start {
            let end = start
                + pattern[start..]
                    .bytes()
                    .take_while(|value| *value == b'm')
                    .count();
            if second != 0 {
                let seconds_pattern = format!("{}ss", &pattern[hour_end..start]);
                pattern.insert_str(end, &seconds_pattern);
            } else if !long && minute == 0 {
                pattern.replace_range(hour_end..end, "");
            }
        }
        let formatted_hours = if long {
            self.numbers
                .two_digit_with(hours as i32, &self.locale, res_locale, num_sys)?
        } else {
            self.numbers
                .numeric_with(hours as i32, &self.locale, res_locale, num_sys)?
        };
        let mut value = replace_run(&pattern, 'H', &formatted_hours);
        if long || minute != 0 || second != 0 {
            value = replace_run(
                &value,
                'm',
                &self
                    .numbers
                    .two_digit_with(minute as i32, &self.locale, res_locale, num_sys)?,
            );
        }
        if second != 0 {
            value = replace_run(
                &value,
                's',
                &self
                    .numbers
                    .two_digit_with(second as i32, &self.locale, res_locale, num_sys)?,
            );
        }
        Ok(Some(
            gmt_format
                .replacen("{0}", &value, 1)
                .replace("\u{200e}\u{200e}", "\u{200e}")
                .replace("\u{200f}\u{200f}", "\u{200f}"),
        ))
    }
}
fn replace_run(pattern: &str, character: char, value: &str) -> String {
    let mut result = pattern.to_owned();
    if let Some(start) = pattern.find(character) {
        let length = pattern[start..]
            .chars()
            .take_while(|item| *item == character)
            .count();
        result.replace_range(start..start + length, value);
    }
    result
}

fn day_period_str<'a>(metadata: &'a Metadata, civil: CivilDateTime, width: TextWidth) -> &'a str {
    let value = ((u32::from(civil.hour) * 60 + u32::from(civil.minute)) * 60
        + u32::from(civil.second))
        * 1000
        + civil.nanosecond / 1_000_000;
    let rules = metadata.day_period_rules.as_deref().unwrap_or(&[]);
    let rule = rules
        .iter()
        .find(|rule| rule.at == Some(value))
        .or_else(|| {
            rules.iter().find(|rule| match (rule.from, rule.before) {
                (Some(from), Some(before)) => {
                    if from < before {
                        value >= from && value < before
                    } else {
                        value >= from || value < before
                    }
                }
                _ => false,
            })
        });
    rule.and_then(|rule| {
        metadata
            .day_periods
            .as_ref()
            .and_then(|names| names.get(width).get(&rule.name))
    })
    .filter(|name| !name.is_empty())
    .map(String::as_str)
    .unwrap_or_else(|| {
        if civil.hour < 12 {
            metadata.am.as_str()
        } else {
            metadata.pm.as_str()
        }
    })
}

fn day_period_with_format<'a>(
    metadata: &'a Metadata,
    mut civil: CivilDateTime,
    width: TextWidth,
    format: Components,
) -> &'a str {
    if format.hour.is_some() {
        if format.minute.is_none() {
            civil.minute = 0;
        }
        if format.second.is_none() {
            civil.second = 0;
        }
        if format.fractional_second_digits.is_none() {
            civil.nanosecond = 0;
        }
    }
    day_period_str(metadata, civil, width)
}

// ECMA-402 §11.5.12: calendar fields and civil time from the resolved offset.
// https://tc39.es/ecma402/#sec-datetimeformat-tolocaltime-records
pub struct LocalTime {
    pub epoch_nanoseconds: i128,
    pub civil: CivilDateTime,
    pub fields: CalendarFields,
    pub offset: TimeZoneOffset,
}

fn find_different_field_for_locale(
    locale: &LocaleData,
    compiled: &CompiledPattern,
    profile: &Profile,
    first_civil: CivilDateTime,
    first_view: CalendarView<'_>,
    second_civil: CivilDateTime,
    second_view: CalendarView<'_>,
) -> Option<usize> {
    let last = usize::from(compiled.range_last_field?);
    (0..=last).find(|&index| {
        // Hidden day periods must not override an hour or minute interval.
        if index == 4 && !compiled.has_ampm {
            return false;
        }
        if index == 5 && !compiled.has_day_period {
            return false;
        }
        let equal = match index {
            0 => first_view.era() == second_view.era(),
            1 => first_view.year() == second_view.year(),
            2 => first_view.month_0based() == second_view.month_0based(),
            3 => first_view.day() == second_view.day(),
            4 => (first_civil.hour < 12) == (second_civil.hour < 12),
            5 => {
                // Step 15.d.iii compares localized stand-alone periods too.
                let width = profile.components.day_period.unwrap_or(TextWidth::Short);
                day_period_with_format(&locale.metadata, first_civil, width, profile.components)
                    == day_period_with_format(
                        &locale.metadata,
                        second_civil,
                        width,
                        profile.components,
                    )
            }
            6 => first_civil.hour == second_civil.hour,
            7 => first_civil.minute == second_civil.minute,
            8 => first_civil.second == second_civil.second,
            _ => {
                let divisor = 10u32.pow(
                    9 - u32::from(
                        profile
                            .components
                            .fractional_second_digits
                            .map(u8::from)
                            .unwrap_or(3),
                    ),
                );
                first_civil.nanosecond / divisor == second_civil.nanosecond / divisor
            }
        };
        !equal
    })
}

pub struct RangeSnapshot {
    locale: Arc<LocaleData>,
    calendar: Arc<CalendarLocale>,
}
impl RangeSnapshot {
    pub fn capture(registry: &Registry, config: &Configuration) -> Result<Self, Error> {
        let locale = registry.get(&config.snapshot.resolution.data_locale)?;
        let calendar = locale.calendar(&config.snapshot.resolution.calendar)?;
        Ok(Self { locale, calendar })
    }

    fn find_different_field(
        &self,
        compiled: &CompiledPattern,
        profile: &Profile,
        first_civil: CivilDateTime,
        first_view: CalendarView<'_>,
        second_civil: CivilDateTime,
        second_view: CalendarView<'_>,
    ) -> Option<usize> {
        find_different_field_for_locale(
            &self.locale,
            compiled,
            profile,
            first_civil,
            first_view,
            second_civil,
            second_view,
        )
    }

    // ECMA-402 §11.5.8 compares the local endpoints, then expands a range pattern.
    // https://tc39.es/ecma402/#sec-partitiondatetimerangepattern
    // Capture before endpoint callbacks; acquire rendering data after both conversions.
    pub fn format(
        &self,
        render: &RenderData,
        config: &Configuration,
        profile: &Profile,
        zone: &TimeZone,
        first: &LocalTime,
        second: &LocalTime,
    ) -> Result<Vec<Part>, Error> {
        // ECMA-402 §11.5.8 step 15 follows Table 6. The default row is fallback only.
        const FIELDS: [&str; 10] = [
            "era",
            "year",
            "month",
            "day",
            "ampm",
            "dayPeriod",
            "hour",
            "minute",
            "second",
            "fractionalSecondDigits",
        ];
        let compiled = profile.compiled()?;
        let different = self.find_different_field(
            compiled,
            profile,
            first.civil,
            CalendarView::Custom(&first.fields),
            second.civil,
            CalendarView::Custom(&second.fields),
        );
        // ECMA-402 §11.5.8 step 16 collapses equal ranges into shared parts.
        let Some(index) = different else {
            let mut parts = render.format_compiled_to_parts(
                config,
                compiled,
                first.civil,
                CalendarView::Custom(&first.fields),
                first.offset,
                first.epoch_nanoseconds,
                zone,
            )?;
            for part in &mut parts {
                part.source = Some(Source::Shared);
            }
            return Ok(parts);
        };
        let field = FIELDS[index];
        let range_patterns = profile.range_patterns()?;
        let selected = range_patterns
            .get(field)
            .filter(|selected| {
                // Some combined-style intervals contain only the time pattern.
                ![
                    "{era}",
                    "{year}",
                    "{relatedYear}",
                    "{yearName}",
                    "{month}",
                    "{day}",
                    "{weekday}",
                ]
                .iter()
                .any(|field| {
                    profile.pattern.contains(field)
                        && !selected.pattern_parts.iter().any(|part| {
                            matches!(part.pattern.as_str(), "{0}" | "{1}")
                                || part.pattern.contains(field)
                        })
                })
            })
            .or_else(|| range_patterns.get("default"));
        // Step 18.a uses the default only when no field interval applies.
        let fallback;
        let patterns = if let Some(selected) = selected {
            &selected.pattern_parts
        } else {
            fallback = pattern::split_fallback(self.calendar.interval_fallback());
            &fallback
        };
        let expanded = selected.and_then(|_| pattern::expand_fallback(patterns, &profile.pattern));
        let patterns = expanded.as_deref().unwrap_or(patterns);
        fn expand_part<'a>(pattern: &'a str, full: &'a str) -> &'a str {
            if matches!(pattern, "{0}" | "{1}") {
                full
            } else {
                pattern
            }
        }
        let context = patterns
            .iter()
            .map(|part| expand_part(&part.pattern, &profile.pattern))
            .collect::<String>();
        let mut format = profile.components;
        if let Some(selected) = selected {
            format.month_standalone = selected
                .components
                .month_standalone
                .or(format.month_standalone);
            format.weekday_standalone = selected
                .components
                .weekday_standalone
                .or(format.weekday_standalone);
            for field in Field::ALL {
                if selected.components.get(field).is_some() {
                    format.set_from(field, selected.components);
                }
            }
        }
        let mut result = Vec::new();
        // ECMA-402 §11.5.8 steps 19.a–f keep each record's source.
        // https://tc39.es/ecma402/#sec-partitiondatetimerangepattern
        for part in patterns {
            let pattern = expand_part(&part.pattern, &profile.pattern);
            if !pattern.contains('{') {
                result.push(Part {
                    kind: PartKind::Literal,
                    value: pattern.to_owned(),
                    source: Some(part.source),
                });
                continue;
            }
            let local = if part.source == Source::EndRange {
                second
            } else {
                first
            };
            let mut parts =
                render.pattern(config, profile, pattern, &context, local, zone, format)?;
            for item in &mut parts {
                item.source = Some(part.source);
            }
            result.extend(parts);
        }
        Ok(result)
    }
}

impl RenderData {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn format_gregorian_range_millis_into(
        &self,
        config: &Configuration,
        profile: &Profile,
        zone: &TimeZone,
        first_ms: i64,
        first_offset: TimeZoneOffset,
        second_ms: i64,
        second_offset: TimeZoneOffset,
        out: &mut String,
    ) -> Result<(), Error> {
        let compiled = profile.compiled()?;
        let first_local_ms = first_ms
            .checked_add(i64::from(first_offset.seconds) * 1_000)
            .ok_or(Error::InvalidDate)?;
        let second_local_ms = second_ms
            .checked_add(i64::from(second_offset.seconds) * 1_000)
            .ok_or(Error::InvalidDate)?;
        let first_civil = CivilDateTime::from_epoch_millis(first_local_ms)?;
        let second_civil = CivilDateTime::from_epoch_millis(second_local_ms)?;
        let first_ns = i128::from(first_ms) * 1_000_000;
        let second_ns = i128::from(second_ms) * 1_000_000;
        let different = find_different_field_for_locale(
            self.locale(),
            compiled,
            profile,
            first_civil,
            CalendarView::Gregorian(first_civil),
            second_civil,
            CalendarView::Gregorian(second_civil),
        );
        let Some(index) = different else {
            return self.append_compiled_to_string(
                config,
                compiled,
                first_civil,
                CalendarView::Gregorian(first_civil),
                first_offset,
                first_ns,
                zone,
                out,
            );
        };
        let compiled_ranges = profile.compiled_ranges(self.calendar())?;
        let entry = &compiled_ranges.entries[index];
        for part in &entry.parts {
            match part {
                CompiledRangePart::Literal { text, .. } => out.push_str(text),
                CompiledRangePart::Compiled { pattern, source } => {
                    let (civil, offset, ns) = if *source == Source::EndRange {
                        (second_civil, second_offset, second_ns)
                    } else {
                        (first_civil, first_offset, first_ns)
                    };
                    self.append_compiled_to_string(
                        config,
                        pattern,
                        civil,
                        CalendarView::Gregorian(civil),
                        offset,
                        ns,
                        zone,
                        out,
                    )?;
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn format_gregorian_range_millis_to_parts(
        &self,
        config: &Configuration,
        profile: &Profile,
        zone: &TimeZone,
        first_ms: i64,
        first_offset: TimeZoneOffset,
        second_ms: i64,
        second_offset: TimeZoneOffset,
    ) -> Result<Vec<Part>, Error> {
        let compiled = profile.compiled()?;
        let first_local_ms = first_ms
            .checked_add(i64::from(first_offset.seconds) * 1_000)
            .ok_or(Error::InvalidDate)?;
        let second_local_ms = second_ms
            .checked_add(i64::from(second_offset.seconds) * 1_000)
            .ok_or(Error::InvalidDate)?;
        let first_civil = CivilDateTime::from_epoch_millis(first_local_ms)?;
        let second_civil = CivilDateTime::from_epoch_millis(second_local_ms)?;
        let first_ns = i128::from(first_ms) * 1_000_000;
        let second_ns = i128::from(second_ms) * 1_000_000;
        let different = find_different_field_for_locale(
            self.locale(),
            compiled,
            profile,
            first_civil,
            CalendarView::Gregorian(first_civil),
            second_civil,
            CalendarView::Gregorian(second_civil),
        );
        let Some(index) = different else {
            let mut parts = self.format_compiled_to_parts(
                config,
                compiled,
                first_civil,
                CalendarView::Gregorian(first_civil),
                first_offset,
                first_ns,
                zone,
            )?;
            for part in &mut parts {
                part.source = Some(Source::Shared);
            }
            return Ok(parts);
        };
        let compiled_ranges = profile.compiled_ranges(self.calendar())?;
        let entry = &compiled_ranges.entries[index];
        let mut result = Vec::with_capacity(entry.parts.len() * 4);
        for part in &entry.parts {
            match part {
                CompiledRangePart::Literal { text, source } => result.push(Part {
                    kind: PartKind::Literal,
                    value: text.as_ref().to_owned(),
                    source: Some(*source),
                }),
                CompiledRangePart::Compiled { pattern, source } => {
                    let (civil, offset, ns) = if *source == Source::EndRange {
                        (second_civil, second_offset, second_ns)
                    } else {
                        (first_civil, first_offset, first_ns)
                    };
                    let mut parts = self.format_compiled_to_parts(
                        config,
                        pattern,
                        civil,
                        CalendarView::Gregorian(civil),
                        offset,
                        ns,
                        zone,
                    )?;
                    for item in &mut parts {
                        item.source = Some(*source);
                    }
                    result.extend(parts);
                }
            }
        }
        Ok(result)
    }
}

#[derive(Debug, Clone)]
pub(crate) enum CompiledRangePart {
    Literal {
        text: Box<str>,
        source: Source,
    },
    Compiled {
        pattern: CompiledPattern,
        source: Source,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct CompiledRangeEntry {
    pub(crate) parts: Box<[CompiledRangePart]>,
}

#[derive(Debug, Clone)]
pub(crate) struct CompiledRanges {
    pub(crate) entries: [CompiledRangeEntry; 10],
}

impl CompiledRanges {
    pub(crate) fn compile(profile: &Profile, calendar: &CalendarLocale) -> Result<Self, Error> {
        const FIELDS: [&str; 10] = [
            "era",
            "year",
            "month",
            "day",
            "ampm",
            "dayPeriod",
            "hour",
            "minute",
            "second",
            "fractionalSecondDigits",
        ];
        fn expand_part<'a>(pattern: &'a str, full: &'a str) -> &'a str {
            if matches!(pattern, "{0}" | "{1}") {
                full
            } else {
                pattern
            }
        }
        let range_patterns = profile.range_patterns()?;
        let fallback_parts = pattern::split_fallback(calendar.interval_fallback());
        let mut entries_vec = Vec::with_capacity(10);
        for field in FIELDS {
            let selected = range_patterns
                .get(field)
                .filter(|selected| {
                    ![
                        "{era}",
                        "{year}",
                        "{relatedYear}",
                        "{yearName}",
                        "{month}",
                        "{day}",
                        "{weekday}",
                    ]
                    .iter()
                    .any(|field| {
                        profile.pattern.contains(field)
                            && !selected.pattern_parts.iter().any(|part| {
                                matches!(part.pattern.as_str(), "{0}" | "{1}")
                                    || part.pattern.contains(field)
                            })
                    })
                })
                .or_else(|| range_patterns.get("default"));
            let patterns = if let Some(selected) = selected {
                &selected.pattern_parts
            } else {
                &fallback_parts
            };
            let expanded =
                selected.and_then(|_| pattern::expand_fallback(patterns, &profile.pattern));
            let patterns = expanded.as_deref().unwrap_or(patterns);
            let context = patterns
                .iter()
                .map(|part| expand_part(&part.pattern, &profile.pattern))
                .collect::<String>();
            let mut format = profile.components;
            if let Some(selected) = selected {
                format.month_standalone = selected
                    .components
                    .month_standalone
                    .or(format.month_standalone);
                format.weekday_standalone = selected
                    .components
                    .weekday_standalone
                    .or(format.weekday_standalone);
                for f in Field::ALL {
                    if selected.components.get(f).is_some() {
                        format.set_from(f, selected.components);
                    }
                }
            }
            let mut compiled_parts = Vec::with_capacity(patterns.len());
            for part in patterns {
                let pat = expand_part(&part.pattern, &profile.pattern);
                if !pat.contains('{') {
                    compiled_parts.push(CompiledRangePart::Literal {
                        text: pat.into(),
                        source: part.source,
                    });
                } else {
                    let compiled = CompiledPattern::compile_with_context(
                        pat,
                        &context,
                        format,
                        profile.hour_cycle,
                    )?;
                    compiled_parts.push(CompiledRangePart::Compiled {
                        pattern: compiled,
                        source: part.source,
                    });
                }
            }
            entries_vec.push(CompiledRangeEntry {
                parts: compiled_parts.into_boxed_slice(),
            });
        }
        let entries: [CompiledRangeEntry; 10] = entries_vec.try_into().expect("10 range fields");
        Ok(Self { entries })
    }
}
