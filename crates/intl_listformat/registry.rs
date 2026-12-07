//! Per-runtime locale registration. Loading a pack never changes existing
//! instances or fetches another locale implicitly.

#[cfg(feature = "compiled_data")]
use formatjs_intl_data::Compiled;
use formatjs_intl_data::Data;

use crate::{Error, ListFormat, LocalePatterns, Options};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

#[derive(Default)]
struct RegistryInner {
    data: BTreeMap<String, Data<LocalePatterns>>,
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

    fn insert(&mut self, tag: String, rules: Data<LocalePatterns>, replace: bool) {
        let exists = self.data.contains_key(&tag);
        if !exists {
            self.available.push_service_locale(tag.clone());
        }
        if replace || !exists {
            self.data.insert(tag, rules);
        }
    }

    fn register(&mut self, locale: String, aliases: Vec<String>, rules: Data<LocalePatterns>) {
        if !self.explicit.insert(locale.clone()) {
            formatjs_intl_data::refresh_locale_data(&mut self.data, &locale, &rules);
        }
        let tags: Vec<_> = std::iter::once(locale.clone()).chain(aliases).collect();
        for tag in &tags {
            let replace = tag == &locale || !self.explicit.contains(tag);
            self.insert(tag.clone(), rules.clone(), replace);
        }
        // ECMA-402 §9.1 includes parent and scriptless language-region tags.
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

// ECMA-402 §14.2.3: locale matching uses registered patterns and no Unicode keys.
// https://tc39.es/ecma402/#sec-Intl.ListFormat-internal-slots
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

    /// Canonical requested tags come from the host's CanonicalizeLocaleList.
    pub fn negotiate(&self, requested: &[String], lookup: bool) -> Result<String, Error> {
        let inner = self.inner();
        let matched = if lookup {
            formatjs_intl_locale::matcher::lookup(inner.available.as_slice(), requested)
        } else {
            inner
                .available
                .best_fit(requested)
                .map_err(|_| Error::InvalidOption("locales"))?
        };
        matched
            .or_else(|| formatjs_intl_locale::matcher::host_default(inner.available.as_slice()))
            .or_else(|| inner.default.clone())
            .ok_or(Error::MissingLocale)
    }

    /// Inputs are canonical tags from CanonicalizeLocaleList.
    pub fn supported_locales(&self, requested: &[String]) -> Vec<String> {
        formatjs_intl_locale::matcher::supported(self.inner().available.as_slice(), requested)
    }

    pub fn add_locale_data(&mut self, json: &str) -> Result<(), Error> {
        self.add_data(LocalePatterns::from_json(json)?)
    }

    pub fn add_data(&mut self, data: LocalePatterns) -> Result<(), Error> {
        let locale = data.locale().to_owned();
        let aliases = data.aliases.clone();
        self.inner_mut()
            .register(locale, aliases, Data::Owned(Arc::new(data)));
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
        data: &'static Compiled<LocalePatterns>,
    ) {
        self.inner_mut().register(
            locale.into(),
            aliases.iter().map(|tag| (*tag).into()).collect(),
            Data::compiled(data),
        );
    }

    /// Canonical tags, in registration order. Locale matching uses this snapshot.
    pub fn available_locales(&self) -> &[String] {
        self.inner().available.as_slice()
    }

    pub fn default_locale(&self) -> Option<&str> {
        self.inner().default.as_deref()
    }

    /// `locale` is the already negotiated AvailableLocales entry. No implicit
    /// fallback here: lookup/best-fit matching belongs before instance creation.
    pub fn create(&self, locale: &str, options: &Options) -> Result<ListFormat, Error> {
        self.capture(locale)?.create(options)
    }

    pub(crate) fn capture(&self, locale: &str) -> Result<LocaleSnapshot, Error> {
        let inner = self.inner();
        let data = inner
            .data
            .get(inner.available.data_locale(locale))
            .ok_or(Error::MissingLocale)?
            .clone();
        Ok(LocaleSnapshot {
            locale: locale.to_owned(),
            data,
        })
    }
}

#[derive(Clone)]
pub(crate) struct LocaleSnapshot {
    locale: String,
    data: Data<LocalePatterns>,
}

impl LocaleSnapshot {
    pub(crate) fn create(self, options: &Options) -> Result<ListFormat, Error> {
        let rules = self.data.get().map_err(Error::InvalidData)?;
        Ok(ListFormat {
            templates: Arc::clone(&rules.templates[options.kind.key()][options.style.key()]),
            locale: self.locale,
            options: options.clone(),
        })
    }
}
