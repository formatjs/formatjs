import '@formatjs/intl-getcanonicallocales/polyfill.js'
import '@formatjs/intl-locale/polyfill.js'
import {DateTimeFormat} from '#packages/intl-datetimeformat/core'
import allData from '@formatjs_generated/tz/all-tz.js'
import buddhist from '#packages/intl-datetimeformat/calendars/implementations/buddhist.js'
import hebrew from '#packages/intl-datetimeformat/calendars/implementations/hebrew.js'
import japanese from '#packages/intl-datetimeformat/calendars/implementations/japanese.js'
import cs from '#packages/intl-datetimeformat/tests/locale-data/cs.json' with {type: 'json'}
import enGB from '#packages/intl-datetimeformat/tests/locale-data/en-GB.json' with {type: 'json'}
import en from '#packages/intl-datetimeformat/tests/locale-data/en.json' with {type: 'json'}
import ru from '#packages/intl-datetimeformat/tests/locale-data/ru.json' with {type: 'json'}
import ja from '#packages/intl-datetimeformat/tests/locale-data/ja.json' with {type: 'json'}
import fa from '#packages/intl-datetimeformat/tests/locale-data/fa.json' with {type: 'json'}
import nl from '#packages/intl-datetimeformat/tests/locale-data/nl.json' with {type: 'json'}
import zhHans from '#packages/intl-datetimeformat/tests/locale-data/zh-Hans.json' with {type: 'json'}
import {describe, expect, it, test} from 'vitest'
// @ts-ignore
DateTimeFormat.__addLocaleData(cs, en, enGB, zhHans, fa, ja, nl, ru)
DateTimeFormat.__addCalendarData(buddhist, hebrew, japanese)
DateTimeFormat.__addTZData(allData)
describe('range parity', () => {
  it.each([
    ['en', 'Jun 20\u2009–\u200927, 26', 'Dec 29, 25\u2009–\u2009Jan 4, 26'],
    ['nl', '20–27 jun 26', '29 dec 25\u2009–\u20094 jan 26'],
    ['zh-Hans', '26/6/20 – 26/6/27', '25/12/29 – 26/1/4'],
  ])(
    'keeps a requested 2-digit year in %s ranges',
    (locale, sameMonth, crossYear) => {
      const formatter = new DateTimeFormat(locale, {
        timeZone: 'UTC',
        year: '2-digit',
        month: 'short',
        day: 'numeric',
      })
      expect(
        formatter.formatRange(Date.UTC(2026, 5, 20), Date.UTC(2026, 5, 27))
      ).toBe(sameMonth)
      expect(
        formatter.formatRange(Date.UTC(2025, 11, 29), Date.UTC(2026, 0, 4))
      ).toBe(crossYear)
    }
  )

  it.each([
    [
      'en',
      undefined,
      '01/05/2026, 9:00\u2009–\u200910:00\u202fAM',
      '01/05/2026, 9:00\u202fAM\u2009–\u200902/08/2026, 9:00\u202fAM',
    ],
    // With seconds ICU has no intervals and writes a shared date without 2-digit widths.
    [
      'en',
      '2-digit',
      '1/5/2026, 9:00:00\u202fAM\u2009–\u200910:00:00\u202fAM',
      '01/05/2026, 9:00:00\u202fAM\u2009–\u200902/08/2026, 9:00:00\u202fAM',
    ],
    // The closest cs interval date is dd.MM.yy.
    [
      'cs',
      undefined,
      '05.01.2026 9:00–10:00',
      '05.01.2026 9:00\u2009–\u200908.02.2026 9:00',
    ],
    [
      'zh-Hans',
      undefined,
      '2026/01/05 09:00–10:00',
      '2026/01/05 09:00 – 2026/02/08 09:00',
    ],
  ] as const)(
    'keeps the requested date widths in %s ranges with a time (second: %s)',
    (locale, second, sameDay, crossMonth) => {
      const formatter = new DateTimeFormat(locale, {
        timeZone: 'UTC',
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        second,
      })
      const start = Date.UTC(2026, 0, 5, 9)
      expect(formatter.formatRange(start, Date.UTC(2026, 0, 5, 10))).toBe(
        sameDay
      )
      expect(formatter.formatRange(start, Date.UTC(2026, 1, 8, 9))).toBe(
        crossMonth
      )
    }
  )

  it.each([
    [
      {year: 'numeric', month: '2-digit'},
      '01/2026, 9:00\u2009–\u200910:00\u202fAM',
    ],
    [
      {month: 'numeric', day: '2-digit'},
      '1/05, 9:00\u2009–\u200910:00\u202fAM',
    ],
  ] as const)(
    'keeps a single requested 2-digit width in ranges with a time: %j',
    (date, expected) => {
      expect(
        new DateTimeFormat('en', {
          timeZone: 'UTC',
          ...date,
          hour: '2-digit',
          minute: '2-digit',
        }).formatRange(Date.UTC(2026, 0, 5, 9), Date.UTC(2026, 0, 5, 10))
      ).toBe(expected)
    }
  )

  it('keeps the numeric month and day of the interval in date-only ranges', () => {
    expect(
      new DateTimeFormat('en', {
        timeZone: 'UTC',
        weekday: 'short',
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
      }).formatRange(Date.UTC(2026, 0, 5), Date.UTC(2026, 1, 8))
    ).toBe('Mon, 1/5/2026\u2009–\u2009Sun, 2/8/2026')
  })

  it('keeps 2-digit year in formatRangeToParts and dateStyle short without expanding month/day 2-digit', () => {
    const yyFormatter = new DateTimeFormat('en', {
      timeZone: 'UTC',
      year: '2-digit',
      month: 'short',
      day: 'numeric',
    })
    expect(
      yyFormatter.formatRangeToParts(
        Date.UTC(2026, 5, 20),
        Date.UTC(2026, 5, 27)
      )
    ).toEqual([
      {type: 'month', value: 'Jun', source: 'shared'},
      {type: 'literal', value: ' ', source: 'shared'},
      {type: 'day', value: '20', source: 'startRange'},
      {type: 'literal', value: '\u2009–\u2009', source: 'shared'},
      {type: 'day', value: '27', source: 'endRange'},
      {type: 'literal', value: ', ', source: 'shared'},
      {type: 'year', value: '26', source: 'shared'},
    ])

    const shortStyle = new DateTimeFormat('en', {
      timeZone: 'UTC',
      dateStyle: 'short',
    })
    expect(
      shortStyle.formatRange(Date.UTC(2026, 5, 5), Date.UTC(2026, 5, 9))
    ).toBe('6/5/26\u2009–\u20096/9/26')

    const paddedMd = new DateTimeFormat('en', {
      timeZone: 'UTC',
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
    })
    expect(
      paddedMd.formatRange(Date.UTC(2026, 5, 5), Date.UTC(2026, 5, 9))
    ).toBe('6/5/2026\u2009–\u20096/9/2026')
  })

  it.each([
    [
      'en',
      'Dec 29, 2025\u2009–\u2009Jan 4, 2026',
      'Dec 29, 2025, 22:00\u2009–\u2009Jan 4, 2026, 02:00',
    ],
    [
      'nl',
      '29 dec 2025\u2009–\u20094 jan 2026',
      '29 dec 2025, 22:00\u2009–\u20094 jan 2026, 02:00',
    ],
    ['zh-Hans', '2025/12/29 – 2026/1/4', '2025/12/29 22:00 – 2026/1/4 02:00'],
  ])(
    'adds the year in %s when a month and day range spans years',
    (locale, dates, datesAndTimes) => {
      const options = {timeZone: 'UTC', month: 'short', day: 'numeric'} as const
      const start = Date.UTC(2025, 11, 29, 22)
      const end = Date.UTC(2026, 0, 4, 2)
      expect(new DateTimeFormat(locale, options).formatRange(start, end)).toBe(
        dates
      )
      expect(
        new DateTimeFormat(locale, {
          ...options,
          hour: '2-digit',
          minute: '2-digit',
          hour12: false,
        }).formatRange(start, end)
      ).toBe(datesAndTimes)
    }
  )

  it.each([
    [
      'en-u-ca-buddhist',
      Date.UTC(2025, 11, 29, 22),
      Date.UTC(2026, 0, 4, 2),
      'Dec 29, 2568 BE, 10:00\u202fPM\u2009–\u2009Jan 4, 2569 BE, 2:00\u202fAM',
    ],
    [
      'ja-u-ca-japanese',
      Date.UTC(2025, 11, 29, 22),
      Date.UTC(2026, 0, 4, 2),
      'R7/12/29 22:00～R8/1/4 2:00',
    ],
    // yyyyMd and GyMd differ here, and ICU uses yyyyMd.
    [
      'ja-u-ca-buddhist',
      Date.UTC(2025, 11, 29, 22),
      Date.UTC(2026, 0, 4, 2),
      'BE2568/12/29 22:00～BE2569/1/4 2:00',
    ],
    // CLDR has yMMMd without an era, and ICU prefers it to yyyyMMMd.
    [
      'en-u-ca-hebrew',
      Date.UTC(2025, 8, 20, 22),
      Date.UTC(2025, 8, 26, 2),
      '27 Elul 5785, 10:00\u202fPM\u2009–\u20094 Tishri 5786, 2:00\u202fAM',
    ],
  ])(
    'adds the year of the calendar in %s when a range with a time spans years',
    (locale, start, end, expected) => {
      expect(
        new DateTimeFormat(locale, {
          timeZone: 'UTC',
          month: 'short',
          day: 'numeric',
          hour: 'numeric',
          minute: '2-digit',
        }).formatRange(start, end)
      ).toBe(expected)
    }
  )

  it('leaves the year out of ranges with seconds, as ICU does', () => {
    expect(
      new DateTimeFormat('en', {
        timeZone: 'UTC',
        month: 'short',
        day: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        hour12: false,
      }).formatRange(Date.UTC(2025, 11, 29, 22), Date.UTC(2026, 0, 4, 2))
    ).toBe('Dec 29, 22:00:00\u2009–\u2009Jan 4, 02:00:00')
  })

  it('adds the year to a range of long months without a yMMMMd interval', () => {
    const options = {timeZone: 'UTC', month: 'long', day: 'numeric'} as const
    const start = Date.UTC(2025, 11, 29, 22)
    const end = Date.UTC(2026, 0, 4, 2)
    expect(new DateTimeFormat('en', options).formatRange(start, end)).toBe(
      'December 29, 2025\u2009–\u2009January 4, 2026'
    )
    expect(new DateTimeFormat('nl', options).formatRange(start, end)).toBe(
      '29 december 2025\u2009–\u20094 januari 2026'
    )
  })

  it('keeps a long weekday when it adds the year', () => {
    const options = {timeZone: 'UTC', weekday: 'long', day: 'numeric'} as const
    const start = Date.UTC(2025, 11, 29, 22)
    const end = Date.UTC(2026, 0, 4, 2)
    expect(
      new DateTimeFormat('ru', {...options, month: 'long'}).formatRange(
        start,
        end
      )
    ).toBe(
      'понедельник, 29 декабря 2025\u202fг. — воскресенье, 4 января 2026\u202fг.'
    )
    expect(
      new DateTimeFormat('ru', {
        ...options,
        month: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
      }).formatRange(start, end)
    ).toBe('понедельник, 29.12.2025, 22:00 — воскресенье, 04.01.2026, 02:00')
  })

  it('expands short era to long in ranges while preserving narrow interval eras', () => {
    const start = Date.UTC(2026, 5, 20)
    const end = Date.UTC(2026, 5, 27)
    expect(
      new DateTimeFormat('en', {
        timeZone: 'UTC',
        era: 'long',
        year: 'numeric',
        month: 'short',
        day: 'numeric',
      }).formatRange(start, end)
    ).toBe('Jun 20\u2009–\u200927, 2026 Anno Domini')

    expect(
      new DateTimeFormat('nl', {
        timeZone: 'UTC',
        era: 'long',
        year: 'numeric',
        month: 'short',
        day: 'numeric',
      }).formatRange(start, end)
    ).toBe('20–27 jun 2026 na Christus')

    // nl GyMd interval patterns use GGGGG (narrow era); era: 'long' must not overwrite narrow.
    expect(
      new DateTimeFormat('nl', {
        timeZone: 'UTC',
        era: 'long',
        year: 'numeric',
        month: 'numeric',
        day: 'numeric',
      }).formatRange(start, end)
    ).toBe('20-6-2026\u2009–\u200927-6-2026 n.C.')
  })

  it.each([
    ['long', 'Thursday', 'Friday'],
    ['narrow', 'T', 'F'],
  ] as const)(
    'keeps %s stand-alone weekday widths in a range',
    (weekday, thursday, friday) => {
      const formatter = new DateTimeFormat('en', {timeZone: 'UTC', weekday})
      const start = Date.UTC(2025, 3, 17)
      const end = Date.UTC(2025, 3, 18)
      expect(formatter.formatRangeToParts(start, end)).toEqual([
        {type: 'weekday', value: thursday, source: 'startRange'},
        {type: 'literal', value: '\u2009–\u2009', source: 'shared'},
        {type: 'weekday', value: friday, source: 'endRange'},
      ])
    }
  )

  test('shares punctuation outside fallback endpoint fields', () => {
    const options: Intl.DateTimeFormatOptions = {
      calendar: 'gregory',
      timeZone: 'UTC',
      timeStyle: 'long',
    }
    const start = Date.UTC(2024, 0, 15, 10, 15)
    const end = Date.UTC(2024, 0, 15, 11, 45)
    expect(
      new DateTimeFormat('fa', options).formatRangeToParts(start, end)
    ).toEqual(
      new Intl.DateTimeFormat('fa', options).formatRangeToParts(start, end)
    )
  })
  test('uses CLDR ISO 8601 patterns independently of Gregorian patterns', () => {
    const formatter = new DateTimeFormat('en', {
      calendar: 'iso8601',
      timeZone: 'UTC',
      year: 'numeric',
      month: 'numeric',
      day: 'numeric',
    })
    expect(formatter.format(0)).toBe('1970-01-01')
    expect(formatter.resolvedOptions().calendar).toBe('iso8601')
  })
  test.each([
    ['America/New_York', 'ET'],
    ['Europe/Paris', 'France Time'],
    ['Asia/Kathmandu', 'Nepal Time'],
    ['Pacific/Auckland', 'New Zealand Time'],
    ['UTC', 'GMT+0'],
  ])('uses generic timezone names for %s', (timeZone, value) => {
    const formatter = new DateTimeFormat('en', {
      timeZone,
      hour: 'numeric',
      minute: '2-digit',
      timeZoneName: 'shortGeneric',
    })
    expect(
      formatter.formatToParts(0).find(part => part.type === 'timeZoneName')
    ).toEqual({type: 'timeZoneName', value})
  })
  test('retains fractional seconds in date-spanning intervals', () => {
    const options: Intl.DateTimeFormatOptions = {
      timeZone: 'UTC',
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
      fractionalSecondDigits: 3,
      hourCycle: 'h23',
    }
    const formatter = new DateTimeFormat('en', options)
    const start = Date.UTC(2024, 0, 15, 10, 15, 0, 123)
    const end = Date.UTC(2024, 0, 17, 10, 45, 0, 789)
    expect(formatter.formatRangeToParts(start, end)).toEqual(
      new Intl.DateTimeFormat('en', options).formatRangeToParts(start, end)
    )
  })
  test('uses the preferred CLDR hour cycle independently of allowed cycles', () => {
    const options: Intl.DateTimeFormatOptions = {
      calendar: 'gregory',
      numberingSystem: 'latn',
      timeZone: 'UTC',
      hour: 'numeric',
      minute: '2-digit',
    }
    const formatter = new DateTimeFormat('fa', options)
    expect(formatter.resolvedOptions().hourCycle).toBe('h23')
    expect(formatter.format(0)).toBe(
      new Intl.DateTimeFormat('fa', options).format(0)
    )
  })
  test('resolves CLDR timezone aliases before looking up names', () => {
    const options: Intl.DateTimeFormatOptions = {
      timeZone: 'Asia/Kathmandu',
      hour: 'numeric',
      minute: '2-digit',
      timeZoneName: 'long',
    }
    const formatter = new DateTimeFormat('en', options)
    expect(
      formatter.formatToParts(0).find(part => part.type === 'timeZoneName')
    ).toEqual({type: 'timeZoneName', value: 'Nepal Time'})
  })
  test.each(['en', 'en-GB', 'nl', 'zh-Hans'])(
    '%s includes dates when a time-only range crosses midnight',
    locale => {
      const options: Intl.DateTimeFormatOptions = {
        timeZone: 'UTC',
        hour: 'numeric',
        minute: '2-digit',
      }
      const formatter = new DateTimeFormat(locale, options)
      const oracle = new Intl.DateTimeFormat(locale, options)
      const start = Date.UTC(2024, 0, 15, 10, 15)
      const end = Date.UTC(2024, 0, 17, 10, 45)
      expect(formatter.formatRangeToParts(start, end)).toEqual(
        oracle.formatRangeToParts(start, end)
      )
    }
  )
  test('retains matched textual date widths in interval records', () => {
    const options: Intl.DateTimeFormatOptions = {
      timeZone: 'UTC',
      weekday: 'long',
      year: 'numeric',
      month: 'long',
      day: 'numeric',
    }
    const formatter = new DateTimeFormat('en', options)
    const oracle = new Intl.DateTimeFormat('en', options)
    const start = Date.UTC(2024, 0, 15)
    const end = Date.UTC(2024, 0, 17)
    expect(formatter.formatRangeToParts(start, end)).toEqual(
      oracle.formatRangeToParts(start, end)
    )
  })
  test('matches time-only intervals after hour width matching', () => {
    const options: Intl.DateTimeFormatOptions = {
      timeZone: 'UTC',
      hour: '2-digit',
      minute: '2-digit',
      hour12: false,
    }
    const formatter = new DateTimeFormat('en-GB', options)
    const oracle = new Intl.DateTimeFormat('en-GB', options)
    const start = Date.UTC(2026, 10, 6, 20)
    const end = Date.UTC(2026, 10, 6, 21, 15)
    expect(formatter.formatRangeToParts(start, end)).toEqual(
      oracle.formatRangeToParts(start, end)
    )
  })
  test('uses interval widths without changing single-date widths', () => {
    const options: Intl.DateTimeFormatOptions = {
      timeZone: 'UTC',
      weekday: 'short',
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hour12: true,
    }
    const formatter = new DateTimeFormat('en', options)
    const oracle = new Intl.DateTimeFormat('en', options)
    const start = Date.UTC(2026, 10, 6, 5)
    const end = Date.UTC(2026, 10, 6, 6, 15)
    const single = formatter.formatToParts(start)
    expect(formatter.formatRangeToParts(start, end)).toEqual(
      oracle.formatRangeToParts(start, end)
    )
    expect(formatter.formatToParts(start)).toEqual(single)
    expect(single.find(part => part.type === 'hour')?.value).toBe('05')
    expect(formatter.resolvedOptions().hour).toBe('2-digit')
  })
  test('keeps both AM/PM values across noon when no AM/PM interval exists', () => {
    const formatter = new DateTimeFormat('ru', {
      timeZone: 'UTC',
      weekday: 'short',
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: '2-digit',
      hour12: true,
    })
    const parts = formatter.formatRangeToParts(
      Date.UTC(2026, 10, 6, 11),
      Date.UTC(2026, 10, 6, 12, 15)
    )
    expect(
      parts
        .filter(part => part.type === 'dayPeriod')
        .map(({value, source}) => ({value, source}))
    ).toEqual([
      {value: 'AM', source: 'startRange'},
      {value: 'PM', source: 'endRange'},
    ])
  })
  test('combines date and time style intervals with a shared date', () => {
    const options: Intl.DateTimeFormatOptions = {
      timeZone: 'UTC',
      dateStyle: 'medium',
      timeStyle: 'short',
    }
    const formatter = new DateTimeFormat('en-GB', options)
    const oracle = new Intl.DateTimeFormat('en-GB', options)
    const start = Date.UTC(2026, 10, 6, 20)
    const end = Date.UTC(2026, 10, 6, 21, 15)
    expect(formatter.formatRangeToParts(start, end)).toEqual(
      oracle.formatRangeToParts(start, end)
    )
  })
})
describe('ICU shares dates across hidden day-period boundaries', () => {
  for (const locale of ['en', 'en-GB', 'nl', 'ru', 'fa', 'zh-Hans']) {
    for (const hour12 of [false, true]) {
      test(`${locale}, hour12=${hour12}`, () => {
        const options: Intl.DateTimeFormatOptions = {
          timeZone: 'UTC',
          calendar: 'gregory',
          weekday: 'short',
          month: 'short',
          day: 'numeric',
          hour: '2-digit',
          minute: '2-digit',
          hour12,
        }
        const formatter = new DateTimeFormat(locale, options)
        const oracle = new Intl.DateTimeFormat(locale, options)
        for (const [startHour, endHour] of [
          [5, 6],
          [11, 12],
          [17, 18],
          [20, 21],
        ]) {
          const start = Date.UTC(2026, 10, 6, startHour)
          const end = Date.UTC(2026, 10, 6, endHour, 15)
          const sources = (parts: {type: string; source?: string}[]) =>
            parts
              .filter(part => ['weekday', 'month', 'day'].includes(part.type))
              .map(({type, source}) => ({type, source}))
          expect(sources(formatter.formatRangeToParts(start, end))).toEqual(
            sources(oracle.formatRangeToParts(start, end))
          )
        }
      })
    }
  }
})
test('GH issue #7868 - hidden day periods do not repeat the date', () => {
  const formatter = new DateTimeFormat('en-GB', {
    timeZone: 'Europe/Amsterdam',
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  })
  expect(
    formatter.formatRange(
      new Date('2026-11-06T19:00:00Z'),
      new Date('2026-11-06T20:15:00Z')
    )
  ).toBe('Fri 6 Nov, 20:00–21:15')
})
test('shares date fields when combining date and time styles', () => {
  const formatter = new DateTimeFormat('fa', {
    calendar: 'gregory',
    timeZone: 'Pacific/Auckland',
    dateStyle: 'medium',
    timeStyle: 'short',
  })
  const parts = formatter.formatRangeToParts(1730613599000, 1730613600000)
  expect(
    parts
      .filter(part => ['year', 'month', 'day'].includes(part.type))
      .map(part => part.type)
  ).toEqual(['day', 'month', 'year'])
  expect(
    parts
      .filter(part => ['year', 'month', 'day'].includes(part.type))
      .every(part => part.source === 'shared')
  ).toBe(true)
})
describe('DateTimeFormat range format', function () {
  it('basic', function () {
    const d1 = new Date(2020, 1, 1)
    const d2 = new Date(2020, 1, 15)
    const dtf = new DateTimeFormat('en', {
      month: 'short',
      day: 'numeric',
    })
    expect(dtf.formatRange(d1, d2)).toBe('Feb 1 – 15')
  })
  it('basic parts', function () {
    const d1 = new Date(2020, 1, 1)
    const d2 = new Date(2020, 1, 15)

    expect(
      new DateTimeFormat('en', {
        month: 'short',
        day: 'numeric',
      }).formatRangeToParts(d1, d2)
    ).toEqual([
      {
        source: 'shared',
        type: 'month',
        value: 'Feb',
      },
      {
        source: 'shared',
        type: 'literal',
        value: ' ',
      },
      {
        source: 'startRange',
        type: 'day',
        value: '1',
      },
      {
        source: 'shared',
        type: 'literal',
        value: ' – ',
      },
      {
        source: 'endRange',
        type: 'day',
        value: '15',
      },
    ])
  })
})

// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

test('descriptor', function () {
  let descriptor = Object.getOwnPropertyDescriptor(
    DateTimeFormat.prototype,
    'formatRange'
  )
  expect(descriptor?.writable).toBe(true)
  expect(descriptor?.enumerable).toBe(false)
  expect(descriptor?.configurable).toBe(true)
})

test('v8 test/intl/date-format/format-rage error', function () {
  const date1 = new Date('2019-1-3')
  const date2 = new Date('2019-1-5')
  const dtf = new DateTimeFormat(['en'])
  // @ts-ignore
  expect(() => dtf.formatRange()).toThrow(TypeError)
  // @ts-ignore
  expect(() => dtf.formatRange(date1)).toThrow(TypeError)
  // @ts-ignore
  expect(() => dtf.formatRange(undefined, date2)).toThrow(TypeError)
  // @ts-ignore
  expect(() => dtf.formatRange(date1, undefined)).toThrow(TypeError)
  // @ts-ignore
  expect(() => dtf.formatRange('2019-1-3', date2)).toThrow(RangeError)
  // @ts-ignore
  expect(() => dtf.formatRange(date1, '2019-5-4')).toThrow(RangeError)
  // @ts-ignore
  expect(() => dtf.formatRange(date1, date2)).not.toThrow()
})

