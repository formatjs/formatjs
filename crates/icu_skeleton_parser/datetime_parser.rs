use once_cell::sync::Lazy;

use crate::DateTimeFormatDay;
use crate::DateTimeFormatDayPeriod;
use crate::DateTimeFormatEra;
use crate::DateTimeFormatHour;
use crate::DateTimeFormatHourCycle;
use crate::DateTimeFormatMinute;
use crate::DateTimeFormatMonth;
use crate::DateTimeFormatOptions;
use crate::DateTimeFormatSecond;
use crate::DateTimeFormatTimeZoneName;
use crate::DateTimeFormatWeekday;
use crate::DateTimeFormatYear;

/// Regex pattern for matching date-time skeleton tokens
/// Based on Unicode TR35 Date Field Symbol Table
/// https://unicode.org/reports/tr35/tr35-dates.html#Date_Field_Symbol_Table
///
/// Quoted literal segments are stripped before matching so literal text like `'at'`
/// is never interpreted as pattern symbols.
///
/// We also include unsupported patterns (j, J, C, A) to explicitly error on them.
static DATE_TIME_REGEX: Lazy<regex::Regex> = Lazy::new(|| {
    regex::Regex::new(
        r"[Eec]{1,6}|G{1,5}|[Qq]{1,5}|[yYur]+|U{1,5}|[ML]{1,5}|d{1,2}|D{1,3}|F{1}|[abB]{1,5}|[hkHKjJC]{1,2}|w{1,2}|W{1}|m{1,2}|s{1,2}|S+|A+|[zZOvVxX]{1,4}"
    ).unwrap()
});

fn strip_quoted_literals(skeleton: &str) -> String {
    let mut out = String::with_capacity(skeleton.len());
    let mut in_quote = false;
    for ch in skeleton.chars() {
        if ch == '\'' {
            in_quote = !in_quote;
            // Insert a space so tokens separated by quoted text cannot merge.
            out.push(' ');
        } else if !in_quote {
            out.push(ch);
        }
    }
    out
}

