import {DateTimeFormat} from '#packages/intl-datetimeformat/core'
import allData from '@formatjs_generated/tz/all-tz.js'
import {
  installDateLocaleMethods,
  toLocaleDateString,
  toLocaleString,
  toLocaleTimeString,
} from '#packages/intl-datetimeformat/to_locale_string'
import bg from '#packages/intl-datetimeformat/tests/locale-data/bg.json' with {type: 'json'}
import bs from '#packages/intl-datetimeformat/tests/locale-data/bs.json' with {type: 'json'}
import ca from '#packages/intl-datetimeformat/tests/locale-data/ca.json' with {type: 'json'}
import cs from '#packages/intl-datetimeformat/tests/locale-data/cs.json' with {type: 'json'}
import de from '#packages/intl-datetimeformat/tests/locale-data/de.json' with {type: 'json'}
import en from '#packages/intl-datetimeformat/tests/locale-data/en.json' with {type: 'json'}
import enGB from '#packages/intl-datetimeformat/tests/locale-data/en-GB.json' with {type: 'json'}
import eu from '#packages/intl-datetimeformat/tests/locale-data/eu.json' with {type: 'json'}
import fa from '#packages/intl-datetimeformat/tests/locale-data/fa.json' with {type: 'json'}
import fi from '#packages/intl-datetimeformat/tests/locale-data/fi.json' with {type: 'json'}
import hiLatn from '#packages/intl-datetimeformat/tests/locale-data/hi-Latn.json' with {type: 'json'}
import hr from '#packages/intl-datetimeformat/tests/locale-data/hr.json' with {type: 'json'}
import ja from '#packages/intl-datetimeformat/tests/locale-data/ja.json' with {type: 'json'}
import ko from '#packages/intl-datetimeformat/tests/locale-data/ko.json' with {type: 'json'}
import ptPT from '#packages/intl-datetimeformat/tests/locale-data/pt-PT.json' with {type: 'json'}
import ru from '#packages/intl-datetimeformat/tests/locale-data/ru.json' with {type: 'json'}
import sq from '#packages/intl-datetimeformat/tests/locale-data/sq.json' with {type: 'json'}
import th from '#packages/intl-datetimeformat/tests/locale-data/th.json' with {type: 'json'}
import yue from '#packages/intl-datetimeformat/tests/locale-data/yue.json' with {type: 'json'}
import zhHans from '#packages/intl-datetimeformat/tests/locale-data/zh-Hans.json' with {type: 'json'}
import zhHant from '#packages/intl-datetimeformat/tests/locale-data/zh-Hant.json' with {type: 'json'}
import {describe, expect, it} from 'vitest'
DateTimeFormat.__addLocaleData(
  ...([
    bg,
    bs,
    ca,
    cs,
    de,
    en,
    enGB,
    eu,
    fa,
    fi,
    hiLatn,
    hr,
    ja,
    ko,
    ptPT,
    ru,
    sq,
    th,
    yue,
    zhHans,
    zhHant,
  ] as any[])
)
DateTimeFormat.__addTZData(allData)

it.each([
  ['+05:30', 0, 'GMT+05:30'],
  ['America/Los_Angeles', Date.UTC(1880, 0, 1), 'GMT-07:52:58'],
] as const)(
  'preserves RegExp statics when rendering a GMT offset for %s',
  (timeZone, time, expected) => {
    const formatter = new DateTimeFormat('en', {
      timeZone,
      hour: 'numeric',
      timeZoneName: 'longOffset',
    })
    ;/sent(inel)/.exec('sentinel')
    const before = [RegExp.lastMatch, RegExp.$1]
    const parts = formatter.formatToParts(time)
    const after = [RegExp.lastMatch, RegExp.$1]
    expect(after).toEqual(before)
    expect(parts).toContainEqual({type: 'timeZoneName', value: expected})
  }
)

it('formats date fields with a time-zone name without adding a clock time', () => {
  const date = new Date(Date.UTC(2026, 0, 15, 15, 30))
  const zone = {timeZone: 'America/New_York', timeZoneName: 'short'} as const
  for (const formatMatcher of ['basic', 'best fit'] as const) {
    const defaults = new DateTimeFormat('en', {...zone, formatMatcher})
    const explicit = new DateTimeFormat('en', {
      ...zone,
      formatMatcher,
      year: 'numeric',
      month: 'short',
      day: 'numeric',
    })
    expect(defaults.format(date)).toBe('1/15/2026, EST')
    expect(explicit.format(date)).toBe('Jan 15, 2026, EST')
    for (const formatter of [defaults, explicit]) {
      expect(formatter.resolvedOptions()).not.toHaveProperty('hour')
      expect(formatter.resolvedOptions()).not.toHaveProperty('hourCycle')
      expect(formatter.resolvedOptions()).not.toHaveProperty('hour12')
    }
  }
  expect(toLocaleDateString(date, 'en', zone)).toBe('1/15/2026, EST')
})

it.each([
  [
    'en',
    'America/New_York',
    {weekday: 'long', timeZoneName: 'short'},
    'Thursday, EST',
  ],
  [
    'en',
    'America/New_York',
    {month: 'long', day: 'numeric', timeZoneName: 'long'},
    'January 15 at Eastern Standard Time',
  ],
  ['de', 'Europe/Berlin', {timeZoneName: 'short'}, '15.1.2026, MEZ'],
  ['en-GB', 'UTC', {timeZoneName: 'short'}, '15/01/2026, UTC'],
  [
    'en-GB',
    'UTC',
    {
      weekday: 'short',
      year: 'numeric',
      month: 'numeric',
      day: 'numeric',
      timeZoneName: 'short',
    },
    'Thu, 15/01/2026, UTC',
  ],
] as const)(
  'keeps date and zone fields for %s in %s',
  (locale, timeZone, options, expected) => {
    const time = Date.UTC(2026, 0, 15, 15, 30)
    const formatter = new DateTimeFormat(locale, {timeZone, ...options})
    expect(formatter.format(time)).toBe(expected)
    expect(formatter.resolvedOptions()).not.toHaveProperty('hour')
    expect(formatter.resolvedOptions()).not.toHaveProperty('hourCycle')
    expect(formatter.resolvedOptions()).not.toHaveProperty('hour12')
  }
)

