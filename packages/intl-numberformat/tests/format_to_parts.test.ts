import {it, expect} from 'vitest'
import _formatToParts from '#packages/ecma402-abstract/NumberFormat/format_to_parts.js'
import Decimal from '@formatjs/bigdecimal'
import {cardinalRules} from '@formatjs_generated/cldr.number/cardinal-rules.js'
import {match} from '@formatjs/intl-localematcher'

function pluralCategory(locale: string) {
  const rule = cardinalRules[match([locale], Object.keys(cardinalRules), 'en')]
  return (value: Decimal, formatted?: string) =>
    value.isFinite()
      ? rule(formatted ?? value.toString(), false)
      : ('other' as const)
}

function format(...args: Parameters<typeof _formatToParts>): string {
  return _formatToParts(...args)
    .map(({value}) => value)
    .join('')
}

const defaultOptions = {
  numberingSystem: 'latn',
  useGrouping: false,
  style: 'decimal',
  notation: 'standard',
  roundingIncrement: 1,
  roundingMode: 'halfExpand',
} as const

const baseNumberResult = {
  magnitude: 0,
  exponent: 0,
  sign: 0,
} as const

it('formats decimal', () => {
  const data = require('./locale-data/ja.json').data
  const pl = pluralCategory('ja')
  const n = {
    ...baseNumberResult,
    formattedString: '1',
    roundedNumber: new Decimal(1),
  }
  expect(format(n, data, pl, defaultOptions)).toEqual('1')
  expect(format({...n, sign: -1}, data, pl, defaultOptions)).toEqual('-1')
  expect(format({...n, sign: 1}, data, pl, defaultOptions)).toEqual('+1')
})

it('formats percentage', () => {
  const options = {...defaultOptions, style: 'percent'} as const
  const data = require('./locale-data/ja.json').data
  const pl = pluralCategory('ja')
  const n = {
    ...baseNumberResult,
    formattedString: '42',
    roundedNumber: new Decimal(42),
  }
  expect(format(n, data, pl, options)).toEqual('42%')
  expect(format({...n, sign: -1}, data, pl, options)).toEqual('-42%')
  expect(format({...n, sign: 1}, data, pl, options)).toEqual('+42%')
})

// Percent style wraps the compact notation subpattern.
it('formats percentage with compact display', () => {
  const options = {
    ...defaultOptions,
    style: 'percent',
    notation: 'compact',
    compactDisplay: 'short',
  } as const
  const data = require('./locale-data/en.json').data
  const pl = pluralCategory('en-US')
  const n = {
    ...baseNumberResult,
    formattedString: '1',
    roundedNumber: new Decimal(1),
    exponent: 6,
    magnitude: 6,
  }
  expect(format(n, data, pl, options)).toEqual('1M%')
})

it('formats accounting currency sign pattern', () => {
  const options = {
    ...defaultOptions,
    style: 'currency',
    currency: 'USD',
    currencyDisplay: 'symbol',
    currencySign: 'accounting',
  } as const
  const data = require('./locale-data/ja.json').data
  const pl = pluralCategory('ja')
  const n = {
    ...baseNumberResult,
    formattedString: '42',
    roundedNumber: new Decimal(42),
  }
  expect(format(n, data, pl, options)).toEqual('$42')
  expect(format({...n, sign: -1}, data, pl, options)).toEqual('($42)')
  expect(format({...n, sign: 1}, data, pl, options)).toEqual('+$42')
})

// For ar-SS, the currency symbol is after the number in arab numbering system,
// regardless standard or accounting currency sign.
// So -12 US dollar is formatted as "١٢٫٠٠ US$" (containing RTL control character!).
it('formats currency where the number precedes the symbol', () => {
  const options = {
    ...defaultOptions,
    style: 'currency',
    currency: 'USD',
    currencyDisplay: 'symbol',
    currencySign: 'accounting',
    numberingSystem: 'arab',
  } as const
  const data = require('./locale-data/ar-SS.json').data
  const pl = pluralCategory('ar-SS')
  const n = {
    ...baseNumberResult,
    formattedString: '12',
    roundedNumber: new Decimal(12),
  }
  expect(format(n, data, pl, options)).toEqual('\u200F١٢\xa0US$')
  expect(format({...n, sign: -1}, data, pl, options)).toEqual(
    '\u061C-\u200F١٢\xa0US$'
  )
  expect(format({...n, sign: 1}, data, pl, options)).toEqual(
    '\u061C+\u200F١٢\xa0US$'
  )
})