test('v8 test/intl/date-format/format-range', function () {
  const date1 = new Date('2019-1-3')
  const date2 = new Date('2019-1-5')
  const date3 = new Date('2019-3-4')
  const date4 = new Date('2020-3-4')
  var dtf = new DateTimeFormat(['en'])

  expect(dtf.formatRange(date1, date2)).toBe('1/3/2019 – 1/5/2019')
  expect(dtf.formatRange(date1, date3)).toBe('1/3/2019 – 3/4/2019')
  expect(dtf.formatRange(date1, date4)).toBe('1/3/2019 – 3/4/2020')
  expect(dtf.formatRange(date2, date3)).toBe('1/5/2019 – 3/4/2019')
  expect(dtf.formatRange(date2, date4)).toBe('1/5/2019 – 3/4/2020')
  expect(dtf.formatRange(date3, date4)).toBe('3/4/2019 – 3/4/2020')
})

test('v8 test/intl/date-format/format-range 2', function () {
  const date1 = new Date('2019-1-3')
  const date2 = new Date('2019-1-5')
  const date3 = new Date('2019-3-4')
  const date4 = new Date('2020-3-4')
  const dtf = new DateTimeFormat(['en'], {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  })
  expect(dtf.formatRange(date1, date2)).toBe('Jan 3 – 5, 2019')
  expect(dtf.formatRange(date1, date3)).toBe('Jan 3 – Mar 4, 2019')
  expect(dtf.formatRange(date1, date4)).toBe('Jan 3, 2019 – Mar 4, 2020')
  expect(dtf.formatRange(date2, date3)).toBe('Jan 5 – Mar 4, 2019')
  expect(dtf.formatRange(date2, date4)).toBe('Jan 5, 2019 – Mar 4, 2020')
  expect(dtf.formatRange(date3, date4)).toBe('Mar 4, 2019 – Mar 4, 2020')
})

