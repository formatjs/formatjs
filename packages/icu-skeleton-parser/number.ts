import type {NumberFormatOptions} from '#packages/ecma402-abstract/types/number.js'
import {WHITE_SPACE_REGEX} from '@formatjs_generated/unicode/icu-skeleton-parser-regex.js'

export interface ExtendedNumberFormatOptions extends NumberFormatOptions {
  scale?: number
}
export interface NumberSkeletonToken {
  stem: string
  options: string[]
}

export function parseNumberSkeletonFromString(
  skeleton: string
): NumberSkeletonToken[] {
  if (skeleton.length === 0) {
    throw new Error('Number skeleton cannot be empty')
  }
  // Parse the skeleton
  const stringTokens = skeleton
    .split(WHITE_SPACE_REGEX)
    .filter(x => x.length > 0)

  const tokens: NumberSkeletonToken[] = []
  for (const stringToken of stringTokens) {
    let stemAndOptions = stringToken.split('/')
    if (stemAndOptions.length === 0) {
      throw new Error('Invalid number skeleton')
    }

    const [stem, ...options] = stemAndOptions
    for (const option of options) {
      if (option.length === 0) {
        throw new Error('Invalid number skeleton')
      }
    }

    tokens.push({stem, options})
  }
  return tokens
}

function icuUnitToEcma(unit: string): ExtendedNumberFormatOptions['unit'] {
  return unit.replace(/^(.*?)-/, '') as ExtendedNumberFormatOptions['unit']
}