// For ja locale, there is a non-breaking whitespace between currency's non-symbol character
// and digits. So formats 123 with USD code results in "USD 123". But formatting 123 with narrow
// symbol `$` results in "$123" because `$` as a symbol character does not match the rule.
it('respects currencyBefore insertion rule', () => {
  const options1 = {
    ...defaultOptions,
    style: 'currency',
    currency: 'USD',
    currencyDisplay: 'code',
    currencySign: 'standard',
  } as const
  const data = require('./locale-data/ja.json').data
  const pl = pluralCategory('ja')
  const n = {
    ...baseNumberResult,
    formattedString: '123',
    roundedNumber: new Decimal(123),
  }
  expect(format(n, data, pl, options1)).toEqual('USD\xa0123')
  expect(format({...n, sign: -1}, data, pl, options1)).toEqual('-USD\xa0123')
  expect(format({...n, sign: 1}, data, pl, options1)).toEqual('+USD\xa0123')

  const options2 = {...options1, currencyDisplay: 'narrowSymbol'} as const
  expect(format(n, data, pl, options2)).toEqual('$123')
  expect(format({...n, sign: -1}, data, pl, options2)).toEqual('-$123')
  expect(format({...n, sign: 1}, data, pl, options2)).toEqual('+$123')
})

// For Bangali locale, the currency is after the number. We use `USD` and `$`
// respectively to test the spacing insertion rule. -123 USD dollars are formatted as follows:
// - code: -১২৩.০০ USD
// - narrow symbol: -১২৩.০০$
it('respects currencyAfter insertion rule', () => {
  const data = require('./locale-data/bn.json').data
  const pl = pluralCategory('bn')
  const n = {
    ...baseNumberResult,
    formattedString: '123.00',
    roundedNumber: new Decimal(123),
  }
  const options1 = {
    ...defaultOptions,
    style: 'currency',
    numberingSystem: 'beng',
    currency: 'USD',
    currencyDisplay: 'code',
    currencySign: 'standard',
  } as const
  expect(format({...n, sign: -1}, data, pl, options1)).toEqual('-১২৩.০০ USD')

  const options2 = {...options1, currencyDisplay: 'narrowSymbol'} as const
  expect(format({...n, sign: -1}, data, pl, options2)).toEqual('-১২৩.০০$')
})

// The same insertion rule also applies to currency compact display.
it('respects currencyAfter insertion rule for compact display', () => {
  const data = require('./locale-data/en.json').data
  const pl = pluralCategory('bn')
  const n = {
    ...baseNumberResult,
    formattedString: '10',
    roundedNumber: new Decimal(10),
    exponent: 3,
    magnitude: 4,
  }
  const options = {
    ...defaultOptions,
    style: 'currency',
    currency: 'ZWD',
    currencyDisplay: 'narrowSymbol',
    currencySign: 'standard',
    notation: 'compact',
    compactDisplay: 'long',
  } as const
  expect(format(n, data, pl, options)).toEqual('ZWD\xa010 thousand')
})

// CLDR's explicit count=1 pattern applies to exactly 1, before plural categories.
it('uses the explicit compact pattern for exactly 1', () => {
  const data = structuredClone(require('./locale-data/fr.json').data)
  data.numbers.decimal.latn.long['1000'] = {
    '1': 'mille',
    one: '0 millier',
    other: '0 mille',
  }
  const pl = pluralCategory('fr')
  const compact = (value: number, formattedString: string, sign: -1 | 0 | 1) =>
    format(
      {
        ...baseNumberResult,
        formattedString,
        roundedNumber: new Decimal(value),
        exponent: 3,
        magnitude: 3,
        sign,
      },
      data,
      pl,
      {...defaultOptions, notation: 'compact', compactDisplay: 'long'}
    ).replace(/\s/g, ' ')

  expect(compact(1, '1', 0)).toBe('mille')
  expect(compact(1, '1.0', 0)).toBe('mille')
  expect(compact(1, '1', 1)).toBe('+mille')
  expect(compact(-1, '1', -1)).toBe('-1 millier')
  expect(compact(1.4, '1.4', 0)).toBe('1,4 millier')
  expect(compact(2, '2', 0)).toBe('2 mille')
})

