use crate::Error;

pub const TIME_CLIP_BOUND: i64 = 8_640_000_000_000_000;
const MILLIS_PER_DAY: i64 = 86_400_000;
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;
const NANOSECONDS_PER_DAY: i128 = 86_400 * NANOSECONDS_PER_SECOND;

// ECMA-262 §21.4.1.31 steps 1–3; Err represents the NaN result for callers.
// https://tc39.es/ecma262/#sec-timeclip
#[inline]
pub fn time_clip(value: f64) -> Result<i64, Error> {
    if !value.is_finite() || value.abs() > TIME_CLIP_BOUND as f64 {
        return Err(Error::InvalidDate);
    }
    Ok(value.trunc() as i64)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilDateTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub weekday: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub nanosecond: u32,
}
impl CivilDateTime {
    #[inline]
    fn from_days_and_time(days: i32, sec_of_day: u32, nanosecond: u32) -> Self {
        // ECMA-262 §§21.4.1.7 and 21.4.1.10–11 map the day to a Gregorian date.
        // https://tc39.es/ecma262/#sec-yearfromtime
        // https://tc39.es/ecma262/#sec-monthfromtime
        // https://tc39.es/ecma262/#sec-datefromtime
        let shifted = i64::from(days) + 719_468;
        let era = shifted.div_euclid(146_097) as i32;
        let day_of_era = shifted.rem_euclid(146_097) as u32;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let march_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * march_month + 2) / 5 + 1;
        let month = if march_month < 10 {
            march_month + 3
        } else {
            march_month - 9
        };
        let year = (year_of_era as i32) + era * 400 + i32::from(month <= 2);
        // ECMA-262 §§21.4.1.13–16, step 1, extract clock fields.
        let hour = (sec_of_day / 3_600) as u8;
        let rem = sec_of_day % 3_600;
        let minute = (rem / 60) as u8;
        let second = (rem % 60) as u8;
        Self {
            year,
            month: month as u8,
            day: day as u8,
            // ECMA-262 §21.4.1.12 step 1: the epoch starts on Thursday.
            // https://tc39.es/ecma262/#sec-weekday
            weekday: (i64::from(days) + 4).rem_euclid(7) as u8,
            hour,
            minute,
            second,
            // Keep the subsecond remainder in nanoseconds until rendering.
            // https://tc39.es/ecma262/#sec-millisecondfromtime
            nanosecond,
        }
    }

    #[inline]
    pub fn from_epoch_millis(millis: i64) -> Result<Self, Error> {
        let bound = TIME_CLIP_BOUND + 31 * MILLIS_PER_DAY;
        if !(-bound..=bound).contains(&millis) {
            return Err(Error::InvalidDate);
        }
        let days = millis.div_euclid(MILLIS_PER_DAY) as i32;
        let ms_of_day = millis.rem_euclid(MILLIS_PER_DAY) as u32;
        let sec_of_day = ms_of_day / 1_000;
        let nanosecond = (ms_of_day % 1_000) * 1_000_000;
        Ok(Self::from_days_and_time(days, sec_of_day, nanosecond))
    }

    pub fn from_epoch_nanoseconds(value: i128) -> Result<Self, Error> {
        // YearMonth reference dates may reach month edges beyond numeric TimeClip.
        let bound = i128::from(TIME_CLIP_BOUND) * 1_000_000 + 31 * NANOSECONDS_PER_DAY;
        if value < -bound || value > bound {
            return Err(Error::InvalidDate);
        }
        // ECMA-262 §§21.4.1.3–4, step 1, split the timestamp at local midnight.
        // https://tc39.es/ecma262/#sec-day
        // https://tc39.es/ecma262/#sec-timewithinday
        let days = value.div_euclid(NANOSECONDS_PER_DAY) as i32;
        let time = value.rem_euclid(NANOSECONDS_PER_DAY) as u64;
        let sec_of_day = (time / 1_000_000_000) as u32;
        let nanosecond = (time % 1_000_000_000) as u32;
        Ok(Self::from_days_and_time(days, sec_of_day, nanosecond))
    }

    #[inline]
    pub fn era_year(self) -> (&'static str, u32) {
        if self.year > 0 {
            ("AD", self.year as u32)
        } else {
            ("BC", (1 - self.year) as u32)
        }
    }
}