const FRACTION_PRECISION_REGEX = /^\.(?:(0+)(\*)?|(#+)|(0+)(#+))$/
const SIGNIFICANT_PRECISION_REGEX = /^(@+)([+*]|#+)?([rs])?$/
const INTEGER_WIDTH_REGEX = /(\*)(0+)|(#+)(0+)|(0+)/
const CONCISE_INTEGER_WIDTH_REGEX = /^(0+)$/
const PRECISION_INCREMENT_REGEX = /^(\d*)(?:\.(\d+))?$/
const SANCTIONED_ROUNDING_INCREMENTS = new Set([
  1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 2500, 5000,
])

function parsePrecisionIncrement(opt: string): ExtendedNumberFormatOptions {
  const match = PRECISION_INCREMENT_REGEX.exec(opt)
  if (!match) {
    throw new RangeError(`Invalid precision-increment: ${opt}`)
  }
  const intPart = match[1] || ''
  const fracPart = match[2] || ''
  if (!intPart && !fracPart) {
    throw new RangeError(`Invalid precision-increment: ${opt}`)
  }
  const fractionDigits = fracPart.length
  const roundingIncrement = Number(intPart + fracPart)
  if (
    fractionDigits > 100 ||
    !SANCTIONED_ROUNDING_INCREMENTS.has(roundingIncrement)
  ) {
    throw new RangeError(`Invalid precision-increment: ${opt}`)
  }
  return {
    roundingIncrement:
      roundingIncrement as ExtendedNumberFormatOptions['roundingIncrement'],
    minimumFractionDigits: fractionDigits,
    maximumFractionDigits: fractionDigits,
  }
}

function parseSignificantPrecision(str: string): ExtendedNumberFormatOptions {
  const result: ExtendedNumberFormatOptions = {}
  const match = SIGNIFICANT_PRECISION_REGEX.exec(str)
  if (!match) {
    return result
  }
  const [, g1, g2, g3] = match
  if (g3 === 'r') {
    result.roundingPriority = 'morePrecision'
  } else if (g3 === 's') {
    result.roundingPriority = 'lessPrecision'
  }
  // @@@ case
  if (typeof g2 !== 'string') {
    result.minimumSignificantDigits = g1.length
    result.maximumSignificantDigits = g1.length
  }
  // @@@* case (before ICU67 it was @@@+)
  else if (g2 === '+' || g2 === '*') {
    result.minimumSignificantDigits = g1.length
  }
  // @@## case
  else {
    result.minimumSignificantDigits = g1.length
    result.maximumSignificantDigits = g1.length + g2.length
  }
  return result
}

function parseSign(str: string): ExtendedNumberFormatOptions | undefined {
  switch (str) {
    case 'sign-auto':
      return {
        signDisplay: 'auto',
      }
    case 'sign-accounting':
    case '()':
      return {
        currencySign: 'accounting',
      }
    case 'sign-always':
    case '+!':
      return {
        signDisplay: 'always',
      }
    case 'sign-accounting-always':
    case '()!':
      return {
        signDisplay: 'always',
        currencySign: 'accounting',
      }
    case 'sign-except-zero':
    case '+?':
      return {
        signDisplay: 'exceptZero',
      }
    case 'sign-accounting-except-zero':
    case '()?':
      return {
        signDisplay: 'exceptZero',
        currencySign: 'accounting',
      }
    case 'sign-negative':
    case '+-':
      return {
        signDisplay: 'negative',
      }
    case 'sign-accounting-negative':
    case '()-':
      return {
        signDisplay: 'negative',
        currencySign: 'accounting',
      }
    case 'sign-never':
    case '+_':
      return {
        signDisplay: 'never',
      }
  }
}

function parseConciseScientificAndEngineeringStem(
  stem: string
): ExtendedNumberFormatOptions | undefined {
  // Engineering
  let result: ExtendedNumberFormatOptions | undefined
  if (stem[0] === 'E' && stem[1] === 'E') {
    result = {
      notation: 'engineering',
    }
    stem = stem.slice(2)
  } else if (stem[0] === 'E') {
    result = {
      notation: 'scientific',
    }
    stem = stem.slice(1)
  }
  if (result) {
    const signDisplay = stem.slice(0, 2)
    if (signDisplay === '+!') {
      result.signDisplay = 'always'
      stem = stem.slice(2)
    } else if (signDisplay === '+?') {
      result.signDisplay = 'exceptZero'
      stem = stem.slice(2)
    }
    if (!CONCISE_INTEGER_WIDTH_REGEX.test(stem)) {
      throw new Error('Malformed concise eng/scientific notation')
    }
    result.minimumIntegerDigits = stem.length
  }
  return result
}

function parseNotationOptions(opt: string): ExtendedNumberFormatOptions {
  const result: ExtendedNumberFormatOptions = {}
  const signOpts = parseSign(opt)
  if (signOpts) {
    return signOpts
  }
  return result
}

/**
 * https://github.com/unicode-org/icu/blob/master/docs/userguide/format_parse/numbers/skeletons.md#skeleton-stems-and-options
 */
export function parseNumberSkeleton(
  tokens: NumberSkeletonToken[]
): ExtendedNumberFormatOptions {
  let result: ExtendedNumberFormatOptions = {}
  let perUnit: ExtendedNumberFormatOptions['unit']
  for (const token of tokens) {
    switch (token.stem) {
      case 'percent':
      case '%':
      // ECMA-402 percent style multiplies by 100, so %x100 needs no scale.
      case '%x100':
        result.style = 'percent'
        continue
      case 'currency':
        result.style = 'currency'
        result.currency = token.options[0]
        continue
      case 'group-off':
      case ',_':
        result.useGrouping = false
        continue
      case 'group-min2':
      case ',?':
        result.useGrouping = 'min2'
        continue
      case 'group-auto':
        result.useGrouping = 'auto'
        continue
      case 'group-on-aligned':
      case ',!':
        result.useGrouping = 'always'
        continue
      case 'base-unit':
        result.style = 'decimal'
        continue
      case 'latin':
        result.numberingSystem = 'latn'
        continue
      case 'numbering-system':
        if (token.options[0]) {
          result.numberingSystem = token.options[0]
        }
        continue
      case 'precision-integer':
      case '.':
        result.maximumFractionDigits = 0
        if (token.options.includes('w')) {
          result.trailingZeroDisplay = 'stripIfInteger'
        }
        continue
      case 'precision-unlimited':
      case '.*':
        result.minimumFractionDigits = 0
        result.maximumFractionDigits = 100
        if (token.options.includes('w')) {
          result.trailingZeroDisplay = 'stripIfInteger'
        }
        continue
      case 'precision-currency-standard':
        if (token.options.includes('w')) {
          result.trailingZeroDisplay = 'stripIfInteger'
        }
        continue
      case 'precision-increment':
        if (!token.options[0]) {
          throw new RangeError('precision-increment requires a numeric option')
        }
        result = {...result, ...parsePrecisionIncrement(token.options[0])}
        if (token.options.slice(1).includes('w')) {
          result.trailingZeroDisplay = 'stripIfInteger'
        }
        continue
      case 'measure-unit':
        result.style = 'unit'
        result.unit = icuUnitToEcma(token.options[0])
        continue
      case 'per-measure-unit':
        perUnit = token.options[0] && icuUnitToEcma(token.options[0])
        continue
      case 'unit':
        result.style = 'unit'
        result.unit = token.options[0] as ExtendedNumberFormatOptions['unit']
        continue
      case 'compact-short':
      case 'K':
        result.notation = 'compact'
        result.compactDisplay = 'short'
        continue
      case 'compact-long':
      case 'KK':
        result.notation = 'compact'
        result.compactDisplay = 'long'
        continue
      case 'scientific':
        result = {
          ...result,
          notation: 'scientific',
          ...token.options.reduce(
            (all, opt) => ({...all, ...parseNotationOptions(opt)}),
            {}
          ),
        }
        continue
      case 'engineering':
        result = {
          ...result,
          notation: 'engineering',
          ...token.options.reduce(
            (all, opt) => ({...all, ...parseNotationOptions(opt)}),
            {}
          ),
        }
        continue
      case 'notation-simple':
        result.notation = 'standard'
        continue
      // https://github.com/unicode-org/icu/blob/master/icu4c/source/i18n/unicode/unumberformatter.h
      case 'unit-width-narrow':
        result.currencyDisplay = 'narrowSymbol'
        result.unitDisplay = 'narrow'
        continue
      case 'unit-width-short':
        result.currencyDisplay = 'symbol'
        result.unitDisplay = 'short'
        continue
      case 'unit-width-full-name':
        result.currencyDisplay = 'name'
        result.unitDisplay = 'long'
        continue
      case 'unit-width-iso-code':
        result.currencyDisplay = 'code'
        continue
      case 'scale':
        result.scale = parseFloat(token.options[0])
        continue
      case 'rounding-mode-floor':
        result.roundingMode = 'floor'
        continue
      case 'rounding-mode-ceiling':
        result.roundingMode = 'ceil'
        continue
      case 'rounding-mode-down':
        result.roundingMode = 'trunc'
        continue
      case 'rounding-mode-up':
        result.roundingMode = 'expand'
        continue
      case 'rounding-mode-half-even':
        result.roundingMode = 'halfEven'
        continue
      case 'rounding-mode-half-down':
        result.roundingMode = 'halfTrunc'
        continue
      case 'rounding-mode-half-up':
        result.roundingMode = 'halfExpand'
        continue
      case 'rounding-mode-half-ceiling':
        result.roundingMode = 'halfCeil'
        continue
      case 'rounding-mode-half-floor':
        result.roundingMode = 'halfFloor'
        continue
      // https://unicode-org.github.io/icu/userguide/format_parse/numbers/skeletons.html#integer-width
      case 'integer-width': {
        if (token.options.length > 1) {
          throw new RangeError(
            'integer-width stems only accept a single optional option'
          )
        }
        const match = token.options[0]
          ? INTEGER_WIDTH_REGEX.exec(token.options[0])
          : null
        if (match) {
          const [, g1, g2, g3, g4, g5] = match
          if (g1) {
            result.minimumIntegerDigits = g2.length
          } else if (g3 && g4) {
            throw new Error(
              'We currently do not support maximum integer digits'
            )
          } else if (g5) {
            throw new Error('We currently do not support exact integer digits')
          }
        }
        continue
      }
    }
    // https://unicode-org.github.io/icu/userguide/format_parse/numbers/skeletons.html#integer-width
    if (CONCISE_INTEGER_WIDTH_REGEX.test(token.stem)) {
      result.minimumIntegerDigits = token.stem.length
      continue
    }
    const fractionMatch = FRACTION_PRECISION_REGEX.exec(token.stem)
    if (fractionMatch) {
      // Precision
      // https://unicode-org.github.io/icu/userguide/format_parse/numbers/skeletons.html#fraction-precision
      const [, g1, g2, g3, g4, g5] = fractionMatch
      // .000* case (before ICU67 it was .000+)
      if (g2 === '*') {
        result.minimumFractionDigits = g1.length
      }
      // .### case
      else if (g3 && g3[0] === '#') {
        result.maximumFractionDigits = g3.length
      }
      // .00## case
      else if (g4 && g5) {
        result.minimumFractionDigits = g4.length
        result.maximumFractionDigits = g4.length + g5.length
      } else {
        result.minimumFractionDigits = g1.length
        result.maximumFractionDigits = g1.length
      }

      for (const opt of token.options) {
        // https://unicode-org.github.io/icu/userguide/format_parse/numbers/skeletons.html#trailing-zero-display
        if (opt === 'w') {
          result = {...result, trailingZeroDisplay: 'stripIfInteger'}
        } else if (SIGNIFICANT_PRECISION_REGEX.test(opt)) {
          result = {...result, ...parseSignificantPrecision(opt)}
        }
      }
      continue
    }
    // https://unicode-org.github.io/icu/userguide/format_parse/numbers/skeletons.html#significant-digits-precision
    if (SIGNIFICANT_PRECISION_REGEX.test(token.stem)) {
      result = {...result, ...parseSignificantPrecision(token.stem)}
      if (token.options.includes('w')) {
        result.trailingZeroDisplay = 'stripIfInteger'
      }
      continue
    }
    const signOpts = parseSign(token.stem)
    if (signOpts) {
      result = {...result, ...signOpts}
    }
    const conciseScientificAndEngineeringOpts =
      parseConciseScientificAndEngineeringStem(token.stem)
    if (conciseScientificAndEngineeringOpts) {
      result = {...result, ...conciseScientificAndEngineeringOpts}
    }
  }
  // The two stems can come in any order, so join them at the end.
  if (result.unit && perUnit) {
    result.unit =
      `${result.unit}-per-${perUnit}` as ExtendedNumberFormatOptions['unit']
  }
  return result
}