// Celsius in Japanese has prefix and suffix surrounding the number.
// So -123 celsius degree is "摂氏 -123 度".
it('formats unit pattern with both prefix and suffix', () => {
  const options = {
    ...defaultOptions,
    style: 'unit',
    unit: 'celsius',
    unitDisplay: 'long',
  } as const
  const data = require('./locale-data/ja.json').data
  const pl = pluralCategory('ja')
  const n = {
    ...baseNumberResult,
    formattedString: '123',
    roundedNumber: new Decimal(123),
  }
  expect(format(n, data, pl, options)).toEqual('摂氏 123 度')
  expect(format({...n, sign: -1}, data, pl, options)).toEqual('摂氏 -123 度')
  expect(format({...n, sign: 1}, data, pl, options)).toEqual('摂氏 +123 度')
})

// Exercise currency-first placement independently of CLDR locale patterns.
it('formats currency name pattern with currency before number', () => {
  const options = {
    ...defaultOptions,
    style: 'currency',
    currency: 'USD',
    currencyDisplay: 'name',
    currencySign: 'standard',
  } as const
  const data = structuredClone(require('./locale-data/sw.json').data)
  data.numbers.currency.latn.unitPattern = '{1} {0}'
  const pl = pluralCategory('sw')
  const n = {
    ...baseNumberResult,
    formattedString: '123.00',
    roundedNumber: new Decimal(123),
  }
  expect(format(n, data, pl, options)).toEqual('dola za Marekani 123.00')
  expect(format({...n, sign: -1}, data, pl, options)).toEqual(
    'dola za Marekani -123.00'
  )
  expect(format({...n, sign: 1}, data, pl, options)).toEqual(
    'dola za Marekani +123.00'
  )
})

// Romanian CLDR data has "{0} {1}" for one and few but "{0} de {1}" for other.
it('selects the currency name pattern by plural category', () => {
  const options = {
    ...defaultOptions,
    style: 'currency',
    currency: 'EUR',
    currencyDisplay: 'name',
    currencySign: 'standard',
  } as const
  const data = require('./locale-data/ro.json').data
  const pl = pluralCategory('ro')
  const euro = (formattedString: string, localeData = data) =>
    format(
      {
        ...baseNumberResult,
        formattedString,
        roundedNumber: new Decimal(formattedString),
      },
      localeData,
      pl,
      options
    )
  expect(euro('1')).toBe('1 euro')
  expect(euro('5')).toBe('5 euro')
  expect(euro('19')).toBe('19 euro')
  expect(euro('20')).toBe('20 de euro')
  expect(euro('101')).toBe('101 euro')
  expect(euro('25.00')).toBe('25,00 euro')

  // Data generated before `unitPatterns` existed keeps its single pattern.
  const legacy = structuredClone(data)
  delete legacy.numbers.currency.latn.unitPatterns
  expect(euro('19', legacy)).toBe('19 de euro')
})

// See also https://github.com/tc39/ecma402/issues/439
// ECMA-402 keeps style/sign patterns outside the shared notation subpattern.
it('keeps style and sign outside prefix compact notation', () => {
  const options1 = {
    ...defaultOptions,
    notation: 'compact',
    compactDisplay: 'long',
  } as const
  const data = require('./locale-data/sw.json').data
  const pl = pluralCategory('sw')
  const n = {
    ...baseNumberResult,
    formattedString: '100',
    roundedNumber: new Decimal(100),
    magnitude: 5,
  }
  expect(format(n, data, pl, options1)).toEqual('elfu 100')
  expect(format({...n, sign: -1}, data, pl, options1)).toEqual('-elfu 100')
  expect(format({...n, sign: 1}, data, pl, options1)).toEqual('+elfu 100')

  const options2 = {
    ...options1,
    style: 'currency',
    currency: 'USD',
    currencyDisplay: 'symbol',
    currencySign: 'standard',
  } as const
  expect(format(n, data, pl, options2)).toEqual('US$\xa0elfu 100')
  expect(format({...n, sign: -1}, data, pl, options2)).toEqual(
    '-US$\xa0elfu 100'
  )
  expect(format({...n, sign: 1}, data, pl, options2)).toEqual(
    '+US$\xa0elfu 100'
  )
})

