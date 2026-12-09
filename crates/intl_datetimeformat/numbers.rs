use crate::{Error, fields::FractionalDigits};
use formatjs_intl_numberformat::{GroupingInput, NumberFormat, Options, registry::Registry};
use serde::{Deserialize, Deserializer};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

pub struct NumberData {
    registry: Registry,
    cache: Mutex<BTreeMap<(String, String, u8), Arc<NumberFormat>>>,
}
impl std::fmt::Debug for NumberData {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NumberData")
            .field("locales", &self.registry.available_locales())
            .finish()
    }
}
impl<'de> Deserialize<'de> for NumberData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let data = formatjs_intl_numberformat::LocaleData::deserialize(deserializer)?;
        Self::from_data(data).map_err(serde::de::Error::custom)
    }
}
impl NumberData {
    pub fn from_json(json: &str) -> Result<Self, Error> {
        Self::from_data(
            formatjs_intl_numberformat::LocaleData::from_json(json)
                .map_err(|_| Error::InvalidLocaleData)?,
        )
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) fn compiled() -> Arc<Self> {
        static COMPILED: std::sync::OnceLock<Arc<NumberData>> = std::sync::OnceLock::new();
        COMPILED
            .get_or_init(|| {
                Arc::new(Self {
                    registry: Registry::with_compiled_data(),
                    cache: Mutex::new(BTreeMap::new()),
                })
            })
            .clone()
    }
    fn from_data(data: formatjs_intl_numberformat::LocaleData) -> Result<Self, Error> {
        let mut registry = Registry::default();
        registry
            .add_data(data)
            .map_err(|_| Error::InvalidLocaleData)?;
        Ok(Self {
            registry,
            cache: Mutex::new(BTreeMap::new()),
        })
    }

    // ECMA-402 §11.5.4 steps 1–11: use the resolved numbering system without grouping.
    // https://tc39.es/ecma402/#sec-formatdatetimepattern
    pub(crate) fn formatter(
        &self,
        locale: &str,
        system: &str,
        minimum: u8,
    ) -> Result<Arc<NumberFormat>, Error> {
        let key = (locale.into(), system.into(), minimum);
        let mut cache = self.cache.lock().map_err(|_| Error::InvalidLocaleData)?;
        if let Some(formatter) = cache.get(&key) {
            return Ok(formatter.clone());
        }
        let mut options = Options {
            numbering_system: Some(system.into()),
            use_grouping: Some(GroupingInput::Boolean(false)),
            ..Default::default()
        };
        options.digits.minimum_integer_digits = Some(f64::from(minimum));
        let formatter = Arc::new(
            self.registry
                .create(&[locale.into()], &options)
                .map_err(|_| Error::InvalidLocaleData)?,
        );
        cache.insert(key, formatter.clone());
        Ok(formatter)
    }

    pub fn decimal(&self, locale: &str, system: &str) -> Result<String, Error> {
        self.formatter(locale, system, 1)?
            .format_to_parts("1.1")
            .map_err(|_| Error::InvalidLocaleData)?
            .into_iter()
            .find(|part| part.kind == "decimal")
            .map(|part| part.value)
            .ok_or(Error::InvalidLocaleData)
    }

    pub fn formatters(
        &self,
        locale: &str,
        system: &str,
        fractional: Option<FractionalDigits>,
    ) -> Result<NumberFormatters, Error> {
        let fractional_digits = fractional.map(u8::from);
        if system == "latn" {
            return Ok(NumberFormatters {
                numeric: None,
                two_digit: None,
                fractional: None,
                fractional_digits,
                digits: DigitTable::Ascii,
            });
        }
        let numeric = self.formatter(locale, system, 1)?;
        let two_digit = self.formatter(locale, system, 2)?;
        let fractional = fractional_digits
            .map(|digits| self.formatter(locale, system, digits))
            .transpose()?;
        let digits = DigitTable::detect(&numeric);
        Ok(NumberFormatters {
            numeric: Some(numeric),
            two_digit: Some(two_digit),
            fractional,
            fractional_digits,
            digits,
        })
    }
}

const DIGIT_PAIRS: &[u8; 200] = b"\
00010203040506070809\
10111213141516171819\
20212223242526272829\
30313233343536373839\
40414243444546474849\
50515253545556575859\
60616263646566676869\
70717273747576777879\
80818283848586878889\
90919293949596979899";

#[inline]
fn push_ascii_two_digit(value: u32, out: &mut String) {
    let idx = ((value % 100) as usize) * 2;
    // SAFETY: DIGIT_PAIRS contains only ASCII digits '0'..='9'.
    out.push_str(unsafe { std::str::from_utf8_unchecked(&DIGIT_PAIRS[idx..idx + 2]) });
}

