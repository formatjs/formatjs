import {GetOperands} from '#packages/ecma402-abstract/PluralRules/GetOperands.js'
import '@formatjs/intl-getcanonicallocales/polyfill.js'
import '@formatjs/intl-locale/polyfill.js'
import {PluralRules} from '#packages/intl-pluralrules/index.js'
import {describe, expect, it} from 'vitest'
// @ts-ignore
import ar from '#packages/intl-pluralrules/tests/locale-data/ar.js'
import en from '#packages/intl-pluralrules/tests/locale-data/en.js'
import fr from '#packages/intl-pluralrules/tests/locale-data/fr.js'
import ca from '#packages/intl-pluralrules/tests/locale-data/ca.js'
import cs from '#packages/intl-pluralrules/tests/locale-data/cs.js'
import de from '#packages/intl-pluralrules/tests/locale-data/de.js'
import es from '#packages/intl-pluralrules/tests/locale-data/es.js'
import gl from '#packages/intl-pluralrules/tests/locale-data/gl.js'
import isData from '#packages/intl-pluralrules/tests/locale-data/is.js'
import itData from '#packages/intl-pluralrules/tests/locale-data/it.js'
import lld from '#packages/intl-pluralrules/tests/locale-data/lld.js'
import pl from '#packages/intl-pluralrules/tests/locale-data/pl.js'
import ro from '#packages/intl-pluralrules/tests/locale-data/ro.js'
import ru from '#packages/intl-pluralrules/tests/locale-data/ru.js'
import pt from '#packages/intl-pluralrules/tests/locale-data/pt.js'
import ptPT from '#packages/intl-pluralrules/tests/locale-data/pt-PT.js'
import scn from '#packages/intl-pluralrules/tests/locale-data/scn.js'
import sk from '#packages/intl-pluralrules/tests/locale-data/sk.js'
import sv from '#packages/intl-pluralrules/tests/locale-data/sv.js'
import vec from '#packages/intl-pluralrules/tests/locale-data/vec.js'
import bs from '#packages/intl-pluralrules/tests/locale-data/bs.js'
import lv from '#packages/intl-pluralrules/tests/locale-data/lv.js'
import zh from '#packages/intl-pluralrules/tests/locale-data/zh.js'
PluralRules.__addLocaleData(en, fr, ca, es, itData, lld, pt, ptPT, scn, vec)
PluralRules.__addLocaleData(
  ar,
  bs,
  cs,
  de,
  gl,
  isData,
  lv,
  pl,
  ro,
  ru,
  sk,
  sv,
  zh
)

