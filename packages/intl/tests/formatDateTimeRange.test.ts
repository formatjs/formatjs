import {expect, it, vi} from 'vitest'
import {formatDateTimeRange} from '#packages/intl/dateTime'

it('passes dayPeriod to Intl.DateTimeFormat', () => {
  const onError = vi.fn()
  const from = Date.UTC(2024, 0, 1, 9)
  const to = Date.UTC(2024, 0, 1, 22)
  const options: Intl.DateTimeFormatOptions = {
    hour: 'numeric',
    dayPeriod: 'long',
    timeZone: 'UTC',
  }

  const range = formatDateTimeRange(
    {locale: 'en', formats: {}, onError},
    (...args) => new Intl.DateTimeFormat(...args),
    from,
    to,
    options
  )

  expect(range).toContain('in the morning')
  expect(range).toContain('at night')
  expect(range).toBe(
    new Intl.DateTimeFormat('en', options).formatRange(from, to)
  )
  expect(onError).not.toHaveBeenCalled()
})
