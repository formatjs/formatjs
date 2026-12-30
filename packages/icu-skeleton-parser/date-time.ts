/**
 * https://unicode.org/reports/tr35/tr35-dates.html#Date_Field_Symbol_Table
 * Credit: https://github.com/caridy/intl-datetimeformat-pattern/blob/master/index.js
 * with some tweaks
 */
const DATE_TIME_REGEX =
  /(?:[Eec]{1,6}|G{1,5}|[Qq]{1,5}|(?:[yYur]+|U{1,5})|[ML]{1,5}|d{1,2}|D{1,3}|F{1}|[abB]{1,5}|[hkHKjJC]{1,2}|w{1,2}|W{1}|m{1,2}|s{1,2}|S+|A+|[zZOvVxX]{1,4})(?=([^']*'[^']*')*[^']*$)/g

/**
 * Parse Date time skeleton into Intl.DateTimeFormatOptions
 * Ref: https://unicode.org/reports/tr35/tr35-dates.html#Date_Field_Symbol_Table
 * @public
 * @param skeleton skeleton string
 */
export function parseDateTimeSkeleton(
  skeleton: string
): Intl.DateTimeFormatOptions {
  const result: Intl.DateTimeFormatOptions = {}
  skeleton.replace(DATE_TIME_REGEX, match => {
    const len = match.length
    switch (match[0]) {
      // Era
      case 'G':
        result.era = len === 4 ? 'long' : len === 5 ? 'narrow' : 'short'
        break
      // Year
      case 'y':
        result.year = len === 2 ? '2-digit' : 'numeric'
        break
      case 'Y':
      case 'u':
      case 'U':
      case 'r':
        throw new RangeError(
          '`Y/u/U/r` (year) patterns are not supported, use `y` instead'
        )
      // Quarter
      case 'q':
      case 'Q':
        throw new RangeError('`q/Q` (quarter) patterns are not supported')
      // Month
      case 'M':
      case 'L':
        result.month = ['numeric', '2-digit', 'short', 'long', 'narrow'][
          len - 1
        ] as 'numeric'
        break
      // Week
      case 'w':
      case 'W':
        throw new RangeError('`w/W` (week) patterns are not supported')
      case 'd':
        result.day = ['numeric', '2-digit'][len - 1] as 'numeric'
        break
      case 'D':
      case 'F':
      case 'g':
        throw new RangeError(
          '`D/F/g` (day) patterns are not supported, use `d` instead'
        )
      // Weekday
      case 'E':
        result.weekday = len === 4 ? 'long' : len === 5 ? 'narrow' : 'short'
        break
      case 'e':
        if (len < 3) {
          throw new RangeError('`e..ee` (weekday) patterns are not supported')
        }
        result.weekday = ['short', 'long', 'narrow', 'short'][
          len - 3
        ] as 'short'
        break
      case 'c':
        if (len < 3) {
          throw new RangeError('`c..cc` (weekday) patterns are not supported')
        }
        result.weekday = ['short', 'long', 'narrow', 'short'][
          len - 3
        ] as 'short'
        break

      // Period
      case 'a': // AM, PM
        result.hour12 = true
        break
      case 'b': // am, pm, noon, midnight
      case 'B': // flexible day periods
        result.dayPeriod = len === 4 ? 'long' : len === 5 ? 'narrow' : 'short'
        break
      // Hour
      case 'h':
        result.hourCycle = 'h12'
        result.hour = ['numeric', '2-digit'][len - 1] as 'numeric'
        break
      case 'H':
        result.hourCycle = 'h23'
        result.hour = ['numeric', '2-digit'][len - 1] as 'numeric'
        break
      case 'K':
        result.hourCycle = 'h11'
        result.hour = ['numeric', '2-digit'][len - 1] as 'numeric'
        break
      case 'k':
        result.hourCycle = 'h24'
        result.hour = ['numeric', '2-digit'][len - 1] as 'numeric'
        break
      case 'J':
        result.hourCycle = 'h23'
        result.hour = ['numeric', '2-digit'][len - 1] as 'numeric'
        break
      // The locale picks the hour cycle, so leave it for `Intl` to resolve.
      case 'j':
      case 'C':
        result.hour = ['numeric', '2-digit'][len - 1] as 'numeric'
        break
      // Minute
      case 'm':
        result.minute = ['numeric', '2-digit'][len - 1] as 'numeric'
        break
      // Second
      case 's':
        result.second = ['numeric', '2-digit'][len - 1] as 'numeric'
        break
      case 'S':
        if (len > 3) {
          throw new RangeError(
            '`S` (fractionalSecondDigits) patterns with length > 3 are not supported'
          )
        }
        result.fractionalSecondDigits = len as 1 | 2 | 3
        break
      case 'A':
        throw new RangeError(
          '`A` (second) patterns are not supported, use `s` instead'
        )
      // Zone
      case 'z': // 1..3, 4: specific non-location format
        result.timeZoneName = len < 4 ? 'short' : 'long'
        break
      case 'O': // 1, 4: localized GMT format
        if (len === 1) {
          result.timeZoneName = 'shortOffset'
        } else if (len === 4) {
          result.timeZoneName = 'longOffset'
        } else {
          throw new RangeError(
            '`O` (timeZone) patterns only support length 1 or 4'
          )
        }
        break
      case 'v': // 1, 4: generic non-location format
        if (len === 1) {
          result.timeZoneName = 'shortGeneric'
        } else if (len === 4) {
          result.timeZoneName = 'longGeneric'
        } else {
          throw new RangeError(
            '`v` (timeZone) patterns only support length 1 or 4'
          )
        }
        break
      case 'Z': // 1..3, 4, 5: The ISO8601 various formats
      case 'V': // 1, 2, 3, 4: time zone ID or city
      case 'X': // 1, 2, 3, 4: The ISO8601 various formats
      case 'x': // 1, 2, 3, 4: The ISO8601 various formats
        throw new RangeError(
          '`Z/V/X/x` (timeZone) patterns are not supported, use `z/O/v` instead'
        )
    }
    return ''
  })
  return result
}
