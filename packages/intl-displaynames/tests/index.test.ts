/* eslint-disable @typescript-eslint/no-var-requires */
import '@formatjs/intl-getcanonicallocales/polyfill.js'
import '@formatjs/intl-locale/polyfill.js'
import {DisplayNames} from '#packages/intl-displaynames/index.js'
import {describe, expect, it} from 'vitest'

import en from '#packages/intl-displaynames/tests/locale-data/en.json' with {type: 'json'}
import agq from '#packages/intl-displaynames/tests/locale-data/agq.json' with {type: 'json'}
import zh from '#packages/intl-displaynames/tests/locale-data/zh.json' with {type: 'json'}

it('retains the resolved names when a style getter reloads the pack', () => {
  DisplayNames.__addLocaleData(en)
  const replacement: typeof en = JSON.parse(JSON.stringify(en))
  replacement.data.types.region.long.US = 'US replacement'
  try {
    const formatter = new DisplayNames('en', {
      type: 'region',
      get style() {
        DisplayNames.__addLocaleData(replacement)
        return 'long' as const
      },
    })
    expect(formatter.of('US')).toBe('United States')
    expect(new DisplayNames('en', {type: 'region'}).of('US')).toBe(
      'US replacement'
    )
  } finally {
    DisplayNames.__addLocaleData(en)
  }
})

it.each([
  ['region', 'US', 'United States', 'US'],
  ['region', 'HK', 'Hong Kong SAR China', 'Hong Kong'],
  ['language', 'az', 'Azerbaijani', 'Azeri'],
  ['language', 'en-GB', 'British English', 'UK English'],
] as const)(
  'uses the short %s name of %s when CLDR has no narrow one',
  (type, code, long, short) => {
    DisplayNames.__addLocaleData(en)
    const name = (style: 'long' | 'short' | 'narrow') =>
      new DisplayNames('en', {type, style}).of(code)
    expect(name('long')).toBe(long)
    expect(name('short')).toBe(short)
    expect(name('narrow')).toBe(short)
  }
)

it('checks display name slots independently of the receiver prototype', () => {
  DisplayNames.__addLocaleData(en)
  const names = new DisplayNames('en', {type: 'region'})
  const {of, resolvedOptions} = DisplayNames.prototype
  Object.setPrototypeOf(names, null)
  expect(of.call(names, 'US')).toBe('United States')
  expect(resolvedOptions.call(names).type).toBe('region')

  const fake = Object.create(DisplayNames.prototype)
  const code = {
    toString() {
      throw new Error('coerced code for an invalid receiver')
    },
  }
  expect(() => of.call(fake, code)).toThrow(TypeError)
  expect(() => resolvedOptions.call(fake)).toThrow(TypeError)
})

it('negotiates the available locales without invoking the Set iterator', () => {
  DisplayNames.__addLocaleData(en)
  const descriptor = Object.getOwnPropertyDescriptor(
    Set.prototype,
    Symbol.iterator
  )!
  let name: string | undefined
  try {
    Object.defineProperty(Set.prototype, Symbol.iterator, {
      ...descriptor,
      value() {
        throw new Error('iterated the available locale list')
      },
    })
    name = new DisplayNames('en', {type: 'region'}).of('US')
  } finally {
    Object.defineProperty(Set.prototype, Symbol.iterator, descriptor)
  }
  expect(name).toBe('United States')
})

it('composes scripts with localized separators and safe nested brackets', () => {
  const data: typeof en = JSON.parse(JSON.stringify(en))
  data.data.types.language.dialect.long.en = 'English (test)'
  data.data.types.script.long.Latn = 'Latin (script)'
  data.data.types.region.long.US = 'United (States)'
  data.data.patterns.locale = '{0} ({1})'
  data.data.patterns.separator = '{0} / {1}'
  try {
    DisplayNames.__addLocaleData(data)
    const names = new DisplayNames('en', {
      type: 'language',
      languageDisplay: 'standard',
    })
    const findIndex = Array.prototype.findIndex
    const replace = String.prototype.replace
    const fail = () => {
      throw new Error('Read public language composition operation')
    }
    let name: string | undefined
    try {
      Array.prototype.findIndex = fail
      String.prototype.replace = fail
      name = names.of('sr-Latn-RS')
    } finally {
      Array.prototype.findIndex = findIndex
      String.prototype.replace = replace
    }
    expect(name).toBe('Serbian (Latin [script] / Serbia)')
    expect(new DisplayNames('en', {type: 'language'}).of('en-Latn-XY')).toBe(
      'English [test] (Latin [script] / XY)'
    )
    expect(
      new DisplayNames('en', {type: 'language', fallback: 'none'}).of('en-Qaaa')
    ).toBeUndefined()
    const legacyData = {
      ...data,
      data: {...data.data, patterns: {locale: data.data.patterns.locale}},
    }
    DisplayNames.__addLocaleData(legacyData)
    expect(
      new DisplayNames('en', {
        type: 'language',
        languageDisplay: 'standard',
      }).of('en-Latn-US')
    ).toBe('English (Latin [script], United [States])')
  } finally {
    DisplayNames.__addLocaleData(en)
  }
})
DisplayNames.__addLocaleData(en, zh)

