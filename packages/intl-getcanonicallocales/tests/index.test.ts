import {getCanonicalLocales} from '#packages/intl-getcanonicallocales/index.js'
import {describe, expect, it} from 'vitest'
describe('Intl.getCanonicalLocales', () => {
  it('has the shape of a non-constructor built-in', () => {
    expect(Object.hasOwn(getCanonicalLocales, 'prototype')).toBe(false)
    expect(() => Reflect.construct(getCanonicalLocales, ['en'])).toThrow(
      TypeError
    )
  })

  it('creates result entries without calling a replaced Object.defineProperty', () => {
    const defineProperty = Object.defineProperty
    let result: string[]
    try {
      Object.defineProperty = () => {
        throw new Error('unexpected defineProperty')
      }
      result = getCanonicalLocales(['EN-us', 'en-US', 'fr'])
    } finally {
      Object.defineProperty = defineProperty
    }
    expect(result!).toEqual(['en-US', 'fr'])
  })

  it.each([
    ['en-z-foo-x-private', 'en-z-foo-x-private'],
    ['en-z-foo-u-kn-x-private', 'en-u-kn-z-foo-x-private'],
    ['en-0-foo-z-bar-x-private', 'en-0-foo-z-bar-x-private'],
    [
      'en-v-foo-y-bar-z-baz-x-u-ca-buddhist',
      'en-v-foo-y-bar-z-baz-x-u-ca-buddhist',
    ],
    ['en-x-private-z-foo', 'en-x-private-z-foo'],
  ])('keeps private use last in %s', (tag, expected) => {
    expect(getCanonicalLocales(tag)).toEqual([expected])
  })
  it('normalizes case before alias lookup', () => {
    expect(
      getCanonicalLocales([
        'DE-de',
        'de-DE',
        'CMN-hANS',
        'SGN-gr',
        'SL-ROZAJ-BISKE',
      ])
    ).toEqual(['de-DE', 'zh-Hans', 'gss', 'sl-biske-rozaj'])
  })
  it('accepts language-only and field-only transformed extensions', () => {
    expect(
      getCanonicalLocales([
        'en-t-EN-Latn-CA',
        'en-t-d0-ascii',
        'en-t-en-i0-handwrit',
      ])
    ).toEqual(['en-t-en-latn-ca', 'en-t-d0-ascii', 'en-t-en-i0-handwrit'])
    expect(() => getCanonicalLocales('en-t')).toThrow(RangeError)
    expect(() => getCanonicalLocales('en-t-d0')).toThrow(RangeError)
    expect(() => getCanonicalLocales('en-t-en-0')).toThrow(RangeError)
    expect(() => getCanonicalLocales('en-a')).toThrow(RangeError)
  })
  it('canonicalizes extension aliases while preserving transformed true', () => {
    expect(
      getCanonicalLocales([
        'en-t-m0-true',
        'und-Latn-t-und-hani-m0-names',
        'en-u-ca-islamicc',
        'en-u-ms-imperial',
        'en-u-kn-yes',
        'en-u-aa-yes',
        'en-u-fw-yes',
        'en-u-KN-TRUE-kn-false',
        'en-u-ks-primary',
      ])
    ).toEqual([
      'en-t-m0-true',
      'und-Latn-t-und-hani-m0-prprname',
      'en-u-ca-islamic-civil',
      'en-u-ms-uksystem',
      'en-u-kn',
      'en-u-aa-yes',
      'en-u-fw-yes',
      'en-u-ks-level1',
    ])
  })
  it('canonicalizes subdivision and region override aliases', () => {
    expect(
      getCanonicalLocales([
        'und-u-rg-no23',
        'und-NO-u-sd-no23',
        'und-u-rg-lud',
        'und-u-rg-fi01',
        'und-AX-u-sd-fi01',
        'en-u-rg-uszzzz',
      ])
    ).toEqual([
      'und-u-rg-no50',
      'und-NO-u-sd-no50',
      'und-u-rg-lucl',
      'und-u-rg-axzzzz',
      'und-AX-u-sd-axzzzz',
      'en-u-rg-uszzzz',
    ])
  })
  it('replaces matched alias subtags and keeps unrelated variants', () => {
    expect(
      getCanonicalLocales([
        'art-lojban',
        'jbo-lojban',
        'hy-arevela',
        'hy-arevmda',
        'hye-arevmda',
        'ja-Latn-fonipa-hepburn-heploc',
        'en-aaland',
        'en-GB-aaland',
      ])
    ).toEqual(['jbo', 'hy', 'hyw', 'ja-Latn-alalc97-fonipa', 'en-AX', 'en-GB'])
  })
  it('does not call an overridden Array.prototype.push', () => {
    const push = Array.prototype.push
    let actual: string[]
    try {
      Array.prototype.push = () => {
        throw new Error('observable push')
      }
      actual = getCanonicalLocales([
        'en-US',
        'SL-BISKE-ROZAJ',
        'en-u-attr-kn-yes',
        'en-t-en-m0-true',
        'en-a-foo-x-private',
      ])
    } finally {
      Array.prototype.push = push
    }
    expect(actual!).toEqual([
      'en-US',
      'sl-biske-rozaj',
      'en-u-attr-kn',
      'en-t-en-m0-true',
      'en-a-foo-x-private',
    ])
  })
  it('preserves legacy RegExp statics during canonicalization', () => {
    ;/sent(inel)/.exec('sentinel')
    const match = RegExp.lastMatch
    const group = RegExp.$1
    const actual = getCanonicalLocales([
      'en-u-co-phonebk',
      'JA-latn-hepburn-heploc',
      'en-t-en-m0-names',
      'en-A-FOO',
    ])
    const afterMatch = RegExp.lastMatch
    const afterGroup = RegExp.$1
    expect(actual).toEqual([
      'en-u-co-phonebk',
      'ja-Latn-alalc97',
      'en-t-en-m0-prprname',
      'en-a-foo',
    ])
    expect(afterMatch).toBe(match)
    expect(afterGroup).toBe(group)
    expect(() => getCanonicalLocales('en-a-foo-A-bar')).toThrow(RangeError)
    expect(() => getCanonicalLocales('en\n')).toThrow(RangeError)
  })
  it('regular', function () {
    expect(
      getCanonicalLocales('en-u-foo-bar-nu-thai-ca-buddhist-kk-true')
    ).toEqual(['en-u-bar-foo-ca-buddhist-kk-nu-thai'])
  })
  it('und-x-private', function () {
    expect(getCanonicalLocales('und-x-private')).toEqual(['und-x-private'])
  })
  it('should canonicalize casing for zh-hANs-sG', function () {
    expect(getCanonicalLocales('zh-hANs-sG')).toEqual(['zh-Hans-SG'])
  })
  it('should handle twi', function () {
    expect(getCanonicalLocales('twi')).toEqual(['ak'])
  })
  it('should handle ug-Arab-CN ', function () {
    expect(getCanonicalLocales('ug-Arab-CN')).toEqual(['ug-Arab-CN'])
  })
  it('canonicalizes twice', function () {
    expect(getCanonicalLocales('und-Armn-SU')).toEqual(['und-Armn-AM'])
  })

  it('falls back to language likely subtags for territory aliases', () => {
    expect(getCanonicalLocales('hye-Latn-SU')).toEqual(['hy-Latn-AM'])
    expect(getCanonicalLocales('hy-Latn-SU')).toEqual(['hy-Latn-AM'])
    expect(getCanonicalLocales('abcde-Armn-SU')).toEqual(['abcde-Armn-RU'])
  })

  describe('Intl.Locale object support', () => {
    it('should handle single Intl.Locale object', function () {
      const locale = new Intl.Locale('en-US')
      expect(getCanonicalLocales(locale)).toEqual(['en-US'])
    })

    it('should handle array of Intl.Locale objects', function () {
      const locales = [new Intl.Locale('en-US'), new Intl.Locale('fr-FR')]
      expect(getCanonicalLocales(locales)).toEqual(['en-US', 'fr-FR'])
    })

    it('should handle mixed array of strings and Intl.Locale objects', function () {
      const locales = [
        new Intl.Locale('en-US'),
        'fr-FR',
        new Intl.Locale('de-DE'),
      ]
      expect(getCanonicalLocales(locales)).toEqual(['en-US', 'fr-FR', 'de-DE'])
    })

    it('should canonicalize Intl.Locale objects with extensions', function () {
      const locale = new Intl.Locale('en-US-u-ca-buddhist')
      expect(getCanonicalLocales(locale)).toEqual(['en-US-u-ca-buddhist'])
    })

    it('should deduplicate Intl.Locale objects', function () {
      const locales = [
        new Intl.Locale('en-US'),
        'en-US',
        new Intl.Locale('en-US'),
      ]
      expect(getCanonicalLocales(locales)).toEqual(['en-US'])
    })

    it('should handle Intl.Locale with non-canonical input', function () {
      const locale = new Intl.Locale('zh-hANs-sG')
      expect(getCanonicalLocales(locale)).toEqual(['zh-Hans-SG'])
    })
  })

  describe('Array-like object support', () => {
    it('should handle array-like object with string locales', function () {
      const arrayLike = {0: 'en-US', 1: 'fr-FR', length: 2}
      expect(getCanonicalLocales(arrayLike)).toEqual(['en-US', 'fr-FR'])
    })

    it('should handle array-like object with Intl.Locale objects', function () {
      const arrayLike = {
        0: new Intl.Locale('en-US'),
        1: new Intl.Locale('fr-FR'),
        length: 2,
      }
      expect(getCanonicalLocales(arrayLike)).toEqual(['en-US', 'fr-FR'])
    })

    it('should handle array-like object with mixed types', function () {
      const arrayLike = {
        0: 'en-US',
        1: new Intl.Locale('fr-FR'),
        2: 'de-DE',
        length: 3,
      }
      expect(getCanonicalLocales(arrayLike)).toEqual([
        'en-US',
        'fr-FR',
        'de-DE',
      ])
    })

    it('should handle sparse array-like objects', function () {
      const arrayLike = {0: 'en-US', 2: 'de-DE', length: 3}
      expect(getCanonicalLocales(arrayLike)).toEqual(['en-US', 'de-DE'])
    })

    it('should handle array-like object with length 0', function () {
      const arrayLike = {0: 'en-US', length: 0}
      expect(getCanonicalLocales(arrayLike)).toEqual([])
    })

    it('should deduplicate in array-like objects', function () {
      const arrayLike = {0: 'en-US', 1: 'fr-FR', 2: 'en-US', length: 3}
      expect(getCanonicalLocales(arrayLike)).toEqual(['en-US', 'fr-FR'])
    })
  })

  describe('Error handling', () => {
    it('should throw TypeError for invalid locale type in array', function () {
      expect(() => getCanonicalLocales([123 as any])).toThrow(TypeError)
    })

    it('should throw RangeError after coercing an invalid object entry', function () {
      const arrayLike = {0: 'en-US', 1: {not: 'a locale'}, length: 2}
      expect(() => getCanonicalLocales(arrayLike as any)).toThrow(RangeError)
    })

    it('should throw RangeError for invalid locale string', function () {
      // Empty string is not a valid locale
      expect(() => getCanonicalLocales('')).toThrow(RangeError)
    })

    it('should throw RangeError for locale with underscore', function () {
      expect(() => getCanonicalLocales('de_DE')).toThrow(RangeError)
    })

    it('should throw RangeError for duplicate variants', function () {
      expect(() => getCanonicalLocales('de-gregory-gregory')).toThrow(
        RangeError
      )
    })
  })
})

