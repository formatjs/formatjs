use crate::{
    Error,
    data::{CalendarLocale, HourCycle, LocaleData, Metadata},
    fields::{Components, Field, NumericWidth, Value, Width, ZoneWidth},
    matching::{self, RangeSource, Style},
    pattern::{Format, RangePattern},
    registry::{Registry, Resolution},
    render::{CompiledPattern, CompiledRanges},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    pub format_matcher: Option<String>,
    pub date_style: Option<String>,
    pub time_style: Option<String>,
}
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DateLocaleMode {
    All,
    Date,
    Time,
}
#[derive(Debug, Clone, Copy, Default)]
enum Matcher {
    Basic,
    #[default]
    BestFit,
}
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
pub enum Kind {
    Instant,
    PlainDateTime,
    PlainDate,
    PlainTime,
    PlainYearMonth,
    PlainMonthDay,
}
impl Kind {
    fn index(self) -> usize {
        match self {
            Self::Instant => 0,
            Self::PlainDateTime => 1,
            Self::PlainDate => 2,
            Self::PlainTime => 3,
            Self::PlainYearMonth => 4,
            Self::PlainMonthDay => 5,
        }
    }
}

#[derive(Debug, Clone)]
struct RangeHydration {
    locale: Arc<LocaleData>,
    calendar: Arc<CalendarLocale>,
    resolution_locale: String,
    numbering_system: String,
    source: RangeSource,
    requested: Components,
    components: Components,
    use12: bool,
}

#[derive(Debug, Clone)]
pub struct Profile {
    pub components: Components,
    pub hour_cycle: Option<HourCycle>,
    pub pattern: String,
    pub format: Format,
    compiled: OnceLock<Result<CompiledPattern, Error>>,
    range_patterns: OnceLock<Result<BTreeMap<String, RangePattern>, Error>>,
    compiled_ranges: OnceLock<Result<CompiledRanges, Error>>,
    range_hydration: RangeHydration,
}

impl Profile {
    pub(crate) fn compiled(&self) -> Result<&CompiledPattern, Error> {
        self.compiled
            .get_or_init(|| {
                CompiledPattern::compile(&self.pattern, self.components, self.hour_cycle)
            })
            .as_ref()
            .map_err(|error| *error)
    }

    pub(crate) fn compiled_ranges(
        &self,
        calendar: &CalendarLocale,
    ) -> Result<&CompiledRanges, Error> {
        self.compiled_ranges
            .get_or_init(|| CompiledRanges::compile(self, calendar))
            .as_ref()
            .map_err(|error| *error)
    }

    pub fn range_patterns(&self) -> Result<&BTreeMap<String, RangePattern>, Error> {
        self.range_patterns
            .get_or_init(|| self.compute_range_patterns())
            .as_ref()
            .map_err(|error| *error)
    }

    fn range_source(&self) -> &RangeSource {
        &self.range_hydration.source
    }

    fn compute_range_patterns(&self) -> Result<BTreeMap<String, RangePattern>, Error> {
        let hydration = &self.range_hydration;
        let (ranges, ranges12) = hydration.source.hydrate(&hydration.calendar)?;
        let mut range_patterns = if hydration.use12 { ranges12 } else { ranges };
        adjust_range_patterns(
            &mut range_patterns,
            &hydration.locale,
            &hydration.resolution_locale,
            &hydration.numbering_system,
            hydration.requested,
            hydration.components,
        )?;
        Ok(range_patterns)
    }
}

impl Serialize for Profile {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct SerializedProfile<'a> {
            #[serde(flatten)]
            components: Components,
            #[serde(skip_serializing_if = "Option::is_none")]
            hour_cycle: Option<HourCycle>,
            pattern: &'a str,
            range_patterns: &'a BTreeMap<String, RangePattern>,
            format: Format,
        }
        let range_patterns = self
            .range_patterns()
            .map_err(|error| serde::ser::Error::custom(format!("{error:?}")))?;
        let (fmt_ranges, fmt_ranges12) = self
            .range_hydration
            .source
            .hydrate(&self.range_hydration.calendar)
            .map_err(|error| serde::ser::Error::custom(format!("{error:?}")))?;
        let mut format = self.format.clone();
        format.range_patterns = fmt_ranges;
        format.range_patterns12 = fmt_ranges12;
        SerializedProfile {
            components: self.components,
            hour_cycle: self.hour_cycle,
            pattern: &self.pattern,
            range_patterns,
            format,
        }
        .serialize(serializer)
    }
}

