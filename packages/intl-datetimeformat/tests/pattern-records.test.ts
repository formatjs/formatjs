import {expect, it} from 'vitest'
import {DateTimeFormat} from '#packages/intl-datetimeformat/core.js'
import getInternalSlots from '#packages/intl-datetimeformat/get_internal_slots.js'
import en from '#packages/intl-datetimeformat/tests/locale-data/en.json' with {type: 'json'}
import ja from '#packages/intl-datetimeformat/tests/locale-data/ja.json' with {type: 'json'}
import {FormatDateTimePattern} from '#packages/ecma402-abstract/DateTimeFormat/FormatDateTimePattern.js'
import {ToLocalTime} from '#packages/ecma402-abstract/DateTimeFormat/ToLocalTime.js'
import {PartitionPattern} from '#packages/ecma402-abstract/PartitionPattern.js'
import type {IntlDateTimeFormatPart} from '#packages/ecma402-abstract/types/date-time.js'
import type {RawDateTimeLocaleData} from '#packages/intl-datetimeformat/types.js'

DateTimeFormat.__addLocaleData(en as any, ja as any)

it.each(['calendarData', 'intervalFormatTemplates'] as const)(
  'ignores inherited %s while loading calendar intervals',
  field => {
    const raw = en as unknown as RawDateTimeLocaleData
    const data = {...raw.data}
    delete data.calendarData
    delete data.intervalFormatTemplates
    if (field === 'intervalFormatTemplates') {
      data.calendarData = {gregory: {...data}}
    }
    const pack = {locale: 'en-NZ', data}
    const format = () =>
      new DateTimeFormat(pack.locale, {
        calendar: 'gregory',
        timeZone: 'UTC',
        dateStyle: 'short',
        timeStyle: 'short',
      }).formatRangeToParts(0, 86_400_000)
    DateTimeFormat.__addLocaleData(pack)
    const expected = format()
    const original = Object.getOwnPropertyDescriptor(Object.prototype, field)
    let actual: ReturnType<typeof format>
    try {
      Object.defineProperty(Object.prototype, field, {
        configurable: true,
        get() {
          throw new Error(`Inherited ${field} read`)
        },
      })
      DateTimeFormat.__addLocaleData(pack)
      actual = format()
    } finally {
      if (original) Object.defineProperty(Object.prototype, field, original)
      else Reflect.deleteProperty(Object.prototype, field)
    }
    expect(actual).toEqual(expected)
  }
)

it.each([false, true])(
  'uses private ISO calendar patterns when the pack supplies ISO patterns = %s',
  supplied => {
    const raw = en as unknown as RawDateTimeLocaleData
    const {gregory, iso8601} = raw.data.formats
    const pack: RawDateTimeLocaleData = {
      locale: 'en-CA',
      data: {
        ...raw.data,
        ca: ['gregory'],
        calendarData: undefined,
        formats: supplied ? {gregory, iso8601} : {gregory},
      },
    }
    const format = () => {
      const formatter = new DateTimeFormat(pack.locale, {
        calendar: 'iso8601',
        timeZone: 'UTC',
        year: 'numeric',
        month: 'numeric',
        day: 'numeric',
      })
      return {
        calendar: formatter.resolvedOptions().calendar,
        date: formatter.format(0),
        range: formatter.formatRange(0, 86_400_000),
      }
    }
    DateTimeFormat.__addLocaleData(pack)
    const expected = format()
    const original = Object.getOwnPropertyDescriptor(
      Object.prototype,
      'iso8601'
    )
    let actual: ReturnType<typeof format>
    try {
      Object.defineProperty(Object.prototype, 'iso8601', {
        configurable: true,
        get() {
          throw new Error('Inherited ISO calendar data read')
        },
      })
      DateTimeFormat.__addLocaleData(pack)
      actual = format()
    } finally {
      if (original) Object.defineProperty(Object.prototype, 'iso8601', original)
      else Reflect.deleteProperty(Object.prototype, 'iso8601')
    }
    expect(expected.calendar).toBe('iso8601')
    expect(expected.date).toBe(supplied ? '1970-01-01' : '1/1/1970')
    expect(actual).toEqual(expected)
  }
)

