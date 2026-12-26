//! Validated plural instances. JS coercion and locale negotiation precede this
//! layer; instances retain their selected payload when more locales are loaded.

use crate::{Error, LocaleRules, digits, mathematical};
use fixed_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::str::FromStr;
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

fn canonical_decimal(input: &str) -> Result<Cow<'_, str>, Error> {
    if mathematical::parts(input).is_some() {
        return Ok(Cow::Borrowed(input));
    }
    let decimal = Decimal::from_str(input).map_err(|_| Error::InvalidNumber)?;
    Ok(Cow::Owned(decimal.to_string()))
}

fn decimal_magnitude(input: &str) -> Result<Option<i64>, Error> {
    let (integer, fraction) = mathematical::parts(input).ok_or(Error::InvalidNumber)?;
    let integer = integer.trim_start_matches('0');
    if !integer.is_empty() {
        return Ok(Some((integer.len() - 1) as i64));
    }
    Ok(fraction
        .bytes()
        .position(|digit| digit != b'0')
        .map(|position| -((position + 1) as i64)))
}

// Scale a finite decimal string by 10^-exponent, preserving sign for directed rounding.
fn shift_decimal_right(input: &str, exponent: usize) -> Result<Cow<'_, str>, Error> {
    if exponent == 0 {
        return Ok(Cow::Borrowed(input));
    }
    let negative = input.starts_with('-');
    let (integer, fraction) = mathematical::parts(input).ok_or(Error::InvalidNumber)?;
    let integer = integer.trim_start_matches('0');
    let mut out = String::with_capacity(input.len() + exponent + 2);
    if negative {
        out.push('-');
    }
    if integer.len() > exponent {
        let cut = integer.len() - exponent;
        out.push_str(&integer[..cut]);
        let tail_int = &integer[cut..];
        let trimmed_frac = fraction.trim_end_matches('0');
        if !trimmed_frac.is_empty() {
            out.push('.');
            out.push_str(tail_int);
            out.push_str(trimmed_frac);
        } else {
            let trimmed_tail = tail_int.trim_end_matches('0');
            if !trimmed_tail.is_empty() {
                out.push('.');
                out.push_str(trimmed_tail);
            }
        }
    } else {
        out.push('0');
        let trimmed_frac = fraction.trim_end_matches('0');
        let leading_zeros = exponent - integer.len();
        if !trimmed_frac.is_empty() {
            out.push('.');
            out.extend(std::iter::repeat_n('0', leading_zeros));
            out.push_str(integer);
            out.push_str(trimmed_frac);
        } else {
            let trimmed_int = integer.trim_end_matches('0');
            if !trimmed_int.is_empty() {
                out.push('.');
                out.extend(std::iter::repeat_n('0', leading_zeros));
                out.push_str(trimmed_int);
            }
        }
    }
    Ok(Cow::Owned(out))
}

fn push_normalized_integer(out: &mut String, parts: &[&str], trailing_zeros: usize) {
    let mut non_zero = false;
    for part in parts {
        let slice = if non_zero {
            *part
        } else {
            let trimmed = part.trim_start_matches('0');
            if !trimmed.is_empty() {
                non_zero = true;
            }
            trimmed
        };
        out.push_str(slice);
    }
    if non_zero {
        out.extend(std::iter::repeat_n('0', trailing_zeros));
    } else {
        out.push('0');
    }
}

