use crate::{
    Error,
    data::CalendarLocale,
    fields::{Components, Field, TextWidth, Value, Width, ZoneWidth},
    locale_patterns::FormatSummary,
    pattern::{self, Format, PatternPart, RangePattern, Source},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub(crate) enum RangeSource {
    Single {
        skeleton: String,
        raw_pattern: String,
        exact: bool,
    },
    CombinedStyle {
        date: Style,
        time_skeleton: String,
        time_raw: String,
        time_exact: bool,
    },
    Empty,
}

trait MatchCandidate: Copy {
    fn components(self) -> Components;
    fn pattern_fields(self) -> Components;
}

impl MatchCandidate for &Format {
    fn components(self) -> Components {
        self.components
    }
    fn pattern_fields(self) -> Components {
        self.pattern_fields
    }
}

#[derive(Clone, Copy)]
enum SummaryCandidate<'a> {
    Indexed(usize, &'a FormatSummary),
    Supplemental(&'a Format),
}

impl MatchCandidate for SummaryCandidate<'_> {
    fn components(self) -> Components {
        match self {
            Self::Indexed(_, summary) => summary.components,
            Self::Supplemental(format) => format.components,
        }
    }
    fn pattern_fields(self) -> Components {
        match self {
            Self::Indexed(_, summary) => summary.pattern_fields,
            Self::Supplemental(format) => format.pattern_fields,
        }
    }
}

// ECMA-402 §11.5.2 steps 10.b.vii.5–9 clamp and score the width delta.
// https://tc39.es/ecma402/#sec-basicformatmatcher
fn delta_penalty(delta: i32) -> i32 {
    match delta.clamp(-2, 2) {
        2 => 6,
        1 => 3,
        -1 => 6,
        -2 => 8,
        _ => 0,
    }
}
// ECMA-402 §11.5.2 step 10.b.vi scores zone names and offsets separately.
// https://tc39.es/ecma402/#sec-basicformatmatcher
fn zone_penalty(requested: ZoneWidth, actual: ZoneWidth) -> i32 {
    use ZoneWidth::*;
    match (requested, actual) {
        (Short | ShortGeneric, ShortOffset) => 1,
        (Short | ShortGeneric, LongOffset) => 4,
        (Short, Long) | (ShortGeneric, LongGeneric) | (ShortOffset, LongOffset) => 3,
        (Long | LongGeneric, LongOffset) => 1,
        (Long | LongGeneric, ShortOffset) => 9,
        (Long, Short) | (LongGeneric, ShortGeneric) | (LongOffset, ShortOffset) => 8,
        (a, b) if a == b => 0,
        _ => 120,
    }
}
// LDML matching skeletons allow adding precision to a seconds pattern.
// https://unicode.org/reports/tr35/tr35-dates.html#Matching_Skeletons
fn with_requested_precision(options: Components, mut format: Components) -> Components {
    if format.second.is_some() && format.fractional_second_digits.is_none() {
        format.fractional_second_digits = options.fractional_second_digits;
    }
    format
}

// ECMA-402 §11.5.2 steps 1–7 and 10.a–b set the penalties and score Table 16 fields.
// https://tc39.es/ecma402/#sec-basicformatmatcher
pub fn basic_score(options: Components, format: Components) -> i32 {
    let format = with_requested_precision(options, format);
    let mut score = 0;
    for field in Field::ALL {
        match (options.get(field), format.get(field)) {
            (None, Some(_)) => score -= 20,
            (Some(_), None) => score -= 120,
            (Some(Value::Zone(requested)), Some(Value::Zone(actual))) => {
                score -= zone_penalty(requested, actual)
            }
            (Some(requested), Some(actual)) if requested != actual => {
                let delta = if let (Value::Fraction(requested), Value::Fraction(actual)) =
                    (requested, actual)
                {
                    i32::from(u8::from(actual)) - i32::from(u8::from(requested))
                } else {
                    actual.index() - requested.index()
                };
                score -= delta_penalty(delta);
            }
            _ => {}
        }
    }
    score
}
fn best_fit_zone_penalty(requested: ZoneWidth, actual: ZoneWidth) -> i32 {
    use ZoneWidth::*;
    if requested == actual {
        return 0;
    }
    let requested_long = matches!(requested, Long | LongOffset | LongGeneric);
    let actual_long = matches!(actual, Long | LongOffset | LongGeneric);
    let same_family = matches!(
        (requested, actual),
        (Short | Long, Short | Long)
            | (ShortOffset | LongOffset, ShortOffset | LongOffset)
            | (ShortGeneric | LongGeneric, ShortGeneric | LongGeneric)
    );
    if same_family {
        if actual_long { 3 } else { 6 }
    } else if requested_long == actual_long {
        14
    } else {
        15
    }
}
pub fn best_fit_score(options: Components, format: Components) -> i32 {
    let format = with_requested_precision(options, format);
    let mut score = 0;
    if options.hour.is_some() {
        if options.hour12 == Some(true) && format.hour12 != Some(true) {
            score -= 120;
        } else if options.hour12 != Some(true) && format.hour12 == Some(true) {
            score -= 20;
        }
        // A day period only qualifies an hour, so a pattern that shows the period
        // alone must not beat one that shows the requested hour.
        if format.hour.is_none() && format.day_period.is_some() {
            score -= 120;
        }
    }
    for field in Field::ALL {
        match (options.get(field), format.get(field)) {
            (None, Some(_)) => score -= 20,
            (Some(_), None) => score -= 120,
            (Some(Value::Zone(requested)), Some(Value::Zone(actual))) => {
                score -= best_fit_zone_penalty(requested, actual);
            }
            (Some(requested), Some(actual)) if requested != actual => {
                score -= if requested.numeric() != actual.numeric() {
                    15
                } else {
                    delta_penalty(actual.index() - requested.index())
                };
            }
            _ => {}
        }
    }
    score
}
fn has_clock_fields(fields: Components) -> bool {
    fields.hour.is_some()
        || fields.minute.is_some()
        || fields.second.is_some()
        || fields.day_period.is_some()
        || fields.fractional_second_digits.is_some()
}

fn connector_style(month: Option<Width>, weekday: Option<TextWidth>) -> Style {
    match month {
        Some(Width::Long) if weekday.is_some() => Style::Full,
        Some(Width::Long) => Style::Long,
        Some(Width::Short) => Style::Medium,
        _ => Style::Short,
    }
}

// Symmetric per-candidate tie-break rank for equal best-fit scores.
// Computing the rank from (options, candidate) alone makes tie-breaking
// transitive and independent of candidate iteration order.
fn best_fit_tie_break_rank(
    options: Components,
    components: Components,
    pattern_fields: Components,
    connectors: Option<&Styles<String>>,
) -> u8 {
    let mut rank = 0u8;
    // When clock fields are requested, the month width also selects the
    // locale's date-time connector (e.g. "at" in en-GB, "par" in hi-Latn).
    // Prefer candidates whose connector matches the requested width; locales
    // with uniform connectors (e.g. ja, ko) tie here and fall through to
    // weekday matching.
    if has_clock_fields(options) {
        let connector_matches = match connectors {
            Some(connectors) => {
                connectors.get(connector_style(components.month, components.weekday))
                    == connectors.get(connector_style(options.month, options.weekday))
            }
            None => options.month.is_some() && components.month == options.month,
        };
        if connector_matches {
            rank |= 8;
        }
    }
    // adjust_best_fit will not widen a numeric pattern month (such as pt-PT's
    // `yMMMEEEEd => EEEE, d/MM/y`) to a text month. Prefer candidates whose
    // pattern month can satisfy a requested text month before weekday matching.
    if options.weekday.is_some()
        && options
            .month
            .is_some_and(|month| !Value::Width(month).numeric())
        && pattern_fields
            .month
            .is_some_and(|month| !Value::Width(month).numeric())
    {
        rank |= 4;
    }
    // Prefer an exact weekday width so long-weekday patterns keep their
    // literals instead of inheriting abbreviated-weekday literals such as
    // Japanese `y年M月d日(E)`.
    // https://unicode.org/reports/tr35/tr35-dates.html#Matching_Skeletons
    if options.weekday.is_some() && components.weekday == options.weekday {
        rank |= 2;
    }
    if options.month.is_some() && components.month == options.month {
        rank |= 1;
    }
    rank
}

fn best<T, I>(
    options: Components,
    formats: I,
    score: fn(Components, Components) -> i32,
    best_fit: bool,
    connectors: Option<&Styles<String>>,
) -> Result<T, Error>
where
    T: MatchCandidate,
    I: IntoIterator<Item = T>,
    I::IntoIter: Clone,
{
    let formats = formats.into_iter();
    // ECMA-402 §11.5.5 steps 5–6 select the layout for the resolved hour cycle.
    // CLDR stores the 12-hour and 24-hour layouts as separate candidates.
    // https://tc39.es/ecma402/#sec-partitiondatetimepattern
    let hour_cycle_matches =
        |fields: Components| (fields.hour12 == Some(true)) == (options.hour12 == Some(true));
    let select_hour_cycle = options.hour.is_some()
        && options.hour12.is_some()
        && formats.clone().any(|format| {
            let pattern_fields = format.pattern_fields();
            pattern_fields.hour.is_some() && hour_cycle_matches(pattern_fields)
        });
    // ECMA-402 §11.5.2 steps 8–10 initialize scores and visit formats in order.
    // https://tc39.es/ecma402/#sec-basicformatmatcher
    let mut best: Option<T> = None;
    let mut best_score = i32::MIN;
    let mut best_rank = 0u8;
    for format in formats {
        let pattern_fields = format.pattern_fields();
        if select_hour_cycle && pattern_fields.hour.is_some() && !hour_cycle_matches(pattern_fields)
        {
            continue;
        }
        let components = format.components();
        // ECMA-402 §11.5.2 step 10.b.iii reads the format record's actual widths.
        // https://tc39.es/ecma402/#sec-basicformatmatcher
        let fields = if best_fit { components } else { pattern_fields };
        // Step 10.c keeps the first format on a tie. Best fit ranks tied candidates symmetrically.
        let score = score(options, fields);
        if best.is_some() && score < best_score {
            continue;
        }
        let rank = if best_fit {
            best_fit_tie_break_rank(options, components, pattern_fields, connectors)
        } else {
            0
        };
        if best.is_none() || score > best_score || (best_fit && rank > best_rank) {
            best = Some(format);
            best_score = score;
            best_rank = rank;
        }
    }
    best.ok_or(Error::MissingFormats)
}
// ECMA-402 §11.5.2. https://tc39.es/ecma402/#sec-basicformatmatcher
pub fn basic(options: Components, formats: &[Format]) -> Result<Format, Error> {
    Ok(with_pattern_fields(best(
        options,
        formats,
        basic_score,
        false,
        None,
    )?))
}
// ECMA-402 §11.5.3. https://tc39.es/ecma402/#sec-bestfitformatmatcher
pub fn best_fit(options: Components, formats: &[Format]) -> Result<Format, Error> {
    let selected = best(options, formats, best_fit_score, true, None)?;
    adjust_best_fit(options, selected)
}
fn with_pattern_fields(selected: &Format) -> Format {
    let mut result = selected.clone();
    result.components = selected.pattern_fields;
    result.fields_mask = selected.pattern_fields_mask;
    result
}

fn adjust_best_fit(options: Components, selected: &Format) -> Result<Format, Error> {
    let mut result = with_pattern_fields(selected);
    for field in Field::ALL {
        if matches!(field, Field::Minute | Field::Second) {
            continue;
        }
        let Some(requested) = options.get(field) else {
            continue;
        };
        let skeleton = selected.components.get(field);
        let pattern = selected.pattern_fields.get(field);
        if field == Field::Month
            && skeleton.is_some_and(Value::numeric)
            && requested.numeric()
            && !pattern.is_some_and(Value::numeric)
        {
            continue;
        }
        if pattern.is_some_and(Value::numeric) && !requested.numeric() {
            continue;
        }
        if skeleton == Some(requested) {
            continue;
        }
        // Adjust only fields present in the selected skeleton, matching for-in.
        if selected.fields_mask & field.bit() != 0 {
            result.components.set_from(field, options);
            result.fields_mask |= field.bit();
        }
    }
    if selected.components.hour12.is_some()
        && options.hour12 == Some(true)
        && selected.components.hour12 != options.hour12
    {
        result.components.hour12 = Some(true);
    }
    Ok(result)
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    Full,
    Long,
    Medium,
    Short,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Styles<T> {
    pub full: T,
    pub long: T,
    pub medium: T,
    pub short: T,
}
impl<T> Styles<T> {
    pub fn get(&self, style: Style) -> &T {
        match style {
            Style::Full => &self.full,
            Style::Long => &self.long,
            Style::Medium => &self.medium,
            Style::Short => &self.short,
        }
    }
}
#[derive(Debug, Clone, Serialize)]
// ECMA-402 §§11.2.3.5–7: date/time style records and connector strings.
// https://tc39.es/ecma402/#sec-datetimeformat-styles-record
// https://tc39.es/ecma402/#sec-datetimeformat-style-record
// https://tc39.es/ecma402/#sec-datetimeformat-connector-record
pub struct StyleData {
    pub date: Styles<Format>,
    pub time: Styles<Format>,
    pub connector: Styles<String>,
    #[serde(rename = "rangeConnector")]
    pub range_connector: Styles<String>,
}

// ECMA-402 §11.5.1. https://tc39.es/ecma402/#sec-date-time-style-format
pub fn style(
    date: Option<Style>,
    time: Option<Style>,
    data: &StyleData,
    formats: &[Format],
    hour12: Option<bool>,
) -> Result<Format, Error> {
    let time_format = time
        .map(|style| {
            let format = data.time.get(style);
            if hour12.is_none()
                || (hour12 == Some(true)) == (format.components.hour12 == Some(true))
            {
                Ok(format.clone())
            } else {
                let mut options = format.components;
                options.hour12 = hour12;
                best_fit(options, formats)
            }
        })
        .transpose()?;
    match (date, time_format) {
        (Some(date), Some(time)) => {
            let mut result = data.date.get(date).clone();
            for field in Field::ALL {
                if time.fields_mask & field.bit() != 0 {
                    result.components.set_from(field, time.components);
                }
            }
            if time.components.hour12.is_some() {
                result.components.hour12 = time.components.hour12;
            }
            result.fields_mask |= time.fields_mask;
            result.raw_pattern = time.raw_pattern;
            result.skeleton = time.skeleton;
            result.pattern_fields = time.pattern_fields;
            result.pattern_fields_mask = time.pattern_fields_mask;
            result.pattern = data
                .connector
                .get(date)
                .replacen("{0}", &time.pattern, 1)
                .replacen("{1}", &result.pattern, 1);
            result.pattern12 = data
                .connector
                .get(date)
                .replacen("{0}", &time.pattern12, 1)
                .replacen("{1}", &data.date.get(date).pattern, 1);
            let date_format = data.date.get(date);
            let mut range_date = date_format.clone();
            if date == Style::Medium
                && date_format
                    .components
                    .month
                    .map(Value::Width)
                    .is_some_and(Value::numeric)
            {
                if let Some(format) = formats.iter().find(|format| format.skeleton == "yMd") {
                    range_date.pattern = format.pattern.clone();
                }
            }
            // ECMA-402 §§11.2.3.8–10: combine date and time style intervals and their fields.
            // https://tc39.es/ecma402/#sec-datetimeformat-date-range-record
            // https://tc39.es/ecma402/#sec-datetimeformat-time-range-record
            // https://tc39.es/ecma402/#sec-datetimeformat-style-range-record
            result.range_patterns =
                combine_style_ranges(data, date, &range_date, time.range_patterns, &time.pattern);
            result.range_patterns12 = combine_style_ranges(
                data,
                date,
                &range_date,
                time.range_patterns12,
                &time.pattern12,
            );
            Ok(result)
        }
        (Some(date), None) => Ok(data.date.get(date).clone()),
        (None, Some(time)) => Ok(time),
        _ => Err(Error::MissingFormats),
    }
}

const TIME_RANGE_FIELDS: [&str; 6] = [
    "ampm",
    "dayPeriod",
    "hour",
    "minute",
    "second",
    "fractionalSecondDigits",
];

fn combine_style_ranges(
    data: &StyleData,
    date: Style,
    range_date: &Format,
    ranges: BTreeMap<String, RangePattern>,
    time_pattern: &str,
) -> BTreeMap<String, RangePattern> {
    // CLDR has no interval formats for times with seconds, so only the fallback
    // is left. When just the time differs, apply it to the time and share the date.
    // https://unicode.org/reports/tr35/tr35-dates.html#intervalFormats
    let shared_date = ranges.get("default").and_then(|fallback| {
        let (before, after) = data.range_connector.get(date).split_once("{0}")?;
        let shared = |text: &str| PatternPart {
            source: Source::Shared,
            pattern: text.replacen("{1}", &range_date.pattern, 1),
        };
        let mut parts = vec![shared(before)];
        parts.extend(fallback.pattern_parts.iter().cloned());
        parts.push(shared(after));
        pattern::expand_fallback(&parts, time_pattern)
    });
    let mut result: BTreeMap<String, RangePattern> = ranges
        .into_iter()
        .filter(|(field, _)| !matches!(field.as_str(), "era" | "year" | "month" | "day"))
        .map(|(field, mut range)| {
            if field == "default" {
                let endpoint = data
                    .connector
                    .get(date)
                    .replace("{0}", time_pattern)
                    .replace("{1}", &range_date.pattern);
                if let Some(parts) = pattern::expand_fallback(&range.pattern_parts, &endpoint) {
                    range.pattern_parts = parts;
                }
            } else {
                let reversed = range
                    .pattern_parts
                    .iter()
                    .find(|part| part.source != Source::Shared)
                    .is_some_and(|part| part.source == Source::EndRange);
                let time_pattern = range
                    .pattern_parts
                    .iter()
                    .map(|part| part.pattern.as_str())
                    .collect::<String>();
                let combined = data
                    .range_connector
                    .get(date)
                    .replacen("{0}", &time_pattern, 1)
                    .replacen("{1}", &range_date.pattern, 1);
                range.pattern_parts = pattern::split_range(&combined);
                if reversed {
                    for part in &mut range.pattern_parts {
                        part.source = match part.source {
                            Source::StartRange => Source::EndRange,
                            Source::EndRange => Source::StartRange,
                            Source::Shared => Source::Shared,
                        };
                    }
                }
            }
            for date_field in Field::ALL {
                if range.components.get(date_field).is_none() {
                    range.components.set_from(date_field, range_date.components);
                }
            }
            range.components.month_standalone = range
                .components
                .month_standalone
                .or(range_date.components.month_standalone);
            range.components.weekday_standalone = range
                .components
                .weekday_standalone
                .or(range_date.components.weekday_standalone);
            (field, range)
        })
        .collect();
    if let (Some(pattern_parts), Some(fallback)) = (shared_date, result.get("default").cloned()) {
        for field in TIME_RANGE_FIELDS {
            result.entry(field.into()).or_insert_with(|| RangePattern {
                pattern_parts: pattern_parts.clone(),
                ..fallback.clone()
            });
        }
    }
    result
}

fn date_with_time_zone_calendar(
    options: Components,
    summaries: &[FormatSummary],
    calendar: &CalendarLocale,
    best_fit: bool,
) -> Result<Option<Format>, Error> {
    let Some(zone) = options.time_zone_name else {
        return Ok(None);
    };
    if has_clock_fields(options) {
        return Ok(None);
    }
    let dates = summaries
        .iter()
        .enumerate()
        .filter(|(_, f)| !has_clock_fields(f.components) && f.components.time_zone_name.is_none())
        .map(|(index, summary)| SummaryCandidate::Indexed(index, summary));
    let score = if best_fit {
        best_fit_score
    } else {
        basic_score
    };
    let Ok(SummaryCandidate::Indexed(index, _)) = best(options, dates, score, best_fit, None)
    else {
        return Ok(None);
    };
    let selected = calendar.parse_format_single(index)?;
    let mut format = if best_fit {
        adjust_best_fit(options, &selected)?
    } else {
        with_pattern_fields(&selected)
    };
    let style = connector_style(format.components.month, format.components.weekday);
    format.pattern = calendar
        .styles_single()?
        .connector
        .get(style)
        .replacen("{0}", "{timeZoneName}", 1)
        .replacen("{1}", &format.pattern, 1);
    format.pattern12 = format.pattern.clone();
    format.components.time_zone_name = Some(zone);
    format.fields_mask |= Field::TimeZoneName.bit();
    format.pattern_fields = format.components;
    format.pattern_fields_mask = format.fields_mask;
    format.range_patterns.clear();
    format.range_patterns12.clear();
    Ok(Some(format))
}

pub(crate) fn match_calendar(
    options: Components,
    calendar: &CalendarLocale,
    best_fit: bool,
) -> Result<(Format, RangeSource), Error> {
    calendar.cached_match(options, best_fit, || {
        let summaries = calendar.format_summaries()?;
        let supplemental = date_with_time_zone_calendar(options, summaries, calendar, best_fit)?;
        let score = if best_fit {
            best_fit_score
        } else {
            basic_score
        };
        let connectors = if best_fit && has_clock_fields(options) {
            Some(&calendar.styles_single()?.connector)
        } else {
            None
        };
        let base = summaries
            .iter()
            .enumerate()
            .map(|(index, summary)| SummaryCandidate::Indexed(index, summary));
        let winner = if let Some(ref supp) = supplemental {
            best(
                options,
                base.chain(std::iter::once(SummaryCandidate::Supplemental(supp))),
                score,
                best_fit,
                connectors,
            )?
        } else {
            best(options, base, score, best_fit, connectors)?
        };
        match winner {
            SummaryCandidate::Indexed(index, _) => {
                let selected = calendar.parse_format_single(index)?;
                let range_source = RangeSource::Single {
                    skeleton: selected.skeleton.clone(),
                    raw_pattern: selected.raw_pattern.clone(),
                    exact: true,
                };
                let format = if best_fit {
                    adjust_best_fit(options, &selected)?
                } else {
                    with_pattern_fields(&selected)
                };
                Ok((format, range_source))
            }
            // The date and time zone format already carries matched field widths.
            // Its components are pattern widths, so adjusting them again would
            // drop the locale's padding, such as `dd/MM/y` for `yMd`.
            // https://unicode.org/reports/tr35/tr35-dates.html#Matching_Skeletons
            SummaryCandidate::Supplemental(_) => supplemental
                .map(|format| (format, RangeSource::Empty))
                .ok_or(Error::MissingFormats),
        }
    })
}

pub(crate) fn style_calendar(
    date: Option<Style>,
    time: Option<Style>,
    calendar: &CalendarLocale,
    hour12: Option<bool>,
) -> Result<(Format, RangeSource), Error> {
    let data = calendar.styles_single()?;
    let time_selected = time
        .map(|style| -> Result<(Format, bool), Error> {
            let format = data.time.get(style);
            if hour12.is_none()
                || (hour12 == Some(true)) == (format.components.hour12 == Some(true))
            {
                Ok((format.clone(), false))
            } else {
                let mut options = format.components;
                options.hour12 = hour12;
                let (matched, _) = match_calendar(options, calendar, true)?;
                Ok((matched, true))
            }
        })
        .transpose()?;
    match (date, time_selected) {
        (Some(date), Some((time, time_exact))) => {
            let mut result = data.date.get(date).clone();
            for field in Field::ALL {
                if time.fields_mask & field.bit() != 0 {
                    result.components.set_from(field, time.components);
                }
            }
            if time.components.hour12.is_some() {
                result.components.hour12 = time.components.hour12;
            }
            result.fields_mask |= time.fields_mask;
            result.raw_pattern = time.raw_pattern.clone();
            result.skeleton = time.skeleton.clone();
            result.pattern_fields = time.pattern_fields;
            result.pattern_fields_mask = time.pattern_fields_mask;
            result.pattern = data
                .connector
                .get(date)
                .replacen("{0}", &time.pattern, 1)
                .replacen("{1}", &data.date.get(date).pattern, 1);
            result.pattern12 = data
                .connector
                .get(date)
                .replacen("{0}", &time.pattern12, 1)
                .replacen("{1}", &data.date.get(date).pattern, 1);
            let range_source = RangeSource::CombinedStyle {
                date,
                time_skeleton: time.skeleton,
                time_raw: time.raw_pattern,
                time_exact,
            };
            Ok((result, range_source))
        }
        (Some(date), None) => {
            let format = data.date.get(date).clone();
            let range_source = RangeSource::Single {
                skeleton: format.skeleton.clone(),
                raw_pattern: format.raw_pattern.clone(),
                exact: false,
            };
            Ok((format, range_source))
        }
        (None, Some((time, time_exact))) => {
            let range_source = RangeSource::Single {
                skeleton: time.skeleton.clone(),
                raw_pattern: time.raw_pattern.clone(),
                exact: time_exact,
            };
            Ok((time, range_source))
        }
        _ => Err(Error::MissingFormats),
    }
}

impl RangeSource {
    pub(crate) fn hydrate(
        &self,
        calendar: &CalendarLocale,
    ) -> Result<
        (
            BTreeMap<String, RangePattern>,
            BTreeMap<String, RangePattern>,
        ),
        Error,
    > {
        match self {
            Self::Empty => Ok((BTreeMap::new(), BTreeMap::new())),
            Self::Single {
                skeleton,
                raw_pattern,
                exact,
            } => {
                let format = if *exact {
                    calendar.parse_format_with_ranges(skeleton, raw_pattern)?
                } else {
                    calendar.parse_style_with_ranges(skeleton, raw_pattern)?
                };
                Ok((format.range_patterns, format.range_patterns12))
            }
            Self::CombinedStyle {
                date,
                time_skeleton,
                time_raw,
                time_exact,
            } => {
                let data = calendar.styles_single()?;
                let time = if *time_exact {
                    calendar.parse_format_with_ranges(time_skeleton, time_raw)?
                } else {
                    calendar.parse_style_with_ranges(time_skeleton, time_raw)?
                };
                let date_format = data.date.get(*date);
                let mut range_date = date_format.clone();
                if *date == Style::Medium
                    && date_format
                        .components
                        .month
                        .map(Value::Width)
                        .is_some_and(Value::numeric)
                {
                    if let Some(format) = calendar.find_skeleton_single("yMd")? {
                        range_date.pattern = format.pattern;
                    }
                }
                let ranges = combine_style_ranges(
                    data,
                    *date,
                    &range_date,
                    time.range_patterns,
                    &time.pattern,
                );
                let ranges12 = combine_style_ranges(
                    data,
                    *date,
                    &range_date,
                    time.range_patterns12,
                    &time.pattern12,
                );
                Ok((ranges, ranges12))
            }
        }
    }
}
