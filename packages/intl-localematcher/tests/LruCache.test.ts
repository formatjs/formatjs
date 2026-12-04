import {createLruCache} from '#packages/intl-localematcher/abstract/LruCache.js'
import {expect, test} from 'vitest'

test('evicts the oldest entry first and never exceeds its size', () => {
  const cache = createLruCache<number>(2, 10)
  for (const [index, key] of ['a', 'b', 'c', 'd'].entries()) {
    cache.set(key, index)
    expect(cache.size()).toBe(Math.min(index + 1, 2))
  }
  expect(cache.get('a')).toBeUndefined()
  expect(cache.get('b')).toBeUndefined()
  expect(cache.get('c')).toBe(2)
  expect(cache.get('d')).toBe(3)
})

test('a hit protects an entry from the next eviction', () => {
  const cache = createLruCache<number>(2, 10)
  cache.set('a', 1)
  cache.set('b', 2)
  expect(cache.get('a')).toBe(1)
  cache.set('c', 3)
  expect(cache.get('b')).toBeUndefined()
  expect(cache.get('a')).toBe(1)
})

test('overwriting refreshes an entry without evicting another', () => {
  const cache = createLruCache<number>(2, 10)
  cache.set('a', 1)
  cache.set('b', 2)
  cache.set('a', 3)
  expect(cache.size()).toBe(2)
  cache.set('c', 4)
  expect(cache.get('b')).toBeUndefined()
  expect(cache.get('a')).toBe(3)
})

test('does not store keys above the length limit', () => {
  const cache = createLruCache<number>(2, 3)
  cache.set('abc', 1)
  cache.set('abcd', 2)
  expect(cache.get('abc')).toBe(1)
  expect(cache.get('abcd')).toBeUndefined()
  expect(cache.size()).toBe(1)
})