// LDML TR35 §5.1.1 (Compact Decimal Notation): plural operands i/v/w/f/t are
// computed from the rounded scaled value after shifting its decimal point left
// by the compact exponent (e.g. "1.2" with c=3 -> "1200", "1.2345" -> "1234.5").
// https://unicode.org/reports/tr35/tr35-numbers.html#Operands
fn shift_decimal_left(decimal: &str, exponent: usize) -> Cow<'_, str> {
    if exponent == 0 {
        return Cow::Borrowed(decimal);
    }
    let Some((integer, fraction)) = decimal.split_once('.') else {
        let mut out = String::with_capacity(decimal.len() + exponent);
        push_normalized_integer(&mut out, &[decimal], exponent);
        return Cow::Owned(out);
    };
    if fraction.len() > exponent {
        let mut out = String::with_capacity(decimal.len());
        push_normalized_integer(&mut out, &[integer, &fraction[..exponent]], 0);
        out.push('.');
        out.push_str(&fraction[exponent..]);
        Cow::Owned(out)
    } else if fraction.len() == exponent {
        let mut out = String::with_capacity(integer.len() + fraction.len());
        push_normalized_integer(&mut out, &[integer, fraction], 0);
        Cow::Owned(out)
    } else {
        let mut out = String::with_capacity(integer.len() + exponent);
        push_normalized_integer(&mut out, &[integer, fraction], exponent - fraction.len());
        Cow::Owned(out)
    }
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

    // ECMA-402 §17.5.2 / §16.5.12: scale by 10^-exp, round the scaled value,
    // and re-check the compact exponent if rounding carried to a higher magnitude.
    // https://tc39.es/ecma402/#sec-resolveplural
    // https://tc39.es/ecma402/#sec-computeexponent
    fn resolve_formatted(
        &self,
        input: &str,
        digit_count: usize,
        fraction_digit_count: usize,
    ) -> Result<(String, usize), Error> {
        if ["NaN", "Infinity", "-Infinity"].contains(&input) {
            return Ok((input.to_owned(), 0));
        }
        let long = self.compact_display == "long";
        if self.notation == "compact" && self.rules.has_compact_exponents(long) {
            let input = canonical_decimal(input)?;
            if let Some(magnitude) = decimal_magnitude(&input)? {
                let mut exponent = self.rules.compact_exponent_for_magnitude(magnitude, long);
                let scaled = shift_decimal_right(&input, exponent)?;
                let mut formatted = self.digits.format_string_with_precision(
                    &scaled,
                    digit_count,
                    fraction_digit_count,
                )?;
                if let Some(new_magnitude) = decimal_magnitude(&formatted)?
                    && new_magnitude != magnitude - exponent as i64
                {
                    let next_exponent = self
                        .rules
                        .compact_exponent_for_magnitude(new_magnitude + exponent as i64, long);
                    if next_exponent != exponent {
                        exponent = next_exponent;
                        let scaled = shift_decimal_right(&input, exponent)?;
                        formatted = self.digits.format_string_with_precision(
                            &scaled,
                            digit_count,
                            fraction_digit_count,
                        )?;
                    }
                }
                return Ok((formatted, exponent));
            }
            return Ok((
                self.digits.format_string_with_precision(
                    &input,
                    digit_count,
                    fraction_digit_count,
                )?,
                0,
            ));
        }
        Ok((
            self.digits
                .format_string_with_precision(input, digit_count, fraction_digit_count)?,
            0,
        ))
    }

    fn select_resolved(&self, formatted: &str, exponent: usize) -> Result<&'static str, Error> {
        let operands = shift_decimal_left(formatted, exponent);
        self.rules.select_rounded(&operands, exponent, self.ordinal)
    }

    fn select_range_resolved(
        &self,
        start: (&str, usize),
        end: (&str, usize),
    ) -> Result<&str, Error> {
        let first = self.select_resolved(start.0, start.1)?;
        let last = self.select_resolved(end.0, end.1)?;
        if start.0 == end.0 && start.1 == end.1 {
            return Ok(first);
        }
        Ok(self
            .rules
            .select_range_categories(first, last, self.ordinal))
    }

    /// Input is a ToIntlMathematicalValue result serialized as a decimal string.
    pub fn select(&self, value: &str) -> Result<&'static str, Error> {
        let (formatted, exponent) = self.resolve_formatted(value, 0, 0)?;
        self.select_resolved(&formatted, exponent)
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
        let (formatted, exponent) = self.resolve_formatted(
            &value.value,
            value.string_digit_count,
            value.string_fraction_digit_count,
        )?;
        self.select_resolved(&formatted, exponent)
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
        let (start_formatted, start_exponent) = self.resolve_formatted(
            &start.value,
            start.string_digit_count,
            start.string_fraction_digit_count,
        )?;
        let (end_formatted, end_exponent) = self.resolve_formatted(
            &end.value,
            end.string_digit_count,
            end.string_fraction_digit_count,
        )?;
        self.select_range_resolved(
            (&start_formatted, start_exponent),
            (&end_formatted, end_exponent),
        )
    }

    pub fn select_range(&self, start: &str, end: &str) -> Result<&str, Error> {
        // ECMA-402 §17.5.4 steps 1–9: reject NaN before resolving either endpoint.
        // https://tc39.es/ecma402/#sec-resolvepluralrange
        if start == "NaN" || end == "NaN" {
            return Err(Error::InvalidRange);
        }
        let (start_formatted, start_exponent) = self.resolve_formatted(start, 0, 0)?;
        let (end_formatted, end_exponent) = self.resolve_formatted(end, 0, 0)?;
        self.select_range_resolved(
            (&start_formatted, start_exponent),
            (&end_formatted, end_exponent),
        )
    }
}