it('retains resolved locale data when a later option reloads it', () => {
  const time = Date.UTC(2024, 5, 3)
  const options = {dateStyle: 'short', timeZone: 'UTC'} as const
  const reloaded = {
    ...en,
    data: {
      ...en.data,
      dateFormat: {...en.data.dateFormat, short: 'yyyy-MM-dd'},
    },
  }
  const original = new DateTimeFormat('en', options).format(time)

  try {
    const formatter = new DateTimeFormat('en', {
      ...options,
      get year() {
        // @ts-ignore JSON fixture fields are inferred as strings.
        DateTimeFormat.__addLocaleData(reloaded)
        return undefined
      },
    })
    // ECMA-402 §11.1.2 step 13 retains the record before component reads.
    // https://tc39.es/ecma402/#sec-createdatetimeformat
    expect(formatter.format(time)).toBe(original)
    expect(new DateTimeFormat('en', options).format(time)).toBe('2024-06-03')
  } finally {
    // @ts-ignore JSON fixture fields are inferred as strings.
    DateTimeFormat.__addLocaleData(en)
  }
})

it('uses AM/PM when a flexible day-period name exists only on a prototype', () => {
  const entry = {
    ...en,
    data: {...en.data, dayPeriods: {...en.data.dayPeriods}},
  }
  entry.data.dayPeriods.long = Object.create({
    get morning1() {
      throw new Error('read inherited day-period name')
    },
  })
  const rule = {name: 'morning1', from: 0, before: 43_200_000}
  Object.setPrototypeOf(rule, {
    get at() {
      throw new Error('read inherited exact-time rule')
    },
  })
  entry.data.dayPeriodRules = [rule]
  try {
    // @ts-ignore JSON fixture fields are inferred as strings.
    DateTimeFormat.__addLocaleData(entry)
    const formatter = new DateTimeFormat('en', {
      timeZone: 'UTC',
      dayPeriod: 'long',
    })
    expect(formatter.formatToParts(9 * 3_600_000)).toEqual([
      {type: 'dayPeriod', value: entry.data.am},
    ])
  } finally {
    // @ts-ignore JSON fixture fields are inferred as strings.
    DateTimeFormat.__addLocaleData(en)
  }
})

it.each([
  'dayPeriodRules',
  'dayPeriods',
  'rangeFormatOptions',
  'gregory',
] as const)('formats when omitted %s has an inherited getter', key => {
  const entry = {...en, data: {...en.data}}
  const missingDayPeriodData = key === 'dayPeriodRules' || key === 'dayPeriods'
  if (missingDayPeriodData) Reflect.deleteProperty(entry.data, key)
  const original = Object.getOwnPropertyDescriptor(Object.prototype, key)
  const morning = 9 * 3_600_000
  let parts: ReturnType<InstanceType<typeof DateTimeFormat>['formatToParts']>
  let range: ReturnType<
    InstanceType<typeof DateTimeFormat>['formatRangeToParts']
  >
  try {
    // @ts-ignore JSON fixture fields are inferred as strings.
    DateTimeFormat.__addLocaleData(entry)
    const formatter = new DateTimeFormat('en', {
      timeZone: 'UTC',
      dayPeriod: 'long',
    })
    Object.defineProperty(Object.prototype, key, {
      configurable: true,
      get() {
        throw new Error(`read inherited ${key}`)
      },
    })
    parts = formatter.formatToParts(morning)
    range = formatter.formatRangeToParts(morning, morning + 3_600_000)
  } finally {
    if (original) Object.defineProperty(Object.prototype, key, original)
    else Reflect.deleteProperty(Object.prototype, key)
    // @ts-ignore JSON fixture fields are inferred as strings.
    DateTimeFormat.__addLocaleData(en)
  }
  const value = missingDayPeriodData ? entry.data.am : 'in the morning'
  expect(parts).toEqual([{type: 'dayPeriod', value}])
  expect(range).toEqual([{type: 'dayPeriod', value, source: 'shared'}])
})

it('uses an own zone label when a specific name exists only on a prototype', () => {
  const entry = {
    ...en,
    data: {...en.data, timeZoneName: {...en.data.timeZoneName}},
  }
  const zone = {long: ['Standard test label', 'Summer test label']}
  Object.setPrototypeOf(zone, {
    get longStandard() {
      throw new Error('read inherited specific zone name')
    },
  })
  Object.assign(entry.data.timeZoneName, {UTC: zone})
  try {
    // @ts-ignore JSON fixture fields are inferred as strings.
    DateTimeFormat.__addLocaleData(entry)
    const formatter = new DateTimeFormat('en', {
      timeZone: 'UTC',
      timeZoneName: 'long',
      hour: 'numeric',
    })
    expect(formatter.formatToParts(0)).toContainEqual({
      type: 'timeZoneName',
      value: 'Standard test label',
    })
  } finally {
    // @ts-ignore JSON fixture fields are inferred as strings.
    DateTimeFormat.__addLocaleData(en)
  }
})