it('throws the intrinsic TypeError for a missing display name type', () => {
  const OriginalTypeError = globalThis.TypeError
  let caught: unknown
  try {
    globalThis.TypeError = function () {
      throw new Error('Read public TypeError constructor')
    } as unknown as typeof TypeError
    // @ts-expect-error Test the required option at runtime.
    new DisplayNames('en', {})
  } catch (error) {
    caught = error
  } finally {
    globalThis.TypeError = OriginalTypeError
  }
  expect((caught as Error | undefined)?.constructor).toBe(OriginalTypeError)
})

it('validates and canonicalizes codes using retained operations', () => {
  const cases = [
    [new DisplayNames('en', {type: 'region'}), 'us'],
    [new DisplayNames('en', {type: 'script'}), 'lATN'],
    [new DisplayNames('en', {type: 'calendar'}), 'GREGORY'],
    [new DisplayNames('en', {type: 'currency'}), 'usd'],
  ] as const
  const expected = cases.map(([names, code]) => names.of(code))
  const invalid = new DisplayNames('en', {type: 'region', fallback: 'none'})
  const exec = RegExp.prototype.exec
  const {toUpperCase, toLowerCase} = String.prototype
  const fail = () => {
    throw new Error('Read public code validation operation')
  }
  let actual: (string | undefined)[]
  let invalidError: unknown
  try {
    RegExp.prototype.exec = fail
    String.prototype.toUpperCase = fail
    String.prototype.toLowerCase = fail
    actual = cases.map(([names, code]) => names.of(code))
    try {
      invalid.of('us\n')
    } catch (error) {
      invalidError = error
    }
  } finally {
    RegExp.prototype.exec = exec
    String.prototype.toUpperCase = toUpperCase
    String.prototype.toLowerCase = toLowerCase
  }
  expect(actual).toEqual(expected)
  expect(invalidError).toBeInstanceOf(RangeError)
})

it('preserves legacy RegExp state while validating codes', () => {
  const language = new DisplayNames('en', {type: 'language'})
  const region = new DisplayNames('en', {type: 'region'})
  const script = new DisplayNames('en', {type: 'script'})
  const calendar = new DisplayNames('en', {type: 'calendar'})
  void /probe(.)/.exec('probe!')
  const previous = [RegExp.lastMatch, RegExp.$1]
  language.of('en-Latn-US')
  region.of('us')
  script.of('latn')
  calendar.of('islamic-civil')
  // ECMA-402 §12.5.1 checks grammar and canonicalizes private strings.
  // https://tc39.es/ecma402/#sec-canonicalcodefordisplaynames
  const after = [RegExp.lastMatch, RegExp.$1]
  expect(after).toEqual(previous)
})

