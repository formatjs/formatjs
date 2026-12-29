import {
  countriesUsingDefaultCurrency,
  defaultCurrency,
} from '#packages/utils/defaultCurrency'
import {expect, describe, it} from 'vitest'
describe('defaultCurrency', () => {
  it('should return the default currency when no currency is provided', () => {
    const result = defaultCurrency()
    expect(result).toBe('USD')
  })

  it('should return the provided currency when a valid currency is provided', () => {
    const result = defaultCurrency('DE')
    expect(result).toBe('EUR')
  })

  it('should return the default currency when an invalid currency is provided', () => {
    const result = defaultCurrency('XY')
    expect(result).toBe('USD')
  })

  it('should return the primary currency when a region has several', () => {
    expect(defaultCurrency('CN')).toBe('CNY')
    expect(defaultCurrency('HT')).toBe('HTG')
    expect(defaultCurrency('PA')).toBe('PAB')
    expect(defaultCurrency('BT')).toBe('BTN')
    expect(defaultCurrency('NA')).toBe('NAD')
  })

  it('should list China under CNY', () => {
    expect(countriesUsingDefaultCurrency('CNY')).toContain('CN')
    expect(countriesUsingDefaultCurrency('CNH')).toEqual([])
  })
})
