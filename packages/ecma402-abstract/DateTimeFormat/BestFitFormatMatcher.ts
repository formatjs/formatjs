import {
  arrayIndexOf,
  mathMin,
  mathMax,
} from '#packages/ecma262-abstract/intrinsics.js'
import {
  type DateTimeFormatLocaleInternalData,
  type Formats,
  type TABLE_6,
} from '#packages/ecma402-abstract/types/date-time.js'
import {invariant} from '#packages/ecma402-abstract/utils.js'
import {
  availableFormatHourCycle,
  getDateTimePatternFields,
} from '#packages/ecma402-abstract/DateTimeFormat/skeleton.js'
import {
  DATE_TIME_PROPS,
  additionPenalty,
  differentNumericTypePenalty,
  longLessPenalty,
  longMorePenalty,
  removalPenalty,
  shortLessPenalty,
  shortMorePenalty,
} from '#packages/ecma402-abstract/DateTimeFormat/utils.js'

function isNumericType(
  t: 'numeric' | '2-digit' | 'narrow' | 'short' | 'long'
): boolean {
  return t === 'numeric' || t === '2-digit'
}

const formatListIsArray = Array.isArray
const formatRecordKeys = Object.keys

/**
 * Credit: https://github.com/andyearnshaw/Intl.js/blob/0958dc1ad8153f1056653ea22b8208f0df289a4e/src/12.datetimeformat.js#L611
 * with some modifications
 * @param options
 * @param format
 */
export function bestFitFormatMatcherScore(
  options: Intl.DateTimeFormatOptions,
  format: Formats
): number {
  let score = 0
  // ECMA-402 §11.5.3 matches requested components (no numbered steps).
  // An hour-cycle preference must not add an unrequested hour field.
  // https://tc39.es/ecma402/#sec-bestfitformatmatcher
  if (options.hour !== undefined) {
    if (options.hour12 && !format.hour12) {
      score -= removalPenalty
    } else if (!options.hour12 && format.hour12) {
      score -= additionPenalty
    }
    // A day period only qualifies an hour, so a pattern that shows the period
    // alone must not beat one that shows the requested hour.
    if (format.hour === undefined && format.dayPeriod !== undefined) {
      score -= removalPenalty
    }
  }
  for (let propIndex = 0; propIndex < DATE_TIME_PROPS.length; propIndex++) {
    const prop = DATE_TIME_PROPS[propIndex]
    const optionsProp = options[prop as TABLE_6]
    // LDML matching skeletons allow adding precision to a seconds pattern.
    // https://unicode.org/reports/tr35/tr35-dates.html#Matching_Skeletons
    const formatProp =
      prop === 'fractionalSecondDigits' && format.second !== undefined
        ? (format.fractionalSecondDigits ?? optionsProp)
        : format[prop as TABLE_6]
    if (optionsProp === undefined && formatProp !== undefined) {
      score -= additionPenalty
    } else if (optionsProp !== undefined && formatProp === undefined) {
      score -= removalPenalty
    } else if (optionsProp !== formatProp) {
      if (prop === 'timeZoneName') {
        const requestedLong =
          optionsProp === 'long' ||
          optionsProp === 'longOffset' ||
          optionsProp === 'longGeneric'
        const formatLong =
          formatProp === 'long' ||
          formatProp === 'longOffset' ||
          formatProp === 'longGeneric'
        const sameFamily =
          ((optionsProp === 'short' || optionsProp === 'long') &&
            (formatProp === 'short' || formatProp === 'long')) ||
          ((optionsProp === 'shortOffset' || optionsProp === 'longOffset') &&
            (formatProp === 'shortOffset' || formatProp === 'longOffset')) ||
          ((optionsProp === 'shortGeneric' || optionsProp === 'longGeneric') &&
            (formatProp === 'shortGeneric' || formatProp === 'longGeneric'))
        if (sameFamily) {
          score -= formatLong ? shortMorePenalty : shortLessPenalty
        } else if (requestedLong === formatLong) {
          score -= longMorePenalty + longLessPenalty
        } else {
          score -= differentNumericTypePenalty
        }
      } else if (
        // extra penalty for numeric vs non-numeric
        isNumericType(optionsProp as 'numeric') !==
        isNumericType(formatProp as 'short')
      ) {
        score -= differentNumericTypePenalty
      } else {
        const values = ['2-digit', 'numeric', 'narrow', 'short', 'long']
        const optionsPropIndex = arrayIndexOf(values, optionsProp as string)
        const formatPropIndex = arrayIndexOf(values, formatProp as string)
        const delta = mathMax(
          -2,
          mathMin(formatPropIndex - optionsPropIndex, 2)
        )
        if (delta === 2) {
          score -= longMorePenalty
        } else if (delta === 1) {
          score -= shortMorePenalty
        } else if (delta === -1) {
          score -= shortLessPenalty
        } else if (delta === -2) {
          score -= longLessPenalty
        }
      }
    }
  }
  return score
}