it.each(['formatRange', 'formatRangeToParts'] as const)(
  '%s converts both endpoints left to right before TimeClip',
  method => {
    const formatter = new DateTimeFormat('en', {timeZone: 'UTC'})
    const calls: string[] = []
    const sentinel = new Error('end conversion')
    const start = {
      [Symbol.toPrimitive](hint: string) {
        calls.push(`start:${hint}`)
        return 8_640_000_000_000_001
      },
    }
    const end = {
      [Symbol.toPrimitive](hint: string) {
        calls.push(`end:${hint}`)
        throw sentinel
      },
    }
    let thrown: unknown
    try {
      Reflect.apply(formatter[method], formatter, [start, end])
    } catch (error) {
      thrown = error
    }
    expect(thrown).toBe(sentinel)
    expect(calls).toEqual(['start:number', 'end:number'])
  }
)

test.skip('v8 test/intl/date-format/format_range_hour_cycle.js', function () {
  let midnight = new Date(2019, 3, 4, 0)
  let noon = new Date(2019, 3, 4, 12)
  let df_11 = new DateTimeFormat('en', {
    hour: 'numeric',
    minute: 'numeric',
    hourCycle: 'h11',
  })
  expect(df_11.resolvedOptions().hourCycle).toBe('h11')
  expect(df_11.formatRange(midnight, midnight)).toBe('0:00 AM')
  expect(df_11.formatRange(noon, noon)).toBe('0:00 PM')

  let df_11_t = new DateTimeFormat('en', {
    timeStyle: 'short',
    hourCycle: 'h11',
  })
  expect(df_11_t.resolvedOptions().hourCycle).toBe('h11')
  expect(df_11_t.formatRange(midnight, midnight)).toBe('0:00 AM')
  expect(df_11_t.formatRange(noon, noon)).toBe('0:00 PM')

  let df_11_dt = new DateTimeFormat('en', {
    timeStyle: 'short',
    dateStyle: 'short',
    hourCycle: 'h11',
  })
  expect(df_11_dt.resolvedOptions().hourCycle).toBe('h11')
  expect(df_11_dt.formatRange(midnight, midnight)).toBe('4/4/19, 0:00 AM')
  expect(df_11_dt.formatRange(noon, noon)).toBe('4/4/19, 0:00 PM')

  let df_12 = new DateTimeFormat('en', {
    hour: 'numeric',
    minute: 'numeric',
    hourCycle: 'h12',
  })
  expect(df_12.resolvedOptions().hourCycle).toBe('h12')
  expect(df_12.formatRange(midnight, midnight)).toBe('12:00 AM')
  expect(df_12.formatRange(noon, noon)).toBe('12:00 PM')

  let df_12_t = new DateTimeFormat('en', {
    timeStyle: 'short',
    hourCycle: 'h12',
  })
  expect(df_12_t.resolvedOptions().hourCycle).toBe('h12')
  expect(df_12_t.formatRange(midnight, midnight)).toBe('12:00 AM')
  expect(df_12_t.formatRange(noon, noon)).toBe('12:00 PM')

  let df_12_dt = new DateTimeFormat('en', {
    timeStyle: 'short',
    dateStyle: 'short',
    hourCycle: 'h12',
  })
  expect(df_12_dt.resolvedOptions().hourCycle).toBe('h12')
  expect(df_12_dt.formatRange(midnight, midnight)).toBe('4/4/19, 12:00 AM')
  expect(df_12_dt.formatRange(noon, noon)).toBe('4/4/19, 12:00 PM')

  let df_23 = new DateTimeFormat('en', {
    hour: 'numeric',
    minute: 'numeric',
    hourCycle: 'h23',
  })
  expect(df_23.resolvedOptions().hourCycle).toBe('h23')
  expect(df_23.formatRange(midnight, midnight)).toBe('00:00')
  expect(df_23.formatRange(noon, noon)).toBe('12:00')

  let df_23_t = new DateTimeFormat('en', {
    timeStyle: 'short',
    hourCycle: 'h23',
  })
  expect(df_23_t.resolvedOptions().hourCycle).toBe('h23')
  expect(df_23_t.formatRange(midnight, midnight)).toBe('00:00')
  expect(df_23_t.formatRange(noon, noon)).toBe('12:00')

  let df_23_dt = new DateTimeFormat('en', {
    timeStyle: 'short',
    dateStyle: 'short',
    hourCycle: 'h23',
  })
  expect(df_23_dt.resolvedOptions().hourCycle).toBe('h23')
  expect(df_23_dt.formatRange(midnight, midnight)).toBe('4/4/19, 00:00')
  expect(df_23_dt.formatRange(noon, noon)).toBe('4/4/19, 12:00')

  let df_24 = new DateTimeFormat('en', {
    hour: 'numeric',
    minute: 'numeric',
    hourCycle: 'h24',
  })
  expect(df_24.resolvedOptions().hourCycle).toBe('h24')
  expect(df_24.formatRange(midnight, midnight)).toBe('24:00')
  expect(df_24.formatRange(noon, noon)).toBe('12:00')

  let df_24_t = new DateTimeFormat('en', {
    timeStyle: 'short',
    hourCycle: 'h24',
  })
  expect(df_24_t.resolvedOptions().hourCycle).toBe('h24')
  expect(df_24_t.formatRange(midnight, midnight)).toBe('24:00')
  expect(df_24_t.formatRange(noon, noon)).toBe('12:00')

  let df_24_dt = new DateTimeFormat('en', {
    timeStyle: 'short',
    dateStyle: 'short',
    hourCycle: 'h24',
  })
  expect(df_24_dt.resolvedOptions().hourCycle).toBe('h24')
  expect(df_24_dt.formatRange(midnight, midnight)).toBe('4/4/19, 24:00')
  expect(df_24_dt.formatRange(noon, noon)).toBe('4/4/19, 12:00')

  let df_11_ja = new DateTimeFormat('ja-JP', {
    hour: 'numeric',
    minute: 'numeric',
    hourCycle: 'h11',
  })
  expect(df_11_ja.resolvedOptions().hourCycle).toBe('h11')
  expect(df_11_ja.formatRange(midnight, midnight)).toBe('午前0:00')
  expect(df_11_ja.formatRange(noon, noon)).toBe('午後0:00')

  let df_11_ja_t = new DateTimeFormat('ja-JP', {
    timeStyle: 'short',
    hourCycle: 'h11',
  })
  expect(df_11_ja_t.resolvedOptions().hourCycle).toBe('h11')
  expect(df_11_ja_t.formatRange(midnight, midnight)).toBe('午前0:00')
  expect(df_11_ja_t.formatRange(noon, noon)).toBe('午後0:00')

  let df_11_ja_dt = new DateTimeFormat('ja-JP', {
    timeStyle: 'short',
    dateStyle: 'short',
    hourCycle: 'h11',
  })
  expect(df_11_ja_dt.resolvedOptions().hourCycle).toBe('h11')
  expect(df_11_ja_dt.formatRange(midnight, midnight)).toBe(
    '2019/04/04 午前0:00'
  )
  expect(df_11_ja_dt.formatRange(noon, noon)).toBe('2019/04/04 午後0:00')

  let df_12_ja = new DateTimeFormat('ja-JP', {
    hour: 'numeric',
    minute: 'numeric',
    hourCycle: 'h12',
  })
  expect(df_12_ja.resolvedOptions().hourCycle).toBe('h12')
  expect(df_12_ja.formatRange(midnight, midnight)).toBe('午前12:00')
  expect(df_12_ja.formatRange(noon, noon)).toBe('午後12:00')

  let df_12_ja_t = new DateTimeFormat('ja-JP', {
    timeStyle: 'short',
    hourCycle: 'h12',
  })
  expect(df_12_ja_t.resolvedOptions().hourCycle).toBe('h12')
  expect(df_12_ja_t.formatRange(midnight, midnight)).toBe('午前12:00')
  expect(df_12_ja_t.formatRange(noon, noon)).toBe('午後12:00')

  let df_12_ja_dt = new DateTimeFormat('ja-JP', {
    timeStyle: 'short',
    dateStyle: 'short',
    hourCycle: 'h12',
  })
  expect(df_12_ja_dt.resolvedOptions().hourCycle).toBe('h12')
  expect(df_12_ja_dt.formatRange(midnight, midnight)).toBe(
    '2019/04/04 午前12:00'
  )
  expect(df_12_ja_dt.formatRange(noon, noon)).toBe('2019/04/04 午後12:00')

  let df_23_ja = new DateTimeFormat('ja-JP', {
    hour: 'numeric',
    minute: 'numeric',
    hourCycle: 'h23',
  })
  expect(df_23_ja.resolvedOptions().hourCycle).toBe('h23')
  expect(df_23_ja.formatRange(midnight, midnight)).toBe('0:00')
  expect(df_23_ja.formatRange(noon, noon)).toBe('12:00')

  let df_23_ja_t = new DateTimeFormat('ja-JP', {
    timeStyle: 'short',
    hourCycle: 'h23',
  })
  expect(df_23_ja_t.resolvedOptions().hourCycle).toBe('h23')
  expect(df_23_ja_t.formatRange(midnight, midnight)).toBe('0:00')
  expect(df_23_ja_t.formatRange(noon, noon)).toBe('12:00')

  let df_23_ja_dt = new DateTimeFormat('ja-JP', {
    timeStyle: 'short',
    dateStyle: 'short',
    hourCycle: 'h23',
  })
  expect(df_23_ja_dt.resolvedOptions().hourCycle).toBe('h23')
  expect(df_23_ja_dt.formatRange(midnight, midnight)).toBe('2019/04/04 0:00')
  expect(df_23_ja_dt.formatRange(noon, noon)).toBe('2019/04/04 12:00')

  let df_24_ja = new DateTimeFormat('ja-JP', {
    hour: 'numeric',
    minute: 'numeric',
    hourCycle: 'h24',
  })
  expect(df_24_ja.resolvedOptions().hourCycle).toBe('h24')
  expect(df_24_ja.formatRange(midnight, midnight)).toBe('24:00')
  expect(df_24_ja.formatRange(noon, noon)).toBe('12:00')

  let df_24_ja_t = new DateTimeFormat('ja-JP', {
    timeStyle: 'short',
    hourCycle: 'h24',
  })
  expect(df_24_ja_t.resolvedOptions().hourCycle).toBe('h24')
  expect(df_24_ja_t.formatRange(midnight, midnight)).toBe('24:00')
  expect(df_24_ja_t.formatRange(noon, noon)).toBe('12:00')

  let df_24_ja_dt = new DateTimeFormat('ja-JP', {
    timeStyle: 'short',
    dateStyle: 'short',
    hourCycle: 'h24',
  })
  expect(df_24_ja_dt.resolvedOptions().hourCycle).toBe('h24')
  expect(df_24_ja_dt.formatRange(midnight, midnight)).toBe('2019/04/04 24:00')
  expect(df_24_ja_dt.formatRange(noon, noon)).toBe('2019/04/04 12:00')
})

