import {currencyMinorScale} from '#packages/utils/currencyMinorScale'
import {expect, describe, it} from 'vitest'
describe('currencyMinorScale', () => {
  it('should return 100 for USD', () => {
    expect(currencyMinorScale('USD')).toBe(100)
  })

  it('should return 100 for EUR', () => {
    expect(currencyMinorScale('EUR')).toBe(100)
  })

  it('should return 1 for JPY', () => {
    expect(currencyMinorScale('JPY')).toBe(1)
  })

  it('should return 1000 for KWD', () => {
    expect(currencyMinorScale('KWD')).toBe(1000)
  })

  it('should use CLDR fraction digits for IDR, HUF, and COP', () => {
    expect(currencyMinorScale('IDR')).toBe(1)
    expect(currencyMinorScale('HUF')).toBe(1)
    expect(currencyMinorScale('COP')).toBe(1)
  })

  it('should throw an error for unknown currency code', () => {
    expect(() => currencyMinorScale('UNKNOWN')).toThrow(
      'Unknown currency code: UNKNOWN'
    )
  })
})
