import {ErrorCode, FormatError} from 'intl-messageformat'
import {IntlFormatError} from '#packages/intl/error.js'
import {
  type FormatPluralOptions,
  type Formatters,
  type IntlFormatters,
  type OnErrorFn,
} from '#packages/intl/types.js'
import {filterProps} from '#packages/intl/utils.js'

const PLURAL_FORMAT_OPTIONS: Array<keyof FormatPluralOptions> = [
  'type',
  'minimumIntegerDigits',
  'minimumFractionDigits',
  'maximumFractionDigits',
  'minimumSignificantDigits',
  'maximumSignificantDigits',
  'roundingPriority',
  'roundingIncrement',
  'roundingMode',
  'trailingZeroDisplay',
  'notation',
  'compactDisplay',
]

export function formatPlural(
  {
    locale,
    onError,
  }: {
    locale: string
    onError: OnErrorFn
  },
  getPluralRules: Formatters['getPluralRules'],
  value: Parameters<IntlFormatters['formatPlural']>[0],
  options: Parameters<IntlFormatters['formatPlural']>[1] = {}
): Intl.LDMLPluralRule {
  if (!Intl.PluralRules) {
    onError(
      new FormatError(
        `Intl.PluralRules is not available in this environment.
Try polyfilling it using "@formatjs/intl-pluralrules"
`,
        ErrorCode.MISSING_INTL_API
      )
    )
  }
  const filteredOptions = filterProps(
    options,
    PLURAL_FORMAT_OPTIONS
  ) as Intl.PluralRulesOptions

  try {
    return getPluralRules(locale, filteredOptions).select(
      value
    ) as Intl.LDMLPluralRule
  } catch (e) {
    onError(new IntlFormatError('Error formatting plural.', locale, e))
  }

  return 'other'
}
