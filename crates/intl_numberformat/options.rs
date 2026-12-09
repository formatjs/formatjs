use crate::{Error, metadata};
use formatjs_intl_pluralrules::digits::{Digits, Options as DigitOptions};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum GroupingInput {
    Boolean(bool),
    Name(String),
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    pub locale_matcher: Option<String>,
    pub numbering_system: Option<String>,
    pub style: Option<String>,
    pub currency: Option<String>,
    pub currency_display: Option<String>,
    pub currency_sign: Option<String>,
    pub unit: Option<String>,
    pub unit_display: Option<String>,
    pub notation: Option<String>,
    pub compact_display: Option<String>,
    pub use_grouping: Option<GroupingInput>,
    pub sign_display: Option<String>,
    #[serde(flatten)]
    pub digits: DigitOptions,
}

pub(crate) fn choice<'a>(
    value: Option<&'a str>,
    default: &'a str,
    choices: &[&str],
    key: &'static str,
) -> Result<&'a str, Error> {
    let value = value.unwrap_or(default);
    if choices.contains(&value) {
        Ok(value)
    } else {
        Err(Error::Range(key))
    }
}
fn choice_static(
    value: Option<&str>,
    default: &'static str,
    choices: &[&'static str],
    key: &'static str,
) -> Result<&'static str, Error> {
    let Some(value) = value else {
        return Ok(default);
    };
    choices
        .iter()
        .copied()
        .find(|&candidate| candidate == value)
        .ok_or(Error::Range(key))
}
pub(crate) fn digit_error(error: formatjs_intl_pluralrules::digits::Error) -> Error {
    match error {
        formatjs_intl_pluralrules::digits::Error::Range(key) => Error::Range(key),
        formatjs_intl_pluralrules::digits::Error::Type(key) => Error::Type(key),
        formatjs_intl_pluralrules::digits::Error::InvalidNumber => Error::Range("value"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grouping {
    Disabled,
    Auto,
    Always,
    Min2,
}
impl Serialize for Grouping {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Disabled => serializer.serialize_bool(false),
            Self::Auto => serializer.serialize_str("auto"),
            Self::Always => serializer.serialize_str("always"),
            Self::Min2 => serializer.serialize_str("min2"),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedOptions {
    pub locale: String,
    pub numbering_system: String,
    pub style: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_display: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency_sign: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_display: Option<&'static str>,
    #[serde(flatten)]
    pub digits: Digits,
    pub use_grouping: Grouping,
    pub notation: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compact_display: Option<&'static str>,
    pub sign_display: &'static str,
}

#[derive(Default)]
pub(crate) struct TypedOptions<'a> {
    pub style: u8,
    pub currency: Option<&'a str>,
    pub currency_display: u8,
    pub currency_sign: u8,
    pub unit: Option<&'a str>,
    pub unit_display: u8,
    pub notation: u8,
    pub compact_display: u8,
    pub use_grouping: u8,
    pub sign_display: u8,
    pub rounding_mode: u8,
    pub rounding_priority: u8,
    pub trailing_zero_display: u8,
    pub minimum_integer_digits: i16,
    pub minimum_fraction_digits: i16,
    pub maximum_fraction_digits: i16,
    pub minimum_significant_digits: i16,
    pub maximum_significant_digits: i16,
    pub rounding_increment: i16,
}

impl TypedOptions<'_> {
    pub const DEFAULT: Self = Self {
        style: 0,
        currency: None,
        currency_display: 0,
        currency_sign: 0,
        unit: None,
        unit_display: 0,
        notation: 0,
        compact_display: 0,
        use_grouping: 0,
        sign_display: 0,
        rounding_mode: 0,
        rounding_priority: 0,
        trailing_zero_display: 0,
        minimum_integer_digits: -1,
        minimum_fraction_digits: -1,
        maximum_fraction_digits: -1,
        minimum_significant_digits: -1,
        maximum_significant_digits: -1,
        rounding_increment: -1,
    };
}

pub(crate) fn resolve_typed(
    locale: String,
    numbering_system: String,
    opts: &TypedOptions<'_>,
) -> Result<ResolvedOptions, Error> {
    let style = match opts.style {
        0 => "decimal",
        1 => "percent",
        2 => "currency",
        3 => "unit",
        _ => return Err(Error::Range("style")),
    };
    if let Some(currency) = opts.currency {
        if currency.len() != 3 || !currency.bytes().all(|value| value.is_ascii_alphabetic()) {
            return Err(Error::Range("currency"));
        }
    }
    if style == "currency" && opts.currency.is_none() {
        return Err(Error::Type("currency"));
    }
    let currency_display = match opts.currency_display {
        0 => "symbol",
        1 => "code",
        2 => "narrowSymbol",
        3 => "name",
        _ => return Err(Error::Range("currencyDisplay")),
    };
    let currency_sign = match opts.currency_sign {
        0 => "standard",
        1 => "accounting",
        _ => return Err(Error::Range("currencySign")),
    };
    let mut cached_metadata = None;
    if let Some(unit) = opts.unit {
        let meta = metadata::load()?;
        cached_metadata = Some(meta);
        let simple = |unit: &str| meta.units.contains(unit);
        if !simple(unit)
            && !unit
                .split_once("-per-")
                .is_some_and(|(a, b)| simple(a) && simple(b))
        {
            return Err(Error::Range("unit"));
        }
    }
    if style == "unit" && opts.unit.is_none() {
        return Err(Error::Type("unit"));
    }
    let unit_display = match opts.unit_display {
        0 => "short",
        1 => "narrow",
        2 => "long",
        _ => return Err(Error::Range("unitDisplay")),
    };
    let notation = match opts.notation {
        0 => "standard",
        1 => "scientific",
        2 => "engineering",
        3 => "compact",
        _ => return Err(Error::Range("notation")),
    };
    let currency = if style == "currency" {
        opts.currency.map(|code| {
            if code.bytes().all(|b| b.is_ascii_uppercase()) {
                code.to_owned()
            } else {
                code.to_ascii_uppercase()
            }
        })
    } else {
        None
    };
    let (minimum, maximum) = if style == "currency" && notation == "standard" {
        let meta = match cached_metadata {
            Some(meta) => meta,
            None => metadata::load()?,
        };
        let digits = *meta
            .currency_digits
            .get(currency.as_deref().unwrap())
            .unwrap_or(&2);
        (digits, digits)
    } else {
        (0, if style == "percent" { 0 } else { 3 })
    };
    let opt_digit = |value: i16| -> Option<f64> { (value >= 0).then(|| f64::from(value)) };
    let rounding_mode = match opts.rounding_mode {
        0 => None,
        1 => Some("ceil".to_owned()),
        2 => Some("floor".to_owned()),
        3 => Some("expand".to_owned()),
        4 => Some("trunc".to_owned()),
        5 => Some("halfCeil".to_owned()),
        6 => Some("halfFloor".to_owned()),
        7 => Some("halfTrunc".to_owned()),
        8 => Some("halfEven".to_owned()),
        _ => return Err(Error::Range("roundingMode")),
    };
    let rounding_priority = match opts.rounding_priority {
        0 => None,
        1 => Some("morePrecision".to_owned()),
        2 => Some("lessPrecision".to_owned()),
        _ => return Err(Error::Range("roundingPriority")),
    };
    let trailing_zero_display = match opts.trailing_zero_display {
        0 => None,
        1 => Some("stripIfInteger".to_owned()),
        2 => Some("stripToMinimum".to_owned()),
        _ => return Err(Error::Range("trailingZeroDisplay")),
    };
    let digit_options = DigitOptions {
        minimum_integer_digits: opt_digit(opts.minimum_integer_digits),
        minimum_fraction_digits: opt_digit(opts.minimum_fraction_digits),
        maximum_fraction_digits: opt_digit(opts.maximum_fraction_digits),
        minimum_significant_digits: opt_digit(opts.minimum_significant_digits),
        maximum_significant_digits: opt_digit(opts.maximum_significant_digits),
        rounding_increment: opt_digit(opts.rounding_increment),
        rounding_mode,
        rounding_priority,
        trailing_zero_display,
    };
    let digits =
        Digits::with_fraction_defaults(&digit_options, notation == "compact", minimum, maximum)
            .map_err(digit_error)?;
    let compact_display = match opts.compact_display {
        0 => "short",
        1 => "long",
        _ => return Err(Error::Range("compactDisplay")),
    };
    let use_grouping = match opts.use_grouping {
        0 => Grouping::Auto,
        1 => Grouping::Always,
        2 => Grouping::Min2,
        3 => Grouping::Disabled,
        4 => Grouping::Always,
        _ => return Err(Error::Range("useGrouping")),
    };
    let sign_display = match opts.sign_display {
        0 => "auto",
        1 => "never",
        2 => "always",
        3 => "exceptZero",
        4 => "negative",
        _ => return Err(Error::Range("signDisplay")),
    };
    Ok(ResolvedOptions {
        locale,
        numbering_system,
        style,
        currency,
        currency_display: (style == "currency").then_some(currency_display),
        currency_sign: (style == "currency").then_some(currency_sign),
        unit: if style == "unit" {
            opts.unit.map(str::to_owned)
        } else {
            None
        },
        unit_display: (style == "unit").then_some(unit_display),
        digits,
        use_grouping,
        notation,
        compact_display: (notation == "compact").then_some(compact_display),
        sign_display,
    })
}

pub(crate) fn resolve(
    locale: String,
    numbering_system: String,
    options: &Options,
) -> Result<ResolvedOptions, Error> {
    let style = choice_static(
        options.style.as_deref(),
        "decimal",
        &["decimal", "percent", "currency", "unit"],
        "style",
    )?;
    if let Some(currency) = &options.currency {
        if currency.len() != 3 || !currency.bytes().all(|value| value.is_ascii_alphabetic()) {
            return Err(Error::Range("currency"));
        }
    }
    if style == "currency" && options.currency.is_none() {
        return Err(Error::Type("currency"));
    }
    let currency_display = choice_static(
        options.currency_display.as_deref(),
        "symbol",
        &["code", "symbol", "narrowSymbol", "name"],
        "currencyDisplay",
    )?;
    let currency_sign = choice_static(
        options.currency_sign.as_deref(),
        "standard",
        &["standard", "accounting"],
        "currencySign",
    )?;
    let mut cached_metadata = None;
    if let Some(unit) = &options.unit {
        let meta = metadata::load()?;
        cached_metadata = Some(meta);
        let simple = |unit: &str| meta.units.contains(unit);
        if !simple(unit)
            && !unit
                .split_once("-per-")
                .is_some_and(|(a, b)| simple(a) && simple(b))
        {
            return Err(Error::Range("unit"));
        }
    }
    if style == "unit" && options.unit.is_none() {
        return Err(Error::Type("unit"));
    }
    let unit_display = choice_static(
        options.unit_display.as_deref(),
        "short",
        &["short", "narrow", "long"],
        "unitDisplay",
    )?;
    let notation = choice_static(
        options.notation.as_deref(),
        "standard",
        &["standard", "scientific", "engineering", "compact"],
        "notation",
    )?;
    let currency = options.currency.as_deref().map(str::to_ascii_uppercase);
    let (minimum, maximum) = if style == "currency" && notation == "standard" {
        let meta = match cached_metadata {
            Some(meta) => meta,
            None => metadata::load()?,
        };
        // ECMA-402 §16.5.1 defaults to two digits for unknown currencies.
        // https://tc39.es/ecma402/#sec-currencydigits
        let digits = *meta
            .currency_digits
            .get(currency.as_deref().unwrap())
            .unwrap_or(&2);
        (digits, digits)
    } else {
        (0, if style == "percent" { 0 } else { 3 })
    };
    let digits =
        Digits::with_fraction_defaults(&options.digits, notation == "compact", minimum, maximum)
            .map_err(digit_error)?;
    let compact_display = choice_static(
        options.compact_display.as_deref(),
        "short",
        &["short", "long"],
        "compactDisplay",
    )?;
    let default_grouping = if notation == "compact" {
        Grouping::Min2
    } else {
        Grouping::Auto
    };
    let use_grouping = match options.use_grouping.as_ref() {
        None => default_grouping,
        Some(GroupingInput::Boolean(false)) => Grouping::Disabled,
        Some(GroupingInput::Boolean(true)) => Grouping::Always,
        Some(GroupingInput::Name(name)) => match name.as_str() {
            "true" | "false" => default_grouping,
            "auto" => Grouping::Auto,
            "always" => Grouping::Always,
            "min2" => Grouping::Min2,
            _ => return Err(Error::Range("useGrouping")),
        },
    };
    let sign_display = choice_static(
        options.sign_display.as_deref(),
        "auto",
        &["auto", "always", "never", "exceptZero", "negative"],
        "signDisplay",
    )?;
    Ok(ResolvedOptions {
        locale,
        numbering_system,
        style,
        currency: if style == "currency" { currency } else { None },
        currency_display: (style == "currency").then_some(currency_display),
        currency_sign: (style == "currency").then_some(currency_sign),
        unit: if style == "unit" {
            options.unit.clone()
        } else {
            None
        },
        unit_display: (style == "unit").then_some(unit_display),
        digits,
        use_grouping,
        notation,
        compact_display: (notation == "compact").then_some(compact_display),
        sign_display,
    })
}
