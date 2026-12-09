// eslint-disable-next-line no-unused-expressions -- Hermes evaluates this factory.
;(function (native: {
  nativeCreateTyped: (
    locales: string[] | string | undefined,
    usage: number,
    localeMatcher: number,
    collation: string | undefined,
    numeric: number,
    caseFirst: number,
    sensitivity: number,
    ignorePunctuation: number
  ) => object | number
  nativeResolvedTyped: (
    handle: object,
    make: (
      locale: string,
      usage: string,
      sensitivity: string,
      ignorePunctuation: boolean,
      collation: string,
      numeric: boolean,
      caseFirst: string
    ) => () => object
  ) => () => object
  nativeSupportedTyped: (
    locales: string[] | string | undefined,
    lookup: number
  ) => string[] | number
  nativeCompare: (handle: object, left: string, right: string) => number
}) {
  'use strict'
  const {
    nativeCreateTyped,
    nativeResolvedTyped,
    nativeSupportedTyped,
    nativeCompare,
  } = native
  const apply = Reflect.apply
  const create = Object.create
  const define = Object.defineProperty
  const getOwnPropertyDescriptor = Object.getOwnPropertyDescriptor
  const getPrototypeOf = Object.getPrototypeOf
  const object = Object
  const objectPrototype = Object.prototype
  const charCodeAt = Function.prototype.call.bind(String.prototype.charCodeAt)
  const BadReceiver = TypeError
  const BadOption = RangeError
  const getSlot = WeakMap.prototype.get
  const setSlot = WeakMap.prototype.set
  // ECMA-402 §10.4: native collation state and the cached [[BoundCompare]].
  // https://tc39.es/ecma402/#sec-properties-of-intl-collator-instances
  interface State {
    handle: object
    bound: ((x: unknown, y: unknown) => number) | undefined
    resolved: (() => object) | undefined
  }
  const slots = new WeakMap<object, State>()
  const slotGetDesc = create(null)
  slotGetDesc.value = getSlot
  slotGetDesc.writable = false
  slotGetDesc.enumerable = false
  slotGetDesc.configurable = false
  define(slots, 'get', slotGetDesc)
  const slotSetDesc = create(null)
  slotSetDesc.value = setSlot
  slotSetDesc.writable = false
  slotSetDesc.enumerable = false
  slotSetDesc.configurable = false
  define(slots, 'set', slotSetDesc)
  const resolvedCache = new WeakMap<object, () => object>()
  define(resolvedCache, 'get', slotGetDesc)
  define(resolvedCache, 'set', slotSetDesc)
  const CANONICAL_CACHE_LIMIT = 128
  let canonicalCache: Record<string, string> = create(null)
  let canonicalCacheSize = 0
  const HANDLE_CACHE_LIMIT = 64
  let defaultHandleCache: Record<string, object> = create(null)
  let defaultHandleCacheSize = 0
  let fullHandleCache: Record<string, object> = create(null)
  let fullHandleCacheSize = 0
  const root = globalThis as any
  const intl = root.Intl || (root.Intl = {})
  const canonicalize = intl.getCanonicalLocales
  if (typeof canonicalize !== 'function')
    throw new BadReceiver('Install Intl.getCanonicalLocales before Collator')
  function makeResolvedFactory(
    locale: string,
    usage: string,
    sensitivity: string,
    ignorePunctuation: boolean,
    collation: string,
    numeric: boolean,
    caseFirst: string
  ): () => object {
    return () => ({
      locale,
      usage,
      sensitivity,
      ignorePunctuation,
      collation,
      numeric,
      caseFirst,
    })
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
    descriptor.enumerable = enumerable
    descriptor.writable = writable
    descriptor.configurable = true
    define(target, key, descriptor)
  }
  function state(receiver: unknown): State {
    const value = slots.get(receiver as object)
    if (!value) throw new BadReceiver('Incompatible Intl.Collator receiver')
    return value
  }
  function canonicalizeFast(locales: unknown): string | string[] | undefined {
    if (locales === undefined) return undefined
    if (typeof locales === 'string') {
      const cached = canonicalCache[locales]
      if (cached !== undefined) return cached
      const list = apply(canonicalize, intl, [locales]) as string[]
      if (list.length === 1) {
        const tag = list[0]
        if (canonicalCacheSize >= CANONICAL_CACHE_LIMIT) {
          canonicalCache = create(null)
          canonicalCacheSize = 0
        }
        canonicalCache[locales] = tag
        canonicalCacheSize++
        return tag
      }
      return list
    }
    const list = apply(canonicalize, intl, [locales]) as string[]
    return list.length === 1 ? list[0] : list
  }
  function defaultHandleSet(key: string, handle: object): void {
    if (defaultHandleCacheSize >= HANDLE_CACHE_LIMIT) {
      defaultHandleCache = create(null)
      defaultHandleCacheSize = 0
    }
    defaultHandleCache[key] = handle
    defaultHandleCacheSize++
  }
  function fullHandleSet(key: string, handle: object): void {
    if (fullHandleCacheSize >= HANDLE_CACHE_LIMIT) {
      fullHandleCache = create(null)
      fullHandleCacheSize = 0
    }
    fullHandleCache[key] = handle
    fullHandleCacheSize++
  }
  function options(value: unknown): any {
    if (value === undefined) return create(null)
    if (value === null) throw new BadReceiver('options must not be null')
    return object(value)
  }
  function option(
    opts: any,
    key: string,
    choices: string[] | undefined,
    fallback: string | undefined
  ): string | undefined {
    const value = opts[key]
    if (value === undefined) return fallback
    const text = `${value}`
    if (choices === undefined) return text
    for (let index = 0; index < choices.length; index++)
      if (text === choices[index]) return text
    throw new BadOption('Invalid Intl.Collator option: ' + key)
  }
  function booleanCode(opts: any, key: string): number {
    const value = opts[key]
    if (value === undefined) return 0
    return value ? 2 : 1
  }
  function unicodeType(text: string): boolean {
    // ResolveOptions rejects malformed co immediately, before kn/kf getters.
    // ASCII type subtags contain 3–8 letters/digits, separated by hyphens.
    // https://tc39.es/ecma402/#sec-resolveoptions
    let length = 0
    for (let index = 0; index < text.length; index++) {
      const code = charCodeAt(text, index) as number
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
  function initialize(
    receiver: object,
    locales: unknown,
    optionsInput: unknown
  ): object {
    const localeArg = canonicalizeFast(locales)
    if (optionsInput === undefined) {
      let handle: object
      if (localeArg === undefined || typeof localeArg === 'string') {
        const key = localeArg === undefined ? '\x01' : localeArg
        const cached = defaultHandleCache[key]
        if (cached !== undefined) {
          handle = cached
        } else {
          const result = nativeCreateTyped(
            localeArg,
            0,
            0,
            undefined,
            0,
            0,
            0,
            0
          )
          if (typeof result === 'number')
            throw new BadOption('Invalid Intl.Collator locale or options')
          handle = result
          defaultHandleSet(key, handle)
        }
      } else {
        const result = nativeCreateTyped(localeArg, 0, 0, undefined, 0, 0, 0, 0)
        if (typeof result === 'number')
          throw new BadOption('Invalid Intl.Collator locale or options')
        handle = result
      }
      slots.set(receiver, {handle, bound: undefined, resolved: undefined})
      return receiver
    }
    const opts = options(optionsInput)
    const usage = option(opts, 'usage', ['sort', 'search'], 'sort')
    const localeMatcher = option(
      opts,
      'localeMatcher',
      ['lookup', 'best fit'],
      'best fit'
    )
    // ResolveOptions descriptor order: co, kn, kf. Boolean conversion never
    // invokes user coercion hooks; string conversion uses hint string.
    // https://tc39.es/ecma402/#sec-intl-collator-internal-slots
    const collation = option(opts, 'collation', undefined, undefined)
    if (collation !== undefined && !unicodeType(collation))
      throw new BadOption('Invalid Intl.Collator collation')
    const numeric = booleanCode(opts, 'numeric')
    const caseFirst = option(
      opts,
      'caseFirst',
      ['upper', 'lower', 'false'],
      undefined
    )
    const sensitivity = option(
      opts,
      'sensitivity',
      ['base', 'accent', 'case', 'variant'],
      undefined
    )
    const ignorePunctuation = booleanCode(opts, 'ignorePunctuation')
    const usageCode = usage === 'search' ? 1 : 0
    const matcherCode = localeMatcher === 'lookup' ? 1 : 0
    const caseFirstCode =
      caseFirst === undefined
        ? 0
        : caseFirst === 'upper'
          ? 1
          : caseFirst === 'lower'
            ? 2
            : 3
    const sensitivityCode =
      sensitivity === undefined
        ? 0
        : sensitivity === 'base'
          ? 1
          : sensitivity === 'accent'
            ? 2
            : sensitivity === 'case'
              ? 3
              : 4
    let handle: object
    if (localeArg === undefined || typeof localeArg === 'string') {
      const key =
        (localeArg === undefined ? '\x01' : localeArg) +
        '\x00' +
        usageCode +
        matcherCode +
        numeric +
        caseFirstCode +
        sensitivityCode +
        ignorePunctuation +
        (collation !== undefined ? '\x00' + collation : '')
      const cached = fullHandleCache[key]
      if (cached !== undefined) {
        handle = cached
      } else {
        const result = nativeCreateTyped(
          localeArg,
          usageCode,
          matcherCode,
          collation,
          numeric,
          caseFirstCode,
          sensitivityCode,
          ignorePunctuation
        )
        if (typeof result === 'number')
          throw new BadOption('Invalid Intl.Collator locale or options')
        handle = result
        fullHandleSet(key, handle)
      }
    } else {
      const result = nativeCreateTyped(
        localeArg,
        usageCode,
        matcherCode,
        collation,
        numeric,
        caseFirstCode,
        sensitivityCode,
        ignorePunctuation
      )
      if (typeof result === 'number')
        throw new BadOption('Invalid Intl.Collator locale or options')
      handle = result
    }
    slots.set(receiver, {handle, bound: undefined, resolved: undefined})
    return receiver
  }
  // ECMA-402 §10.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-the-intl-collator-constructor
  function Collator(
    this: any,
    locales: unknown = undefined,
    optionsInput: unknown = undefined
  ): object {
    if (new.target !== undefined) {
      if (new.target !== Collator && getPrototypeOf(this) === objectPrototype) {
        const desc = getOwnPropertyDescriptor(new.target, 'prototype')
        if (!desc || !('value' in desc) || desc.value !== objectPrototype) {
          return initialize(create(prototype), locales, optionsInput)
        }
      }
      return initialize(this, locales, optionsInput)
    }
    return initialize(create(prototype), locales, optionsInput)
  }
  // ECMA-402 §10.3 Ordinary prototype inherits Object.prototype and has no instance slots.
  // https://tc39.es/ecma402/#sec-properties-of-the-intl-collator-prototype-object
  const prototype = Collator.prototype
  // ECMA-402 §10.3.1 exposes the installed constructor on the prototype.
  // https://tc39.es/ecma402/#sec-intl.collator.prototype.constructor
  property(prototype, 'constructor', Collator)
  property(Collator, 'name', 'Collator', false, false)
  const methods = {
    supportedLocalesOf(
      locales: unknown,
      optionsInput: unknown = undefined
    ): string[] {
      // Canonicalization precedes FilterLocales option accesses.
      // https://tc39.es/ecma402/#sec-intl.collator.supportedlocalesof
      const requested = apply(canonicalize, intl, [locales]) as string[]
      const matcher =
        optionsInput === undefined
          ? 'best fit'
          : option(
              options(optionsInput),
              'localeMatcher',
              ['lookup', 'best fit'],
              'best fit'
            )
      const result = nativeSupportedTyped(
        requested,
        matcher === 'lookup' ? 1 : 0
      )
      if (typeof result === 'number')
        throw new BadOption('Invalid Intl.Collator locale or options')
      return result
    },
    resolvedOptions(this: unknown): object {
      // Fresh ordinary object, table order, own data properties.
      // https://tc39.es/ecma402/#sec-intl.collator.prototype.resolvedoptions
      const value = state(this)
      let factory = value.resolved
      if (factory === undefined) {
        const handle = value.handle
        factory = resolvedCache.get(handle)
        if (factory === undefined) {
          factory = nativeResolvedTyped(handle, makeResolvedFactory)
          resolvedCache.set(handle, factory)
        }
        value.resolved = factory
      }
      return factory()
    },
    getCompare(this: unknown): (x: unknown, y: unknown) => number {
      // Brand first. Cache a non-constructor function tied to this instance;
      // its caller-supplied receiver is ignored.
      // https://tc39.es/ecma402/#sec-intl.collator.prototype.compare
      const value = state(this)
      if (value.bound === undefined) {
        const handle = value.handle
        const compare = (x: unknown, y: unknown): number => {
          // ToString(x) precedes ToString(y); Symbols throw. Units preserve
          // lone surrogates through the borrowed UTF-16 boundary.
          // https://tc39.es/ecma402/#sec-collator-compare-functions
          const left = `${x}`
          const right = `${y}`
          return nativeCompare(handle, left, right)
        }
        property(compare, 'name', '', false, false)
        value.bound = compare
      }
      return value.bound
    },
  }
  property(methods.getCompare, 'name', 'get compare', false, false)
  const descriptor = create(null)
  descriptor.get = methods.getCompare
  descriptor.enumerable = false
  descriptor.configurable = true
  define(prototype, 'compare', descriptor)
  property(prototype, 'resolvedOptions', methods.resolvedOptions)
  // ECMA-402 §10.3.4 https://tc39.es/ecma402/#sec-intl.collator.prototype-%symbol.tostringtag%
  property(prototype, Symbol.toStringTag, 'Intl.Collator', false, false)
  property(Collator, 'supportedLocalesOf', methods.supportedLocalesOf)
  property(Collator, 'polyfilled', true)
  // ECMA-402 §10.2.1 fixes the constructor's prototype property.
  // https://tc39.es/ecma402/#sec-intl.collator.prototype
  const prototypeDescriptor = create(null)
  prototypeDescriptor.writable = false
  define(Collator, 'prototype', prototypeDescriptor)
  // ECMA-402 §8.2.1 exposes %Intl.Collator% on Intl.
  // https://tc39.es/ecma402/#sec-intl.collator-intro
  property(intl, 'Collator', Collator)
})
