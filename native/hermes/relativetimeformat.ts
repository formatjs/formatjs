// eslint-disable-next-line no-unused-expressions -- Hermes evaluates this factory.
;(function (native: {
  nativeLoad: (pack: string) => number
  nativeInfo: () => string | number
  nativeCreateDefault: (
    locales: string[] | string | undefined
  ) => object | number
  nativeCreateFull: (
    locales: string[] | string | undefined,
    lookup: boolean,
    numberingSystem: string | undefined,
    style: number,
    numeric: number
  ) => object | number
  nativeResolve: (
    locales: string[],
    lookup: boolean,
    numberingSystem: string | undefined
  ) => object | number
  nativeCreate: (
    resolution: object,
    style: number,
    numeric: number
  ) => object | number
  nativeSupported: (requested: string[], lookup: boolean) => number | string
  nativeResolvedOptions: (
    handle: object,
    build: (
      locale: string,
      style: number,
      numeric: number,
      numberingSystem: string
    ) => () => object
  ) => () => object
  nativeFormat: (handle: object, value: number, unit: string) => string | number
  nativeParts: (
    handle: object,
    value: number,
    unit: string,
    build: (out: object[] | undefined, offset: number) => object[]
  ) => object[] | number
}) {
  'use strict'
  const {
    nativeLoad,
    nativeInfo,
    nativeCreateDefault,
    nativeCreateFull,
    nativeSupported,
    nativeResolvedOptions,
    nativeFormat,
    nativeParts,
  } = native
  const apply = Reflect.apply,
    create = Object.create,
    define = Object.defineProperty
  const object = Object,
    objectPrototype = Object.prototype,
    setPrototype = Object.setPrototypeOf
  const parse = JSON.parse,
    charCodeAt = String.prototype.charCodeAt
  const SetConstructor = Set,
    setAdd = Set.prototype.add
  const BadReceiver = TypeError,
    BadOption = RangeError
  // ECMA-402 §18.4: the native handle owns locale, options, and formatters.
  // https://tc39.es/ecma402/#sec-properties-of-intl-relativetimeformat-instances
  const slots = new WeakMap<object, object>()
  const wmGet = WeakMap.prototype.get
  const wmSet = WeakMap.prototype.set
  define(slots, 'get', {value: wmGet})
  define(slots, 'set', {value: wmSet})
  const resolvedCache = new WeakMap<object, () => object>()
  define(resolvedCache, 'get', {value: wmGet})
  define(resolvedCache, 'set', {value: wmSet})
  const matchers = ['lookup', 'best fit'] as const
  const styles = ['long', 'short', 'narrow'] as const
  const numerics = ['always', 'auto'] as const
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
  const root = globalThis as any
  const intl = root.Intl || (root.Intl = {})
  const canonicalize = intl.getCanonicalLocales
  if (typeof canonicalize !== 'function')
    throw new BadReceiver(
      'Install Intl.getCanonicalLocales before RelativeTimeFormat'
    )
  function decoded(value: string | number): any {
    if (typeof value === 'number')
      throw new BadOption(
        'Invalid Intl.RelativeTimeFormat value, unit or locale data'
      )
    return parse(value)
  }
  function property(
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
  function options(value: unknown): any {
    if (value === undefined) return create(null)
    if (value === null) throw new BadReceiver('options must not be null')
    return object(value)
  }
  function option(
    opts: any,
    key: string,
    choices: readonly string[] | undefined,
    fallback: string | undefined
  ): string | undefined {
    const value = opts[key]
    if (value === undefined) return fallback
    const text = `${value}`
    if (choices === undefined) return text
    for (let index = 0; index < choices.length; index++)
      if (text === choices[index]) return text
    throw new BadOption('Invalid Intl.RelativeTimeFormat option: ' + key)
  }
  function unicodeType(text: string): boolean {
    let length = 0
    for (let index = 0; index < text.length; index++) {
      const code = apply(charCodeAt, text, [index]) as number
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
    if (!handle)
      throw new BadReceiver('Incompatible Intl.RelativeTimeFormat receiver')
    return handle
  }
  function format(
    receiver: unknown,
    value: unknown,
    unit: unknown,
    method: string
  ): any {
    const handle = slot(receiver)
    // ECMA-402 §18.3.3–18.3.4 steps 2–4: slot check, ToNumber, then ToString.
    // https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype.format
    const numeric = +(value as any)
    const text = `${unit}`
    if (method === 'format') {
      const formatted = nativeFormat(handle, numeric, text)
      if (typeof formatted === 'number')
        throw new BadOption('Invalid Intl.RelativeTimeFormat value or unit')
      return formatted
    }
    const parts = nativeParts(handle, numeric, text, buildRelativeParts)
    if (typeof parts === 'number')
      throw new BadOption('Invalid Intl.RelativeTimeFormat value or unit')
    return parts
  }

  // ECMA-402 §18.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-intl-relativetimeformat-constructor
  //
  // ECMA-402 §18.1.1 steps 1–3: allocate before reading locales or options.
  // https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat
  class RelativeTimeFormat extends null {
    constructor(
      locales: unknown = undefined,
      optionsInput: unknown = undefined
    ) {
      let receiver: object
      if (new.target === RelativeTimeFormat) {
        receiver = create(prototype)
      } else {
        const requestedPrototype = new.target.prototype
        receiver = create(
          requestedPrototype !== null &&
            (typeof requestedPrototype === 'object' ||
              typeof requestedPrototype === 'function')
            ? requestedPrototype
            : prototype
        )
      }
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
          if (typeof handle === 'number')
            throw new BadOption(
              'Invalid Intl.RelativeTimeFormat value, unit or locale data'
            )
          if (cacheKey.length <= 64) {
            if (defaultHandleCacheSize >= 64) {
              defaultHandleCache = create(null)
              defaultHandleCacheSize = 0
            }
            defaultHandleCache[cacheKey] = handle
            defaultHandleCacheSize++
          }
          slots.set(receiver, handle)
          return receiver
        }
        const requested = canonicalizeFast(locales)
        const handle = nativeCreateDefault(requested)
        if (typeof handle === 'number')
          throw new BadOption(
            'Invalid Intl.RelativeTimeFormat value, unit or locale data'
          )
        slots.set(receiver, handle)
        return receiver
      }
      const requested = canonicalizeFast(locales)
      const opts = options(optionsInput)
      const localeMatcher = option(opts, 'localeMatcher', matchers, 'best fit')
      const numberingSystem = option(
        opts,
        'numberingSystem',
        undefined,
        undefined
      )
      if (numberingSystem !== undefined && !unicodeType(numberingSystem))
        throw new BadOption('Invalid numberingSystem')
      // ECMA-402 §18.1.1 step 8: defer __addLocaleData while reading style/numeric.
      fastInitDepth++
      let style: string | undefined
      let numeric: string | undefined
      let handle: object | number
      try {
        // ECMA-402 §18.1.1 steps 10–17: read style, then numeric, before setup.
        style = option(opts, 'style', styles, 'long')
        numeric = option(opts, 'numeric', numerics, 'always')
        const styleCode = style === 'long' ? 0 : style === 'short' ? 1 : 2
        const numericCode = numeric === 'always' ? 0 : 1
        const lookup = localeMatcher === 'lookup'
        if (requested === undefined || typeof requested === 'string') {
          const cacheKey =
            (requested ?? '\x01') +
            '\x00' +
            (lookup ? '1' : '0') +
            '\x00' +
            (numberingSystem ?? '') +
            '\x00' +
            styleCode +
            '\x00' +
            numericCode
          const cached = fullHandleCache[cacheKey]
          if (cached !== undefined) {
            slots.set(receiver, cached)
            return receiver
          }
          handle = nativeCreateFull(
            requested,
            lookup,
            numberingSystem,
            styleCode,
            numericCode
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
        handle = nativeCreateFull(
          requested,
          lookup,
          numberingSystem,
          styleCode,
          numericCode
        )
        if (typeof handle === 'number') decoded(handle)
        slots.set(receiver, handle as object)
        return receiver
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
      // ECMA-402 §18.2.2: canonicalize before filtering.
      // https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.supportedLocalesOf
      const requested = canonicalize(locales) as string[]
      const matcher = option(
        options(optionsInput),
        'localeMatcher',
        ['lookup', 'best fit'],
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
        const pack = packs[index]
        if (typeof pack !== 'string')
          throw new BadReceiver('Expected relative-time locale JSON string')
        if (fastInitDepth > 0) {
          deferredLoads.push(pack)
          continue
        }
        const status = nativeLoad(pack)
        if (status !== 0) decoded(status)
        invalidateCaches()
      }
    }
    static getDefaultLocale(): string {
      return decoded(nativeInfo()).default || ''
    }
  }
  // ECMA-402 §18.3.1: class syntax supplies the prototype's constructor.
  // https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype.constructor
  //
  // ECMA-402 §18.3 Ordinary prototype inherits Object.prototype and has no instance slots.
  // https://tc39.es/ecma402/#sec-properties-of-intl-relativetimeformat-prototype-object
  const prototype = RelativeTimeFormat.prototype
  setPrototype(prototype, objectPrototype)
  const partsDesc = create(null) as PropertyDescriptor
  partsDesc.writable = true
  partsDesc.enumerable = true
  partsDesc.configurable = true
  function makeRelativePart(
    t: string,
    v: string,
    u: string | undefined
  ): object {
    return u === undefined ? {type: t, value: v} : {type: t, value: v, unit: u}
  }
  function buildRelativeParts(
    out: object[] | undefined,
    offset: number
  ): object[] {
    const count = (arguments.length - 2) / 3
    if (out === undefined) {
      if (count === 0) return []
      if (count === 1)
        return [makeRelativePart(arguments[2], arguments[3], arguments[4])]
      if (count === 2) {
        return [
          makeRelativePart(arguments[2], arguments[3], arguments[4]),
          makeRelativePart(arguments[5], arguments[6], arguments[7]),
        ]
      }
      if (count === 3) {
        return [
          makeRelativePart(arguments[2], arguments[3], arguments[4]),
          makeRelativePart(arguments[5], arguments[6], arguments[7]),
          makeRelativePart(arguments[8], arguments[9], arguments[10]),
        ]
      }
      if (count === 4) {
        return [
          makeRelativePart(arguments[2], arguments[3], arguments[4]),
          makeRelativePart(arguments[5], arguments[6], arguments[7]),
          makeRelativePart(arguments[8], arguments[9], arguments[10]),
          makeRelativePart(arguments[11], arguments[12], arguments[13]),
        ]
      }
      out = []
    }
    for (let i = 0; i < count; i++) {
      const j = 2 + i * 3
      partsDesc.value = makeRelativePart(
        arguments[j],
        arguments[j + 1],
        arguments[j + 2]
      )
      define(out, offset + i, partsDesc)
    }
    return out
  }
  const resolvedStyles = ['long', 'short', 'narrow'] as const
  const resolvedNumerics = ['always', 'auto'] as const
  function buildRelativeResolvedFactory(
    locale: string,
    style: number,
    numeric: number,
    numberingSystem: string
  ): () => object {
    const resolvedStyle = resolvedStyles[style]
    const resolvedNumeric = resolvedNumerics[numeric]
    return () => ({
      locale,
      style: resolvedStyle,
      numeric: resolvedNumeric,
      numberingSystem,
    })
  }
  const methods = {
    format(this: unknown, value: unknown, unit: unknown): string {
      return format(this, value, unit, 'format')
    },
    // ECMA-402 §18.3.4 uses the same receiver check and coercion as format.
    // https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype.formatToParts
    formatToParts(this: unknown, value: unknown, unit: unknown): object[] {
      return format(this, value, unit, 'formatToParts')
    },
    resolvedOptions(this: unknown): object {
      // ECMA-402 §18.3.2: check the receiver and return a fresh options object.
      // https://tc39.es/ecma402/#sec-intl.relativetimeformat.prototype.resolvedoptions
      const handle = slot(this)
      let make = resolvedCache.get(handle)
      if (make === undefined) {
        make = nativeResolvedOptions(handle, buildRelativeResolvedFactory)
        resolvedCache.set(handle, make)
      }
      return make()
    },
    getAvailableLocales(): Set<string> {
      const values = decoded(nativeInfo()).available,
        result = new SetConstructor<string>()
      for (let index = 0; index < values.length; index++)
        apply(setAdd, result, [values[index]])
      return result
    },
  }
  const names = ['format', 'formatToParts', 'resolvedOptions'] as const
  for (let index = 0; index < names.length; index++)
    property(prototype, names[index], methods[names[index]])
  // ECMA-402 §18.3.5 https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype-toStringTag
  property(
    prototype,
    Symbol.toStringTag,
    'Intl.RelativeTimeFormat',
    false,
    false
  )
  property(RelativeTimeFormat, 'polyfilled', true)
  const available = create(null)
  available.get = methods.getAvailableLocales
  available.configurable = true
  define(RelativeTimeFormat, 'availableLocales', available)
  // ECMA-402 §18.2.1 fixes the constructor's prototype property.
  // https://tc39.es/ecma402/#sec-Intl.RelativeTimeFormat.prototype
  const descriptor = create(null)
  descriptor.writable = false
  define(RelativeTimeFormat, 'prototype', descriptor)
  // ECMA-402 §8.2.9 exposes %Intl.RelativeTimeFormat% on Intl.
  // https://tc39.es/ecma402/#sec-intl.relativetimeformat-intro
  property(intl, 'RelativeTimeFormat', RelativeTimeFormat)
})
