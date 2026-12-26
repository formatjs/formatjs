//! Validated plural instances. JS coercion and locale negotiation precede this
//! layer; instances retain their selected payload when more locales are loaded.

use crate::{Error, LocaleRules, digits};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub notation: Option<String>,
    pub compact_display: Option<String>,
    #[serde(flatten)]
    pub digits: digits::Options,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedOptions<'a> {
    pub locale: &'a str,
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub notation: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compact_display: Option<&'static str>,
    #[serde(flatten)]
    pub digits: &'a digits::Digits,
    pub plural_categories: Vec<&'static str>,
}

// ECMA-402 §17.4: resolved locale, type, notation, and digit options.
// https://tc39.es/ecma402/#sec-properties-of-intl-pluralrules-instances
pub struct PluralRules {
    rules: Arc<LocaleRules>,
    locale: String,
    ordinal: bool,
    notation: &'static str,
    compact_display: &'static str,
    digits: digits::Digits,
}

fn option(
    value: Option<&str>,
    values: &[&'static str],
    name: &'static str,
) -> Result<&'static str, Error> {
    let Some(value) = value else {
        return Ok(values[0]);
    };
    values
        .iter()
        .copied()
        .find(|candidate| *candidate == value)
        .ok_or(Error::InvalidOption(name))
}

impl PluralRules {
    pub fn new(rules: Arc<LocaleRules>, options: &Options) -> Result<Self, Error> {
        let locale = rules.locale().to_owned();
        Self::with_locale(rules, locale, options)
    }

    pub(crate) fn with_locale(
        rules: Arc<LocaleRules>,
        locale: String,
        options: &Options,
    ) -> Result<Self, Error> {
        // ECMA-402 §17.1.1 steps 7–14: validate type, notation, compactDisplay, then digits.
        // compactDisplay is validated even when notation is not compact.
        // https://tc39.es/ecma402/#sec-intl.pluralrules
        let kind = option(options.kind.as_deref(), &["cardinal", "ordinal"], "type")?;
        let notation = option(
            options.notation.as_deref(),
            &["standard", "scientific", "engineering", "compact"],
            "notation",
        )?;
        let compact_display = option(
            options.compact_display.as_deref(),
            &["short", "long"],
            "compactDisplay",
        )?;
        let digits = digits::Digits::new(&options.digits, notation == "compact")?;
        Ok(Self {
            rules,
            locale,
            ordinal: kind == "ordinal",
            notation,
            compact_display,
            digits,
        })
    }

    pub(crate) fn resolved_parts(
        &self,
    ) -> (&str, bool, &'static str, &'static str, &digits::Digits, u8) {
        (
            &self.locale,
            self.ordinal,
            self.notation,
            self.compact_display,
            &self.digits,
            self.rules.categories_mask(self.ordinal),
        )
    }