it.each(['root', 'de-gregory-GREGORY', 'en-t-de-gregory-GREGORY', 'en-K-foo'])(
  'rejects invalid locale syntax in %s',
  tag => {
    expect(() => getCanonicalLocales(tag)).toThrow(RangeError)
  }
)

it('accepts variants matching inherited property names', () => {
  expect(getCanonicalLocales('en-valueOf')).toEqual(['en-valueof'])
})

it('coalesces aliases that produce the same variant', () => {
  expect(
    getCanonicalLocales(['el-polyton-polytoni', 'de-t-el-polyton-polytoni'])
  ).toEqual(['el-polyton', 'de-t-el-polyton'])
})

it.each([
  ['String#charCodeAt', String.prototype, 'charCodeAt'],
  ['String#toLowerCase', String.prototype, 'toLowerCase'],
  ['String#@@split', String.prototype, Symbol.split],
  ['Array#shift', Array.prototype, 'shift'],
  ['Array#sort', Array.prototype, 'sort'],
  ['Array#constructor', Array.prototype, 'constructor'],
  ['Array#@@iterator', Array.prototype, Symbol.iterator],
  ['Set#has', Set.prototype, 'has'],
  ['Object#valueof', Object.prototype, 'valueof'],
] as const)(
  'does not consult %s during canonicalization',
  (_name, owner, key) => {
    const original = Object.getOwnPropertyDescriptor(owner, key)
    let actual: string[]
    try {
      Object.defineProperty(owner, key, {
        configurable: true,
        get() {
          throw new Error('Unexpected prototype hook')
        },
      })
      actual = getCanonicalLocales([
        'JA-latn-hepburn-heploc-t-de-DE-h0-hybrid-u-FOO-ca-islamicc-kn-yes',
        'en-valueof',
      ])
    } finally {
      if (original) Object.defineProperty(owner, key, original)
      else Reflect.deleteProperty(owner, key)
    }
    // ECMA-402 §6.2.1–2 validate and canonicalize private strings and records.
    // https://tc39.es/ecma402/#sec-iswellformedlanguagetag
    expect(actual!).toEqual([
      'ja-Latn-alalc97-t-de-de-h0-hybrid-u-foo-ca-islamic-civil-kn',
      'en-valueof',
    ])
  }
)

