// eslint-disable-next-line no-unused-expressions -- Hermes evaluates this shared helper factory.
;(function () {
  'use strict'
  const apply = Reflect.apply
  const create = Object.create
  const define = Object.defineProperty
  const object = Object
  const charCodeAt = String.prototype.charCodeAt
  const wmGet = WeakMap.prototype.get
  const wmSet = WeakMap.prototype.set
  const primitiveKey = Symbol.toPrimitive
  const BadReceiver = TypeError
  const BadOption = RangeError
  const matchers = ['lookup', 'best fit'] as const
  const styles = ['long', 'short', 'narrow'] as const

  let lastCanon: Function | undefined
  let canonCache: Record<string, string> = create(null)
  let canonCacheSize = 0

  function isObj(value: unknown): boolean {
    return (
      value !== null &&
      (typeof value === 'object' || typeof value === 'function')
    )
  }

  function wm<V>(): WeakMap<object, V> {
    const map = new WeakMap<object, V>()
    define(map, 'get', {value: wmGet})
    define(map, 'set', {value: wmSet})
    return map
  }

  function prop(
    target: object,
    key: PropertyKey,
    value: unknown,
    enumerable = false,
    writable = true
  ): void {
    const descriptor = create(null)
    descriptor.value = value
    descriptor.writable = writable
    descriptor.enumerable = enumerable
    descriptor.configurable = true
    define(target, key, descriptor)
  }

  function opts(value: unknown, strict = false, required = false): any {
    if (value === undefined) {
      if (required) throw new BadReceiver('options must be an object')
      return create(null)
    }
    if (value === null || (strict && !isObj(value)))
      throw new BadReceiver('options must be an object')
    return strict ? value : object(value)
  }

  function opt(
    o: any,
    key: string,
    choices: readonly string[],
    fallback: string,
    errPrefix: string
  ): string {
    const value = o[key]
    if (value === undefined) return fallback
    const text = `${value}`
    for (let i = 0; i < choices.length; i++)
      if (text === choices[i]) return text
    throw new BadOption(errPrefix + key)
  }

  function optUndef(
    o: any,
    key: string,
    choices: readonly string[] | undefined,
    errPrefix: string
  ): string | undefined {
    const value = o[key]
    if (value === undefined) return undefined
    const text = `${value}`
    if (choices === undefined) return text
    for (let i = 0; i < choices.length; i++)
      if (text === choices[i]) return text
    throw new BadOption(errPrefix + key)
  }

  function optIdxVal(
    value: unknown,
    key: string,
    choices: readonly string[],
    errPrefix: string
  ): number {
    const text = `${value}`
    for (let i = 0; i < choices.length; i++) if (text === choices[i]) return i
    throw new BadOption(errPrefix + key)
  }

  function optIdx(
    o: any,
    key: string,
    choices: readonly string[],
    fallback: number,
    errPrefix: string
  ): number {
    const value = o[key]
    if (value === undefined) return fallback
    const text = `${value}`
    for (let i = 0; i < choices.length; i++) if (text === choices[i]) return i
    throw new BadOption(errPrefix + key)
  }

  function canon(
    locales: unknown,
    canonicalize: Function,
    intl: object
  ): string | string[] | undefined {
    if (locales === undefined) return undefined
    if (typeof locales === 'string') {
      if (canonicalize !== lastCanon) {
        canonCache = create(null)
        canonCacheSize = 0
        lastCanon = canonicalize
      }
      const cached = canonCache[locales]
      if (cached !== undefined) return cached
      const result = apply(canonicalize, intl, [locales]) as string[]
      if (result.length !== 1) return result
      const tag = result[0]
      if (locales.length <= 64) {
        if (canonCacheSize >= 256) {
          canonCache = create(null)
          canonCacheSize = 0
        }
        canonCache[locales] = tag
        canonCacheSize++
      }
      return tag
    }
    return apply(canonicalize, intl, [locales]) as string[]
  }

  function canonGet(locale: string): string | undefined {
    return canonCache[locale]
  }

  function uType(text: string): boolean {
    let length = 0
    for (let i = 0; i < text.length; i++) {
      const code = apply(charCodeAt, text, [i]) as number
      if (code === 45) {
        if (length < 3 || length > 8) return false
        length = 0
      } else {
        if (
          !(
            (code >= 48 && code <= 57) ||
            (code >= 65 && code <= 90) ||
            (code >= 97 && code <= 122)
          )
        )
          return false
        length++
      }
    }
    return length >= 3 && length <= 8
  }

  function supFlags(
    requested: string[],
    flags: number | string,
    onErr: (code: number) => never
  ): string[] {
    if (typeof flags === 'number') {
      if (flags < 0) onErr(-flags)
      if (flags === 0) return []
      if (flags === 1) return [requested[0]]
      if (flags === 2) return [requested[1]]
      if (flags === 3) return [requested[0], requested[1]]
      const out: string[] = []
      for (let i = 0; i < requested.length; i++)
        if ((flags & (1 << i)) !== 0) out[out.length] = requested[i]
      return out
    }
    const out: string[] = []
    for (let i = 0; i < flags.length; i++)
      if (apply(charCodeAt, flags, [i]) === 49) out[out.length] = requested[i]
    return out
  }

  function primitive(value: any): any {
    if (!isObj(value)) return value
    const exotic = value[primitiveKey]
    if (exotic !== undefined && exotic !== null) {
      if (typeof exotic !== 'function')
        throw new BadReceiver('@@toPrimitive is not callable')
      const result = apply(exotic, value, ['number'])
      if (isObj(result))
        throw new BadReceiver('Cannot convert object to primitive value')
      return result
    }
    const methods = ['valueOf', 'toString']
    for (let i = 0; i < methods.length; i++) {
      const method = value[methods[i]]
      if (typeof method === 'function') {
        const result = apply(method, value, [])
        if (!isObj(result)) return result
      }
    }
    throw new BadReceiver('Cannot convert object to primitive value')
  }

  function math(value: unknown): {
    text: string
    bigint: boolean
    string: boolean
  } {
    const prim = primitive(value)
    if (typeof prim === 'bigint')
      return {text: `${prim}`, bigint: true, string: false}
    if (typeof prim === 'symbol')
      throw new BadReceiver('Cannot convert Symbol to number')
    const numeric = +prim
    if (typeof prim === 'string' && numeric === numeric)
      return {text: prim, bigint: false, string: true}
    return {
      text: numeric === 0 && 1 / numeric < 0 ? '-0' : `${numeric}`,
      bigint: false,
      string: false,
    }
  }

  return {
    wm,
    isObj,
    prop,
    opts,
    opt,
    optUndef,
    optIdx,
    optIdxVal,
    canon,
    canonGet,
    uType,
    supFlags,
    math,
    matchers,
    styles,
  }
})
