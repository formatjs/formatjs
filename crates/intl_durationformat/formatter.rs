use crate::{Configuration, Duration, Error, Options, Part, RenderError, Renderer, metadata};
use formatjs_intl_getcanonicallocales::get_canonical_locales;
use formatjs_intl_locale::{Locale, LocaleOptions, matcher};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ResolutionOptions {
    pub locale_matcher: Option<String>,
    pub numbering_system: Option<String>,
}
fn lookup(options: &ResolutionOptions) -> Result<bool, Error> {
    match options.locale_matcher.as_deref().unwrap_or("best fit") {
        "lookup" => Ok(true),
        "best fit" => Ok(false),
        _ => Err(Error::InvalidOption),
    }
}
pub fn available_locales() -> Result<&'static [String], Error> {
    Ok(&metadata::load()?.available)
}
// ECMA-402 §13.2.2 steps 2–3 canonicalize locales before filtering.
// https://tc39.es/ecma402/#sec-Intl.DurationFormat.supportedLocalesOf
pub fn supported_locales(
    requested: &[String],
    options: &ResolutionOptions,
) -> Result<Vec<String>, Error> {
    let requested = get_canonical_locales(requested).map_err(|_| Error::InvalidLocale)?;
    let lookup = lookup(options)?;
    matcher::filter(available_locales()?, &requested, lookup).map_err(|_| Error::InvalidLocale)
}
#[derive(Debug, Clone)]
pub struct LocaleResolution {
    locale: String,
    data_locale: String,
    numbering_system: String,
}
impl LocaleResolution {
    pub fn locale(&self) -> &str {
        &self.locale
    }
    pub fn data_locale(&self) -> &str {
        &self.data_locale
    }
    pub fn numbering_system(&self) -> &str {
        &self.numbering_system
    }
}
impl Renderer {
    // ECMA-402 §13.2.3: registered locale support supplies the nu extension.
    // https://tc39.es/ecma402/#sec-Intl.DurationFormat-internal-slots
    /// Resolve before reading style/display options at an observable host boundary.
    pub fn resolve_locale(
        &mut self,
        requested: &[String],
        options: &ResolutionOptions,
    ) -> Result<LocaleResolution, Error> {
        let requested = get_canonical_locales(requested).map_err(|_| Error::InvalidLocale)?;
        let lookup = lookup(options)?;
        let option_system = options
            .numbering_system
            .as_deref()
            .map(|value| {
                Locale::new(
                    "und",
                    &LocaleOptions {
                        numbering_system: Some(value.into()),
                        ..Default::default()
                    },
                )
                .map(|locale| locale.keyword("nu").unwrap_or("").to_owned())
                .map_err(|_| Error::InvalidOption)
            })
            .transpose()?;
        let data = metadata::load()?;
        // ECMA-402 §9.2.7 steps 1–7 match a locale and capture its data.
        // https://tc39.es/ecma402/#sec-resolvelocale
        let matched = if lookup {
            requested.iter().enumerate().find_map(|(index, tag)| {
                matcher::lookup(&data.available, std::slice::from_ref(tag))
                    .map(|locale| (index, locale))
            })
        } else {
            matcher::best_fit_requested(&data.available, &requested)
                .map_err(|_| Error::InvalidLocale)?
        };
        let (index, base_locale) = matched
            .map(|(index, locale)| (Some(index), locale))
            .or_else(|| matcher::host_default(&data.available).map(|locale| (None, locale)))
            .unwrap_or((None, "en".into()));
        let data_locale = if data.locales.contains_key(&base_locale) {
            base_locale.as_str()
        } else {
            matcher::host_locale_data(&base_locale, |tag| data.locales.contains_key(tag))
                .ok_or_else(|| Error::InvalidData(base_locale.clone()))?
        };
        let locale_data = data
            .locales
            .get(data_locale)
            .ok_or_else(|| Error::InvalidData(data_locale.into()))?;
        // ECMA-402 §9.2.7 steps 11–13 apply the default, extension and option.
        // https://tc39.es/ecma402/#sec-resolvelocale
        let mut numbering_system = locale_data
            .nu
            .first()
            .cloned()
            .ok_or_else(|| Error::InvalidData(data_locale.into()))?;
        let request = index
            .map(|index| {
                if lookup {
                    &requested[index]
                } else {
                    let base = matcher::without_unicode_extension(&requested[index]);
                    &requested[requested
                        .iter()
                        .position(|tag| matcher::without_unicode_extension(tag) == base)
                        .unwrap_or(index)]
                }
            })
            .map(|tag| Locale::new(tag, &Default::default()))
            .transpose()
            .map_err(|_| Error::InvalidLocale)?;
        let mut extension = false;
        if let Some(system) = request.as_ref().and_then(|locale| locale.keyword("nu")) {
            let is_supported = locale_data.nu.iter().any(|value| value == system)
                || self
                    .supported_numbering_systems(&data.numbering_systems)
                    .iter()
                    .any(|value| value == system);
            if is_supported {
                numbering_system = system.into();
                extension = true;
            }
        }
        if let Some(system) = option_system {
            if system != numbering_system {
                let is_supported = locale_data.nu.iter().any(|value| value == &system)
                    || self
                        .supported_numbering_systems(&data.numbering_systems)
                        .iter()
                        .any(|value| value == &system);
                if is_supported {
                    numbering_system = system;
                    extension = false;
                }
            }
        }
        let locale = if extension {
            Locale::new(
                &base_locale,
                &LocaleOptions {
                    numbering_system: Some(numbering_system.clone()),
                    ..Default::default()
                },
            )
            .map_err(|_| Error::InvalidLocale)?
            .as_str()
            .to_owned()
        } else {
            base_locale.clone()
        };
        Ok(LocaleResolution {
            locale,
            data_locale: data_locale.into(),
            numbering_system,
        })
    }
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedOptions {
    pub locale: String,
    pub numbering_system: String,
    #[serde(flatten)]
    pub configuration: Configuration,
}
// ECMA-402 §13.4: store resolved options and the locale's time separator.
// https://tc39.es/ecma402/#sec-properties-of-intl-durationformat-instances
pub struct DurationFormat {
    resolved: ResolvedOptions,
    separator: &'static str,
}
impl DurationFormat {
    pub fn new(
        renderer: &mut Renderer,
        requested: &[String],
        resolution_options: &ResolutionOptions,
        options: &Options,
    ) -> Result<Self, Error> {
        Self::from_resolution(
            renderer.resolve_locale(requested, resolution_options)?,
            Configuration::new(options)?,
        )
    }
    pub fn from_resolution(
        resolution: LocaleResolution,
        configuration: Configuration,
    ) -> Result<Self, Error> {
        let data = metadata::load()?;
        let locale = data
            .locales
            .get(&resolution.data_locale)
            .ok_or_else(|| Error::InvalidData(resolution.data_locale.clone()))?;
        // ECMA-402 §13.1.1 steps 7–10 select the clock separators.
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat
        let separator = locale
            .separator
            .get(&resolution.numbering_system)
            .unwrap_or(&data.default_separator);
        Ok(Self {
            separator,
            resolved: ResolvedOptions {
                locale: resolution.locale,
                numbering_system: resolution.numbering_system,
                configuration,
            },
        })
    }
    pub fn resolved_options(&self) -> &ResolvedOptions {
        &self.resolved
    }
    // ECMA-402 §13.3.4 steps 4–8 return parts with units where present.
    // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.formatToParts
    pub fn format_to_parts(
        &self,
        renderer: &mut Renderer,
        duration: &Duration,
    ) -> Result<Vec<Part>, RenderError> {
        renderer.format_to_parts(
            &self.resolved.configuration,
            &self.resolved.locale,
            &self.resolved.numbering_system,
            self.separator,
            duration,
        )
    }
    // ECMA-402 §13.3.3 steps 4–7 concatenate part values.
    // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.format
    pub fn format(
        &self,
        renderer: &mut Renderer,
        duration: &Duration,
    ) -> Result<String, RenderError> {
        renderer.format(
            &self.resolved.configuration,
            &self.resolved.locale,
            &self.resolved.numbering_system,
            self.separator,
            duration,
        )
    }
}
