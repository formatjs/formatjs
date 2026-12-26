//! Locale rules from explicit packs or a build-compiled provider. Compiled rules
//! use ICU4X binary data; explicit JSON providers compile CLDR expressions on load.
//! Constructor options and ECMA-402 decimal rounding are added above this layer.

use std::collections::BTreeMap;
use std::fmt;

use formatjs_intl_locale::matcher::canonicalize_data_locale;
use icu_plurals::provider::rules::runtime::ast::Rule;
use icu_plurals::provider::{PluralRulesData, PluralsCardinalV1, PluralsOrdinalV1};
use icu_plurals::{PluralCategory, PluralOperands, PluralRules, RawPluralOperands};
use icu_provider::prelude::*;
use serde::Deserialize;

pub mod digits;
pub mod ffi;
pub mod instance;
pub mod mathematical;
pub mod registry;

#[derive(Debug)]
pub enum Error {
    InvalidData(String),
    InvalidNumber,
    InvalidRange,
    InvalidOption(&'static str),
    Digits(digits::Error),
    MissingLocale,
}
impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidData(message) => write!(out, "Invalid plural data: {message}"),
            Self::InvalidNumber => out.write_str("Invalid formatted decimal"),
            Self::InvalidRange => out.write_str("Plural range endpoints cannot be NaN"),
            Self::InvalidOption(name) => write!(out, "Invalid plural option: {name}"),
            Self::Digits(error) => error.fmt(out),
            Self::MissingLocale => out.write_str("Plural locale data is not loaded"),
        }
    }
}
impl std::error::Error for Error {}
impl From<digits::Error> for Error {
    fn from(error: digits::Error) -> Self {
        Self::Digits(error)
    }
}

#[derive(Deserialize)]
struct Pack {
    #[serde(default, rename = "formatVersion")]
    format_version: Option<u8>,
    locale: String,
    #[serde(default)]
    aliases: Vec<String>,
    cardinal: RulesData,
    ordinal: RulesData,
    #[serde(default)]
    ranges: formatjs_intl_data::CompactMap<formatjs_intl_data::CompactStrMap>,
    #[serde(default, rename = "compactExponents")]
    compact_exponents: BTreeMap<String, BTreeMap<i16, u8>>,
}

struct Provider {
    cardinal: DataPayload<PluralsCardinalV1>,
    ordinal: DataPayload<PluralsOrdinalV1>,
}
impl DataProvider<PluralsCardinalV1> for Provider {
    fn load(&self, _request: DataRequest) -> Result<DataResponse<PluralsCardinalV1>, DataError> {
        Ok(DataResponse {
            metadata: Default::default(),
            payload: self.cardinal.clone(),
        })
    }
}
impl DataProvider<PluralsOrdinalV1> for Provider {
    fn load(&self, _request: DataRequest) -> Result<DataResponse<PluralsOrdinalV1>, DataError> {
        Ok(DataResponse {
            metadata: Default::default(),
            payload: self.ordinal.clone(),
        })
    }
}

struct OwnedRule(Rule<'static>);
impl<'de> Deserialize<'de> for OwnedRule {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = OwnedRule;
            fn expecting(&self, output: &mut fmt::Formatter) -> fmt::Result {
                output.write_str("a CLDR rule or compiled rule bytes")
            }
            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                let rule =
                    Rule::deserialize(serde::de::value::BorrowedStrDeserializer::<E>::new(value))?;
                Ok(OwnedRule(Rule(rule.0.into_owned())))
            }
            fn visit_bytes<E: serde::de::Error>(self, value: &[u8]) -> Result<Self::Value, E> {
                let rule = Rule::deserialize(
                    serde::de::value::BorrowedBytesDeserializer::<E>::new(value),
                )?;
                Ok(OwnedRule(Rule(rule.0.into_owned())))
            }
        }
        if deserializer.is_human_readable() {
            deserializer.deserialize_str(Visitor)
        } else {
            deserializer.deserialize_bytes(Visitor)
        }
    }
}
#[derive(Deserialize)]
struct RulesData {
    zero: Option<OwnedRule>,
    one: Option<OwnedRule>,
    two: Option<OwnedRule>,
    few: Option<OwnedRule>,
    many: Option<OwnedRule>,
}
impl RulesData {
    fn rules(self) -> PluralRulesData<'static> {
        PluralRulesData {
            zero: self.zero.map(|rule| rule.0),
            one: self.one.map(|rule| rule.0),
            two: self.two.map(|rule| rule.0),
            few: self.few.map(|rule| rule.0),
            many: self.many.map(|rule| rule.0),
        }
    }
}

