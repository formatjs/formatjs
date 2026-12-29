/* eslint-disable @typescript-eslint/camelcase */
import {describe, it, expect, beforeEach, afterEach, vi} from 'vitest'
import {formatPlural as formatPluralFn} from '#packages/intl/plural'

import {
  type FormatPluralOptions,
  type IntlFormatters,
  type IntlConfig,
} from '#packages/intl/types'

describe('format API', () => {
  const {NODE_ENV} = process.env

  let config: IntlConfig<any>

  let getPluralRules: any
  beforeEach(() => {
    config = {
      locale: 'en',

      messages: {},

      defaultLocale: 'en',
      defaultFormats: {},

      onError: vi.fn(),
    }

    getPluralRules = vi
      .fn()
      .mockImplementation((...args) => new Intl.PluralRules(...args))
  })

  afterEach(() => {
    process.env.NODE_ENV = NODE_ENV
  })

  describe('formatPlural()', () => {
    let pf: Intl.PluralRules
    let formatPlural: IntlFormatters['formatPlural']

    beforeEach(() => {
      pf = new Intl.PluralRules(config.locale)
      // @ts-ignore
      formatPlural = formatPluralFn.bind(null, config, getPluralRules)
    })

    it('should warn for invalid opt', function () {
      // @ts-ignore
      expect(formatPlural(0, {type: 'invalid'})).toBe('other')
      expect(config.onError).toHaveBeenCalledTimes(1)
    })

    it('formats falsy values', () => {
      // @ts-ignore
      expect(formatPlural(undefined)).toBe(pf.select(undefined))

      // @ts-ignore
      expect(formatPlural(false)).toBe(pf.select(false))

      // @ts-ignore
      expect(formatPlural(null)).toBe(pf.select(null))

      // @ts-ignore
      expect(formatPlural(NaN)).toBe(pf.select(NaN))

      // @ts-ignore
      expect(formatPlural('')).toBe(pf.select(''))
      expect(formatPlural(0)).toBe(pf.select(0))
    })

    it('formats integer values', () => {
      expect(formatPlural(0)).toBe(pf.select(0))
      expect(formatPlural(1)).toBe(pf.select(1))
      expect(formatPlural(2)).toBe(pf.select(2))
    })

    it('formats decimal values', () => {
      expect(formatPlural(0.1)).toBe(pf.select(0.1))
      expect(formatPlural(1.0)).toBe(pf.select(1.0))
      expect(formatPlural(1.1)).toBe(pf.select(1.1))
    })

    it('formats string values parsed as numbers', () => {
      expect(Number('0')).toBe(0)

      // @ts-ignore
      expect(formatPlural('0')).toBe(pf.select('0'))
      expect(Number('1')).toBe(1)

      // @ts-ignore
      expect(formatPlural('1')).toBe(pf.select('1'))

      expect(Number('0.1')).toBe(0.1)

      // @ts-ignore
      expect(formatPlural('0.1')).toBe(pf.select('0.1'))
      expect(Number('1.0')).toBe(1.0)

      // @ts-ignore
      expect(formatPlural('1.0')).toBe(pf.select('1.0'))
    })

    describe('options', () => {
      it('accepts empty options', () => {
        expect(formatPlural(0, {})).toBe(pf.select(0))
      })

      it('accepts valid IntlPluralFormat options', () => {
        expect(() => formatPlural(22, {type: 'ordinal'})).not.toThrow()
      })

      it.each([
        ['en', 1, {minimumFractionDigits: 1}, 'other'],
        ['en', 1.2, {maximumFractionDigits: 0}, 'one'],
        ['en', 1, {minimumSignificantDigits: 2}, 'other'],
        ['en', 1.2, {maximumSignificantDigits: 1}, 'one'],
        ['cs', 5, {minimumFractionDigits: 1}, 'many'],
        ['en', 1.9, {maximumFractionDigits: 0, roundingMode: 'trunc'}, 'one'],
        [
          'en',
          1,
          {minimumFractionDigits: 1, trailingZeroDisplay: 'stripIfInteger'},
          'one',
        ],
      ] as Array<[string, number, FormatPluralOptions, string]>)(
        'selects the category of the formatted number: %s %d %o',
        (locale, value, opts, category) => {
          config.locale = locale
          expect(formatPlural(value, opts)).toBe(category)
        }
      )

      it('passes compact notation to Intl.PluralRules', () => {
        const opts = {notation: 'compact', compactDisplay: 'long'} as const
        formatPlural(1, opts)
        expect(getPluralRules).toHaveBeenCalledWith('en', opts)
      })

      it('passes minimumIntegerDigits to Intl.PluralRules', () => {
        formatPlural(1, {minimumIntegerDigits: 2})
        expect(getPluralRules).toHaveBeenCalledWith('en', {
          minimumIntegerDigits: 2,
        })
      })

      describe('ordinals', () => {
        it('formats using ordinal plural rules', () => {
          const opts = {type: 'ordinal'} as Intl.PluralRulesOptions
          pf = new Intl.PluralRules(config.locale, opts)

          expect(formatPlural(22, opts)).toBe(pf.select(22))
        })
      })
    })
  })
})
