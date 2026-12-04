import {
  canonicalCache,
  distanceCache,
  findBestMatch,
  findMatchingDistance,
  MAX_CACHED_DISTANCES,
  MAX_CACHED_KEY_LENGTH,
  MAX_CACHED_MATCHES,
  MAX_CACHED_TAGS,
  maximalCache,
  prepare,
} from '#packages/intl-localematcher/abstract/utils.js'
import {match} from '#packages/intl-localematcher/index.js'
import {expect, test} from 'vitest'
test.each([
  ['es-CO', 'es', 5],
  ['es-CO', 'es-419', 4],
  ['en-US', 'en-US', 0],
  ['en-US', 'en', 0.125],
  ['zh-TW', 'zh-Hant', 0.375],
  ['zh-HK', 'zh-NO', 54],
  ['zh-HK', 'zh-Hant', 5],
  ['vi', 'fr', 84],
  ['es', 'fr', 84],
  ['fr', 'fr', 0],
  ['br', 'fr', 20],
  ['fr', 'br', 80],
  ['sr-Latn-BA', 'sr-Latn-RS', 4],
  ['sr-Latn-BA', 'bs-Latn-BA', 80],
])('ICU distance %s to %s', (desired, supported, expected) => {
  expect(findMatchingDistance(desired as string, supported as string)).toBe(
    expected
  )
})

test('distance diagnostics retain original tags and requested order', () => {
  expect(findBestMatch(['sr-Latn-BA'], ['bs', 'sh'])).toEqual({
    distances: {'sr-Latn-BA': {bs: 80, sh: 4}},
    matchedDesiredLocale: 'sr-Latn-BA',
    matchedSupportedLocale: 'sh',
  })
  const result = findBestMatch(['de-DE', 'fr-FR'], ['en', 'fr-FR'])
  expect(result.matchedSupportedLocale).toBe('fr-FR')
  expect(result.distances['fr-FR']['fr-FR']).toBe(5)
})

test('exclusive thresholds apply to exact and distance matches', () => {
  expect(
    findBestMatch(['en'], ['en'], 0).matchedSupportedLocale
  ).toBeUndefined()
  expect(
    findBestMatch(['es-CO'], ['es'], 5).matchedSupportedLocale
  ).toBeUndefined()
  expect(findBestMatch(['es-CO'], ['es'], 6).matchedSupportedLocale).toBe('es')
})

test('Fallback matching - single level subtag removal', () => {
  const result1 = findBestMatch(['en-US'], ['en', 'fr', 'de'])
  expect(result1.matchedDesiredLocale).toEqual('en-US')
  expect(result1.matchedSupportedLocale).toEqual('en')
  expect(result1.distances['en-US'].en).toBeLessThan(100)

  const result2 = findBestMatch(['fr-CA', 'en-US'], ['en', 'de'])
  expect(result2.matchedDesiredLocale).toEqual('en-US')
  expect(result2.matchedSupportedLocale).toEqual('en')
  expect(result2.distances['en-US'].en).toBeLessThan(100)
})

test('Fallback matching - two level subtag removal', () => {
  const result1 = findBestMatch(['zh-Hans-CN'], ['zh-Hans', 'en'])
  expect(result1.matchedDesiredLocale).toEqual('zh-Hans-CN')
  expect(result1.matchedSupportedLocale).toEqual('zh-Hans')
  expect(result1.distances['zh-Hans-CN']['zh-Hans']).toEqual(0.125)

  const result2 = findBestMatch(['zh-Hans-CN'], ['zh', 'en'])
  expect(result2.matchedDesiredLocale).toEqual('zh-Hans-CN')
  expect(result2.matchedSupportedLocale).toEqual('zh')
  expect(result2.distances['zh-Hans-CN'].zh).toBeLessThan(100) // Should match zh over en
})

test('Fallback matching - multi-level with extensions', () => {
  const result = findBestMatch(['en-US-x-custom'], ['en', 'fr'])
  expect(result.matchedDesiredLocale).toEqual('en-US-x-custom')
  expect(result.matchedSupportedLocale).toEqual('en')
  expect(result.distances['en-US-x-custom'].en).toBeLessThan(100)
})

test('Fallback matching - preferred over distant languages', () => {
  const result = findBestMatch(['en-US'], ['ja', 'en', 'ko'])
  expect(result.matchedDesiredLocale).toBe('en-US')
  expect(result.matchedSupportedLocale).toBe('en')
  expect(result.distances['en-US'].en).toBeLessThan(100)
})