// bn locale's compact part contains quoted period character.
// 100000000000000 should be formatted as "1000 লা.কো." (short comapct display).
it('properly unquotes characters from CLDR pattern', () => {
  const options = {
    ...defaultOptions,
    notation: 'compact',
    compactDisplay: 'short',
    numberingSystem: 'beng',
  } as const
  const data = require('./locale-data/bn.json').data
  const pl = pluralCategory('bn')
  const n = {
    ...baseNumberResult,
    formattedString: '1000',
    roundedNumber: new Decimal(1000),
    magnitude: 14,
  }
  expect(format(n, data, pl, options)).toEqual('১০০০\xa0লা.কো.')
  expect(_formatToParts(n, data, pl, options)).toEqual([
    {type: 'integer', value: '১০০০'},
    {type: 'literal', value: '\xa0'},
    {type: 'compact', value: 'লা.কো.'},
  ])
})

// There used to be a bug in NodeJS and Google Chrome that the plurality is determined by the
// mantissa, now it is fixed.
it('determines plurality of unit based on the number value of the scientific notation', () => {
  const options = {
    ...defaultOptions,
    style: 'unit',
    unit: 'gallon',
    unitDisplay: 'long',
    notation: 'scientific',
  } as const
  const data = require('./locale-data/en-BS.json').data
  const pl = pluralCategory('en-BS')
  const n = {
    ...baseNumberResult,
    formattedString: '1',
    roundedNumber: new Decimal(1),
    magnitude: 4,
    exponent: 4,
  }
  expect(format(n, data, pl, options)).toEqual('1E4 US gallons')
})

it('determines the plurality of the currency in the compact notation based on the number value', () => {
  const options = {
    ...defaultOptions,
    style: 'currency',
    currency: 'USD',
    currencyDisplay: 'name',
    notation: 'compact',
    compactDisplay: 'short',
  } as const
  const data = require('./locale-data/en-GB.json').data
  const pl = pluralCategory('en-GB')
  const n = {
    ...baseNumberResult,
    formattedString: '1',
    roundedNumber: new Decimal(1),
    magnitude: 3,
    exponent: 3,
  }
  expect(format(n, data, pl, options)).toEqual('1k US dollars')
})

it('determines plurality of currency based on the number value of scientific notation', () => {
  const options = {
    ...defaultOptions,
    style: 'currency',
    currency: 'USD',
    currencyDisplay: 'name',
    notation: 'scientific',
  } as const
  const data = require('./locale-data/en-BS.json').data
  const pl = pluralCategory('en-BS')
  const n = {
    ...baseNumberResult,
    formattedString: '1',
    roundedNumber: new Decimal(1),
    magnitude: 4,
    exponent: 4,
  }
  expect(format(n, data, pl, options)).toEqual('1E4 US dollars')
})

// For de, the currency does not have "long" compact display pattern. Therefore, it falls back to
// use the decimal form, and then use that to interpolate the non-compact currency pattern.
// e.g. 10000 US dollars in long compact display form is -> "10 Tausend US-Dollar"
it('uses decimal compact pattern to format currency with currencyDisplay === "name"', () => {
  const options = {
    ...defaultOptions,
    style: 'currency',
    currency: 'USD',
    notation: 'compact',
    compactDisplay: 'long',
    currencySign: 'accounting',
    currencyDisplay: 'name',
  } as const
  const data = require('./locale-data/de.json').data
  const pl = pluralCategory('de')
  const n = {
    ...baseNumberResult,
    formattedString: '10',
    roundedNumber: new Decimal(10),
    magnitude: 5,
    exponent: 4,
  }
  expect(format(n, data, pl, options)).toEqual('10 Tausend US-Dollar')
})

// "0" is special in CLDR compact pattern. It means that the number should fall back to be handled
// in non-compact form. For de, 10000 has "0" short compact pattern, so it should have grouping separator
// inserted when `useGrouping` is true.
it('falls back to non-compact formatting when the matching CLDR compact pattern is "0"', () => {
  const options = {
    ...defaultOptions,
    style: 'decimal',
    notation: 'compact',
    compactDisplay: 'short',
    useGrouping: true,
  } as const
  const data = require('./locale-data/de.json').data
  const pl = pluralCategory('de')
  const n = {
    ...baseNumberResult,
    formattedString: '10000',
    roundedNumber: new Decimal(10000),
    magnitude: 4,
  }
  expect(format(n, data, pl, options)).toEqual('10.000')
})

