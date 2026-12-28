use crate::{
    Error,
    fields::{Components, Field, Value},
    matching::{StyleData, Styles},
    pattern::{self, Format, RawPatterns},
};
use serde::Deserialize;
use std::{
    borrow::Cow,
    collections::HashMap,
    fmt,
    sync::{Arc, OnceLock},
};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct IntervalFormatTemplates {
    pub dates: Vec<(String, String, String, String)>,
    pub times: Vec<(String, String, RawPatterns)>,
}

#[derive(Debug, Clone)]
struct IntervalCandidate {
    index: usize,
    fields: Components,
    context: Components,
}

#[derive(Debug, Clone)]
struct DateTemplateEntry {
    index: usize,
    fields: Components,
    context_weekday_standalone: Option<bool>,
}

#[derive(Debug, Clone)]
struct TimeTemplateEntry {
    index: usize,
    sig: u16,
    fields: Components,
}

#[derive(Debug, Clone)]
pub(crate) struct TemplateIndex {
    times: Vec<TimeTemplateEntry>,
    dates: Vec<DateTemplateEntry>,
    date_groups: HashMap<u16, Vec<usize>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntervalFormats {
    pub interval_format_fallback: String,
    #[serde(flatten)]
    pub patterns: RawPatterns<RawPatterns>,
    #[serde(skip)]
    lookup: OnceLock<HashMap<String, usize>>,
    #[serde(skip)]
    candidates: OnceLock<Result<Vec<IntervalCandidate>, Error>>,
    #[serde(skip)]
    groups: OnceLock<HashMap<u16, Vec<usize>>>,
}

fn interval_signature(fields: Components) -> u16 {
    let mask = Field::ALL.into_iter().fold(0, |mask, field| {
        mask | if fields.get(field).is_some() {
            field.bit()
        } else {
            0
        }
    });
    mask | if fields.hour12 == Some(true) {
        1 << 14
    } else {
        0
    } | if fields.month.map(Value::Width).is_some_and(Value::numeric) {
        1 << 15
    } else {
        0
    }
}

fn score_candidate(target: Components, candidate: Components) -> usize {
    Field::ALL
        .into_iter()
        .map(|field| {
            if field == Field::TimeZoneName || target.get(field) == candidate.get(field) {
                0
            } else if field == Field::Month {
                2
            } else {
                1
            }
        })
        .sum()
}

fn merge_template_components(date: Components, time: Components) -> Components {
    Components {
        month_standalone: time.month_standalone.or(date.month_standalone),
        weekday_standalone: time.weekday_standalone.or(date.weekday_standalone),
        weekday: time.weekday.or(date.weekday),
        era: time.era.or(date.era),
        year: time.year.or(date.year),
        month: time.month.or(date.month),
        day: time.day.or(date.day),
        day_period: time.day_period.or(date.day_period),
        hour: time.hour.or(date.hour),
        minute: time.minute.or(date.minute),
        second: time.second.or(date.second),
        fractional_second_digits: time
            .fractional_second_digits
            .or(date.fractional_second_digits),
        time_zone_name: time.time_zone_name.or(date.time_zone_name),
        hour12: time.hour12.or(date.hour12),
    }
}

fn build_template_ranges(
    fallback: &str,
    time_entry: &(String, String, RawPatterns),
    date_entry: &(String, String, String, String),
    dates: &[(String, String, String, String)],
) -> RawPatterns {
    let (time_key, time, time_ranges) = time_entry;
    let (date_key, date, connector, fallback_connector) = date_entry;
    let mut ranges = Vec::with_capacity(time_ranges.0.len() + 2);
    for (field, raw) in &time_ranges.0 {
        let (pattern, reversed) = pattern::range_pattern_info(raw);
        let combined = connector
            .replacen("{0}", pattern, 1)
            .replacen("{1}", date, 1);
        let value = match reversed {
            Some(true) => format!("latestFirst:{combined}"),
            Some(false) => format!("earliestFirst:{combined}"),
            None => combined,
        };
        ranges.push((field.clone(), value));
    }
    let date_range = |date: &str| {
        let endpoint = fallback_connector
            .replacen("{0}", time, 1)
            .replacen("{1}", date, 1);
        fallback
            .replacen("{0}", &endpoint, 1)
            .replacen("{1}", &endpoint, 1)
    };
    ranges.push(("date".into(), date_range(date)));
    // CLDR often has only the short widths with a year: yMMMd, yMd.
    let short_day = date_key.replacen("dd", "d", 1);
    let short_key = if short_day.contains("MMM") {
        short_day.replacen("MMMM", "MMM", 1)
    } else {
        short_day.replacen("MM", "M", 1)
    };
    // A month and day in different years need the year, even when omitted.
    // With seconds ICU has no intervals and repeats the pattern without it.
    if date_key.starts_with('M')
        && date_key.contains('d')
        && !time_key.contains('s')
        && !ranges.iter().any(|(field, _)| field == "y")
        && let Some((_, year_date, _, _)) = [date_key, &short_key].into_iter().find_map(|wanted| {
            // Calendars with eras have yyyyMMMd rather than yMMMd. Where both exist, CLDR's
            // own yMd precedes yyyyMd, and a yMd derived without an era comes last.
            dates.iter().find(|(key, _, _, _)| {
                key.strip_prefix("yyyy").or_else(|| key.strip_prefix('y')) == Some(wanted)
            })
        })
    {
        // A standalone ccc would lose the weekday width that E adapts, as in ru.
        ranges.push((
            "y".into(),
            if date.contains('E') {
                date_range(&year_date.replacen("ccc", "E", 1))
            } else {
                date_range(year_date)
            },
        ));
    }
    RawPatterns(ranges)
}

fn exact_canonical_query(skeleton: &str) -> Option<String> {
    let (date, time) = skeleton.split_once(", ")?;
    let mut canonical = String::new();
    for character in time.chars() {
        if character.is_ascii_alphabetic()
            && !matches!(character, 'a' | 'b')
            && !canonical.ends_with(character)
        {
            canonical.push(character);
        }
    }
    Some(format!("{date}, {canonical}"))
}

impl IntervalFormats {
    fn lookup(&self) -> &HashMap<String, usize> {
        self.lookup.get_or_init(|| {
            self.patterns
                .0
                .iter()
                .enumerate()
                .map(|(index, (key, _))| (key.clone(), index))
                .collect()
        })
    }