describe('PluralRules', function () {
  it.each([
    'getDefaultLocale',
    '__defaultLocale',
    'relevantExtensionKeys',
  ] as const)('keeps locale state private from %s', property => {
    const original = Object.getOwnPropertyDescriptor(PluralRules, property)
    try {
      Object.defineProperty(PluralRules, property, {
        configurable: true,
        get() {
          throw new Error(`Read public ${property}`)
        },
      })
      PluralRules.__addLocaleData(en)
      expect(new PluralRules('en').select(1)).toBe('one')
    } finally {
      if (original) Object.defineProperty(PluralRules, property, original)
      else Reflect.deleteProperty(PluralRules, property)
    }
  })

  it('fraction digit limits expose positive zero for negative zero inputs', () => {
    const rules = new PluralRules('en', {
      minimumFractionDigits: -0,
      maximumFractionDigits: -0,
    })
    const {minimumFractionDigits, maximumFractionDigits} =
      rules.resolvedOptions()
    expect(minimumFractionDigits).toBe(0)
    expect(maximumFractionDigits).toBe(0)
  })

  it('reads NewTarget.prototype once and initializes custom receivers', () => {
    const prototype = Object.create(null, {
      constructor: {
        get() {
          throw new Error('Read the receiver constructor')
        },
      },
    })
    let reads = 0
    const newTarget = new Proxy(function () {}, {
      get(target, key) {
        if (key !== 'prototype') return Reflect.get(target, key)
        reads++
        return prototype
      },
    })
    const instance = Reflect.construct(PluralRules, ['en'], newTarget)
    expect(reads).toBe(1)
    expect(Object.getPrototypeOf(instance)).toBe(prototype)
    expect(PluralRules.prototype.select.call(instance, 1)).toBe('one')

    const defaultTarget = function () {}
    Object.defineProperty(defaultTarget, 'prototype', {value: null})
    const defaultInstance = Reflect.construct(
      PluralRules,
      ['en'],
      defaultTarget
    )
    expect(Object.getPrototypeOf(defaultInstance)).toBe(PluralRules.prototype)
  })

  it('requires initialized slots before coercion and accepts changed prototypes', () => {
    const rules = new PluralRules('en')
    const {select, selectRange, resolvedOptions} = PluralRules.prototype
    Object.setPrototypeOf(rules, null)
    expect(select.call(rules, 1)).toBe('one')
    expect(selectRange.call(rules, 1, 2)).toBe('other')
    expect(resolvedOptions.call(rules).locale).toBe('en')

    const impostor = Object.create(PluralRules.prototype)
    const value = {
      valueOf() {
        throw new Error('coerced invalid receiver input')
      },
    }
    expect(() => select.call(impostor, value as unknown as number)).toThrow(
      TypeError
    )
    expect(() =>
      selectRange.call(impostor, value as unknown as number, 2)
    ).toThrow(TypeError)
    expect(() => resolvedOptions.call(impostor)).toThrow(TypeError)
  })

  it('creates own resolved option properties without calling inherited setters', () => {
    const rules = new PluralRules('en')
    const previous = Object.getOwnPropertyDescriptor(
      Object.prototype,
      'pluralCategories'
    )
    let result: Intl.ResolvedPluralRulesOptions
    try {
      Object.defineProperty(Object.prototype, 'pluralCategories', {
        configurable: true,
        set() {
          throw new Error('called inherited pluralCategories setter')
        },
      })
      result = rules.resolvedOptions()
    } finally {
      if (previous)
        Object.defineProperty(Object.prototype, 'pluralCategories', previous)
      else Reflect.deleteProperty(Object.prototype, 'pluralCategories')
    }
    expect(
      Object.getOwnPropertyDescriptor(result, 'pluralCategories')?.value
    ).toEqual(['one', 'other'])
  })

  it('default locale', function () {
    const hostLocale = new Intl.NumberFormat().resolvedOptions().locale
    const [supportedHost] = PluralRules.supportedLocalesOf(hostLocale, {
      localeMatcher: 'lookup',
    })
    const locale = supportedHost ?? 'en'
    const explicit = new PluralRules(locale, {
      localeMatcher: 'lookup',
    })
    const {pluralCategories} = explicit.resolvedOptions()
    const rules = new PluralRules()
    expect(rules.resolvedOptions()).toEqual({
      locale,
      maximumFractionDigits: 3,
      minimumFractionDigits: 0,
      minimumIntegerDigits: 1,
      pluralCategories,
      type: 'cardinal',
      notation: 'standard',
      roundingIncrement: 1,
      roundingMode: 'halfExpand',
      roundingPriority: 'auto',
      trailingZeroDisplay: 'auto',
    })
    expect(rules.select(1)).toBe(explicit.select(1))
    expect(rules.selectRange(1, 2)).toBe(explicit.selectRange(1, 2))
  })
  it('should work for cardinal', function () {
    expect(new PluralRules('en').select(0)).toBe('other')
    expect(new PluralRules('en').select(1)).toBe('one')
    expect(new PluralRules('en').select(2)).toBe('other')
    expect(new PluralRules('en').select(-1)).toBe('one')
    expect(new PluralRules('en').select(-2)).toBe('other')
  })
  it('should deal with en-XX', function () {
    expect(new PluralRules('en-XX').select(0)).toBe('other')
    expect(new PluralRules('en-XX').select(1)).toBe('one')
  })
  it('should deal with en-US', function () {
    expect(new PluralRules('en-US').select(0)).toBe('other')
    expect(new PluralRules('en-US').select(1)).toBe('one')
  })
  it('should not crash for fr', function () {
    expect(new PluralRules('fr').select(1000000)).toBe('many')
  })
  it('should work for ordinal', function () {
    expect(new PluralRules('en', {type: 'ordinal'}).select(0)).toBe('other')
    expect(new PluralRules('en', {type: 'ordinal'}).select(1)).toBe('one')
    expect(new PluralRules('en', {type: 'ordinal'}).select(2)).toBe('two')
    expect(new PluralRules('en', {type: 'ordinal'}).select(3)).toBe('few')
    expect(new PluralRules('en', {type: 'ordinal'}).select(-1)).toBe('one')
    expect(new PluralRules('en', {type: 'ordinal'}).select(-2)).toBe('two')
    expect(new PluralRules('en', {type: 'ordinal'}).select(-3)).toBe('few')
  })
  it('should use visible fraction digits', function () {
    expect(new PluralRules('bs').select(0.1)).toBe('one')
    expect(new PluralRules('bs').select(0.2)).toBe('few')
    expect(new PluralRules('lv').select(0.011)).toBe('one')
    for (const minimumFractionDigits of [22, 100]) {
      const rules = new PluralRules('bs', {minimumFractionDigits})
      expect(rules.select(0.1)).toBe('other')
      expect(rules.selectRange(0.1, 0.1)).toBe('other')
    }
  })
  if ((PluralRules as any).polyfilled) {
    it('should honor minimumFractionDigits', function () {
      expect(
        new PluralRules('en', {minimumFractionDigits: 0} as any).select(1)
      ).toBe('one')
      expect(
        new PluralRules('en', {minimumFractionDigits: 2} as any).select(1)
      ).toBe('other')
    })
  }

  describe('bigint and huge numbers', function () {
    it('should handle bigint values', function () {
      // Cardinal rules with bigint
      expect(new PluralRules('en').select(0n)).toBe('other')
      expect(new PluralRules('en').select(1n)).toBe('one')
      expect(new PluralRules('en').select(2n)).toBe('other')
      expect(new PluralRules('en').select(1000000n)).toBe('other')
    })

    it('should handle bigint ordinals', function () {
      // Ordinal rules with bigint
      expect(new PluralRules('en', {type: 'ordinal'}).select(1n)).toBe('one')
      expect(new PluralRules('en', {type: 'ordinal'}).select(2n)).toBe('two')
      expect(new PluralRules('en', {type: 'ordinal'}).select(3n)).toBe('few')
      expect(new PluralRules('en', {type: 'ordinal'}).select(11n)).toBe('other')
      expect(new PluralRules('en', {type: 'ordinal'}).select(21n)).toBe('one')
      expect(new PluralRules('en', {type: 'ordinal'}).select(22n)).toBe('two')
      expect(new PluralRules('en', {type: 'ordinal'}).select(23n)).toBe('few')
      expect(new PluralRules('en', {type: 'ordinal'}).select(101n)).toBe('one')
      expect(new PluralRules('en', {type: 'ordinal'}).select(102n)).toBe('two')
      expect(new PluralRules('en', {type: 'ordinal'}).select(103n)).toBe('few')
    })

    it('should handle very large bigint values', function () {
      // Test with large numbers beyond Number.MAX_SAFE_INTEGER (9007199254740991)
      const huge = 10000000000000n // 10 trillion
      expect(new PluralRules('en').select(huge)).toBe('other')

      // Test modulo operations still work with large numbers
      expect(new PluralRules('en', {type: 'ordinal'}).select(huge + 1n)).toBe(
        'one'
      )
      expect(new PluralRules('en', {type: 'ordinal'}).select(huge + 2n)).toBe(
        'two'
      )
      expect(new PluralRules('en', {type: 'ordinal'}).select(huge + 3n)).toBe(
        'few'
      )
      expect(new PluralRules('en', {type: 'ordinal'}).select(huge + 11n)).toBe(
        'other'
      )
    })

    it('should handle huge number strings', function () {
      // Test ordinal with large number strings
      expect(
        new PluralRules('en', {type: 'ordinal'}).select('10000000001' as any)
      ).toBe('one')
      expect(
        new PluralRules('en', {type: 'ordinal'}).select('10000000002' as any)
      ).toBe('two')
      expect(
        new PluralRules('en', {type: 'ordinal'}).select('10000000003' as any)
      ).toBe('few')
    })

    it('should handle huge numbers with French million rules', function () {
      // French has special rules for millions: n % 1000000 = 0
      expect(new PluralRules('fr').select(1000000n)).toBe('many')
      expect(new PluralRules('fr').select(2000000n)).toBe('many')
      expect(new PluralRules('fr').select(1000000000n)).toBe('many')
      expect(new PluralRules('fr').select(1000001n)).toBe('other')
    })

    it('should handle negative bigint values', function () {
      expect(new PluralRules('en').select(-1n)).toBe('one')
      expect(new PluralRules('en').select(-2n)).toBe('other')
      expect(new PluralRules('en').select(-1000000n)).toBe('other')
    })

    it('should handle numbers near MAX_SAFE_INTEGER', function () {
      const maxSafe = Number.MAX_SAFE_INTEGER // 9007199254740991
      expect(new PluralRules('en').select(maxSafe)).toBe('other')
      expect(new PluralRules('en').select(maxSafe - 1)).toBe('other')

      // Test ordinal rules still work correctly
      expect(new PluralRules('en', {type: 'ordinal'}).select(maxSafe)).toBe(
        'one'
      ) // ends in 1
      expect(new PluralRules('en', {type: 'ordinal'}).select(maxSafe - 1)).toBe(
        'other'
      ) // ends in 0
    })

    it('should handle Infinity', function () {
      expect(new PluralRules('en').select(Infinity)).toBe('other')
      expect(new PluralRules('en').select(-Infinity)).toBe('other')
    })

    it('should handle very large decimals', function () {
      // Large numbers with decimal parts
      expect(new PluralRules('en').select(1000000.5)).toBe('other')
      expect(new PluralRules('en').select(1000000000000.5)).toBe('other')
    })
  })

  describe('selectRange', function () {
    it('should return plural category for range', function () {
      const pr = new PluralRules('en')
      // English: 1-2 → "other" (ranges default to end category or lookup table)
      expect(pr.selectRange(1, 2)).toBe('other')
      expect(pr.selectRange(0, 1)).toBe('other')
      expect(pr.selectRange(2, 5)).toBe('other')
    })

    it('should return same category when start equals end', function () {
      const pr = new PluralRules('en')
      // When formatted strings are equal, return that category
      expect(pr.selectRange(1, 1)).toBe('one')
      expect(pr.selectRange(2, 2)).toBe('other')
      expect(pr.selectRange(0, 0)).toBe('other')
    })

    it('should handle French plural ranges', function () {
      const pr = new PluralRules('fr')
      // French: "one" to "one" → "one"
      expect(pr.selectRange(0, 0)).toBe('one')
      expect(pr.selectRange(1, 1)).toBe('one')
      // French: "one" to "other" → "other"
      expect(pr.selectRange(0, 2)).toBe('other')
      expect(pr.selectRange(1, 2)).toBe('other')
      // French: "other" to "other" → "other"
      expect(pr.selectRange(2, 3)).toBe('other')
    })

    it('should throw TypeError for undefined arguments', function () {
      const pr = new PluralRules('en')
      expect(() => pr.selectRange(undefined as any, 5)).toThrow(TypeError)
      expect(() => pr.selectRange(1, undefined as any)).toThrow(TypeError)
      expect(() => pr.selectRange(undefined as any, undefined as any)).toThrow(
        TypeError
      )
    })

    it('should throw RangeError for non-finite values', function () {
      const pr = new PluralRules('en')
      expect(pr.selectRange(Infinity, 5)).toBe('other')
      expect(pr.selectRange(1, Infinity)).toBe('other')
      expect(() => pr.selectRange(NaN, 5)).toThrow(RangeError)
      expect(() => pr.selectRange(1, NaN)).toThrow(RangeError)
    })

    it('should handle bigint values', function () {
      // Note: Chrome's native implementation (as of early 2025) has a bug where it doesn't
      // properly handle BigInt for selectRange, throwing "Cannot convert a BigInt value to a number".
      // This is a Chrome bug - the ECMA-402 spec requires BigInt support via ToIntlMathematicalValue.
      // Our polyfill correctly handles BigInt as specified.
      const pr = new PluralRules('en')
      expect(pr.selectRange(BigInt(1), BigInt(2))).toBe('other')
      expect(pr.selectRange(BigInt(0), BigInt(1))).toBe('other')
      expect(pr.selectRange(BigInt(1), BigInt(1))).toBe('one')
    })

    it('should handle ordinal ranges', function () {
      const pr = new PluralRules('en', {type: 'ordinal'})
      // English ordinals: 1st, 2nd, 3rd, etc.
      expect(pr.selectRange(1, 2)).toBeDefined()
      expect(pr.selectRange(1, 1)).toBe('one')
      expect(pr.selectRange(2, 2)).toBe('two')
      expect(pr.selectRange(3, 3)).toBe('few')
    })
  })

  describe('compact notation with c/e operand', function () {
    it('selects French compact categories without NumberFormat locale data', () => {
      const previous = Object.getOwnPropertyDescriptor(
        Intl.NumberFormat,
        'localeData'
      )
      const results: string[] = []
      Object.defineProperty(Intl.NumberFormat, 'localeData', {
        configurable: true,
        get() {
          throw new Error('Ambient NumberFormat data read')
        },
      })
      try {
        for (const compactDisplay of ['short', 'long'] as const) {
          const pr = new PluralRules('fr', {
            notation: 'compact',
            compactDisplay,
          })
          for (const value of [1500000, -1500000, 234500000, 1.2e30]) {
            results.push(pr.select(value))
          }
        }
      } finally {
        if (previous)
          Object.defineProperty(Intl.NumberFormat, 'localeData', previous)
        else
          delete (
            Intl.NumberFormat as typeof Intl.NumberFormat & {
              localeData?: unknown
            }
          ).localeData
      }
      expect(results).toEqual(Array(8).fill('many'))
      expect(new PluralRules('fr').select(1500000)).toBe('other')
    })

    it.each(['short', 'long'] as const)(
      'rounds at the %s compact scale before selecting (#8599)',
      compactDisplay => {
        const options = {notation: 'compact', compactDisplay} as const
        const polish = new PluralRules('pl', options)
        expect(polish.select(1002)).toBe('many')
        expect(polish.select(455403)).toBe('many')
        expect(polish.select(-455403)).toBe('many')
        expect(new PluralRules('ru', options).select(1001)).toBe('many')
        const french = new PluralRules('fr', options)
        expect(french.select(999499)).toBe('other')
        expect(french.select(999999)).toBe('many')
        expect(french.selectRange(999999, 1000000)).toBe('many')
        const ordinal = new PluralRules('en', {...options, type: 'ordinal'})
        expect(ordinal.select(1001)).toBe('other')
      }
    )

    it('keeps digits visible at the requested compact precision', () => {
      const rules = new PluralRules('pl', {
        notation: 'compact',
        maximumFractionDigits: 3,
      })
      expect(rules.select(455403)).toBe('few')
      expect(new PluralRules('pl').select(455403)).toBe('few')
    })

    it('left-shifts rounded compact operands per LDML TR35 §5.1.1', () => {
      // ru: 1200 -> "1,2 тыс." (c=3) -> shifted "1200" (i=1200, v=0) -> many
      expect(new PluralRules('ru', {notation: 'compact'}).select(1200)).toBe(
        'many'
      )
      // ru with maxFD=4: 1001 -> "1,001" (c=3) -> shifted "1001" (i=1001, v=0) -> one
      //                  1234.5 -> "1,2345" (c=3) -> shifted "1234.5" (v=1) -> other
      const ruPrecise = new PluralRules('ru', {
        notation: 'compact',
        maximumFractionDigits: 4,
      })
      expect(ruPrecise.select(1001)).toBe('one')
      expect(ruPrecise.select(1234.5)).toBe('other')
      // cs/sk: unbounded v != 0 -> many; with maxFD=1, 1000.5 -> "1" (c=3) -> shifted "1000" (v=0) -> other
      for (const locale of ['cs', 'sk']) {
        const pr = new PluralRules(locale, {
          notation: 'compact',
          maximumFractionDigits: 1,
        })
        expect(pr.select(1000.5)).toBe('other')
        expect(
          new PluralRules(locale, {
            notation: 'compact',
            minimumFractionDigits: 4,
          }).select(1000)
        ).toBe('many')
      }
      // ar, ro: % rules round at compact scale
      expect(new PluralRules('ar', {notation: 'compact'}).select(1001)).toBe(
        'other'
      )
      expect(new PluralRules('ro', {notation: 'compact'}).select(1001)).toBe(
        'other'
      )
      // sv ordinal: % 10 / % 100 rules round at compact scale
      expect(
        new PluralRules('sv', {notation: 'compact', type: 'ordinal'}).select(
          1001
        )
      ).toBe('other')
      // gl: compactExponents only starts at 10^6 (no thousands pattern)
      expect(new PluralRules('gl', {notation: 'compact'}).select(999999)).toBe(
        'other'
      )
      expect(
        new PluralRules('gl', {notation: 'compact'}).select(999999.6)
      ).toBe('many')
      expect(new PluralRules('gl', {notation: 'compact'}).select(1000000)).toBe(
        'many'
      )
      expect(new PluralRules('gl', {notation: 'compact'}).select(1000)).toBe(
        'other'
      )
      // de: non-compact-sensitive locale omits compactExponents and still selects accurately
      expect(PluralRules.localeData.de.compactExponents).toBeUndefined()
      expect(new PluralRules('de', {notation: 'compact'}).select(1)).toBe('one')
      expect(new PluralRules('de', {notation: 'compact'}).select(1000)).toBe(
        'other'
      )
      expect(new PluralRules('de', {notation: 'compact'}).select(0)).toBe(
        'other'
      )
    })

    it('preserves sign during compact scaling and handles magnitude carry', () => {
      const frCompact = new PluralRules('fr', {notation: 'compact'})
      expect(frCompact.select(0)).toBe('one')
      expect(frCompact.select(999999)).toBe('many')
      expect(frCompact.select(999999999)).toBe('many')
      expect(frCompact.select(1500000)).toBe('many')
      // Directed rounding on negative numbers near the 1M carry boundary
      expect(
        new PluralRules('fr', {
          notation: 'compact',
          roundingMode: 'ceil',
        }).select(-999999)
      ).toBe('other')
      expect(
        new PluralRules('fr', {
          notation: 'compact',
          roundingMode: 'floor',
        }).select(-999999)
      ).toBe('many')
      // Custom minimumSignificantDigits / minimumFractionDigits & roundingIncrement
      expect(
        new PluralRules('fr', {
          notation: 'compact',
          minimumFractionDigits: 2,
          maximumFractionDigits: 2,
        }).select(999999)
      ).toBe('many')
      expect(
        new PluralRules('fr', {
          notation: 'compact',
          minimumSignificantDigits: 3,
          maximumSignificantDigits: 3,
        }).select(999999)
      ).toBe('many')
      expect(
        new PluralRules('fr', {
          notation: 'compact',
          roundingIncrement: 5000,
          minimumFractionDigits: 3,
          maximumFractionDigits: 3,
        }).select(1000000)
      ).toBe('one')
      // es, it, pt carry to 1M -> many
      for (const locale of ['es', 'it', 'pt']) {
        expect(
          new PluralRules(locale, {notation: 'compact'}).select(999999)
        ).toBe('many')
      }
    })

    it('keeps selectRange exponent-aware in compact notation', () => {
      // 1 formats as "1" (exp=0) and 1000 formats as "1" (exp=3): they must NOT
      // compare equal and collapse to start's category ("one").
      const frCompact = new PluralRules('fr', {notation: 'compact'})
      expect(frCompact.selectRange(1, 1000)).toBe('other')
      expect(frCompact.selectRange(0, 1000)).toBe('other')
      expect(frCompact.selectRange(999999, 1000000)).toBe('many')
      expect(
        new PluralRules('en', {notation: 'compact'}).selectRange(1, 1000)
      ).toBe('other')
    })

    it('deduplicates compactExponents to change points', () => {
      expect(PluralRules.localeData.fr.compactExponents?.short).toEqual({
        3: 3,
        6: 6,
        9: 9,
        12: 12,
      })
      expect(PluralRules.localeData.gl.compactExponents?.short).toEqual({
        6: 6,
        12: 12,
      })
    })

    it('uses the rounded decimal magnitude for compact selection', () => {
      const pr = new PluralRules('fr', {
        notation: 'compact',
        maximumSignificantDigits: 2,
      })
      expect(pr.select(999999)).toBe('many')
      expect(pr.select(1000)).toBe('other')
      expect(pr.select(1200)).toBe('other')
      expect(
        new PluralRules('fr', {
          notation: 'compact',
          minimumIntegerDigits: 12,
        }).select(1200)
      ).toBe('other')
    })

    it('should handle exact millions without compact notation', function () {
      const pr = new PluralRules('fr') // No compact notation

      // French: i = 1,000,000 (divisible by 1M, no exponent, c/e=0) → many
      // Rule: e = 0 and i != 0 and i % 1000000 = 0 and v = 0
      expect(pr.select(1000000)).toBe('many')
      expect(pr.select(2000000)).toBe('many')

      // But 1,284,043 (not divisible by 1M) → other
      expect(pr.select(1284043)).toBe('other')
    })

    it('should work with all compact-requiring locales', function () {
      // Test each of the 9 locales that use c/e operands
      const locales = [
        'ca',
        'es',
        'fr',
        'it',
        'lld',
        'pt',
        'pt-PT',
        'scn',
        'vec',
      ]

      for (const locale of locales) {
        const pr = new PluralRules(locale, {notation: 'compact'})
        expect(pr.resolvedOptions().locale).toBe(locale)
        // Exercise each locale's generated compact data.
        expect(() => pr.select(1000000)).not.toThrow()
        expect(() => pr.select(1200)).not.toThrow()
        // Should return valid plural categories
        const result1 = pr.select(1000000)
        const result2 = pr.select(1200)
        expect(['zero', 'one', 'two', 'few', 'many', 'other']).toContain(
          result1
        )
        expect(['zero', 'one', 'two', 'few', 'many', 'other']).toContain(
          result2
        )
      }
    })

    it('should default to standard notation (c/e=0)', function () {
      const pr = new PluralRules('fr') // No notation option
      // Should behave identically to {notation: 'standard'}
      const prStandard = new PluralRules('fr', {notation: 'standard'})

      expect(pr.select(1000000)).toBe(prStandard.select(1000000))
      expect(pr.select(1200)).toBe(prStandard.select(1200))
    })

    it('should accept compactDisplay option', function () {
      const prShort = new PluralRules('fr', {
        notation: 'compact',
        compactDisplay: 'short',
      })
      const prLong = new PluralRules('fr', {
        notation: 'compact',
        compactDisplay: 'long',
      })

      // Both widths use their own generated compact data.
      expect(() => prShort.select(1000000)).not.toThrow()
      expect(() => prLong.select(1000000)).not.toThrow()
      // Both should return valid plural categories
      expect(['zero', 'one', 'two', 'few', 'many', 'other']).toContain(
        prShort.select(1000000)
      )
      expect(['zero', 'one', 'two', 'few', 'many', 'other']).toContain(
        prLong.select(1000000)
      )
    })
  })
})

