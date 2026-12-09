//! Number formatting with on-demand locale records, independent of host ICU data.
mod data;
pub mod ffi;
mod format;
mod metadata;
mod numeric;
mod options;
mod range;
pub mod registry;

pub use data::LocaleData;
use formatjs_intl_locale::{Locale, LocaleOptions};
use formatjs_intl_pluralrules::digits::Digits;
pub use formatjs_intl_pluralrules::mathematical::MathematicalValue;
pub use options::{Grouping, GroupingInput, Options, ResolvedOptions};
use serde::Serialize;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Part {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<&'static str>,
}
impl Part {
    fn new(kind: &'static str, value: impl Into<String>) -> Self {
        Self {
            kind,
            value: value.into(),
            source: None,
        }
    }
}

/// Lightweight locale + numbering system snapshot captured before later option
/// getters can mutate the registry.
pub struct ResolvedLocale {
    pub(crate) data: Arc<LocaleData>,
    pub(crate) locale: String,
    pub(crate) system: String,
}

// ECMA-402 §16.4: retain resolved locale data, numbering, style and digit options.
// https://tc39.es/ecma402/#sec-properties-of-intl-numberformat-instances
pub struct NumberFormat {
    data: Arc<LocaleData>,
    resolved: ResolvedOptions,
    system: String,
    plural_digits: Digits,
    style_plans: Option<[usize; 6]>,
    standard_simple_decimal: bool,
    currency: Option<Arc<data::Currency>>,
    compact: Option<Arc<data::Compact>>,
    currency_space_before: bool,
    currency_space_after: bool,
}
impl NumberFormat {
    pub(crate) fn resolve_locale(
        data: Arc<LocaleData>,
        locale: String,
        requested: Option<&str>,
        numbering_system: Option<&str>,
    ) -> Result<ResolvedLocale, Error> {
        let option_system = numbering_system
            .map(|value| {
                Locale::new(
                    "und",
                    &LocaleOptions {
                        numbering_system: Some(value.into()),
                        ..Default::default()
                    },
                )
                .map_err(|_| Error::Range("numberingSystem"))
                .map(|locale| locale.keyword("nu").unwrap_or("").to_owned())
            })
            .transpose()?;
        let requested_nu = if let Some(tag) = requested.filter(|tag| tag.contains("-u-")) {
            let parsed = Locale::new(tag, &Default::default()).map_err(|_| Error::InvalidLocale)?;
            parsed.keyword("nu").map(str::to_owned)
        } else {
            None
        };
        let mut system = data.nu[0].clone();
        let mut extension = false;
        if let Some(requested_nu) = requested_nu.as_deref() {
            if data.nu.iter().any(|value| value == requested_nu) {
                system = requested_nu.into();
                extension = true;
            }
        }
        if let Some(option) = option_system {
            if option != system && data.nu.contains(&option) {
                system = option;
                extension = false;
            }
        }
        // ECMA-402 §9.2.6 steps 6–10 put the Unicode extension before private use.
        // https://tc39.es/ecma402/#sec-insert-unicode-extension-and-canonicalize
        let locale = if extension {
            Locale::new(
                &locale,
                &LocaleOptions {
                    numbering_system: Some(system.clone()),
                    ..Default::default()
                },
            )
            .map_err(|_| Error::InvalidLocale)?
            .as_str()
            .to_owned()
        } else {
            locale
        };
        Ok(ResolvedLocale {
            data,
            locale,
            system,
        })
    }
    pub(crate) fn from_resolved_typed(
        resolved: &ResolvedLocale,
        options: &options::TypedOptions<'_>,
    ) -> Result<Self, Error> {
        let resolved_opts =
            options::resolve_typed(resolved.locale.clone(), resolved.system.clone(), options)?;
        Self::with_locale_resolved(
            resolved.data.clone(),
            resolved_opts,
            resolved.system.clone(),
        )
    }
    pub(crate) fn into_formatter(
        resolved: ResolvedLocale,
        options: &Options,
    ) -> Result<Self, Error> {
        Self::with_locale(resolved.data, resolved.locale, resolved.system, options)
    }
    pub(crate) fn into_formatter_typed(
        resolved: ResolvedLocale,
        options: &options::TypedOptions<'_>,
    ) -> Result<Self, Error> {
        let resolved_opts =
            options::resolve_typed(resolved.locale, resolved.system.clone(), options)?;
        Self::with_locale_resolved(resolved.data, resolved_opts, resolved.system)
    }
    pub(crate) fn reconfigure(&self, options: &Options) -> Result<Self, Error> {
        Self::with_locale(
            self.data.clone(),
            self.resolved.locale.clone(),
            self.resolved.numbering_system.clone(),
            options,
        )
    }
    fn with_locale(
        data: Arc<LocaleData>,
        locale: String,
        system: String,
        options: &Options,
    ) -> Result<Self, Error> {
        let resolved = options::resolve(locale, system.clone(), options)?;
        Self::with_locale_resolved(data, resolved, system)
    }
    fn with_locale_resolved(
        data: Arc<LocaleData>,
        resolved: ResolvedOptions,
        system: String,
    ) -> Result<Self, Error> {
        // Label selection uses the active digit limits and its own rounding
        // defaults. The formatter has already applied the caller's rounding.
        // https://unicode.org/reports/tr35/tr35-numbers.html#Language_Plural_Rules
        let plural_digits = resolved
            .digits
            .for_plural_selection()
            .map_err(options::digit_error)?;
        let resolved_system = data.numbers.system(&system)?;
        let system = if resolved_system == system {
            system
        } else {
            resolved_system.to_owned()
        };
        let standard_simple_decimal = resolved.style == "decimal"
            && resolved.notation == "standard"
            && data.numbers.decimal[&system].standard == "#,##0.###";
        let currency = if resolved.style == "currency" {
            resolved
                .currency
                .as_deref()
                .and_then(|code| data.currency(code))
        } else {
            None
        };
        let compact = if resolved.notation == "compact" {
            data.compact_decimal(&system, resolved.compact_display == Some("long"))
        } else {
            None
        };
        if resolved.style == "unit" {
            if let Some(unit) = resolved.unit.as_deref() {
                data.ensure_unit(unit);
            }
        }
        let (currency_space_before, currency_space_after) =
            format::compute_currency_spacing(&data, &resolved, &system, currency.as_deref());
        let mut formatter = Self {
            data,
            resolved,
            system,
            plural_digits,
            style_plans: None,
            standard_simple_decimal,
            currency,
            compact,
            currency_space_before,
            currency_space_after,
        };
        formatter.style_plans = formatter
            .data
            .numbers
            .pattern_plans
            .as_ref()
            .and_then(|patterns| patterns.standard.get(formatter.style_pattern()))
            .and_then(|ids| ids.as_slice().try_into().ok());
        Ok(formatter)
    }

