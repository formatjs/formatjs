import {LocaleMatcher, match} from '#packages/intl-localematcher/index.js'
import {describe, expect, test} from 'vitest'

describe('Intl.LocaleMatcher examples from the proposal', () => {
  test('README quick start: match selects one resource', () => {
    const available = ['fr', 'en']
    const matcher = new LocaleMatcher(available, {algorithm: 'lookup'})

    expect(matcher.match(['fr-CA', 'en'])).toEqual({
      locale: 'fr',
      requestedLocale: 'fr-CA',
    })
    expect(matcher.match(['ja'])).toEqual(undefined)
    expect(matcher.match(['fr-CA', 'en'])?.locale ?? 'en').toBe('fr')
  })

  test('README regional example: matchAll versus filter', () => {
    const regional = new LocaleMatcher(['fr', 'en', 'fr-CA'], {
      algorithm: 'lookup',
    })

    expect(regional.matchAll(['fr-CA'])).toEqual([
      {locale: 'fr-CA', requestedLocale: 'fr-CA'},
    ])
    expect(regional.filter(['fr-CA'])).toEqual([
      {locale: 'fr', requestedLocale: 'fr-CA'},
      {locale: 'fr-CA', requestedLocale: 'fr-CA'},
    ])
  })

  test('DESIGN: one winner per request with a deduplicated first result', () => {
    const matcher = new LocaleMatcher(['fr', 'en', 'fr-CA'], {
      algorithm: 'lookup',
    })

    expect(matcher.matchAll(['fr-BE', 'fr-CH'])).toEqual([
      {locale: 'fr', requestedLocale: 'fr-BE'},
    ])
  })

  test('DESIGN: chained negotiation keeps the original requests', () => {
    const requested = ['de-CH-u-hc-h23', 'fr-CH']
    const translations = new LocaleMatcher(['de', 'fr'], {algorithm: 'lookup'})
    const dates = new LocaleMatcher(['fr-CH', 'en'], {algorithm: 'lookup'})

    const translation = translations.match(requested)
    expect(translation).toEqual({
      locale: 'de',
      requestedLocale: 'de-CH-u-hc-h23',
    })
    expect(dates.match([translation!.locale])).toEqual(undefined)
    expect(dates.match(requested)).toEqual({
      locale: 'fr-CH',
      requestedLocale: 'fr-CH',
    })
  })

  test('DESIGN: requested extensions stay on requestedLocale', () => {
    const matcher = new LocaleMatcher(['de'], {algorithm: 'lookup'})

    expect(matcher.match(['de-AT-u-ca-buddhist'])).toEqual({
      locale: 'de',
      requestedLocale: 'de-AT-u-ca-buddhist',
    })
  })

  test('DESIGN open question: matchAll drops a repeated resource', () => {
    const matcher = new LocaleMatcher(['en'], {algorithm: 'lookup'})

    expect(matcher.matchAll(['en-US', 'en-GB'])).toEqual([
      {locale: 'en', requestedLocale: 'en-US'},
    ])
    expect(matcher.filter(['en-US', 'en-GB'])).toEqual([
      {locale: 'en', requestedLocale: 'en-US'},
    ])
  })
})

