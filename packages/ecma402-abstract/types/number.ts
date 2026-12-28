import type {Decimal} from '@formatjs/bigdecimal'
import {type LocaleData} from '#packages/ecma402-abstract/types/core.js'
import {type LDMLPluralRule} from '#packages/ecma402-abstract/types/plural-rules.js'

export type NumberFormatNotation =
  | 'standard'
  | 'scientific'
  | 'engineering'
  | 'compact'

export type RoundingPriorityType = 'auto' | 'morePrecision' | 'lessPrecision'

export type NumberFormatRoundingType =
  | 'morePrecision'
  | 'lessPrecision'
  | 'significantDigits'
  | 'fractionDigits'

export type RoundingModeType =
  | 'ceil'
  | 'floor'
  | 'expand'
  | 'trunc'
  | 'halfCeil'
  | 'halfFloor'
  | 'halfExpand'
  | 'halfTrunc'
  | 'halfEven'

export type UnsignedRoundingModeType =
  | 'infinity'
  | 'zero'
  | 'half-infinity'
  | 'half-zero'
  | 'half-even'

export type UseGroupingType = 'min2' | 'auto' | 'always' | boolean

export interface NumberFormatDigitOptions {
  minimumIntegerDigits?: number
  minimumSignificantDigits?: number
  maximumSignificantDigits?: number
  minimumFractionDigits?: number
  maximumFractionDigits?: number
  roundingPriority?: RoundingPriorityType
  roundingIncrement?: number
  roundingMode?: RoundingModeType
  trailingZeroDisplay?: TrailingZeroDisplay
}

export interface NumberFormatDigitInternalSlots {
  minimumIntegerDigits: number
  minimumSignificantDigits: number
  maximumSignificantDigits: number
  roundingType: NumberFormatRoundingType
  // These two properties are only used when `roundingType` is "fractionDigits".
  minimumFractionDigits: number
  maximumFractionDigits: number
  notation: NumberFormatNotation
  roundingIncrement: number
  roundingMode: RoundingModeType
  trailingZeroDisplay: TrailingZeroDisplay
  roundingPriority: RoundingPriorityType
}

// All fields are optional due to de-duping
export type RawNumberLocaleData = LocaleData<NumberFormatLocaleInternalData>

export interface NumberFormatLocaleInternalData {
  units: UnitDataTable
  currencies: Record<string, CurrencyData>
  numbers: RawNumberData
  // Bc of relevantExtensionKeys in the spec
  nu: string[]
}

export interface UnitDataTable {
  simple: Record<string, UnitData>
  compound: Record<string, CompoundUnitData>
}

export interface UnitData {
  // A pattern where {0} is number placeholder. Example: "摂氏 {0} 度".
  long: LDMLPluralRuleMap<string>
  short: LDMLPluralRuleMap<string>
  narrow: LDMLPluralRuleMap<string>
  // perUnitPattern. See http://unicode.org/reports/tr35/tr35-general.html#perUnitPatterns
  perUnit: Record<'narrow' | 'short' | 'long', string | undefined>
}

// The values are patterns on how to compose simple units.
// For example, "{0} per {1}".
export interface CompoundUnitData {
  long: string
  short: string
  narrow: string
}

export interface CurrencyData {
  displayName: LDMLPluralRuleMap<string>
  symbol: string
  narrow: string
}

export type DecimalFormatNum =
  | '1000'
  | '10000'
  | '100000'
  | '1000000'
  | '10000000'
  | '100000000'
  | '1000000000'
  | '10000000000'
  | '100000000000'
  | '1000000000000'
  | '10000000000000'
  | '100000000000000'
  | LargeDecimalFormatNum
export type LargeDecimalFormatNum =
  | '1000000000000000'
  | '10000000000000000'
  | '100000000000000000'
  | '1000000000000000000'
  | '10000000000000000000'
/** Every locale has the thresholds up to 10^14. Only Japanese has the larger ones. */
export type CompactPatterns<T = CompactPatternMap> = Record<
  Exclude<DecimalFormatNum, LargeDecimalFormatNum>,
  T
> &
  Partial<Record<LargeDecimalFormatNum, T>>
export type NumberingSystem = string

/**
 * We only care about insertBetween bc we assume
 * `currencyMatch` & `surroundingMatch` are all the same
 *
 * @export
 * @interface CurrencySpacingData
 */
export interface CurrencySpacingData {
  beforeInsertBetween: string
  afterInsertBetween: string
}

export interface RawCurrencyData {
  currencySpacing: CurrencySpacingData
  standard: string
  accounting: string
  /** Legacy CLDR payloads; notation now uses decimal compact patterns for every style. */
  short?: CompactPatterns<LDMLPluralRuleMap<string>>
  /** The `other` pattern. */
  unitPattern: string
  /** Patterns by plural category, only for locales where they differ. */
  unitPatterns?: LDMLPluralRuleMap<string>
}

export interface SymbolsData {
  decimal: string
  group: string
  list: string
  percentSign: string
  plusSign: string
  minusSign: string
  exponential: string
  superscriptingExponent: string
  perMille: string
  infinity: string
  nan: string
  timeSeparator: string
  approximatelySign: string
  rangeSign: string
  currencyGroup?: string
  currencyDecimal?: string
}