/// Parse a date-time skeleton string into DateTimeFormatOptions
///
/// Converts ICU date-time skeleton patterns to ECMA-402 DateTimeFormat options.
/// Reference: https://unicode.org/reports/tr35/tr35-dates.html#Date_Field_Symbol_Table
///
/// # Arguments
/// * `skeleton` - The ICU date-time skeleton string to parse
///
/// # Returns
/// `Ok(DateTimeFormatOptions)` with the parsed settings,
/// or `Err(String)` if the skeleton contains unsupported patterns
///
/// # Supported Patterns
/// - `G` - Era (1-3: short, 4: long, 5: narrow)
/// - `y` - Year (1+: numeric, 2: 2-digit)
/// - `M`/`L` - Month (1: numeric, 2: 2-digit, 3: short, 4: long, 5: narrow)
/// - `d` - Day (1: numeric, 2: 2-digit)
/// - `E` - Weekday (1-3: short, 4: long, 5: narrow, 6: short)
/// - `e`/`c` - Weekday (3: short, 4: long, 5: narrow, 6: short)
/// - `a` - Period (sets hour12 to true)
/// - `b`/`B` - Day period (1-3: short, 4: long, 5: narrow)
/// - `h` - Hour 1-12 (hourCycle: h12)
/// - `H` - Hour 0-23 (hourCycle: h23)
/// - `K` - Hour 0-11 (hourCycle: h11)
/// - `k` - Hour 1-24 (hourCycle: h24)
/// - `J` - Hour 0-23 (hourCycle: h23)
/// - `j`/`C` - Hour in the locale's preferred cycle (hourCycle left unset)
/// - `m` - Minute (1: numeric, 2: 2-digit)
/// - `s` - Second (1: numeric, 2: 2-digit)
/// - `S` - Fractional second digits (1-3)
/// - `z` - Time zone name (1-3: short, 4: long)
/// - `O` - Localized GMT offset (1: shortOffset, 4: longOffset)
/// - `v` - Generic non-location time zone (1: shortGeneric, 4: longGeneric)
///
/// # Unsupported Patterns (will return error)
/// - `Y`, `u`, `U`, `r` - Alternative year patterns
/// - `q`, `Q` - Quarter patterns
/// - `w`, `W` - Week patterns
/// - `D`, `F`, `g` - Alternative day patterns
/// - `A` - Millisecond in day pattern
/// - `Z`, `V`, `X`, `x` - Alternative timezone patterns
///
/// # Examples
/// ```
/// use icu_skeleton_parser::parse_date_time_skeleton;
///
/// // Parse a simple date skeleton
/// let opts = parse_date_time_skeleton("yMMMd").unwrap();
/// assert!(opts.year().is_some());
/// assert!(opts.month().is_some());
/// assert!(opts.day().is_some());
///
/// // Parse a time skeleton
/// let opts = parse_date_time_skeleton("Hms").unwrap();
/// assert!(opts.hour().is_some());
/// assert!(opts.minute().is_some());
/// assert!(opts.second().is_some());
/// ```
pub fn parse_date_time_skeleton(skeleton: &str) -> Result<DateTimeFormatOptions, String> {
    let mut result = DateTimeFormatOptions::default();
    let unquoted = strip_quoted_literals(skeleton);

    for capture in DATE_TIME_REGEX.captures_iter(&unquoted) {
        if let Some(matched) = capture.get(0) {
            let match_str = matched.as_str();
            let len = match_str.len();
            let first_char = match_str.chars().next().unwrap();

            match first_char {
                // Era
                'G' => {
                    result.era = Some(match len {
                        4 => DateTimeFormatEra::Long,
                        5 => DateTimeFormatEra::Narrow,
                        _ => DateTimeFormatEra::Short,
                    });
                }
                // Year
                'y' => {
                    result.year = Some(if len == 2 {
                        DateTimeFormatYear::TwoDigit
                    } else {
                        DateTimeFormatYear::Numeric
                    });
                }
                'Y' | 'u' | 'U' | 'r' => {
                    return Err(
                        "`Y/u/U/r` (year) patterns are not supported, use `y` instead".to_string(),
                    );
                }
                // Quarter
                'q' | 'Q' => {
                    return Err("`q/Q` (quarter) patterns are not supported".to_string());
                }
                // Month
                'M' | 'L' => {
                    result.month = Some(match len {
                        1 => DateTimeFormatMonth::Numeric,
                        2 => DateTimeFormatMonth::TwoDigit,
                        3 => DateTimeFormatMonth::Short,
                        4 => DateTimeFormatMonth::Long,
                        _ => DateTimeFormatMonth::Narrow, // 5+
                    });
                }
                // Week
                'w' | 'W' => {
                    return Err("`w/W` (week) patterns are not supported".to_string());
                }
                // Day
                'd' => {
                    result.day = Some(if len == 1 {
                        DateTimeFormatDay::Numeric
                    } else {
                        DateTimeFormatDay::TwoDigit
                    });
                }
                'D' | 'F' | 'g' => {
                    return Err(
                        "`D/F/g` (day) patterns are not supported, use `d` instead".to_string()
                    );
                }
                // Weekday
                'E' => {
                    result.weekday = Some(match len {
                        4 => DateTimeFormatWeekday::Long,
                        5 => DateTimeFormatWeekday::Narrow,
                        _ => DateTimeFormatWeekday::Short,
                    });
                }
                'e' => {
                    if len < 3 {
                        return Err("`e..ee` (weekday) patterns are not supported".to_string());
                    }
                    result.weekday = Some(match len {
                        4 => DateTimeFormatWeekday::Long,
                        5 => DateTimeFormatWeekday::Narrow,
                        _ => DateTimeFormatWeekday::Short,
                    });
                }
                'c' => {
                    if len < 3 {
                        return Err("`c..cc` (weekday) patterns are not supported".to_string());
                    }
                    result.weekday = Some(match len {
                        4 => DateTimeFormatWeekday::Long,
                        5 => DateTimeFormatWeekday::Narrow,
                        _ => DateTimeFormatWeekday::Short,
                    });
                }
                // Period
                'a' => {
                    // AM, PM
                    result.hour12 = Some(true);
                }
                'b' | 'B' => {
                    result.day_period = Some(match len {
                        4 => DateTimeFormatDayPeriod::Long,
                        5 => DateTimeFormatDayPeriod::Narrow,
                        _ => DateTimeFormatDayPeriod::Short,
                    });
                }
                // Hour
                'h' => {
                    result.hour_cycle = Some(DateTimeFormatHourCycle::H12);
                    result.hour = Some(if len == 1 {
                        DateTimeFormatHour::Numeric
                    } else {
                        DateTimeFormatHour::TwoDigit
                    });
                }
                'H' => {
                    result.hour_cycle = Some(DateTimeFormatHourCycle::H23);
                    result.hour = Some(if len == 1 {
                        DateTimeFormatHour::Numeric
                    } else {
                        DateTimeFormatHour::TwoDigit
                    });
                }
                'K' => {
                    result.hour_cycle = Some(DateTimeFormatHourCycle::H11);
                    result.hour = Some(if len == 1 {
                        DateTimeFormatHour::Numeric
                    } else {
                        DateTimeFormatHour::TwoDigit
                    });
                }
                'k' => {
                    result.hour_cycle = Some(DateTimeFormatHourCycle::H24);
                    result.hour = Some(if len == 1 {
                        DateTimeFormatHour::Numeric
                    } else {
                        DateTimeFormatHour::TwoDigit
                    });
                }
                'J' => {
                    result.hour_cycle = Some(DateTimeFormatHourCycle::H23);
                    result.hour = Some(if len == 1 {
                        DateTimeFormatHour::Numeric
                    } else {
                        DateTimeFormatHour::TwoDigit
                    });
                }
                // The locale picks the hour cycle, so leave it unset.
                'j' | 'C' => {
                    result.hour = Some(if len == 1 {
                        DateTimeFormatHour::Numeric
                    } else {
                        DateTimeFormatHour::TwoDigit
                    });
                }
                // Minute
                'm' => {
                    result.minute = Some(if len == 1 {
                        DateTimeFormatMinute::Numeric
                    } else {
                        DateTimeFormatMinute::TwoDigit
                    });
                }
                // Second
                's' => {
                    result.second = Some(if len == 1 {
                        DateTimeFormatSecond::Numeric
                    } else {
                        DateTimeFormatSecond::TwoDigit
                    });
                }
                'S' => {
                    if len > 3 {
                        return Err(
                            "`S` (fractionalSecondDigits) patterns with length > 3 are not supported"
                                .to_string(),
                        );
                    }
                    result.fractional_second_digits = Some(len as u8);
                }
                'A' => {
                    return Err(
                        "`A` (second) patterns are not supported, use `s` instead".to_string()
                    );
                }
                // Zone
                'z' => {
                    result.time_zone_name = Some(if len < 4 {
                        DateTimeFormatTimeZoneName::Short
                    } else {
                        DateTimeFormatTimeZoneName::Long
                    });
                }
                'O' => {
                    result.time_zone_name = Some(match len {
                        1 => DateTimeFormatTimeZoneName::ShortOffset,
                        4 => DateTimeFormatTimeZoneName::LongOffset,
                        _ => {
                            return Err(
                                "`O` (timeZone) patterns only support length 1 or 4".to_string()
                            );
                        }
                    });
                }
                'v' => {
                    result.time_zone_name = Some(match len {
                        1 => DateTimeFormatTimeZoneName::ShortGeneric,
                        4 => DateTimeFormatTimeZoneName::LongGeneric,
                        _ => {
                            return Err(
                                "`v` (timeZone) patterns only support length 1 or 4".to_string()
                            );
                        }
                    });
                }
                'Z' | 'V' | 'X' | 'x' => {
                    return Err(
                        "`Z/V/X/x` (timeZone) patterns are not supported, use `z/O/v` instead"
                            .to_string(),
                    );
                }
                _ => {
                    // Ignore unrecognized patterns
                }
            }
        }
    }

    Ok(result)
}
