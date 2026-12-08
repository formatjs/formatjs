use crate::{Error, LocaleData, Options, RelativeTimeFormat, Resolution, choice};
#[cfg(feature = "compiled_data")]
use formatjs_intl_data::Compiled;
use formatjs_intl_locale::{Locale, LocaleOptions, matcher};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, OnceLock},
};

#[cfg(feature = "compiled_data")]
struct LazyCompiled {
    compiled: &'static Compiled<LocaleData>,
    value: OnceLock<Result<Arc<LocaleData>, String>>,
}

#[derive(Clone)]
enum Entry {
    Owned(Arc<LocaleData>),
    #[cfg(feature = "compiled_data")]
    Compiled(Arc<LazyCompiled>),
}

impl Entry {
    fn get(&self) -> Result<Arc<LocaleData>, Error> {
        match self {
            Self::Owned(data) => Ok(Arc::clone(data)),
            #[cfg(feature = "compiled_data")]
            Self::Compiled(lazy) => lazy
                .value
                .get_or_init(|| {
                    LocaleData::from_compiled(lazy.compiled)
                        .map(Arc::new)
                        .map_err(|error| error.to_string())
                })
                .as_ref()
                .map(Arc::clone)
                .map_err(|error| Error::InvalidData(error.clone())),
        }
    }

    fn same_source(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Owned(left), Self::Owned(right)) => Arc::ptr_eq(left, right),
            #[cfg(feature = "compiled_data")]
            (Self::Compiled(left), Self::Compiled(right)) => Arc::ptr_eq(left, right),
            #[cfg(feature = "compiled_data")]
            _ => false,
        }
    }
}

#[derive(Default)]
struct RegistryInner {
    data: BTreeMap<String, Entry>,
    explicit: BTreeSet<String>,
    available: formatjs_intl_locale::matcher::AvailableLocales,
    default: Option<String>,
}

impl RegistryInner {
    #[cfg(feature = "compiled_data")]
    fn clone_from_shared(shared: &Self) -> Self {
        let mut available = formatjs_intl_locale::matcher::AvailableLocales::default();
        for tag in shared.available.as_slice() {
            available.push_service_locale(tag.clone());
        }
        Self {
            data: shared.data.clone(),
            explicit: shared.explicit.clone(),
            available,
            default: shared.default.clone(),
        }
    }

    fn insert(&mut self, tag: String, data: Entry, replace: bool) {
        if !self.data.contains_key(&tag) {
            self.available.push_service_locale(tag.clone());
        }
        if replace || !self.data.contains_key(&tag) {
            self.data.insert(tag, data);
        }
    }

    fn register(&mut self, locale: String, aliases: Vec<String>, data: Entry) {
        let tags: Vec<_> = std::iter::once(locale.clone()).chain(aliases).collect();
        if !self.explicit.insert(locale.clone()) {
            if let Some(previous) = self.data.get(&locale).cloned() {
                for entry in self.data.values_mut() {
                    if previous.same_source(entry) {
                        *entry = data.clone();
                    }
                }
            }
        }
        for tag in &tags {
            self.insert(
                tag.clone(),
                data.clone(),
                tag == &locale || !self.explicit.contains(tag),
            );
        }
        // Match TS AvailableLocales without replacing explicitly loaded parents.
        // https://tc39.es/ecma402/#sec-internal-slots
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
            self.default = Some(locale);
        }
    }
}

#[cfg(feature = "compiled_data")]
fn shared_compiled() -> &'static RegistryInner {
    static COMPILED: OnceLock<RegistryInner> = OnceLock::new();
    COMPILED.get_or_init(|| {
        let mut registry = Registry::default();
        crate::compiled_data::initialize(&mut registry);
        registry.inner.into_inner().expect("registry inner")
    })
}

// ECMA-402 §18.2.3: available locales supply fields and the nu extension.
// https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat-internal-slots
pub struct Registry {
    inner: OnceLock<RegistryInner>,
    #[cfg(feature = "compiled_data")]
    compiled: bool,
}

impl Default for Registry {
    fn default() -> Self {
        Self {
            inner: OnceLock::from(RegistryInner::default()),
            #[cfg(feature = "compiled_data")]
            compiled: false,
        }
    }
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

    fn inner(&self) -> &RegistryInner {
        if let Some(inner) = self.inner.get() {
            return inner;
        }
        #[cfg(feature = "compiled_data")]
        if self.compiled {
            return shared_compiled();
        }
        self.inner.get_or_init(RegistryInner::default)
    }

    fn inner_mut(&mut self) -> &mut RegistryInner {
        if self.inner.get().is_none() {
            #[cfg(feature = "compiled_data")]
            let initial = if self.compiled {
                RegistryInner::clone_from_shared(shared_compiled())
            } else {
                RegistryInner::default()
            };
            #[cfg(not(feature = "compiled_data"))]
            let initial = RegistryInner::default();
            let _ = self.inner.set(initial);
        }
        self.inner.get_mut().expect("registry inner")
    }

    pub fn resolve(&self, requested: &[String], options: &Options) -> Result<Resolution, Error> {
        let requested = formatjs_intl_getcanonicallocales::get_canonical_locales(requested)
            .map_err(|_| Error::InvalidLocale)?;
        let lookup = choice(
            options.locale_matcher.as_deref(),
            "best fit",
            &["lookup", "best fit"],
            "localeMatcher",
        )? == "lookup";
        self.resolve_canonical(&requested, lookup, options.numbering_system.as_deref())
    }