export interface NumberPatternPlan {
  grouping: [number, number]
  parts: [type: 'number' | NumberFormatPart['type'], value: string][]
}

export interface CompiledNumberPatterns {
  version: 1
  /** Unsigned, negative, positive, followed by their approximate variants. */
  standard: Record<string, number[]>
  compact: Record<string, number[]>
  tokens: NumberPatternPlan['parts']
  plans: [primary: number, secondary: number, ...tokens: number[]][]
}

export interface RawNumberData {
  patternPlans?: CompiledNumberPatterns
  /** Numbering systems sharing the complete data of another system. */
  aliases?: Record<string, string>
  minimumGroupingDigits?: number
  nu: string[]
  // numberingSystem -> pattern
  symbols: Record<NumberingSystem, SymbolsData>
  // numberingSystem -> pattern
  decimal: Record<
    NumberingSystem,
    {
      // The standard number pattern of the decimal.
      standard: string
      // These two are compact notation mappings.
      long: CompactPatterns
      short: CompactPatterns
    }
  >
  percent: Record<NumberingSystem, string>
  currency: Record<NumberingSystem, RawCurrencyData>
}

export type LDMLPluralRuleMap<T> = Omit<
  Partial<Record<LDMLPluralRule, T>>,
  'other'
> & {
  other: T
}

/** Compact patterns by plural category, with CLDR's explicit pattern for exactly 1. */
export type CompactPatternMap = LDMLPluralRuleMap<string> & {'1'?: string}

export interface RawNumberFormatResult {
  formattedString: string
  roundedNumber: Decimal
  integerDigitsCount: number
  roundingMagnitude: number
}

export type NumberFormatOptionsLocaleMatcher = 'lookup' | 'best fit'
export type NumberFormatOptionsStyle =
  | 'decimal'
  | 'percent'
  | 'currency'
  | 'unit'
export type NumberFormatOptionsCompactDisplay = 'short' | 'long'
export type NumberFormatOptionsCurrencyDisplay =
  | 'symbol'
  | 'code'
  | 'name'
  | 'narrowSymbol'
export type NumberFormatOptionsCurrencySign = 'standard' | 'accounting'
export type NumberFormatOptionsNotation = NumberFormatNotation
export type NumberFormatOptionsSignDisplay =
  | 'auto'
  | 'always'
  | 'never'
  | 'exceptZero'
  | 'negative'
export type NumberFormatOptionsUnitDisplay = 'long' | 'short' | 'narrow'
export type TrailingZeroDisplay = 'auto' | 'stripIfInteger' | 'stripToMinimum'

export interface NumberFormatInternal extends NumberFormatDigitInternalSlots {
  locale: string
  dataLocale: string
  style: NumberFormatOptionsStyle
  currency?: string
  currencyDisplay: NumberFormatOptionsCurrencyDisplay
  unit?: string
  unitDisplay: NumberFormatOptionsUnitDisplay
  currencySign: NumberFormatOptionsCurrencySign
  notation: NumberFormatOptionsNotation
  compactDisplay: NumberFormatOptionsCompactDisplay
  signDisplay: NumberFormatOptionsSignDisplay
  useGrouping?: UseGroupingType
  selectPlural: (value: Decimal, formatted?: string) => LDMLPluralRule
  boundFormat?: Intl.NumberFormat['format']
  numberingSystem: string
  // Locale-dependent formatter data
  dataLocaleData: NumberFormatLocaleInternalData
  roundingMode: RoundingModeType
}

export type NumberFormatOptions = Omit<
  Intl.NumberFormatOptions,
  'signDisplay' | 'useGrouping' | 'trailingZeroDisplay'
> &
  NumberFormatDigitOptions & {
    localeMatcher?: NumberFormatOptionsLocaleMatcher
    style?: NumberFormatOptionsStyle
    compactDisplay?: NumberFormatOptionsCompactDisplay
    currencyDisplay?: NumberFormatOptionsCurrencyDisplay
    currencySign?: NumberFormatOptionsCurrencySign
    notation?: NumberFormatOptionsNotation
    signDisplay?: NumberFormatOptionsSignDisplay
    unit?: string
    unitDisplay?: NumberFormatOptionsUnitDisplay
    numberingSystem?: string
    trailingZeroDisplay?: TrailingZeroDisplay
    roundingPriority?: RoundingPriorityType
    roundingIncrement?: number
    roundingMode?: RoundingModeType
    useGrouping?: UseGroupingType
  }

export type ResolvedNumberFormatOptions = Omit<
  Intl.ResolvedNumberFormatOptions,
  'trailingZeroDisplay'
> &
  Pick<
    NumberFormatInternal,
    | 'currencySign'
    | 'unit'
    | 'unitDisplay'
    | 'notation'
    | 'compactDisplay'
    | 'signDisplay'
    | 'trailingZeroDisplay'
    | 'roundingIncrement'
    | 'roundingMode'
    | 'roundingPriority'
  >

export type NumberFormatPartTypes =
  | Intl.NumberFormatPartTypes
  | 'exponentSeparator'
  | 'exponentMinusSign'
  | 'exponentInteger'
  | 'compact'
  | 'unit'
  | 'literal'
  | 'approximatelySign'

export interface NumberFormatPart {
  type: NumberFormatPartTypes
  value: string
  source?: string
}

export type NumberRangeToParts = NumberFormatPart