it.each([
  'toLocaleString',
  'toLocaleDateString',
  'toLocaleTimeString',
] as const)('%s keeps invalid dates and option errors distinct', name => {
  const prototype = Date.prototype
  const names = [
    'toLocaleString',
    'toLocaleDateString',
    'toLocaleTimeString',
  ] as const
  const descriptors = Object.getOwnPropertyDescriptors(prototype)
  installDateLocaleMethods()
  try {
    const method = prototype[name]
    const options = {
      get timeZone(): never {
        throw new Error('timeZone read')
      },
    }

    expect(method.length).toBe(0)
    expect(Reflect.apply(method, new Date(NaN), ['en', options])).toBe(
      'Invalid Date'
    )
    expect(() => Reflect.apply(method, 0, ['en', options])).toThrow(TypeError)
    expect(() => Reflect.apply(method, new Date(0), ['en', options])).toThrow(
      'timeZone read'
    )
  } finally {
    for (const name of names) {
      Object.defineProperty(prototype, name, descriptors[name])
    }
  }
})

it('preserves CLDR standalone weekday context inside full dates', () => {
  const formatter = new DateTimeFormat('fi', {
    timeZone: 'UTC',
    dateStyle: 'full',
  })
  expect(formatter.format(Date.UTC(2024, 0, 15))).toBe(
    'maanantai 15. tammikuuta 2024'
  )
})

it('uses atTime connectors for single date and time styles', () => {
  const formatter = new DateTimeFormat('fi', {
    timeZone: 'UTC',
    dateStyle: 'medium',
    timeStyle: 'short',
  })
  expect(formatter.format(Date.UTC(2024, 0, 15, 10, 15))).toBe(
    '15.1.2024 klo 10.15'
  )
})

const tests: Array<{
  options: Intl.DateTimeFormatOptions
  ko: string
  en: string
}> = [
  {
    options: {
      weekday: 'long',
      era: 'long',
      year: 'numeric',
      month: 'numeric',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      second: 'numeric',
      hour12: true,
      timeZone: 'UTC',
      timeZoneName: 'long',
    },
    ko: '서기 2020/6/16 (화요일) 오전 4시 48분 20초 협정 세계시',
    en: 'Tuesday, 6/16/2020 Anno Domini, 4:48:20 AM Coordinated Universal Time',
  },
  {
    options: {
      weekday: 'long',
      era: 'long',
      year: 'numeric',
      month: 'numeric',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      second: 'numeric',
      hour12: true,
      timeZone: 'America/New_York',
      timeZoneName: 'short',
    },
    ko: '서기 2020/6/16 (화요일) 오전 12시 48분 20초 GMT-4',
    en: 'Tuesday, 6/16/2020 Anno Domini, 12:48:20 AM EDT',
  },
  {
    options: {
      weekday: 'long',
      era: 'long',
      year: 'numeric',
      month: 'numeric',
      day: '2-digit',
      hour: 'numeric',
      minute: 'numeric',
      second: 'numeric',
      hour12: true,
      timeZone: 'America/New_York',
      timeZoneName: 'short',
    },
    ko: '서기 2020/6/16 (화요일) 오전 12시 48분 20초 GMT-4',
    en: 'Tuesday, 6/16/2020 Anno Domini, 12:48:20 AM EDT',
  },
  {
    options: {
      weekday: 'long',
      era: 'long',
      year: 'numeric',
      month: 'numeric',
      day: '2-digit',
      hour: 'numeric',
      minute: 'numeric',
      second: 'numeric',
      timeZone: 'America/New_York',
      timeZoneName: 'short',
    },
    ko: '서기 2020/6/16 (화요일) 오전 12시 48분 20초 GMT-4',
    en: 'Tuesday, 6/16/2020 Anno Domini, 12:48:20 AM EDT',
  },
  {
    options: {
      weekday: 'long',
      era: 'long',
      year: 'numeric',
      month: 'numeric',
      day: '2-digit',
      hour: '2-digit',
      minute: 'numeric',
      second: 'numeric',
      timeZone: 'America/Los_Angeles',
      timeZoneName: 'short',
    },
    ko: '서기 2020/6/15 (월요일) 오후 09시 48분 20초 GMT-7',
    en: 'Monday, 6/15/2020 Anno Domini, 09:48:20 PM PDT',
  },
  {
    options: {
      weekday: 'long',
      era: 'long',
      year: '2-digit',
      month: 'long',
      day: '2-digit',
      hour: '2-digit',
      minute: 'numeric',
      second: 'numeric',
      timeZone: 'America/Los_Angeles',
      timeZoneName: 'short',
    },
    ko: '서기 20년 6월 15일 월요일 오후 09시 48분 20초 GMT-7',
    en: 'Monday, June 15, 20 Anno Domini at 09:48:20 PM PDT',
  },
  {
    options: {
      weekday: 'long',
      era: 'long',
      year: '2-digit',
      month: 'short',
      day: '2-digit',
      hour: '2-digit',
      minute: 'numeric',
      second: 'numeric',
      timeZone: 'America/Los_Angeles',
      timeZoneName: 'short',
    },
    ko: '서기 20년 6월 15일 월요일 오후 09시 48분 20초 GMT-7',
    en: 'Monday, Jun 15, 20 Anno Domini, 09:48:20 PM PDT',
  },
  {
    options: {
      weekday: 'long',
      era: 'long',
      year: '2-digit',
      month: 'narrow',
      day: '2-digit',
      hour: '2-digit',
      minute: 'numeric',
      second: 'numeric',
      timeZone: 'America/Los_Angeles',
      timeZoneName: 'short',
    },
    ko: '서기 20년 6월 15일 월요일 오후 09시 48분 20초 GMT-7',
    en: 'Monday, J 15, 20 Anno Domini, 09:48:20 PM PDT',
  },
  {
    options: {
      weekday: 'long',
      era: 'short',
      year: '2-digit',
      month: 'narrow',
      day: '2-digit',
      hour: '2-digit',
      minute: 'numeric',
      second: 'numeric',
      timeZone: 'America/Los_Angeles',
      timeZoneName: 'short',
    },
    ko: 'AD 20년 6월 15일 월요일 오후 09시 48분 20초 GMT-7',
    en: 'Monday, J 15, 20 AD, 09:48:20 PM PDT',
  },
  {
    options: {
      weekday: 'narrow',
      era: 'short',
      year: '2-digit',
      month: 'narrow',
      day: '2-digit',
      hour: '2-digit',
      minute: 'numeric',
      second: 'numeric',
      timeZone: 'America/Los_Angeles',
      timeZoneName: 'short',
    },
    ko: 'AD 20년 6월 15일 (월) 오후 09시 48분 20초 GMT-7',
    en: 'M, J 15, 20 AD, 09:48:20 PM PDT',
  },
  {
    options: {
      weekday: 'short',
      era: 'short',
      year: '2-digit',
      month: 'narrow',
      day: '2-digit',
      hour: '2-digit',
      minute: 'numeric',
      second: 'numeric',
      timeZone: 'America/Los_Angeles',
      timeZoneName: 'short',
    },
    ko: 'AD 20년 6월 15일 (월) 오후 09시 48분 20초 GMT-7',
    en: 'Mon, J 15, 20 AD, 09:48:20 PM PDT',
  },
  {
    options: {dateStyle: 'full', timeZone: 'America/Los_Angeles'},
    ko: '2020년 6월 15일 월요일',
    en: 'Monday, June 15, 2020',
  },
  {
    options: {dateStyle: 'long', timeZone: 'America/Los_Angeles'},
    ko: '2020년 6월 15일',
    en: 'June 15, 2020',
  },
  {
    options: {dateStyle: 'medium', timeZone: 'America/Los_Angeles'},
    ko: '2020. 6. 15.',
    en: 'Jun 15, 2020',
  },
  {
    options: {dateStyle: 'short', timeZone: 'America/Los_Angeles'},
    ko: '20. 6. 15.',
    en: '6/15/20',
  },
  {
    options: {timeStyle: 'full', timeZone: 'America/Los_Angeles'},
    ko: '오후 9시 48분 20초 미 태평양 하계 표준시',
    en: '9:48:20 PM Pacific Daylight Time',
  },
  {
    options: {timeStyle: 'long', timeZone: 'America/Los_Angeles'},
    ko: '오후 9시 48분 20초 GMT-7',
    en: '9:48:20 PM PDT',
  },
  {
    options: {timeStyle: 'medium', timeZone: 'America/Los_Angeles'},
    ko: '오후 9:48:20',
    en: '9:48:20 PM',
  },
  {
    options: {timeStyle: 'short', timeZone: 'America/Los_Angeles'},
    ko: '오후 9:48',
    en: '9:48 PM',
  },
  {
    options: {
      dateStyle: 'long',
      timeStyle: 'full',
      timeZone: 'America/Los_Angeles',
    },
    ko: '2020년 6월 15일 오후 9시 48분 20초 미 태평양 하계 표준시',
    en: 'June 15, 2020 at 9:48:20 PM Pacific Daylight Time',
  },
  {
    options: {
      dateStyle: 'medium',
      timeStyle: 'long',
      timeZone: 'America/Los_Angeles',
    },
    ko: '2020. 6. 15. 오후 9시 48분 20초 GMT-7',
    en: 'Jun 15, 2020, 9:48:20 PM PDT',
  },
  {
    options: {
      dateStyle: 'short',
      timeStyle: 'medium',
      timeZone: 'America/Los_Angeles',
    },
    ko: '20. 6. 15. 오후 9:48:20',
    en: '6/15/20, 9:48:20 PM',
  },
  {
    options: {
      dateStyle: 'full',
      timeStyle: 'short',
      timeZone: 'America/Los_Angeles',
    },
    ko: '2020년 6월 15일 월요일 오후 9:48',
    en: 'Monday, June 15, 2020 at 9:48 PM',
  },
]