pub struct Snapshot {
    pub locale: Arc<LocaleData>,
    pub calendar: Arc<CalendarLocale>,
    pub resolution: Resolution,
    components: Components,
    hour12: Option<bool>,
}

fn style(value: Option<&str>, name: &'static str) -> Result<Option<Style>, Error> {
    value
        .map(|value| match value {
            "full" => Ok(Style::Full),
            "long" => Ok(Style::Long),
            "medium" => Ok(Style::Medium),
            "short" => Ok(Style::Short),
            _ => Err(Error::InvalidOption(name)),
        })
        .transpose()
}
fn twelve(cycle: HourCycle) -> bool {
    matches!(cycle, HourCycle::H11 | HourCycle::H12)
}
// ECMA-402 §11.1.2 steps 15–17 use the retained locale-wide preferences.
// https://tc39.es/ecma402/#sec-createdatetimeformat
fn hour_cycle(resolved: Option<HourCycle>, data: &Metadata, hour12: Option<bool>) -> HourCycle {
    match hour12 {
        Some(true) => data
            .hour_cycle12
            .or_else(|| {
                data.hour_cycles
                    .iter()
                    .flatten()
                    .copied()
                    .find(|cycle| twelve(*cycle))
            })
            .unwrap_or(HourCycle::H12),
        Some(false) => data
            .hour_cycle24
            .or_else(|| {
                data.hour_cycles
                    .iter()
                    .flatten()
                    .copied()
                    .find(|cycle| !twelve(*cycle))
            })
            .unwrap_or(HourCycle::H23),
        None => resolved.unwrap_or(data.hour_cycle),
    }
}

impl Snapshot {
    pub fn capture(
        registry: &Registry,
        resolution: Resolution,
        components: Components,
    ) -> Result<Self, Error> {
        let locale = registry.get(&resolution.data_locale)?;
        Self::from_locale(locale, resolution, components)
    }

    pub(crate) fn from_locale(
        locale: Arc<LocaleData>,
        resolution: Resolution,
        mut components: Components,
    ) -> Result<Self, Error> {
        let calendar = locale.calendar(&resolution.calendar)?;
        let hour12 = components.hour12.take();
        Ok(Self {
            locale,
            calendar,
            resolution,
            components,
            hour12,
        })
    }

    pub fn select(self, options: &Options) -> Result<Configuration, Error> {
        self.select_with_date_locale(options, None)
    }