    pub(crate) fn resolve_canonical(
        &self,
        requested: &[String],
        lookup: bool,
        numbering_system: Option<&str>,
    ) -> Result<Resolution, Error> {
        let option = numbering_system
            .map(|value| {
                Locale::new(
                    "und",
                    &LocaleOptions {
                        numbering_system: Some(value.into()),
                        ..Default::default()
                    },
                )
                .map_err(|_| Error::InvalidOption("numberingSystem"))
                .map(|locale| locale.keyword("nu").unwrap_or("").to_owned())
            })
            .transpose()?;
        let inner = self.inner();
        let matched = if lookup {
            requested.iter().enumerate().find_map(|(index, tag)| {
                matcher::lookup(inner.available.as_slice(), std::slice::from_ref(tag))
                    .map(|locale| (index, locale))
            })
        } else {
            inner
                .available
                .best_fit_requested(&requested)
                .map_err(|_| Error::InvalidLocale)?
        };
        let (index, data_locale) = matched
            .map(|(index, locale)| (Some(index), locale))
            .or_else(|| {
                matcher::host_default(inner.available.as_slice()).map(|locale| (None, locale))
            })
            .or_else(|| inner.default.clone().map(|locale| (None, locale)))
            .ok_or(Error::MissingLocale)?;
        let data = self.get(&data_locale)?;
        let mut numbering_system = data.nu[0].clone();
        let mut extension = false;
        if let Some(index) = index {
            let index = if lookup {
                index
            } else {
                let base = matcher::without_unicode_extension(&requested[index]);
                requested
                    .iter()
                    .position(|tag| matcher::without_unicode_extension(tag) == base)
                    .unwrap_or(index)
            };
            let locale = Locale::new(&requested[index], &Default::default())
                .map_err(|_| Error::InvalidLocale)?;
            if let Some(requested) = locale.keyword("nu") {
                if data.nu.iter().any(|system| system == requested) {
                    numbering_system = requested.into();
                    extension = true;
                }
            }
        }
        if let Some(option) = option {
            if option != numbering_system && data.nu.contains(&option) {
                numbering_system = option;
                extension = false;
            }
        }
        // ECMA-402 §9.2.6 steps 6–10 put the Unicode extension before private use.
        // https://tc39.es/ecma402/#sec-insert-unicode-extension-and-canonicalize
        let locale = if extension {
            Locale::new(
                &data_locale,
                &LocaleOptions {
                    numbering_system: Some(numbering_system.clone()),
                    ..Default::default()
                },
            )
            .map_err(|_| Error::InvalidLocale)?
            .as_str()
            .to_owned()
        } else {
            data_locale.clone()
        };
        Ok(Resolution {
            locale,
            data_locale,
            numbering_system,
            data: Some(data),
        })
    }
    pub fn create(
        &self,
        requested: &[String],
        options: &Options,
    ) -> Result<RelativeTimeFormat, Error> {
        let resolution = self.resolve(requested, options)?;
        self.create_resolved(&resolution, options)
    }
    pub fn create_resolved(
        &self,
        resolution: &Resolution,
        options: &Options,
    ) -> Result<RelativeTimeFormat, Error> {
        // Legacy serialized resolutions contain the locale ID alone.
        let data = match &resolution.data {
            Some(data) => Arc::clone(data),
            None => self.get(&resolution.data_locale)?,
        };
        RelativeTimeFormat::new(data, resolution, options)
    }

    pub fn add_locale_data(&mut self, json: &str) -> Result<(), Error> {
        self.add_data(LocaleData::from_json(json)?)
    }

    pub fn add_data(&mut self, data: LocaleData) -> Result<(), Error> {
        let locale = data.locale().to_owned();
        let aliases = data.aliases.clone();
        self.inner_mut()
            .register(locale, aliases, Entry::Owned(Arc::new(data)));
        Ok(())
    }

    #[cfg(feature = "compiled_data")]
    pub fn with_compiled_data() -> Self {
        Self {
            inner: OnceLock::new(),
            compiled: true,
        }
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) fn add_compiled(
        &mut self,
        locale: &str,
        aliases: &[&str],
        data: &'static Compiled<LocaleData>,
    ) {
        self.inner_mut().register(
            locale.into(),
            aliases.iter().map(|tag| (*tag).into()).collect(),
            Entry::Compiled(Arc::new(LazyCompiled {
                compiled: data,
                value: OnceLock::new(),
            })),
        );
    }

    pub fn supported_locales(&self, requested: &[String]) -> Vec<String> {
        matcher::supported(self.inner().available.as_slice(), requested)
    }
    pub fn available_locales(&self) -> &[String] {
        self.inner().available.as_slice()
    }
    pub fn default_locale(&self) -> Option<&str> {
        self.inner().default.as_deref()
    }
    pub fn get(&self, locale: &str) -> Result<Arc<LocaleData>, Error> {
        let inner = self.inner();
        let locale = inner.available.data_locale(locale);
        inner.data.get(locale).ok_or(Error::MissingLocale)?.get()
    }
}