fn name(category: PluralCategory) -> &'static str {
    match category {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}
fn category(value: &str) -> Option<PluralCategory> {
    match value {
        "zero" => Some(PluralCategory::Zero),
        "one" => Some(PluralCategory::One),
        "two" => Some(PluralCategory::Two),
        "few" => Some(PluralCategory::Few),
        "many" => Some(PluralCategory::Many),
        "other" => Some(PluralCategory::Other),
        _ => None,
    }
}

fn bounded_digits(digits: &str) -> u64 {
    let low = digits.len().saturating_sub(18);
    let value = digits[low..]
        .bytes()
        .fold(0u64, |value, digit| value * 10 + u64::from(digit - b'0'));
    // Low digits preserve CLDR moduli; mark nonzero high digits so large
    // operands cannot equal a small literal. ICU4X uses this encoding for i.
    value
        + if digits[..low].bytes().any(|digit| digit != b'0') {
            1_000_000_000_000_000_000
        } else {
            0
        }
}

fn operands(decimal: &str, exponent: usize) -> Result<PluralOperands, Error> {
    // CLDR operands retain every visible fraction digit. Reading the decimal
    // string also avoids ICU's 18-digit fraction and i16 magnitude limits.
    // https://github.com/unicode-org/cldr/blob/acd6d88ae493633240e19a87a721076a8a75c310/docs/ldml/tr35-numbers.md#L1353-L1374
    let (integer, fraction) = mathematical::parts(decimal).ok_or(Error::InvalidNumber)?;
    let significant = fraction.trim_end_matches('0');
    Ok(PluralOperands::from(RawPluralOperands {
        i: bounded_digits(integer),
        v: fraction.len(),
        w: significant.len(),
        f: bounded_digits(fraction),
        t: bounded_digits(significant),
        c: exponent,
    }))
}

pub struct LocaleRules {
    locale: String,
    aliases: Vec<String>,
    cardinal: PluralRules,
    ordinal: PluralRules,
    ranges: formatjs_intl_data::CompactMap<formatjs_intl_data::CompactStrMap>,
    compact_exponents: BTreeMap<String, BTreeMap<i16, u8>>,
}
impl LocaleRules {
    /// Load one locale. The resulting rules own their payloads; callers may
    /// release the JSON buffer immediately. No global available-locale set exists.
    pub fn from_json(json: &str) -> Result<Self, Error> {
        let pack: Pack =
            serde_json::from_str(json).map_err(|error| Error::InvalidData(error.to_string()))?;
        Self::from_pack(pack)
    }

