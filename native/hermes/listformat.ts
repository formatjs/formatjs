// eslint-disable-next-line no-unused-expressions -- Hermes evaluates this factory.
;(function (native: {
  nativeLoad: (pack: string) => number
  nativeInfo: () => string | number
  nativeSupported: (requested: string[], lookup: boolean) => number | string
  nativeCapture: (requested: string[], lookup: boolean) => object | number
  nativeCreate: (
    snapshot: object,
    type: number,
    style: number
  ) => object | number
  nativeCreateDefault: (
    requested: string[] | string | undefined
  ) => object | number
  nativeCreateFull: (
    requested: string[] | string | undefined,
    lookup: boolean,
    type: number,
    style: number
  ) => object | number
  nativeQuery: (handle: object, request: string) => string | number
  nativeFormat: (handle: object, values: string[]) => string
  nativeParts: (
    handle: object,
    values: string[],
    build: (target: object[] | undefined, startIndex: number) => object[]
  ) => object[]
  nativeFormatSmall: (handle: object, ...values: string[]) => string
  nativePartsSmall: (
    handle: object,
    build: (target: object[] | undefined, startIndex: number) => object[],
    ...values: string[]
  ) => object[]
  nativeResolvedOptions: (
    handle: object,
    build: (locale: string, kind: number, style: number) => () => object
  ) => () => object
}) {
  'use strict'
  const {
    nativeLoad,
    nativeInfo,
    nativeSupported,
    nativeCreateDefault,
    nativeCreateFull,
    nativeQuery,
    nativeFormat,
    nativeParts,
    nativeFormatSmall,
    nativePartsSmall,
    nativeResolvedOptions,
  } = native
  const apply = Reflect.apply
  const join = Array.prototype.join
  const create = Object.create
  const define = Object.defineProperty
  const setPrototypeOf = Object.setPrototypeOf
  const object = Object
  const objectPrototype = Object.prototype
  const parse = JSON.parse
  const BadReceiver = TypeError
  const BadOption = RangeError
  // ECMA-402 §14.4: the native handle owns the instance's locale and patterns.
  // https://tc39.es/ecma402/#sec-properties-of-intl-listformat-instances
  const slots = new WeakMap<object, object>()
  const wmGet = WeakMap.prototype.get
  const wmSet = WeakMap.prototype.set
  define(slots, 'get', {value: wmGet})
  define(slots, 'set', {value: wmSet})
  const resolvedCache = new WeakMap<object, () => object>()
  define(resolvedCache, 'get', {value: wmGet})
  define(resolvedCache, 'set', {value: wmSet})
  let canonicalCache: Record<string, string> = create(null)
  let canonicalCacheSize = 0
  let defaultHandleCache: Record<string, object> = create(null)
  let defaultHandleCacheSize = 0
  let fullHandleCache: Record<string, object> = create(null)
  let fullHandleCacheSize = 0
  let fastInitDepth = 0
  const deferredLoads: string[] = []
  function invalidateCaches(): void {
    defaultHandleCache = create(null)
    defaultHandleCacheSize = 0
    fullHandleCache = create(null)
    fullHandleCacheSize = 0
  }
  function flushDeferredLoads(): void {
    while (deferredLoads.length > 0) {
      const pack = deferredLoads.shift()!
      const status = nativeLoad(pack)
      if (status !== 0) decoded(status)
    }
    invalidateCaches()
  }
  type JoinPlan = {separator: string; lastSeparator: string}
  // Private handle metadata avoids another set of weak keys during collection.
  const planKey = Symbol()
  type Handle = {[planKey]?: JoinPlan | null | false}
  const matchers = ['lookup', 'best fit'] as const
  const types = ['conjunction', 'disjunction', 'unit'] as const
  const styles = ['long', 'short', 'narrow'] as const
  const root = globalThis as any
  const intl = root.Intl || (root.Intl = {})
  const canonicalize = intl.getCanonicalLocales
  if (typeof canonicalize !== 'function')
    throw new BadReceiver('Install Intl.getCanonicalLocales before ListFormat')

  function decoded(value: string | number): any {
    if (typeof value === 'number')
      throw new BadOption('Invalid Intl.ListFormat options or locale data')
    return parse(value)
  }
  function options(value: unknown): any {
    if (value === undefined) return create(null)
    if (value === null) throw new BadReceiver('options must not be null')
    return object(value)
  }
  function constructorOptions(value: unknown): any {
    if (value === undefined) return create(null)
    if (!isObject(value)) throw new BadReceiver('options must be an object')
    return value
  }
  function option(
    options: any,
    name: string,
    choices: readonly string[],
    fallback: string
  ): string {
    const value = options[name]
    if (value === undefined) return fallback
    const text = `${value}`
    for (let index = 0; index < choices.length; index++)
      if (text === choices[index]) return text
    throw new BadOption('Invalid Intl.ListFormat option: ' + name)
  }
  function isObject(value: unknown): boolean {
    return (
      value !== null &&
      (typeof value === 'object' || typeof value === 'function')
    )
  }
  function canonicalizeFast(locales: unknown): string | string[] | undefined {
    if (locales === undefined) return undefined
    if (typeof locales === 'string') {
      const cached = canonicalCache[locales]
      if (cached !== undefined) return cached
      const result = canonicalize(locales) as string[]
      const tag = result[0]
      if (locales.length <= 64) {
        if (canonicalCacheSize >= 128) {
          canonicalCache = create(null)
          canonicalCacheSize = 0
        }
        canonicalCache[locales] = tag
        canonicalCacheSize++
      }
      return tag
    }
    return canonicalize(locales) as string[]
  }
  function slot(receiver: unknown): object {
    const handle = slots.get(receiver as object)
    if (!handle) throw new BadReceiver('Incompatible Intl.ListFormat receiver')
    return handle
  }
  function initialize(receiver: object, handle: object | number): ListFormat {
    if (typeof handle === 'number') decoded(handle)
    slots.set(receiver, handle as object)
    return receiver
  }
  function property(
    target: object,
    name: PropertyKey,
    value: unknown,
    enumerable = false,
    writable = true
  ): void {
    const descriptor = create(null)
    descriptor.value = value
    descriptor.writable = writable
    descriptor.enumerable = enumerable
    descriptor.configurable = true
    define(target, name, descriptor)
  }
  const partsDesc = create(null) as PropertyDescriptor
  partsDesc.writable = true
  partsDesc.enumerable = true
  partsDesc.configurable = true
  function buildListParts(
    target: object[] | undefined,
    startIndex: number
  ): object[] {
    const n = (arguments.length - 2) >>> 1
    if (target === undefined) {
      switch (n) {
        case 0:
          return []
        case 1:
          return [{type: arguments[2], value: arguments[3]}]
        case 2:
          return [
            {type: arguments[2], value: arguments[3]},
            {type: arguments[4], value: arguments[5]},
          ]
        case 3:
          return [
            {type: arguments[2], value: arguments[3]},
            {type: arguments[4], value: arguments[5]},
            {type: arguments[6], value: arguments[7]},
          ]
        case 5:
          return [
            {type: arguments[2], value: arguments[3]},
            {type: arguments[4], value: arguments[5]},
            {type: arguments[6], value: arguments[7]},
            {type: arguments[8], value: arguments[9]},
            {type: arguments[10], value: arguments[11]},
          ]
        case 7:
          return [
            {type: arguments[2], value: arguments[3]},
            {type: arguments[4], value: arguments[5]},
            {type: arguments[6], value: arguments[7]},
            {type: arguments[8], value: arguments[9]},
            {type: arguments[10], value: arguments[11]},
            {type: arguments[12], value: arguments[13]},
            {type: arguments[14], value: arguments[15]},
          ]
      }
      target = []
      startIndex = 0
    }
    for (let i = 0; i < n; i++) {
      partsDesc.value = {
        type: arguments[2 + (i << 1)],
        value: arguments[3 + (i << 1)],
      }
      define(target, startIndex + i, partsDesc)
    }
    return target
  }
  function buildListResolvedFactory(
    locale: string,
    kind: number,
    style: number
  ): () => object {
    const resolvedType = types[kind]
    const resolvedStyle = styles[style]
    return () => ({locale, type: resolvedType, style: resolvedStyle})
  }
  function callList<T>(
    input: unknown,
    handle: object,
    small: (...args: any[]) => T,
    large: (...args: any[]) => T,
    builder?: (...args: any[]) => any
  ): T {
    // ECMA-402 §14.5.5 steps 1–4: close the iterator on a non-string value.
    // https://tc39.es/ecma402/#sec-createstringlistfromiterable
    if (input === undefined)
      return builder !== undefined ? small(handle, builder) : small(handle)
    let first = '',
      second = '',
      third = '',
      fourth = ''
    let length = 0
    let values: string[] | undefined
    for (const value of input as Iterable<unknown>) {
      if (typeof value !== 'string')
        throw new BadReceiver('Iterable yielded a non-string value')
      if (values !== undefined) {
        values[length++] = value
        continue
      }
      switch (length) {
        case 0:
          first = value
          break
        case 1:
          second = value
          break
        case 2:
          third = value
          break
        case 3:
          fourth = value
          break
        default:
          values = [first, second, third, fourth]
          // Larger copies stay private; inherited index setters cannot observe them.
          setPrototypeOf(values, null)
          values[length] = value
      }
      length++
    }
    if (builder !== undefined) {
      switch (length) {
        case 0:
          return small(handle, builder)
        case 1:
          return small(handle, builder, first)
        case 2:
          return small(handle, builder, first, second)
        case 3:
          return small(handle, builder, first, second, third)
        case 4:
          return small(handle, builder, first, second, third, fourth)
        default:
          return large(handle, values!, builder)
      }
    }
    switch (length) {
      case 0:
        return small(handle)
      case 1:
        return small(handle, first)
      case 2:
        return small(handle, first, second)
      case 3:
        return small(handle, first, second, third)
      case 4:
        return small(handle, first, second, third, fourth)
      default:
        // Rust authorizes only context-free separators; keep all other shapes native.
        if ((large as unknown) === nativeFormat) {
          const record = handle as Handle
          let plan = record[planKey]
          // Long lists repay setup immediately; shorter lists wait for reuse.
          if (plan === undefined && length < 128) {
            define(record, planKey, {
              __proto__: null,
              value: false,
              writable: true,
            } as PropertyDescriptor)
            return large(handle, values!)
          }
          if (plan === undefined || plan === false) {
            plan = decoded(
              nativeQuery(handle, '{"method":"joinPlan"}')
            ) as JoinPlan | null
            define(record, planKey, {
              __proto__: null,
              value: plan,
              writable: true,
            } as PropertyDescriptor)
          }
          if (plan !== null) {
            const last = values![length - 1]
            values!.length = length - 1
            return (apply(join, values!, [plan.separator]) +
              plan.lastSeparator +
              last) as unknown as T
          }
        }
        return large(handle, values!)
    }
  }
  // ECMA-402 §14.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-intl-listformat-constructor
  //
  // ECMA-402 §14.1.1 steps 1–6: allocate before ResolveOptions. A derived constructor
  // avoids Hermes allocating from newTarget.prototype before our explicit Get.
  // https://tc39.es/ecma402/#sec-Intl.ListFormat
  class ListFormat extends null {
    constructor(
      locales: unknown = undefined,
      optionsInput: unknown = undefined
    ) {
      let receiver: object
      if (new.target === ListFormat) {
        receiver = create(prototype)
      } else {
        const requestedPrototype = new.target.prototype
        receiver = create(
          isObject(requestedPrototype) ? requestedPrototype : prototype
        )
      }
      // Missing options have no getters; Rust can negotiate and create together.
      if (optionsInput === undefined) {
        if (locales === undefined || typeof locales === 'string') {
          const cacheKey = locales === undefined ? '\x01' : locales
          const cached = defaultHandleCache[cacheKey]
          if (cached !== undefined) {
            slots.set(receiver, cached)
            return receiver
          }
          const requested = canonicalizeFast(locales)
          const handle = nativeCreateDefault(requested)
          if (typeof handle === 'number') decoded(handle)
          if (cacheKey.length <= 64) {
            if (defaultHandleCacheSize >= 64) {
              defaultHandleCache = create(null)
              defaultHandleCacheSize = 0
            }
            defaultHandleCache[cacheKey] = handle as object
            defaultHandleCacheSize++
          }
          slots.set(receiver, handle as object)
          return receiver
        }
        const requested = canonicalizeFast(locales)
        return initialize(receiver, nativeCreateDefault(requested))
      }
      const requested = canonicalizeFast(locales)
      const opts = constructorOptions(optionsInput)
      const matcher = option(opts, 'localeMatcher', matchers, 'best fit')
      const lookup = matcher === 'lookup'
      fastInitDepth++
      try {
        // Steps 7–14: get/validate type before reading style; Rust selects templates.
        // https://tc39.es/ecma402/#sec-Intl.ListFormat
        const type = option(opts, 'type', types, 'conjunction')
        const style = option(opts, 'style', styles, 'long')
        const typeCode =
          type === 'conjunction' ? 0 : type === 'disjunction' ? 1 : 2
        const styleCode = style === 'long' ? 0 : style === 'short' ? 1 : 2
        if (requested === undefined || typeof requested === 'string') {
          const cacheKey =
            (requested ?? '\x01') +
            '\x00' +
            (lookup ? '1' : '0') +
            '\x00' +
            typeCode +
            '\x00' +
            styleCode
          const cached = fullHandleCache[cacheKey]
          if (cached !== undefined) {
            slots.set(receiver, cached)
            return receiver
          }
          const handle = nativeCreateFull(
            requested,
            lookup,
            typeCode,
            styleCode
          )
          if (typeof handle === 'number') decoded(handle)
          if (cacheKey.length <= 128) {
            if (fullHandleCacheSize >= 64) {
              fullHandleCache = create(null)
              fullHandleCacheSize = 0
            }
            fullHandleCache[cacheKey] = handle as object
            fullHandleCacheSize++
          }
          slots.set(receiver, handle as object)
          return receiver
        }
        const handle = nativeCreateFull(requested, lookup, typeCode, styleCode)
        return initialize(receiver, handle)
      } finally {
        fastInitDepth--
        if (fastInitDepth === 0 && deferredLoads.length > 0) {
          flushDeferredLoads()
        }
      }
    }
    static supportedLocalesOf(
      locales: unknown,
      optionsInput: unknown = undefined
    ): string[] {
      // ECMA-402 §14.2.2 steps 2–3: canonicalize before reading options.
      // https://tc39.es/ecma402/#sec-Intl.ListFormat.supportedLocalesOf
      const requested = canonicalize(locales) as string[]
      const matcher = option(
        options(optionsInput),
        'localeMatcher',
        matchers,
        'best fit'
      )
      const len = requested.length
      if (len === 0) return []
      const flags = nativeSupported(requested, matcher === 'lookup')
      if (typeof flags === 'number') {
        if (flags < 0) decoded(-flags)
        if (flags === 0) return []
        if (flags === 1) return [requested[0]]
        if (flags === 2) return [requested[1]]
        if (flags === 3) return [requested[0], requested[1]]
        const result: string[] = []
        let outLen = 0
        for (let i = 0; i < len; i++) {
          if (flags & (1 << i)) {
            property(result, outLen++, requested[i], true)
          }
        }
        return result
      }
      const result: string[] = []
      let outLen = 0
      for (let i = 0; i < len; i++) {
        if (flags.charCodeAt(i) === 49) {
          property(result, outLen++, requested[i], true)
        }
      }
      return result
    }
    static __addLocaleData(...packs: unknown[]): void {
      for (let index = 0; index < packs.length; index++) {
        if (typeof packs[index] !== 'string')
          throw new BadReceiver('Expected list locale JSON string')
        if (fastInitDepth > 0) {
          deferredLoads.push(packs[index] as string)
          continue
        }
        const status = nativeLoad(packs[index] as string)
        if (status !== 0) decoded(status)
        invalidateCaches()
      }
    }
    static getDefaultLocale(): string {
      return decoded(nativeInfo()).default || ''
    }
  }
  // ECMA-402 §14.3.1: class syntax supplies the prototype's constructor.
  // https://tc39.es/ecma402/#sec-Intl.ListFormat.prototype.constructor
  //
  // ECMA-402 §14.3 Ordinary prototype inherits Object.prototype and has no instance slots.
  // https://tc39.es/ecma402/#sec-properties-of-intl-listformat-prototype-object
  const prototype = ListFormat.prototype
  setPrototypeOf(prototype, objectPrototype)
  const members = {
    format(this: unknown, list: unknown): string {
      // ECMA-402 §14.3.3 steps 2–4: check the receiver before iteration.
      // https://tc39.es/ecma402/#sec-Intl.ListFormat.prototype.format
      const handle = slot(this)
      return callList(list, handle, nativeFormatSmall, nativeFormat)
    },
    formatToParts(this: unknown, list: unknown): object[] {
      // ECMA-402 §14.3.4 delegates to §14.5.4 for fresh arrays and part objects.
      // https://tc39.es/ecma402/#sec-Intl.ListFormat.prototype.formatToParts
      // https://tc39.es/ecma402/#sec-formatlisttoparts
      const handle = slot(this)
      return callList(
        list,
        handle,
        nativePartsSmall,
        nativeParts,
        buildListParts
      )
    },
    resolvedOptions(this: unknown): object {
      // ECMA-402 §14.3.2 steps 2–5: require the slot and define own properties.
      // https://tc39.es/ecma402/#sec-Intl.ListFormat.prototype.resolvedoptions
      const handle = slot(this)
      let make = resolvedCache.get(handle)
      if (make === undefined) {
        make = nativeResolvedOptions(handle, buildListResolvedFactory)
        resolvedCache.set(handle, make)
      }
      return make()
    },
  }
  const names: (keyof typeof members)[] = [
    'format',
    'formatToParts',
    'resolvedOptions',
  ]
  for (let index = 0; index < names.length; index++)
    property(prototype, names[index], members[names[index]])
  // ECMA-402 §14.3.5 https://tc39.es/ecma402/#sec-Intl.ListFormat.prototype-toStringTag
  property(prototype, Symbol.toStringTag, 'Intl.ListFormat', false, false)
  property(ListFormat, 'polyfilled', true)
  // ECMA-402 §14.2.1 fixes the constructor's prototype property.
  // https://tc39.es/ecma402/#sec-Intl.ListFormat.prototype
  const descriptor = create(null)
  descriptor.writable = false
  define(ListFormat, 'prototype', descriptor)
  // ECMA-402 §8.2.5 exposes %Intl.ListFormat% on Intl.
  // https://tc39.es/ecma402/#sec-intl.listformat-intro
  property(intl, 'ListFormat', ListFormat)
})