const TS = 1592282900463

// console.log(
//   JSON.stringify(
//     tests.map(({options}) => ({
//       options,
//       ko: new Intl.DateTimeFormat('ko', options).format(TS),
//       en: new Intl.DateTimeFormat('en', options).format(TS),
//     }))
//   )
// );

describe('format', function () {
  it('uses localized Korean day periods, GH #6927', function () {
    const date = new Date('2026-07-27T09:30:00+09:00')
    const formatter = new DateTimeFormat('ko', {
      hour: 'numeric',
      minute: 'numeric',
      hour12: true,
      timeZone: 'Asia/Seoul',
    })

    expect(formatter.format(date)).toBe('오전 9:30')
    expect(formatter.formatToParts(date)).toContainEqual({
      type: 'dayPeriod',
      value: '오전',
    })
  })

  tests.forEach(({options, en, ko}) => {
    it(`resolvedOptions ${JSON.stringify(options)}`, function () {
      const resolvedOptions = new DateTimeFormat(
        'ko',
        options
      ).resolvedOptions()
      const result: Record<string, any> = {}
      Object.keys(options).forEach(
        k => (result[k] = resolvedOptions[k as 'day'])
      )
      expect(result).toEqual(options)
    })
    it(`ko ${JSON.stringify(options)}`, function () {
      expect(new DateTimeFormat('ko', options).format(TS)).toBe(ko)
    })
    it(`en ${JSON.stringify(options)}`, function () {
      expect(new DateTimeFormat('en', options).format(TS)).toBe(en)
    })
  })
})

describe('toLocaleString', function () {
  tests.forEach(({options, en, ko}) => {
    it(`ko ${JSON.stringify(options)}`, function () {
      expect(toLocaleString(new Date(TS), 'ko', options)).toBe(ko)
    })
    it(`en ${JSON.stringify(options)}`, function () {
      expect(toLocaleString(new Date(TS), 'en', options)).toBe(en)
    })
  })

  it('defaults to date and time when only timeZone is set, GH #6891', function () {
    const date = new Date('2077-01-02T09:15:25Z')
    expect(toLocaleString(date, 'en-US', {timeZone: 'Europe/Warsaw'})).toMatch(
      /^1\/2\/2077, 10:15:25/
    )
  })
})

