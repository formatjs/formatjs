use crate::{
    Error,
    calendar::{CalendarProvider, CalendarRegistry},
    data::{CalendarPatch, HourCycle, LocaleData, RawLocale},
};
use formatjs_intl_data::Compiled;
use formatjs_intl_getcanonicallocales::get_canonical_locales;
use formatjs_intl_locale::{Locale, LocaleOptions, matcher};
use serde::{Deserialize, Serialize};
use std::{
    cell::OnceCell,
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, OnceLock},
};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ResolutionOptions {
    pub locale_matcher: Option<String>,
    pub calendar: Option<String>,
    pub numbering_system: Option<String>,
    pub hour_cycle: Option<String>,
    pub hour12: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Resolution {
    pub locale: String,
    pub data_locale: String,
    pub calendar: String,
    pub numbering_system: String,
    pub hour_cycle: Option<HourCycle>,
}

struct CompiledLocale {
    locale: String,
    compiled: &'static Compiled<RawLocale>,
    calendar_candidates: &'static [&'static str],
    prepared: OnceLock<Option<Arc<LocaleData>>>,
}
impl CompiledLocale {
    fn get(&self) -> Result<Arc<LocaleData>, Error> {
        self.prepared
            .get_or_init(|| LocaleData::from_compiled(self.compiled).ok().map(Arc::new))
            .clone()
            .ok_or(Error::InvalidLocaleData)
    }
}

#[derive(Default)]
struct LocaleStore {
    compiled: BTreeMap<String, Arc<CompiledLocale>>,
    raw: BTreeMap<String, Arc<RawLocale>>,
    patches: BTreeMap<String, Vec<Arc<CalendarPatch>>>,
    processed: BTreeMap<String, Arc<LocaleData>>,
    data: BTreeMap<String, Arc<LocaleData>>,
    explicit: BTreeSet<String>,
    available: formatjs_intl_locale::matcher::AvailableLocales,
    default: Option<String>,
}

impl LocaleStore {
    #[cfg(feature = "compiled_data")]
    fn insert_compiled(&mut self, tag: String, data: Arc<CompiledLocale>, replace: bool) {
        if !self.compiled.contains_key(&tag) {
            self.available.push_service_locale(tag.clone());
        }
        if replace || !self.compiled.contains_key(&tag) {
            self.compiled.insert(tag, data);
        }
    }

    fn insert(&mut self, tag: String, data: Arc<LocaleData>, replace: bool) {
        if !self.data.contains_key(&tag) && !self.compiled.contains_key(&tag) {
            self.available.push_service_locale(tag.clone());
        }
        if replace || (!self.data.contains_key(&tag) && !self.compiled.contains_key(&tag)) {
            self.data.insert(tag, data);
        }
    }

    fn publish(&mut self, locale: &str, data: Arc<LocaleData>) {
        for (tag, record) in &self.compiled {
            if record.locale == locale && !self.data.contains_key(tag) {
                self.data.insert(tag.clone(), data.clone());
            }
        }
        // Reload inferred parents only while they still share the previous record.
        if let Some(previous) = self.processed.get(locale) {
            for value in self.data.values_mut() {
                if Arc::ptr_eq(value, previous) {
                    *value = data.clone();
                }
            }
        }
        self.processed.insert(locale.into(), data.clone());
        self.explicit.insert(locale.into());
        let tags: Vec<_> = std::iter::once(locale.to_owned())
            .chain(aliases().get(locale).into_iter().flatten().cloned())
            .collect();
        for tag in &tags {
            self.insert(
                tag.clone(),
                data.clone(),
                tag == locale || !self.explicit.contains(tag),
            );
        }
        for tag in tags {
            let selected = self.data[&tag].clone();
            let base = if let Some(base) = formatjs_intl_data::locale_fallback_base(&tag) {
                self.insert(base.to_owned(), selected.clone(), false);
                base
            } else {
                &tag
            };
            let mut parts: Vec<_> = base.split('-').collect();
            while parts.len() > 1 {
                if parts.len() > 2 && parts[1].len() == 4 {
                    let scriptless = std::iter::once(parts[0])
                        .chain(parts[2..].iter().copied())
                        .collect::<Vec<_>>()
                        .join("-");
                    let replace = !self.explicit.contains(&scriptless)
                        && formatjs_intl_locale::matcher::is_likely_script(&scriptless, parts[1]);
                    self.insert(scriptless, selected.clone(), replace);
                }
                parts.pop();
                self.insert(parts.join("-"), selected.clone(), false);
            }
        }
        if self.default.is_none() {
            self.default = Some(locale.into());
        }
    }
}

