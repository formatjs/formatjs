import type {IntlMathematicalValue} from '#packages/ecma402-abstract/ToIntlMathematicalValue.js'
import {numberFrom} from '#packages/ecma262-abstract/intrinsics.js'
import {Type} from '#packages/ecma262-abstract/Type.js'
import {
  decimalMagnitude,
  getPowerOf10,
} from '#packages/ecma402-abstract/NumberFormat/decimal-cache.js'
import {FormatNumericToString} from '#packages/ecma402-abstract/NumberFormat/FormatNumericToString.js'
import {
  type LDMLPluralRule,
  type PluralRulesData,
  type PluralRulesInternal,
} from '#packages/ecma402-abstract/types/plural-rules.js'
import {invariant, repeat} from '#packages/ecma402-abstract/utils.js'
import type Decimal from '@formatjs/bigdecimal'

const objectKeys = Object.keys
const {indexOf, slice} = String.prototype
const apply = Reflect.apply

function compactExponent(patterns: Record<number, number>, magnitude: number) {
  const keys = objectKeys(patterns)
  // Integer keys are ordered by magnitude. Use only the table's own entries.
  for (let i = keys.length - 1; i >= 0; i--) {
    const threshold = numberFrom(keys[i])
    if (threshold <= magnitude) return patterns[threshold]
  }
  return 0
}

// Shift the decimal point without losing visible fraction zeros or BigInt digits.
function expandCompact(value: string, exponent: number): string {
  const dot = apply(indexOf, value, ['.'])
  const integer = dot < 0 ? value : apply(slice, value, [0, dot])
  const fraction = dot < 0 ? '' : apply(slice, value, [dot + 1])
  if (fraction.length <= exponent)
    return integer + fraction + repeat('0', exponent - fraction.length)
  return (
    integer +
    apply(slice, fraction, [0, exponent]) +
    '.' +
    apply(slice, fraction, [exponent])
  )
}

/**
 * Result of ResolvePluralInternal containing both the formatted string and plural category.
 * This corresponds to a Record with [[FormattedString]] and [[PluralCategory]] fields
 * as described in the ECMA-402 spec for ResolvePluralRange.
 */
export interface ResolvePluralResult {
  /** The formatted representation of the number */
  formattedString: string
  /** The LDML plural category (zero, one, two, few, many, or other) */
  pluralCategory: LDMLPluralRule
}

/**
 * ResolvePluralInternal ( pluralRules, n )
 *
 * Internal version of ResolvePlural that returns both the formatted string and plural category.
 * This is needed for selectRange, which must compare formatted strings to determine if the
 * start and end values are identical.
 *
 * The formatted string is obtained by applying the number formatting options (digit options)
 * from the PluralRules object to the input number. This ensures that formatting-sensitive
 * plural rules work correctly (e.g., rules that depend on visible fraction digits).
 *
 * @param pl - An initialized PluralRules object
 * @param n - Mathematical value to resolve
 * @returns Record containing the formatted string and plural category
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
      pluralCategory: 'other',
    }
  }

  const {localeData, type, notation} = internalSlots

  const patterns =
    notation === 'compact' &&
    internalSlots.compactExponents?.[internalSlots.compactDisplay || 'short']
  const magnitude = patterns ? decimalMagnitude(n.abs()) : 0
  let exponent = patterns ? compactExponent(patterns, magnitude) : 0
  const format = (scale: number) =>
    FormatNumericToString(
      internalSlots,
      scale ? n.times(getPowerOf10(-scale)) : n,
      record?.stringDigitCount || 0,
      record?.stringFractionDigitCount || 0
    )
  let result = format(exponent)
  // As in ComputeExponent, a carry can move the value to the next compact unit.
  if (
    patterns &&
    !result.roundedNumber.isZero() &&
    decimalMagnitude(result.roundedNumber.abs()) + exponent > magnitude
  ) {
    const next = compactExponent(patterns, magnitude + 1)
    if (next !== exponent) {
      exponent = next
      result = format(exponent)
    }
  }

  // CLDR operands use the expanded rounded value and the compact exponent.
  const s = exponent
    ? expandCompact(result.formattedString, exponent)
    : result.formattedString
  const pluralCategory = PluralRuleSelect(localeData, type, s, exponent)

  return {formattedString: s, pluralCategory}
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