describe('toLocaleDateString', function () {
  it('ko', function () {
    expect(toLocaleDateString(new Date(TS), 'ko')).toBe('2020/6/16')
  })
  it('en', function () {
    expect(toLocaleDateString(new Date(TS), 'en')).toBe('6/16/2020')
  })
})

describe('toLocaleTimeString', function () {
  it('ko', function () {
    expect(toLocaleTimeString(new Date(TS), 'ko', {timeZone: 'UTC'})).toBe(
      '오전 4:48:20'
    )
  })
  it('en', function () {
    expect(toLocaleTimeString(new Date(TS), 'en', {timeZone: 'UTC'})).toBe(
      '4:48:20\u202fAM'
    )
  })
})

// Test for issue #5134: Stand-alone month forms
describe('stand-alone month forms (issue #5134)', function () {
  it('Russian: stand-alone month should use nominative case', function () {
    const date = new Date(2023, 9, 15) // October 15, 2023
    const standAloneMonth = new DateTimeFormat('ru', {
      month: 'long',
    }).format(date)
    const formatMonth = new DateTimeFormat('ru', {
      day: 'numeric',
      month: 'long',
    }).format(date)

    // Stand-alone month should be "октябрь" (nominative)
    expect(standAloneMonth).toBe('октябрь')
    // Format month (with day) should be "15 октября" (genitive)
    expect(formatMonth).toBe('15 октября')
  })

  it('Russian: different months in stand-alone form', function () {
    const january = new Date(2023, 0, 1)
    const february = new Date(2023, 1, 1)
    const march = new Date(2023, 2, 1)

    const fmt = new DateTimeFormat('ru', {month: 'long'})

    expect(fmt.format(january)).toBe('январь')
    expect(fmt.format(february)).toBe('февраль')
    expect(fmt.format(march)).toBe('март')
  })

  it('Russian: format form with day uses genitive case', function () {
    const january = new Date(2023, 0, 15)
    const february = new Date(2023, 1, 15)
    const march = new Date(2023, 2, 15)

    const fmt = new DateTimeFormat('ru', {day: 'numeric', month: 'long'})

    expect(fmt.format(january)).toBe('15 января')
    expect(fmt.format(february)).toBe('15 февраля')
    expect(fmt.format(march)).toBe('15 марта')
  })
})

describe('stand-alone weekday forms', function () {
  // Thursday, January 1, 2026
  const date = new Date(Date.UTC(2026, 0, 1, 13, 5))

  it('German: weekday alone uses the stand-alone abbreviation', function () {
    expect(
      new DateTimeFormat('de', {weekday: 'short', timeZone: 'UTC'}).format(date)
    ).toBe('Do')
  })

  it('German: weekday with a day or a time keeps the format abbreviation', function () {
    expect(
      new DateTimeFormat('de', {
        weekday: 'short',
        day: 'numeric',
        timeZone: 'UTC',
      }).format(date)
    ).toBe('Do., 1.')
    expect(
      new DateTimeFormat('de', {
        weekday: 'short',
        hour: 'numeric',
        minute: '2-digit',
        timeZone: 'UTC',
      }).format(date)
    ).toBe('Do., 13:05')
  })

  it('Finnish: weekday alone uses the nominative', function () {
    expect(
      new DateTimeFormat('fi', {weekday: 'long', timeZone: 'UTC'}).format(date)
    ).toBe('torstai')
    expect(
      new DateTimeFormat('fi', {
        weekday: 'long',
        day: 'numeric',
        month: 'numeric',
        timeZone: 'UTC',
      }).format(date)
    ).toBe('torstaina 1.1.')
  })
})

// Test for issue #4270: Bosnian month formatting
describe('Bosnian month formatting (issue #4270)', function () {
  it('should format with full datetime options including long month', function () {
    const date = new Date(Date.UTC(2024, 10, 15, 14, 30, 45)) // November 15, 2024, 14:30:45 UTC
    const fmt = new DateTimeFormat('bs-BA', {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      second: 'numeric',
      timeZone: 'UTC',
    })

    const result = fmt.format(date)

    // Should produce correct format with "novembar" for November (not "M11")
    expect(result).toBe('petak, 15. novembar 2024. u 14:30:45')
  })
})

it('formats flexible day periods at exact and wrapping boundaries', () => {
  const date = (hour: number, minute = 0, second = 0, millisecond = 0) =>
    Date.UTC(2020, 0, 2, hour, minute, second, millisecond)
  for (const dayPeriod of ['narrow', 'short', 'long'] as const) {
    const formatter = new DateTimeFormat('en', {timeZone: 'UTC', dayPeriod})
    expect(formatter.format(date(0))).toBe('in the morning')
    expect(formatter.format(date(11, 59, 59, 999))).toBe('in the morning')
    expect(formatter.format(date(12))).toBe(
      dayPeriod === 'narrow' ? 'n' : 'noon'
    )
    expect(formatter.format(date(12, 0, 0, 1))).toBe('in the afternoon')
    expect(formatter.format(date(18))).toBe('in the evening')
    expect(formatter.format(date(21))).toBe('at night')
    expect(formatter.formatToParts(date(18))).toEqual([
      {type: 'dayPeriod', value: 'in the evening'},
    ])
    expect(formatter.formatRange(date(1), date(2))).toBe('in the morning')
  }
  const russian = new DateTimeFormat('ru', {timeZone: 'UTC', dayPeriod: 'long'})
  expect(russian.format(date(0))).toBe('ночи')
  expect(russian.format(date(23))).toBe('ночи')
})