test('default formatRange pattern (short), #2474', function () {
  const dtf = new DateTimeFormat('en', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: 'numeric',
  })
  let date1 = new Date(Date.UTC(2021, 0, 10)) // "Jan 10, 2021"
  let date2 = new Date(Date.UTC(2021, 0, 20)) // "Jan 20, 2021"
  expect(dtf.formatRange(date1, date2)).toBe(
    'Jan 10, 2021, 12:00\u202fAM – Jan 20, 2021, 12:00\u202fAM'
  )
})

test('default formatRange pattern (long), #2474', function () {
  const dtf = new DateTimeFormat('en', {
    year: 'numeric',
    month: 'long',
    day: 'numeric',
  })
  let date1 = new Date(Date.UTC(2021, 0, 10)) // "Jan 10, 2021"
  let date2 = new Date(Date.UTC(2021, 0, 20)) // "Jan 20, 2021"
  expect(dtf.formatRange(date1, date2)).toBe('January 10 – 20, 2021')
})

test('GH issue #4168', function () {
  const dtf = new DateTimeFormat('nl', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: 'numeric',
    second: 'numeric',
  })

  expect(
    dtf.formatRange(
      new Date('2023-10-16T10:00:00'),
      new Date('2023-10-16T14:00:00')
    )
  ).toBe('16 okt 2023, 10:00:00 – 14:00:00')
})