it('correctly handles NaN and Infinity in scientific notation', () => {
  const options = {...defaultOptions, notation: 'scientific'} as const
  const data = require('./locale-data/en.json').data
  const pl = pluralCategory('en')
  const n1 = {
    ...baseNumberResult,
    formattedString: '∞',
    roundedNumber: new Decimal(Infinity),
  }
  expect(format(n1, data, pl, options)).toEqual('∞')
  const n2 = {
    ...baseNumberResult,
    formattedString: '∞',
    roundedNumber: new Decimal(-Infinity),
    sign: -1,
  } as const
  expect(format(n2, data, pl, options)).toEqual('-∞')
  const n3 = {
    ...baseNumberResult,
    formattedString: 'NaN',
    roundedNumber: new Decimal(NaN),
  }
  expect(format(n3, data, pl, options)).toEqual('NaN')
})

// For ja, kilometer-per-hour exists as a simple pattern. So the short form is "km/h".
// If we use perUnitPattern to resolve this, it will become "km/時間".
it('formats compound unit that has the specialized pattern available', () => {
  const options = {
    ...defaultOptions,
    style: 'unit',
    unit: 'kilometer-per-hour',
    unitDisplay: 'short',
  } as const
  const data = require('./locale-data/ja.json').data
  const pl = pluralCategory('ja')
  const n = {
    ...baseNumberResult,
    formattedString: '42',
    roundedNumber: new Decimal(42),
  }
  expect(format(n, data, pl, options)).toEqual('42 km/h')
})

// For ja, denominator unit "second" has perUnitPattern "{0}/秒",
// so 5 centimeters per second is "5センチメートル/秒" instead of "5 センチメートル毎秒".
it('formats compound unit that has perUnitPattern available', () => {
  const options = {
    ...defaultOptions,
    style: 'unit',
    unit: 'centimeter-per-second',
    unitDisplay: 'long',
  } as const
  const data = require('./locale-data/ja.json').data
  const pl = pluralCategory('ja')
  const n = {
    ...baseNumberResult,
    formattedString: '5',
    roundedNumber: new Decimal(5),
  }
  expect(format(n, data, pl, options)).toEqual('5 センチメートル/秒')
})

// This is a weird test case but we are ensuring our consistency with Node.js and Chrome.
// So for denominator unit that does not have a perPattern, we will fall back to use its "per"
// compound pattern.
//
// For ja, if we format unit "celsius-by-celsius" nonsense, the fallback "per" pattern is
// "{0}毎{1}", and the celsius pattern itself is "摂氏 {0} 度". We sub the "{0}" in "per" compound
// pattern with the celsius pattern, and "{1}" with the celsius pattern with "{0}" removed. So we will
// end up having a weird "摂氏 {0} 度毎摂氏  度", which is what Node.js and Chrome gave us.
it('formats compound unit with fallback "per" compound pattern', () => {
  const options = {
    ...defaultOptions,
    style: 'unit',
    unit: 'celsius-per-celsius',
    unitDisplay: 'long',
  } as const
  const data = require('./locale-data/ja.json').data
  const pl = pluralCategory('ja')
  const n = {
    ...baseNumberResult,
    formattedString: '42',
    roundedNumber: new Decimal(42),
  }
  expect(_formatToParts(n, data, pl, options)).toEqual([
    {type: 'unit', value: '摂氏'},
    // Spacing around "{0}" are considered literal instead of unit...
    {type: 'literal', value: ' '},
    {type: 'integer', value: '42'},
    {type: 'literal', value: ' '},
    {type: 'unit', value: '度毎摂氏  度'},
  ])
})

it('correctly formats NaN to parts', () => {
  const data = require('./locale-data/en.json').data
  const pl = pluralCategory('en')
  const n = {
    ...baseNumberResult,
    formattedString: 'NaN',
    roundedNumber: new Decimal(NaN),
  }
  expect(_formatToParts(n, data, pl, defaultOptions)).toEqual([
    {type: 'nan', value: 'NaN'},
  ])
})

it('correctly formats Infinity to parts', () => {
  const data = require('./locale-data/en.json').data
  const pl = pluralCategory('en')
  const n = {
    ...baseNumberResult,
    formattedString: '∞',
    roundedNumber: new Decimal(Infinity),
  }
  expect(_formatToParts(n, data, pl, defaultOptions)).toEqual([
    {type: 'infinity', value: '∞'},
  ])
})