    pub(crate) fn select_with_date_locale(
        self,
        options: &Options,
        date_locale: Option<DateLocaleMode>,
    ) -> Result<Configuration, Error> {
        let matcher = match options.format_matcher.as_deref() {
            None | Some("best fit") => Matcher::BestFit,
            Some("basic") => Matcher::Basic,
            _ => return Err(Error::InvalidOption("formatMatcher")),
        };
        let date_style = style(options.date_style.as_deref(), "dateStyle")?;
        let time_style = style(options.time_style.as_deref(), "timeStyle")?;
        let cycle = hour_cycle(
            self.resolution.hour_cycle,
            &self.locale.metadata,
            self.hour12,
        );
        let mut requested = self.components;
        let styled = date_style.is_some() || time_style.is_some();
        let (format, range_source) = if styled {
            // ECMA-402 §11.1.2 steps 31.a and 31.e check components and select styles.
            // https://tc39.es/ecma402/#sec-createdatetimeformat
            if Field::ALL
                .into_iter()
                .any(|field| requested.get(field).is_some())
            {
                return Err(Error::StyleComponents);
            }
            matching::style_calendar(
                date_style,
                time_style,
                &self.calendar,
                time_style.map(|_| twelve(cycle)),
            )?
        } else {
            // ECMA-402 §11.1.2 steps 32.a–f check required fields before adding defaults.
            // https://tc39.es/ecma402/#sec-createdatetimeformat
            let has_date = [Field::Weekday, Field::Year, Field::Month, Field::Day]
                .into_iter()
                .any(|field| requested.get(field).is_some());
            let has_time = [
                Field::DayPeriod,
                Field::Hour,
                Field::Minute,
                Field::Second,
                Field::FractionalSecondDigits,
            ]
            .into_iter()
            .any(|field| requested.get(field).is_some());
            let needs_defaults = match date_locale {
                Some(DateLocaleMode::Date) => !has_date,
                Some(DateLocaleMode::Time) => !has_time,
                Some(DateLocaleMode::All) | None => !has_date && !has_time,
            };
            if needs_defaults {
                if !matches!(date_locale, Some(DateLocaleMode::Time)) {
                    requested.year = Some(NumericWidth::Numeric);
                    requested.month = Some(Width::Numeric);
                    requested.day = Some(NumericWidth::Numeric);
                }
                if matches!(
                    date_locale,
                    Some(DateLocaleMode::Time | DateLocaleMode::All)
                ) {
                    requested.hour = Some(NumericWidth::Numeric);
                    requested.minute = Some(NumericWidth::Numeric);
                    requested.second = Some(NumericWidth::Numeric);
                }
            }
            if requested.hour.is_some() || requested.minute.is_some() || requested.second.is_some()
            {
                requested.hour12 = Some(twelve(cycle));
            }
            // ECMA-402 §11.1.2 steps 32.g–h select from the resolved calendar.
            // https://tc39.es/ecma402/#sec-createdatetimeformat
            choose(matcher, requested, &self.calendar)?
        };
        let profile = Arc::new(make_profile(
            &self,
            format,
            range_source,
            requested,
            cycle,
            false,
        )?);
        Ok(Configuration {
            snapshot: self,
            matcher,
            date_style,
            time_style,
            cycle,
            main: profile,
            zoned_locale: false,
            temporal: std::array::from_fn(|_| OnceLock::new()),
        })
    }
}

fn choose(
    matcher: Matcher,
    options: Components,
    calendar: &CalendarLocale,
) -> Result<(Format, RangeSource), Error> {
    matching::match_calendar(options, calendar, matches!(matcher, Matcher::BestFit))
}

fn adjust_range_patterns(
    range_patterns: &mut BTreeMap<String, RangePattern>,
    locale: &LocaleData,
    resolution_locale: &str,
    numbering_system: &str,
    requested: Components,
    components: Components,
) -> Result<(), Error> {
    // CLDR matching adjusts textual date fields and 2-digit years; interval time widths stay independent.
    for (field, range) in range_patterns {
        if let (Some(requested), Some(selected)) =
            (components.time_zone_name, range.components.time_zone_name)
        {
            use ZoneWidth::*;
            let long = matches!(selected, Long | LongGeneric | LongOffset);
            range.components.time_zone_name = Some(match (requested, long) {
                (ShortGeneric | LongGeneric, true) => LongGeneric,
                (ShortGeneric | LongGeneric, false) => ShortGeneric,
                (ShortOffset | LongOffset, true) => LongOffset,
                (ShortOffset | LongOffset, false) => ShortOffset,
                (_, true) => Long,
                (_, false) => Short,
            });
        }
        if matches!(field.as_str(), "era" | "year" | "month" | "day") {
            range.components.time_zone_name = components.time_zone_name;
        }
        if let Some(digits) = requested.fractional_second_digits {
            range.components.fractional_second_digits = Some(digits);
            let separator = locale
                .numbers()?
                .decimal(resolution_locale, numbering_system)?;
            for part in &mut range.pattern_parts {
                if !part.pattern.contains("{fractionalSecondDigits}") {
                    part.pattern = part.pattern.replace(
                        "{second}",
                        &format!("{{second}}{separator}{{fractionalSecondDigits}}"),
                    );
                }
            }
        }
        if requested.day_period.is_some() {
            range.components.day_period = range.components.day_period.or(requested.day_period);
            for part in &mut range.pattern_parts {
                part.pattern = part.pattern.replace("{ampm}", "{dayPeriod}");
            }
        }
        if components.era == Some(crate::fields::TextWidth::Narrow) {
            range.components.era = components.era;
        } else if components.era == Some(crate::fields::TextWidth::Long)
            && range.components.era == Some(crate::fields::TextWidth::Short)
        {
            range.components.era = Some(crate::fields::TextWidth::Long);
        }
        if components.year == Some(crate::fields::NumericWidth::TwoDigit) {
            range.components.year = components.year;
        }
        for field in [Field::Weekday, Field::Month] {
            // Keep the interval's width when its weekday form differs from the single pattern.
            // https://unicode.org/reports/tr35/tr35-dates.html#Matching_Skeletons
            if field == Field::Weekday
                && range.components.weekday_standalone == Some(true)
                && components.weekday_standalone != Some(true)
            {
                continue;
            }
            if field == Field::Month
                && range
                    .components
                    .month
                    .map(Value::Width)
                    .is_some_and(Value::numeric)
            {
                continue;
            }
            if matches!(
                components.get(field),
                Some(Value::Width(Width::Narrow | Width::Short | Width::Long))
            ) {
                range.components.set_from(field, components);
            }
        }
        // Ranges with a time repeat the single date pattern, so its year width and its
        // 2-digit month and day apply. Date-only ranges keep the interval's numeric month and day.
        // https://unicode.org/reports/tr35/tr35-dates.html#intervalFormats
        if range.components.hour.is_some() {
            if range.components.year.is_some() && components.year.is_some() {
                range.components.year = components.year;
            }
            // With seconds ICU has no intervals and writes a shared date without 2-digit widths.
            if field != "default" || range.components.second.is_none() {
                for field in [Field::Month, Field::Day] {
                    if range.components.get(field).is_some_and(Value::numeric)
                        && components.get(field) == Some(Value::Width(Width::TwoDigit))
                    {
                        range.components.set_from(field, components);
                    }
                }
            }
        }
    }
    Ok(())
}