function hasClockFields(options: Intl.DateTimeFormatOptions): boolean {
  return (
    options.hour !== undefined ||
    options.minute !== undefined ||
    options.second !== undefined ||
    options.dayPeriod !== undefined ||
    options.fractionalSecondDigits !== undefined
  )
}

export function dateTimeConnectorStyle(
  month: Intl.DateTimeFormatOptions['month'],
  weekday: Intl.DateTimeFormatOptions['weekday']
): 'full' | 'long' | 'medium' | 'short' {
  if (month === 'long') return weekday ? 'full' : 'long'
  if (month === 'short') return 'medium'
  return 'short'
}

// Symmetric per-candidate tie-break rank for equal bestFit scores.
// Computing the rank from (options, candidate) alone makes tie-breaking
// transitive and independent of candidate iteration order.
function bestFitTieBreakRank(
  options: Intl.DateTimeFormatOptions,
  format: Formats,
  patternFields: Partial<Formats>,
  connectors?: DateTimeFormatLocaleInternalData['dateTimeFormat']
): number {
  let rank = 0
  // When clock fields are requested, the month width also selects the
  // locale's date-time connector (e.g. "at" in en-GB, "par" in hi-Latn).
  // Prefer candidates whose connector matches the requested width; locales
  // with uniform connectors (e.g. ja, ko) tie here and fall through to
  // weekday matching.
  if (hasClockFields(options)) {
    const connectorMatches = connectors
      ? connectors[dateTimeConnectorStyle(format.month, format.weekday)] ===
        connectors[dateTimeConnectorStyle(options.month, options.weekday)]
      : options.month !== undefined && format.month === options.month
    if (connectorMatches) {
      rank |= 8
    }
  }
  // adjustFieldTypes will not widen a numeric pattern month (such as pt-PT's
  // `yMMMEEEEd => EEEE, d/MM/y`) to a text month. Prefer candidates whose
  // pattern month can satisfy a requested text month before weekday matching.
  if (
    options.weekday !== undefined &&
    options.month !== undefined &&
    !isNumericType(options.month as 'short') &&
    patternFields.month !== undefined &&
    !isNumericType(patternFields.month)
  ) {
    rank |= 4
  }
  // Prefer an exact weekday width so long-weekday patterns keep their
  // literals instead of inheriting abbreviated-weekday literals such as
  // Japanese `y年M月d日(E)`.
  // https://unicode.org/reports/tr35/tr35-dates.html#Matching_Skeletons
  if (options.weekday !== undefined && format.weekday === options.weekday) {
    rank |= 2
  }
  if (options.month !== undefined && format.month === options.month) {
    rank |= 1
  }
  return rank
}

/**
 * https://tc39.es/ecma402/#sec-bestfitformatmatcher
 * @param options
 * @param formats
 * @param supplementalFormat
 * @param connectors
 */