pub struct Registry {
    locales: OnceCell<LocaleStore>,
    #[cfg(feature = "compiled_data")]
    compiled_data: bool,
    providers: CalendarRegistry,
    available_calendars: OnceCell<Vec<String>>,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            locales: OnceCell::from(LocaleStore::default()),
            #[cfg(feature = "compiled_data")]
            compiled_data: false,
            providers: CalendarRegistry::default(),
            available_calendars: OnceCell::new(),
        }
    }
}

fn aliases() -> &'static BTreeMap<String, Vec<String>> {
    static ALIASES: OnceLock<BTreeMap<String, Vec<String>>> = OnceLock::new();
    ALIASES.get_or_init(|| {
        serde_json::from_str(include_str!(env!("FORMATJS_DATETIME_LOCALE_ALIASES")))
            .expect("generated default-content locales")
    })
}

fn lookup_matcher(value: Option<&str>) -> Result<bool, Error> {
    match value {
        None | Some("best fit") => Ok(false),
        Some("lookup") => Ok(true),
        _ => Err(Error::InvalidOption("localeMatcher")),
    }
}

fn cycle(value: &str) -> Result<HourCycle, Error> {
    match value {
        "h11" => Ok(HourCycle::H11),
        "h12" => Ok(HourCycle::H12),
        "h23" => Ok(HourCycle::H23),
        "h24" => Ok(HourCycle::H24),
        _ => Err(Error::InvalidOption("hourCycle")),
    }
}

fn cycle_name(value: HourCycle) -> &'static str {
    match value {
        HourCycle::H11 => "h11",
        HourCycle::H12 => "h12",
        HourCycle::H23 => "h23",
        HourCycle::H24 => "h24",
    }
}

fn normalized(value: Option<&str>, calendar: bool) -> Result<Option<String>, Error> {
    value
        .map(|value| {
            let options = if calendar {
                LocaleOptions {
                    calendar: Some(value.into()),
                    ..Default::default()
                }
            } else {
                LocaleOptions {
                    numbering_system: Some(value.into()),
                    ..Default::default()
                }
            };
            let locale = Locale::new("und", &options).map_err(|_| {
                Error::InvalidOption(if calendar {
                    "calendar"
                } else {
                    "numberingSystem"
                })
            })?;
            let value = locale
                .keyword(if calendar { "ca" } else { "nu" })
                .unwrap_or("");
            Ok(if value.is_empty() {
                "true".into()
            } else {
                value.into()
            })
        })
        .transpose()
}

fn keyword_iter<'a, I>(
    supported: I,
    requested: Option<&str>,
    option: Option<&str>,
) -> Result<(String, bool), Error>
where
    I: Iterator<Item = &'a str>,
{
    let requested = requested.map(|value| if value.is_empty() { "true" } else { value });
    let mut first = None;
    let mut matched_requested = false;
    let mut matched_option = false;
    for candidate in supported {
        if first.is_none() {
            first = Some(candidate);
            if requested.is_none() && option.is_none() {
                break;
            }
        }
        if requested == Some(candidate) {
            matched_requested = true;
        }
        if option == Some(candidate) {
            matched_option = true;
        }
    }
    let mut value = first.ok_or(Error::InvalidLocaleData)?;
    let mut retained = false;
    if matched_requested {
        value = requested.unwrap();
        retained = true;
    }
    if let Some(option) = option {
        if option != value && matched_option {
            value = option;
            retained = false;
        }
    }
    Ok((value.to_owned(), retained))
}

fn keyword(
    supported: &[String],
    requested: Option<&str>,
    option: Option<&str>,
) -> Result<(String, bool), Error> {
    keyword_iter(supported.iter().map(String::as_str), requested, option)
}