it('applies ToObject and reads/coerces array-like length once', () => {
  expect(() => getCanonicalLocales(null as any)).toThrow(TypeError)
  let reads = 0
  expect(
    getCanonicalLocales({
      0: 'en',
      1: 'fr',
      get length() {
        reads++
        return '1.9'
      },
    } as any)
  ).toEqual(['en'])
  expect(reads).toBe(1)
  for (const length of [-1, NaN, undefined]) {
    expect(getCanonicalLocales({0: 'en', length} as any)).toEqual([])
  }
  for (const length of [1n, Symbol()]) {
    expect(() => getCanonicalLocales({length} as any)).toThrow(TypeError)
  }
})
it('coerces object and callable entries with the string hint', () => {
  const hints: string[] = []
  const value = {
    [Symbol.toPrimitive](hint: string) {
      hints.push(hint)
      return 'en'
    },
  }
  const callable = Object.assign(() => {}, {toString: () => 'fr'})
  expect(getCanonicalLocales([value, callable] as any)).toEqual(['en', 'fr'])
  expect(hints).toEqual(['string'])
  expect(() => getCanonicalLocales([null] as any)).toThrow(TypeError)
  expect(() => getCanonicalLocales([Symbol()] as any)).toThrow(TypeError)
})
it('reads Locale internal data without invoking overridden properties', () => {
  const locale = new Intl.Locale('en-US')
  Object.defineProperties(locale, {
    toString: {
      value() {
        throw new Error('must not call')
      },
    },
    baseName: {
      get() {
        throw new Error('must not read')
      },
    },
    language: {
      get() {
        throw new Error('must not read')
      },
    },
  })
  expect(getCanonicalLocales(locale)).toEqual(['en-US'])
  expect(getCanonicalLocales([locale])).toEqual(['en-US'])
})
it('does not identify Locale objects by their visible properties', () => {
  const reads: string[] = []
  const list = new Proxy(
    {0: 'en', length: 1},
    {
      get(target, key) {
        reads.push(String(key))
        return Reflect.get(target, key)
      },
    }
  )
  expect(getCanonicalLocales(list)).toEqual(['en'])
  expect(reads).toEqual(['length', '0'])
  const fake = {
    baseName: 'fr',
    language: 'fr',
    toString: () => 'fr',
    0: 'en',
    length: 1,
  }
  expect(getCanonicalLocales(fake)).toEqual(['en'])
})