    fn from_pack(pack: Pack) -> Result<Self, Error> {
        if pack.format_version.is_some_and(|version| version != 1) {
            return Err(Error::InvalidData("formatVersion".to_owned()));
        }
        let locale = canonicalize_data_locale(&pack.locale)
            .map_err(|_| Error::InvalidData("locale".to_owned()))?;
        let aliases = pack
            .aliases
            .iter()
            .map(|alias| {
                canonicalize_data_locale(alias).map_err(|_| Error::InvalidData("alias".to_owned()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        for (kind, ranges) in pack.ranges.iter() {
            if !["cardinal", "ordinal"].contains(&kind) {
                return Err(Error::InvalidData("range type".to_owned()));
            }
            for (key, value) in ranges.iter() {
                let Some((start, end)) = key.split_once('_') else {
                    return Err(Error::InvalidData("range key".to_owned()));
                };
                if category(start).is_none() || category(end).is_none() || category(value).is_none()
                {
                    return Err(Error::InvalidData("range category".to_owned()));
                }
            }
        }
        // The private provider serves this explicitly selected pack. Locale
        // negotiation happens outside it, before constructing ICU4X rules.
        let provider = Provider {
            cardinal: DataPayload::from_owned(pack.cardinal.rules()),
            ordinal: DataPayload::from_owned(pack.ordinal.rules()),
        };
        let cardinal = PluralRules::try_new_cardinal_unstable(&provider, Default::default())
            .map_err(|error| Error::InvalidData(error.to_string()))?;
        let ordinal = PluralRules::try_new_ordinal_unstable(&provider, Default::default())
            .map_err(|error| Error::InvalidData(error.to_string()))?;
        Ok(Self {
            locale,
            aliases,
            cardinal,
            ordinal,
            ranges: pack.ranges,
            compact_exponents: pack.compact_exponents,
        })
    }
    pub fn locale(&self) -> &str {
        &self.locale
    }
    pub(crate) fn has_compact_exponents(&self, long: bool) -> bool {
        self.compact_exponents
            .get(if long { "long" } else { "short" })
            .is_some_and(|patterns| !patterns.is_empty())
    }
    pub(crate) fn compact_exponent_for_magnitude(&self, magnitude: i64, long: bool) -> usize {
        let clamped = magnitude.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16;
        self.compact_exponents
            .get(if long { "long" } else { "short" })
            .and_then(|patterns| patterns.range(..=clamped).next_back())
            .map(|(_, exponent)| usize::from(*exponent))
            .unwrap_or(0)
    }
    pub fn compact_exponent(&self, formatted: &str, long: bool) -> Result<usize, Error> {
        let (integer, fraction) = mathematical::parts(formatted).ok_or(Error::InvalidNumber)?;
        let integer = integer.trim_start_matches('0');
        let magnitude = if !integer.is_empty() {
            (integer.len() - 1) as i64
        } else {
            fraction
                .bytes()
                .position(|digit| digit != b'0')
                .map(|position| -((position + 1) as i64))
                .unwrap_or(0)
        };
        // ECMA-402 §17.5.2 steps 8–10 use the locale's compact scale after rounding.
        // https://tc39.es/ecma402/#sec-resolveplural
        Ok(self.compact_exponent_for_magnitude(magnitude, long))
    }
    fn rules(&self, ordinal: bool) -> &PluralRules {
        if ordinal {
            &self.ordinal
        } else {
            &self.cardinal
        }
    }
    pub(crate) fn categories_mask(&self, ordinal: bool) -> u8 {
        let mut mask = 0u8;
        for category in self.rules(ordinal).categories() {
            mask |= match category {
                PluralCategory::Zero => 1 << 0,
                PluralCategory::One => 1 << 1,
                PluralCategory::Two => 1 << 2,
                PluralCategory::Few => 1 << 3,
                PluralCategory::Many => 1 << 4,
                PluralCategory::Other => 1 << 5,
            };
        }
        mask
    }
    pub fn categories(&self, ordinal: bool) -> Vec<&'static str> {
        // ECMA-402 §17.3.2 step 4 specifies category order.
        // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
        [
            PluralCategory::Zero,
            PluralCategory::One,
            PluralCategory::Two,
            PluralCategory::Few,
            PluralCategory::Many,
            PluralCategory::Other,
        ]
        .into_iter()
        .filter(|category| {
            self.rules(ordinal)
                .categories()
                .any(|value| value == *category)
        })
        .map(name)
        .collect()
    }
    /// ECMA-402 §17.5.1 uses the rounded decimal. ICU4X sees trailing zeros.
    /// https://tc39.es/ecma402/#sec-pluralruleselect
    pub fn select_rounded(
        &self,
        decimal: &str,
        exponent: usize,
        ordinal: bool,
    ) -> Result<&'static str, Error> {
        if ["NaN", "Infinity", "-Infinity"].contains(&decimal) {
            return Ok("other");
        }
        Ok(name(
            self.rules(ordinal)
                .category_for(operands(decimal, exponent)?),
        ))
    }
    pub(crate) fn select_range_categories(
        &self,
        first: &'static str,
        last: &'static str,
        ordinal: bool,
    ) -> &str {
        let kind = if ordinal { "ordinal" } else { "cardinal" };
        // ECMA-402 §17.5.3 selects the locale's range category.
        // https://tc39.es/ecma402/#sec-pluralruleselectrange
        self.ranges
            .get(kind)
            .and_then(|ranges| ranges.get(&format!("{first}_{last}")))
            .unwrap_or(last)
    }
    /// ECMA-402 §17.5.4 steps 1–9 reject NaN, permit infinities, then compare
    /// formatted strings (including compact scale) before consulting the locale's range matrix.
    /// https://tc39.es/ecma402/#sec-resolvepluralrange
    pub fn select_range_rounded(
        &self,
        start: &str,
        end: &str,
        start_exponent: usize,
        end_exponent: usize,
        ordinal: bool,
    ) -> Result<&str, Error> {
        if start == "NaN" || end == "NaN" {
            return Err(Error::InvalidRange);
        }
        let first = self.select_rounded(start, start_exponent, ordinal)?;
        let last = self.select_rounded(end, end_exponent, ordinal)?;
        if start == end && start_exponent == end_exponent {
            return Ok(first);
        }
        Ok(self.select_range_categories(first, last, ordinal))
    }
}

impl<'de> serde::Deserialize<'de> for LocaleRules {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let pack = Pack::deserialize(deserializer)?;
        Self::from_pack(pack).map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "compiled_data")]
mod compiled_data {
    include!(env!("FORMATJS_COMPILED_LOCALES"));
}