#[inline]
fn push_ascii_numeric(value: u32, out: &mut String) {
    if value < 10 {
        out.push((b'0' + value as u8) as char);
        return;
    }
    if value < 100 {
        let idx = (value as usize) * 2;
        // SAFETY: DIGIT_PAIRS contains only ASCII digits '0'..='9'.
        out.push_str(unsafe { std::str::from_utf8_unchecked(&DIGIT_PAIRS[idx..idx + 2]) });
        return;
    }
    if value < 10_000 {
        if value >= 1_000 {
            let hi = ((value / 100) as usize) * 2;
            let lo = ((value % 100) as usize) * 2;
            let bytes = [
                DIGIT_PAIRS[hi],
                DIGIT_PAIRS[hi + 1],
                DIGIT_PAIRS[lo],
                DIGIT_PAIRS[lo + 1],
            ];
            // SAFETY: all bytes are ASCII digits '0'..='9'.
            out.push_str(unsafe { std::str::from_utf8_unchecked(&bytes) });
        } else {
            let hi = (value / 100) as u8;
            let lo = ((value % 100) as usize) * 2;
            let bytes = [b'0' + hi, DIGIT_PAIRS[lo], DIGIT_PAIRS[lo + 1]];
            // SAFETY: all bytes are ASCII digits '0'..='9'.
            out.push_str(unsafe { std::str::from_utf8_unchecked(&bytes) });
        }
        return;
    }
    let mut buf = [0u8; 10];
    let mut n = value;
    let mut pos = buf.len();
    while n > 0 {
        pos -= 1;
        buf[pos] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    // SAFETY: all bytes in buf[pos..] are ASCII digits '0'..='9'.
    out.push_str(unsafe { std::str::from_utf8_unchecked(&buf[pos..]) });
}

#[derive(Clone, Copy)]
enum DigitTable {
    Ascii,
    Unicode([char; 10]),
    Fallback,
}

impl DigitTable {
    fn detect(formatter: &NumberFormat) -> Self {
        let Ok(parts) = formatter.format_to_parts("1023456789") else {
            return Self::Fallback;
        };
        if parts.len() != 1 || parts[0].kind != "integer" {
            return Self::Fallback;
        }
        let mut chars = parts[0].value.chars();
        let mut raw = ['\0'; 10];
        for slot in &mut raw {
            let Some(ch) = chars.next() else {
                return Self::Fallback;
            };
            *slot = ch;
        }
        if chars.next().is_some() {
            return Self::Fallback;
        }
        // Input was "1023456789", so index 1 is '0' and index 0 is '1'.
        let table = [
            raw[1], raw[0], raw[2], raw[3], raw[4], raw[5], raw[6], raw[7], raw[8], raw[9],
        ];
        if table == ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'] {
            Self::Ascii
        } else {
            Self::Unicode(table)
        }
    }

    #[inline]
    fn write_u32(self, value: u32, min_digits: usize, out: &mut String) {
        match self {
            Self::Ascii => {
                if min_digits <= 1 {
                    push_ascii_numeric(value, out);
                    return;
                }
                let mut buf = [b'0'; 10];
                let mut n = value;
                let mut pos = buf.len();
                loop {
                    pos -= 1;
                    buf[pos] = b'0' + (n % 10) as u8;
                    n /= 10;
                    if n == 0 {
                        break;
                    }
                }
                let start = pos.min(buf.len().saturating_sub(min_digits));
                // SAFETY: all bytes in buf[start..] are ASCII digits '0'..='9'.
                out.push_str(unsafe { std::str::from_utf8_unchecked(&buf[start..]) });
            }
            Self::Unicode(table) => {
                let mut buf = [0u8; 10];
                let mut n = value;
                let mut pos = buf.len();
                loop {
                    pos -= 1;
                    buf[pos] = (n % 10) as u8;
                    n /= 10;
                    if n == 0 {
                        break;
                    }
                }
                let digit_count = buf.len() - pos;
                if digit_count < min_digits {
                    let zero = table[0];
                    for _ in 0..(min_digits - digit_count) {
                        out.push(zero);
                    }
                }
                for &d in &buf[pos..] {
                    out.push(table[d as usize]);
                }
            }
            Self::Fallback => unreachable!(),
        }
    }

    #[inline]
    fn write_two_digit(self, value: u32, out: &mut String) {
        match self {
            Self::Ascii => push_ascii_two_digit(value, out),
            Self::Unicode(table) => {
                let last_two = value % 100;
                out.push(table[(last_two / 10) as usize]);
                out.push(table[(last_two % 10) as usize]);
            }
            Self::Fallback => unreachable!(),
        }
    }
}

