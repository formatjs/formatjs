//! Locale-independent ECMA-402 digit options and decimal rounding. Inputs are
//! already coerced by the JS boundary; inactive digit options stay unvalidated.

use fixed_decimal::{Decimal, RoundingIncrement, UnsignedDecimal, UnsignedRoundingMode};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    pub minimum_integer_digits: Option<f64>,
    pub minimum_fraction_digits: Option<f64>,
    pub maximum_fraction_digits: Option<f64>,
    pub minimum_significant_digits: Option<f64>,
    pub maximum_significant_digits: Option<f64>,
    pub rounding_increment: Option<f64>,
    pub rounding_mode: Option<String>,
    pub rounding_priority: Option<String>,
    pub trailing_zero_display: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    Range(&'static str),
    Type(&'static str),
    InvalidNumber,
}
impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Range(option) | Self::Type(option) => {
                write!(out, "Invalid digit option: {option}")
            }
            Self::InvalidNumber => out.write_str("Expected a finite decimal"),
        }
    }
}
impl std::error::Error for Error {}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Mode {
    Ceil,
    Floor,
    Expand,
    Trunc,
    HalfCeil,
    HalfFloor,
    HalfExpand,
    HalfTrunc,
    HalfEven,
}
impl Mode {
    fn parse(value: &str) -> Result<Self, Error> {
        Ok(match value {
            "ceil" => Self::Ceil,
            "floor" => Self::Floor,
            "expand" => Self::Expand,
            "trunc" => Self::Trunc,
            "halfCeil" => Self::HalfCeil,
            "halfFloor" => Self::HalfFloor,
            "halfExpand" => Self::HalfExpand,
            "halfTrunc" => Self::HalfTrunc,
            "halfEven" => Self::HalfEven,
            _ => return Err(Error::Range("roundingMode")),
        })
    }
    // ECMA-402 §16.5.16 maps signed rounding modes to unsigned modes.
    // https://tc39.es/ecma402/#sec-getunsignedroundingmode
    fn unsigned(self, negative: bool) -> UnsignedRoundingMode {
        use UnsignedRoundingMode::*;
        match self {
            Self::Ceil => {
                if negative {
                    Trunc
                } else {
                    Expand
                }
            }
            Self::Floor => {
                if negative {
                    Expand
                } else {
                    Trunc
                }
            }
            Self::Expand => Expand,
            Self::Trunc => Trunc,
            Self::HalfCeil => {
                if negative {
                    HalfTrunc
                } else {
                    HalfExpand
                }
            }
            Self::HalfFloor => {
                if negative {
                    HalfExpand
                } else {
                    HalfTrunc
                }
            }
            Self::HalfExpand => HalfExpand,
            Self::HalfTrunc => HalfTrunc,
            Self::HalfEven => HalfEven,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Priority {
    Auto,
    MorePrecision,
    LessPrecision,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum TrailingZeros {
    Auto,
    StripIfInteger,
    StripToMinimum,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Fraction,
    Significant,
    More,
    Less,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Digits {
    minimum_integer_digits: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    minimum_fraction_digits: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    maximum_fraction_digits: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    minimum_significant_digits: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    maximum_significant_digits: Option<u8>,
    rounding_increment: u16,
    rounding_mode: Mode,
    rounding_priority: Priority,
    trailing_zero_display: TrailingZeros,
    #[serde(skip)]
    kind: Kind,
}

fn number(
    value: Option<f64>,
    min: u16,
    max: u16,
    fallback: u16,
    name: &'static str,
) -> Result<u16, Error> {
    let Some(value) = value else {
        return Ok(fallback);
    };
    // DefaultNumberOption tests the original value before flooring it.
    if !value.is_finite() || value < f64::from(min) || value > f64::from(max) {
        return Err(Error::Range(name));
    }
    Ok(value.floor() as u16)
}
impl Digits {
    pub fn minimum_integer_digits(&self) -> u8 {
        self.minimum_integer_digits
    }
    pub fn minimum_fraction_digits(&self) -> Option<u8> {
        self.minimum_fraction_digits
    }
    pub fn maximum_fraction_digits(&self) -> Option<u8> {
        self.maximum_fraction_digits
    }
    pub fn minimum_significant_digits(&self) -> Option<u8> {
        self.minimum_significant_digits
    }
    pub fn maximum_significant_digits(&self) -> Option<u8> {
        self.maximum_significant_digits
    }
    pub fn rounding_increment(&self) -> u16 {
        self.rounding_increment
    }
    pub fn rounding_mode_code(&self) -> u8 {
        match self.rounding_mode {
            Mode::HalfExpand => 0,
            Mode::Ceil => 1,
            Mode::Floor => 2,
            Mode::Expand => 3,
            Mode::Trunc => 4,
            Mode::HalfCeil => 5,
            Mode::HalfFloor => 6,
            Mode::HalfTrunc => 7,
            Mode::HalfEven => 8,
        }
    }
    pub fn rounding_priority_code(&self) -> u8 {
        match self.rounding_priority {
            Priority::Auto => 0,
            Priority::MorePrecision => 1,
            Priority::LessPrecision => 2,
        }
    }
    pub fn trailing_zero_display_code(&self) -> u8 {
        match self.trailing_zero_display {
            TrailingZeros::Auto => 0,
            TrailingZeros::StripIfInteger => 1,
            TrailingZeros::StripToMinimum => 2,
        }
    }
    /// Build plural-selection digit limits from already-resolved digit bounds
    /// without round-tripping through JSON.
    pub fn for_plural_selection(&self) -> Result<Self, Error> {
        let options = Options {
            minimum_integer_digits: Some(f64::from(self.minimum_integer_digits)),
            minimum_fraction_digits: self.minimum_fraction_digits.map(f64::from),
            maximum_fraction_digits: self.maximum_fraction_digits.map(f64::from),
            minimum_significant_digits: self.minimum_significant_digits.map(f64::from),
            maximum_significant_digits: self.maximum_significant_digits.map(f64::from),
            ..Default::default()
        };
        Self::new(&options, false)
    }

    /// Rounded unsigned text, including BigInt integers beyond ICU's i16
    /// magnitude range.
    // ECMA-402 §16.5.2 rounds the magnitude before formatting digits.
    // https://tc39.es/ecma402/#sec-formatnumerictostring
    pub fn format_string(&self, input: &str) -> Result<String, Error> {
        let Some((integer, fraction)) = crate::mathematical::parts(input) else {
            return self.format(input).map(|value| value.formatted_string);
        };
        // Canonical text within these fraction bounds needs no rounding or padding.
        if self.kind == Kind::Fraction
            && self.rounding_increment == 1
            && self.minimum_integer_digits == 1
            && self.minimum_fraction_digits == Some(0)
            && self
                .maximum_fraction_digits
                .is_some_and(|maximum| fraction.len() <= usize::from(maximum))
            && !integer.is_empty()
            && integer.len() <= i16::MAX as usize - 2
            && (integer.len() == 1 || !integer.starts_with('0'))
            && (fraction.is_empty() || !fraction.ends_with('0'))
            && input.len() == integer.len() + fraction.len() + usize::from(!fraction.is_empty())
        {
            return Ok(input.to_owned());
        }
        let integer = integer.trim_start_matches('0');
        if integer.len() <= i16::MAX as usize - 2 {
            return self.format(input).map(|value| value.formatted_string);
        }
        let frac_nonzero = fraction.bytes().any(|digit| digit != b'0');
        let mode = self.rounding_mode.unsigned(input.starts_with('-'));
        // For huge integers, significant rounding always has a larger rounding
        // magnitude than fraction rounding. MorePrecision chooses fraction;
        // LessPrecision chooses significant, even after a carry.
        // https://tc39.es/ecma402/#sec-formatnumerictostring
        if matches!(self.kind, Kind::Significant | Kind::Less) {
            let maximum = usize::from(self.maximum_significant_digits.unwrap());
            let mut retained = integer.as_bytes()[..maximum].to_vec();
            let remainder = &integer.as_bytes()[maximum..];
            let nonzero = frac_nonzero || remainder.iter().any(|digit| *digit != b'0');
            let above_half = remainder[0] > b'5'
                || (remainder[0] == b'5'
                    && (frac_nonzero || remainder[1..].iter().any(|digit| *digit != b'0')));
            let exactly_half = remainder[0] == b'5'
                && !frac_nonzero
                && !remainder[1..].iter().any(|digit| *digit != b'0');
            // ECMA-402 §16.5.17 chooses the lower or upper neighbor.
            // https://tc39.es/ecma402/#sec-applyunsignedroundingmode
            let expand = match mode {
                UnsignedRoundingMode::Trunc => false,
                UnsignedRoundingMode::Expand => nonzero,
                UnsignedRoundingMode::HalfExpand => above_half || exactly_half,
                UnsignedRoundingMode::HalfTrunc => above_half,
                UnsignedRoundingMode::HalfEven => {
                    above_half || (exactly_half && (retained[maximum - 1] - b'0') % 2 != 0)
                }
                _ => unreachable!("validated rounding mode"),
            };
            if expand {
                increment_ascii(&mut retained);
            }
            let carry = usize::from(retained.len() > maximum);
            retained.resize(integer.len() + carry, b'0');
            return Ok(String::from_utf8(retained).unwrap());
        }
        // Every supported increment divides 10^12, with an even quotient.
        // Rounding this suffix preserves both remainder and halfEven parity;
        // only a carry can affect the untouched integer prefix.
        const SUFFIX: usize = 12;
        let cut = integer.len() - SUFFIX;
        let mut prefix = integer.as_bytes()[..cut].to_vec();
        let tail_source = if frac_nonzero {
            std::borrow::Cow::Owned(format!("{}.{}", &integer[cut..], fraction))
        } else {
            std::borrow::Cow::Borrowed(&integer[cut..])
        };
        let mut source =
            UnsignedDecimal::from_str(&tail_source).map_err(|_| Error::InvalidNumber)?;
        source.trim_start();
        let mut rounded = self.fraction(&source, mode, 0, 0).0;
        if self.trailing_zero_display == TrailingZeros::StripIfInteger {
            rounded.trim_end_if_integer();
        }
        let rounded = rounded.to_string();
        let (tail, fraction) = rounded.split_once('.').unwrap_or((&rounded, ""));
        let tail = if tail.len() > SUFFIX {
            increment_ascii(&mut prefix);
            &tail[1..]
        } else {
            tail
        };
        let mut result = String::from_utf8(prefix).unwrap();
        result.extend(std::iter::repeat_n('0', SUFFIX - tail.len()));
        result.push_str(tail);
        if !fraction.is_empty() {
            result.push('.');
            result.push_str(fraction);
        }
        Ok(result)
    }

    pub fn new(options: &Options, compact: bool) -> Result<Self, Error> {
        Self::with_fraction_defaults(options, compact, 0, 3)
    }

    pub fn with_fraction_defaults(
        options: &Options,
        compact: bool,
        minimum_default: u8,
        maximum_default: u8,
    ) -> Result<Self, Error> {
        if minimum_default > maximum_default || maximum_default > 100 {
            return Err(Error::Range("fractionDigits"));
        }
        // ECMA-402 §16.1.2 steps 1–16 read common options before picking digit limits.
        // https://tc39.es/ecma402/#sec-setnumberformatdigitoptions
        let minimum_integer_digits = number(
            options.minimum_integer_digits,
            1,
            21,
            1,
            "minimumIntegerDigits",
        )? as u8;
        let rounding_increment =
            number(options.rounding_increment, 1, 5000, 1, "roundingIncrement")?;
        if ![
            1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 2500, 5000,
        ]
        .contains(&rounding_increment)
        {
            return Err(Error::Range("roundingIncrement"));
        }
        let rounding_mode = Mode::parse(options.rounding_mode.as_deref().unwrap_or("halfExpand"))?;
        let mut rounding_priority = match options.rounding_priority.as_deref().unwrap_or("auto") {
            "auto" => Priority::Auto,
            "morePrecision" => Priority::MorePrecision,
            "lessPrecision" => Priority::LessPrecision,
            _ => return Err(Error::Range("roundingPriority")),
        };
        let trailing_zero_display = match options.trailing_zero_display.as_deref().unwrap_or("auto")
        {
            "auto" => TrailingZeros::Auto,
            "stripIfInteger" => TrailingZeros::StripIfInteger,
            "stripToMinimum" => TrailingZeros::StripToMinimum,
            _ => return Err(Error::Range("trailingZeroDisplay")),
        };
        let has_significant = options.minimum_significant_digits.is_some()
            || options.maximum_significant_digits.is_some();
        let has_fraction =
            options.minimum_fraction_digits.is_some() || options.maximum_fraction_digits.is_some();
        // Steps 17–22 coerce and validate active precision options.
        // https://tc39.es/ecma402/#sec-setnumberformatdigitoptions
        let need_significant = rounding_priority != Priority::Auto || has_significant;
        let need_fraction =
            rounding_priority != Priority::Auto || !(has_significant || (!has_fraction && compact));
        let (mut minimum_significant_digits, mut maximum_significant_digits) = (None, None);
        if need_significant {
            let min = number(
                options.minimum_significant_digits,
                1,
                21,
                1,
                "minimumSignificantDigits",
            )?;
            let max = number(
                options.maximum_significant_digits,
                min,
                21,
                21,
                "maximumSignificantDigits",
            )?;
            minimum_significant_digits = Some(min as u8);
            maximum_significant_digits = Some(max as u8);
        }
        let (mut minimum_fraction_digits, mut maximum_fraction_digits) = (None, None);
        if need_fraction {
            let min_default = u16::from(minimum_default);
            let max_default = u16::from(if rounding_increment == 1 {
                maximum_default
            } else {
                minimum_default
            });
            let mut min = options
                .minimum_fraction_digits
                .map(|value| number(Some(value), 0, 100, 0, "minimumFractionDigits"))
                .transpose()?;
            let mut max = options
                .maximum_fraction_digits
                .map(|value| number(Some(value), 0, 100, 0, "maximumFractionDigits"))
                .transpose()?;
            if min.is_none() {
                min = Some(min_default.min(max.unwrap_or(max_default)));
            }
            if max.is_none() {
                max = Some(max_default.max(min.unwrap()));
            }
            if min.unwrap() > max.unwrap() {
                return Err(Error::Range("maximumFractionDigits"));
            }
            minimum_fraction_digits = Some(min.unwrap() as u8);
            maximum_fraction_digits = Some(max.unwrap() as u8);
        }
        // Steps 23–28 set compact defaults and priority, then check the increment.
        // https://tc39.es/ecma402/#sec-setnumberformatdigitoptions
        let kind = if !need_significant && !need_fraction {
            minimum_fraction_digits = Some(0);
            maximum_fraction_digits = Some(0);
            minimum_significant_digits = Some(1);
            maximum_significant_digits = Some(2);
            rounding_priority = Priority::MorePrecision;
            Kind::More
        } else if rounding_priority == Priority::MorePrecision {
            Kind::More
        } else if rounding_priority == Priority::LessPrecision {
            Kind::Less
        } else if has_significant {
            Kind::Significant
        } else {
            Kind::Fraction
        };
        if rounding_increment != 1 {
            if kind != Kind::Fraction {
                return Err(Error::Type("roundingIncrement"));
            }
            if minimum_fraction_digits != maximum_fraction_digits {
                return Err(Error::Range("roundingIncrement"));
            }
        }
        Ok(Self {
            minimum_integer_digits,
            minimum_fraction_digits,
            maximum_fraction_digits,
            minimum_significant_digits,
            maximum_significant_digits,
            rounding_increment,
            rounding_mode,
            rounding_priority,
            trailing_zero_display,
            kind,
        })
    }
    /// Keeps the arbitrary-length BigInt path when no source precision is needed.
    pub fn format_string_with_precision(
        &self,
        input: &str,
        digit_count: usize,
        fraction_digit_count: usize,
    ) -> Result<String, Error> {
        if (digit_count == 0 && fraction_digit_count == 0)
            || self.trailing_zero_display == TrailingZeros::StripToMinimum
        {
            self.format_string(input)
        } else {
            self.format_with_precision(input, digit_count, fraction_digit_count)
                .map(|value| value.formatted_string)
        }
    }

    pub fn format(&self, input: &str) -> Result<Formatted, Error> {
        self.format_with_precision(input, 0, 0)
    }

    /// Source digit counts from Keep trailing zeros' Intl MV record. Counts
    /// precede notation/percent scaling; zero uses the source fraction count.
    /// https://tc39.es/proposal-intl-keep-trailing-zeros/#sec-formatnumerictostring
    pub fn format_with_precision(
        &self,
        input: &str,
        digit_count: usize,
        fraction_digit_count: usize,
    ) -> Result<Formatted, Error> {
        let (digit_count, fraction_digit_count) =
            if self.trailing_zero_display == TrailingZeros::StripToMinimum {
                (0, 0)
            } else {
                (digit_count, fraction_digit_count)
            };
        let mut number = Decimal::from_str(input).map_err(|_| Error::InvalidNumber)?;
        // ECMA-402 §16.5.2 steps 1–6 preserve the sign for directed rounding. The
        // formatted digits are unsigned. Plural range equality uses that string.
        // https://tc39.es/ecma402/#sec-formatnumerictostring
        let mode = self.rounding_mode.unsigned(input.starts_with('-'));
        let mut source = number.absolute.clone();
        source.trim_start();
        let (mut rounded, magnitude) = match self.kind {
            Kind::Fraction => self.fraction(&source, mode, digit_count, fraction_digit_count),
            Kind::Significant => self.significant(&source, mode, digit_count, fraction_digit_count),
            Kind::More | Kind::Less => {
                let significant =
                    self.significant(&source, mode, digit_count, fraction_digit_count);
                let fraction = self.fraction(&source, mode, digit_count, fraction_digit_count);
                // Steps 7.c–d: compare rounding magnitudes, including carries.
                // https://tc39.es/ecma402/#sec-formatnumerictostring
                if (significant.1 <= fraction.1) == (self.kind == Kind::More) {
                    significant
                } else {
                    fraction
                }
            }
        };
        // Steps 9–13: strip fractional zeros for integer results, then pad only
        // the formatted integer. Keep returned rounded number mathematically equal.
        // https://tc39.es/ecma402/#sec-formatnumerictostring
        if self.trailing_zero_display == TrailingZeros::StripIfInteger {
            rounded.trim_end_if_integer();
        }
        rounded.pad_start(i16::from(self.minimum_integer_digits));
        let formatted_string = rounded.to_string();
        number.absolute = rounded;
        Ok(Formatted {
            number,
            formatted_string,
            rounding_magnitude: magnitude,
        })
    }
    fn fraction(
        &self,
        source: &UnsignedDecimal,
        mode: UnsignedRoundingMode,
        digit_count: usize,
        fraction_digit_count: usize,
    ) -> (UnsignedDecimal, i16) {
        let max = self.maximum_fraction_digits.unwrap();
        let mut increment = self.rounding_increment;
        let mut shift = 0;
        while increment % 10 == 0 {
            increment /= 10;
            shift += 1;
        }
        let increment = match increment {
            1 => RoundingIncrement::MultiplesOf1,
            2 => RoundingIncrement::MultiplesOf2,
            5 => RoundingIncrement::MultiplesOf5,
            25 => RoundingIncrement::MultiplesOf25,
            _ => unreachable!("validated increment"),
        };
        let mut result = source.clone();
        // ECMA-402 §16.5.8: round at the selected increment and retain minimum
        // fraction digits and report -maxFraction, independent of increment size.
        // https://tc39.es/ecma402/#sec-torawfixed
        result.round_with_mode_and_increment(-i16::from(max) + shift, mode, increment);
        let source_fraction = if result.is_zero() {
            fraction_digit_count
        } else {
            // Equivalent to digitCount - int + zn in ToRawFixed, including
            // leading fractional zeros and carries from rounding.
            let exponent = i64::from(result.nonzero_magnitude_start()) + 1;
            usize::try_from(
                i64::try_from(digit_count)
                    .unwrap_or(i64::MAX)
                    .saturating_sub(exponent)
                    .max(0),
            )
            .unwrap_or(usize::MAX)
        };
        let minimum = usize::from(self.minimum_fraction_digits.unwrap())
            .max(source_fraction)
            .min(usize::from(max));
        result.trim_end();
        result.pad_end(-(minimum as i16));
        (result, -i16::from(max))
    }
    fn significant(
        &self,
        source: &UnsignedDecimal,
        mode: UnsignedRoundingMode,
        digit_count: usize,
        fraction_digit_count: usize,
    ) -> (UnsignedDecimal, i16) {
        let max = i16::from(self.maximum_significant_digits.unwrap());
        let minimum = usize::from(self.minimum_significant_digits.unwrap());
        let mut result = source.clone();
        let position = source.nonzero_magnitude_start().saturating_sub(max - 1);
        result.round_with_mode(position, mode);
        let exponent = result.nonzero_magnitude_start();
        // ECMA-402 §16.5.7: a carry can change e. Minimum precision pads zeros,
        // and the returned rounding magnitude is e-maxPrecision+1.
        // https://tc39.es/ecma402/#sec-torawprecision
        let source_precision = if result.is_zero() {
            fraction_digit_count.saturating_add(1)
        } else {
            digit_count
        };
        let minimum = minimum.max(source_precision).min(max as usize) as i16;
        result.trim_end();
        result.pad_end((exponent - minimum + 1).min(0));
        (result, exponent - max + 1)
    }
}

fn increment_ascii(digits: &mut Vec<u8>) {
    for digit in digits.iter_mut().rev() {
        if *digit != b'9' {
            *digit += 1;
            return;
        }
        *digit = b'0';
    }
    digits.insert(0, b'1');
}

pub struct Formatted {
    pub number: Decimal,
    pub formatted_string: String,
    pub rounding_magnitude: i16,
}