it.each(['narrow', 'short', 'long'] as const)(
  'keeps a 2-digit hour with a %s day period on a 24-hour clock',
  dayPeriod => {
    const morning = Date.UTC(2020, 0, 2, 7)
    const options = {timeZone: 'UTC', hour: '2-digit', dayPeriod} as const
    const german = new DateTimeFormat('de', options)
    expect(german.format(morning)).toBe('07 Uhr')
    expect(german.formatRange(morning, morning + 7_200_000)).toBe('07–09 Uhr')
    expect(german.resolvedOptions()).toMatchObject({
      hour: '2-digit',
      hourCycle: 'h23',
    })
    expect(german.resolvedOptions().dayPeriod).toBeUndefined()

    const english = {hourCycle: 'h23', ...options} as const
    expect(new DateTimeFormat('en', english).format(morning)).toBe('07')
    // A 12-hour clock shows both.
    expect(new DateTimeFormat('en', options).format(morning)).toBe(
      '07 in the morning'
    )
  }
)

it('selects noon using the displayed time precision', () => {
  const hour = new DateTimeFormat('en', {
    timeZone: 'UTC',
    hour: 'numeric',
    hourCycle: 'h12',
    dayPeriod: 'long',
  })
  const dayPeriod = new DateTimeFormat('en', {
    timeZone: 'UTC',
    dayPeriod: 'long',
  })
  const start = Date.UTC(2024, 0, 15, 12, 15)
  const end = Date.UTC(2024, 0, 15, 12, 45)
  expect(hour.format(start)).toBe('12 noon')
  expect(hour.formatRange(start, end)).toBe('12 noon')
  expect(dayPeriod.format(start)).toBe('in the afternoon')
})

it('keeps requested seconds without interpreting alternate labels as skeletons', () => {
  const formatter = new DateTimeFormat('en', {
    timeZone: 'UTC',
    hour: 'numeric',
    minute: 'numeric',
    second: 'numeric',
  })
  expect(formatter.format(Date.UTC(2020, 0, 2, 4, 48, 20))).toBe(
    '4:48:20\u202fAM'
  )
  expect(formatter.resolvedOptions()).toMatchObject({
    hour: 'numeric',
    minute: '2-digit',
    second: '2-digit',
  })
  expect(formatter.resolvedOptions().weekday).toBeUndefined()
})

it('ISO 8601 retains Gregorian era identities with its own patterns', () => {
  const formatter = new DateTimeFormat('en', {
    calendar: 'iso8601',
    timeZone: 'UTC',
    era: 'long',
    year: 'numeric',
  })
  expect(
    formatter
      .formatToParts(Date.UTC(2024, 0, 1))
      .find(part => part.type === 'era')?.value
  ).toBe('Anno Domini')
})

it.each([
  [
    'ja',
    {weekday: 'long', year: 'numeric', month: 'long', day: 'numeric'},
    '2023年7月4日火曜日',
  ],
  ['ja', {weekday: 'long', month: 'long', day: 'numeric'}, '7月4日火曜日'],
  [
    'ja',
    {
      weekday: 'long',
      era: 'short',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
    },
    '西暦2023年7月4日火曜日',
  ],
  [
    'ja',
    {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    },
    '2023年7月4日火曜日 12:30',
  ],
  [
    'ja',
    {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      minute: 'numeric',
    },
    '2023年7月4日火曜日 12:30',
  ],
  [
    'ja',
    {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      timeZoneName: 'short',
    },
    '2023年7月4日火曜日 UTC',
  ],
  ['ko', {weekday: 'long', month: 'long', day: 'numeric'}, '7월 4일 화요일'],
  [
    'ko',
    {
      weekday: 'long',
      era: 'short',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
    },
    'AD 2023년 7월 4일 화요일',
  ],
  [
    'ko',
    {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    },
    '2023년 7월 4일 화요일 12:30',
  ],
  [
    'ko',
    {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      minute: 'numeric',
    },
    '2023년 7월 4일 화요일 오후 12:30',
  ],
  [
    'ko',
    {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      timeZoneName: 'short',
    },
    '2023년 7월 4일 화요일 UTC',
  ],
  [
    'en',
    {
      weekday: 'long',
      era: 'short',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    },
    'Tuesday, July 4, 2023 AD at 12:30',
  ],
  [
    'en',
    {
      weekday: 'long',
      era: 'short',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      minute: 'numeric',
    },
    'Tuesday, July 4, 2023 AD at 12:30\u202fPM',
  ],
  [
    'en',
    {
      weekday: 'long',
      era: 'short',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      timeZoneName: 'short',
    },
    'Tuesday, July 4, 2023 AD at UTC',
  ],
  [
    'en-GB',
    {
      weekday: 'long',
      era: 'short',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    },
    'Tuesday, 4 July 2023 AD at 12:30',
  ],
  [
    'en-GB',
    {
      weekday: 'long',
      era: 'short',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      minute: 'numeric',
    },
    'Tuesday, 4 July 2023 AD at 12:30',
  ],
  [
    'en-GB',
    {
      weekday: 'long',
      era: 'short',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      timeZoneName: 'short',
    },
    'Tuesday, 4 July 2023 AD at UTC',
  ],
  [
    'hi-Latn',
    {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    },
    'Mangalwaar, 4 July 2023, 12:30 par',
  ],
  [
    'hi-Latn',
    {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      minute: 'numeric',
    },
    'Mangalwaar, 4 July 2023, 12:30\u202fPM par',
  ],
  [
    'hi-Latn',
    {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      timeZoneName: 'short',
    },
    'Mangalwaar, 4 July 2023, UTC par',
  ],
  [
    'th',
    {
      calendar: 'gregory',
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    },
    'วันอังคารที่ 4 กรกฎาคม 2023 เวลา 12:30 น.',
  ],
  [
    'th',
    {
      calendar: 'gregory',
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      minute: 'numeric',
    },
    'วันอังคารที่ 4 กรกฎาคม 2023 เวลา 12:30',
  ],
  [
    'pt-PT',
    {weekday: 'long', year: 'numeric', month: 'long', day: 'numeric'},
    'terça-feira, 4 de julho de 2023',
  ],
  [
    'pt-PT',
    {
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    },
    'terça-feira, 4 de julho de 2023 às 12:30',
  ],
] as Array<[string, Intl.DateTimeFormatOptions, string]>)(
  'long month and weekday preserve weekday literals and connectors for %s (%j)',
  (locale, options, expected) => {
    const date = Date.UTC(2023, 6, 4, 12, 30, 0)
    expect(
      new DateTimeFormat(locale, {timeZone: 'UTC', ...options}).format(date)
    ).toBe(expected)
  }
)