it('preserves plural operands above Number.MAX_SAFE_INTEGER', () => {
  expect(GetOperands('9007199254740993').IntegerDigits).toBe('9007199254740993')
})

it('reads notation and compactDisplay before digit options', () => {
  const reads: string[] = []
  new PluralRules(
    'en',
    new Proxy(
      {},
      {
        get(_target, key) {
          reads.push(String(key))
          return undefined
        },
      }
    )
  )
  expect(reads.slice(0, 5)).toEqual([
    'localeMatcher',
    'type',
    'notation',
    'compactDisplay',
    'minimumIntegerDigits',
  ])
  for (const notation of [
    'standard',
    'scientific',
    'engineering',
    'compact',
  ] as const) {
    expect(
      () => new PluralRules('en', {notation, compactDisplay: 'invalid' as any})
    ).toThrow(RangeError)
    const result = new PluralRules('en', {notation}).resolvedOptions() as any
    expect(result.notation).toBe(notation)
    expect('compactDisplay' in result).toBe(notation === 'compact')
  }
})
it('reports compact digit defaults, rounding settings, and ordered categories', () => {
  const compact = new PluralRules('en', {
    notation: 'compact',
    compactDisplay: 'long',
  }).resolvedOptions() as any
  expect(Object.getPrototypeOf(compact)).toBe(Object.prototype)
  expect(Object.keys(compact)).toEqual([
    'locale',
    'type',
    'notation',
    'compactDisplay',
    'minimumIntegerDigits',
    'minimumFractionDigits',
    'maximumFractionDigits',
    'minimumSignificantDigits',
    'maximumSignificantDigits',
    'pluralCategories',
    'roundingIncrement',
    'roundingMode',
    'roundingPriority',
    'trailingZeroDisplay',
  ])
  expect(compact).toMatchObject({
    compactDisplay: 'long',
    minimumFractionDigits: 0,
    maximumFractionDigits: 0,
    minimumSignificantDigits: 1,
    maximumSignificantDigits: 2,
    roundingPriority: 'morePrecision',
  })
  expect(
    new PluralRules('en', {type: 'ordinal'}).resolvedOptions().pluralCategories
  ).toEqual(['one', 'two', 'few', 'other'])
  const options = {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
    roundingIncrement: 5,
    roundingMode: 'ceil',
    trailingZeroDisplay: 'stripIfInteger',
  } as const
  expect(new PluralRules('en', options).resolvedOptions()).toMatchObject(
    options
  )
})
it('inherits Object.prototype.toString and accepts a missing select value', () => {
  const rules = new PluralRules('en')
  // ECMA-402 §17.3.5 provides a tag for the inherited Object.prototype method.
  // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype-%symbol.tostringtag%
  expect(PluralRules.prototype.toString).toBe(Object.prototype.toString)
  expect(rules.toString()).toBe('[object Intl.PluralRules]')
  expect(rules.select()).toBe('other')
})