test('Fallback matching - does not override exact match', () => {
  expect(findBestMatch(['en-US'], ['en-US', 'en'])).toEqual({
    distances: {
      'en-US': {
        'en-US': 0, // Exact match
      },
    },
    matchedDesiredLocale: 'en-US',
    matchedSupportedLocale: 'en-US',
  })
})

test('Fallback matching - multiple requested locales', () => {
  const result = findBestMatch(['en-US', 'fr-CA'], ['en', 'fr'])
  expect(result.matchedDesiredLocale).toBe('en-US')
  expect(result.matchedSupportedLocale).toBe('en')
  expect(result.distances['en-US'].en).toBe(0.125)
  expect(result.distances['fr-CA']).toBeUndefined()
})

test('Fallback matching - falls through to distance calculation when no fallback', () => {
  const result = findBestMatch(['en-XZ'], ['fr', 'es'])
  expect(result.matchedDesiredLocale).toBeUndefined()
  expect(result.matchedSupportedLocale).toBeUndefined()
})

test('GH #4936 - Fast path with many locales', () => {
  const manyLocales = [
    'af',
    'ar',
    'be',
    'bg',
    'ca',
    'cs',
    'cy',
    'da',
    'de',
    'el',
    'en',
    'es',
    'et',
    'eu',
    'fa',
    'fi',
    'fr',
    'ga',
    'gl',
    'gu',
    'he',
    'hi',
    'hr',
    'hu',
    'id',
    'is',
    'it',
    'ja',
    'ka',
    'kk',
    'km',
    'kn',
    'ko',
    'ky',
    'lt',
    'lv',
    'mk',
    'ml',
    'mn',
    'mr',
    'ms',
    'nb',
    'ne',
    'nl',
    'nn',
    'no',
    'pa',
    'pl',
    'pt',
    'ro',
    'ru',
    'si',
    'sk',
    'sl',
    'sq',
    'sr',
    'sv',
    'sw',
    'ta',
    'te',
    'th',
    'tr',
    'uk',
    'ur',
    'uz',
    'vi',
    'zh',
  ]

  expect(findBestMatch(['en'], manyLocales)).toEqual({
    distances: {
      en: {
        en: 0,
      },
    },
    matchedDesiredLocale: 'en',
    matchedSupportedLocale: 'en',
  })

  const fallbackResult = findBestMatch(['en-US'], manyLocales)
  expect(fallbackResult.matchedDesiredLocale).toBe('en-US')
  expect(fallbackResult.matchedSupportedLocale).toBe('en')
  expect(fallbackResult.distances['en-US'].en).toBeLessThan(100)
})