describe('.of()', () => {
  describe('with type set to "language"', () => {
    it('accepts case-insensitive language code with region subtag', () => {
      expect(new DisplayNames('zh', {type: 'language'}).of('zh-hANs-sG')).toBe(
        '简体中文（新加坡）'
      )
    })

    it('preserves unrecognized region subtag in language code when fallback option is code', () => {
      expect(
        new DisplayNames('zh', {type: 'language', fallback: 'code'}).of(
          'zh-Hans-Xy'
        )
      ).toBe('简体中文（XY）')
    })

    it('finds the long style language correctly', () => {
      expect(
        new DisplayNames('en', {type: 'language', style: 'long'}).of('en-GB')
      ).toBe('British English')
    })

    it('finds the short style language correctly', () => {
      expect(
        new DisplayNames('en', {type: 'language', style: 'short'}).of('en-GB')
      ).toBe('UK English')
    })

    describe('with languageDisplay set to "dialect"', () => {
      it('finds the style language correctly', () => {
        expect(
          new Intl.DisplayNames('en', {
            type: 'language',
            languageDisplay: 'dialect',
          }).of('en-GB')
        ).toBe('British English')
      })
    })

    describe('with languageDisplay set to "standard"', () => {
      it('finds the long style language correctly', () => {
        expect(
          new DisplayNames('en', {
            type: 'language',
            style: 'long',
            languageDisplay: 'standard',
          }).of('en-GB')
        ).toBe('English (United Kingdom)')
      })

      it('finds the short style language correctly', () => {
        expect(
          new DisplayNames('en', {
            type: 'language',
            style: 'short',
            languageDisplay: 'standard',
          }).of('en-GB')
        ).toBe('English (UK)')
      })
    })

    describe('with fallback set to "none"', () => {
      it('returns undefined when called with language code that has unrecognized region subtag', () => {
        expect(
          new DisplayNames('zh', {type: 'language', fallback: 'none'}).of(
            'zh-Hans-XY'
          )
        ).toBe(undefined)
      })

      it('returns undefined when called with language code that valid region subtag but invalid language subtag', () => {
        expect(
          new DisplayNames('zh', {type: 'language', fallback: 'none'}).of(
            'xx-CN'
          )
        ).toBe(undefined)
      })
    })
  })

  it('accepts case-insensitive currency code', () => {
    expect(
      new DisplayNames('en-US', {type: 'currency', style: 'long'}).of('cNy')
    ).toBe('Chinese Yuan')
  })

  it('uses the registered English name for XAD with fallback disabled', () => {
    const names = new DisplayNames('en', {type: 'currency', fallback: 'none'})
    expect(names.of('XAD')).toBe('Arab Accounting Dinar')
  })

  it('finds script correctly', function () {
    expect(
      new DisplayNames('zh', {type: 'script', fallback: 'code'}).of('arab')
    ).toBe('阿拉伯文')
  })

  // https://github.com/formatjs/formatjs/issues/3387
  describe('GH #3387: calendar type support', () => {
    it('uses BCP 47 calendar identifiers with fallback disabled', () => {
      const dn = new DisplayNames('en', {type: 'calendar', fallback: 'none'})
      expect(dn.of('gregory')).toBe('Gregorian Calendar')
      expect(dn.of('ethioaa')).toBe('Ethiopic Amete Alem Calendar')
      expect(dn.of('ethiopic-amete-alem')).toBe('Ethiopic Amete Alem Calendar')
      expect(dn.of('islamicc')).toBeUndefined()
    })

    it('finds the calendar correctly with long style', () => {
      expect(new DisplayNames('en', {type: 'calendar'}).of('roc')).toBe(
        'Minguo Calendar'
      )
    })

    it('finds calendar names with different styles', () => {
      // Use valid calendar codes (3-8 chars or with hyphens)
      expect(
        new DisplayNames('en', {type: 'calendar', style: 'long'}).of('buddhist')
      ).toBe('Buddhist Calendar')
      // Short and narrow styles fall back to long when not defined
      expect(
        new DisplayNames('en', {type: 'calendar', style: 'short'}).of('chinese')
      ).toBe('Chinese Calendar')
      expect(
        new DisplayNames('en', {type: 'calendar', style: 'narrow'}).of('coptic')
      ).toBe('Coptic Calendar')
    })

    it('finds multiple calendar types with actual values', () => {
      const dn = new DisplayNames('en', {type: 'calendar'})
      expect(dn.of('buddhist')).toBe('Buddhist Calendar')
      expect(dn.of('chinese')).toBe('Chinese Calendar')
      expect(dn.of('hebrew')).toBe('Hebrew Calendar')
      expect(dn.of('islamic')).toBe('Hijri Calendar')
      expect(dn.of('japanese')).toBe('Japanese Calendar')
      expect(dn.of('persian')).toBe('Persian Calendar')
      expect(dn.of('ethiopic')).toBe('Ethiopic Calendar')
      expect(dn.of('coptic')).toBe('Coptic Calendar')
      expect(dn.of('iso8601')).toBe('Gregorian Calendar (ISO 8601 Weeks)')
    })

    it('handles calendar codes with hyphens', () => {
      const dn = new DisplayNames('en', {type: 'calendar'})
      // These have hyphens so they match the pattern [a-z0-9]{3,8}(-[a-z0-9]{3,8})*
      expect(dn.of('islamic-civil')).toBe(
        'Hijri Calendar (tabular, civil epoch)'
      )
      expect(dn.of('ETHIOPIC-AMETE-ALEM')).toBe('Ethiopic Amete Alem Calendar')
    })

    it('handles calendar codes case-insensitively (canonicalizes to lowercase)', () => {
      expect(new DisplayNames('en', {type: 'calendar'}).of('BUDDHIST')).toBe(
        'Buddhist Calendar'
      )
      expect(new DisplayNames('en', {type: 'calendar'}).of('BuDdHiSt')).toBe(
        'Buddhist Calendar'
      )
    })

    it('throws RangeError for invalid calendar code pattern', () => {
      // 'gregorian' is 9 chars without hyphens, violates pattern
      expect(() => {
        new DisplayNames('en', {type: 'calendar'}).of('gregorian')
      }).toThrow(RangeError)
      // 'unknowncalendar' is too long without hyphens
      expect(() => {
        new DisplayNames('en', {type: 'calendar'}).of('unknowncalendar')
      }).toThrow(RangeError)
    })

    it('returns undefined for valid but unknown calendar code with fallback none', () => {
      // 'abc' is valid pattern but no data exists, with fallback='none' returns undefined
      expect(
        new DisplayNames('en', {type: 'calendar', fallback: 'none'}).of('abc')
      ).toBeUndefined()
    })

    it('returns code for unknown calendar with default fallback', () => {
      // Default fallback is 'code', so returns the code itself
      expect(new DisplayNames('en', {type: 'calendar'}).of('abc')).toBe('abc')
    })

    it('returns code with explicit fallback code option', () => {
      expect(
        new DisplayNames('en', {type: 'calendar', fallback: 'code'}).of('xyz')
      ).toBe('xyz')
    })
  })

  // https://github.com/formatjs/formatjs/issues/3387
  describe('GH #3387: dateTimeField type support', () => {
    it('finds the name for "year" correctly', () => {
      expect(new DisplayNames('en', {type: 'dateTimeField'}).of('year')).toBe(
        'year'
      )
    })

    it('finds all valid dateTimeField codes with long style', () => {
      const dn = new DisplayNames('en', {type: 'dateTimeField', style: 'long'})
      expect(dn.of('era')).toBe('era')
      expect(dn.of('year')).toBe('year')
      expect(dn.of('quarter')).toBe('quarter')
      expect(dn.of('month')).toBe('month')
      expect(dn.of('weekOfYear')).toBe('week')
      expect(dn.of('weekday')).toBe('day of the week')
      expect(dn.of('day')).toBe('day')
      expect(dn.of('dayPeriod')).toBe('AM/PM')
      expect(dn.of('hour')).toBe('hour')
      expect(dn.of('minute')).toBe('minute')
      expect(dn.of('second')).toBe('second')
      expect(dn.of('timeZoneName')).toBe('time zone')
    })

    it('finds dateTimeField codes with short style', () => {
      const dn = new DisplayNames('en', {
        type: 'dateTimeField',
        style: 'short',
      })
      expect(dn.of('year')).toBe('yr.')
      expect(dn.of('month')).toBe('mo.')
      expect(dn.of('weekOfYear')).toBe('wk.')
      expect(dn.of('day')).toBe('day')
      expect(dn.of('hour')).toBe('hr.')
      expect(dn.of('minute')).toBe('min.')
      expect(dn.of('second')).toBe('sec.')
      expect(dn.of('timeZoneName')).toBe('zone')
    })

    it('finds dateTimeField codes with narrow style', () => {
      const dn = new DisplayNames('en', {
        type: 'dateTimeField',
        style: 'narrow',
      })
      expect(dn.of('year')).toBe('yr')
      expect(dn.of('month')).toBe('mo')
      expect(dn.of('weekOfYear')).toBe('wk')
      expect(dn.of('day')).toBe('day')
      expect(dn.of('hour')).toBe('hr')
      expect(dn.of('minute')).toBe('min')
      expect(dn.of('second')).toBe('sec')
      expect(dn.of('timeZoneName')).toBe('zone')
    })

    it('throws RangeError for invalid dateTimeField code', () => {
      // Invalid codes throw RangeError per ECMA-402 spec
      expect(() => {
        new DisplayNames('en', {type: 'dateTimeField'}).of('invalidfield')
      }).toThrow(RangeError)
    })

    it('validates all dateTimeField codes from spec', () => {
      const dn = new DisplayNames('en', {type: 'dateTimeField'})
      // All valid codes from IsValidDateTimeFieldCode
      const validCodes = [
        'era',
        'year',
        'quarter',
        'month',
        'weekOfYear',
        'weekday',
        'day',
        'dayPeriod',
        'hour',
        'minute',
        'second',
        'timeZoneName',
      ]
      validCodes.forEach(code => {
        expect(() => dn.of(code)).not.toThrow()
      })
    })
  })
})