    pub fn resolved_options(&self) -> ResolvedOptions<'_> {
        // ECMA-402 §17.3.2 steps 3–6: include only active slots, ordered categories.
        // The host creates a fresh ordinary object in the spec table's order.
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
        ResolvedOptions {
            locale: &self.locale,
            kind: if self.ordinal { "ordinal" } else { "cardinal" },
            notation: self.notation,
            compact_display: (self.notation == "compact").then_some(self.compact_display),
            digits: &self.digits,
            plural_categories: self.rules.categories(self.ordinal),
        }
    }

    fn formatted(&self, value: &str) -> Result<String, Error> {
        self.round(value, 0, 0)
    }

    fn round(&self, value: &str, digits: usize, fraction: usize) -> Result<String, Error> {
        if ["NaN", "Infinity", "-Infinity"].contains(&value) {
            return Ok(value.to_owned());
        }
        let format =
            |input: &str| self.digits.format_string_with_precision(input, digits, fraction);
        if self.notation != "compact" {
            return Ok(format(value)?);
        }

        // Round at the compact scale, then restore the decimal point for CLDR
        // operands and range equality. A carry may require a different scale.
        let round_at = |exponent: usize| -> Result<String, Error> {
            if exponent == 0 {
                return Ok(format(value)?);
            }
            let scaled = shift_decimal(value, -(exponent as isize))?;
            shift_decimal(&format(&scaled)?, exponent as isize)
        };
        let exponent = self.exponent(value)?;
        let rounded = round_at(exponent)?;
        let next = self.exponent(&rounded)?;
        if next > exponent {
            return round_at(next);
        }
        Ok(rounded)
    }

    fn exponent(&self, formatted: &str) -> Result<usize, Error> {
        if self.notation == "compact" && !["NaN", "Infinity", "-Infinity"].contains(&formatted) {
            self.rules
                .compact_exponent(formatted, self.compact_display == "long")
        } else {
            Ok(0)
        }
    }

    /// Input is a ToIntlMathematicalValue result serialized as a decimal string.
    pub fn select(&self, value: &str) -> Result<&'static str, Error> {
        let formatted = self.formatted(value)?;
        self.rules
            .select_rounded(&formatted, self.exponent(&formatted)?, self.ordinal)
    }

    /// Numeric text from a coerced primitive. BigInt bypasses Number-range
    /// clamping; JS ToPrimitive and Symbol rejection happen in the host.
    pub fn select_mathematical(&self, value: &str, bigint: bool) -> Result<&'static str, Error> {
        self.select_input(value, bigint, !bigint)
    }

    // ECMA-402 §17.5.2 rounds the mathematical value before selecting a category.
    // https://tc39.es/ecma402/#sec-resolveplural
    pub fn select_input(
        &self,
        value: &str,
        bigint: bool,
        string: bool,
    ) -> Result<&'static str, Error> {
        let value = crate::mathematical::MathematicalValue::from_input(value, bigint, string);
        let formatted = self.formatted_value(&value)?;
        self.rules
            .select_rounded(&formatted, self.exponent(&formatted)?, self.ordinal)
    }

    fn formatted_value(
        &self,
        value: &crate::mathematical::MathematicalValue,
    ) -> Result<String, Error> {
        self.round(
            &value.value,
            value.string_digit_count,
            value.string_fraction_digit_count,
        )
    }

    pub fn select_range_mathematical(
        &self,
        start: &str,
        end: &str,
        start_bigint: bool,
        end_bigint: bool,
    ) -> Result<&str, Error> {
        self.select_range_input(
            start,
            end,
            start_bigint,
            end_bigint,
            !start_bigint,
            !end_bigint,
        )
    }

    // ECMA-402 §17.5.4 resolves the rounded endpoints before selecting a range.
    // https://tc39.es/ecma402/#sec-resolvepluralrange
    pub fn select_range_input(
        &self,
        start: &str,
        end: &str,
        start_bigint: bool,
        end_bigint: bool,
        start_string: bool,
        end_string: bool,
    ) -> Result<&str, Error> {
        let start =
            crate::mathematical::MathematicalValue::from_input(start, start_bigint, start_string);
        let end = crate::mathematical::MathematicalValue::from_input(end, end_bigint, end_string);
        if start.value == "NaN" || end.value == "NaN" {
            return Err(Error::InvalidRange);
        }
        let start = self.formatted_value(&start)?;
        let end = self.formatted_value(&end)?;
        self.rules.select_range_rounded(
            &start,
            &end,
            self.exponent(&start)?,
            self.exponent(&end)?,
            self.ordinal,
        )
    }

    pub fn select_range(&self, start: &str, end: &str) -> Result<&str, Error> {
        // ECMA-402 §17.5.4 steps 1–9: reject NaN before resolving either endpoint.
        // https://tc39.es/ecma402/#sec-resolvepluralrange
        if start == "NaN" || end == "NaN" {
            return Err(Error::InvalidRange);
        }
        let start = self.formatted(start)?;
        let end = self.formatted(end)?;
        self.rules.select_range_rounded(
            &start,
            &end,
            self.exponent(&start)?,
            self.exponent(&end)?,
            self.ordinal,
        )
    }
}

// Keep the sign for directed rounding and any visible trailing fraction zeros.
fn shift_decimal(value: &str, places: isize) -> Result<String, Error> {
    let (integer, fraction) = crate::mathematical::parts(value).ok_or(Error::InvalidNumber)?;
    let sign = if value.starts_with('-') { "-" } else { "" };
    let point = integer.len() as isize + places;
    let mut digits = format!("{integer}{fraction}");
    if point <= 0 {
        return Ok(format!("{sign}0.{}{digits}", "0".repeat((-point) as usize)));
    }
    let point = point as usize;
    if point < digits.len() {
        digits.insert(point, '.');
    } else {
        digits.push_str(&"0".repeat(point - digits.len()));
    }
    Ok(format!("{sign}{digits}"))
}
