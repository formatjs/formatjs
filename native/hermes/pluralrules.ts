// eslint-disable-next-line no-unused-expressions -- Hermes evaluates this factory.
;(function (native: {
  nativeLoad: (pack: string) => number
  nativeInfo: () => string | number
  nativeSupported: (requested: string[], lookup: boolean) => number | string
  nativeNegotiate: (
    requested: string[] | string | undefined,
    lookup: boolean
  ) => string | number
  nativeCreateTyped: (
    locale: string,
    kind?: number,
    notation?: number,
    compactDisplay?: number,
    roundingMode?: number,
    roundingPriority?: number,
    trailingZeroDisplay?: number,
    minimumIntegerDigits?: number,
    digitFlags?: number,
    minimumFractionDigits?: number,
    maximumFractionDigits?: number,
    minimumSignificantDigits?: number,
    maximumSignificantDigits?: number,
    roundingIncrement?: number
  ) => object | number
  nativeResolvedOptions: (
    handle: object,
    build: (locale: string, p0: number, p1: number, ri: number) => () => object
  ) => () => object
  nativeSelectNumber: (handle: object, value: number) => number
  nativeSelect: (
    handle: object,
    value: string,
    bigint: boolean,
    string: boolean
  ) => number
  nativeSelectRangeNumbers: (
    handle: object,
    start: number,
    end: number
  ) => number
  nativeSelectRange: (
    handle: object,
    start: string,
    end: string,
    startBigint: boolean,
    endBigint: boolean,
    startString: boolean,
    endString: boolean
  ) => number
}) {
  'use strict'
  const {
    nativeLoad,
    nativeInfo,
    nativeSupported,
    nativeNegotiate,
    nativeCreateTyped,
    nativeResolvedOptions,
    nativeSelectNumber,
    nativeSelect,
    nativeSelectRangeNumbers,
    nativeSelectRange,
  } = native
  const apply = Reflect.apply
  const create = Object.create
  const define = Object.defineProperty
  const object = Object
  const objectPrototype = Object.prototype
  const floor = Math.floor
  const parse = JSON.parse
  const BadReceiver = TypeError
  const BadOption = RangeError
  const primitiveKey = Symbol.toPrimitive
  // ECMA-402 §17.4 Instance slots live in the native handle.
  // https://tc39.es/ecma402/#sec-properties-of-intl-pluralrules-instances
  const slots = new WeakMap<object, object>()
  const wmGet = WeakMap.prototype.get
  const wmSet = WeakMap.prototype.set
  define(slots, 'get', {value: wmGet})
  define(slots, 'set', {value: wmSet})
  const resolvedCache = new WeakMap<object, () => object>()
  define(resolvedCache, 'get', {value: wmGet})
  define(resolvedCache, 'set', {value: wmSet})
  const constructors = new Map<string, object>()
  const getConstructor = Map.prototype.get.bind(constructors) as (
    key: string
  ) => object | undefined
  const setConstructor = Map.prototype.set.bind(constructors)
  const clearConstructors = Map.prototype.clear.bind(constructors)
  let constructorCount = 0
  let canonicalCache: Record<string, string> = create(null)
  let canonicalCacheSize = 0
  let negotiateCache: Record<string, string> = create(null)
  let negotiateCacheSize = 0
  let defaultHandleCache: Record<string, object> = create(null)
  let defaultHandleCacheSize = 0
  function invalidateCaches(): void {
    clearConstructors()
    constructorCount = 0
    negotiateCache = create(null)
    negotiateCacheSize = 0
    defaultHandleCache = create(null)
    defaultHandleCacheSize = 0
  }
  const categories = ['zero', 'one', 'two', 'few', 'many', 'other']
  const matchers = ['lookup', 'best fit'] as const
  const types = ['cardinal', 'ordinal'] as const
  const notations = [
    'standard',
    'scientific',
    'engineering',
    'compact',
  ] as const
  const compactDisplays = ['short', 'long'] as const
  const priorities = ['auto', 'morePrecision', 'lessPrecision'] as const
  const trailingZeros = ['auto', 'stripIfInteger', 'stripToMinimum'] as const
  const roundingModes = [
    'ceil',
    'floor',
    'expand',
    'trunc',
    'halfCeil',
    'halfFloor',
    'halfExpand',
    'halfTrunc',
    'halfEven',
  ] as const
  const increments = [
    1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 2500, 5000,
  ] as const
  const root = globalThis as any
  const intl = root.Intl || (root.Intl = {})
  const canonicalize = intl.getCanonicalLocales
  if (typeof canonicalize !== 'function')
    throw new BadReceiver('Install Intl.getCanonicalLocales before PluralRules')

  function decoded(result: string | number): any {
    if (typeof result === 'number') {
      if (result === 4)
        throw new BadReceiver('Invalid Intl.PluralRules options')
      throw new BadOption('Invalid Intl.PluralRules value or locale data')
    }
    return parse(result)
  }
  function options(value: unknown): any {
    if (value === undefined) return create(null)
    if (value === null) throw new BadReceiver('options must not be null')
    return object(value)
  }
  function option(
    options: any,
    name: string,
    values: readonly string[],
    fallback: string
  ): string {
    const value = options[name]
    if (value === undefined) return fallback
    const text = `${value}`
    for (let index = 0; index < values.length; index++)
      if (text === values[index]) return text
    throw new BadOption('Invalid Intl.PluralRules option: ' + name)
  }
  function optionIndex(
    options: any,
    name: string,
    values: readonly string[],
    fallback: number
  ): number {
    const value = options[name]
    if (value === undefined) return fallback
    const text = `${value}`
    for (let index = 0; index < values.length; index++)
      if (text === values[index]) return index
    throw new BadOption('Invalid Intl.PluralRules option: ' + name)
  }
  function number(
    value: unknown,
    minimum: number,
    maximum: number,
    fallback: number | undefined
  ): number | undefined {
    if (value === undefined) return fallback
    const numeric = +(value as any)
    if (numeric !== numeric || numeric < minimum || numeric > maximum)
      throw new BadOption('Invalid digit option')
    return floor(numeric)
  }
  function storeConstructor(key: string | undefined, handle: object): void {
    if (key === undefined) return
    if (constructorCount === 64) {
      clearConstructors()
      constructorCount = 0
    }
    setConstructor(key, handle)
    constructorCount++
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
  function negotiateFast(
    requested: string | string[] | undefined,
    lookup: boolean
  ): string {
    if (requested === undefined || typeof requested === 'string') {
      const cacheKey = (lookup ? '\x02' : '\x01') + (requested ?? '')
      const cached = negotiateCache[cacheKey]
      if (cached !== undefined) return cached
      const matched = nativeNegotiate(requested, lookup)
      if (typeof matched === 'number') return decoded(matched)
      if (cacheKey.length <= 66) {
        if (negotiateCacheSize >= 128) {
          negotiateCache = create(null)
          negotiateCacheSize = 0
        }
        negotiateCache[cacheKey] = matched
        negotiateCacheSize++
      }
      return matched
    }
    const matched = nativeNegotiate(requested, lookup)
    if (typeof matched === 'number') return decoded(matched)
    return matched
  }
  function initializeDefault(receiver: object, locale: string): object {
    const key = locale.length > 510 ? undefined : locale + ':'
    let handle = key === undefined ? undefined : getConstructor(key)
    if (handle === undefined) {
      const created = nativeCreateTyped(locale)
      if (typeof created === 'number') return decoded(created)
      handle = created
      storeConstructor(key, handle)
    }
    slots.set(receiver, handle)
    return receiver
  }
  function initializeTyped(
    receiver: object,
    locale: string,
    kind: number,
    notation: number,
    compactDisplay: number,
    roundingMode: number,
    roundingPriority: number,
    trailingZeroDisplay: number,
    minimumIntegerDigits: number,
    digitFlags: number,
    minimumFractionDigits: number,
    maximumFractionDigits: number,
    minimumSignificantDigits: number,
    maximumSignificantDigits: number,
    roundingIncrement: number
  ): object {
    // All option getters/coercions have completed; immutable records can be shared.
    const key =
      locale.length > 440
        ? undefined
        : locale +
          ':' +
          kind +
          ',' +
          notation +
          ',' +
          compactDisplay +
          ',' +
          roundingMode +
          ',' +
          roundingPriority +
          ',' +
          trailingZeroDisplay +
          ',' +
          minimumIntegerDigits +
          ',' +
          digitFlags +
          ',' +
          minimumFractionDigits +
          ',' +
          maximumFractionDigits +
          ',' +
          minimumSignificantDigits +
          ',' +
          maximumSignificantDigits +
          ',' +
          roundingIncrement
    let handle = key === undefined ? undefined : getConstructor(key)
    if (handle === undefined) {
      const created = nativeCreateTyped(
        locale,
        kind,
        notation,
        compactDisplay,
        roundingMode,
        roundingPriority,
        trailingZeroDisplay,
        minimumIntegerDigits,
        digitFlags,
        minimumFractionDigits,
        maximumFractionDigits,
        minimumSignificantDigits,
        maximumSignificantDigits,
        roundingIncrement
      )
      if (typeof created === 'number') return decoded(created)
      handle = created
      storeConstructor(key, handle)
    }
    slots.set(receiver, handle)
    return receiver
  }
  function slot(receiver: unknown): object {
    const value = slots.get(receiver as object)
    if (!value) throw new BadReceiver('Incompatible Intl.PluralRules receiver')
    return value
  }
  function isObject(value: unknown): boolean {
    return (
      value !== null &&
      (typeof value === 'object' || typeof value === 'function')
    )
  }
  function primitive(value: any): any {
    if (!isObject(value)) return value
    // ToIntlMathematicalValue 1 delegates ToPrimitive with hint number. Read
    // @@toPrimitive once, then valueOf/toString only when no exotic hook exists.
    // https://github.com/tc39/ecma402/blob/b1c961988b9a07894b1dc3dc2b5626ea48387d61/spec/numberformat.html#L1652
    const exotic = value[primitiveKey]
    if (exotic !== undefined && exotic !== null) {
      if (typeof exotic !== 'function')
        throw new BadReceiver('Invalid Symbol.toPrimitive')
      const result = apply(exotic, value, ['number'])
      if (isObject(result))
        throw new BadReceiver('Cannot convert object to primitive')
      return result
    }
    const names = ['valueOf', 'toString']
    for (let index = 0; index < names.length; index++) {
      const method = value[names[index]]
      if (typeof method !== 'function') continue
      const result = apply(method, value, [])
      if (!isObject(result)) return result
    }
    throw new BadReceiver('Cannot convert object to primitive')
  }
  function mathematical(value: unknown): {
    text: string
    bigint: boolean
    string: boolean
  } {
    const prim = primitive(value)
    // Steps 2–4: BigInt stays exact; Symbol must throw outside numeric-string
    // parsing. Primitive Numbers use their intrinsic decimal representation.
    // https://github.com/tc39/ecma402/blob/b1c961988b9a07894b1dc3dc2b5626ea48387d61/spec/numberformat.html#L1653-L1659
    if (typeof prim === 'bigint')
      return {text: `${prim}`, bigint: true, string: false}
    if (typeof prim === 'symbol')
      throw new BadReceiver('Cannot convert Symbol to number')
    const numeric = +prim
    // Keep valid numeric strings, including underflow/overflow source precision.
    // Malformed UTF-16 never crosses the native boundary.
    if (typeof prim === 'string' && numeric === numeric)
      return {text: prim, bigint: false, string: true}
    return {
      text: numeric === 0 && 1 / numeric === -Infinity ? '-0' : `${numeric}`,
      bigint: false,
      string: false,
    }
  }
  function data(
    target: object,
    name: PropertyKey,
    value: unknown,
    writable = true,
    enumerable = false
  ) {
    const descriptor = create(null)
    descriptor.value = value
    descriptor.writable = writable
    descriptor.enumerable = enumerable
    descriptor.configurable = true
    define(target, name, descriptor)
  }

  // ECMA-402 §17.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-intl-pluralrules-constructor
  //
  // ECMA-402 §17.1.1 steps 1–6 allocate the receiver before locale and option coercion.
  // https://tc39.es/ecma402/#sec-intl.pluralrules
  class PluralRules extends null {
    constructor(
      locales: unknown = undefined,
      optionsInput: unknown = undefined
    ) {
      let receiver: object
      if (new.target === PluralRules) {
        receiver = create(prototype)
      } else {
        const requestedPrototype = new.target.prototype
        receiver = create(
          isObject(requestedPrototype) ? requestedPrototype : prototype
        )
      }
      // ECMA-402 §9.2.8 steps 1–4 canonicalize locales before reading localeMatcher.
      // https://tc39.es/ecma402/#sec-resolveoptions
      if (optionsInput === undefined) {
        if (locales === undefined || typeof locales === 'string') {
          const cacheKey = locales === undefined ? '\x01' : locales
          const cached = defaultHandleCache[cacheKey]
          if (cached !== undefined) {
            slots.set(receiver, cached)
            return receiver
          }
          const requested = canonicalizeFast(locales)
          const matched = negotiateFast(requested, false)
          initializeDefault(receiver, matched)
          if (cacheKey.length <= 64) {
            if (defaultHandleCacheSize >= 64) {
              defaultHandleCache = create(null)
              defaultHandleCacheSize = 0
            }
            defaultHandleCache[cacheKey] = slots.get(receiver)!
            defaultHandleCacheSize++
          }
          return receiver
        }
        const requested = canonicalizeFast(locales)
        const matched = negotiateFast(requested, false)
        return initializeDefault(receiver, matched)
      }
      const requested = canonicalizeFast(locales)
      const opts = options(optionsInput)
      const matcher = optionIndex(opts, 'localeMatcher', matchers, 1)
      const matched = negotiateFast(requested, matcher === 0)
      // ECMA-402 §17.1.1 steps 7–12 validate each enum before reading the next.
      // https://tc39.es/ecma402/#sec-intl.pluralrules
      const kind = optionIndex(opts, 'type', types, 0)
      const notation = optionIndex(opts, 'notation', notations, 0)
      const compactDisplay = optionIndex(
        opts,
        'compactDisplay',
        compactDisplays,
        0
      )
      // SetNumberFormatDigitOptions 1–11: validate minimumInteger/increment as
      // read, but retain the four precision values without coercing them yet.
      // https://github.com/tc39/ecma402/blob/b1c961988b9a07894b1dc3dc2b5626ea48387d61/spec/numberformat.html#L97-L108
      const minimumInteger = number(opts.minimumIntegerDigits, 1, 21, 1)!
      const minFraction = opts.minimumFractionDigits,
        maxFraction = opts.maximumFractionDigits
      const minSignificant = opts.minimumSignificantDigits,
        maxSignificant = opts.maximumSignificantDigits
      const increment = number(opts.roundingIncrement, 1, 5000, 1)!
      let valid = false
      for (let index = 0; index < increments.length; index++)
        if (increment === increments[index]) {
          valid = true
          break
        }
      if (!valid) throw new BadOption('Invalid roundingIncrement')
      const roundingMode = optionIndex(opts, 'roundingMode', roundingModes, 6)
      const priority = optionIndex(opts, 'roundingPriority', priorities, 0)
      const trailingZeroDisplay = optionIndex(
        opts,
        'trailingZeroDisplay',
        trailingZeros,
        0
      )
      // Active precision: inactive values never undergo ToNumber. Validate
      // significant minimum before coercing its maximum; fraction values both
      // use 0..100 before Rust resolves defaults and checks their relation.
      // https://github.com/tc39/ecma402/blob/b1c961988b9a07894b1dc3dc2b5626ea48387d61/spec/numberformat.html#L113-L139
      const hasSignificant =
        minSignificant !== undefined || maxSignificant !== undefined
      const hasFraction = minFraction !== undefined || maxFraction !== undefined
      const needSignificant = priority !== 0 || hasSignificant
      const needFraction =
        priority !== 0 || !(hasSignificant || (!hasFraction && notation === 3))
      let digitFlags = 0
      let minFracValue = 0
      let maxFracValue = 0
      let minSigValue = 0
      let maxSigValue = 0
      if (needSignificant) {
        minSigValue = number(minSignificant, 1, 21, 1)!
        maxSigValue = number(maxSignificant, minSigValue, 21, 21)!
        digitFlags |= 4 | 8
      }
      if (needFraction) {
        const minimum = number(minFraction, 0, 100, undefined)
        const maximum = number(maxFraction, 0, 100, undefined)
        if (minimum !== undefined) {
          minFracValue = minimum
          digitFlags |= 1
        }
        if (maximum !== undefined) {
          maxFracValue = maximum
          digitFlags |= 2
        }
      }
      return initializeTyped(
        receiver,
        matched,
        kind,
        notation,
        compactDisplay,
        roundingMode,
        priority,
        trailingZeroDisplay,
        minimumInteger,
        digitFlags,
        minFracValue,
        maxFracValue,
        minSigValue,
        maxSigValue,
        increment
      )
    }
    // ECMA-402 §17.2.2 canonicalizes locales before reading the matcher.
    // https://tc39.es/ecma402/#sec-intl.pluralrules.supportedlocalesof
    static supportedLocalesOf(
      locales: unknown,
      optionsInput: unknown = undefined
    ): string[] {
      // supportedLocalesOf 1–3 and FilterLocales: canonicalize before options;
      // Rust returns requested tags, including their Unicode extensions.
      // https://github.com/tc39/ecma402/blob/b1c961988b9a07894b1dc3dc2b5626ea48387d61/spec/pluralrules.html#L62-L64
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
            data(result, outLen++, requested[i], true, true)
          }
        }
        return result
      }
      const result: string[] = []
      let outLen = 0
      for (let i = 0; i < len; i++) {
        if (flags.charCodeAt(i) === 49) {
          data(result, outLen++, requested[i], true, true)
        }
      }
      return result
    }
    static __addLocaleData(...packs: unknown[]): void {
      for (let index = 0; index < packs.length; index++) {
        const pack = packs[index]
        if (typeof pack !== 'string')
          throw new BadReceiver('Expected plural locale JSON string')
        const status = nativeLoad(pack)
        if (status !== 0) decoded(status)
        invalidateCaches()
      }
    }
    static getDefaultLocale(): string {
      return decoded(nativeInfo()).default || ''
    }
  }
  // ECMA-402 §17.3.1: class syntax supplies the prototype's constructor.
  // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.constructor
  //
  // ECMA-402 §17.3 Ordinary prototype inherits Object.prototype and has no instance slots.
  // https://tc39.es/ecma402/#sec-properties-of-intl-pluralrules-prototype-object
  const prototype = PluralRules.prototype
  Object.setPrototypeOf(prototype, objectPrototype)
  const resolvedRoundingModes = [
    'halfExpand',
    'ceil',
    'floor',
    'expand',
    'trunc',
    'halfCeil',
    'halfFloor',
    'halfTrunc',
    'halfEven',
  ] as const
  function makeCategories(mask: number): string[] {
    if (mask === 34) return ['one', 'other']
    if (mask === 32) return ['other']
    if (mask === 46) return ['one', 'two', 'few', 'other']
    if (mask === 58) return ['one', 'few', 'many', 'other']
    if (mask === 63) return ['zero', 'one', 'two', 'few', 'many', 'other']
    if (mask === 35) return ['zero', 'one', 'other']
    const out: string[] = []
    let n = 0
    const desc = create(null)
    desc.writable = true
    desc.enumerable = true
    desc.configurable = true
    for (let i = 0; i < 6; i++) {
      if (mask & (1 << i)) {
        desc.value = categories[i]
        define(out, n++, desc)
      }
    }
    return out
  }
  function buildPluralResolvedFactory(
    locale: string,
    p0: number,
    p1: number,
    ri: number
  ): () => object {
    const type = types[p0 & 1]
    const notation = notations[(p0 >> 1) & 3]
    const cd = (p0 >> 3) & 3
    const df = (p0 >> 5) & 15
    const catMask = (p0 >> 9) & 63
    const roundingMode = resolvedRoundingModes[(p0 >> 15) & 15]
    const roundingPriority = priorities[(p0 >> 19) & 3]
    const trailingZeroDisplay = trailingZeros[(p0 >> 21) & 3]
    const minInt = p1 & 31
    if (df === 3) {
      const minFrac = (p1 >> 5) & 127
      const maxFrac = (p1 >> 12) & 127
      if (cd === 0) {
        return () => ({
          locale,
          type,
          notation,
          minimumIntegerDigits: minInt,
          minimumFractionDigits: minFrac,
          maximumFractionDigits: maxFrac,
          pluralCategories: makeCategories(catMask),
          roundingIncrement: ri,
          roundingMode,
          roundingPriority,
          trailingZeroDisplay,
        })
      }
      const compactDisplay = cd === 1 ? 'short' : 'long'
      return () => ({
        locale,
        type,
        notation,
        compactDisplay,
        minimumIntegerDigits: minInt,
        minimumFractionDigits: minFrac,
        maximumFractionDigits: maxFrac,
        pluralCategories: makeCategories(catMask),
        roundingIncrement: ri,
        roundingMode,
        roundingPriority,
        trailingZeroDisplay,
      })
    }
    if (df === 12) {
      const minSig = (p1 >> 19) & 31
      const maxSig = (p1 >> 24) & 31
      if (cd === 0) {
        return () => ({
          locale,
          type,
          notation,
          minimumIntegerDigits: minInt,
          minimumSignificantDigits: minSig,
          maximumSignificantDigits: maxSig,
          pluralCategories: makeCategories(catMask),
          roundingIncrement: ri,
          roundingMode,
          roundingPriority,
          trailingZeroDisplay,
        })
      }
      const compactDisplay = cd === 1 ? 'short' : 'long'
      return () => ({
        locale,
        type,
        notation,
        compactDisplay,
        minimumIntegerDigits: minInt,
        minimumSignificantDigits: minSig,
        maximumSignificantDigits: maxSig,
        pluralCategories: makeCategories(catMask),
        roundingIncrement: ri,
        roundingMode,
        roundingPriority,
        trailingZeroDisplay,
      })
    }
    const minFrac = (p1 >> 5) & 127
    const maxFrac = (p1 >> 12) & 127
    const minSig = (p1 >> 19) & 31
    const maxSig = (p1 >> 24) & 31
    const compactDisplay = cd === 1 ? 'short' : 'long'
    return () => {
      const out = {}
      const desc = create(null)
      desc.writable = true
      desc.enumerable = true
      desc.configurable = true
      function set(k: string, v: unknown): void {
        desc.value = v
        define(out, k, desc)
      }
      set('locale', locale)
      set('type', type)
      set('notation', notation)
      if (cd !== 0) set('compactDisplay', compactDisplay)
      set('minimumIntegerDigits', minInt)
      if (df & 1) set('minimumFractionDigits', minFrac)
      if (df & 2) set('maximumFractionDigits', maxFrac)
      if (df & 4) set('minimumSignificantDigits', minSig)
      if (df & 8) set('maximumSignificantDigits', maxSig)
      set('pluralCategories', makeCategories(catMask))
      set('roundingIncrement', ri)
      set('roundingMode', roundingMode)
      set('roundingPriority', roundingPriority)
      set('trailingZeroDisplay', trailingZeroDisplay)
      return out
    }
  }
  const members = {
    select(this: unknown, value: unknown): string {
      // ECMA-402 §17.3.3 steps 1–4: check the receiver before coercion.
      // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.select
      const handle = slot(this)
      let result: number
      if (typeof value === 'number') {
        result = nativeSelectNumber(handle, value)
      } else {
        const number = mathematical(value)
        result = nativeSelect(handle, number.text, number.bigint, number.string)
      }
      if (result < 0) decoded(-result)
      return categories[result]
    },
    selectRange(this: unknown, start: unknown, end: unknown): string {
      // ECMA-402 §17.3.4 steps 1–6: reject undefined before coercion.
      // coerce start, then end, before Rust rejects any resulting NaN.
      // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.selectrange
      const handle = slot(this)
      if (start === undefined || end === undefined)
        throw new BadReceiver('Range endpoints must be defined')
      let result: number
      if (typeof start === 'number' && typeof end === 'number') {
        result = nativeSelectRangeNumbers(handle, start, end)
      } else {
        const first = mathematical(start),
          last = mathematical(end)
        result = nativeSelectRange(
          handle,
          first.text,
          last.text,
          first.bigint,
          last.bigint,
          first.string,
          last.string
        )
      }
      if (result < 0) decoded(-result)
      return categories[result]
    },
    resolvedOptions(this: unknown): object {
      // ECMA-402 §17.3.2 steps 1–6: fresh result and categories in table order.
      // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype.resolvedoptions
      const handle = slot(this)
      let make = resolvedCache.get(handle)
      if (make === undefined) {
        make = nativeResolvedOptions(handle, buildPluralResolvedFactory)
        resolvedCache.set(handle, make)
      }
      return make()
    },
  }
  const names: (keyof typeof members)[] = [
    'select',
    'selectRange',
    'resolvedOptions',
  ]
  for (let index = 0; index < names.length; index++)
    data(prototype, names[index], members[names[index]])
  // ECMA-402 §17.3.5 https://tc39.es/ecma402/#sec-intl.pluralrules.prototype-%symbol.tostringtag%
  data(prototype, Symbol.toStringTag, 'Intl.PluralRules', false)
  data(PluralRules, 'polyfilled', true)
  // ECMA-402 §17.2.1 fixes the constructor's prototype property.
  // https://tc39.es/ecma402/#sec-intl.pluralrules.prototype
  const descriptor = create(null)
  descriptor.writable = false
  define(PluralRules, 'prototype', descriptor)
  // ECMA-402 §8.2.8 exposes %Intl.PluralRules% on Intl.
  // https://tc39.es/ecma402/#sec-intl.pluralrules-intro
  data(intl, 'PluralRules', PluralRules)
})