const combinedStyles = {dateStyle: 'short', timeStyle: 'short'} as const
it.each([
  ['combined styles', combinedStyles, false],
  [
    'date with zone name',
    {year: 'numeric', month: 'numeric', day: 'numeric', timeZoneName: 'short'},
    false,
  ],
  ['legacy locale reload', combinedStyles, true],
] as const)(
  'uses the private legacy connector for %s',
  (_, options, reload) => {
    const raw = en as unknown as RawDateTimeLocaleData
    const legacy = {locale: 'en-AU', data: {...raw.data}}
    delete legacy.data.dateTimeFormatAtTime
    DateTimeFormat.__addLocaleData(legacy)
    const format = () =>
      new DateTimeFormat(legacy.locale, {...options, timeZone: 'UTC'}).format(0)
    const expected = format()
    const original = Object.getOwnPropertyDescriptor(
      Object.prototype,
      'dateTimeFormatAtTime'
    )
    let actual: string
    try {
      Object.defineProperty(Object.prototype, 'dateTimeFormatAtTime', {
        configurable: true,
        get() {
          throw new Error('Inherited date/time connector read')
        },
      })
      if (reload) DateTimeFormat.__addLocaleData(legacy)
      actual = format()
    } finally {
      if (original)
        Object.defineProperty(
          Object.prototype,
          'dateTimeFormatAtTime',
          original
        )
      else Reflect.deleteProperty(Object.prototype, 'dateTimeFormatAtTime')
    }
    expect(actual).toBe(expected)
  }
)

it('reads the default interval only for a range with different dates', () => {
  const locale = DateTimeFormat.localeData.ja
  const original = Object.getOwnPropertyDescriptor(
    locale,
    'intervalFormatFallback'
  )!
  const formatter = new DateTimeFormat('ja', {
    timeZone: 'UTC',
    timeZoneName: 'short',
  })
  const start = Date.UTC(2026, 0, 15, 15)
  const nextDay = start + 86_400_000
  let reads = 0
  try {
    Object.defineProperty(locale, 'intervalFormatFallback', {
      configurable: true,
      get() {
        reads++
        return '{0} ~ {1}'
      },
    })
    expect(formatter.formatRangeToParts(start, start + 3_600_000)).toEqual(
      formatter.formatToParts(start).map(part => ({...part, source: 'shared'}))
    )
    expect(reads).toBe(0)
    expect(formatter.formatRange(start, nextDay)).toBe(
      `${formatter.format(start)} ~ ${formatter.format(nextDay)}`
    )
    expect(reads).toBe(1)
  } finally {
    Object.defineProperty(locale, 'intervalFormatFallback', original)
  }
})

it('keeps the locale data resolved before reading timeZone', () => {
  const localeData = DateTimeFormat.localeData.en
  let formatter: InstanceType<typeof DateTimeFormat>
  try {
    formatter = new DateTimeFormat('en', {
      year: 'numeric',
      get timeZone() {
        delete DateTimeFormat.localeData.en
        return 'UTC'
      },
    })
  } finally {
    DateTimeFormat.localeData.en = localeData
  }
  expect(formatter.format(0)).toBe('1970')
})

it('uses the registered default locale without invoking a public getter', () => {
  const original = Object.getOwnPropertyDescriptor(
    DateTimeFormat,
    '__defaultLocale'
  )!
  const availableLocales = DateTimeFormat.availableLocales
  try {
    DateTimeFormat.availableLocales = new Set()
    Object.defineProperty(DateTimeFormat, '__defaultLocale', {
      configurable: true,
      get() {
        throw new Error('Read public __defaultLocale')
      },
    })
    DateTimeFormat.__addLocaleData(en as any)
    // Force the registered fallback regardless of the host locale.
    DateTimeFormat.availableLocales.clear()
    expect(
      new DateTimeFormat(undefined, {
        localeMatcher: 'lookup',
        timeZone: 'UTC',
      }).resolvedOptions().locale
    ).toBe('en')
  } finally {
    Object.defineProperty(DateTimeFormat, '__defaultLocale', original)
    DateTimeFormat.availableLocales = availableLocales
  }
})