fn make_profile(
    snapshot: &Snapshot,
    format: Format,
    range_source: RangeSource,
    requested: Components,
    cycle: HourCycle,
    temporal: bool,
) -> Result<Profile, Error> {
    let mut components = format.components;
    components.hour12 = None;
    let use12 = components.hour.is_some() && twelve(cycle);
    let mut pattern = if use12 {
        format.pattern12.clone()
    } else {
        format.pattern.clone()
    };
    if requested.fractional_second_digits.is_some()
        && pattern.contains("{second}")
        && !pattern.contains("{fractionalSecondDigits}")
    {
        let separator = snapshot.locale.numbers()?.decimal(
            &snapshot.resolution.locale,
            &snapshot.resolution.numbering_system,
        )?;
        pattern = pattern.replacen(
            "{second}",
            &format!("{{second}}{separator}{{fractionalSecondDigits}}"),
            1,
        );
    }
    if requested.day_period.is_some() {
        pattern = pattern.replacen("{ampm}", "{dayPeriod}", 1);
    }
    // ECMA-402 §11.2.3.1 Table 5 ties period and precision fields to the pattern.
    // https://tc39.es/ecma402/#sec-datetimeformat-format-record
    if pattern.contains("{dayPeriod}") {
        components.day_period = requested.day_period.or(components.day_period);
    }
    if pattern.contains("{fractionalSecondDigits}") {
        components.fractional_second_digits = requested
            .fractional_second_digits
            .or(components.fractional_second_digits);
    }
    // ECMA-402 §11.1.2 step 34 exposes the cycle when the main format has an hour.
    // https://tc39.es/ecma402/#sec-createdatetimeformat
    let hour_cycle = if temporal || components.hour.is_some() {
        Some(cycle)
    } else {
        None
    };
    Ok(Profile {
        components,
        hour_cycle,
        pattern,
        format,
        compiled: OnceLock::new(),
        range_patterns: OnceLock::new(),
        compiled_ranges: OnceLock::new(),
        range_hydration: RangeHydration {
            locale: snapshot.locale.clone(),
            calendar: snapshot.calendar.clone(),
            resolution_locale: snapshot.resolution.locale.clone(),
            numbering_system: snapshot.resolution.numbering_system.clone(),
            source: range_source,
            requested,
            components,
            use12,
        },
    })
}