describe('timeZoneName punctuation and template precedence (#8613)', () => {
  const date = Date.UTC(2026, 6, 4, 18, 59, 5)
  const nextDay = Date.UTC(2026, 6, 5, 20, 15, 30)
  const baseOptions: Intl.DateTimeFormatOptions = {
    calendar: 'gregory',
    numberingSystem: 'latn',
    timeZone: 'Asia/Tokyo',
    hourCycle: 'h23',
  }
  const allTimeZoneNames = [
    'short',
    'long',
    'shortGeneric',
    'longGeneric',
    'shortOffset',
    'longOffset',
  ] as const

  it.each([
    ['zh-Hant', 'short', '03:59 [GMT+9]', '03:59:05 [GMT+9]'],
    ['zh-Hant', 'long', '03:59 [日本標準時間]', '03:59:05 [日本標準時間]'],
    ['zh-Hant', 'shortGeneric', '03:59 [日本時間]', '03:59:05 [日本時間]'],
    ['zh-Hant', 'longGeneric', '03:59 [日本時間]', '03:59:05 [日本時間]'],
    ['zh-Hant', 'shortOffset', '03:59 [GMT+9]', '03:59:05 [GMT+9]'],
    ['zh-Hant', 'longOffset', '03:59 [GMT+09:00]', '03:59:05 [GMT+09:00]'],
    ['yue', 'short', '03:59 [GMT+9]', '03:59:05 [GMT+9]'],
    ['yue', 'long', '03:59 [日本標準時間]', '03:59:05 [日本標準時間]'],
    ['yue', 'shortGeneric', '03:59 [日本時間]', '03:59:05 [日本時間]'],
    ['yue', 'longGeneric', '03:59 [日本時間]', '03:59:05 [日本時間]'],
    ['yue', 'shortOffset', '03:59 [GMT+9]', '03:59:05 [GMT+9]'],
    ['yue', 'longOffset', '03:59 [GMT+09:00]', '03:59:05 [GMT+09:00]'],
    ['sq', 'short', '03:59, GMT+9', '03:59:05, GMT+9'],
    [
      'sq',
      'long',
      '03:59, Ora standarde e Japonisë',
      '03:59:05, Ora standarde e Japonisë',
    ],
    ['sq', 'shortGeneric', '03:59, Ora: Japoni', '03:59:05, Ora: Japoni'],
    ['sq', 'longGeneric', '03:59, Ora e Japonisë', '03:59:05, Ora e Japonisë'],
    ['sq', 'shortOffset', '03:59, GMT+9', '03:59:05, GMT+9'],
    ['sq', 'longOffset', '03:59, GMT+09:00', '03:59:05, GMT+09:00'],
    ['bg', 'short', '03:59 ч. Гринуич+9', '03:59:05 ч. Гринуич+9'],
    [
      'bg',
      'long',
      '03:59 ч. Японско стандартно време',
      '03:59:05 ч. Японско стандартно време',
    ],
    ['bg', 'shortGeneric', '03:59 ч. Япония', '03:59:05 ч. Япония'],
    [
      'bg',
      'longGeneric',
      '03:59 ч. Японско време',
      '03:59:05 ч. Японско време',
    ],
    ['bg', 'shortOffset', '03:59 ч. Гринуич+9', '03:59:05 ч. Гринуич+9'],
    ['bg', 'longOffset', '03:59 ч. Гринуич+09:00', '03:59:05 ч. Гринуич+09:00'],
  ] as const)(
    'preserves zone punctuation without stray literals for %s (%s)',
    (locale, timeZoneName, expectedHm, expectedHms) => {
      const hm = new DateTimeFormat(locale, {
        ...baseOptions,
        hour: '2-digit',
        minute: '2-digit',
        timeZoneName,
      })
      const hms = new DateTimeFormat(locale, {
        ...baseOptions,
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        timeZoneName,
      })
      expect(hm.format(date)).toBe(expectedHm)
      expect(hms.format(date)).toBe(expectedHms)
      expect(
        hm
          .formatToParts(date)
          .map(p => p.value)
          .join('')
      ).toBe(expectedHm)
      expect(
        hms
          .formatToParts(date)
          .map(p => p.value)
          .join('')
      ).toBe(expectedHms)
    }
  )

  it.each([
    [
      'zh-Hans',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'short',
      'GMT+9 03:59:05',
    ],
    [
      'zh-Hans',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'long',
      '日本标准时间 03:59:05',
    ],
    [
      'zh-Hans',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'shortOffset',
      'GMT+9 03:59:05',
    ],
    [
      'zh-Hans',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'longOffset',
      'GMT+09:00 03:59:05',
    ],
    ['zh-Hans', {hour: '2-digit', minute: '2-digit'}, 'short', 'GMT+9 03:59'],
    [
      'fa',
      {hour: 'numeric', minute: '2-digit'},
      'short',
      '3:59 (\u200e+9 گرینویچ)',
    ],
    [
      'fa',
      {hour: 'numeric', minute: '2-digit'},
      'long',
      '3:59 (وقت عادی ژاپن)',
    ],
    [
      'fa',
      {hour: 'numeric', minute: '2-digit'},
      'shortGeneric',
      '3:59 (وقت ژاپن)',
    ],
    [
      'fa',
      {hour: 'numeric', minute: '2-digit'},
      'longGeneric',
      '3:59 (وقت ژاپن)',
    ],
    [
      'fa',
      {hour: 'numeric', minute: '2-digit'},
      'shortOffset',
      '3:59 (\u200e+9 گرینویچ)',
    ],
    [
      'fa',
      {hour: 'numeric', minute: '2-digit'},
      'longOffset',
      '3:59 (\u200e+09:00 گرینویچ)',
    ],
    [
      'fa',
      {hour: 'numeric', minute: '2-digit', second: '2-digit'},
      'short',
      '3:59:05 (\u200e+9 گرینویچ)',
    ],
    [
      'fa',
      {hour: 'numeric', minute: '2-digit', second: '2-digit'},
      'long',
      '3:59:05 (وقت عادی ژاپن)',
    ],
    [
      'eu',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'short',
      '03:59:05 (GMT+9)',
    ],
    [
      'eu',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'long',
      '03:59:05 (Japoniako ordu estandarra)',
    ],
    [
      'eu',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'shortOffset',
      '03:59:05 (GMT+9)',
    ],
    ['eu', {hour: '2-digit', minute: '2-digit'}, 'short', '03:59 GMT+9'],
    [
      'hr',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'short',
      '03:59:05 GMT+9',
    ],
    [
      'hr',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'long',
      '03:59:05 (japansko standardno vrijeme)',
    ],
    [
      'hr',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'shortOffset',
      '03:59:05 (GMT+9)',
    ],
    [
      'hr',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'longOffset',
      '03:59:05 (GMT+09:00)',
    ],
    [
      'zh-Hans',
      {hour: 'numeric', minute: 'numeric', second: 'numeric'},
      'short',
      'GMT+9 03:59:05',
    ],
    [
      'zh-Hans',
      {hour: 'numeric', minute: 'numeric', second: 'numeric'},
      'shortOffset',
      'GMT+9 03:59:05',
    ],
    [
      'ca',
      {hour: '2-digit', minute: '2-digit'},
      'longGeneric',
      '03:59 (Hora del Japó)',
    ],
    [
      'ca',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'longGeneric',
      '03:59:05 (Hora del Japó)',
    ],
    [
      'ca',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'long',
      '03:59:05 (Hora estàndard del Japó)',
    ],
    [
      'ca',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'short',
      '03:59:05 GMT+9',
    ],
    [
      'cs',
      {hour: '2-digit', minute: '2-digit'},
      'longGeneric',
      '03:59, japonský čas',
    ],
    [
      'cs',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'longGeneric',
      '03:59:05, japonský čas',
    ],
    [
      'cs',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'long',
      '03:59:05, japonský standardní čas',
    ],
    [
      'cs',
      {hour: '2-digit', minute: '2-digit', second: '2-digit'},
      'short',
      '03:59:05 GMT+9',
    ],
  ] as Array<
    [
      string,
      Intl.DateTimeFormatOptions,
      Intl.DateTimeFormatOptions['timeZoneName'],
      string,
    ]
  >)(
    'matches ICU template precedence for %s (%j, %s)',
    (locale, timeOptions, timeZoneName, expected) => {
      const formatter = new DateTimeFormat(locale, {
        ...baseOptions,
        ...timeOptions,
        timeZoneName,
      })
      expect(formatter.format(date)).toBe(expected)
    }
  )

  it.each([
    'zh-Hant',
    'yue',
    'sq',
    'bg',
    'fa',
    'zh-Hans',
    'eu',
    'hr',
    'ca',
    'cs',
  ])(
    'avoids stray punctuation in formatRange across all timeZoneName values for %s',
    locale => {
      for (const timeZoneName of allTimeZoneNames) {
        for (const second of [undefined, '2-digit'] as const) {
          const formatter = new DateTimeFormat(locale, {
            ...baseOptions,
            month: 'short',
            day: 'numeric',
            hour: '2-digit',
            minute: '2-digit',
            ...(second ? {second} : {}),
            timeZoneName,
          })
          const formatted = formatter.formatRange(date, nextDay)
          expect(formatted).not.toMatch(/\[\]|,,|ч\.\s*ч\./)
          const parts = formatter.formatRangeToParts(date, nextDay)
          expect(parts.map(p => p.value).join('')).toBe(formatted)
          expect(parts.some(p => p.type === 'timeZoneName')).toBe(true)
        }
      }
    }
  )

  it('keeps spacing in zh-Hans Hms formatRange with short timeZoneName', () => {
    const formatter = new DateTimeFormat('zh-Hans', {
      ...baseOptions,
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
      timeZoneName: 'short',
    })
    const formatted = formatter.formatRange(date, nextDay)
    expect(formatted).toContain('GMT+9 03:59:05')
    expect(formatted).toContain('GMT+9 05:15:30')
  })

  it('preserves zone punctuation in zh-Hant, yue, sq, and bg formatRange', () => {
    const opts: Intl.DateTimeFormatOptions = {
      ...baseOptions,
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      timeZoneName: 'short',
    }
    expect(
      new DateTimeFormat('zh-Hant', opts).formatRange(date, nextDay)
    ).toContain('03:59 [GMT+9]')
    expect(
      new DateTimeFormat('yue', opts).formatRange(date, nextDay)
    ).toContain('03:59 [GMT+9]')
    expect(new DateTimeFormat('sq', opts).formatRange(date, nextDay)).toContain(
      '03:59, GMT+9'
    )
    expect(new DateTimeFormat('bg', opts).formatRange(date, nextDay)).toContain(
      '03:59 ч. Гринуич+9'
    )
  })
})