test('GH #4267 - exact match with many locales', function () {
  const manyLocales = [
    'af',
    'af-NA',
    'agq',
    'ak',
    'am',
    'ar',
    'ar-AE',
    'ar-BH',
    'ar-DJ',
    'ar-DZ',
    'ar-EG',
    'ar-EH',
    'ar-ER',
    'ar-IL',
    'ar-IQ',
    'ar-JO',
    'ar-KM',
    'ar-KW',
    'ar-LB',
    'ar-LY',
    'ar-MA',
    'ar-MR',
    'ar-OM',
    'ar-PS',
    'ar-QA',
    'ar-SA',
    'ar-SD',
    'ar-SO',
    'ar-SS',
    'ar-SY',
    'ar-TD',
    'ar-TN',
    'ar-YE',
    'as',
    'asa',
    'ast',
    'az',
    'az-Cyrl',
    'az-Latn',
    'bas',
    'be',
    'be-tarask',
    'bem',
    'bez',
    'bg',
    'bm',
    'bn',
    'bn-IN',
    'bo',
    'bo-IN',
    'br',
    'brx',
    'bs',
    'bs-Cyrl',
    'bs-Latn',
    'ca',
    'ca-AD',
    'ca-ES-valencia',
    'ca-FR',
    'ca-IT',
    'ccp',
    'ccp-IN',
    'ce',
    'ceb',
    'cgg',
    'chr',
    'ckb',
    'ckb-IR',
    'cs',
    'cy',
    'da',
    'da-GL',
    'dav',
    'de',
    'de-AT',
    'de-BE',
    'de-CH',
    'de-IT',
    'de-LI',
    'de-LU',
    'dje',
    'doi',
    'dsb',
    'dua',
    'dyo',
    'dz',
    'ebu',
    'ee',
    'ee-TG',
    'el',
    'el-CY',
    'en',
    'en-001',
    'en-150',
    'en-AE',
    'en-AG',
    'en-AI',
    'en-AS',
    'en-AT',
    'en-AU',
    'en-BB',
    'en-BE',
    'en-BI',
    'en-BM',
    'en-BS',
    'en-BW',
    'en-BZ',
    'en-CA',
    'en-CC',
    'en-CH',
    'en-CK',
    'en-CM',
    'en-CX',
    'en-CY',
    'en-DE',
    'en-DG',
    'en-DK',
    'en-DM',
    'en-ER',
    'en-FI',
    'en-FJ',
    'en-FK',
    'en-FM',
    'en-GB',
    'en-GD',
    'en-GG',
    'en-GH',
    'en-GI',
    'en-GM',
    'en-GU',
    'en-GY',
    'en-HK',
    'en-IE',
    'en-IL',
    'en-IM',
    'en-IN',
    'en-IO',
    'en-JE',
    'en-JM',
    'en-KE',
    'en-KI',
    'en-KN',
    'en-KY',
    'en-LC',
    'en-LR',
    'en-LS',
    'en-MG',
    'en-MH',
    'en-MO',
    'en-MP',
    'en-MS',
    'en-MT',
    'en-MU',
    'en-MW',
    'en-MY',
    'en-NA',
    'en-NF',
    'en-NG',
    'en-NL',
    'en-NR',
    'en-NU',
    'en-NZ',
    'en-PG',
    'en-PH',
    'en-PK',
    'en-PN',
    'en-PR',
    'en-PW',
    'en-RW',
    'en-SB',
    'en-SC',
    'en-SD',
    'en-SE',
    'en-SG',
    'en-SH',
    'en-SI',
    'en-SL',
    'en-SS',
    'en-SX',
    'en-SZ',
    'en-TC',
    'en-TK',
    'en-TO',
    'en-TT',
    'en-TV',
    'en-TZ',
    'en-UG',
    'en-UM',
    'en-VC',
    'en-VG',
    'en-VI',
    'en-VU',
    'en-WS',
    'en-ZA',
    'en-ZM',
    'en-ZW',
    'eo',
    'es',
    'es-419',
    'es-AR',
    'es-BO',
    'es-BR',
    'es-BZ',
    'es-CL',
    'es-CO',
    'es-CR',
    'es-CU',
    'es-DO',
    'es-EA',
    'es-EC',
    'es-GQ',
    'es-GT',
    'es-HN',
    'es-IC',
    'es-MX',
    'es-NI',
    'es-PA',
    'es-PE',
    'es-PH',
    'es-PR',
    'es-PY',
    'es-SV',
    'es-US',
    'es-UY',
    'es-VE',
    'et',
    'eu',
    'ewo',
    'fa',
    'fa-AF',
    'ff',
    'ff-Adlm',
    'ff-Adlm-BF',
    'ff-Adlm-CM',
    'ff-Adlm-GH',
    'ff-Adlm-GM',
    'ff-Adlm-GW',
    'ff-Adlm-LR',
    'ff-Adlm-MR',
    'ff-Adlm-NE',
    'ff-Adlm-NG',
    'ff-Adlm-SL',
    'ff-Adlm-SN',
    'ff-Latn',
    'ff-Latn-BF',
    'ff-Latn-CM',
    'ff-Latn-GH',
    'ff-Latn-GM',
    'ff-Latn-GN',
    'ff-Latn-GW',
    'ff-Latn-LR',
    'ff-Latn-MR',
    'ff-Latn-NE',
    'ff-Latn-NG',
    'ff-Latn-SL',
    'fi',
    'fil',
    'fo',
    'fo-DK',
    'fr',
    'fr-BE',
    'fr-BF',
    'fr-BI',
    'fr-BJ',
    'fr-BL',
    'fr-CA',
    'fr-CD',
    'fr-CF',
    'fr-CG',
    'fr-CH',
    'fr-CI',
    'fr-CM',
    'fr-DJ',
    'fr-DZ',
    'fr-GA',
    'fr-GF',
    'fr-GN',
    'fr-GP',
    'fr-GQ',
    'fr-HT',
    'fr-KM',
    'fr-LU',
    'fr-MA',
    'fr-MC',
    'fr-MF',
    'fr-MG',
    'fr-ML',
    'fr-MQ',
    'fr-MR',
    'fr-MU',
    'fr-NC',
    'fr-NE',
    'fr-PF',
    'fr-PM',
    'fr-RE',
    'fr-RW',
    'fr-SC',
    'fr-SN',
    'fr-SY',
    'fr-TD',
    'fr-TG',
    'fr-TN',
    'fr-VU',
    'fr-WF',
    'fr-YT',
    'fur',
    'fy',
    'ga',
    'ga-GB',
    'gd',
    'gl',
    'gsw',
    'gsw-FR',
    'gsw-LI',
    'gu',
    'guz',
    'gv',
    'ha',
    'ha-GH',
    'ha-NE',
    'haw',
    'he',
    'hi',
    'hr',
    'hr-BA',
    'hsb',
    'hu',
    'hy',
    'ia',
    'id',
    'ig',
    'ii',
    'is',
    'it',
    'it-CH',
    'it-SM',
    'it-VA',
    'ja',
    'jgo',
    'jmc',
    'jv',
    'ka',
    'kab',
    'kam',
    'kde',
    'kea',
    'kgp',
    'khq',
    'ki',
    'kk',
    'kkj',
    'kl',
    'kln',
    'km',
    'kn',
    'ko',
    'ko-KP',
    'kok',
    'ks',
    'ks-Arab',
    'ksb',
    'ksf',
    'ksh',
    'ku',
    'kw',
    'ky',
    'lag',
    'lb',
    'lg',
    'lkt',
    'ln',
    'ln-AO',
    'ln-CF',
    'ln-CG',
    'lo',
    'lrc',
    'lrc-IQ',
    'lt',
    'lu',
    'luo',
    'luy',
    'lv',
    'mai',
    'mas',
    'mas-TZ',
    'mer',
    'mfe',
    'mg',
    'mgh',
    'mgo',
    'mi',
    'mk',
    'ml',
    'mn',
    'mni',
    'mni-Beng',
    'mr',
    'ms',
    'ms-BN',
    'ms-ID',
    'ms-SG',
    'mt',
    'mua',
    'my',
    'mzn',
    'naq',
    'nb',
    'nb-SJ',
    'nd',
    'nds',
    'nds-NL',
    'ne',
    'ne-IN',
    'nl',
    'nl-AW',
    'nl-BE',
    'nl-BQ',
    'nl-CW',
    'nl-SR',
    'nl-SX',
    'nmg',
    'nn',
    'nnh',
    'no',
    'nus',
    'nyn',
    'om',
    'om-KE',
    'or',
    'os',
    'os-RU',
    'pa',
    'pa-Arab',
    'pa-Guru',
    'pcm',
    'pl',
    'ps',
    'ps-PK',
    'pt',
    'pt-AO',
    'pt-CH',
    'pt-CV',
    'pt-GQ',
    'pt-GW',
    'pt-LU',
    'pt-MO',
    'pt-MZ',
    'pt-PT',
    'pt-ST',
    'pt-TL',
    'qu',
    'qu-BO',
    'qu-EC',
    'rm',
    'rn',
    'ro',
    'ro-MD',
    'rof',
    'ru',
    'ru-BY',
    'ru-KG',
    'ru-KZ',
    'ru-MD',
    'ru-UA',
    'rw',
    'rwk',
    'sa',
    'sah',
    'saq',
    'sat',
    'sat-Olck',
    'sbp',
    'sc',
    'sd',
    'sd-Arab',
    'sd-Deva',
    'se',
    'se-FI',
    'se-SE',
    'seh',
    'ses',
    'sg',
    'shi',
    'shi-Latn',
    'shi-Tfng',
    'si',
    'sk',
    'sl',
    'smn',
    'sn',
    'so',
    'so-DJ',
    'so-ET',
    'so-KE',
    'sq',
    'sq-MK',
    'sq-XK',
    'sr',
    'sr-Cyrl',
    'sr-Cyrl-BA',
    'sr-Cyrl-ME',
    'sr-Cyrl-XK',
    'sr-Latn',
    'sr-Latn-BA',
    'sr-Latn-ME',
    'sr-Latn-XK',
    'su',
    'su-Latn',
    'sv',
    'sv-AX',
    'sv-FI',
    'sw',
    'sw-CD',
    'sw-KE',
    'sw-UG',
    'ta',
    'ta-LK',
    'ta-MY',
    'ta-SG',
    'te',
    'teo',
    'teo-KE',
    'tg',
    'th',
    'ti',
    'ti-ER',
    'tk',
    'to',
    'tr',
    'tr-CY',
    'tt',
    'twq',
    'tzm',
    'ug',
    'uk',
    'und',
    'ur',
    'ur-IN',
    'uz',
    'uz-Arab',
    'uz-Cyrl',
    'uz-Latn',
    'vai',
    'vai-Latn',
    'vai-Vaii',
    'vi',
    'vun',
    'wae',
    'wo',
    'xh',
    'xog',
    'yav',
    'yi',
    'yo',
    'yo-BJ',
    'yrl',
    'yrl-CO',
    'yrl-VE',
    'yue',
    'yue-Hans',
    'yue-Hant',
    'zgh',
    'zh',
    'zh-Hans',
    'zh-Hans-HK',
    'zh-Hans-MO',
    'zh-Hans-SG',
    'zh-Hant',
    'zh-Hant-HK',
    'zh-Hant-MO',
    'zu',
  ]

  const result = findBestMatch(['fr'], manyLocales)

  expect(result).toEqual({
    distances: {
      fr: {
        fr: 0, // Exact match, no other distances calculated
      },
    },
    matchedDesiredLocale: 'fr',
    matchedSupportedLocale: 'fr',
  })
})