it.each([
  [
    '20',
    'many',
    () => new PluralRules('fr', {notation: 'compact'}).select(1.2e20),
  ],
  [
    'one_two',
    'two',
    () => new PluralRules('en', {type: 'ordinal'}).selectRange(1, 2),
  ],
] as const)(
  'ignores inherited %s in plural data tables',
  (key, expected, select) => {
    const original = Object.getOwnPropertyDescriptor(Object.prototype, key)
    let actual: string
    try {
      Object.defineProperty(Object.prototype, key, {
        configurable: true,
        enumerable: true,
        get() {
          throw new Error('Read an inherited plural data field')
        },
      })
      actual = select()
    } finally {
      if (original) Object.defineProperty(Object.prototype, key, original)
      else Reflect.deleteProperty(Object.prototype, key)
    }
    expect(actual!).toBe(expected)
  }
)

it('preserves RegExp state when Icelandic rules trim trailing zeros', () => {
  const rules = new PluralRules('is', {minimumFractionDigits: 3})
  void /probe(.)/.exec('probe!')
  const before = [RegExp.lastMatch, RegExp.$1]
  const categories = [rules.select('1.10'), rules.select('1.110')]
  const after = [RegExp.lastMatch, RegExp.$1]
  // ECMA-402 §17.5.2 steps 4–10 derive categories from the rounded string.
  // https://tc39.es/ecma402/#sec-resolveplural
  expect(categories).toEqual(['one', 'other'])
  expect(after).toEqual(before)
})

