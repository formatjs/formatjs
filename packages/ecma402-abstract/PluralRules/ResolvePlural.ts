import type {IntlMathematicalValue} from '#packages/ecma402-abstract/ToIntlMathematicalValue.js'
import {numberFrom} from '#packages/ecma262-abstract/intrinsics.js'
import {Type} from '#packages/ecma262-abstract/Type.js'
import {FormatNumericToString} from '#packages/ecma402-abstract/NumberFormat/FormatNumericToString.js'
import {
  decimalMagnitude,
  getPowerOf10,
} from '#packages/ecma402-abstract/NumberFormat/decimal-cache.js'
import {
  type LDMLPluralRule,
  type PluralRulesData,
  type PluralRulesInternal,
} from '#packages/ecma402-abstract/types/plural-rules.js'
import {invariant, repeat} from '#packages/ecma402-abstract/utils.js'
import type Decimal from '@formatjs/bigdecimal'

const objectKeys = Object.keys
const apply = Reflect.apply
const {indexOf, slice} = String.prototype

function lookupCompactExponent(
  patterns: Record<number, number>,
  magnitude: number
): number {
  let exponent = 0
  let selectedMagnitude = -1
  // The compact table contains private data fields for non-negative magnitudes.
  const keys = objectKeys(patterns)
  for (let i = 0; i < keys.length; i++) {
    const threshold = numberFrom(keys[i])
    if (threshold <= magnitude && threshold > selectedMagnitude) {
      selectedMagnitude = threshold
      exponent = patterns[threshold]
    }
  }
  return exponent
}

// LDML TR35 §5.1.1 (Compact Decimal Notation): plural operands i/v/w/f/t are
// computed from the rounded scaled value after shifting its decimal point left
// by the compact exponent (e.g. "1.2" with c=3 -> "1200", "1.2345" -> "1234.5").
// https://unicode.org/reports/tr35/tr35-numbers.html#Operands
function shiftDecimalLeft(decimal: string, exponent: number): string {
  if (exponent === 0) return decimal
  const dot = apply(indexOf, decimal, ['.'])
  if (dot === -1) {
    return decimal + repeat('0', exponent)
  }
  const integer = apply(slice, decimal, [0, dot])
  const fraction = apply(slice, decimal, [dot + 1])
  if (fraction.length > exponent) {
    return (
      integer +
      apply(slice, fraction, [0, exponent]) +
      '.' +
      apply(slice, fraction, [exponent])
    )
  }
  if (fraction.length === exponent) {
    return integer + fraction
  }
  return integer + fraction + repeat('0', exponent - fraction.length)
}

/**
 * Result of ResolvePluralInternal containing the formatted string, compact
 * exponent, and plural category.
 * This corresponds to a Record with [[FormattedString]] and [[PluralCategory]] fields
 * as described in the ECMA-402 spec for ResolvePluralRange.
 */
export interface ResolvePluralResult {
  /** The formatted representation of the scaled number */
  formattedString: string
  /** The compact decimal exponent (0 when not compact-scaled) */
  exponent: number
  /** The LDML plural category (zero, one, two, few, many, or other) */
  pluralCategory: LDMLPluralRule
}

/**
 * ResolvePluralInternal ( pluralRules, n )
 *
 * Internal version of ResolvePlural that returns the formatted string, compact
 * exponent, and plural category. This is needed for selectRange, which must
 * compare formatted values (including compact scale) to determine if the start
 * and end values are identical.
 *
 * @param pl - An initialized PluralRules object
 * @param n - Mathematical value to resolve
 * @returns Record containing the formatted string, compact exponent, and plural category
 */
