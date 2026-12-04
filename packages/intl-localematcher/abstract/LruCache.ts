const call = Function.prototype.call
const LruMap = Map
const getEntry = call.bind(LruMap.prototype.get) as <V>(
  map: Map<string, V>,
  key: string
) => V | undefined
const setEntry = call.bind(LruMap.prototype.set) as <V>(
  map: Map<string, V>,
  key: string,
  value: V
) => void
const deleteEntry = call.bind(LruMap.prototype.delete) as (
  map: Map<string, unknown>,
  key: string
) => boolean
const entryCount = call.bind(
  Object.getOwnPropertyDescriptor(LruMap.prototype, 'size')!.get!
) as (map: Map<string, unknown>) => number
const entryKeys = call.bind(LruMap.prototype.keys) as (
  map: Map<string, unknown>
) => Iterator<string>
const nextKey = call.bind(Object.getPrototypeOf(new LruMap().keys()).next) as (
  keys: Iterator<string>
) => IteratorResult<string>

/** Bounded LRU cache for locale-matching memoization. */
export interface LruCache<V> {
  get(key: string): V | undefined
  set(key: string, value: V): void
  size(): number
}

/**
 * Least-recently-used cache; `undefined` values count as missing. Entries with
 * keys longer than `maxKeyLength` are not stored.
 */
export function createLruCache<V>(
  maxSize: number,
  maxKeyLength: number
): LruCache<V> {
  // Map iterates in insertion order, so reinserting on use keeps the least
  // recently used key first.
  const entries = new LruMap<string, V>()
  return {
    get(key: string): V | undefined {
      const value = getEntry(entries, key)
      if (value !== undefined) {
        deleteEntry(entries, key)
        setEntry(entries, key, value)
      }
      return value
    },
    set(key: string, value: V): void {
      if (key.length > maxKeyLength) return
      if (!deleteEntry(entries, key) && entryCount(entries) >= maxSize)
        deleteEntry(entries, nextKey(entryKeys(entries)).value)
      setEntry(entries, key, value)
    },
    size: (): number => entryCount(entries),
  }
}
