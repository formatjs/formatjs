use crate::{
    Error,
    calendar::CalendarRegistry,
    fields::{Components, TextWidth},
    locale_patterns::{CalendarPatterns, FormatSummary, IntervalFormatTemplates, IntervalFormats},
    matching::{RangeSource, StyleData, Styles},
    numbers::NumberData,
    pattern::{Format, RawPatterns},
};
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
        &self.raw.interval_formats.interval_format_fallback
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
                let Ok(root) = self.compiled.resolve_unexpanded() else {
                    return BTreeMap::new();
                };
                let Ok(formatjs_intl_data::Value::Map(mut root_entries)) =
                    resolve_one_level(root, pool)
                else {
                    return BTreeMap::new();
                };
                let Some(data_val) = take_map_entry(&mut root_entries, "data") else {
                    return BTreeMap::new();
                };
                let Ok(formatjs_intl_data::Value::Map(mut data_entries)) =
                    resolve_one_level(data_val, pool)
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
                let root = resolve_one_level(
                    self.compiled
                        .resolve_unexpanded()
                        .map_err(|_| Error::InvalidLocaleData)?,
                    pool,
                )?;
                let formatjs_intl_data::Value::Map(mut root_entries) = root else {
                    return Err(Error::InvalidLocaleData);
                };
                let data_val =
                    take_map_entry(&mut root_entries, "data").ok_or(Error::InvalidLocaleData)?;
                let formatjs_intl_data::Value::Map(mut data_entries) =
                    resolve_one_level(data_val, pool)?
                else {
                    return Err(Error::InvalidLocaleData);
                };

                let formats: RawPatterns = if self.has_own_formats {
                    let formats_val = take_map_entry(&mut data_entries, "formats")
                        .ok_or(Error::InvalidLocaleData)?;
                    let formatjs_intl_data::Value::Map(mut fmt_entries) =
                        resolve_one_level(formats_val, pool)?
                    else {
                        return Err(Error::InvalidLocaleData);
                    };
                    if let Some(val) = take_map_entry(&mut fmt_entries, &self.name) {
                        formatjs_intl_data::expand_and_deserialize(val, pool)
                            .map_err(|_| Error::InvalidLocaleData)?
                    } else {
                        RawPatterns::default()
                    }
                } else {
                    RawPatterns::default()
                };

                let cal_val =
                    if let Some(cal_data_val) = take_map_entry(&mut data_entries, "calendarData") {
                        let formatjs_intl_data::Value::Map(mut cal_entries) =
                            resolve_one_level(cal_data_val, pool)?
                        else {
                            return Err(Error::InvalidLocaleData);
                        };
                        take_map_entry(&mut cal_entries, &self.name)
                    } else {
                        None
                    };

                let raw_cal: RawCalendar = if let Some(val) = cal_val {
                    formatjs_intl_data::expand_and_deserialize(val, pool)
                        .map_err(|_| Error::InvalidLocaleData)?
                } else {
                    // Remove unused heavy fields before deserializing top-level gregory fallback.
                    let _ = take_map_entry(&mut data_entries, "timeZoneName");
                    let _ = take_map_entry(&mut data_entries, "formats");
                    let _ = take_map_entry(&mut data_entries, "calendarData");
                    formatjs_intl_data::expand_and_deserialize(
                        formatjs_intl_data::Value::Map(data_entries),
                        pool,
                    )
                    .map_err(|_| Error::InvalidLocaleData)?
                };

                let mut calendar = raw_cal.with_formats(formats);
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