it('can format numbers with primary and secondary grouping sizes', () => {
  const data = require('./locale-data/hi.json').data
  const pl = pluralCategory('hi')
  const n = {
    ...baseNumberResult,
    formattedString: '123556.456',
    roundedNumber: new Decimal(123556),
  }
  expect(
    _formatToParts(n, data, pl, {
      ...defaultOptions,
      useGrouping: true,
      style: 'currency',
      currency: 'USD',
      currencyDisplay: 'symbol',
      currencySign: 'standard',
    })
  ).toEqual([
    {type: 'currency', value: '$'},
    {type: 'integer', value: '1'},
    {type: 'group', value: ','},
    {type: 'integer', value: '23'},
    {type: 'group', value: ','},
    {type: 'integer', value: '556'},
    {type: 'decimal', value: '.'},
    {type: 'fraction', value: '456'},
  ])
})

it('groups supplementary-plane digits without splitting surrogate pairs', () => {
  const data = require('./locale-data/en.json').data
  const pl = pluralCategory('en')
  const number = {
    ...baseNumberResult,
    formattedString: '12345.67',
    roundedNumber: new Decimal('12345.67'),
  }
  const options = {
    ...defaultOptions,
    numberingSystem: 'adlm',
    useGrouping: 'always',
  } as const
  expect(_formatToParts(number, data, pl, options)).toEqual([
    {type: 'integer', value: '𞥑𞥒'},
    {type: 'group', value: ','},
    {type: 'integer', value: '𞥓𞥔𞥕'},
    {type: 'decimal', value: '.'},
    {type: 'fraction', value: '𞥖𞥗'},
  ])
  expect(
    format(
      {...number, formattedString: '1234', roundedNumber: new Decimal(1234)},
      data,
      pl,
      {
        ...options,
        useGrouping: 'min2',
      }
    )
  ).toBe('𞥑𞥒𞥓𞥔')
  expect(
    format(
      {...number, formattedString: '12345', roundedNumber: new Decimal(12345)},
      data,
      pl,
      {
        ...options,
        useGrouping: 'min2',
      }
    )
  ).toBe('𞥑𞥒,𞥓𞥔𞥕')
  expect(format(number, data, pl, {...options, useGrouping: false})).toBe(
    '𞥑𞥒𞥓𞥔𞥕.𞥖𞥗'
  )
})

it('preserves primary and secondary grouping sizes for mapped digits', () => {
  const data = require('./locale-data/bn.json').data
  const pl = pluralCategory('bn')
  const number = {
    ...baseNumberResult,
    formattedString: '12345678',
    roundedNumber: new Decimal(12345678),
  }
  expect(
    format(number, data, pl, {
      ...defaultOptions,
      numberingSystem: 'adlm',
      useGrouping: 'always',
    })
  ).toBe('𞥑,𞥒𞥓,𞥔𞥕,𞥖𞥗𞥘')
  expect(
    format(number, data, pl, {
      ...defaultOptions,
      numberingSystem: 'hanidec',
      useGrouping: 'always',
    })
  ).toBe('一,二三,四五,六七八')
  expect(
    format(
      {
        ...number,
        formattedString: '123',
        roundedNumber: new Decimal(123),
      },
      data,
      pl,
      {
        ...defaultOptions,
        numberingSystem: 'adlm',
        useGrouping: 'always',
      }
    )
  ).toBe('𞥑𞥒𞥓')
})

it.each([
  ['lepc', '\u1c40\u1c41\u1c42\u1c43\u1c44\u1c45\u1c46\u1c47\u1c48\u1c49'],
  [
    'gara',
    '\u{10d40}\u{10d41}\u{10d42}\u{10d43}\u{10d44}\u{10d45}\u{10d46}\u{10d47}\u{10d48}\u{10d49}',
  ],
  [
    'kawi',
    '\u{11f50}\u{11f51}\u{11f52}\u{11f53}\u{11f54}\u{11f55}\u{11f56}\u{11f57}\u{11f58}\u{11f59}',
  ],
  [
    'outlined',
    '\u{1ccf0}\u{1ccf1}\u{1ccf2}\u{1ccf3}\u{1ccf4}\u{1ccf5}\u{1ccf6}\u{1ccf7}\u{1ccf8}\u{1ccf9}',
  ],
])('uses the specified %s decimal digits', (numberingSystem, expected) => {
  const data = require('./locale-data/en.json').data
  expect(
    format(
      {
        ...baseNumberResult,
        formattedString: '0123456789',
        roundedNumber: new Decimal(123456789),
      },
      data,
      pluralCategory('en'),
      {
        ...defaultOptions,
        numberingSystem,
      }
    )
  ).toBe(expected)
})
