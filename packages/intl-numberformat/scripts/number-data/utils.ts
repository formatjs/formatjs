import {
  type CompactPatternMap,
  type DecimalFormatNum,
  type LDMLPluralRuleMap,
  type RawCurrencyData,
} from '#packages/ecma402-abstract/types/number.js'
import {type LDMLPluralRule} from '#packages/ecma402-abstract/types/plural-rules.js'
import {isEqual} from 'lodash-es'
export function collapseSingleValuePluralRule<T>(
  rules: LDMLPluralRuleMap<T>
): LDMLPluralRuleMap<T> {
  const keys = Object.keys(rules) as Array<LDMLPluralRule>
  return keys.reduce(
    (all: LDMLPluralRuleMap<T>, k) => {
      if (k !== 'other' && rules[k] && !isEqual(rules[k], rules.other)) {
        all[k] = rules[k]
      }
      return all
    },
    {other: rules.other}
  )
}

// Keep CLDR's pattern for exactly 1 unless every category has the same pattern.
// https://unicode.org/reports/tr35/tr35-numbers.html#Explicit_0_1_rules
export function collapseCompactPatterns(
  rules: LDMLPluralRuleMap<string>,
  exactlyOne: string | undefined
): CompactPatternMap {
  const result: CompactPatternMap = collapseSingleValuePluralRule(rules)
  if (
    exactlyOne !== undefined &&
    Object.values(result).some(pattern => pattern !== exactlyOne)
  )
    result['1'] = exactlyOne
  return result
}

// Most locales use the same currency-name pattern for every plural category, so
// the plural map is emitted only where the patterns differ.
export function currencyUnitPatterns(
  rules: LDMLPluralRuleMap<string>
): Pick<RawCurrencyData, 'unitPattern' | 'unitPatterns'> {
  const unitPatterns = collapseSingleValuePluralRule(rules)
  return Object.keys(unitPatterns).length > 1
    ? {unitPattern: rules.other, unitPatterns}
    : {unitPattern: rules.other}
}

// CLDR's compact thresholds, 10^3 to 10^19. Every locale has the first 12. Only
// Japanese has the others, for 京 (10^16).
export const COMPACT_THRESHOLDS: Array<DecimalFormatNum> = Array.from(
  {length: 17},
  (_, i) => String(10 ** (i + 3)) as DecimalFormatNum
)

export const PLURAL_RULES: Array<LDMLPluralRule> = [
  'other',
  'zero',
  'one',
  'two',
  'few',
  'many',
]