it.each([
  ['get', 'best fit'],
  ['get', 'lookup'],
  ['set', 'best fit'],
  ['set', 'lookup'],
] as const)(
  'formats through private cold/warm caches without WeakMap.prototype.%s (%s)',
  (method, localeMatcher) => {
    const create = () =>
      new DateTimeFormat('en', {
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        timeZone: 'UTC',
        localeMatcher,
      })
    const epoch = Date.UTC(2024, 0, 2)
    for (const warm of [false, true]) {
      const formatter = create()
      if (warm) formatter.formatToParts(epoch)
      const original = WeakMap.prototype[method]
      let actual: string[] | undefined, error: unknown
      try {
        WeakMap.prototype[method] = () => {
          throw new Error(`Mutable WeakMap.${method}`)
        }
        actual = [
          formatter.format(epoch),
          formatter
            .formatToParts(epoch)
            .map(part => part.value)
            .join(''),
          formatter.formatRange(epoch, epoch),
          formatter
            .formatRangeToParts(epoch, epoch)
            .map(part => part.value)
            .join(''),
          create().format(epoch),
        ]
      } catch (caught) {
        error = caught
      } finally {
        Object.defineProperty(WeakMap.prototype, method, {value: original})
      }
      expect(error, `warm=${warm}: ${(error as Error)?.stack}`).toBeUndefined()
      expect(actual).toEqual(Array(5).fill('01/02/2024'))
    }
  }
)

it('reloads locale patterns without public WeakMap cache methods', () => {
  const {get, set, delete: remove} = WeakMap.prototype
  let actual: string | undefined, error: unknown
  try {
    const poison = () => {
      throw new Error('Mutable WeakMap method')
    }
    WeakMap.prototype.get =
      WeakMap.prototype.set =
      WeakMap.prototype.delete =
        poison
    DateTimeFormat.__addLocaleData(en as any)
    actual = new DateTimeFormat('en', {
      year: 'numeric',
      timeZone: 'UTC',
    }).format(0)
  } catch (caught) {
    error = caught
  } finally {
    WeakMap.prototype.get = get
    WeakMap.prototype.set = set
    WeakMap.prototype.delete = remove
  }
  expect(error, (error as Error)?.stack).toBeUndefined()
  expect(actual).toBe('1970')
})

// Range rendering already supplies local time and native number formatters.
function renderer(pattern: string, numberingSystem = 'latn') {
  const epoch = BigInt('1704164645987000000') // 2024-01-02T03:04:05.987Z
  const formatter = new DateTimeFormat('en', {
    year: '2-digit',
    hour: 'numeric',
    fractionalSecondDigits: 2,
    numberingSystem,
    hourCycle: 'h23',
    timeZone: 'UTC',
  })
  const slots = getInternalSlots(formatter)
  const patternParts = PartitionPattern<IntlDateTimeFormatPart['type']>(pattern)
  const localTime = ToLocalTime(epoch, slots.calendar!, slots.timeZone, {
    tzData: DateTimeFormat.tzData,
  })
  const options = {numberingSystem, useGrouping: false}
  const numberFormatters = {
    nf: new Intl.NumberFormat('en', options).format,
    nf2: new Intl.NumberFormat('en', {...options, minimumIntegerDigits: 2})
      .format,
    nf3: new Intl.NumberFormat('en', {...options, minimumIntegerDigits: 2})
      .format,
  }
  return () =>
    FormatDateTimePattern(formatter, patternParts, epoch, false, {
      getInternalSlots,
      localeData: DateTimeFormat.localeData,
      getDefaultTimeZone: () => 'UTC',
      tzData: DateTimeFormat.tzData,
      rangeFormatOptions: {localTime, numberFormatters},
    })
}

