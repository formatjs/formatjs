/* eslint-disable @typescript-eslint/camelcase */
import {describe, it, expect, beforeEach, afterEach, vi} from 'vitest'
import {formatList as formatListFn} from '#packages/intl/list'

import {type IntlConfig, type IntlFormatters} from '#packages/intl/types'

describe('format API', () => {
  const {NODE_ENV} = process.env

  let config: IntlConfig<any>
  let getListFormat: any
  beforeEach(() => {
    config = {
      locale: 'en',

      messages: {},

      defaultLocale: 'en',
      defaultFormats: {},

      onError: vi.fn(),
    }

    getListFormat = vi
      .fn()
      .mockImplementation((...args) => new Intl.ListFormat(...args))
  })

  afterEach(() => {
    process.env.NODE_ENV = NODE_ENV
  })

  describe('formatList()', function () {
    let formatList: IntlFormatters['formatList']

    beforeEach(() => {
      // @ts-ignore
      formatList = formatListFn.bind(null, config, getListFormat)
    })

    it('should handle regular element', function () {
      expect(formatList(['me', 'myself', 'I'])).toBe('me, myself, and I')
    })
    it('should handle regular element', function () {
      expect(formatList(['me', {foo: 'myself'}, 'I'])).toEqual([
        'me, ',
        {foo: 'myself'},
        ', and I',
      ])
    })
    it('should keep items named like Object.prototype keys', function () {
      expect(formatList(['constructor', 'toString', '__proto__'])).toBe(
        'constructor, toString, and __proto__'
      )
      expect(formatList(['constructor', {foo: 'myself'}])).toEqual([
        'constructor and ',
        {foo: 'myself'},
      ])
    })
    it('should format [] as ""', function () {
      expect(formatList([])).toBe('')
    })
  })
})