describe('selection semantics', () => {
  test('lookup filters by prefix in one direction only', () => {
    expect(
      new LocaleMatcher(['fr'], {algorithm: 'lookup'}).match(['fr-CA'])
    ).toEqual({locale: 'fr', requestedLocale: 'fr-CA'})
    expect(
      new LocaleMatcher(['fr-CA'], {algorithm: 'lookup'}).match(['fr'])
    ).toEqual(undefined)
  })

  test('requests are canonicalized before matching', () => {
    const matcher = new LocaleMatcher(['en', 'fr'], {algorithm: 'lookup'})

    expect(matcher.match(['FR-ca'])).toEqual({
      locale: 'fr',
      requestedLocale: 'fr-CA',
    })
  })

  test('available locales are canonicalized once at construction', () => {
    const matcher = new LocaleMatcher(['iw', 'en'], {algorithm: 'lookup'})

    expect(matcher.match(['he-IL'])).toEqual({
      locale: 'he',
      requestedLocale: 'he-IL',
    })
  })

  test('filter groups resources by their earliest accepting request', () => {
    const matcher = new LocaleMatcher(['fr', 'en', 'fr-CA'], {
      algorithm: 'lookup',
    })

    expect(matcher.filter(['en-GB', 'fr-CA'])).toEqual([
      {locale: 'en', requestedLocale: 'en-GB'},
      {locale: 'fr', requestedLocale: 'fr-CA'},
      {locale: 'fr-CA', requestedLocale: 'fr-CA'},
    ])
  })

  test('empty inputs return undefined or fresh empty arrays', () => {
    const matcher = new LocaleMatcher(['fr'], {algorithm: 'lookup'})
    const empty = new LocaleMatcher([], {algorithm: 'lookup'})

    expect(matcher.match([])).toEqual(undefined)
    expect(empty.match(['fr'])).toEqual(undefined)
    expect(matcher.matchAll([])).toEqual([])
    expect(matcher.filter([])).toEqual([])
    const first = matcher.matchAll([])
    expect(matcher.matchAll([])).not.toBe(first)
  })

  test('best fit is the default algorithm and reports a real resource', () => {
    const matcher = new LocaleMatcher(['en-US', 'fr-FR'])

    expect(matcher.match(['fr-CA'])).toEqual({
      locale: 'fr-FR',
      requestedLocale: 'fr-CA',
    })
    expect(matcher.matchAll(['fr-CA', 'en-GB'])).toEqual([
      {locale: 'fr-FR', requestedLocale: 'fr-CA'},
      {locale: 'en-US', requestedLocale: 'en-GB'},
    ])
  })

  test('best fit does not supply a default locale', () => {
    expect(match(['ja'], ['en'], 'en')).toBe('en')
    expect(
      new LocaleMatcher(['en'], {algorithm: 'lookup'}).match(['ja'])
    ).toBeUndefined()
  })
})

describe('constructor', () => {
  test('requires new', () => {
    expect(() => (LocaleMatcher as any)(['en'])).toThrow(TypeError)
  })

  test('rejects available Unicode locale extensions', () => {
    expect(() => new LocaleMatcher(['en', 'fr-u-ca-gregory'])).toThrow(
      RangeError
    )
  })

  test('rejects null options and unknown algorithms', () => {
    expect(() => new LocaleMatcher(['en'], null as any)).toThrow(TypeError)
    expect(
      () => new LocaleMatcher(['en'], {algorithm: 'bestfit' as any})
    ).toThrow(RangeError)
  })

  test('canonicalizes, deduplicates and snapshots the available list', () => {
    const available = ['iw', 'he', 'en']
    let reads = 0
    const options = {
      get algorithm() {
        reads++
        return 'lookup' as const
      },
    }
    const matcher = new LocaleMatcher(available, options)
    available.push('ja')

    expect(reads).toBe(1)
    expect(matcher.matchAll(['he-IL', 'en', 'ja'])).toEqual([
      {locale: 'he', requestedLocale: 'he-IL'},
      {locale: 'en', requestedLocale: 'en'},
    ])
  })

  test('supports subclassing through newTarget', () => {
    class Custom extends LocaleMatcher {}
    const matcher = new Custom(['fr'], {algorithm: 'lookup'})

    expect(matcher).toBeInstanceOf(Custom)
    expect(matcher.match(['fr-CA'])).toEqual({
      locale: 'fr',
      requestedLocale: 'fr-CA',
    })
  })

  test('has the proposal shape', () => {
    expect(LocaleMatcher.length).toBe(1)
    expect(LocaleMatcher.prototype.match.length).toBe(1)
    expect(LocaleMatcher.prototype.matchAll.length).toBe(1)
    expect(LocaleMatcher.prototype.filter.length).toBe(1)
    expect(Object.prototype.toString.call(new LocaleMatcher(['en']))).toBe(
      '[object Intl.LocaleMatcher]'
    )
    expect(Object.getPrototypeOf(LocaleMatcher.prototype)).toBe(
      Object.prototype
    )
  })

  test('methods brand-check their receiver', () => {
    const {match: matchMethod} = LocaleMatcher.prototype

    expect(() => matchMethod.call({}, ['en'])).toThrow(TypeError)
    expect(() => matchMethod.call(undefined, ['en'])).toThrow(TypeError)
  })
})

describe('match results', () => {
  test('are fresh ordinary objects with enumerable string fields', () => {
    const matcher = new LocaleMatcher(['fr'], {algorithm: 'lookup'})
    const first = matcher.match(['fr-CA'])!
    const second = matcher.match(['fr-CA'])!

    expect(first).not.toBe(second)
    expect(Object.keys(first)).toEqual(['locale', 'requestedLocale'])
    expect(Object.getPrototypeOf(first)).toBe(Object.prototype)
    expect(Object.getOwnPropertyDescriptor(first, 'locale')).toEqual({
      value: 'fr',
      writable: true,
      enumerable: true,
      configurable: true,
    })
  })
})
