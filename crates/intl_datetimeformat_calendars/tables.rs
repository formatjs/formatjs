use crate::arithmetic::{Calendar, fields};
use formatjs_intl_datetimeformat::{Error, calendar::CalendarFields};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct UmmRaw {
    first_year: i32,
    start_days: Vec<i64>,
    month_lengths: Vec<u16>,
}
pub(crate) struct UmmAlQura {
    data: UmmRaw,
}
impl UmmAlQura {
    // Proposal comparison §15.6.23 step 5.a: Validate packed Umm al-Qura year starts and month lengths.
    pub fn new(data: UmmRaw) -> Result<Self, Error> {
        if data.month_lengths.is_empty()
            || data.start_days.len() != data.month_lengths.len() + 1
            || i64::from(data.first_year) + data.month_lengths.len() as i64 - 1
                > i64::from(i32::MAX)
        {
            return Err(Error::InvalidLocaleData);
        }
        for (index, packed) in data.month_lengths.iter().copied().enumerate() {
            if packed > 4095
                || data.start_days[index].checked_add(348 + i64::from(packed.count_ones()))
                    != Some(data.start_days[index + 1])
            {
                return Err(Error::InvalidLocaleData);
            }
        }
        Ok(Self { data })
    }
    // Proposal comparison §15.6.23 step 5.a: Project local milliseconds into Umm al-Qura date fields.
    pub fn date_from_time(&self, milliseconds: i64) -> Result<CalendarFields, Error> {
        let epoch_day = milliseconds.div_euclid(86_400_000);
        let data = &self.data;
        if epoch_day < data.start_days[0]
            || epoch_day >= *data.start_days.last().ok_or(Error::InvalidLocaleData)?
        {
            return Calendar::IslamicCivil.date_from_time(milliseconds);
        }
        let year = data.start_days.partition_point(|start| *start <= epoch_day) - 1;
        let mut day = epoch_day - data.start_days[year];
        let packed = data.month_lengths[year];
        let mut month = 0;
        while day >= 29 + i64::from((packed >> month) & 1) {
            day -= 29 + i64::from((packed >> month) & 1);
            month += 1;
        }
        fields(
            "0",
            i64::from(data.first_year) + year as i64,
            month + 1,
            day + 1,
        )
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct LunisolarRaw {
    first_year: i32,
    end_day: i64,
    checkpoints: Vec<i64>,
    dictionary: Vec<u32>,
    #[serde(default)]
    month_checkpoints: Vec<i64>,
    years: String,
}
pub(crate) struct Lunisolar {
    first_year: i32,
    end_day: i64,
    checkpoints: Vec<i64>,
    dictionary: Vec<u32>,
    years: Vec<u16>,
}
// Proposal comparison §15.6.23 step 5.a: Sum month lengths for lunisolar year selection.
fn year_length(packed: u32) -> i64 {
    (if packed >> 13 == 0 { 12 } else { 13 }) * 29 + i64::from((packed & 8191).count_ones())
}
// Proposal comparison §15.6.23 step 5.a: Decode packed lunisolar dictionary digits.
fn digit(byte: u8) -> Result<u16, Error> {
    Ok(match byte {
        b'A'..=b'Z' => u16::from(byte - b'A'),
        b'a'..=b'z' => u16::from(byte - b'a') + 26,
        b'0'..=b'9' => u16::from(byte - b'0') + 52,
        b'-' => 62,
        b'_' => 63,
        _ => return Err(Error::InvalidLocaleData),
    })
}
impl Lunisolar {
    // Proposal comparison §15.6.23 step 5.a: Validate lunisolar dictionaries and year checkpoints.
    pub fn new(data: LunisolarRaw) -> Result<Self, Error> {
        if data.years.is_empty()
            || data.years.len() % 2 != 0
            || data.dictionary.is_empty()
            || data.dictionary.len() > 4096
        {
            return Err(Error::InvalidLocaleData);
        }
        for packed in &data.dictionary {
            let leap = packed >> 13;
            if leap > 12 || (leap == 0 && packed & 4096 != 0) {
                return Err(Error::InvalidLocaleData);
            }
        }
        let years = data
            .years
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| {
                let index = digit(pair[0])? * 64 + digit(pair[1])?;
                if usize::from(index) >= data.dictionary.len() {
                    return Err(Error::InvalidLocaleData);
                }
                Ok(index)
            })
            .collect::<Result<Vec<_>, _>>()?;
        if data.checkpoints.len() != years.len().div_ceil(64)
            || i64::from(data.first_year) + years.len() as i64 - 1 > i64::from(i32::MAX)
        {
            return Err(Error::InvalidLocaleData);
        }
        let mut cursor = *data.checkpoints.first().ok_or(Error::InvalidLocaleData)?;
        let mut months = 0;
        if !data.month_checkpoints.is_empty()
            && data.month_checkpoints.len() != data.checkpoints.len()
        {
            return Err(Error::InvalidLocaleData);
        }
        for (year, index) in years.iter().enumerate() {
            if year % 64 == 0 && data.checkpoints[year / 64] != cursor {
                return Err(Error::InvalidLocaleData);
            }
            if year % 64 == 0
                && !data.month_checkpoints.is_empty()
                && data.month_checkpoints[year / 64] != months
            {
                return Err(Error::InvalidLocaleData);
            }
            months += if data.dictionary[usize::from(*index)] >> 13 == 0 {
                12
            } else {
                13
            };
            cursor = cursor
                .checked_add(year_length(data.dictionary[usize::from(*index)]))
                .ok_or(Error::InvalidLocaleData)?;
        }
        if cursor != data.end_day {
            return Err(Error::InvalidLocaleData);
        }
        Ok(Self {
            first_year: data.first_year,
            end_day: data.end_day,
            checkpoints: data.checkpoints,
            dictionary: data.dictionary,
            years,
        })
    }
    #[cfg(feature = "compiled_data")]
    pub fn from_binary(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < 30 || &bytes[0..4] != b"FCL1" {
            return Err(Error::InvalidLocaleData);
        }
        let first_year = i32::from_le_bytes(bytes[4..8].try_into().unwrap());
        let start_day = i64::from_le_bytes(bytes[8..16].try_into().unwrap());
        let end_day = i64::from_le_bytes(bytes[16..24].try_into().unwrap());
        let dict_len = usize::from(u16::from_le_bytes(bytes[24..26].try_into().unwrap()));
        let year_count = u32::from_le_bytes(bytes[26..30].try_into().unwrap()) as usize;
        if year_count == 0
            || dict_len == 0
            || dict_len > 4096
            || i64::from(first_year) + year_count as i64 - 1 > i64::from(i32::MAX)
        {
            return Err(Error::InvalidLocaleData);
        }
        let dict_end = 30usize
            .checked_add(dict_len.checked_mul(4).ok_or(Error::InvalidLocaleData)?)
            .ok_or(Error::InvalidLocaleData)?;
        let lo_end = dict_end
            .checked_add(year_count)
            .ok_or(Error::InvalidLocaleData)?;
        let hi_end = lo_end
            .checked_add(year_count)
            .ok_or(Error::InvalidLocaleData)?;
        if bytes.len() != hi_end {
            return Err(Error::InvalidLocaleData);
        }
        let mut dictionary = Vec::with_capacity(dict_len);
        for chunk in bytes[30..dict_end].chunks_exact(4) {
            let packed = u32::from_le_bytes(chunk.try_into().unwrap());
            let leap = packed >> 13;
            if leap > 12 || (leap == 0 && packed & 4096 != 0) {
                return Err(Error::InvalidLocaleData);
            }
            dictionary.push(packed);
        }
        let lo = &bytes[dict_end..lo_end];
        let hi = &bytes[lo_end..hi_end];
        let mut years = Vec::with_capacity(year_count);
        let mut checkpoints = Vec::with_capacity(year_count.div_ceil(64));
        let mut cursor = start_day;
        for year in 0..year_count {
            let idx = u16::from(lo[year]) | (u16::from(hi[year]) << 8);
            let Some(&packed) = dictionary.get(usize::from(idx)) else {
                return Err(Error::InvalidLocaleData);
            };
            if year % 64 == 0 {
                checkpoints.push(cursor);
            }
            years.push(idx);
            cursor = cursor
                .checked_add(year_length(packed))
                .ok_or(Error::InvalidLocaleData)?;
        }
        if cursor != end_day {
            return Err(Error::InvalidLocaleData);
        }
        Ok(Self {
            first_year,
            end_day,
            checkpoints,
            dictionary,
            years,
        })
    }
    // Proposal comparison §15.6.23 step 5.a: Project an in-range lunisolar epoch day to calendar fields.
    pub fn date_from_time(&self, milliseconds: i64) -> Result<CalendarFields, Error> {
        let epoch_day = milliseconds.div_euclid(86_400_000);
        if epoch_day < self.checkpoints[0] || epoch_day >= self.end_day {
            return Err(Error::InvalidDate);
        }
        let checkpoint = self
            .checkpoints
            .partition_point(|start| *start <= epoch_day)
            - 1;
        let mut year = checkpoint * 64;
        let mut day = epoch_day - self.checkpoints[checkpoint];
        let mut packed = self.dictionary[usize::from(self.years[year])];
        while day >= year_length(packed) {
            day -= year_length(packed);
            year += 1;
            packed = self.dictionary[usize::from(self.years[year])];
        }
        let mut month = 0;
        while day >= 29 + i64::from((packed >> month) & 1) {
            day -= 29 + i64::from((packed >> month) & 1);
            month += 1;
        }
        let leap = packed >> 13;
        let number = month - i64::from(leap != 0 && month >= i64::from(leap));
        let year = i64::from(self.first_year) + year as i64;
        let mut result = fields("", year, month + 1, day + 1)?;
        result.month_number = Some(number as u8);
        result.month_name_index = Some(number as u8);
        result.leap_month = Some(leap != 0 && month == i64::from(leap));
        result.related_year = Some(result.year);
        result.year_name = Some((year - 4).rem_euclid(60) as u8);
        Ok(result)
    }
}
