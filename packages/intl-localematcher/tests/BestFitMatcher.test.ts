import {BestFitMatcher} from '#packages/intl-localematcher/abstract/BestFitMatcher.js'
import {FilterLocales} from '#packages/intl-localematcher/abstract/LookupSupportedLocales.js'
import {expect, test} from 'vitest'
test('BestFitMatcher', function () {
  expect(BestFitMatcher(['fr', 'en'], ['fr-XX', 'en'], () => 'en')).toEqual({
    locale: 'fr',
  })
})

test('BestFitMatcher zh-TW', function () {
  expect(BestFitMatcher(['zh', 'zh-Hant'], ['zh-TW'], () => 'en')).toEqual({
    locale: 'zh-Hant',
  })
})

test('BestFitMatcher en', function () {
  expect(BestFitMatcher(['en', 'und'], ['en'], () => 'en')).toEqual({
    locale: 'en',
  })
})

test('BestFitMatcher extension', function () {
  expect(BestFitMatcher(['th'], ['th-u-ca-gregory'], () => 'en')).toEqual({
    locale: 'th',
    extension: '-u-ca-gregory',
  })
})

test('GH #4272', function () {
  expect(BestFitMatcher(['fr', 'en'], ['es'], () => 'en')).toEqual({
    locale: 'en',
  })

  expect(BestFitMatcher(['en', 'fr', 'en'], ['es'], () => 'fr')).toEqual({
    locale: 'fr',
  })
})

test('GH #4258', function () {
  expect(
    BestFitMatcher(['en', 'en-US', 'fr-FR'], ['de-DE', 'fr'], () => 'en-US')
  ).toEqual({
    locale: 'fr-FR',
  })
})

test('GH #4237', function () {
  expect(
    BestFitMatcher(
      ['en-US', 'nl-NL', 'nl'],
      ['en-GB', 'en-US', 'en'],
      () => 'en-US'
    )
  ).toEqual({
    locale: 'en-US',
  })
})

test('bestFitMatcher testing $cnsar: zh-HK', function () {
  // zh-HK should match zh-MO via CLDR $cnsar region group (distance 40)
  // which is closer than zh-Hant (distance 50)
  expect(BestFitMatcher(['zh-Hant', 'zh-MO'], ['zh-HK'], () => 'en')).toEqual({
    locale: 'zh-MO',
  })
})

test('bestFitMatcher testing $enUS: en-CA', function () {
  expect(BestFitMatcher(['en-GB', 'en-US'], ['en-CA'], () => 'en-US')).toEqual({
    locale: 'en-US',
  })
})

test('bestFitMatcher testing $americas: es-KY', function () {
  // es-KY (Americas) should match es-419 (distance 39) over es (distance 49)
  // via CLDR $americas paradigm locale rules
  expect(BestFitMatcher(['es', 'en', 'es-419'], ['es-KY'], () => 'en')).toEqual(
    {
      locale: 'es-419',
    }
  )
})

test('respects Unicode extension boundaries', () => {
  for (const [tag, extension] of [
    ['de-x-u-co-phonebk', undefined],
    ['de-u-co-phonebk-x-private', '-u-co-phonebk'],
    ['de-t-en-u-co-phonebk-x-u-kn', '-u-co-phonebk'],
  ]) {
    expect(BestFitMatcher(['de'], [tag!], () => 'en')).toEqual({
      locale: 'de',
      ...(extension ? {extension} : {}),
    })
  }
})

test('first equivalent request keeps its Unicode extension', () => {
  expect(
    BestFitMatcher(['de'], ['de-u-co-phonebk', 'de-u-co-emoji'], () => 'en')
  ).toEqual({
    locale: 'de',
    extension: '-u-co-phonebk',
  })
})

test('GH #8512: falls back to ordinary prefix match when distance matching rejects the only language file', () => {
  const cases: Array<[string[], string, string]> = [
    [['en', 'zh'], 'zh-TW', 'zh'],
    [['en', 'zh'], 'zh-Hant', 'zh'],
    [['en', 'zh'], 'zh-HK', 'zh'],
    [['en', 'zh'], 'zh-MO', 'zh'],
    [['en', 'zh'], 'zh-CN', 'zh'],
    [['en', 'pa'], 'pa-Arab', 'pa'],
    [['en', 'uz'], 'uz-Cyrl', 'uz'],
    [['en', 'bs'], 'bs-Cyrl', 'bs'],
    [['en', 'az'], 'az-IR', 'az'],
    [['en', 'ha'], 'ha-SD', 'ha'],
  ]
  for (const [available, requested, expected] of cases) {
    expect(BestFitMatcher(available, [requested], () => 'en-US')).toEqual({
      locale: expected,
    })
    expect(FilterLocales(available, [requested], 'best fit')).toEqual([
      requested,
    ])
  }
})

test('GH #8512: prefers closer script match over prefix fallback when available', () => {
  expect(
    BestFitMatcher(['en', 'zh', 'zh-Hant'], ['zh-TW'], () => 'en-US')
  ).toEqual({
    locale: 'zh-Hant',
  })
  expect(
    BestFitMatcher(['en', 'zh', 'zh-Hant'], ['zh-HK'], () => 'en-US')
  ).toEqual({
    locale: 'zh-Hant',
  })
})

test('GH #8512: preserves Unicode extension on prefix fallback', () => {
  expect(
    BestFitMatcher(['en', 'zh'], ['zh-TW-u-nu-hanidec'], () => 'en-US')
  ).toEqual({
    locale: 'zh',
    extension: '-u-nu-hanidec',
  })
  expect(
    BestFitMatcher(
      ['en', 'zh'],
      ['zh-TW-u-nu-hanidec', 'zh-TW-u-nu-latn'],
      () => 'en-US'
    )
  ).toEqual({
    locale: 'zh',
    extension: '-u-nu-hanidec',
  })
})

test('GH #8512: keeps pseudolocales isolated on prefix fallback', () => {
  expect(BestFitMatcher(['en', 'zh'], ['en-XA'], () => 'zh')).toEqual({
    locale: 'zh',
  })
  expect(BestFitMatcher(['en', 'zh'], ['zh-TW-psaccent'], () => 'en')).toEqual({
    locale: 'en',
  })
  expect(
    BestFitMatcher(['en', 'zh'], ['zh-TW-x-psaccent'], () => 'en')
  ).toEqual({
    locale: 'zh',
  })
})
