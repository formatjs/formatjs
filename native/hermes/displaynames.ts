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
  const {
    wm,
    isObj,
    prop,
    opts: toOpts,
    optIdx,
    optIdxVal,
    canon,
    supFlags,
    matchers,
    styles,
  } = __intl
  const apply = Reflect.apply
  const create = Object.create
  const define = Object.defineProperty
  const setPrototypeOf = Object.setPrototypeOf
  const objectPrototype = Object.prototype
  const parse = JSON.parse
  const BadReceiver = TypeError
  const BadOption = RangeError
  const errOpt = 'Invalid Intl.DisplayNames option: '
  // ECMA-402 §12.4: the native handle owns the instance's locale and options.
  // https://tc39.es/ecma402/#sec-properties-of-intl-displaynames-instances
  const slots = wm<object>()
  const resolvedCache = wm<() => object>()
  let handleCache: Record<string, object[]> = create(null)
  let handleCacheLocs = 0
  let fastInitDepth = 0
  const deferredLoads: string[] = []
  function invalidateCaches(): void {
    handleCache = create(null)
    handleCacheLocs = 0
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
  const typeChoices = [
    'language',
    'region',
    'script',
    'currency',
    'calendar',
    'dateTimeField',
  ] as const
  const fallbackChoices = ['code', 'none'] as const
  const languageDisplayChoices = ['dialect', 'standard'] as const
  function slot(receiver: unknown): object {
    const handle = slots.get(receiver as object)
    if (!handle)
      throw new BadReceiver('Incompatible Intl.DisplayNames receiver')
    return handle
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
          isObj(requestedPrototype) ? requestedPrototype : prototype
        )
      }
      const requested = canon(locales, canonicalize, intl)
      // ResolveOptions requires options for DisplayNames, after locale-list
      // canonicalization and before reading localeMatcher.
      // https://tc39.es/ecma402/#sec-resolveoptions
      if (
        optionsInput === null ||
        (typeof optionsInput !== 'object' && typeof optionsInput !== 'function')
      )
        throw new BadReceiver('Intl.DisplayNames requires an options object')
      const opts = optionsInput as any
      const rawMatcher = opts.localeMatcher
      const lookup =
        rawMatcher === undefined
          ? false
          : rawMatcher === 'best fit'
            ? false
            : rawMatcher === 'lookup'
              ? true
              : optIdxVal(rawMatcher, 'localeMatcher', matchers, errOpt) === 0
      fastInitDepth++
      try {
        // Steps 6–16: validate style, required type, fallback, then
        // languageDisplay even for non-language types. Rust selects the fields.
        const rawStyle = opts.style
        const style =
          rawStyle === undefined
            ? 0
            : rawStyle === 'long'
              ? 0
              : rawStyle === 'short'
                ? 1
                : rawStyle === 'narrow'
                  ? 2
                  : optIdxVal(rawStyle, 'style', styles, errOpt)
        const rawType = opts.type
        if (rawType === undefined)
          throw new BadReceiver('Intl.DisplayNames requires type')
        const type =
          rawType === 'region'
            ? 1
            : rawType === 'language'
              ? 0
              : rawType === 'currency'
                ? 3
                : rawType === 'script'
                  ? 2
                  : rawType === 'calendar'
                    ? 4
                    : rawType === 'dateTimeField'
                      ? 5
                      : optIdxVal(rawType, 'type', typeChoices, errOpt)
        const rawFallback = opts.fallback
        const fallback =
          rawFallback === undefined
            ? 0
            : rawFallback === 'code'
              ? 0
              : rawFallback === 'none'
                ? 1
                : optIdxVal(rawFallback, 'fallback', fallbackChoices, errOpt)
        const rawLD = opts.languageDisplay
        const languageDisplay =
          rawLD === undefined
            ? 0
            : rawLD === 'dialect'
              ? 0
              : rawLD === 'standard'
                ? 1
                : optIdxVal(
                    rawLD,
                    'languageDisplay',
                    languageDisplayChoices,
                    errOpt
                  )
        if (requested === undefined || typeof requested === 'string') {
          const locKey = requested === undefined ? '\x01' : requested
          const flags =
            (lookup ? 1 : 0) |
            (style << 1) |
            (type << 3) |
            (fallback << 6) |
            (languageDisplay << 7)
          let byFlags = handleCache[locKey]
          if (byFlags !== undefined) {
            const cached = byFlags[flags]
            if (cached !== undefined) {
              slots.set(receiver, cached)
              return receiver
            }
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
          if (locKey.length <= 64) {
            if (byFlags === undefined) {
              if (handleCacheLocs >= 32) {
                handleCache = create(null)
                handleCacheLocs = 0
              }
              byFlags = []
              handleCache[locKey] = byFlags
              handleCacheLocs++
            }
            byFlags[flags] = handle as object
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
      const matcher = optIdx(
        toOpts(optionsInput),
        'localeMatcher',
        matchers,
        1,
        errOpt
      )
      if (requested.length === 0) return []
      return supFlags(
        requested,
        nativeSupported(requested, matcher === 0),
        decoded
      )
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
  function buildDisplayResolvedFactory(
    locale: string,
    style: number,
    kind: number,
    fallback: number,
    langDisplay: number
  ): () => object {
    const resolvedStyle = styles[style]
    const resolvedFallback = fallbackChoices[fallback]
    if (kind === 0) {
      const resolvedLangDisplay = languageDisplayChoices[langDisplay]
      return () => ({
        locale,
        style: resolvedStyle,
        type: 'language',
        fallback: resolvedFallback,
        languageDisplay: resolvedLangDisplay,
      })
    }
    const resolvedType = typeChoices[kind]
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
    prop(prototype, names[index], members[names[index]])
  // ECMA-402 §12.3.4 https://tc39.es/ecma402/#sec-intl.displaynames.prototype-%symbol.tostringtag%
  prop(prototype, Symbol.toStringTag, 'Intl.DisplayNames', false, false)
  prop(DisplayNames, 'polyfilled', true)
  // ECMA-402 §12.2.1 fixes the constructor's prototype property.
  // https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype
  const descriptor = create(null)
  descriptor.writable = false
  define(DisplayNames, 'prototype', descriptor)
  // ECMA-402 §8.2.3 exposes %Intl.DisplayNames% on Intl.
  // https://tc39.es/ecma402/#sec-intl.displaynames-intro
  prop(intl, 'DisplayNames', DisplayNames)
})