it('canonicalizes variant aliases without a mutable array predicate', () => {
  const original = Object.getOwnPropertyDescriptor(Array.prototype, 'every')!
  let actual: string[]
  try {
    Object.defineProperty(Array.prototype, 'every', {
      ...original,
      value: () => {
        throw new Error('Mutable alias predicate reached')
      },
    })
    actual = getCanonicalLocales(['hy-arevmda', 'ja-Latn-hepburn-heploc'])
  } finally {
    Object.defineProperty(Array.prototype, 'every', original)
  }
  expect(actual!).toEqual(['hyw', 'ja-Latn-alalc97'])
})

it.each([
  ['floor', Math, 'floor'],
  ['min', Math, 'min'],
  ['max', Math, 'max'],
  ['trunc', Math, 'trunc'],
  ['isNaN', globalThis, 'isNaN'],
] as const)(
  'converts locale-list length without mutable %s',
  (_name, owner, key) => {
    const original = Object.getOwnPropertyDescriptor(owner, key)!
    const reads: string[] = []
    const length = {
      [Symbol.toPrimitive](hint: string) {
        reads.push(hint)
        return 1.9
      },
    }
    let actual: unknown
    try {
      Object.defineProperty(owner, key, {
        ...original,
        value() {
          throw new Error('Mutable locale length helper reached')
        },
      })
      actual = getCanonicalLocales({
        0: 'en',
        1: 'fr',
        get length() {
          reads.push('length')
          return length
        },
      } as any)
    } finally {
      Object.defineProperty(owner, key, original)
    }
    expect(actual).toEqual(['en'])
    expect(reads).toEqual(['length', 'number'])
  }
)