pub struct Configuration {
    pub snapshot: Snapshot,
    matcher: Matcher,
    pub date_style: Option<Style>,
    pub time_style: Option<Style>,
    cycle: HourCycle,
    main: Arc<Profile>,
    zoned_locale: bool,
    temporal: [OnceLock<Arc<Profile>>; 6],
}
impl Configuration {
    pub(crate) fn with_zoned_locale(mut self, value: bool) -> Self {
        self.zoned_locale = value;
        self
    }

    pub fn profile(&self) -> &Profile {
        &self.main
    }

    pub(crate) fn profile_arc(&self) -> Arc<Profile> {
        self.main.clone()
    }

    pub fn temporal(&self, kind: Kind) -> Result<Arc<Profile>, Error> {
        let cache = &self.temporal[kind.index()];
        if let Some(profile) = cache.get() {
            return Ok(profile.clone());
        }
        use Field::*;
        let date = &[Weekday, Year, Month, Day][..];
        let time = &[DayPeriod, Hour, Minute, Second, FractionalSecondDigits][..];
        let all = &[
            Weekday,
            Year,
            Month,
            Day,
            DayPeriod,
            Hour,
            Minute,
            Second,
            FractionalSecondDigits,
        ][..];
        let required = match kind {
            Kind::PlainDate => date,
            Kind::PlainTime => time,
            Kind::PlainYearMonth => &[Year, Month],
            Kind::PlainMonthDay => &[Month, Day],
            _ => all,
        };
        let defaults = match kind {
            Kind::PlainDate => &[Year, Month, Day][..],
            Kind::PlainTime => &[Hour, Minute, Second][..],
            Kind::PlainYearMonth | Kind::PlainMonthDay => required,
            _ => &[Year, Month, Day, Hour, Minute, Second][..],
        };
        let mut allowed = required.to_vec();
        if !matches!(kind, Kind::PlainTime | Kind::PlainMonthDay) {
            allowed.push(Era);
        }
        if kind == Kind::Instant {
            allowed.push(TimeZoneName);
        }
        let mut selected = Components::default();
        let (format, range_source) = if self.date_style.is_some() || self.time_style.is_some() {
            if (kind == Kind::PlainTime && self.time_style.is_none())
                || (matches!(
                    kind,
                    Kind::PlainDate | Kind::PlainYearMonth | Kind::PlainMonthDay
                ) && self.date_style.is_none())
            {
                return Err(Error::TemporalMismatch);
            }
            for field in &allowed {
                selected.set_from(*field, self.main.format.components);
            }
            selected.hour12 = Some(twelve(self.cycle));
            let conflict = Field::ALL.into_iter().any(|field| {
                self.main.format.components.get(field).is_some() && !allowed.contains(&field)
            });
            if conflict {
                choose(self.matcher, selected, &self.snapshot.calendar)?
            } else {
                (self.main.format.clone(), self.main.range_source().clone())
            }
        } else {
            let original = self.snapshot.components;
            for field in &allowed {
                selected.set_from(*field, original);
            }
            if required.iter().all(|field| original.get(*field).is_none()) {
                if kind != Kind::Instant && all.iter().any(|field| original.get(*field).is_some()) {
                    return Err(Error::TemporalMismatch);
                }
                for field in defaults {
                    match field {
                        Year => selected.year = Some(NumericWidth::Numeric),
                        Month => selected.month = Some(Width::Numeric),
                        Day => selected.day = Some(NumericWidth::Numeric),
                        Hour => selected.hour = Some(NumericWidth::Numeric),
                        Minute => selected.minute = Some(NumericWidth::Numeric),
                        Second => selected.second = Some(NumericWidth::Numeric),
                        _ => {}
                    }
                }
                if kind == Kind::Instant && self.zoned_locale && selected.time_zone_name.is_none() {
                    selected.time_zone_name = Some(ZoneWidth::Short);
                }
            }
            selected.hour12 = Some(twelve(self.cycle));
            choose(self.matcher, selected, &self.snapshot.calendar)?
        };
        let profile = Arc::new(make_profile(
            &self.snapshot,
            format,
            range_source,
            selected,
            self.cycle,
            true,
        )?);
        let _ = cache.set(profile.clone());
        Ok(cache.get().cloned().unwrap_or(profile))
    }
}