export function BestFitFormatMatcher(
  options: Intl.DateTimeFormatOptions,
  formats: Formats[],
  supplementalFormat?: Formats,
  connectors?: DateTimeFormatLocaleInternalData['dateTimeFormat']
): Formats {
  // ECMA-402 §11.5.3: preserve the implementation-defined matching score/adjustment.
  // https://tc39.es/ecma402/#sec-bestfitformatmatcher
  let bestScore = -Infinity
  let bestRank = -1
  let bestFormat = formats[0]
  invariant(formatListIsArray(formats), 'formats should be a list of things')
  const hour12 = availableFormatHourCycle(options, formats)
  const count = formats.length + (supplementalFormat ? 1 : 0)
  for (let formatIndex = 0; formatIndex < count; formatIndex++) {
    const format =
      formatIndex < formats.length ? formats[formatIndex] : supplementalFormat!
    let patternFields: Partial<Formats> | undefined
    if (hour12 !== undefined) {
      patternFields = getDateTimePatternFields(format)
      if (
        patternFields.hour !== undefined &&
        (patternFields.hour12 === true) !== hour12
      ) {
        continue
      }
    }
    const score = bestFitFormatMatcherScore(options, format)
    if (score < bestScore) {
      continue
    }
    const rank = bestFitTieBreakRank(
      options,
      format,
      patternFields ?? getDateTimePatternFields(format),
      connectors
    )
    if (score > bestScore || rank > bestRank) {
      bestScore = score
      bestRank = rank
      bestFormat = format
    }
  }

  // The date and time zone format already carries matched field widths. Its
  // components are pattern widths, so adjusting them again would drop the
  // locale's padding, such as the `dd/MM/y` that CLDR stores for `yMd`.
  // https://unicode.org/reports/tr35/tr35-dates.html#Matching_Skeletons
  if (supplementalFormat !== undefined && bestFormat === supplementalFormat)
    return bestFormat

  const skeletonFormat = {...bestFormat}
  // ECMA-402 §11.5.3 returns an internal Record (no numbered steps).
  // Reuse registered pattern fields so matching preserves RegExp statics.
  // https://tc39.es/ecma402/#sec-bestfitformatmatcher
  const patternFormat = {
    __proto__: null,
    rawPattern: bestFormat.rawPattern,
    ...getDateTimePatternFields(bestFormat),
  } as Partial<Formats>

  // Kinda following https://github.com/unicode-org/icu/blob/dd50e38f459d84e9bf1b0c618be8483d318458ad/icu4j/main/classes/core/src/com/ibm/icu/text/DateTimePatternGenerator.java
  // Method adjustFieldTypes
  const props = formatRecordKeys(skeletonFormat)
  for (let propIndex = 0; propIndex < props.length; propIndex++) {
    const prop = props[propIndex]
    const skeletonValue = skeletonFormat[prop as TABLE_6]
    const patternValue = patternFormat[prop as TABLE_6]
    const requestedValue = options[prop as TABLE_6]
    // Don't mess with minute/second or we can get in the situation of
    // 7:0:0 which is weird
    if (prop === 'minute' || prop === 'second') {
      continue
    }
    // Nothing to do here
    if (!requestedValue) {
      continue
    }
    // Some calendars use month names even for numeric skeletons. Changing
    // numeric to 2-digit must preserve that locale-specific representation.
    if (
      prop === 'month' &&
      isNumericType(skeletonValue as 'numeric') &&
      isNumericType(requestedValue as 'numeric') &&
      !isNumericType(patternValue as 'short')
    ) {
      continue
    }
    // https://unicode.org/reports/tr35/tr35-dates.html#Matching_Skeletons
    // Looks like we should not convert numeric to alphabetic but the other way
    // around is ok
    if (
      isNumericType(patternValue as 'numeric') &&
      !isNumericType(requestedValue as 'short')
    ) {
      continue
    }

    if (skeletonValue === requestedValue) {
      continue
    }
    patternFormat[prop as TABLE_6] = requestedValue as any
  }
  // Copy those over
  patternFormat.pattern = skeletonFormat.pattern
  patternFormat.pattern12 = skeletonFormat.pattern12
  patternFormat.skeleton = skeletonFormat.skeleton
  patternFormat.rangePatterns = skeletonFormat.rangePatterns
  patternFormat.rangePatterns12 = skeletonFormat.rangePatterns12
  return patternFormat as Formats
}