impl Registry {
    pub(crate) fn initial() -> Self {
        #[cfg(feature = "compiled_data")]
        {
            Self::with_compiled_data()
        }
        #[cfg(not(feature = "compiled_data"))]
        {
            Self::default()
        }
    }

    #[cfg(feature = "compiled_data")]
    pub fn with_compiled_data() -> Self {
        Self {
            locales: OnceCell::new(),
            compiled_data: true,
            providers: CalendarRegistry::default(),
            available_calendars: OnceCell::new(),
        }
    }

    fn locales(&self) -> &LocaleStore {
        self.locales.get_or_init(|| {
            #[cfg(feature = "compiled_data")]
            if self.compiled_data {
                let mut registry = Self::default();
                crate::compiled_data::initialize(&mut registry);
                return registry.locales.into_inner().expect("locale store");
            }
            LocaleStore::default()
        })
    }

    fn locales_mut(&mut self) -> &mut LocaleStore {
        let _ = self.locales();
        self.locales.get_mut().expect("locale store")
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) fn add_compiled(
        &mut self,
        locale: &str,
        _aliases: &[&str],
        data: &'static Compiled<RawLocale>,
        calendar_candidates: &'static [&'static str],
    ) {
        let store = self.locales_mut();
        let record = Arc::new(CompiledLocale {
            locale: locale.into(),
            compiled: data,
            calendar_candidates,
            prepared: OnceLock::new(),
        });
        store.explicit.insert(locale.into());
        let tags: Vec<_> = std::iter::once(locale.to_owned())
            .chain(aliases().get(locale).into_iter().flatten().cloned())
            .collect();
        for tag in &tags {
            if tag == locale || !store.explicit.contains(tag) {
                store.insert_compiled(tag.clone(), record.clone(), true);
            }
        }
        for tag in tags {
            let selected = store.compiled[&tag].clone();
            let base = if let Some(base) = formatjs_intl_data::locale_fallback_base(&tag) {
                store.insert_compiled(base.to_owned(), selected.clone(), false);
                base
            } else {
                &tag
            };
            let mut parts: Vec<_> = base.split('-').collect();
            while parts.len() > 1 {
                if parts.len() > 2 && parts[1].len() == 4 {
                    let scriptless = std::iter::once(parts[0])
                        .chain(parts[2..].iter().copied())
                        .collect::<Vec<_>>()
                        .join("-");
                    let replace = !store.explicit.contains(&scriptless)
                        && formatjs_intl_locale::matcher::is_likely_script(&scriptless, parts[1]);
                    store.insert_compiled(scriptless, selected.clone(), replace);
                }
                parts.pop();
                store.insert_compiled(parts.join("-"), selected.clone(), false);
            }
        }
        if store.default.is_none() {
            store.default = Some(locale.into());
        }
    }

    fn prepare(raw: &RawLocale, patches: &[Arc<CalendarPatch>]) -> Result<Arc<LocaleData>, Error> {
        let mut raw = raw.clone();
        for patch in patches {
            raw.apply(patch);
        }
        Ok(Arc::new(LocaleData::from_raw(raw)?))
    }

    pub fn add_locale_data(&mut self, json: &str) -> Result<(), Error> {
        let mut raw: RawLocale =
            serde_json::from_str(json).map_err(|_| Error::InvalidLocaleData)?;
        // ECMA-402 §9 requires canonical AvailableLocales entries.
        // https://tc39.es/ecma402/#locale-and-parameter-negotiation
        raw.locale =
            matcher::canonicalize_data_locale(&raw.locale).map_err(|_| Error::InvalidLocale)?;
        self.available_calendars.take();
        let store = self.locales_mut();
        let data = Self::prepare(
            &raw,
            store
                .patches
                .get(&raw.locale)
                .map(Vec::as_slice)
                .unwrap_or(&[]),
        )?;
        let locale = raw.locale.clone();
        store.raw.insert(locale.clone(), Arc::new(raw));
        store.publish(&locale, data);
        Ok(())
    }

    pub fn add_calendar_locale_data(&mut self, json: &str) -> Result<(), Error> {
        let mut patch: CalendarPatch =
            serde_json::from_str(json).map_err(|_| Error::InvalidLocaleData)?;
        patch.locale =
            matcher::canonicalize_data_locale(&patch.locale).map_err(|_| Error::InvalidLocale)?;
        let locale = patch.locale.clone();
        self.available_calendars.take();
        let store = self.locales_mut();
        if !store.raw.contains_key(&locale) {
            if let Some(record) = store.compiled.get(&locale) {
                let raw = record
                    .compiled
                    .get()
                    .map_err(|_| Error::InvalidLocaleData)?;
                store.raw.insert(locale.clone(), raw);
            }
        }
        let mut patches = store.patches.get(&locale).cloned().unwrap_or_default();
        if let Some(previous) = patches
            .iter_mut()
            .find(|previous| previous.calendar == patch.calendar)
        {
            *previous = Arc::new(patch);
        } else {
            patches.push(Arc::new(patch));
        }
        let data = store
            .raw
            .get(&locale)
            .map(|raw| Self::prepare(raw, &patches))
            .transpose()?;
        store.patches.insert(locale.clone(), patches);
        if let Some(data) = data {
            store.publish(&locale, data);
        }
        Ok(())
    }

    pub fn register_calendar(&mut self, calendar: String, provider: Arc<dyn CalendarProvider>) {
        self.available_calendars.take();
        self.providers.register(calendar, provider);
    }

    pub(crate) fn replace_calendar(
        &mut self,
        calendar: String,
        provider: Arc<dyn CalendarProvider>,
    ) -> Option<Arc<dyn CalendarProvider>> {
        self.available_calendars.take();
        self.providers.replace(calendar, provider)
    }

    pub fn calendar_provider(&self, calendar: &str) -> Result<Arc<dyn CalendarProvider>, Error> {
        self.providers.provider(calendar)
    }

    pub fn get(&self, locale: &str) -> Result<Arc<LocaleData>, Error> {
        let store = self.locales();
        let locale = store.available.data_locale(locale);
        if let Some(data) = store.data.get(locale) {
            return Ok(data.clone());
        }
        store
            .compiled
            .get(locale)
            .ok_or(Error::MissingLocale)?
            .get()
    }

    pub fn available_locales(&self) -> &[String] {
        self.locales().available.as_slice()
    }
    pub fn default_locale(&self) -> Option<&str> {
        self.locales().default.as_deref()
    }
    pub fn available_calendars(&self, locale: &str) -> Result<Vec<String>, Error> {
        Ok(self.get(locale)?.available_calendars(&self.providers))
    }

    // ECMA-402 §6.9.1. Include every effective locale, using compiled metadata
    // to avoid decoding any untouched locale packs.
    // https://tc39.es/ecma402/#sec-availablecalendars
    pub(crate) fn all_available_calendars(&self) -> &[String] {
        self.available_calendars.get_or_init(|| {
            let store = self.locales();
            let loaded = store
                .data
                .values()
                .flat_map(|data| data.calendar_candidates());
            let compiled = store
                .compiled
                .iter()
                .filter(|(locale, _)| !store.data.contains_key(*locale))
                .flat_map(|(_, data)| data.calendar_candidates.iter().copied());
            loaded
                .chain(compiled)
                .filter(|calendar| self.providers.contains(calendar))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .map(str::to_owned)
                .collect()
        })
    }

    pub fn supported_locales(
        &self,
        requested: &[String],
        locale_matcher: Option<&str>,
    ) -> Result<Vec<String>, Error> {
        let requested = get_canonical_locales(requested).map_err(|_| Error::InvalidLocale)?;
        let lookup = lookup_matcher(locale_matcher)?;
        matcher::filter(self.locales().available.as_slice(), &requested, lookup)
            .map_err(|_| Error::InvalidLocale)
    }

    pub fn resolve(
        &self,
        requested: &[String],
        options: &ResolutionOptions,
    ) -> Result<Resolution, Error> {
        self.resolve_with_data(requested, options)
            .map(|(resolution, _)| resolution)
    }

    pub(crate) fn resolve_with_data(
        &self,
        requested: &[String],
        options: &ResolutionOptions,
    ) -> Result<(Resolution, Arc<LocaleData>), Error> {
        self.resolve_with_data_canonical(requested, options, false)
    }

    pub(crate) fn resolve_with_data_canonical(
        &self,
        requested: &[String],
        options: &ResolutionOptions,
        already_canonical: bool,
    ) -> Result<(Resolution, Arc<LocaleData>), Error> {
        let canonical;
        let requested: &[String] = if already_canonical {
            requested
        } else {
            canonical = get_canonical_locales(requested).map_err(|_| Error::InvalidLocale)?;
            &canonical
        };
        let lookup = lookup_matcher(options.locale_matcher.as_deref())?;
        let calendar = normalized(options.calendar.as_deref(), true)?;
        let numbering = normalized(options.numbering_system.as_deref(), false)?;
        let hour_cycle = options.hour_cycle.as_deref().map(cycle).transpose()?;
        let store = self.locales();
        let matched = if lookup {
            requested.iter().enumerate().find_map(|(index, tag)| {
                matcher::lookup(store.available.as_slice(), std::slice::from_ref(tag))
                    .map(|locale| (index, locale))
            })
        } else {
            store
                .available
                .best_fit_requested(&requested)
                .map_err(|_| Error::InvalidLocale)?
        };
        let (index, data_locale) = matched
            .map(|(index, locale)| (Some(index), locale))
            .or_else(|| {
                matcher::host_default(store.available.as_slice()).map(|locale| (None, locale))
            })
            .or_else(|| store.default.clone().map(|locale| (None, locale)))
            .ok_or(Error::MissingLocale)?;
        let request = index
            .map(|index| {
                let index = if lookup || requested.len() == 1 {
                    index
                } else {
                    let base = matcher::without_unicode_extension(&requested[index]);
                    requested
                        .iter()
                        .position(|tag| matcher::without_unicode_extension(tag) == base)
                        .unwrap_or(index)
                };
                let tag = &requested[index];
                if !tag.contains("-u-") {
                    return Ok(None);
                }
                Locale::new(tag, &Default::default())
                    .map(Some)
                    .map_err(|_| Error::InvalidLocale)
            })
            .transpose()?
            .flatten();
        let data = self.get(&data_locale)?;
        let (calendar, keep_ca) = keyword_iter(
            data.calendar_candidates()
                .filter(|calendar| self.providers.contains(calendar)),
            request.as_ref().and_then(|value| value.keyword("ca")),
            calendar.as_deref(),
        )?;
        let (numbering_system, keep_nu) = keyword(
            &data.metadata.numbering_systems,
            request.as_ref().and_then(|value| value.keyword("nu")),
            numbering.as_deref(),
        )?;
        let supported = &data.metadata.hour_cycles;
        let mut selected = *supported.first().ok_or(Error::InvalidLocaleData)?;
        let mut keep_hc = false;
        if let Some(cycle) = request
            .as_ref()
            .and_then(|value| value.keyword("hc"))
            .and_then(|value| cycle(value).ok())
        {
            if supported.contains(&Some(cycle)) {
                selected = Some(cycle);
                keep_hc = true;
            }
        }
        let hour_cycle = if options.hour12.is_some() {
            Some(None)
        } else {
            hour_cycle.map(Some)
        };
        if let Some(cycle) = hour_cycle {
            if cycle != selected && supported.contains(&cycle) {
                selected = cycle;
                keep_hc = false;
            }
        }
        let locale = if keep_ca || keep_nu || keep_hc {
            Locale::new(
                &data_locale,
                &LocaleOptions {
                    calendar: keep_ca.then(|| calendar.clone()),
                    numbering_system: keep_nu.then(|| numbering_system.clone()),
                    hour_cycle: if keep_hc {
                        selected.map(|cycle| cycle_name(cycle).into())
                    } else {
                        None
                    },
                    ..Default::default()
                },
            )
            .map_err(|_| Error::InvalidLocale)?
            .as_str()
            .to_owned()
        } else {
            data_locale.clone()
        };
        Ok((
            Resolution {
                locale,
                data_locale,
                calendar,
                numbering_system,
                hour_cycle: selected,
            },
            data,
        ))
    }
}