test('frozen caller arrays still invalidate matching state when getters change', () => {
  let first = 'en'
  const locales = ['en', 'fr']
  Object.defineProperty(locales, 0, {get: () => first, configurable: true})
  Object.freeze(locales)
  expect(
    findBestMatch(['en'], locales, undefined, 'fr').matchedSupportedLocale
  ).toBe('en')
  first = 'de'
  const result = findBestMatch(['de'], locales, undefined, 'fr')
  expect(result.matchedSupportedLocale).toBe('de')
  expect(result.distances.de?.de).toBe(0)
})

test('checks cached locale lists without a mutable array predicate', () => {
  const supported = ['en', 'fr']
  findBestMatch(['fr'], supported)
  const original = Array.prototype.some
  let actual: unknown
  try {
    Array.prototype.some = () => {
      throw new Error('Mutable locale cache predicate reached')
    }
    actual = findBestMatch(['fr'], supported).matchedSupportedLocale
  } finally {
    Array.prototype.some = original
  }
  expect(actual).toBe('fr')
})

// en-US is an equivalent match for en-x-*, fr only a distance match: each takes
// a different path into the per-list match cache.
test.each([[['en-US', 'de']], [['fr', 'de']]])(
  'distinct requested tags keep caches bounded for %j',
  supported => {
    const expected = match(['en-x-first'], supported, 'de')
    for (let i = 0; i < MAX_CACHED_TAGS + 100; i++) {
      expect(match([`en-x-${i.toString(36)}`], supported, 'de')).toBe(expected)
    }
    expect(canonicalCache.size()).toBe(MAX_CACHED_TAGS)
    expect(maximalCache.size()).toBe(MAX_CACHED_TAGS)
    expect(prepare(supported).best.size()).toBe(MAX_CACHED_MATCHES)
    expect(match(['en-x-first'], supported, 'de')).toBe(expected)
  }
)

test('distinct requested tags keep the distance cache bounded', () => {
  for (let i = 0; i < MAX_CACHED_DISTANCES + 100; i++) {
    expect(findMatchingDistance(`en-x-${i.toString(36)}`, 'en-US')).toBe(0.125)
  }
  expect(distanceCache.size()).toBe(MAX_CACHED_DISTANCES)
})

test('matches overlong tags without caching them', () => {
  const tag = `en${'-x-abcdefgh'.padEnd(MAX_CACHED_KEY_LENGTH, '-abcdefgh')}`
  const supported = ['en-US', 'de']
  expect(match([tag], supported, 'de')).toBe('en-US')
  expect(canonicalCache.get(tag)).toBeUndefined()
  expect(maximalCache.get(tag)).toBeUndefined()
  expect(prepare(supported).best.size()).toBe(0)
})