export function ResolvePluralInternal(
  pl: Intl.PluralRules,
  n: Decimal | IntlMathematicalValue,
  {
    getInternalSlots,
    PluralRuleSelect,
  }: {
    getInternalSlots(pl: Intl.PluralRules): PluralRulesInternal
    PluralRuleSelect: (
      localeData: PluralRulesData | undefined,
      type: 'cardinal' | 'ordinal',
      decimalString: string,
      exponent: number
    ) => LDMLPluralRule
  }
): ResolvePluralResult {
  const record = 'value' in n ? n : undefined
  n = 'value' in n ? n.value : n
  const internalSlots = getInternalSlots(pl)
  invariant(Type(internalSlots) === 'Object', 'pl has to be an object')
  invariant(
    'initializedPluralRules' in internalSlots,
    'pluralrules must be initialized'
  )

  // ECMA-402 §17.5.2 steps 1–3 distinguish NaN and the signs of infinity.
  // https://tc39.es/ecma402/#sec-resolveplural
  if (!n.isFinite()) {
    return {
      formattedString: n.isNaN()
        ? 'NaN'
        : n.isNegative()
          ? '-Infinity'
          : 'Infinity',
      exponent: 0,
      pluralCategory: 'other',
    }
  }

  const {localeData, type, notation} = internalSlots
  const digitCount = record?.stringDigitCount || 0
  const fractionDigitCount = record?.stringFractionDigitCount || 0
  const patterns =
    notation === 'compact'
      ? internalSlots.compactExponents?.[
          internalSlots.compactDisplay || 'short'
        ]
      : undefined

  // ECMA-402 §17.5.2 / §16.5.12: scale by 10^-exp, round the scaled value,
  // and re-check the compact exponent if rounding carried to a higher magnitude.
  // https://tc39.es/ecma402/#sec-resolveplural
  // https://tc39.es/ecma402/#sec-computeexponent
  let exponent = 0
  let res: ReturnType<typeof FormatNumericToString>
  if (patterns && !n.isZero()) {
    const magnitude = decimalMagnitude(n.isNegative() ? n.negated() : n)
    exponent = lookupCompactExponent(patterns, magnitude)
    res = FormatNumericToString(
      internalSlots,
      exponent === 0 ? n : n.times(getPowerOf10(-exponent)),
      digitCount,
      fractionDigitCount
    )
    if (!res.roundedNumber.isZero()) {
      const roundedAbs = res.roundedNumber.isNegative()
        ? res.roundedNumber.negated()
        : res.roundedNumber
      const newMagnitude = decimalMagnitude(roundedAbs)
      if (newMagnitude !== magnitude - exponent) {
        const nextExponent = lookupCompactExponent(
          patterns,
          newMagnitude + exponent
        )
        if (nextExponent !== exponent) {
          exponent = nextExponent
          res = FormatNumericToString(
            internalSlots,
            exponent === 0 ? n : n.times(getPowerOf10(-exponent)),
            digitCount,
            fractionDigitCount
          )
        }
      }
    }
  } else {
    res = FormatNumericToString(
      internalSlots,
      n,
      digitCount,
      fractionDigitCount
    )
  }

  const s = res.formattedString
  const operandString = shiftDecimalLeft(s, exponent)

  // ECMA-402 Spec: Select the appropriate plural category using the locale's plural rules
  const pluralCategory = PluralRuleSelect(
    localeData,
    type,
    operandString,
    exponent
  )

  return {formattedString: s, exponent, pluralCategory}
}

/**
 * https://tc39.es/ecma402/#sec-resolveplural
 * @param pl
 * @param n
 * @param PluralRuleSelect Has to pass in bc it's implementation-specific
 */
export function ResolvePlural(
  pl: Intl.PluralRules,
  n: Decimal | IntlMathematicalValue,
  {
    getInternalSlots,
    PluralRuleSelect,
  }: {
    getInternalSlots(pl: Intl.PluralRules): PluralRulesInternal
    PluralRuleSelect: (
      localeData: PluralRulesData | undefined,
      type: 'cardinal' | 'ordinal',
      decimalString: string,
      exponent: number
    ) => LDMLPluralRule
  }
): LDMLPluralRule {
  return ResolvePluralInternal(pl, n, {getInternalSlots, PluralRuleSelect})
    .pluralCategory
}