pub struct NumberFormatters {
    numeric: Option<Arc<NumberFormat>>,
    two_digit: Option<Arc<NumberFormat>>,
    fractional: Option<Arc<NumberFormat>>,
    fractional_digits: Option<u8>,
    digits: DigitTable,
}
impl NumberFormatters {
    #[inline]
    pub fn is_ascii(&self) -> bool {
        matches!(self.digits, DigitTable::Ascii)
    }

    pub fn format_nan(
        &self,
        locale: &crate::data::LocaleData,
        resolution_locale: &str,
        system: &str,
    ) -> Result<String, Error> {
        let nf = match &self.numeric {
            Some(nf) => nf.clone(),
            None => locale.numbers()?.formatter(resolution_locale, system, 1)?,
        };
        nf.format("NaN").map_err(|_| Error::InvalidLocaleData)
    }

    #[inline]
    pub fn write_numeric_with(
        &self,
        value: i32,
        locale: &crate::data::LocaleData,
        resolution_locale: &str,
        system: &str,
        out: &mut String,
    ) -> Result<(), Error> {
        if value >= 0 && !matches!(self.digits, DigitTable::Fallback) {
            self.digits.write_u32(value as u32, 1, out);
            return Ok(());
        }
        self.write_numeric_slow(value, locale, resolution_locale, system, out)
    }

    #[cold]
    fn write_numeric_slow(
        &self,
        value: i32,
        locale: &crate::data::LocaleData,
        resolution_locale: &str,
        system: &str,
        out: &mut String,
    ) -> Result<(), Error> {
        let nf = match &self.numeric {
            Some(nf) => nf.clone(),
            None => locale.numbers()?.formatter(resolution_locale, system, 1)?,
        };
        let formatted = nf
            .format(&value.to_string())
            .map_err(|_| Error::InvalidLocaleData)?;
        out.push_str(&formatted);
        Ok(())
    }

    #[inline]
    pub fn write_two_digit_with(
        &self,
        value: i32,
        locale: &crate::data::LocaleData,
        resolution_locale: &str,
        system: &str,
        out: &mut String,
    ) -> Result<(), Error> {
        if value >= 0 && !matches!(self.digits, DigitTable::Fallback) {
            self.digits.write_two_digit(value as u32, out);
            return Ok(());
        }
        self.write_two_digit_slow(value, locale, resolution_locale, system, out)
    }

    #[cold]
    fn write_two_digit_slow(
        &self,
        value: i32,
        locale: &crate::data::LocaleData,
        resolution_locale: &str,
        system: &str,
        out: &mut String,
    ) -> Result<(), Error> {
        let nf = match &self.two_digit {
            Some(nf) => nf.clone(),
            None => locale.numbers()?.formatter(resolution_locale, system, 2)?,
        };
        let result = nf
            .format(&value.to_string())
            .map_err(|_| Error::InvalidLocaleData)?;
        // ECMA-402 §11.5.4 step 15.f.ix keeps the last two code points.
        let count = result.chars().count();
        for ch in result.chars().skip(count.saturating_sub(2)) {
            out.push(ch);
        }
        Ok(())
    }

    #[inline]
    pub fn write_fractional(&self, value: u32, out: &mut String) -> Result<(), Error> {
        let min_digits = self.fractional_digits.ok_or(Error::InvalidPattern)? as usize;
        if !matches!(self.digits, DigitTable::Fallback) {
            self.digits.write_u32(value, min_digits, out);
            return Ok(());
        }
        let formatted = self
            .fractional
            .as_ref()
            .ok_or(Error::InvalidPattern)?
            .format(&value.to_string())
            .map_err(|_| Error::InvalidLocaleData)?;
        out.push_str(&formatted);
        Ok(())
    }

    pub fn numeric_with(
        &self,
        value: i32,
        locale: &crate::data::LocaleData,
        resolution_locale: &str,
        system: &str,
    ) -> Result<String, Error> {
        let mut out = String::with_capacity(8);
        self.write_numeric_with(value, locale, resolution_locale, system, &mut out)?;
        Ok(out)
    }

    pub fn two_digit_with(
        &self,
        value: i32,
        locale: &crate::data::LocaleData,
        resolution_locale: &str,
        system: &str,
    ) -> Result<String, Error> {
        let mut out = String::with_capacity(8);
        self.write_two_digit_with(value, locale, resolution_locale, system, &mut out)?;
        Ok(out)
    }

    pub fn fractional(&self, value: u32) -> Result<String, Error> {
        let mut out = String::with_capacity(8);
        self.write_fractional(value, &mut out)?;
        Ok(out)
    }
}