test('shares the date of a same-day range when timeStyle shows seconds', () => {
  const start = Date.UTC(2026, 0, 5, 9)
  const sameDay = Date.UTC(2026, 0, 5, 10, 30)
  const nextDay = Date.UTC(2026, 0, 6, 9)

  const en = new DateTimeFormat('en', {
    timeZone: 'UTC',
    dateStyle: 'short',
    timeStyle: 'medium',
  })
  expect(en.formatRange(start, start + 30_000)).toBe(
    '1/5/26, 9:00:00\u202fAM\u2009–\u20099:00:30\u202fAM'
  )
  expect(en.formatRange(start, sameDay)).toBe(
    '1/5/26, 9:00:00\u202fAM\u2009–\u200910:30:00\u202fAM'
  )
  expect(en.formatRange(start, nextDay)).toBe(
    '1/5/26, 9:00:00\u202fAM\u2009–\u20091/6/26, 9:00:00\u202fAM'
  )

  const enGB = new DateTimeFormat('en-GB', {
    timeZone: 'UTC',
    dateStyle: 'long',
    timeStyle: 'medium',
  })
  expect(enGB.formatRange(start, sameDay)).toBe(
    '5 January 2026, 09:00:00\u2009–\u200910:30:00'
  )
  const parts = enGB.formatRangeToParts(start, sameDay)
  expect(
    parts.filter(part => part.type === 'day' || part.type === 'hour')
  ).toEqual([
    {type: 'day', value: '5', source: 'shared'},
    {type: 'hour', value: '09', source: 'startRange'},
    {type: 'hour', value: '10', source: 'endRange'},
  ])
})

test('GH issue #4535 - same day range should not duplicate date', function () {
  const dtf = new DateTimeFormat('en-GB', {
    weekday: 'short',
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: 'numeric',
  })

  const result = dtf.formatRange(
    new Date('2024-09-22T14:00:00'),
    new Date('2024-09-22T16:00:00')
  )
  expect(result).toBe('Sun, 22 Sept 2024, 14:00\u201316:00')
})

test('GH issue #4535 - same day range with hour12:true should not duplicate date (same period)', function () {
  const dtf = new DateTimeFormat('en-GB', {
    weekday: 'short',
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: 'numeric',
    hour12: true,
  })

  const result = dtf.formatRange(
    new Date('2024-09-22T14:00:00'),
    new Date('2024-09-22T16:00:00')
  )
  expect(result).toBe('Sun, 22 Sept 2024, 2:00\u2009\u2013\u20094:00\u202fpm')
})

test('GH issue #4535 - same day range with hour12:true crossing AM/PM should not duplicate date', function () {
  const dtf = new DateTimeFormat('en-GB', {
    weekday: 'short',
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: 'numeric',
    hour12: true,
  })

  const result = dtf.formatRange(
    new Date('2026-02-18T07:00:00'),
    new Date('2026-02-18T16:00:00')
  )
  expect(result).toBe(
    'Wed, 18 Feb 2026, 7:00\u202fam\u2009\u2013\u20094:00\u202fpm'
  )
})

test('GH issue #4535 - longer same day range should not duplicate date', function () {
  const dtf = new DateTimeFormat('en-GB', {
    weekday: 'short',
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: 'numeric',
    hour12: false,
  })

  const result = dtf.formatRange(
    new Date('2026-02-18T07:00:00'),
    new Date('2026-02-18T16:00:00')
  )
  expect(result).toBe('Wed, 18 Feb 2026, 07:00\u201316:00')
})

test('GH issue #4535 - midnight should be 00:00 not 24:00 on next day', function () {
  const dtf = new DateTimeFormat('en-GB', {
    weekday: 'short',
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: 'numeric',
    hour12: false,
  })

  const result = dtf.formatRange(
    new Date('2026-05-03T22:00:00'),
    new Date('2026-05-04T00:00:00')
  )

  expect(result).toBe(
    'Sun, 3 May 2026, 22:00\u2009\u2013\u2009Mon, 4 May 2026, 00:00'
  )
})

test('GH issue #4535 - en locale with hour12:true should not duplicate date (numeric)', function () {
  const dtf = new DateTimeFormat('en', {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    hour: 'numeric',
    minute: 'numeric',
    hour12: true,
  })
  const result = dtf.formatRange(
    new Date('2024-09-22T14:00:00'),
    new Date('2024-09-22T16:00:00')
  )
  expect(result).toBe('Sun, Sep 22, 2:00\u2009\u2013\u20094:00\u202fPM')
})

test('GH issue #4535 - en locale with hour12:true should not duplicate date (2-digit)', function () {
  const dtf = new DateTimeFormat('en', {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    hour: '2-digit',
    minute: '2-digit',
    hour12: true,
  })
  const result = dtf.formatRange(
    new Date('2024-09-22T14:00:00'),
    new Date('2024-09-22T16:00:00')
  )
  expect(result).toBe('Sun, Sep 22, 2:00\u2009\u2013\u20094:00\u202fPM')
})

describe('GH issue #4535 - shared parts in formatRange', function () {
  // Verify that shared date fields are not duplicated across various granularities
  it('same year, different month', function () {
    const dtf = new DateTimeFormat('en', {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      hour12: true,
    })
    const result = dtf.formatRange(
      new Date('2024-09-22T14:00:00'),
      new Date('2024-10-22T16:00:00')
    )
    expect(result).toBe(
      'Sep 22, 2024, 2:00\u202fPM\u2009\u2013\u2009Oct 22, 2024, 4:00\u202fPM'
    )
  })

  it('same month, different day', function () {
    const dtf = new DateTimeFormat('en', {
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      hour12: true,
    })
    const result = dtf.formatRange(
      new Date('2024-09-20T14:00:00'),
      new Date('2024-09-22T16:00:00')
    )
    expect(result).toBe(
      'Sep 20, 2:00\u202fPM\u2009\u2013\u2009Sep 22, 4:00\u202fPM'
    )
  })

  it('same day, different hour (hour12)', function () {
    const dtf = new DateTimeFormat('en', {
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      hour12: true,
    })
    const result = dtf.formatRange(
      new Date('2024-09-22T14:00:00'),
      new Date('2024-09-22T16:00:00')
    )
    expect(result).toBe('Sep 22, 2:00\u2009\u2013\u20094:00\u202fPM')
  })

  it('same day, different hour (24h)', function () {
    const dtf = new DateTimeFormat('en', {
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      hour12: false,
    })
    const result = dtf.formatRange(
      new Date('2024-09-22T14:00:00'),
      new Date('2024-09-22T16:00:00')
    )
    expect(result).toBe('Sep 22, 14:00\u2009\u2013\u200916:00')
  })

  it('same day, crossing AM/PM boundary', function () {
    const dtf = new DateTimeFormat('en', {
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      hour12: true,
    })
    const result = dtf.formatRange(
      new Date('2024-09-22T07:00:00'),
      new Date('2024-09-22T16:00:00')
    )
    expect(result).toBe('Sep 22, 7:00\u202fAM\u2009\u2013\u20094:00\u202fPM')
  })

  it('same hour, different minute', function () {
    const dtf = new DateTimeFormat('en', {
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      hour12: true,
    })
    const result = dtf.formatRange(
      new Date('2024-09-22T14:00:00'),
      new Date('2024-09-22T14:30:00')
    )
    expect(result).toBe('Sep 22, 2:00\u2009\u2013\u20092:30\u202fPM')
  })

  it('same minute, different second', function () {
    const dtf = new DateTimeFormat('en', {
      hour: 'numeric',
      minute: 'numeric',
      second: 'numeric',
      hour12: true,
    })
    const result = dtf.formatRange(
      new Date('2024-09-22T14:30:00'),
      new Date('2024-09-22T14:30:45')
    )
    expect(result).toBe('2:30:00\u202fPM\u2009\u2013\u20092:30:45\u202fPM')
  })

  it('different year', function () {
    const dtf = new DateTimeFormat('en', {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      hour12: true,
    })
    const result = dtf.formatRange(
      new Date('2024-09-22T14:00:00'),
      new Date('2025-09-22T16:00:00')
    )
    expect(result).toBe(
      'Sep 22, 2024, 2:00\u202fPM\u2009\u2013\u2009Sep 22, 2025, 4:00\u202fPM'
    )
  })

  it('same day with weekday and 2-digit hour (original user report)', function () {
    const dtf = new DateTimeFormat('en', {
      weekday: 'short',
      day: 'numeric',
      month: 'short',
      hour: '2-digit',
      minute: '2-digit',
      hour12: true,
    })
    const result = dtf.formatRange(
      new Date('2024-09-22T14:00:00'),
      new Date('2024-09-22T16:00:00')
    )
    expect(result).toBe('Sun, Sep 22, 2:00\u2009\u2013\u20094:00\u202fPM')
  })
})

