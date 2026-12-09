// eslint-disable-next-line no-unused-expressions -- Hermes evaluates this factory.
;(function (native: {
  nativeLoad: (pack: string) => number
  nativeInfo: () => string | number
  nativeSupported: (requested: string[], lookup: boolean) => number | string
  nativeCapture: (requested: string[], lookup: boolean) => object | number
  nativeCreate: (
    snapshot: object,
    style: number,
    type: number,
    fallback: number,
    languageDisplay: number
  ) => object | number
  nativeCreateFull: (
    requested: string[] | string | undefined,
    lookup: boolean,
    style: number,
    type: number,
    fallback: number,
    languageDisplay: number
  ) => object | number
  nativeOf: (handle: object, code: string) => string | undefined | number
  nativeResolvedOptions: (
    handle: object,
    build: (
      locale: string,
      style: number,
      kind: number,
      fallback: number,
      langDisplay: number
    ) => () => object
  ) => () => object
}) {
  'use strict'
  const {
    nativeLoad,
    nativeInfo,
    nativeSupported,
    nativeCreateFull,
    nativeOf,
    nativeResolvedOptions,
  } = native
  const apply = Reflect.apply
  const create = Object.create
  const define = Object.defineProperty
  const setPrototypeOf = Object.setPrototypeOf
  const object = Object
  const objectPrototype = Object.prototype
  const parse = JSON.parse
  const BadReceiver = TypeError
  const BadOption = RangeError
  // ECMA-402 §12.4: the native handle owns the instance's locale and options.
  // https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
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
  let fullHandleCache: Record<string, object> = create(null)
  let fullHandleCacheSize = 0
  let fastInitDepth = 0
  const deferredLoads: string[] = []
  function invalidateCaches(): void {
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
      'Install Intl.getCanonicalLocales before DisplayNames'
    )

  function decoded(value: string | number): any {
    if (typeof value === 'number') {
      if (value === 4) throw new BadReceiver('Intl.DisplayNames requires type')
      throw new BadOption(
        'Invalid Intl.DisplayNames code, options or locale data'
      )
    }
    return parse(value)
  }
  function options(value: unknown, required = false): any {
    // ECMA-402 §9.2.8 steps 2–3 require constructor options to be an object.
    // https://tc39.es/ecma402/#sec-resolveoptions
    if (required) {
      if (!isObject(value))
        throw new BadReceiver('Intl.DisplayNames requires an options object')
      return value
    }
    // §9.2.9 step 1 coerces options for supportedLocalesOf.
    // https://tc39.es/ecma402/#sec-filterlocales
    if (value === undefined) {
      return create(null)
    }
    if (value === null) throw new BadReceiver('options must not be null')
    return object(value)
  }
  function optionIndex(
    options: any,
    name: string,
    choices: string[],
    fallback: number
  ): number {
    const value = options[name]
    if (value === undefined) return fallback
    const text = `${value}`
    for (let index = 0; index < choices.length; index++)
      if (text === choices[index]) return index
    throw new BadOption('Invalid Intl.DisplayNames option: ' + name)
  }
  const styleChoices = ['long', 'short', 'narrow']
  const typeChoices = [
    'language',
    'region',
    'script',
    'currency',
    'calendar',
    'dateTimeField',
  ]
  const fallbackChoices = ['code', 'none']
  const languageDisplayChoices = ['dialect', 'standard']
  const matcherChoices = ['lookup', 'best fit']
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
      const result = apply(canonicalize, intl, [locales]) as string[]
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
    return apply(canonicalize, intl, [locales]) as string[]
  }
  function slot(receiver: unknown): object {
    const handle = slots.get(receiver as object)
    if (!handle)
      throw new BadReceiver('Incompatible Intl.DisplayNames receiver')
    return handle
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
  // ECMA-402 §12.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-constructor
  //
  // ECMA-402 §12.1.1 steps 1–6: allocate once before ResolveOptions. A derived constructor
  // avoids Hermes allocating from newTarget.prototype before our explicit Get.
  // https://tc39.es/ecma402/#sec-Intl.DisplayNames
  class DisplayNames extends null {
    constructor(locales: unknown, optionsInput: unknown) {
      let receiver: object
      if (new.target === DisplayNames) {
        receiver = create(prototype)
      } else {
        const requestedPrototype = new.target.prototype
        receiver = create(
          isObject(requestedPrototype) ? requestedPrototype : prototype
        )
      }
      const requested = canonicalizeFast(locales)
      // ResolveOptions requires options for DisplayNames, after locale-list
      // canonicalization and before reading localeMatcher.
      // https://tc39.es/ecma402/#sec-resolveoptions
      const opts = options(optionsInput, true)
      const matcher = optionIndex(opts, 'localeMatcher', matcherChoices, 1)
      const lookup = matcher === 0
      fastInitDepth++
      try {
        // Steps 6–16: validate style, required type, fallback, then
        // languageDisplay even for non-language types. Rust selects the fields.
        const style = optionIndex(opts, 'style', styleChoices, 0)
        const type = optionIndex(opts, 'type', typeChoices, -1)
        if (type === -1)
          throw new BadReceiver('Intl.DisplayNames requires type')
        const fallback = optionIndex(opts, 'fallback', fallbackChoices, 0)
        const languageDisplay = optionIndex(
          opts,
          'languageDisplay',
          languageDisplayChoices,
          0
        )
        if (requested === undefined || typeof requested === 'string') {
          const cacheKey =
            (requested ?? '\x01') +
            '\x00' +
            (lookup ? '1' : '0') +
            '\x00' +
            style +
            '\x00' +
            type +
            '\x00' +
            fallback +
            '\x00' +
            languageDisplay
          const cached = fullHandleCache[cacheKey]
          if (cached !== undefined) {
            slots.set(receiver, cached)
            return receiver
          }
          const handle = nativeCreateFull(
            requested,
            lookup,
            style,
            type,
            fallback,
            languageDisplay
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
        const handle = nativeCreateFull(
          requested,
          lookup,
          style,
          type,
          fallback,
          languageDisplay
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
      // ECMA-402 §12.2.2: canonicalize before FilterLocales reads options.
      // https://tc39.es/ecma402/#sec-Intl.DisplayNames.supportedLocalesOf
      const requested = apply(canonicalize, intl, [locales]) as string[]
      const matcher = optionIndex(
        options(optionsInput),
        'localeMatcher',
        matcherChoices,
        1
      )
      const len = requested.length
      if (len === 0) return []
      const flags = nativeSupported(requested, matcher === 0)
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
          throw new BadReceiver('Expected display-name locale JSON string')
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
  // ECMA-402 §12.3.1: the class supplies the prototype's constructor property.
  // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.constructor
  //
  // ECMA-402 §12.3 Ordinary prototype inherits Object.prototype and has no instance slots.
  // https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-prototype-object
  const prototype = DisplayNames.prototype
  setPrototypeOf(prototype, objectPrototype)
  const resolvedStyles = ['long', 'short', 'narrow'] as const
  const resolvedTypes = [
    'language',
    'region',
    'script',
    'currency',
    'calendar',
    'dateTimeField',
  ] as const
  const resolvedFallbacks = ['code', 'none'] as const
  const resolvedLangDisplays = ['dialect', 'standard'] as const
  function buildDisplayResolvedFactory(
    locale: string,
    style: number,
    kind: number,
    fallback: number,
    langDisplay: number
  ): () => object {
    const resolvedStyle = resolvedStyles[style]
    const resolvedFallback = resolvedFallbacks[fallback]
    if (kind === 0) {
      const resolvedLangDisplay = resolvedLangDisplays[langDisplay]
      return () => ({
        locale,
        style: resolvedStyle,
        type: 'language',
        fallback: resolvedFallback,
        languageDisplay: resolvedLangDisplay,
      })
    }
    const resolvedType = resolvedTypes[kind]
    return () => ({
      locale,
      style: resolvedStyle,
      type: resolvedType,
      fallback: resolvedFallback,
    })
  }
  const members = {
    of(this: unknown, code: unknown): string | undefined {
      // ECMA-402 §12.3.3 steps 1–4: check the slot before ToString. Template substitution uses string hint
      // and rejects Symbol. Rust validates/canonicalizes the resulting code.
      // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.of
      const handle = slot(this)
      const text = `${code}`
      const value = nativeOf(handle, text)
      if (typeof value === 'number') return decoded(value)
      return value
    },
    resolvedOptions(this: unknown): object {
      // ECMA-402 §12.3.2 steps 2–5: fresh result, own properties in table order.
      // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.resolvedOptions
      const handle = slot(this)
      let make = resolvedCache.get(handle)
      if (make === undefined) {
        make = nativeResolvedOptions(handle, buildDisplayResolvedFactory)
        resolvedCache.set(handle, make)
      }
      return make()
    },
  }
  const names: (keyof typeof members)[] = ['of', 'resolvedOptions']
  for (let index = 0; index < names.length; index++)
    property(prototype, names[index], members[names[index]])
  // ECMA-402 §12.3.4 https://tc39.es/ecma402/#sec-intl.displaynames.prototype-%symbol.tostringtag%
  property(prototype, Symbol.toStringTag, 'Intl.DisplayNames', false, false)
  property(DisplayNames, 'polyfilled', true)
  // ECMA-402 §12.2.1 fixes the constructor's prototype property.
  // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype
  const descriptor = create(null)
  descriptor.writable = false
  define(DisplayNames, 'prototype', descriptor)
  // ECMA-402 §8.2.3 exposes %Intl.DisplayNames% on Intl.
  // https://tc39.es/ecma402/#sec-intl.displaynames-intro
  property(intl, 'DisplayNames', DisplayNames)
})