    fn exact(&self, skeleton: &str) -> Option<&RawPatterns> {
        self.lookup()
            .get(skeleton)
            .map(|index| &self.patterns.0[*index].1)
    }

    fn find_best_base(&self, target: Components) -> Result<Option<(usize, usize)>, Error> {
        let mut best = None;
        let mut best_score = usize::MAX;
        let candidates = self
            .candidates
            .get_or_init(|| {
                self.patterns
                    .0
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, value))| !value.0.is_empty())
                    .map(|(index, (key, value))| {
                        Ok(IntervalCandidate {
                            index,
                            fields: pattern::process(key)?.fields,
                            context: pattern::process(
                                pattern::range_pattern_info(&value.0[0].1).0,
                            )?
                            .fields,
                        })
                    })
                    .collect()
            })
            .as_ref()
            .map_err(|error| *error)?;
        let groups = self.groups.get_or_init(|| {
            let mut groups: HashMap<u16, Vec<usize>> = HashMap::new();
            for (index, entry) in candidates.iter().enumerate() {
                groups
                    .entry(interval_signature(entry.fields))
                    .or_default()
                    .push(index);
            }
            groups
        });
        for index in groups
            .get(&interval_signature(target))
            .into_iter()
            .flatten()
        {
            let entry = &candidates[*index];
            let candidate = entry.fields;
            if target.weekday_standalone == Some(true)
                && entry.context.weekday_standalone == Some(false)
            {
                continue;
            }
            if (target.hour12 == Some(true)) != (candidate.hour12 == Some(true)) {
                continue;
            }
            if target.month.map(Value::Width).is_some_and(Value::numeric)
                != candidate
                    .month
                    .map(Value::Width)
                    .is_some_and(Value::numeric)
            {
                continue;
            }
            if Field::ALL
                .into_iter()
                .all(|field| target.get(field).is_some() == candidate.get(field).is_some())
            {
                let score = score_candidate(target, candidate);
                if score < best_score {
                    best = Some((entry.index, score));
                    best_score = score;
                }
            }
        }
        Ok(best)
    }

    pub fn find(&self, skeleton: &str, raw: &str) -> Result<Option<&RawPatterns>, Error> {
        if let Some(query) = exact_canonical_query(skeleton)
            && let Some(value) = self.exact(&query)
        {
            return Ok(Some(value));
        }
        let target = pattern::process(raw)?.fields;
        Ok(self
            .find_best_base(target)?
            .map(|(index, _)| &self.patterns.0[index].1))
    }

    fn parse_with_ranges(
        &self,
        skeleton: &str,
        raw: &str,
        ranges: Option<&RawPatterns>,
        exact: bool,
    ) -> Result<Format, Error> {
        let mut format = pattern::parse(
            skeleton,
            raw,
            ranges.unwrap_or(&RawPatterns::default()),
            Some(&self.interval_format_fallback),
        )?;
        if !exact {
            for ranges in [&mut format.range_patterns, &mut format.range_patterns12] {
                for (key, range) in ranges.iter_mut() {
                    if key != "default" {
                        continue;
                    }
                    for field in Field::ALL {
                        if format.components.get(field).is_some() {
                            range.components.set_from(field, format.components);
                        }
                    }
                }
            }
        }
        Ok(format)
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct FormatSummary {
    pub components: Components,
    pub pattern_fields: Components,
}

type IntervalLoader = fn(
    &'static formatjs_intl_data::Compiled<crate::data::RawLocale>,
    Option<&str>,
) -> Result<(IntervalFormats, IntervalFormatTemplates), Error>;

#[derive(Clone)]
pub(crate) struct LazyIntervals {
    compiled: &'static formatjs_intl_data::Compiled<crate::data::RawLocale>,
    calendar_override: Option<String>,
    loader: IntervalLoader,
    loaded: Arc<OnceLock<Result<(IntervalFormats, IntervalFormatTemplates), Error>>>,
}

impl LazyIntervals {
    pub(crate) fn new(
        compiled: &'static formatjs_intl_data::Compiled<crate::data::RawLocale>,
        calendar_override: Option<String>,
        loader: IntervalLoader,
    ) -> Self {
        Self {
            compiled,
            calendar_override,
            loader,
            loaded: Arc::new(OnceLock::new()),
        }
    }

    fn get(&self) -> Result<(&IntervalFormats, &IntervalFormatTemplates), Error> {
        self.loaded
            .get_or_init(|| (self.loader)(self.compiled, self.calendar_override.as_deref()))
            .as_ref()
            .map(|(formats, templates)| (formats, templates))
            .map_err(|error| *error)
    }
}

impl fmt::Debug for LazyIntervals {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LazyIntervals")
            .field("loaded", &self.loaded.get().is_some())
            .finish()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarPatterns {
    pub formats: RawPatterns,
    pub date_format: Styles<String>,
    pub time_format: Styles<String>,
    pub date_time_format: Styles<String>,
    pub date_time_format_at_time: Option<Styles<String>>,
    pub interval_formats: IntervalFormats,
    #[serde(default)]
    pub interval_format_templates: IntervalFormatTemplates,
    #[serde(skip)]
    pub(crate) lazy_intervals: Option<LazyIntervals>,
    #[serde(skip)]
    pub(crate) template_index: OnceLock<Result<TemplateIndex, Error>>,
}

impl CalendarPatterns {
    fn resolved_intervals(&self) -> Result<(&IntervalFormats, &IntervalFormatTemplates), Error> {
        if let Some(lazy) = &self.lazy_intervals {
            lazy.get()
        } else {
            Ok((&self.interval_formats, &self.interval_format_templates))
        }
    }

    pub(crate) fn interval_fallback(&self) -> &str {
        self.resolved_intervals()
            .map(|(formats, _)| formats.interval_format_fallback.as_str())
            .unwrap_or("{0} \u{2013} {1}")
    }

    fn template_index(&self) -> Result<&TemplateIndex, Error> {
        let (_, templates) = self.resolved_intervals()?;
        self.template_index
            .get_or_init(|| {
                let mut times = Vec::with_capacity(templates.times.len());
                for (index, (time_key, _, _)) in templates.times.iter().enumerate() {
                    let fields = pattern::process(time_key)?.fields;
                    times.push(TimeTemplateEntry {
                        index,
                        sig: interval_signature(fields),
                        fields,
                    });
                }
                let mut dates = Vec::with_capacity(templates.dates.len());
                let mut date_groups: HashMap<u16, Vec<usize>> = HashMap::new();
                for (index, (date_key, date, _, _)) in templates.dates.iter().enumerate() {
                    let fields = pattern::process(date_key)?.fields;
                    let sig = interval_signature(fields);
                    let context_weekday_standalone =
                        pattern::process(date)?.fields.weekday_standalone;
                    let pos = dates.len();
                    dates.push(DateTemplateEntry {
                        index,
                        fields,
                        context_weekday_standalone,
                    });
                    date_groups.entry(sig).or_default().push(pos);
                }
                Ok(TemplateIndex {
                    times,
                    dates,
                    date_groups,
                })
            })
            .as_ref()
            .map_err(|error| *error)
    }

    fn find_exact_template(
        interval_formats: &IntervalFormats,
        templates: &IntervalFormatTemplates,
        query: &str,
    ) -> Option<RawPatterns> {
        if templates.dates.is_empty() || templates.times.is_empty() {
            return None;
        }
        let mut best: Option<(usize, usize)> = None;
        for (date_idx, (date_key, _, connector, _)) in templates.dates.iter().enumerate() {
            let with_date = connector.replacen("{1}", date_key, 1);
            let Some((prefix, suffix)) = with_date.split_once("{0}") else {
                continue;
            };
            if query.len() < prefix.len() + suffix.len()
                || !query.starts_with(prefix)
                || !query.ends_with(suffix)
            {
                continue;
            }
            let needed_time = &query[prefix.len()..query.len() - suffix.len()];
            if let Some(time_idx) = templates
                .times
                .iter()
                .position(|(time_key, _, _)| time_key == needed_time)
            {
                if best.is_none_or(|(best_t, best_d)| (time_idx, date_idx) < (best_t, best_d)) {
                    best = Some((time_idx, date_idx));
                }
            }
        }
        let (time_idx, date_idx) = best?;
        Some(build_template_ranges(
            &interval_formats.interval_format_fallback,
            &templates.times[time_idx],
            &templates.dates[date_idx],
            &templates.dates,
        ))
    }

    fn find_interval(
        &self,
        skeleton: &str,
        raw: &str,
    ) -> Result<Option<Cow<'_, RawPatterns>>, Error> {
        let (interval_formats, templates) = self.resolved_intervals()?;
        if let Some(query) = exact_canonical_query(skeleton) {
            if let Some(value) = interval_formats.exact(&query) {
                return Ok(Some(Cow::Borrowed(value)));
            }
            if let Some(value) = Self::find_exact_template(interval_formats, templates, &query) {
                return Ok(Some(Cow::Owned(value)));
            }
        }
        let target = pattern::process(raw)?.fields;
        let base_best = interval_formats.find_best_base(target)?;
        let mut best_score = base_best.map_or(usize::MAX, |(_, score)| score);
        let mut best_template: Option<(usize, usize)> = None;

        if best_score > 0 && !templates.dates.is_empty() && !templates.times.is_empty() {
            let target_sig = interval_signature(target);
            let index = self.template_index()?;
            for time_entry in &index.times {
                if (time_entry.sig & !target_sig) != 0 {
                    continue;
                }
                let needed_date_sig = target_sig & !time_entry.sig;
                let Some(date_positions) = index.date_groups.get(&needed_date_sig) else {
                    continue;
                };
                for &date_pos in date_positions {
                    let date_entry = &index.dates[date_pos];
                    if target.weekday_standalone == Some(true)
                        && date_entry.context_weekday_standalone == Some(false)
                    {
                        continue;
                    }
                    let candidate = merge_template_components(date_entry.fields, time_entry.fields);
                    if (target.hour12 == Some(true)) != (candidate.hour12 == Some(true)) {
                        continue;
                    }
                    if target.month.map(Value::Width).is_some_and(Value::numeric)
                        != candidate
                            .month
                            .map(Value::Width)
                            .is_some_and(Value::numeric)
                    {
                        continue;
                    }
                    if !Field::ALL
                        .into_iter()
                        .all(|field| target.get(field).is_some() == candidate.get(field).is_some())
                    {
                        continue;
                    }
                    let score = score_candidate(target, candidate);
                    if score < best_score {
                        let time_key = &templates.times[time_entry.index].0;
                        let (date_key, _, connector, _) = &templates.dates[date_entry.index];
                        let key = connector
                            .replacen("{0}", time_key, 1)
                            .replacen("{1}", date_key, 1);
                        if interval_formats.lookup().contains_key(&key) {
                            continue;
                        }
                        best_score = score;
                        best_template = Some((time_entry.index, date_entry.index));
                    }
                }
            }
        }

        if let Some((time_idx, date_idx)) = best_template {
            return Ok(Some(Cow::Owned(build_template_ranges(
                &interval_formats.interval_format_fallback,
                &templates.times[time_idx],
                &templates.dates[date_idx],
                &templates.dates,
            ))));
        }
        Ok(base_best.map(|(index, _)| Cow::Borrowed(&interval_formats.patterns.0[index].1)))
    }

    fn parse_interval(&self, skeleton: &str, raw: &str, exact: bool) -> Result<Format, Error> {
        let ranges = self.find_interval(skeleton, raw)?;
        let (interval_formats, _) = self.resolved_intervals()?;
        interval_formats.parse_with_ranges(skeleton, raw, ranges.as_deref(), exact)
    }

    pub(crate) fn format_summaries(&self) -> Result<Vec<FormatSummary>, Error> {
        let mut out = Vec::with_capacity(self.formats.0.len());
        for (skeleton, raw) in &self.formats.0 {
            let (pattern_fields, _) = pattern::scan_fields(raw)?;
            let (mut components, _) = pattern::scan_fields(skeleton)?;
            components.month_standalone = pattern_fields.month_standalone;
            components.weekday_standalone = pattern_fields.weekday_standalone;
            out.push(FormatSummary {
                components,
                pattern_fields,
            });
        }
        Ok(out)
    }

    pub(crate) fn parse_format_single(&self, index: usize) -> Result<Format, Error> {
        let (skeleton, raw) = self.formats.0.get(index).ok_or(Error::MissingFormats)?;
        pattern::parse_single(skeleton, raw)
    }

    pub(crate) fn find_skeleton_single(&self, skeleton: &str) -> Result<Option<Format>, Error> {
        let Some((skel, raw)) = self.formats.0.iter().find(|(s, _)| s == skeleton) else {
            return Ok(None);
        };
        Ok(Some(pattern::parse_single(skel, raw)?))
    }

    pub(crate) fn parse_format_full(
        &self,
        skeleton: &str,
        raw: &str,
        exact: bool,
    ) -> Result<Format, Error> {
        self.parse_interval(skeleton, raw, exact)
    }

    pub(crate) fn styles_single(&self) -> Result<StyleData, Error> {
        let parse = |raw: &Styles<String>| -> Result<Styles<Format>, Error> {
            Ok(Styles {
                full: pattern::parse_single(&raw.full, &raw.full)?,
                long: pattern::parse_single(&raw.long, &raw.long)?,
                medium: pattern::parse_single(&raw.medium, &raw.medium)?,
                short: pattern::parse_single(&raw.short, &raw.short)?,
            })
        };
        let connectors = |connector: &Styles<String>| -> Result<Styles<String>, Error> {
            Ok(Styles {
                full: pattern::process(&connector.full)?.pattern,
                long: pattern::process(&connector.long)?.pattern,
                medium: pattern::process(&connector.medium)?.pattern,
                short: pattern::process(&connector.short)?.pattern,
            })
        };
        Ok(StyleData {
            date: parse(&self.date_format)?,
            time: parse(&self.time_format)?,
            connector: connectors(
                self.date_time_format_at_time
                    .as_ref()
                    .unwrap_or(&self.date_time_format),
            )?,
            range_connector: connectors(&self.date_time_format)?,
        })
    }

    pub fn formats(&self) -> Result<Vec<Format>, Error> {
        self.formats
            .0
            .iter()
            .map(|(skeleton, raw)| self.parse_interval(skeleton, raw, true))
            .collect()
    }

    pub fn styles(&self) -> Result<StyleData, Error> {
        let parse = |raw: &Styles<String>| -> Result<Styles<Format>, Error> {
            Ok(Styles {
                full: self.parse_interval(&raw.full, &raw.full, false)?,
                long: self.parse_interval(&raw.long, &raw.long, false)?,
                medium: self.parse_interval(&raw.medium, &raw.medium, false)?,
                short: self.parse_interval(&raw.short, &raw.short, false)?,
            })
        };
        let connectors = |connector: &Styles<String>| -> Result<Styles<String>, Error> {
            Ok(Styles {
                full: pattern::process(&connector.full)?.pattern,
                long: pattern::process(&connector.long)?.pattern,
                medium: pattern::process(&connector.medium)?.pattern,
                short: pattern::process(&connector.short)?.pattern,
            })
        };
        Ok(StyleData {
            date: parse(&self.date_format)?,
            time: parse(&self.time_format)?,
            connector: connectors(
                self.date_time_format_at_time
                    .as_ref()
                    .unwrap_or(&self.date_time_format),
            )?,
            range_connector: connectors(&self.date_time_format)?,
        })
    }
}