it('preserves RegExp state when English ordinals check for fractions', () => {
  const rules = new PluralRules('en', {type: 'ordinal'})
  void /probe(.)/.exec('probe!')
  const before = [RegExp.lastMatch, RegExp.$1]
  const category = rules.select('1.2')
  const regexState = [RegExp.lastMatch, RegExp.$1]
  expect(category).toBe('other')
  expect(regexState).toEqual(before)
})

it('selects exact ordinals without calling public String methods', () => {
  const rules = new PluralRules('en', {type: 'ordinal'})
  const split = String.prototype.split
  const charCodeAt = String.prototype.charCodeAt
  const unexpectedCall = () => {
    throw new Error('Called a public String method')
  }
  let categories: string[]
  try {
    String.prototype.split = unexpectedCall
    String.prototype.charCodeAt = unexpectedCall
    categories = [rules.select('9007199254740993'), rules.select('1.2')]
  } finally {
    String.prototype.split = split
    String.prototype.charCodeAt = charCodeAt
  }
  expect(categories).toEqual(['few', 'other'])
})

it('accepts infinite range endpoints but still rejects NaN', () => {
  const rules = new PluralRules('en')
  for (const infinity of [-Infinity, Infinity]) {
    expect(rules.selectRange(infinity, infinity)).toBe('other')
    expect(rules.selectRange(infinity, 2)).toBe('other')
    expect(rules.selectRange(2, infinity)).toBe('other')
  }
  expect(() => rules.selectRange(NaN, 2)).toThrow(RangeError)
  expect(() => rules.selectRange(2, NaN)).toThrow(RangeError)
})