it('boxes locale-list inputs without the mutable Object constructor', () => {
  const define = Object.defineProperty
  const original = Object.getOwnPropertyDescriptor(globalThis, 'Object')!
  let actual: unknown
  try {
    define(globalThis, 'Object', {
      ...original,
      value() {
        throw new Error('Mutable locale Object constructor reached')
      },
    })
    actual = [
      getCanonicalLocales(7 as any),
      getCanonicalLocales({length: 0} as any),
    ]
  } finally {
    define(globalThis, 'Object', original)
  }
  expect(actual).toEqual([[], []])
})

it('uses intrinsic TypeError for invalid locale-list entries and null input', () => {
  const Expected = TypeError
  const original = Object.getOwnPropertyDescriptor(globalThis, 'TypeError')!
  const errors: unknown[] = []
  try {
    Object.defineProperty(globalThis, 'TypeError', {
      ...original,
      value: function () {
        throw new Error('Mutable locale TypeError constructor reached')
      },
    })
    for (const input of [null, [1], [Symbol()]]) {
      try {
        getCanonicalLocales(input as any)
      } catch (error) {
        errors.push(error)
      }
    }
  } finally {
    Object.defineProperty(globalThis, 'TypeError', original)
  }
  expect(errors).toHaveLength(3)
  for (const error of errors) expect(error).toBeInstanceOf(Expected)
})

it('does not read a replaced Intl.Locale property during locale-list conversion', () => {
  const original = Object.getOwnPropertyDescriptor(Intl, 'Locale')!
  let actual: unknown
  try {
    Object.defineProperty(Intl, 'Locale', {
      configurable: true,
      get() {
        throw new Error('Mutable Locale constructor lookup reached')
      },
    })
    actual = getCanonicalLocales({0: 'en', length: 1} as any)
  } finally {
    Object.defineProperty(Intl, 'Locale', original)
  }
  expect(actual).toEqual(['en'])
})

it('does not let a replacement Locale method brand ordinary objects', () => {
  const original = Object.getOwnPropertyDescriptor(Intl, 'Locale')!
  function Replacement() {}
  Replacement.prototype.toString = () => 'fr'
  let actual: unknown
  try {
    Object.defineProperty(Intl, 'Locale', {...original, value: Replacement})
    actual = getCanonicalLocales({0: 'en', length: 1} as any)
  } finally {
    Object.defineProperty(Intl, 'Locale', original)
  }
  expect(actual).toEqual(['en'])
})

it('retains native Locale brand access after prototype replacement', () => {
  const value = new Intl.Locale('en-US')
  const prototype = Intl.Locale.prototype
  const original = Object.getOwnPropertyDescriptor(prototype, 'toString')!
  let actual: unknown
  try {
    Object.defineProperty(prototype, 'toString', {
      configurable: true,
      get() {
        throw new Error('Mutable Locale prototype lookup reached')
      },
    })
    actual = getCanonicalLocales(value)
  } finally {
    Object.defineProperty(prototype, 'toString', original)
  }
  expect(actual).toEqual(['en-US'])
})