fn resolve_one_level(
    value: formatjs_intl_data::Value,
    pool: Option<&'static formatjs_intl_data::Pool>,
) -> Result<formatjs_intl_data::Value, Error> {
    if let Some(pool) = pool
        && let Some(resolved) = pool
            .resolve_one(&value)
            .map_err(|_| Error::InvalidLocaleData)?
    {
        return Ok(resolved);
    }
    Ok(value)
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

fn split_calendar_names(
    map_value: formatjs_intl_data::Value,
    pool: Option<&'static formatjs_intl_data::Pool>,
) -> Result<(Option<formatjs_intl_data::Value>, Vec<String>), Error> {
    let resolved = resolve_one_level(map_value, pool)?;
    let formatjs_intl_data::Value::Map(entries) = resolved else {
        return Err(Error::InvalidLocaleData);
    };
    let mut gregory_only = Vec::new();
    let mut lazy = Vec::new();
    for (k, v) in entries {
        let formatjs_intl_data::Value::Text(name) = k else {
            return Err(Error::InvalidLocaleData);
        };
        if name == "gregory" {
            gregory_only.push((formatjs_intl_data::Value::Text(name), v));
        } else {
            lazy.push(name);
        }
    }
    let retained =
        (!gregory_only.is_empty()).then_some(formatjs_intl_data::Value::Map(gregory_only));
    Ok((retained, lazy))
}

#[derive(Debug)]
pub struct LocaleData {
    pub locale: String,
    pub metadata: Metadata,
    lazy_time_zone_names: Option<LazyTimeZoneNames>,
    pub(crate) number: Option<Arc<NumberData>>,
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
        let mut root = resolve_one_level(
            compiled
                .resolve_unexpanded()
                .map_err(|_| Error::InvalidLocaleData)?,
            pool,
        )?;
        let formatjs_intl_data::Value::Map(root_entries) = &mut root else {
            return Err(Error::InvalidLocaleData);
        };
        let data_pos = root_entries
            .iter()
            .position(|(k, _)| matches!(k, formatjs_intl_data::Value::Text(s) if s == "data"))
            .ok_or(Error::InvalidLocaleData)?;
        let data_val = std::mem::replace(
            &mut root_entries[data_pos].1,
            formatjs_intl_data::Value::Null,
        );
        let mut data_val = resolve_one_level(data_val, pool)?;
        let formatjs_intl_data::Value::Map(data_entries) = &mut data_val else {
            return Err(Error::InvalidLocaleData);
        };

        let has_time_zone_name = take_map_entry(data_entries, "timeZoneName").is_some();

        let formats_val =
            take_map_entry(data_entries, "formats").ok_or(Error::InvalidLocaleData)?;
        let (gregory_formats_val, lazy_format_names) = split_calendar_names(formats_val, pool)?;
        data_entries.push((
            formatjs_intl_data::Value::Text("formats".into()),
            gregory_formats_val.unwrap_or_else(|| formatjs_intl_data::Value::Map(Vec::new())),
        ));

        let has_iso8601_cal_data =
            if let Some(cal_data_val) = take_map_entry(data_entries, "calendarData") {
                let (gregory_cal_data, lazy_cal_names) = split_calendar_names(cal_data_val, pool)?;
                if let Some(retained) = gregory_cal_data {
                    data_entries.push((
                        formatjs_intl_data::Value::Text("calendarData".into()),
                        retained,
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
            compiled,
            has_time_zone_name,
            lazy_format_names,
            has_iso8601_cal_data,
        )
    }

    fn from_raw_with_lazy(
        raw: RawLocale,
        compiled: &'static formatjs_intl_data::Compiled<RawLocale>,
        has_time_zone_name: bool,
        lazy_format_names: Vec<String>,
        has_iso8601_cal_data: bool,
    ) -> Result<Self, Error> {
        let RawLocale {
            locale,
            mut data,
            number,
        } = raw;
        let gregory_override = data.calendar_data.contains_key("gregory");
        if gregory_override {
            data.gregory
                .clone()
                .with_formats(RawPatterns::default())
                .styles_single()?;
        }

        let gregory_formats = data
            .formats
            .0
            .into_iter()
            .find_map(|(cal, formats)| (cal == "gregory").then_some(formats))
            .ok_or(Error::InvalidLocaleData)?;
        let gregory_raw = data.calendar_data.remove("gregory").unwrap_or(data.gregory);
        let gregory = Arc::new(gregory_raw.with_formats(gregory_formats));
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
            number: number.map(|number| number.0),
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
            number: number.map(|number| number.0),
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
        self.number.as_ref().ok_or(Error::MissingNumberData)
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