    fn style_pattern(&self) -> &str {
        match self.resolved.style {
            "currency" if self.resolved.currency_display != Some("name") => {
                let data = &self.data.numbers.currency[&self.system];
                if self.resolved.currency_sign == Some("accounting") {
                    &data.accounting
                } else {
                    &data.standard
                }
            }
            "percent" => self.data.numbers.percent.get(&self.system).unwrap_or(""),
            _ => &self.data.numbers.decimal[&self.system].standard,
        }
    }
    pub fn resolved_options(&self) -> &ResolvedOptions {
        &self.resolved
    }
    pub fn format(&self, value: &str) -> Result<String, Error> {
        if let Some(formatted) = self.try_format_str_fast(value)? {
            return Ok(formatted);
        }
        Ok(self
            .format_to_parts(value)?
            .iter()
            .map(|part| part.value.as_str())
            .collect())
    }
    pub fn format_f64(&self, value: f64) -> Result<String, Error> {
        if let Some(formatted) = self.try_format_f64_fast(value)? {
            return Ok(formatted);
        }
        self.format_f64_slow(value)
    }
    pub(crate) fn format_f64_into(
        &self,
        value: f64,
        buf: &mut [u8],
    ) -> Result<Result<usize, String>, Error> {
        if let Some(written) = self.try_format_f64_fast_into(value, buf)? {
            return Ok(written);
        }
        Ok(Err(self.format_f64_slow(value)?))
    }
    fn format_f64_slow(&self, value: f64) -> Result<String, Error> {
        if value.is_nan() {
            self.format("NaN")
        } else if value.is_infinite() {
            self.format(if value.is_sign_negative() {
                "-Infinity"
            } else {
                "Infinity"
            })
        } else if value == 0.0 {
            self.format(if value.is_sign_negative() { "-0" } else { "0" })
        } else {
            let abs = value.abs();
            let text = if !(1e-6..1e21).contains(&abs) {
                format!("{value:e}")
            } else {
                value.to_string()
            };
            self.format(&text)
        }
    }
    // ECMA-402 §16.5.5 concatenates the partitioned number's values.
    // https://tc39.es/ecma402/#sec-formatnumber
    pub fn format_value(&self, value: &MathematicalValue) -> Result<String, Error> {
        Ok(self
            .format_value_to_parts(value)?
            .iter()
            .map(|part| part.value.as_str())
            .collect())
    }
    // ECMA-402 §16.5.6 creates fresh part records from the partitioned number.
    // https://tc39.es/ecma402/#sec-formatnumbertoparts
    pub fn format_value_to_parts(&self, value: &MathematicalValue) -> Result<Vec<Part>, Error> {
        self.partition(&numeric::Numeric::from_value(value)?)
    }
    pub fn format_to_parts(&self, value: &str) -> Result<Vec<Part>, Error> {
        self.partition(&numeric::Numeric::parse(value)?)
    }
}

#[derive(Debug)]
pub enum Error {
    InvalidData(String),
    InvalidLocale,
    MissingLocale,
    Range(&'static str),
    Type(&'static str),
}

impl std::fmt::Display for Error {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(output, "{self:?}")
    }
}
impl std::error::Error for Error {}

#[cfg(feature = "compiled_data")]
mod compiled_data {
    include!(env!("FORMATJS_COMPILED_LOCALES"));
}
