use crate::{
    Error,
    calendar::CalendarRegistry,
    fields::{Components, TextWidth},
    locale_patterns::{
        CalendarPatterns, FormatSummary, IntervalFormatTemplates, IntervalFormats, LazyIntervals,
    },
    matching::{RangeSource, StyleData, Styles},
    numbers::NumberData,
    pattern::{Format, RawPatterns},
};
use formatjs_intl_data::KeyAction;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    fmt,
    sync::{Arc, Mutex, OnceLock},
};

const MATCH_CACHE_CAPACITY: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct MatchCacheKey {
    options: Components,
    best_fit: bool,
}

#[derive(Debug, Default)]
struct MatchCache {
    entries: HashMap<MatchCacheKey, (Format, RangeSource)>,
    order: VecDeque<MatchCacheKey>,
}

impl MatchCache {
    fn get(&self, key: &MatchCacheKey) -> Option<(Format, RangeSource)> {
        self.entries.get(key).cloned()
    }

    fn insert(&mut self, key: MatchCacheKey, value: (Format, RangeSource)) {
        if let Some(existing) = self.entries.get_mut(&key) {
            *existing = value;
            return;
        }
        if self.entries.len() >= MATCH_CACHE_CAPACITY {
            if let Some(oldest) = self.order.pop_front() {
                self.entries.remove(&oldest);
            }
        }
        self.order.push_back(key);
        self.entries.insert(key, value);
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Widths<T> {
    pub narrow: T,
    pub short: T,
    pub long: T,
}
impl<T> Widths<T> {
    pub fn get(&self, width: TextWidth) -> &T {
        match width {
            TextWidth::Narrow => &self.narrow,
            TextWidth::Short => &self.short,
            TextWidth::Long => &self.long,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HourCycle {
    H11,
    H12,
    H23,
    H24,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LeapMonthPatterns {
    pub numeric: String,
    pub format: Widths<String>,
    pub standalone: Widths<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarNames {
    pub era: Widths<BTreeMap<String, String>>,
    pub month: Widths<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub month_standalone: Option<Widths<Vec<String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year_names: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leap_month_patterns: Option<LeapMonthPatterns>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TimeZoneNames {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long: Option<[String; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short: Option<[String; 2]>,
    #[serde(rename = "shortGeneric", skip_serializing_if = "Option::is_none")]
    pub short_generic: Option<String>,
    #[serde(rename = "longGeneric", skip_serializing_if = "Option::is_none")]
    pub long_generic: Option<String>,
    #[serde(rename = "longStandard", skip_serializing_if = "Option::is_none")]
    pub long_standard: Option<String>,
    #[serde(rename = "longDaylight", skip_serializing_if = "Option::is_none")]
    pub long_daylight: Option<String>,
    #[serde(rename = "shortStandard", skip_serializing_if = "Option::is_none")]
    pub short_standard: Option<String>,
    #[serde(rename = "shortDaylight", skip_serializing_if = "Option::is_none")]
    pub short_daylight: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DayPeriodRule {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub am: String,
    pub pm: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_periods: Option<Widths<BTreeMap<String, String>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_period_rules: Option<Vec<DayPeriodRule>>,
    pub weekday: Widths<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekday_standalone: Option<Widths<Vec<String>>>,
    #[serde(default)]
    pub time_zone_name: BTreeMap<String, TimeZoneNames>,
    pub gmt_format: String,
    pub hour_format: String,
    pub hour_cycle: HourCycle,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hour_cycle12: Option<HourCycle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hour_cycle24: Option<HourCycle>,
    #[serde(rename = "nu")]
    pub numbering_systems: Vec<String>,
    #[serde(rename = "ca")]
    pub calendar_preferences: Vec<String>,
    #[serde(rename = "hc")]
    pub hour_cycles: Vec<Option<HourCycle>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCalendar {
    #[serde(flatten)]
    names: CalendarNames,
    date_format: Styles<String>,
    time_format: Styles<String>,
    date_time_format: Styles<String>,
    date_time_format_at_time: Option<Styles<String>>,
    interval_formats: IntervalFormats,
    #[serde(default)]
    interval_format_templates: IntervalFormatTemplates,
}

impl RawCalendar {
    fn with_formats(self, formats: RawPatterns) -> CalendarLocale {
        self.with_formats_and_intervals(formats, None)
    }

    fn with_formats_and_intervals(
        self,
        formats: RawPatterns,
        lazy_intervals: Option<LazyIntervals>,
    ) -> CalendarLocale {
        // ECMA-402 §11.2.3 keeps names in the selected calendar's record.
        // https://tc39.es/ecma402/#sec-intl.datetimeformat-internal-slots
        CalendarLocale {
            names: self.names,
            raw: CalendarPatterns {
                formats,
                date_format: self.date_format,
                time_format: self.time_format,
                date_time_format: self.date_time_format,
                date_time_format_at_time: self.date_time_format_at_time,
                interval_formats: self.interval_formats,
                interval_format_templates: self.interval_format_templates,
                lazy_intervals,
                template_index: OnceLock::new(),
            },
            formats: OnceLock::new(),
            format_summaries: OnceLock::new(),
            formats_from: None,
            styles: OnceLock::new(),
            styles_single: OnceLock::new(),
            match_cache: Mutex::new(MatchCache::default()),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawData {
    #[serde(flatten)]
    metadata: Metadata,
    #[serde(flatten)]
    gregory: RawCalendar,
    formats: RawPatterns<RawPatterns>,
    #[serde(default)]
    calendar_data: BTreeMap<String, RawCalendar>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(transparent)]
struct ArcNumberData(#[serde(deserialize_with = "deserialize_numbers")] Arc<NumberData>);
fn deserialize_numbers<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Arc<NumberData>, D::Error> {
    NumberData::deserialize(deserializer).map(Arc::new)
}

#[derive(Clone, Deserialize)]
pub(crate) struct RawLocale {
    pub locale: String,
    data: RawData,
    number: Option<ArcNumberData>,
}

#[derive(Clone, Deserialize)]
pub(crate) struct CalendarPatch {
    pub locale: String,
    pub calendar: String,
    data: RawCalendar,
    formats: RawPatterns,
}

impl RawLocale {
    pub(crate) fn apply(&mut self, patch: &CalendarPatch) {
        if !self
            .data
            .metadata
            .calendar_preferences
            .contains(&patch.calendar)
        {
            self.data
                .metadata
                .calendar_preferences
                .push(patch.calendar.clone());
        }
        if let Some((_, formats)) = self
            .data
            .formats
            .0
            .iter_mut()
            .find(|(calendar, _)| calendar == &patch.calendar)
        {
            *formats = patch.formats.clone();
        } else {
            self.data
                .formats
                .0
                .push((patch.calendar.clone(), patch.formats.clone()));
        }
        self.data
            .calendar_data
            .insert(patch.calendar.clone(), patch.data.clone());
    }
}

#[derive(Debug)]
pub struct CalendarLocale {
    pub names: CalendarNames,
    raw: CalendarPatterns,
    formats: OnceLock<Result<Vec<Format>, Error>>,
    format_summaries: OnceLock<Result<Vec<FormatSummary>, Error>>,
    // ISO shares format lists even when localized names/styles differ.
    formats_from: Option<Arc<CalendarLocale>>,
    styles: OnceLock<Result<StyleData, Error>>,
    styles_single: OnceLock<Result<StyleData, Error>>,
    match_cache: Mutex<MatchCache>,
}

impl CalendarLocale {
    pub(crate) fn cached_match<F>(
        &self,
        options: Components,
        best_fit: bool,
        compute: F,
    ) -> Result<(Format, RangeSource), Error>
    where
        F: FnOnce() -> Result<(Format, RangeSource), Error>,
    {
        let key = MatchCacheKey { options, best_fit };
        if let Ok(cache) = self.match_cache.lock() {
            if let Some(hit) = cache.get(&key) {
                return Ok(hit);
            }
        }
        let result = compute()?;
        if let Ok(mut cache) = self.match_cache.lock() {
            cache.insert(key, result.clone());
        }
        Ok(result)
    }

    pub fn interval_fallback(&self) -> &str {
        self.raw.interval_fallback()
    }

    pub fn formats(&self) -> Result<&[Format], Error> {
        if let Some(source) = &self.formats_from {
            return source.formats();
        }
        self.formats
            .get_or_init(|| self.raw.formats())
            .as_ref()
            .map(Vec::as_slice)
            .map_err(|error| *error)
    }

    pub(crate) fn format_summaries(&self) -> Result<&[FormatSummary], Error> {
        if let Some(source) = &self.formats_from {
            return source.format_summaries();
        }
        self.format_summaries
            .get_or_init(|| self.raw.format_summaries())
            .as_ref()
            .map(Vec::as_slice)
            .map_err(|error| *error)
    }

    pub(crate) fn parse_format_single(&self, index: usize) -> Result<Format, Error> {
        if let Some(source) = &self.formats_from {
            return source.parse_format_single(index);
        }
        self.raw.parse_format_single(index)
    }

    pub(crate) fn find_skeleton_single(&self, skeleton: &str) -> Result<Option<Format>, Error> {
        if let Some(source) = &self.formats_from {
            return source.find_skeleton_single(skeleton);
        }
        self.raw.find_skeleton_single(skeleton)
    }

    pub(crate) fn parse_format_with_ranges(
        &self,
        skeleton: &str,
        raw: &str,
    ) -> Result<Format, Error> {
        if let Some(source) = &self.formats_from {
            return source.parse_format_with_ranges(skeleton, raw);
        }
        self.raw.parse_format_full(skeleton, raw, true)
    }

    pub(crate) fn parse_style_with_ranges(
        &self,
        skeleton: &str,
        raw: &str,
    ) -> Result<Format, Error> {
        self.raw.parse_format_full(skeleton, raw, false)
    }

    pub(crate) fn styles_single(&self) -> Result<&StyleData, Error> {
        self.styles_single
            .get_or_init(|| self.raw.styles_single())
            .as_ref()
            .map_err(|error| *error)
    }

    pub fn styles(&self) -> Result<&StyleData, Error> {
        self.styles
            .get_or_init(|| self.raw.styles())
            .as_ref()
            .map_err(|error| *error)
    }
}

fn resolve_one_level_filtered(
    value: formatjs_intl_data::Value,
    pool: Option<&'static formatjs_intl_data::Pool>,
    path: &[&str],
    filter: &mut dyn FnMut(&[&str]) -> KeyAction,
) -> Result<formatjs_intl_data::Value, Error> {
    if let Some(pool) = pool
        && let Some(resolved) = pool
            .resolve_one_filtered(&value, path, filter)
            .map_err(|_| Error::InvalidLocaleData)?
    {
        return Ok(resolved);
    }
    Ok(value)
}

fn empty_interval_formats_value() -> formatjs_intl_data::Value {
    formatjs_intl_data::Value::Map(vec![(
        formatjs_intl_data::Value::Text("intervalFormatFallback".into()),
        formatjs_intl_data::Value::Text(String::new()),
    )])
}

fn ensure_map_entry(
    entries: &mut Vec<(formatjs_intl_data::Value, formatjs_intl_data::Value)>,
    key: &str,
    value: formatjs_intl_data::Value,
) {
    if !entries
        .iter()
        .any(|(k, _)| matches!(k, formatjs_intl_data::Value::Text(s) if s == key))
    {
        entries.push((formatjs_intl_data::Value::Text(key.into()), value));
    }
}

fn extract_raw_patterns(
    mut value: formatjs_intl_data::Value,
    pool: Option<&'static formatjs_intl_data::Pool>,
) -> Result<RawPatterns, Error> {
    formatjs_intl_data::expand_pool_value(&mut value, pool)
        .map_err(|_| Error::InvalidLocaleData)?;
    let formatjs_intl_data::Value::Map(entries) = value else {
        return Err(Error::InvalidLocaleData);
    };
    let mut out = Vec::with_capacity(entries.len());
    for (k, v) in entries {
        let (formatjs_intl_data::Value::Text(key), formatjs_intl_data::Value::Text(val)) = (k, v)
        else {
            return Err(Error::InvalidLocaleData);
        };
        out.push((key, val));
    }
    Ok(RawPatterns(out))
}

fn load_compiled_intervals(
    compiled: &'static formatjs_intl_data::Compiled<RawLocale>,
    calendar_override: Option<&str>,
) -> Result<(IntervalFormats, IntervalFormatTemplates), Error> {
    let pool = compiled.pool();
    let mut filter = |path: &[&str]| -> KeyAction {
        match (calendar_override, path) {
            (_, ["data"]) => KeyAction::Descend,
            (Some(_), ["data", "calendarData"]) => KeyAction::Descend,
            (Some(cal), ["data", "calendarData", name]) if *name == cal => KeyAction::Descend,
            (
                Some(cal),
                [
                    "data",
                    "calendarData",
                    name,
                    "intervalFormats" | "intervalFormatTemplates",
                ],
            ) if *name == cal => KeyAction::DecodeAll,
            (None, ["data", "intervalFormats" | "intervalFormatTemplates"]) => KeyAction::DecodeAll,
            _ => KeyAction::Skip,
        }
    };
    let root = resolve_one_level_filtered(
        compiled
            .resolve_filtered(&mut filter)
            .map_err(|_| Error::InvalidLocaleData)?,
        pool,
        &[],
        &mut filter,
    )?;
    let formatjs_intl_data::Value::Map(mut root_entries) = root else {
        return Err(Error::InvalidLocaleData);
    };
    let data_val = take_map_entry(&mut root_entries, "data").ok_or(Error::InvalidLocaleData)?;
    let formatjs_intl_data::Value::Map(mut data_entries) =
        resolve_one_level_filtered(data_val, pool, &["data"], &mut filter)?
    else {
        return Err(Error::InvalidLocaleData);
    };
    let mut target_entries = if let Some(cal) = calendar_override {
        let cal_data_val =
            take_map_entry(&mut data_entries, "calendarData").ok_or(Error::InvalidLocaleData)?;
        let formatjs_intl_data::Value::Map(mut cal_entries) =
            resolve_one_level_filtered(cal_data_val, pool, &["data", "calendarData"], &mut filter)?
        else {
            return Err(Error::InvalidLocaleData);
        };
        let cal_val = take_map_entry(&mut cal_entries, cal).ok_or(Error::InvalidLocaleData)?;
        let formatjs_intl_data::Value::Map(entries) =
            resolve_one_level_filtered(cal_val, pool, &["data", "calendarData", cal], &mut filter)?
        else {
            return Err(Error::InvalidLocaleData);
        };
        entries
    } else {
        data_entries
    };
    let formats_val =
        take_map_entry(&mut target_entries, "intervalFormats").ok_or(Error::InvalidLocaleData)?;
    let interval_formats: IntervalFormats =
        formatjs_intl_data::expand_and_deserialize(formats_val, pool)
            .map_err(|_| Error::InvalidLocaleData)?;
    let templates: IntervalFormatTemplates =
        if let Some(tpl_val) = take_map_entry(&mut target_entries, "intervalFormatTemplates") {
            formatjs_intl_data::expand_and_deserialize(tpl_val, pool)
                .map_err(|_| Error::InvalidLocaleData)?
        } else {
            IntervalFormatTemplates::default()
        };
    Ok((interval_formats, templates))
}

fn number_key_action(path: &[&str]) -> KeyAction {
    match path {
        ["number"] => KeyAction::Descend,
        ["number", "data"] => KeyAction::Descend,
        ["number", "data", "currencies" | "units"] => KeyAction::Skip,
        ["number", "data", "numbers"] => KeyAction::Descend,
        ["number", "data", "numbers", "patternPlans"] => KeyAction::Skip,
        ["number", "data", "numbers", "decimal"] => KeyAction::Descend,
        ["number", "data", "numbers", "decimal", _] => KeyAction::Descend,
        ["number", "data", "numbers", "decimal", _, "long" | "short"] => KeyAction::Skip,
        ["number", ..] => KeyAction::DecodeAll,
        _ => KeyAction::Skip,
    }
}

struct LazyNumberData {
    raw: Mutex<Option<formatjs_intl_data::Value>>,
    pool: Option<&'static formatjs_intl_data::Pool>,
    loaded: OnceLock<Result<Arc<NumberData>, Error>>,
}
impl LazyNumberData {
    fn new(
        raw: formatjs_intl_data::Value,
        pool: Option<&'static formatjs_intl_data::Pool>,
    ) -> Self {
        Self {
            raw: Mutex::new(Some(raw)),
            pool,
            loaded: OnceLock::new(),
        }
    }
    fn get(&self) -> Result<&Arc<NumberData>, Error> {
        self.loaded
            .get_or_init(|| {
                let mut number_val = self
                    .raw
                    .lock()
                    .map_err(|_| Error::InvalidLocaleData)?
                    .take()
                    .ok_or(Error::MissingNumberData)?;
                let mut filter = number_key_action;
                formatjs_intl_data::expand_pool_value_filtered(
                    &mut number_val,
                    self.pool,
                    &["number"],
                    &mut filter,
                )
                .map_err(|_| Error::InvalidLocaleData)?;
                if matches!(number_val, formatjs_intl_data::Value::Null) {
                    return Err(Error::MissingNumberData);
                }
                // Populate empty maps for required NumberData fields pruned above
                // (DateTimeFormat only formats plain decimal integers/fractions).
                if let formatjs_intl_data::Value::Map(ref mut num_entries) = number_val
                    && let Some((_, formatjs_intl_data::Value::Map(data_entries))) = num_entries
                        .iter_mut()
                        .find(|(k, _)| matches!(k, formatjs_intl_data::Value::Text(s) if s == "data"))
                {
                    ensure_map_entry(
                        data_entries,
                        "currencies",
                        formatjs_intl_data::Value::Map(Vec::new()),
                    );
                    ensure_map_entry(
                        data_entries,
                        "units",
                        formatjs_intl_data::Value::Map(vec![
                            (
                                formatjs_intl_data::Value::Text("simple".into()),
                                formatjs_intl_data::Value::Map(Vec::new()),
                            ),
                            (
                                formatjs_intl_data::Value::Text("compound".into()),
                                formatjs_intl_data::Value::Map(Vec::new()),
                            ),
                        ]),
                    );
                    if let Some((_, formatjs_intl_data::Value::Map(numbers_entries))) = data_entries
                        .iter_mut()
                        .find(|(k, _)| matches!(k, formatjs_intl_data::Value::Text(s) if s == "numbers"))
                    {
                        if let Some((_, formatjs_intl_data::Value::Map(decimal_entries))) =
                            numbers_entries.iter_mut().find(
                                |(k, _)| matches!(k, formatjs_intl_data::Value::Text(s) if s == "decimal"),
                            )
                        {
                            for (_, dec_val) in decimal_entries {
                                if let formatjs_intl_data::Value::Map(dec_fields) = dec_val {
                                    ensure_map_entry(
                                        dec_fields,
                                        "long",
                                        formatjs_intl_data::Value::Map(Vec::new()),
                                    );
                                    ensure_map_entry(
                                        dec_fields,
                                        "short",
                                        formatjs_intl_data::Value::Map(Vec::new()),
                                    );
                                }
                            }
                        }
                    }
                }
                let data: NumberData = number_val
                    .deserialized()
                    .map_err(|_| Error::InvalidLocaleData)?;
                Ok(Arc::new(data))
            })
            .as_ref()
            .map_err(|error| *error)
    }
}
impl fmt::Debug for LazyNumberData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LazyNumberData")
            .field("loaded", &self.loaded.get().is_some())
            .finish()
    }
}

#[derive(Debug)]
enum NumberEntry {
    Ready(Option<Arc<NumberData>>),
    Lazy(LazyNumberData),
}

struct LazyTimeZoneNames {
    compiled: &'static formatjs_intl_data::Compiled<RawLocale>,
    loaded: OnceLock<BTreeMap<String, TimeZoneNames>>,
}
impl LazyTimeZoneNames {
    fn new(compiled: &'static formatjs_intl_data::Compiled<RawLocale>) -> Self {
        Self {
            compiled,
            loaded: OnceLock::new(),
        }
    }
    fn get(&self, id: &str) -> Option<&TimeZoneNames> {
        self.loaded
            .get_or_init(|| {
                let pool = self.compiled.pool();
                let mut filter = |path: &[&str]| -> KeyAction {
                    match path {
                        ["data"] => KeyAction::Descend,
                        ["data", "timeZoneName"] => KeyAction::DecodeAll,
                        _ => KeyAction::Skip,
                    }
                };
                let Ok(root) = self.compiled.resolve_filtered(&mut filter) else {
                    return BTreeMap::new();
                };
                let Ok(formatjs_intl_data::Value::Map(mut root_entries)) =
                    resolve_one_level_filtered(root, pool, &[], &mut filter)
                else {
                    return BTreeMap::new();
                };
                let Some(data_val) = take_map_entry(&mut root_entries, "data") else {
                    return BTreeMap::new();
                };
                let Ok(formatjs_intl_data::Value::Map(mut data_entries)) =
                    resolve_one_level_filtered(data_val, pool, &["data"], &mut filter)
                else {
                    return BTreeMap::new();
                };
                let Some(tz_val) = take_map_entry(&mut data_entries, "timeZoneName") else {
                    return BTreeMap::new();
                };
                formatjs_intl_data::expand_and_deserialize(tz_val, pool).unwrap_or_default()
            })
            .get(id)
    }
}
impl fmt::Debug for LazyTimeZoneNames {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LazyTimeZoneNames")
            .field("loaded", &self.loaded.get().is_some())
            .finish()
    }
}

struct LazyCalendar {
    compiled: &'static formatjs_intl_data::Compiled<RawLocale>,
    name: String,
    has_own_formats: bool,
    formats_from: Option<Arc<CalendarLocale>>,
    loaded: OnceLock<Result<Arc<CalendarLocale>, Error>>,
}
impl LazyCalendar {
    fn new(
        compiled: &'static formatjs_intl_data::Compiled<RawLocale>,
        name: String,
        has_own_formats: bool,
        formats_from: Option<Arc<CalendarLocale>>,
    ) -> Self {
        Self {
            compiled,
            name,
            has_own_formats,
            formats_from,
            loaded: OnceLock::new(),
        }
    }
    fn get(&self) -> Result<Arc<CalendarLocale>, Error> {
        self.loaded
            .get_or_init(|| {
                let pool = self.compiled.pool();
                let cal_name = self.name.as_str();
                let want_formats = self.has_own_formats;
                let mut filter = |path: &[&str]| -> KeyAction {
                    match path {
                        ["data"] => KeyAction::Descend,
                        ["data", "formats"] if want_formats => KeyAction::Descend,
                        ["data", "formats", name] if want_formats && *name == cal_name => {
                            KeyAction::DecodeAll
                        }
                        ["data", "formats", ..] => KeyAction::Skip,
                        ["data", "calendarData"] => KeyAction::Descend,
                        ["data", "calendarData", name] if *name == cal_name => KeyAction::Descend,
                        [
                            "data",
                            "calendarData",
                            name,
                            "intervalFormats" | "intervalFormatTemplates",
                        ] if *name == cal_name => KeyAction::Skip,
                        ["data", "calendarData", name, _] if *name == cal_name => {
                            KeyAction::DecodeAll
                        }
                        ["data", "calendarData", ..] => KeyAction::Skip,
                        [
                            "data",
                            "timeZoneName" | "intervalFormats" | "intervalFormatTemplates",
                        ] => KeyAction::Skip,
                        ["data", _] => KeyAction::DecodeAll,
                        _ => KeyAction::Skip,
                    }
                };
                let root = resolve_one_level_filtered(
                    self.compiled
                        .resolve_filtered(&mut filter)
                        .map_err(|_| Error::InvalidLocaleData)?,
                    pool,
                    &[],
                    &mut filter,
                )?;
                let formatjs_intl_data::Value::Map(mut root_entries) = root else {
                    return Err(Error::InvalidLocaleData);
                };
                let data_val =
                    take_map_entry(&mut root_entries, "data").ok_or(Error::InvalidLocaleData)?;
                let formatjs_intl_data::Value::Map(mut data_entries) =
                    resolve_one_level_filtered(data_val, pool, &["data"], &mut filter)?
                else {
                    return Err(Error::InvalidLocaleData);
                };

                let formats: RawPatterns = if self.has_own_formats {
                    let formats_val = take_map_entry(&mut data_entries, "formats")
                        .ok_or(Error::InvalidLocaleData)?;
                    let formatjs_intl_data::Value::Map(mut fmt_entries) =
                        resolve_one_level_filtered(
                            formats_val,
                            pool,
                            &["data", "formats"],
                            &mut filter,
                        )?
                    else {
                        return Err(Error::InvalidLocaleData);
                    };
                    if let Some(val) = take_map_entry(&mut fmt_entries, &self.name) {
                        extract_raw_patterns(val, pool)?
                    } else {
                        RawPatterns::default()
                    }
                } else {
                    RawPatterns::default()
                };

                let cal_val =
                    if let Some(cal_data_val) = take_map_entry(&mut data_entries, "calendarData") {
                        let formatjs_intl_data::Value::Map(mut cal_entries) =
                            resolve_one_level_filtered(
                                cal_data_val,
                                pool,
                                &["data", "calendarData"],
                                &mut filter,
                            )?
                        else {
                            return Err(Error::InvalidLocaleData);
                        };
                        take_map_entry(&mut cal_entries, &self.name)
                    } else {
                        None
                    };

                let (raw_cal, has_own_cal_data): (RawCalendar, bool) = if let Some(val) = cal_val {
                    let mut resolved = resolve_one_level_filtered(
                        val,
                        pool,
                        &["data", "calendarData", cal_name],
                        &mut filter,
                    )?;
                    if let formatjs_intl_data::Value::Map(ref mut entries) = resolved {
                        ensure_map_entry(
                            entries,
                            "intervalFormats",
                            empty_interval_formats_value(),
                        );
                    }
                    (
                        formatjs_intl_data::expand_and_deserialize(resolved, pool)
                            .map_err(|_| Error::InvalidLocaleData)?,
                        true,
                    )
                } else {
                    ensure_map_entry(
                        &mut data_entries,
                        "intervalFormats",
                        empty_interval_formats_value(),
                    );
                    (
                        formatjs_intl_data::expand_and_deserialize(
                            formatjs_intl_data::Value::Map(data_entries),
                            pool,
                        )
                        .map_err(|_| Error::InvalidLocaleData)?,
                        false,
                    )
                };

                let lazy_intervals = LazyIntervals::new(
                    self.compiled,
                    has_own_cal_data.then(|| self.name.clone()),
                    load_compiled_intervals,
                );
                let mut calendar =
                    raw_cal.with_formats_and_intervals(formats, Some(lazy_intervals));
                calendar.formats_from = self.formats_from.clone();
                calendar.styles_single()?;
                Ok(Arc::new(calendar))
            })
            .clone()
    }
}
impl fmt::Debug for LazyCalendar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LazyCalendar")
            .field("loaded", &self.loaded.get().is_some())
            .finish()
    }
}

#[derive(Debug)]
enum CalendarEntry {
    Ready(Arc<CalendarLocale>),
    Lazy(LazyCalendar),
}

fn take_map_entry(
    entries: &mut Vec<(formatjs_intl_data::Value, formatjs_intl_data::Value)>,
    key: &str,
) -> Option<formatjs_intl_data::Value> {
    let pos = entries
        .iter()
        .position(|(k, _)| matches!(k, formatjs_intl_data::Value::Text(s) if s == key))?;
    Some(entries.swap_remove(pos).1)
}

fn split_calendar_names_filtered(
    map_value: formatjs_intl_data::Value,
    pool: Option<&'static formatjs_intl_data::Pool>,
    path: &[&str],
    filter: &mut dyn FnMut(&[&str]) -> KeyAction,
) -> Result<(Option<formatjs_intl_data::Value>, Vec<String>), Error> {
    let resolved = resolve_one_level_filtered(map_value, pool, path, filter)?;
    let formatjs_intl_data::Value::Map(entries) = resolved else {
        return Err(Error::InvalidLocaleData);
    };
    let mut gregory_val = None;
    let mut lazy = Vec::new();
    for (k, v) in entries {
        let formatjs_intl_data::Value::Text(name) = k else {
            return Err(Error::InvalidLocaleData);
        };
        if name == "gregory" {
            gregory_val = Some(v);
        } else {
            lazy.push(name);
        }
    }
    Ok((gregory_val, lazy))
}

#[derive(Debug)]
pub struct LocaleData {
    pub locale: String,
    pub metadata: Metadata,
    lazy_time_zone_names: Option<LazyTimeZoneNames>,
    number: NumberEntry,
    calendars: BTreeMap<String, CalendarEntry>,
}

impl LocaleData {
    pub fn from_json(json: &str) -> Result<Self, Error> {
        Self::from_raw(serde_json::from_str(json).map_err(|_| Error::InvalidLocaleData)?)
    }

    pub(crate) fn from_compiled(
        compiled: &'static formatjs_intl_data::Compiled<RawLocale>,
    ) -> Result<Self, Error> {
        let pool = compiled.pool();
        let mut filter = |path: &[&str]| -> KeyAction {
            match path {
                ["locale"] => KeyAction::DecodeAll,
                ["number", ..] => number_key_action(path),
                ["data"] => KeyAction::Descend,
                ["data", "timeZoneName"] => KeyAction::KeyOnly,
                ["data", "intervalFormats" | "intervalFormatTemplates"] => KeyAction::Skip,
                ["data", "formats"] => KeyAction::Descend,
                ["data", "formats", "gregory"] => KeyAction::DecodeAll,
                ["data", "formats", _] => KeyAction::KeyOnly,
                ["data", "calendarData"] => KeyAction::Descend,
                ["data", "calendarData", "gregory"] => KeyAction::Descend,
                [
                    "data",
                    "calendarData",
                    "gregory",
                    "intervalFormats" | "intervalFormatTemplates",
                ] => KeyAction::Skip,
                ["data", "calendarData", "gregory", _] => KeyAction::DecodeAll,
                ["data", "calendarData", _] => KeyAction::KeyOnly,
                ["data", _] => KeyAction::DecodeAll,
                _ => KeyAction::Skip,
            }
        };
        let mut root = resolve_one_level_filtered(
            compiled
                .resolve_filtered(&mut filter)
                .map_err(|_| Error::InvalidLocaleData)?,
            pool,
            &[],
            &mut filter,
        )?;
        let formatjs_intl_data::Value::Map(root_entries) = &mut root else {
            return Err(Error::InvalidLocaleData);
        };
        let number_val = take_map_entry(root_entries, "number");

        let data_pos = root_entries
            .iter()
            .position(|(k, _)| matches!(k, formatjs_intl_data::Value::Text(s) if s == "data"))
            .ok_or(Error::InvalidLocaleData)?;
        let data_val = std::mem::replace(
            &mut root_entries[data_pos].1,
            formatjs_intl_data::Value::Null,
        );
        let mut data_val = resolve_one_level_filtered(data_val, pool, &["data"], &mut filter)?;
        let formatjs_intl_data::Value::Map(data_entries) = &mut data_val else {
            return Err(Error::InvalidLocaleData);
        };

        let has_time_zone_name = take_map_entry(data_entries, "timeZoneName").is_some();

        let formats_val =
            take_map_entry(data_entries, "formats").ok_or(Error::InvalidLocaleData)?;
        let (gregory_formats_val, lazy_format_names) =
            split_calendar_names_filtered(formats_val, pool, &["data", "formats"], &mut filter)?;
        let gregory_formats =
            extract_raw_patterns(gregory_formats_val.ok_or(Error::InvalidLocaleData)?, pool)?;
        data_entries.push((
            formatjs_intl_data::Value::Text("formats".into()),
            formatjs_intl_data::Value::Map(Vec::new()),
        ));
        ensure_map_entry(
            data_entries,
            "intervalFormats",
            empty_interval_formats_value(),
        );

        let has_iso8601_cal_data = if let Some(cal_data_val) =
            take_map_entry(data_entries, "calendarData")
        {
            let (gregory_cal_data, lazy_cal_names) = split_calendar_names_filtered(
                cal_data_val,
                pool,
                &["data", "calendarData"],
                &mut filter,
            )?;
            if let Some(cal_val) = gregory_cal_data {
                let mut resolved = resolve_one_level_filtered(
                    cal_val,
                    pool,
                    &["data", "calendarData", "gregory"],
                    &mut filter,
                )?;
                if let formatjs_intl_data::Value::Map(ref mut entries) = resolved {
                    ensure_map_entry(entries, "intervalFormats", empty_interval_formats_value());
                }
                data_entries.push((
                    formatjs_intl_data::Value::Text("calendarData".into()),
                    formatjs_intl_data::Value::Map(vec![(
                        formatjs_intl_data::Value::Text("gregory".into()),
                        resolved,
                    )]),
                ));
            }
            lazy_cal_names.iter().any(|name| name == "iso8601")
        } else {
            false
        };

        root_entries[data_pos].1 = data_val;

        let raw: RawLocale = formatjs_intl_data::expand_and_deserialize(root, pool)
            .map_err(|_| Error::InvalidLocaleData)?;
        Self::from_raw_with_lazy(
            raw,
            gregory_formats,
            compiled,
            has_time_zone_name,
            number_val,
            lazy_format_names,
            has_iso8601_cal_data,
        )
    }

    fn from_raw_with_lazy(
        raw: RawLocale,
        gregory_formats: RawPatterns,
        compiled: &'static formatjs_intl_data::Compiled<RawLocale>,
        has_time_zone_name: bool,
        number_val: Option<formatjs_intl_data::Value>,
        lazy_format_names: Vec<String>,
        has_iso8601_cal_data: bool,
    ) -> Result<Self, Error> {
        let RawLocale {
            locale,
            mut data,
            number: _,
        } = raw;
        let gregory_override = data.calendar_data.contains_key("gregory");
        if gregory_override {
            data.gregory
                .clone()
                .with_formats(RawPatterns::default())
                .styles_single()?;
        }

        let gregory_raw = data.calendar_data.remove("gregory").unwrap_or(data.gregory);
        let gregory_intervals = LazyIntervals::new(
            compiled,
            gregory_override.then(|| "gregory".to_owned()),
            load_compiled_intervals,
        );
        let gregory = Arc::new(
            gregory_raw.with_formats_and_intervals(gregory_formats, Some(gregory_intervals)),
        );
        if !gregory_override {
            gregory.styles_single()?;
        }

        let mut calendars = BTreeMap::new();
        calendars.insert("gregory".into(), CalendarEntry::Ready(gregory.clone()));

        for calendar in lazy_format_names {
            calendars.insert(
                calendar.clone(),
                CalendarEntry::Lazy(LazyCalendar::new(compiled, calendar, true, None)),
            );
        }

        if !calendars.contains_key("iso8601") {
            if gregory_override || has_iso8601_cal_data {
                calendars.insert(
                    "iso8601".into(),
                    CalendarEntry::Lazy(LazyCalendar::new(
                        compiled,
                        "iso8601".into(),
                        false,
                        Some(gregory),
                    )),
                );
            } else {
                calendars.insert("iso8601".into(), CalendarEntry::Ready(gregory));
            }
        }

        // ECMA-402 §6.9.1 requires ISO 8601 even for legacy locale packs.
        // https://tc39.es/ecma402/#sec-availablecalendars
        let mut metadata = data.metadata;
        if !metadata
            .calendar_preferences
            .iter()
            .any(|name| name == "iso8601")
        {
            metadata.calendar_preferences.push("iso8601".into());
        }
        Ok(Self {
            locale,
            metadata,
            lazy_time_zone_names: has_time_zone_name.then(|| LazyTimeZoneNames::new(compiled)),
            number: match number_val {
                Some(val) if !matches!(val, formatjs_intl_data::Value::Null) => {
                    NumberEntry::Lazy(LazyNumberData::new(val, compiled.pool()))
                }
                _ => NumberEntry::Ready(None),
            },
            calendars,
        })
    }

    pub(crate) fn from_raw(raw: RawLocale) -> Result<Self, Error> {
        let RawLocale {
            locale,
            data,
            number,
        } = raw;
        let gregory_override = data.calendar_data.contains_key("gregory");
        if gregory_override {
            data.gregory
                .clone()
                .with_formats(RawPatterns::default())
                .styles_single()?;
        }
        let mut calendars = BTreeMap::new();
        for (calendar, formats) in data.formats.0 {
            let raw = data
                .calendar_data
                .get(&calendar)
                .unwrap_or(&data.gregory)
                .clone();
            calendars.insert(
                calendar,
                CalendarEntry::Ready(Arc::new(raw.with_formats(formats))),
            );
        }
        let gregory = match calendars.get("gregory") {
            Some(CalendarEntry::Ready(gregory)) => gregory.clone(),
            _ => return Err(Error::InvalidLocaleData),
        };
        if !gregory_override {
            gregory.styles_single()?;
        }
        let iso = if let Some(CalendarEntry::Ready(iso)) = calendars.get("iso8601") {
            iso.clone()
        } else if gregory_override || data.calendar_data.contains_key("iso8601") {
            let raw = data
                .calendar_data
                .get("iso8601")
                .unwrap_or(&data.gregory)
                .clone();
            let mut iso = raw.with_formats(RawPatterns::default());
            iso.formats_from = Some(gregory);
            Arc::new(iso)
        } else {
            gregory
        };
        calendars.insert("iso8601".into(), CalendarEntry::Ready(iso));
        // ECMA-402 §6.9.1 requires ISO 8601 even for legacy locale packs.
        // https://tc39.es/ecma402/#sec-availablecalendars
        let mut metadata = data.metadata;
        if !metadata
            .calendar_preferences
            .iter()
            .any(|name| name == "iso8601")
        {
            metadata.calendar_preferences.push("iso8601".into());
        }
        Ok(Self {
            locale,
            metadata,
            lazy_time_zone_names: None,
            number: NumberEntry::Ready(number.map(|number| number.0)),
            calendars,
        })
    }

    pub fn time_zone_name(&self, id: &str) -> Option<&TimeZoneNames> {
        if let Some(lazy) = &self.lazy_time_zone_names {
            lazy.get(id)
        } else {
            self.metadata.time_zone_name.get(id)
        }
    }

    pub fn numbers(&self) -> Result<&Arc<NumberData>, Error> {
        match &self.number {
            NumberEntry::Ready(number) => number.as_ref().ok_or(Error::MissingNumberData),
            NumberEntry::Lazy(lazy) => lazy.get(),
        }
    }

    pub fn calendar_names(&self) -> impl Iterator<Item = &str> {
        self.calendars.keys().map(String::as_str)
    }

    pub fn calendar(&self, calendar: &str) -> Result<Arc<CalendarLocale>, Error> {
        match self.calendars.get(calendar).ok_or(Error::MissingCalendar)? {
            CalendarEntry::Ready(calendar) => {
                calendar.styles_single()?;
                Ok(calendar.clone())
            }
            CalendarEntry::Lazy(lazy) => lazy.get(),
        }
    }

    pub fn calendar_candidates(&self) -> impl Iterator<Item = &str> {
        self.metadata
            .calendar_preferences
            .iter()
            .filter(|calendar| self.calendars.contains_key(*calendar))
            .map(String::as_str)
    }

    pub fn available_calendars(&self, providers: &CalendarRegistry) -> Vec<String> {
        self.calendar_candidates()
            .filter(|calendar| providers.contains(calendar))
            .map(str::to_owned)
            .collect()
    }
}

impl<'de> Deserialize<'de> for LocaleData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::from_raw(RawLocale::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::{NumericWidth, TextWidth, Width, ZoneWidth};

    fn dummy_value() -> (Format, RangeSource) {
        let format = Format::parse("yMd", "M/d/y").expect("valid dummy pattern");
        (format, RangeSource::Fallback)
    }

    #[test]
    fn match_cache_enforces_bounded_fifo_capacity() {
        let mut cache = MatchCache::default();
        let value = dummy_value();
        let widths = [
            None,
            Some(NumericWidth::Numeric),
            Some(NumericWidth::TwoDigit),
        ];
        let text_widths = [
            None,
            Some(TextWidth::Narrow),
            Some(TextWidth::Short),
            Some(TextWidth::Long),
        ];
        let mut keys = Vec::new();
        for year in widths {
            for day in widths {
                for weekday in text_widths {
                    for best_fit in [false, true] {
                        let key = MatchCacheKey {
                            options: Components {
                                year,
                                day,
                                weekday,
                                ..Components::default()
                            },
                            best_fit,
                        };
                        keys.push(key);
                        cache.insert(key, value.clone());
                        assert!(cache.entries.len() <= MATCH_CACHE_CAPACITY);
                        assert_eq!(cache.entries.len(), cache.order.len());
                    }
                }
            }
        }
        assert!(keys.len() > MATCH_CACHE_CAPACITY);
        assert_eq!(cache.entries.len(), MATCH_CACHE_CAPACITY);
        // Oldest keys were evicted; newest MATCH_CACHE_CAPACITY keys remain.
        let evicted_count = keys.len() - MATCH_CACHE_CAPACITY;
        for key in &keys[..evicted_count] {
            assert!(cache.get(key).is_none());
        }
        for key in &keys[evicted_count..] {
            assert!(cache.get(key).is_some());
        }
        // Re-inserting an existing key does not evict or duplicate order entries.
        let existing = keys[keys.len() - 1];
        cache.insert(existing, value);
        assert_eq!(cache.entries.len(), MATCH_CACHE_CAPACITY);
        assert_eq!(cache.order.len(), MATCH_CACHE_CAPACITY);
    }

    #[test]
    fn match_cache_distinguishes_best_fit_and_zone_width() {
        let mut cache = MatchCache::default();
        let base = Components {
            year: Some(NumericWidth::Numeric),
            month: Some(Width::Numeric),
            day: Some(NumericWidth::Numeric),
            ..Components::default()
        };
        let with_tz = Components {
            time_zone_name: Some(ZoneWidth::Short),
            ..base
        };
        let key_basic = MatchCacheKey {
            options: base,
            best_fit: false,
        };
        let key_best_fit = MatchCacheKey {
            options: base,
            best_fit: true,
        };
        let key_tz = MatchCacheKey {
            options: with_tz,
            best_fit: true,
        };

        let f_basic = Format::parse("yMd", "M/d/y").unwrap();
        let f_best = Format::parse("yMd", "MM/dd/y").unwrap();
        let f_tz = Format::parse("yMdz", "M/d/y z").unwrap();

        cache.insert(key_basic, (f_basic, RangeSource::Fallback));
        cache.insert(key_best_fit, (f_best, RangeSource::Fallback));
        cache.insert(key_tz, (f_tz, RangeSource::Fallback));

        assert_eq!(cache.get(&key_basic).unwrap().0.raw, "M/d/y");
        assert_eq!(cache.get(&key_best_fit).unwrap().0.raw, "MM/dd/y");
        assert_eq!(cache.get(&key_tz).unwrap().0.raw, "M/d/y z");
    }
}