describe('.resolvedOptions()', () => {
  describe('option "languageDisplay"', () => {
    it('defaults to "dialect" when the option is omitted and type is "language"', () => {
      expect(
        new DisplayNames('en', {type: 'language'}).resolvedOptions()
          .languageDisplay
      ).toBe('dialect')
    })

    it('omits the property for currency names even when the option was set', () => {
      const result = new DisplayNames('en', {
        type: 'currency',
        languageDisplay: 'standard',
      }).resolvedOptions()
      expect(Object.keys(result)).toEqual([
        'locale',
        'style',
        'type',
        'fallback',
      ])
    })
  })
})

// TODO: add snapshot tests

it('rejects underscore calendar identifiers', () => {
  const names = new DisplayNames('en', {type: 'calendar'})
  expect(() => names.of('islamic_civil')).toThrow(RangeError)
  expect(() => names.of('islamic-civil')).not.toThrow()
})
it('returns canonical codes when display names are missing', () => {
  expect(new DisplayNames('en', {type: 'currency'}).of('zzz')).toBe('ZZZ')
  expect(
    new DisplayNames('en', {type: 'currency', fallback: 'none'}).of('zzz')
  ).toBeUndefined()
})

it.each(['abcde', 'abcdefgh', 'abcde-Latn-US-1996'])(
  'accepts well-formed extended language subtag %s',
  code => {
    expect(new DisplayNames('en', {type: 'language'}).of(code)).toBe(code)
  }
)