test('GH issue #4535 - same day midnight should show 00:00 not 24:00', function () {
  // Bug report: same-day range starting at midnight shows "24:00-24:45"
  // Output: "Sun, 3 May 2026, 24:00-24:45"
  // Expected: "Sun, 3 May 2026, 00:00–00:45"
  const dtf = new DateTimeFormat('en-GB', {
    weekday: 'short',
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: 'numeric',
    hour12: false,
  })

  const result = dtf.formatRange(
    new Date('2026-05-03T00:00:00'),
    new Date('2026-05-03T00:45:00')
  )
  expect(result).toBe('Sun, 3 May 2026, 00:00\u201300:45')
})

it('compares ranges at displayed precision without changing shared patterns', () => {
  const start = Date.UTC(2020, 0, 2, 1, 2, 3, 234)
  const end = Date.UTC(2020, 0, 2, 1, 2, 3, 567)
  const options = {
    timeZone: 'UTC',
    minute: 'numeric',
    second: 'numeric',
  } as const
  const seconds = new DateTimeFormat('en', options)
  expect(seconds.formatRange(start, end)).toBe('02:03')
  expect(
    seconds
      .formatRangeToParts(start, end)
      .every(part => part.source === 'shared')
  ).toBe(true)
  for (const fractionalSecondDigits of [1, 3, 2, 1] as const) {
    const formatter = new DateTimeFormat('en', {
      ...options,
      fractionalSecondDigits,
    })
    expect(formatter.formatRange(start, end)).toBe(
      `${formatter.format(start)}\u2009–\u2009${formatter.format(end)}`
    )
  }
  expect(seconds.formatRange(start, end)).toBe('02:03')
})

it('preserves both day periods across 11 AM and noon', () => {
  const formatter = new DateTimeFormat('en', {
    timeZone: 'UTC',
    hour: 'numeric',
    hour12: true,
  })
  const parts = formatter.formatRangeToParts(
    Date.UTC(2020, 0, 2, 11),
    Date.UTC(2020, 0, 2, 12)
  )
  expect(
    parts.filter(part => part.type === 'dayPeriod').map(part => part.value)
  ).toEqual(['AM', 'PM'])
})

it('keeps date-context month grammar when the month is shared', () => {
  const formatter = new DateTimeFormat('ru', {
    timeZone: 'UTC',
    month: 'short',
    day: 'numeric',
  })
  const start = Date.UTC(2024, 4, 3)
  const end = Date.UTC(2024, 4, 5)
  const parts = formatter.formatRangeToParts(start, end)
  expect(parts).toContainEqual({type: 'month', value: 'мая', source: 'shared'})
  expect(
    parts.filter(part => part.type === 'day').map(part => part.source)
  ).toEqual(['startRange', 'endRange'])
  expect(parts.map(part => part.value).join('')).toBe(
    formatter.formatRange(start, end)
  )
})

it.each([
  [
    'same date',
    Date.UTC(2024, 4, 3),
    Date.UTC(2024, 4, 3, 0, 45),
    ['24', '24'],
  ],
  [
    'different dates',
    Date.UTC(2024, 4, 3, 22),
    Date.UTC(2024, 4, 4),
    ['22', '24'],
  ],
  ['equal endpoints', Date.UTC(2024, 4, 3), Date.UTC(2024, 4, 3), ['24']],
] as const)('uses h24 midnight for %s', (_name, start, end, hours) => {
  const formatter = new DateTimeFormat('en-GB', {
    timeZone: 'UTC',
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h24',
  })
  const parts = formatter.formatRangeToParts(start, end)
  expect(
    parts.filter(part => part.type === 'hour').map(part => part.value)
  ).toEqual(hours)
  expect(parts.map(part => part.value).join('')).toBe(
    formatter.formatRange(start, end)
  )
})

it.each([
  [
    'spring forward',
    Date.UTC(2024, 2, 10, 6, 30),
    Date.UTC(2024, 2, 10, 7, 30),
    ['01', '03'],
  ],
  [
    'fall back',
    Date.UTC(2024, 10, 3, 4, 30),
    Date.UTC(2024, 10, 3, 7, 30),
    ['00', '02'],
  ],
] as const)('uses each endpoint time across %s', (_name, start, end, hours) => {
  const formatter = new DateTimeFormat('en-GB', {
    timeZone: 'America/New_York',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
  })
  const parts = formatter.formatRangeToParts(start, end)
  expect(parts.filter(part => part.type === 'hour')).toEqual([
    {type: 'hour', value: hours[0], source: 'startRange'},
    {type: 'hour', value: hours[1], source: 'endRange'},
  ])
  expect(parts.map(part => part.value).join('')).toBe(
    formatter.formatRange(start, end)
  )
})

it('uses CLDR fallback hour width independently of single-date width', () => {
  const formatter = new DateTimeFormat('en-GB', {
    timeZone: 'UTC',
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: '2-digit',
    second: '2-digit',
  })
  const start = Date.UTC(2024, 0, 15, 5, 15)
  const end = Date.UTC(2024, 0, 17, 5, 45)
  expect(
    formatter.formatToParts(start).find(part => part.type === 'hour')?.value
  ).toBe('5')
  expect(
    formatter
      .formatRangeToParts(start, end)
      .filter(part => part.type === 'hour')
      .map(part => part.value)
  ).toEqual(['05', '05'])
})

it('formats shared timezone fields from the start endpoint across DST', () => {
  const formatter = new DateTimeFormat('en', {
    timeZone: 'America/New_York',
    hour: 'numeric',
    minute: '2-digit',
    timeZoneName: 'long',
  })
  const start = Date.UTC(2024, 2, 10, 6, 59)
  const end = Date.UTC(2024, 2, 10, 7)
  expect(
    formatter
      .formatRangeToParts(start, end)
      .filter(part => part.type === 'timeZoneName')
  ).toEqual([{type: 'timeZoneName', value: 'EST', source: 'shared'}])
})