it.each([
  ['iterator', Array.prototype, Symbol.iterator],
  ['iterator next', Object.getPrototypeOf([][Symbol.iterator]()), 'next'],
] as const)(
  'brand checks ignore private array %s hooks',
  (_name, owner, key) => {
    const original = Object.getOwnPropertyDescriptor(owner, key)!
    let actual: unknown
    try {
      Object.defineProperty(owner, key, {
        configurable: true,
        get() {
          throw new Error('Mutable Locale reader traversal reached')
        },
      })
      actual = getCanonicalLocales({length: 0} as any)
    } finally {
      Object.defineProperty(owner, key, original)
    }
    expect(actual).toEqual([])
  }
)

it.each([
  ['call', Function.prototype, 'call'],
  ['apply', Reflect, 'apply'],
] as const)(
  'native brand access retains its %s intrinsic',
  (_name, owner, key) => {
    const value = new Intl.Locale('en-US')
    const original = Object.getOwnPropertyDescriptor(owner, key)!
    let actual: unknown
    try {
      Object.defineProperty(owner, key, {
        ...original,
        value() {
          throw new Error('Mutable Locale call intrinsic reached')
        },
      })
      actual = getCanonicalLocales(value)
    } finally {
      Object.defineProperty(owner, key, original)
    }
    expect(actual).toEqual(['en-US'])
  }
)

it('stores added locale brand readers weakly instead of retaining them strongly', () => {
  if (typeof (globalThis as {WeakRef?: unknown}).WeakRef !== 'function') return
  const provider = getCanonicalLocales as typeof getCanonicalLocales & {
    __addLocaleBrandReader?: (
      read: (value: object) => string | undefined
    ) => void
    __getLocaleBrandReaders?: () => readonly ((
      value: object
    ) => string | undefined)[]
    __localeBrandRegistry?: {
      readers?: unknown
      weakReaders?: {
        read: WeakRef<(value: object) => string | undefined>
        next?: unknown
      }
    }
  }
  const registry = provider.__localeBrandRegistry
  if (
    !registry ||
    !provider.__addLocaleBrandReader ||
    !provider.__getLocaleBrandReaders
  ) {
    return
  }
  const savedStrongHead = registry.readers
  const savedWeakHead = registry.weakReaders
  const initialCount = provider.__getLocaleBrandReaders().length
  const token = {}
  const liveReader = (value: object) => (value === token ? 'fr-CA' : undefined)
  try {
    provider.__addLocaleBrandReader(liveReader)
    provider.__addLocaleBrandReader(liveReader)
    expect(registry.readers).toBe(savedStrongHead)
    expect(registry.weakReaders?.read.deref()).toBe(liveReader)
    expect(provider.__getLocaleBrandReaders().length).toBe(initialCount + 1)
    expect(getCanonicalLocales(token as any)).toEqual(['fr-CA'])
  } finally {
    registry.weakReaders = savedWeakHead
  }
})

it('weak brand reader lookup retains its WeakRef.prototype.deref intrinsic', () => {
  const WeakRefGlobal = (
    globalThis as {WeakRef?: {prototype: {deref: () => unknown}}}
  ).WeakRef
  if (!WeakRefGlobal) return
  const provider = getCanonicalLocales as typeof getCanonicalLocales & {
    __addLocaleBrandReader?: (
      read: (value: object) => string | undefined
    ) => void
    __localeBrandRegistry?: {weakReaders?: unknown}
  }
  const registry = provider.__localeBrandRegistry
  if (!registry || !provider.__addLocaleBrandReader) return
  const savedWeakHead = registry.weakReaders
  const token = {}
  const reader = (value: object) => (value === token ? 'de-DE' : undefined)
  const original = Object.getOwnPropertyDescriptor(
    WeakRefGlobal.prototype,
    'deref'
  )!
  let actual: unknown
  try {
    provider.__addLocaleBrandReader(reader)
    Object.defineProperty(WeakRefGlobal.prototype, 'deref', {
      ...original,
      value() {
        throw new Error('Mutable WeakRef.prototype.deref reached')
      },
    })
    actual = getCanonicalLocales(token as any)
  } finally {
    Object.defineProperty(WeakRefGlobal.prototype, 'deref', original)
    registry.weakReaders = savedWeakHead
  }
  expect(actual).toEqual(['de-DE'])
})