it('parses StringNumericLiteral before exact mathematical rounding', () => {
  const french = new PluralRules('fr')
  for (const value of ['.', '--1', '1e3junk', '+0x1', '1e9999'])
    expect(french.select(value as any), value).toBe('other')
  const ordinal = new PluralRules('en', {type: 'ordinal'})
  expect(ordinal.select('0x20000000000001' as any)).toBe('few')
  expect(ordinal.select('0xDEAD1' as any)).toBe('one')
  const ceil = new PluralRules('en', {
    roundingMode: 'ceil',
    maximumFractionDigits: 0,
  })
  expect(ceil.select('1e-9999' as any)).toBe('other')
  expect(french.select(' \uFEFF ' as any)).toBe('one')
})

describe('Keep trailing zeros', () => {
  it.each([
    [1, 'one'],
    [1n, 'one'],
    ['1', 'one'],
    ['1.0', 'other'],
    ['001.00', 'other'],
    ['1.00e1', 'other'],
    ['10e-1', 'other'],
    ['1.00e0', 'other'],
    ['0x1', 'one'],
    ['1e-9999', 'other'],
  ] as const)('selects %s', (value, expected) => {
    expect(new PluralRules('en').select(value)).toBe(expected)
  })
  it('strip modes and minima control visible plural operands', () => {
    expect(
      new PluralRules('en', {trailingZeroDisplay: 'stripToMinimum'}).select(
        '1.00'
      )
    ).toBe('one')
    expect(
      new PluralRules('en', {trailingZeroDisplay: 'stripIfInteger'}).select(
        '1.00'
      )
    ).toBe('one')
    expect(
      new PluralRules('en', {
        minimumFractionDigits: 2,
        trailingZeroDisplay: 'stripToMinimum',
      }).select('1.00')
    ).toBe('other')
    expect(
      new PluralRules('en', {
        trailingZeroDisplay: 'stripToMinimum',
      }).resolvedOptions().trailingZeroDisplay
    ).toBe('stripToMinimum')
  })
  it('range identity includes source precision', () => {
    const keep = new PluralRules('en')
    expect(keep.selectRange('1', '1')).toBe('one')
    expect(keep.selectRange('1', '1.0')).toBe('other')
    expect(keep.selectRange('1.0', '1.0')).toBe('other')
    expect(
      new PluralRules('en', {
        trailingZeroDisplay: 'stripToMinimum',
      }).selectRange('1', '1.0')
    ).toBe('one')
  })
  it('GH #8512: best fit resolves script/region variants to the language data file and agrees with supportedLocalesOf', () => {
    const zhTags = ['zh-TW', 'zh-Hant', 'zh-HK', 'zh-MO', 'zh-CN']
    expect(PluralRules.supportedLocalesOf(zhTags)).toEqual(zhTags)
    for (const tag of zhTags) {
      const rules = new PluralRules(tag)
      expect(rules.resolvedOptions().locale).toBe('zh')
      expect(rules.select(1)).toBe('other')
    }
    expect(PluralRules.supportedLocalesOf(['bs-Cyrl'])).toEqual(['bs-Cyrl'])
    const bsCyrl = new PluralRules('bs-Cyrl')
    expect(bsCyrl.resolvedOptions().locale).toBe('bs')
    expect(bsCyrl.select(21)).toBe('one')
    expect(bsCyrl.select(2)).toBe('few')
  })
})