it('retains both flexible periods when their boundary precedes the hour difference', () => {
  const formatter = new DateTimeFormat('en', {
    timeZone: 'UTC',
    hour: 'numeric',
    minute: '2-digit',
    hourCycle: 'h12',
    dayPeriod: 'long',
  })
  expect(
    formatter
      .formatRangeToParts(
        Date.UTC(2026, 10, 6, 17),
        Date.UTC(2026, 10, 6, 18, 15)
      )
      .filter(part => part.type === 'dayPeriod')
  ).toEqual([
    {type: 'dayPeriod', value: 'in the afternoon', source: 'startRange'},
    {type: 'dayPeriod', value: 'in the evening', source: 'endRange'},
  ])
})

it('includes both local dates for standalone day periods across midnight', () => {
  const start = Date.UTC(2024, 0, 1)
  const end = Date.UTC(2024, 0, 1, 15, 33)
  for (const dayPeriod of ['narrow', 'short', 'long'] as const) {
    const formatter = new DateTimeFormat('en', {
      timeZone: 'America/New_York',
      dayPeriod,
    })
    const parts = formatter.formatRangeToParts(start, end)
    const dateAndPeriod = (source: 'startRange' | 'endRange') =>
      parts
        .filter(part => part.source === source)
        .map(part => part.value)
        .join('')
    expect(dateAndPeriod('startRange')).toBe('12/31/2023, in the evening')
    expect(dateAndPeriod('endRange')).toBe('1/1/2024, in the morning')
    expect(formatter.formatRangeToParts(start, start + 3600000)).toEqual([
      {type: 'dayPeriod', value: 'in the evening', source: 'shared'},
    ])
  }
})

it('uses the closest CLDR zoned fallback independently of single-date widths', () => {
  const formatter = new DateTimeFormat('fa', {
    calendar: 'gregory',
    numberingSystem: 'latn',
    timeZone: 'America/New_York',
    hour: 'numeric',
    minute: '2-digit',
    timeZoneName: 'long',
  })
  const start = Date.UTC(2024, 0, 15, 10, 15)
  const end = Date.UTC(2024, 0, 17, 10, 45)
  expect(
    formatter.formatToParts(start).find(part => part.type === 'hour')?.value
  ).toBe('5')
  expect(
    formatter
      .formatRangeToParts(start, end)
      .filter(part => part.type === 'hour')
      .map(part => part.value)
  ).toEqual(['05', '05'])
})

it('uses numeric CLDR dates for combined medium-style intervals', () => {
  const formatter = new DateTimeFormat('zh', {
    timeZone: 'UTC',
    dateStyle: 'medium',
    timeStyle: 'short',
  })
  const start = Date.UTC(2024, 0, 15, 10, 15)
  expect(formatter.formatRange(start, Date.UTC(2024, 0, 15, 11, 45))).toBe(
    '2024/1/15 10:15–11:45'
  )
  expect(formatter.formatRange(start, Date.UTC(2024, 0, 17, 10, 45))).toBe(
    '2024/1/15 10:15 – 2024/1/17 10:45'
  )
})

it('uses complete fallback endpoints when an AM/PM interval is absent', () => {
  const base = en as unknown as Parameters<
    typeof DateTimeFormat.__addLocaleData
  >[0]
  DateTimeFormat.__addLocaleData({
    ...base,
    locale: 'en-XA',
    data: {
      ...base.data,
      calendarData: {},
      ca: ['gregory'],
      formats: {gregory: {hm: 'h:mm a'}},
      intervalFormats: {
        intervalFormatFallback: '{0} – {1}',
        hm: {h: 'h:mm–h:mm a', m: 'h:mm–h:mm a'},
      },
    },
  })
  const formatter = new DateTimeFormat('en-XA', {
    timeZone: 'UTC',
    hour: 'numeric',
    minute: '2-digit',
    hour12: true,
  })
  expect(
    formatter.formatRange(Date.UTC(2024, 0, 15, 1), Date.UTC(2024, 0, 15, 13))
  ).toBe('1:00 AM – 1:00 PM')
})

test('compact interval templates preserve connectors and endpoint order', () => {
  const base = en as unknown as Parameters<
    typeof DateTimeFormat.__addLocaleData
  >[0]
  DateTimeFormat.__addLocaleData({
    ...base,
    locale: 'en-XB',
    data: {
      ...base.data,
      calendarData: {},
      ca: ['gregory'],
      formats: {gregory: {'yMMMd, Hm': 'MMM d, y HH:mm'}},
      intervalFormats: {intervalFormatFallback: '{1} – {0}'},
      intervalFormatTemplates: {
        dates: [['yMMMd', 'MMM d, y', '{1}, {0}', "{1} 'at' {0}"]],
        times: [
          [
            'Hm',
            'HH:mm',
            {
              H: 'latestFirst:HH:mm–HH:mm',
              fallback: 'HH:mm–HH:mm',
            },
          ],
        ],
      },
    },
  })
  const formatter = new DateTimeFormat('en-XB', {
    timeZone: 'UTC',
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
  })
  const start = Date.UTC(2024, 0, 15, 10, 15)
  const end = Date.UTC(2024, 0, 15, 11, 45)
  expect(formatter.formatRange(start, end)).toBe('Jan 15, 2024, 11:45–10:15')
  expect(formatter.formatRange(start, end + 86400000)).toBe(
    'Jan 16, 2024 at 11:45 – Jan 15, 2024 at 10:15'
  )
  expect(
    formatter
      .formatRangeToParts(start, end)
      .filter(part => part.type === 'hour')
      .map(part => part.source)
  ).toEqual(['endRange', 'startRange'])
})

it.each([
  [
    'long',
    'MMMM d',
    'December 29',
    'December 30',
    'December 29, 2025',
    'January 4, 2026',
  ],
  ['2-digit', 'MM/dd', '12/29', '12/30', '12/29/2025', '01/4/2026'],
] as const)(
  'adds the year to %s month and time ranges without a yearly pattern of that width',
  (month, pattern, day, nextDay, dayAndYear, nextYear) => {
    const base = en as unknown as Parameters<
      typeof DateTimeFormat.__addLocaleData
    >[0]
    const key = pattern.replace(/[^Md]/g, '')
    DateTimeFormat.__addLocaleData({
      ...base,
      locale: 'en-XC',
      data: {
        ...base.data,
        calendarData: {},
        ca: ['gregory'],
        formats: {gregory: {[`${key}, Hm`]: `${pattern}, HH:mm`}},
        intervalFormats: {intervalFormatFallback: '{0} – {1}'},
        intervalFormatTemplates: {
          dates: [
            [key, pattern, '{1}, {0}', '{1}, {0}'],
            ['yMMMd', 'MMM d, y', '{1}, {0}', '{1}, {0}'],
            ['yMd', 'M/d/y', '{1}, {0}', '{1}, {0}'],
          ],
          times: [['Hm', 'HH:mm', {H: 'HH:mm–HH:mm'}]],
        },
      },
    })
    const formatter = new DateTimeFormat('en-XC', {
      timeZone: 'UTC',
      month,
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    })
    const start = Date.UTC(2025, 11, 29, 22)
    expect(formatter.formatRange(start, Date.UTC(2025, 11, 30, 2))).toBe(
      `${day}, 22:00 – ${nextDay}, 02:00`
    )
    expect(formatter.formatRange(start, Date.UTC(2026, 0, 4, 2))).toBe(
      `${dayAndYear}, 22:00 – ${nextYear}, 02:00`
    )
  }
)

it.each(['h11', 'h12'] as const)(
  'keeps default CLDR spacing for en-GB %s',
  hourCycle => {
    const formatter = new DateTimeFormat('en-GB', {
      timeZone: 'UTC',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle,
    })
    expect(formatter.format(Date.UTC(2024, 0, 15, 12))).toBe(
      `${hourCycle === 'h11' ? '00' : '12'}:00\u202fpm`
    )
  }
)
