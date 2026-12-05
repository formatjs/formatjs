use crate::{Error, LocaleData};
#[cfg(feature = "compiled_data")]
use formatjs_intl_data::Compiled;
use formatjs_intl_data::Data;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Default)]
// ECMA-402 §16.2.3: registered locales provide formatting data and the nu key.
// https://tc39.es/ecma402/#sec-intl.numberformat-internal-slots
pub struct Registry {
    data: BTreeMap<String, Data<LocaleData>>,
    explicit: BTreeSet<String>,
    available: formatjs_intl_locale::matcher::AvailableLocales,
    default: Option<String>,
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

    pub fn resolve_locale(
        &self,
        requested: &[String],
        lookup: bool,
        numbering_system: Option<&str>,
        already_canonical: bool,
    ) -> Result<crate::ResolvedLocale, Error> {
        use formatjs_intl_locale::matcher;
        let canonical;
        let requested = if already_canonical {
            requested
        } else {
            canonical = formatjs_intl_getcanonicallocales::get_canonical_locales(requested)
                .map_err(|_| Error::InvalidLocale)?;
            canonical.as_slice()
        };
        let matched = if lookup {
            requested.iter().enumerate().find_map(|(index, tag)| {
                matcher::lookup(self.available.as_slice(), std::slice::from_ref(tag))
                    .map(|locale| (index, locale))
            })
        } else {
            self.available
                .best_fit_requested(requested)
                .map_err(|_| Error::InvalidLocale)?
        };
        let (index, locale) = matched
            .map(|(index, locale)| (Some(index), locale))
            .or_else(|| {
                matcher::host_default(self.available.as_slice()).map(|locale| (None, locale))
            })
            .or_else(|| self.default.clone().map(|locale| (None, locale)))
            .ok_or(Error::MissingLocale)?;
        let request = index.map(|index| {
            let index = if lookup || requested.len() == 1 {
                index
            } else {
                let base = matcher::without_unicode_extension(&requested[index]);
                requested
                    .iter()
                    .position(|tag| matcher::without_unicode_extension(tag) == base)
                    .unwrap_or(index)
            };
            requested[index].as_str()
        });
        crate::NumberFormat::resolve_locale(self.get(&locale)?, locale, request, numbering_system)
    }

    pub fn create(
        &self,
        requested: &[String],
        options: &crate::Options,
    ) -> Result<crate::NumberFormat, Error> {
        let lookup = crate::options::choice(
            options.locale_matcher.as_deref(),
            "best fit",
            &["lookup", "best fit"],
            "localeMatcher",
        )? == "lookup";
        let resolved = self.resolve_locale(
            requested,
            lookup,
            options.numbering_system.as_deref(),
            false,
        )?;
        crate::NumberFormat::into_formatter(resolved, options)
    }
    fn insert(&mut self, tag: String, data: Data<LocaleData>, replace: bool) {
        if !self.data.contains_key(&tag) {
            self.available.push_service_locale(tag.clone());
        }
        if replace || !self.data.contains_key(&tag) {
            self.data.insert(tag, data);
        }
    }

    pub fn add_locale_data(&mut self, json: &str) -> Result<(), Error> {
        self.add_data(LocaleData::from_json(json)?)
    }

    pub fn add_data(&mut self, data: LocaleData) -> Result<(), Error> {
        let locale = data.locale().to_owned();
        let aliases = data.aliases.clone();
        self.register(locale, aliases, Data::Owned(Arc::new(data)));
        Ok(())
    }

    #[cfg(feature = "compiled_data")]
    pub fn with_compiled_data() -> Self {
        let mut registry = Self::default();
        crate::compiled_data::initialize(&mut registry);
        registry
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) fn add_compiled(
        &mut self,
        locale: &str,
        aliases: &[&str],
        data: &'static Compiled<LocaleData>,
    ) {
        self.register(
            locale.into(),
            aliases.iter().map(|tag| (*tag).into()).collect(),
            Data::compiled(data),
        );
    }

    fn register(&mut self, locale: String, aliases: Vec<String>, data: Data<LocaleData>) {
        let tags: Vec<_> = std::iter::once(locale.clone()).chain(aliases).collect();
        if !self.explicit.insert(locale.clone()) {
            formatjs_intl_data::refresh_locale_data(&mut self.data, &locale, &data);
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

    pub fn negotiate(&self, requested: &[String], lookup: bool) -> Result<String, Error> {
        let matched = if lookup {
            formatjs_intl_locale::matcher::lookup(self.available.as_slice(), requested)
        } else {
            self.available
                .best_fit(requested)
                .map_err(|_| Error::InvalidLocale)?
        };
        matched
            .or_else(|| self.default.clone())
            .ok_or(Error::MissingLocale)
    }

    pub fn supported_locales(&self, requested: &[String]) -> Vec<String> {
        formatjs_intl_locale::matcher::supported(self.available.as_slice(), requested)
    }
    pub fn available_locales(&self) -> &[String] {
        self.available.as_slice()
    }
    // The first registered locale is the data fallback. ECMA-402 §6.2.3
    // defines the default from the host environment.
    // https://tc39.es/ecma402/#sec-defaultlocale
    pub fn default_locale(&self) -> Option<&str> {
        self.default.as_deref()
    }
    pub fn get(&self, locale: &str) -> Result<Arc<LocaleData>, Error> {
        let locale = self.available.data_locale(locale);
        self.data
            .get(locale)
            .ok_or(Error::MissingLocale)?
            .get()
            .map_err(Error::InvalidData)
    }
    pub fn add_unit_data(&self, locale: &str, json: &str) -> Result<(), Error> {
        let locale = formatjs_intl_locale::matcher::canonicalize_data_locale(locale)
            .map_err(|_| Error::InvalidLocale)?;
        self.get(&locale)?.add_unit_data(json)
    }
}