it('retains unknown fields in pattern order with an ILND value', () => {
  const parts = renderer('A{customField}B{year}C{anotherField}')()
  expect(parts.map(part => part.type)).toEqual([
    'literal',
    'unknown',
    'literal',
    'year',
    'literal',
    'unknown',
  ])
  expect(parts[1].value).toBe('customField:1704164645987000000')
  expect(parts[5].value).toBe('anotherField:1704164645987000000')
})

it.each([
  ['latn', '24'],
  ['adlm', '\u{1E952}\u{1E954}'],
])(
  'keeps the final two %s code points for a two-digit year',
  (numberingSystem, value) => {
    expect(renderer('{year}', numberingSystem)()).toEqual([
      {type: 'year', value},
    ])
  }
)

it.each([
  'iterator',
  'push',
  'index setter',
  'Math.floor',
  'Array.from',
  'slice',
  'join',
  'string iterator',
])('renders private pattern records without observing %s', hook => {
  const render = renderer('A{year}B{fractionalSecondDigits}C', 'adlm')
  const expected = render()
  const define = Object.defineProperty
  const poison = () => {
    throw new Error(hook)
  }
  const owner =
    hook === 'Math.floor'
      ? Math
      : hook === 'Array.from'
        ? Array
        : hook === 'string iterator'
          ? String.prototype
          : Array.prototype
  const key =
    hook === 'iterator' || hook === 'string iterator'
      ? Symbol.iterator
      : hook === 'index setter'
        ? '0'
        : hook === 'Math.floor'
          ? 'floor'
          : hook === 'Array.from'
            ? 'from'
            : hook
  const descriptor = Object.getOwnPropertyDescriptor(owner, key)
  const replacement =
    hook === 'index setter'
      ? ({
          __proto__: null,
          configurable: true,
          set: poison,
        } as PropertyDescriptor)
      : ({
          __proto__: null,
          configurable: true,
          writable: true,
          value: poison,
        } as PropertyDescriptor)
  let actual: unknown, error: unknown
  try {
    define(owner, key, replacement)
    actual = render()
  } catch (caught) {
    error = caught
  } finally {
    if (descriptor) define(owner, key, descriptor)
    else Reflect.deleteProperty(owner, key)
  }
  expect(error).toBeUndefined()
  expect(actual).toEqual(expected)
})

it('expands range patterns when a locale first formats, not when it is registered', () => {
  const raw = en as unknown as RawDateTimeLocaleData
  let reads = 0
  const track = (data: RawDateTimeLocaleData['data']) => ({
    ...data,
    intervalFormats: Object.defineProperty({...data.intervalFormats}, 'yMMMd', {
      enumerable: true,
      get() {
        reads++
        return data.intervalFormats.yMMMd
      },
    }),
  })
  const data = track(raw.data)
  data.calendarData = Object.fromEntries(
    Object.entries(raw.data.calendarData ?? {}).map(([calendar, fields]) => [
      calendar,
      track(fields as RawDateTimeLocaleData['data']),
    ])
  ) as typeof data.calendarData
  const range = (locale: string) =>
    new DateTimeFormat(locale, {
      dateStyle: 'medium',
      timeZone: 'UTC',
    }).formatRange(0, 86_400_000)

  DateTimeFormat.__addLocaleData({locale: 'en-IE', data})
  expect(reads).toBe(0)
  expect(range('en-IE')).toBe(range('en'))
  expect(reads).toBeGreaterThan(0)
})

it('rejects an invalid style pattern when the locale is registered', () => {
  const raw = en as unknown as RawDateTimeLocaleData
  expect(() =>
    DateTimeFormat.__addLocaleData({
      locale: 'en-ZA',
      data: {...raw.data, timeFormat: {...raw.data.timeFormat, short: 'Q'}},
    })
  ).toThrow(RangeError)
  expect(DateTimeFormat.localeData['en-ZA']).toBeUndefined()
})
