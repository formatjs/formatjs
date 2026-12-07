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
    fn formatter(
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
        let numeric = self.formatter(locale, system, 1)?;
        let two_digit = self.formatter(locale, system, 2)?;
        let fractional_digits = fractional.map(u8::from);
        let fractional = fractional_digits
            .map(|digits| self.formatter(locale, system, digits))
            .transpose()?;
        let digits = DigitTable::detect(&numeric);
        Ok(NumberFormatters {
            numeric,
            two_digit,
            fractional,
            fractional_digits,
            digits,
        })
    }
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
        match self {
            Self::Ascii => {
                if digit_count < min_digits {
                    for _ in 0..(min_digits - digit_count) {
                        out.push('0');
                    }
                }
                let mut ascii = [0u8; 10];
                for (dst, &d) in ascii[..digit_count].iter_mut().zip(&buf[pos..]) {
                    *dst = b'0' + d;
                }
                // SAFETY: all bytes in ascii[..digit_count] are ASCII '0'..='9'.
                out.push_str(unsafe { std::str::from_utf8_unchecked(&ascii[..digit_count]) });
            }
            Self::Unicode(table) => {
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
        let last_two = value % 100;
        let tens = (last_two / 10) as usize;
        let ones = (last_two % 10) as usize;
        match self {
            Self::Ascii => {
                let bytes = [b'0' + tens as u8, b'0' + ones as u8];
                // SAFETY: both bytes are ASCII '0'..='9'.
                out.push_str(unsafe { std::str::from_utf8_unchecked(&bytes) });
            }
            Self::Unicode(table) => {
                out.push(table[tens]);
                out.push(table[ones]);
            }
            Self::Fallback => unreachable!(),
        }
    }
}

pub struct NumberFormatters {
    pub(crate) numeric: Arc<NumberFormat>,
    pub(crate) two_digit: Arc<NumberFormat>,
    pub(crate) fractional: Option<Arc<NumberFormat>>,
    fractional_digits: Option<u8>,
    digits: DigitTable,
}
impl NumberFormatters {
    pub fn write_numeric(&self, value: i32, out: &mut String) -> Result<(), Error> {
        if value >= 0 && !matches!(self.digits, DigitTable::Fallback) {
            self.digits.write_u32(value as u32, 1, out);
            return Ok(());
        }
        let formatted = self
            .numeric
            .format(&value.to_string())
            .map_err(|_| Error::InvalidLocaleData)?;
        out.push_str(&formatted);
        Ok(())
    }

    pub fn write_two_digit(&self, value: i32, out: &mut String) -> Result<(), Error> {
        if value >= 0 && !matches!(self.digits, DigitTable::Fallback) {
            self.digits.write_two_digit(value as u32, out);
            return Ok(());
        }
        let result = self
            .two_digit
            .format(&value.to_string())
            .map_err(|_| Error::InvalidLocaleData)?;
        // ECMA-402 §11.5.4 step 15.f.ix keeps the last two code points.
        let count = result.chars().count();
        for ch in result.chars().skip(count.saturating_sub(2)) {
            out.push(ch);
        }
        Ok(())
    }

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

    pub fn numeric(&self, value: i32) -> Result<String, Error> {
        let mut out = String::with_capacity(8);
        self.write_numeric(value, &mut out)?;
        Ok(out)
    }
    pub fn two_digit(&self, value: i32) -> Result<String, Error> {
        let mut out = String::with_capacity(8);
        self.write_two_digit(value, &mut out)?;
        Ok(out)
    }
    pub fn fractional(&self, value: u32) -> Result<String, Error> {
        let mut out = String::with_capacity(8);
        self.write_fractional(value, &mut out)?;
        Ok(out)
    }
}