it.each(['abcd', 'abcdefghi', 'en-u-ca-gregory'])(
  'rejects code outside unicode_language_id: %s',
  code => {
    expect(() => new DisplayNames('en', {type: 'language'}).of(code)).toThrow(
      RangeError
    )
  }
)

it('rejects trailing line terminators in display-name codes', () => {
  for (const type of ['language', 'region', 'script'] as const) {
    const code = {language: 'en', region: 'US', script: 'Latn'}[type]
    for (const end of ['\n', '\r', '\u2028', '\u2029']) {
      expect(() => new DisplayNames('en', {type}).of(code + end)).toThrow(
        RangeError
      )
    }
  }
})

it('keeps sparse CLDR locales loadable with code/undefined fallback', () => {
  DisplayNames.__addLocaleData(agq)
  expect(new DisplayNames('agq', {type: 'language'}).of('zz')).toBe('zz')
  expect(
    new DisplayNames('agq', {type: 'language', fallback: 'none'}).of('zz')
  ).toBeUndefined()
  expect(new DisplayNames('agq', {type: 'calendar'}).of('gregory')).toBe(
    'gregory'
  )
  expect(new DisplayNames('agq', {type: 'script'}).of('Latn')).toBe('Latn')
})

it('excludes scoped calendar groups from generated display names', () => {
  for (const names of Object.values(en.data.types.calendar)) {
    expect(names).not.toHaveProperty('_core')
    expect(Object.values(names).every(value => typeof value === 'string')).toBe(
      true
    )
  }
})

it('uses its intrinsic prototype for a same-realm primitive NewTarget prototype', () => {
  DisplayNames.__addLocaleData(en)
  const newTarget = function () {}
  Object.defineProperty(newTarget, 'prototype', {value: null})
  const instance = Reflect.construct(
    DisplayNames,
    ['en', {type: 'region'}],
    newTarget
  )
  expect(Object.getPrototypeOf(instance)).toBe(DisplayNames.prototype)
  expect(instance.of('US')).toBe('United States')
})

it.each(['getDefaultLocale', '__defaultLocale'] as const)(
  'keeps locale state private from %s',
  property => {
    const original = Object.getOwnPropertyDescriptor(DisplayNames, property)
    try {
      Object.defineProperty(DisplayNames, property, {
        configurable: true,
        get() {
          throw new Error(`Read public ${property}`)
        },
      })
      DisplayNames.__addLocaleData(en)
      expect(new DisplayNames('en', {type: 'region'}).of('US')).toBe(
        'United States'
      )
    } finally {
      if (original) Object.defineProperty(DisplayNames, property, original)
      else Reflect.deleteProperty(DisplayNames, property)
    }
  }
)
