// eslint-disable-next-line no-unused-expressions -- Hermes evaluates this factory.
;(function (native: {
  fallbackSymbol: symbol
  nativeLoad: (pack: string) => number
  nativeUnits: (request: string) => number
  nativeInfo: () => string | number
  nativeSupported: (request: string) => string | number
  nativeResolve: (request: string) => object | number
  nativeCreate: (resolved: object, options: string) => object | number
  nativeQuery: (handle: object, request: string) => string | number
  nativeFormatNumber: (handle: object, value: number) => string | number
  nativeBindFormat: (handle: object) => (value: number) => string | number
  nativeCreateDefault: (
    locales: string | string[] | undefined
  ) => object | number
  nativeCreateFull: (
    locales: string | string[] | undefined,
    numberingSystem: string | undefined,
    flags: number,
    digits1: number,
    digits2: number,
    currency: string | undefined,
    unit: string | undefined
  ) => object | number
  nativeResolveTyped: (
    locales: string | string[] | undefined,
    lookup: boolean,
    numberingSystem: string | undefined
  ) => object | number
  nativeCreateTyped: (
    seed: object,
    style: number,
    currency: string | undefined,
    currencyDisplay: number,
    currencySign: number,
    unit: string | undefined,
    unitDisplay: number,
    notation: number,
    compactDisplay: number,
    useGrouping: number,
    signDisplay: number,
    roundingMode: number,
    roundingPriority: number,
    trailingZeroDisplay: number,
    minInt: number | undefined,
    minFrac: number | undefined,
    maxFrac: number | undefined,
    minSig: number | undefined,
    maxSig: number | undefined,
    roundingInc: number | undefined
  ) => object | number
  nativeFormatToPartsNumber: (
    handle: object,
    value: number
  ) => object[] | number
  nativeFormatToPartsInput: (
    handle: object,
    text: string,
    bigint: boolean,
    string: boolean
  ) => object[] | number
  nativeResolvedOptions: (
    handle: object,
    builder: (
      locale: string,
      numberingSystem: string,
      style: number,
      currency: string | undefined,
      currencyDisplay: number,
      currencySign: number,
      unit: string | undefined,
      unitDisplay: number,
      minInt: number,
      minFrac: number,
      maxFrac: number,
      minSig: number,
      maxSig: number,
      useGrouping: number,
      notation: number,
      compactDisplay: number,
      signDisplay: number,
      roundingIncrement: number,
      roundingMode: number,
      roundingPriority: number,
      trailingZeroDisplay: number
    ) => () => object
  ) => (() => object) | number
  nativeSupportedTyped: (
    locales: string | string[],
    lookup: boolean
  ) => string[] | number
  nativeFormatRangeNumber: (
    handle: object,
    start: number,
    end: number
  ) => string | number
  nativeFormatRangeInput: (
    handle: object,
    startText: string,
    startBigint: boolean,
    startString: boolean,
    endText: string,
    endBigint: boolean,
    endString: boolean
  ) => string | number
  nativeFormatRangeToPartsNumber: (
    handle: object,
    start: number,
    end: number
  ) => object[] | number
  nativeFormatRangeToPartsInput: (
    handle: object,
    startText: string,
    startBigint: boolean,
    startString: boolean,
    endText: string,
    endBigint: boolean,
    endString: boolean
  ) => object[] | number
}) {
  'use strict'
  const {
    fallbackSymbol,
    nativeLoad,
    nativeUnits,
    nativeInfo,
    nativeQuery,
    nativeFormatNumber,
    nativeBindFormat,
    nativeCreateDefault,
    nativeCreateFull,
    nativeFormatToPartsNumber,
    nativeFormatToPartsInput,
    nativeResolvedOptions,
    nativeSupportedTyped,
    nativeFormatRangeNumber,
    nativeFormatRangeInput,
    nativeFormatRangeToPartsNumber,
    nativeFormatRangeToPartsInput,
  } = native
  const apply = Reflect.apply
  const create = Object.create
  const define = Object.defineProperty
  const getOwnPropertyDescriptor = Object.getOwnPropertyDescriptor
  const getPrototypeOf = Object.getPrototypeOf
  const objectKeys = Object.keys
  const object = Object
  const objectPrototype = Object.prototype
  const isPrototypeOf = Object.prototype.isPrototypeOf
  const floor = Math.floor
  const parse = JSON.parse
  const stringify = JSON.stringify
  const charCodeAt = Function.prototype.call.bind(String.prototype.charCodeAt)
  const upper = Function.prototype.call.bind(String.prototype.toUpperCase)
  const indexOf = Function.prototype.call.bind(String.prototype.indexOf)
  const slice = Function.prototype.call.bind(String.prototype.slice)
  const numberValueOf = Number.prototype.valueOf
  const bigIntPrototype =
    typeof BigInt === 'function' ? BigInt.prototype : undefined
  const bigIntValueOf = bigIntPrototype?.valueOf
  const SetConstructor = Set
  const setAdd = Set.prototype.add
  const BadReceiver = TypeError
  const BadOption = RangeError
  const primitiveKey = Symbol.toPrimitive
  const getSlot = WeakMap.prototype.get
  const setSlot = WeakMap.prototype.set
  interface State {
    handle: object
    bound: ((value: unknown) => string) | undefined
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
  const root = globalThis as any
  const intl = root.Intl || (root.Intl = {})
  const canonicalize = intl.getCanonicalLocales
  if (typeof canonicalize !== 'function')
    throw new BadReceiver(
      'Install Intl.getCanonicalLocales before NumberFormat'
    )
  function decoded(result: string | number): any {
    if (typeof result === 'number') {
      if (result === 4)
        throw new BadReceiver('Invalid Intl.NumberFormat options')
      throw new BadOption('Invalid Intl.NumberFormat value or locale data')
    }
    return parse(result)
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
  function quote(value: string): string {
    return stringify(value)!
  }
  function tags(values: string[]): string {
    let result = '['
    for (let index = 0; index < values.length; index++)
      result += (index ? ',' : '') + quote(values[index])
    return result + ']'
  }
  function options(value: unknown): any {
    if (value === undefined) return create(null)
    if (value === null) throw new BadReceiver('options must not be null')
    return object(value)
  }
  // ECMA-402 §9.2.11 reads the property before coercing or applying a default.
  // https://tc39.es/ecma402/#sec-getoption
  function option(
    opts: any,
    name: string,
    choices: string[] | undefined,
    fallback: string | undefined
  ): string | undefined {
    const value = opts[name]
    if (value === undefined) return fallback
    const text = `${value}`
    if (choices === undefined) return text
    for (let index = 0; index < choices.length; index++)
      if (text === choices[index]) return text
    throw new BadOption('Invalid Intl.NumberFormat option: ' + name)
  }
  // ECMA-402 §§9.2.13–14: callers read the option, then coerce, bound, and floor it.
  // https://tc39.es/ecma402/#sec-defaultnumberoption
  // https://tc39.es/ecma402/#sec-getnumberoption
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
  function optionIndexValue(
    name: string,
    raw: unknown,
    values: readonly string[]
  ): number {
    const value = `${raw}`
    for (let index = 0; index < values.length; index++)
      if (values[index] === value) return index
    throw new BadOption(`Invalid ${name}`)
  }
  function state(receiver: unknown): State {
    const value = slots.get(receiver as object)
    if (!value) throw new BadReceiver('Incompatible Intl.NumberFormat receiver')
    return value
  }
  function unicodeType(text: string): boolean {
    // ASCII type subtags contain 3–8 letters/digits, separated by hyphens.
    // https://github.com/tc39/ecma402/blob/b1c961988b9a07894b1dc3dc2b5626ea48387d61/spec/negotiation.html#L306-L314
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
  function isObject(value: unknown): boolean {
    return (
      value !== null &&
      (typeof value === 'object' || typeof value === 'function')
    )
  }
  function primitive(value: any): any {
    if (!isObject(value)) return value
    // ECMA-402 §16.5.15 step 1 delegates ToPrimitive with hint number. Read
    // @@toPrimitive once, then valueOf/toString only when no exotic hook exists.
    // https://tc39.es/ecma402/#sec-tointlmathematicalvalue
    // https://tc39.es/ecma262/#sec-toprimitive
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
    // https://tc39.es/ecma402/#sec-tointlmathematicalvalue
    if (typeof prim === 'bigint')
      return {text: `${prim}`, bigint: true, string: false}
    if (typeof prim === 'symbol')
      throw new BadReceiver('Cannot convert Symbol to number')
    const numeric = +prim
    // ECMA-402 §16.5.14: Rust evaluates valid numeric strings at source precision.
    // https://tc39.es/ecma402/#sec-runtime-semantics-stringintlmv
    if (typeof prim === 'string' && numeric === numeric)
      return {text: prim, bigint: false, string: true}
    return {
      text: numeric === 0 && 1 / numeric === -Infinity ? '-0' : `${numeric}`,
      bigint: false,
      string: false,
    }
  }
  // Lazy-load static unit identifiers and currency minor-unit digits on first
  // use so installIntl() does not eagerly initialize the compiled number registry.
  let units: Record<string, boolean> | undefined
  let currencyDigits: Record<string, number> | undefined
  function loadStaticMetadata(): void {
    const metadata = decoded(nativeInfo())
    // ECMA-402 §6.6.2 tests single IDs against the sanctioned set.
    // https://tc39.es/ecma402/#sec-issanctionedsingleunitidentifier
    const nextUnits = create(null) as Record<string, boolean>
    for (let index = 0; index < metadata.units.length; index++)
      nextUnits[metadata.units[index]] = true
    units = nextUnits
    const nextDigits = create(null) as Record<string, number>
    const sourceDigits = metadata.currencyDigits
    if (sourceDigits) {
      const keys = objectKeys(sourceDigits)
      for (let index = 0; index < keys.length; index++) {
        const key = keys[index]
        nextDigits[key] = sourceDigits[key]
      }
    }
    currencyDigits = nextDigits
  }
  // ECMA-402 §6.6.1 allows a single ID or exactly two IDs split at "-per-".
  // https://tc39.es/ecma402/#sec-iswellformedunitidentifier
  // https://tc39.es/ecma402/#sec-string-split-to-list
  function validUnit(unit: string): boolean {
    if (units === undefined) loadStaticMetadata()
    const table = units!
    if (table[unit] === true) return true
    const position = indexOf(unit, '-per-') as number
    return (
      position >= 0 &&
      table[slice(unit, 0, position) as string] === true &&
      table[slice(unit, position + 5) as string] === true
    )
  }
  const STYLE_VALUES = ['decimal', 'percent', 'currency', 'unit'] as const
  const CURRENCY_DISPLAY_VALUES = [
    'symbol',
    'code',
    'narrowSymbol',
    'name',
  ] as const
  const CURRENCY_SIGN_VALUES = ['standard', 'accounting'] as const
  const UNIT_DISPLAY_VALUES = ['short', 'narrow', 'long'] as const
  const NOTATION_VALUES = [
    'standard',
    'scientific',
    'engineering',
    'compact',
  ] as const
  const COMPACT_DISPLAY_VALUES = ['short', 'long'] as const
  const SIGN_DISPLAY_VALUES = [
    'auto',
    'never',
    'always',
    'exceptZero',
    'negative',
  ] as const
  const ROUNDING_MODE_VALUES = [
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
  const ROUNDING_PRIORITY_VALUES = [
    'auto',
    'morePrecision',
    'lessPrecision',
  ] as const
  const TRAILING_ZERO_VALUES = [
    'auto',
    'stripIfInteger',
    'stripToMinimum',
  ] as const
  const LOCALE_MATCHER_VALUES = ['best fit', 'lookup'] as const
  const INCREMENTS = [
    1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 2500, 5000,
  ] as const
  const LOCALE_NUMBER_CACHE_LIMIT = 64
  const localeNumberCache = new Map<string, object>()
  let defaultHandleCache: Record<string, object> = create(null)
  let defaultHandleCacheSize = 0
  let currencyHandleCache: Record<string, Record<string, object>> = create(null)
  let currencyHandleCacheSize = 0
  const CANONICAL_LOCALE_CACHE_LIMIT = 128
  let canonicalCache: Record<string, string> = create(null)
  let canonicalCacheSize = 0
  const CURRENCY_CODE_CACHE_LIMIT = 128
  let currencyCodeCache: Record<string, string> = create(null)
  let currencyCodeCacheSize = 0
  let cacheEpoch = 0
  let fastInitDepth = 0
  let deferredLoads: Array<() => void> | undefined
  function flushDeferredLoads(): void {
    const queue = deferredLoads
    deferredLoads = undefined
    if (queue !== undefined) {
      for (let index = 0; index < queue.length; index++) queue[index]()
    }
  }
  function invalidateCache(): void {
    cacheEpoch++
    localeNumberCache.clear()
    defaultHandleCache = create(null)
    defaultHandleCacheSize = 0
    currencyHandleCache = create(null)
    currencyHandleCacheSize = 0
  }
  function defaultHandleSet(key: string, handle: object): void {
    if (defaultHandleCacheSize >= LOCALE_NUMBER_CACHE_LIMIT) {
      defaultHandleCache = create(null)
      defaultHandleCacheSize = 0
    }
    defaultHandleCache[key] = handle
    defaultHandleCacheSize++
  }
  function currencyHandleSet(
    localeKey: string,
    currencyCode: string,
    handle: object
  ): void {
    if (currencyHandleCacheSize >= LOCALE_NUMBER_CACHE_LIMIT) {
      currencyHandleCache = create(null)
      currencyHandleCacheSize = 0
    }
    let byCur = currencyHandleCache[localeKey]
    if (byCur === undefined) {
      byCur = create(null)
      currencyHandleCache[localeKey] = byCur
    }
    byCur[currencyCode] = handle
    currencyHandleCacheSize++
  }
  function validateCurrencyCode(raw: string): string {
    if (raw.length !== 3) throw new BadOption('Invalid currency')
    const c0 = charCodeAt(raw, 0) as number
    const c1 = charCodeAt(raw, 1) as number
    const c2 = charCodeAt(raw, 2) as number
    const l0 = c0 >= 97 && c0 <= 122
    const l1 = c1 >= 97 && c1 <= 122
    const l2 = c2 >= 97 && c2 <= 122
    if (
      !(l0 || (c0 >= 65 && c0 <= 90)) ||
      !(l1 || (c1 >= 65 && c1 <= 90)) ||
      !(l2 || (c2 >= 65 && c2 <= 90))
    )
      throw new BadOption('Invalid currency')
    const normalized = l0 || l1 || l2 ? (upper(raw) as string) : raw
    if (currencyCodeCacheSize >= CURRENCY_CODE_CACHE_LIMIT) {
      currencyCodeCache = create(null)
      currencyCodeCacheSize = 0
    }
    currencyCodeCache[raw] = normalized
    currencyCodeCacheSize++
    return normalized
  }
  function cacheSet(key: string, handle: object): void {
    if (localeNumberCache.size >= LOCALE_NUMBER_CACHE_LIMIT) {
      const oldest = localeNumberCache.keys().next().value
      if (oldest !== undefined) localeNumberCache.delete(oldest)
    }
    localeNumberCache.set(key, handle)
  }
  function canonicalizeFast(locales: unknown): string | string[] | undefined {
    if (locales === undefined) return undefined
    if (typeof locales === 'string') {
      const cached = canonicalCache[locales]
      if (cached !== undefined) return cached
      const list = canonicalize(locales) as string[]
      if (list.length === 1) {
        const tag = list[0]
        if (canonicalCacheSize >= CANONICAL_LOCALE_CACHE_LIMIT) {
          canonicalCache = create(null)
          canonicalCacheSize = 0
        }
        canonicalCache[locales] = tag
        canonicalCacheSize++
        return tag
      }
      return list
    }
    const list = canonicalize(locales) as string[]
    return list.length === 1 ? list[0] : list
  }
  function initialize(
    receiver: object,
    locales: unknown,
    optionsInput: unknown
  ): object {
    const localeArg = canonicalizeFast(locales)
    const startEpoch = cacheEpoch
    if (optionsInput === undefined) {
      let handle: object
      if (localeArg === undefined || typeof localeArg === 'string') {
        const key = localeArg === undefined ? '\x01' : localeArg
        const cached = defaultHandleCache[key]
        if (cached !== undefined) {
          handle = cached
        } else {
          const result = nativeCreateDefault(localeArg)
          if (typeof result === 'number') decoded(result)
          handle = result as object
          if (cacheEpoch === startEpoch) defaultHandleSet(key, handle)
        }
      } else {
        const result = nativeCreateDefault(localeArg)
        if (typeof result === 'number') decoded(result)
        handle = result as object
      }
      slots.set(receiver, {
        handle,
        bound: undefined,
        resolved: undefined,
      })
      return receiver
    }
    const opts = options(optionsInput)
    fastInitDepth++
    try {
      const rawLocaleMatcher = opts.localeMatcher
      const lookup =
        rawLocaleMatcher === undefined
          ? false
          : optionIndexValue(
              'localeMatcher',
              rawLocaleMatcher,
              LOCALE_MATCHER_VALUES
            ) === 1
      const rawNu = opts.numberingSystem
      let numberingSystem: string | undefined
      if (rawNu !== undefined) {
        numberingSystem = `${rawNu}`
        if (!unicodeType(numberingSystem))
          throw new BadOption('Invalid numberingSystem')
      }
      // ECMA-402 §16.1.3 reads style, currency, and unit options in order.
      // https://tc39.es/ecma402/#sec-setnumberformatunitoptions
      const rawStyle = opts.style
      const style =
        rawStyle === undefined
          ? 0
          : rawStyle === 'currency'
            ? 2
            : rawStyle === 'decimal'
              ? 0
              : rawStyle === 'percent'
                ? 1
                : rawStyle === 'unit'
                  ? 3
                  : optionIndexValue('style', rawStyle, STYLE_VALUES)
      const rawCurrency = opts.currency
      let currency: string | undefined
      // ECMA-402 §6.3.1 requires exactly three ASCII letters.
      // https://tc39.es/ecma402/#sec-iswellformedcurrencycode
      if (rawCurrency !== undefined) {
        if (typeof rawCurrency === 'string') {
          const cachedCur = currencyCodeCache[rawCurrency]
          currency =
            cachedCur !== undefined
              ? cachedCur
              : validateCurrencyCode(rawCurrency)
        } else {
          currency = validateCurrencyCode(`${rawCurrency}`)
        }
      }
      if (style === 2 && currency === undefined)
        throw new BadReceiver('currency must be defined')
      const rawCurrencyDisplay = opts.currencyDisplay
      const currencyDisplay =
        rawCurrencyDisplay === undefined
          ? 0
          : optionIndexValue(
              'currencyDisplay',
              rawCurrencyDisplay,
              CURRENCY_DISPLAY_VALUES
            )
      const rawCurrencySign = opts.currencySign
      const currencySign =
        rawCurrencySign === undefined
          ? 0
          : optionIndexValue(
              'currencySign',
              rawCurrencySign,
              CURRENCY_SIGN_VALUES
            )
      const rawUnit = opts.unit
      let unit: string | undefined
      if (rawUnit !== undefined) {
        unit = `${rawUnit}`
        if (!validUnit(unit)) throw new BadOption('Invalid unit')
      }
      if (style === 3 && unit === undefined)
        throw new BadReceiver('unit must be defined')
      const rawUnitDisplay = opts.unitDisplay
      const unitDisplay =
        rawUnitDisplay === undefined
          ? 0
          : optionIndexValue('unitDisplay', rawUnitDisplay, UNIT_DISPLAY_VALUES)
      const rawNotation = opts.notation
      const notation =
        rawNotation === undefined
          ? 0
          : optionIndexValue('notation', rawNotation, NOTATION_VALUES)
      // ECMA-402 §16.1.2 reads precision values, then coerces active branches.
      // https://tc39.es/ecma402/#sec-setnumberformatdigitoptions
      const rawMinInt = opts.minimumIntegerDigits
      const minInt = rawMinInt === undefined ? 1 : number(rawMinInt, 1, 21, 1)!
      const minFraction = opts.minimumFractionDigits
      const maxFraction = opts.maximumFractionDigits
      const minSignificant = opts.minimumSignificantDigits
      const maxSignificant = opts.maximumSignificantDigits
      const rawIncrement = opts.roundingIncrement
      const increment =
        rawIncrement === undefined ? 1 : number(rawIncrement, 1, 5000, 1)!
      if (increment !== 1) {
        let valid = false
        for (let index = 0; index < INCREMENTS.length; index++)
          if (increment === INCREMENTS[index]) {
            valid = true
            break
          }
        if (!valid) throw new BadOption('Invalid roundingIncrement')
      }
      const rawRoundingMode = opts.roundingMode
      const roundingMode =
        rawRoundingMode === undefined
          ? 0
          : optionIndexValue(
              'roundingMode',
              rawRoundingMode,
              ROUNDING_MODE_VALUES
            )
      const rawPriority = opts.roundingPriority
      const priority =
        rawPriority === undefined
          ? 0
          : optionIndexValue(
              'roundingPriority',
              rawPriority,
              ROUNDING_PRIORITY_VALUES
            )
      const rawTrailingZero = opts.trailingZeroDisplay
      const trailingZeroDisplay =
        rawTrailingZero === undefined
          ? 0
          : optionIndexValue(
              'trailingZeroDisplay',
              rawTrailingZero,
              TRAILING_ZERO_VALUES
            )
      const hasSignificant =
        minSignificant !== undefined || maxSignificant !== undefined
      const hasFraction = minFraction !== undefined || maxFraction !== undefined
      const needSignificant = priority !== 0 || hasSignificant
      const needFraction =
        priority !== 0 || !(hasSignificant || (!hasFraction && notation === 3))
      let minSig: number | undefined
      let maxSig: number | undefined
      if (needSignificant) {
        minSig = number(minSignificant, 1, 21, 1)!
        maxSig = number(maxSignificant, minSig, 21, 21)
      }
      let minFrac: number | undefined
      let maxFrac: number | undefined
      if (needFraction) {
        minFrac =
          minFraction === undefined
            ? undefined
            : number(minFraction, 0, 100, undefined)
        maxFrac =
          maxFraction === undefined
            ? undefined
            : number(maxFraction, 0, 100, undefined)
      }
      // Resolve precision/defaults and reject increment conflicts before the next Get.
      let resolvedMinFrac: number | undefined
      let resolvedMaxFrac: number | undefined
      if (
        needFraction &&
        (minFrac !== undefined || maxFrac !== undefined || increment !== 1)
      ) {
        let minDefault = 0
        let maxDefault = style === 1 ? 0 : 3
        if (style === 2 && notation === 0) {
          if (currencyDigits === undefined) loadStaticMetadata()
          const d = currencyDigits![currency!]
          const digits = d !== undefined ? d : 2
          minDefault = digits
          maxDefault = digits
        }
        const effMaxDefault = increment === 1 ? maxDefault : minDefault
        let minF = minFrac
        let maxF = maxFrac
        if (minF === undefined) {
          const bound = maxF === undefined ? effMaxDefault : maxF
          minF = minDefault < bound ? minDefault : bound
        }
        if (maxF === undefined) {
          maxF = effMaxDefault > minF ? effMaxDefault : minF
        }
        if (minF > maxF) throw new BadOption('Invalid maximumFractionDigits')
        resolvedMinFrac = minF
        resolvedMaxFrac = maxF
      }
      if (increment !== 1) {
        const isFraction =
          (needSignificant || needFraction) && priority === 0 && !hasSignificant
        if (!isFraction)
          throw new BadReceiver(
            'roundingIncrement requires fraction-digits rounding'
          )
        if (resolvedMinFrac !== resolvedMaxFrac)
          throw new BadOption(
            'roundingIncrement requires equal minimum and maximum fraction digits'
          )
      }
      const rawCompactDisplay = opts.compactDisplay
      const compactDisplay =
        rawCompactDisplay === undefined
          ? 0
          : optionIndexValue(
              'compactDisplay',
              rawCompactDisplay,
              COMPACT_DISPLAY_VALUES
            )
      // ECMA-402 §9.2.12 tests booleans before coercing legacy strings.
      // https://tc39.es/ecma402/#sec-getbooleanorstringnumberformatoption
      const grouping = opts.useGrouping
      const defaultGrouping = notation === 3 ? 2 : 0
      let useGrouping: number
      if (grouping === undefined) useGrouping = defaultGrouping
      else if (!grouping) useGrouping = 3
      else if (grouping === true) useGrouping = 4
      else {
        const text = `${grouping}`
        if (text === 'true' || text === 'false') useGrouping = defaultGrouping
        else if (text === 'auto') useGrouping = 0
        else if (text === 'always') useGrouping = 1
        else if (text === 'min2') useGrouping = 2
        else throw new BadOption('Invalid useGrouping')
      }
      const rawSignDisplay = opts.signDisplay
      const signDisplay =
        rawSignDisplay === undefined
          ? 0
          : optionIndexValue('signDisplay', rawSignDisplay, SIGN_DISPLAY_VALUES)
      const flags =
        (lookup ? 1 : 0) |
        (style << 1) |
        (currencyDisplay << 3) |
        (currencySign << 5) |
        (unitDisplay << 6) |
        (notation << 8) |
        (compactDisplay << 10) |
        (useGrouping << 11) |
        (signDisplay << 14) |
        (roundingMode << 17) |
        (priority << 21) |
        (trailingZeroDisplay << 23)
      const digits1 =
        (minInt + 1) |
        ((minFrac !== undefined ? minFrac + 1 : 0) << 7) |
        ((maxFrac !== undefined ? maxFrac + 1 : 0) << 14) |
        ((minSig !== undefined ? minSig + 1 : 0) << 21)
      const digits2 =
        (maxSig !== undefined ? maxSig + 1 : 0) | ((increment + 1) << 7)
      // ECMA-402 §16.4: the handle owns resolved state and the wrapper caches [[BoundFormat]].
      // https://tc39.es/ecma402/#sec-properties-of-intl-numberformat-instances
      let handle: object
      if (cacheEpoch === startEpoch && deferredLoads === undefined) {
        if (
          flags === 4 &&
          digits1 === 2 &&
          digits2 === 256 &&
          numberingSystem === undefined &&
          unit === undefined &&
          currency !== undefined &&
          (localeArg === undefined || typeof localeArg === 'string')
        ) {
          const localeKey = localeArg === undefined ? '\x01' : localeArg
          const byCur = currencyHandleCache[localeKey]
          const cached = byCur !== undefined ? byCur[currency] : undefined
          if (cached !== undefined) {
            handle = cached
          } else {
            const created = nativeCreateFull(
              localeArg,
              numberingSystem,
              flags,
              digits1,
              digits2,
              currency,
              unit
            )
            if (typeof created === 'number') decoded(created)
            handle = created as object
            if (cacheEpoch === startEpoch)
              currencyHandleSet(localeKey, currency, handle)
          }
        } else if (
          flags === 0 &&
          digits1 === 2 &&
          digits2 === 256 &&
          numberingSystem === undefined &&
          currency === undefined &&
          unit === undefined &&
          (localeArg === undefined || typeof localeArg === 'string')
        ) {
          const localeKey = localeArg === undefined ? '\x01' : localeArg
          const cached = defaultHandleCache[localeKey]
          if (cached !== undefined) {
            handle = cached
          } else {
            const created = nativeCreateFull(
              localeArg,
              numberingSystem,
              flags,
              digits1,
              digits2,
              currency,
              unit
            )
            if (typeof created === 'number') decoded(created)
            handle = created as object
            if (cacheEpoch === startEpoch) defaultHandleSet(localeKey, handle)
          }
        } else {
          const key =
            '\x02' +
            (localeArg === undefined
              ? ''
              : typeof localeArg === 'string'
                ? localeArg
                : tags(localeArg)) +
            '|' +
            (numberingSystem ?? '') +
            '|' +
            flags +
            '|' +
            digits1 +
            '|' +
            digits2 +
            '|' +
            (currency ?? '') +
            '|' +
            (unit ?? '')
          const cached = localeNumberCache.get(key)
          if (cached !== undefined) {
            handle = cached
          } else {
            const created = nativeCreateFull(
              localeArg,
              numberingSystem,
              flags,
              digits1,
              digits2,
              currency,
              unit
            )
            if (typeof created === 'number') decoded(created)
            handle = created as object
            if (cacheEpoch === startEpoch) cacheSet(key, handle)
          }
        }
      } else {
        const created = nativeCreateFull(
          localeArg,
          numberingSystem,
          flags,
          digits1,
          digits2,
          currency,
          unit
        )
        if (typeof created === 'number') decoded(created)
        handle = created as object
      }
      const value: State = {handle, bound: undefined, resolved: undefined}
      slots.set(receiver, value)
      return receiver
    } finally {
      if (--fastInitDepth === 0 && deferredLoads !== undefined) {
        flushDeferredLoads()
      }
    }
  }
  // ECMA-402 §16.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-intl-numberformat-constructor
  function NumberFormat(
    this: any,
    locales: unknown = undefined,
    optionsInput: unknown = undefined
  ): object {
    if (new.target !== undefined) {
      if (
        new.target !== NumberFormat &&
        getPrototypeOf(this) === objectPrototype
      ) {
        // Hermes already invoked Get(newTarget, "prototype") once in
        // OrdinaryCreateFromConstructor and fell back to Object.prototype
        // when it was not an Object. Inspect the own descriptor without
        // invoking a second Get so Proxy/getter traps only fire once.
        const desc = getOwnPropertyDescriptor(new.target, 'prototype')
        if (!desc || !('value' in desc) || desc.value !== objectPrototype) {
          return initialize(create(prototype), locales, optionsInput)
        }
      }
      return initialize(this, locales, optionsInput)
    }
    const receiver = initialize(create(prototype), locales, optionsInput)
    // https://tc39.es/ecma402/#sec-chainnumberformat
    if (isObject(this) && apply(isPrototypeOf, prototype, [this])) {
      const descriptor = create(null)
      descriptor.value = receiver
      descriptor.writable = false
      descriptor.enumerable = false
      descriptor.configurable = false
      define(this, fallbackSymbol, descriptor)
      return this
    }
    return receiver
  }
  // ECMA-402 §16.3 Ordinary prototype inherits Object.prototype and has no instance slots.
  // https://tc39.es/ecma402/#sec-properties-of-intl-numberformat-prototype-object
  const prototype = NumberFormat.prototype
  function unwrapSlow(receiver: any): State {
    // https://tc39.es/ecma402/#sec-unwrapnumberformat
    if (!isObject(receiver)) throw new BadReceiver('Expected an object')
    if (apply(isPrototypeOf, prototype, [receiver])) {
      return state(receiver[fallbackSymbol])
    }
    return state(receiver)
  }
  // ECMA-402 §16.3.1 links the prototype to the installed constructor.
  // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.constructor
  property(prototype, 'constructor', NumberFormat)
  property(NumberFormat, 'name', 'NumberFormat', false, false)
  function numeric(value: {
    text: string
    bigint: boolean
    string: boolean
  }): string {
    return (
      '{"text":' +
      quote(value.text) +
      ',"bigint":' +
      value.bigint +
      ',"string":' +
      value.string +
      '}'
    )
  }
  function formatNumberSlow(handle: object, input: unknown): string {
    return decoded(
      nativeQuery(
        handle,
        '{"method":"format","value":' + numeric(mathematical(input)) + '}'
      )
    )
  }
  function formatNumber(handle: object, input: unknown): string {
    if (typeof input === 'number') {
      const result = nativeFormatNumber(handle, input)
      if (typeof result === 'number') decoded(result)
      return result as string
    }
    return formatNumberSlow(handle, input)
  }
  const RESOLVED_STYLE = ['decimal', 'percent', 'currency', 'unit'] as const
  const RESOLVED_CURRENCY_DISPLAY = [
    undefined,
    'symbol',
    'code',
    'narrowSymbol',
    'name',
  ] as const
  const RESOLVED_CURRENCY_SIGN = [undefined, 'standard', 'accounting'] as const
  const RESOLVED_UNIT_DISPLAY = [undefined, 'short', 'narrow', 'long'] as const
  const RESOLVED_USE_GROUPING = ['auto', 'always', 'min2', false] as const
  const RESOLVED_NOTATION = [
    'standard',
    'scientific',
    'engineering',
    'compact',
  ] as const
  const RESOLVED_COMPACT_DISPLAY = [undefined, 'short', 'long'] as const
  const RESOLVED_SIGN_DISPLAY = [
    'auto',
    'never',
    'always',
    'exceptZero',
    'negative',
  ] as const
  const RESOLVED_ROUNDING_MODE = [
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
  const RESOLVED_ROUNDING_PRIORITY = [
    'auto',
    'morePrecision',
    'lessPrecision',
  ] as const
  const RESOLVED_TRAILING_ZERO = [
    'auto',
    'stripIfInteger',
    'stripToMinimum',
  ] as const
  function buildResolvedFactory(
    locale: string,
    numberingSystem: string,
    style: number,
    currency: string | undefined,
    currencyDisplay: number,
    currencySign: number,
    unit: string | undefined,
    unitDisplay: number,
    minInt: number,
    minFrac: number,
    maxFrac: number,
    minSig: number,
    maxSig: number,
    useGrouping: number,
    notation: number,
    compactDisplay: number,
    signDisplay: number,
    roundingIncrement: number,
    roundingMode: number,
    roundingPriority: number,
    trailingZeroDisplay: number
  ): () => object {
    const styleStr = RESOLVED_STYLE[style]
    const useGroupingVal = RESOLVED_USE_GROUPING[useGrouping]
    const notationStr = RESOLVED_NOTATION[notation]
    const signDisplayStr = RESOLVED_SIGN_DISPLAY[signDisplay]
    const roundingModeStr = RESOLVED_ROUNDING_MODE[roundingMode]
    const roundingPriorityStr = RESOLVED_ROUNDING_PRIORITY[roundingPriority]
    const trailingZeroStr = RESOLVED_TRAILING_ZERO[trailingZeroDisplay]
    if (
      currency === undefined &&
      currencyDisplay === 0 &&
      currencySign === 0 &&
      unit === undefined &&
      unitDisplay === 0 &&
      compactDisplay === 0 &&
      minFrac >= 0 &&
      maxFrac >= 0 &&
      minSig < 0 &&
      maxSig < 0
    ) {
      return () => ({
        locale,
        numberingSystem,
        style: styleStr,
        minimumIntegerDigits: minInt,
        minimumFractionDigits: minFrac,
        maximumFractionDigits: maxFrac,
        useGrouping: useGroupingVal,
        notation: notationStr,
        signDisplay: signDisplayStr,
        roundingIncrement,
        roundingMode: roundingModeStr,
        roundingPriority: roundingPriorityStr,
        trailingZeroDisplay: trailingZeroStr,
      })
    }
    if (
      currency !== undefined &&
      currencyDisplay > 0 &&
      currencySign > 0 &&
      unit === undefined &&
      unitDisplay === 0 &&
      compactDisplay === 0 &&
      minFrac >= 0 &&
      maxFrac >= 0 &&
      minSig < 0 &&
      maxSig < 0
    ) {
      const currencyDisplayStr = RESOLVED_CURRENCY_DISPLAY[currencyDisplay]
      const currencySignStr = RESOLVED_CURRENCY_SIGN[currencySign]
      return () => ({
        locale,
        numberingSystem,
        style: styleStr,
        currency,
        currencyDisplay: currencyDisplayStr,
        currencySign: currencySignStr,
        minimumIntegerDigits: minInt,
        minimumFractionDigits: minFrac,
        maximumFractionDigits: maxFrac,
        useGrouping: useGroupingVal,
        notation: notationStr,
        signDisplay: signDisplayStr,
        roundingIncrement,
        roundingMode: roundingModeStr,
        roundingPriority: roundingPriorityStr,
        trailingZeroDisplay: trailingZeroStr,
      })
    }
    if (
      currency === undefined &&
      currencyDisplay === 0 &&
      currencySign === 0 &&
      unit !== undefined &&
      unitDisplay > 0 &&
      compactDisplay === 0 &&
      minFrac >= 0 &&
      maxFrac >= 0 &&
      minSig < 0 &&
      maxSig < 0
    ) {
      const unitDisplayStr = RESOLVED_UNIT_DISPLAY[unitDisplay]
      return () => ({
        locale,
        numberingSystem,
        style: styleStr,
        unit,
        unitDisplay: unitDisplayStr,
        minimumIntegerDigits: minInt,
        minimumFractionDigits: minFrac,
        maximumFractionDigits: maxFrac,
        useGrouping: useGroupingVal,
        notation: notationStr,
        signDisplay: signDisplayStr,
        roundingIncrement,
        roundingMode: roundingModeStr,
        roundingPriority: roundingPriorityStr,
        trailingZeroDisplay: trailingZeroStr,
      })
    }
    if (
      currency === undefined &&
      currencyDisplay === 0 &&
      currencySign === 0 &&
      unit === undefined &&
      unitDisplay === 0 &&
      compactDisplay > 0 &&
      minSig >= 0 &&
      maxSig >= 0
    ) {
      const compactDisplayStr = RESOLVED_COMPACT_DISPLAY[compactDisplay]
      if (minFrac >= 0 && maxFrac >= 0) {
        return () => ({
          locale,
          numberingSystem,
          style: styleStr,
          minimumIntegerDigits: minInt,
          minimumFractionDigits: minFrac,
          maximumFractionDigits: maxFrac,
          minimumSignificantDigits: minSig,
          maximumSignificantDigits: maxSig,
          useGrouping: useGroupingVal,
          notation: notationStr,
          compactDisplay: compactDisplayStr,
          signDisplay: signDisplayStr,
          roundingIncrement,
          roundingMode: roundingModeStr,
          roundingPriority: roundingPriorityStr,
          trailingZeroDisplay: trailingZeroStr,
        })
      }
      if (minFrac < 0 && maxFrac < 0) {
        return () => ({
          locale,
          numberingSystem,
          style: styleStr,
          minimumIntegerDigits: minInt,
          minimumSignificantDigits: minSig,
          maximumSignificantDigits: maxSig,
          useGrouping: useGroupingVal,
          notation: notationStr,
          compactDisplay: compactDisplayStr,
          signDisplay: signDisplayStr,
          roundingIncrement,
          roundingMode: roundingModeStr,
          roundingPriority: roundingPriorityStr,
          trailingZeroDisplay: trailingZeroStr,
        })
      }
    }
    // General fallback for less common shapes: null-prototype template avoids
    // triggering Object.prototype setters during assembly and spread.
    const template: Record<string, unknown> = create(null)
    template.locale = locale
    template.numberingSystem = numberingSystem
    template.style = styleStr
    if (currency !== undefined) template.currency = currency
    if (currencyDisplay > 0)
      template.currencyDisplay = RESOLVED_CURRENCY_DISPLAY[currencyDisplay]
    if (currencySign > 0)
      template.currencySign = RESOLVED_CURRENCY_SIGN[currencySign]
    if (unit !== undefined) template.unit = unit
    if (unitDisplay > 0)
      template.unitDisplay = RESOLVED_UNIT_DISPLAY[unitDisplay]
    template.minimumIntegerDigits = minInt
    if (minFrac >= 0) template.minimumFractionDigits = minFrac
    if (maxFrac >= 0) template.maximumFractionDigits = maxFrac
    if (minSig >= 0) template.minimumSignificantDigits = minSig
    if (maxSig >= 0) template.maximumSignificantDigits = maxSig
    template.useGrouping = useGroupingVal
    template.notation = notationStr
    if (compactDisplay > 0)
      template.compactDisplay = RESOLVED_COMPACT_DISPLAY[compactDisplay]
    template.signDisplay = signDisplayStr
    template.roundingIncrement = roundingIncrement
    template.roundingMode = roundingModeStr
    template.roundingPriority = roundingPriorityStr
    template.trailingZeroDisplay = trailingZeroStr
    return () => ({...template})
  }
  const RANGE_SOURCES = [undefined, 'shared', 'startRange', 'endRange'] as const
  function buildRangeParts(flat: unknown[]): object[] {
    const count = (flat.length / 3) | 0
    const out = new Array(count)
    for (let i = 0, j = 0; i < count; i++, j += 3) {
      const type = flat[j] as string
      const value = flat[j + 1] as string
      const sourceId = flat[j + 2] as number
      out[i] =
        sourceId === 0
          ? {type, value}
          : {type, value, source: RANGE_SOURCES[sourceId]}
    }
    return out
  }
  function range(
    receiver: unknown,
    start: unknown,
    end: unknown,
    parts: boolean
  ): any {
    // ECMA-402 §§16.3.4–5 steps 3–5 coerce both endpoints before checking NaN.
    // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrange
    const handle = state(receiver).handle
    if (start === undefined || end === undefined)
      throw new BadReceiver('Range endpoints must be defined')
    if (typeof start === 'number' && typeof end === 'number') {
      const result = parts
        ? nativeFormatRangeToPartsNumber(handle, start, end)
        : nativeFormatRangeNumber(handle, start, end)
      if (typeof result === 'number') decoded(result)
      return parts ? buildRangeParts(result as unknown[]) : result
    }
    const first = mathematical(start),
      last = mathematical(end)
    const result = parts
      ? nativeFormatRangeToPartsInput(
          handle,
          first.text,
          first.bigint,
          first.string,
          last.text,
          last.bigint,
          last.string
        )
      : nativeFormatRangeInput(
          handle,
          first.text,
          first.bigint,
          first.string,
          last.text,
          last.bigint,
          last.string
        )
    if (typeof result === 'number') decoded(result)
    return parts ? buildRangeParts(result as unknown[]) : result
  }
  const methods = {
    // ECMA-402 §16.2.2 canonicalizes locales before reading the matcher.
    // https://tc39.es/ecma402/#sec-intl.numberformat.supportedlocalesof
    supportedLocalesOf(
      locales: unknown,
      optionsInput: unknown = undefined
    ): string[] {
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
      const result = nativeSupportedTyped(requested, matcher === 'lookup')
      if (typeof result === 'number') decoded(result)
      return result as string[]
    },
    // ECMA-402 §16.3.6 checks the receiver before coercion.
    // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formattoparts
    formatToParts(this: unknown, value: unknown): object[] {
      const handle = state(this).handle
      if (typeof value === 'number') {
        const result = nativeFormatToPartsNumber(handle, value)
        if (typeof result === 'number') decoded(result)
        return result as object[]
      }
      const m = mathematical(value)
      const result = nativeFormatToPartsInput(
        handle,
        m.text,
        m.bigint,
        m.string
      )
      if (typeof result === 'number') decoded(result)
      return result as object[]
    },
    // ECMA-402 §16.3.4 delegates receiver validation and endpoint coercion.
    // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrange
    formatRange(this: unknown, start: unknown, end: unknown): string {
      return range(this, start, end, false)
    },
    // ECMA-402 §16.3.5 uses the same checks and returns source-tagged parts.
    // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrangetoparts
    formatRangeToParts(this: unknown, start: unknown, end: unknown): object[] {
      return range(this, start, end, true)
    },
    // ECMA-402 §16.3.2 defines active slots in table order on a fresh object.
    // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.resolvedoptions
    resolvedOptions(this: unknown): object {
      const value = slots.get(this as object) ?? unwrapSlow(this)
      let factory = value.resolved
      if (factory === undefined) {
        const handle = value.handle
        factory = resolvedCache.get(handle)
        if (factory === undefined) {
          const result = nativeResolvedOptions(handle, buildResolvedFactory)
          if (typeof result === 'number') decoded(result)
          factory = result as () => object
          resolvedCache.set(handle, factory)
        }
        value.resolved = factory
      }
      return factory()
    },
    // ECMA-402 §16.3.3 validates the receiver and caches the bound formatter.
    // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.format
    getFormat(this: unknown): (value: unknown) => string {
      const value = slots.get(this as object) ?? unwrapSlow(this)
      let bound = value.bound
      if (bound === undefined) {
        const handle = value.handle
        const fast = nativeBindFormat(handle)
        bound = (input: unknown): string => {
          if (typeof input === 'number') {
            const result = fast(input)
            if (typeof result === 'number') decoded(result)
            return result as string
          }
          return formatNumberSlow(handle, input)
        }
        property(bound, 'name', '', false, false)
        value.bound = bound
      }
      return bound
    },
    __addLocaleData(...packs: unknown[]): void {
      for (let index = 0; index < packs.length; index++) {
        const pack = packs[index]
        if (typeof pack !== 'string')
          throw new BadReceiver('Expected number locale JSON string')
        if (fastInitDepth > 0) {
          if (deferredLoads === undefined) deferredLoads = []
          deferredLoads[deferredLoads.length] = () => {
            const status = nativeLoad(pack)
            if (status !== 0) decoded(status)
            invalidateCache()
          }
          continue
        }
        const status = nativeLoad(pack)
        if (status !== 0) decoded(status)
      }
      if (fastInitDepth === 0) invalidateCache()
    },
    __addUnitData(locale: unknown, data: unknown): void {
      if (typeof locale !== 'string' || typeof data !== 'string')
        throw new BadReceiver('Expected locale and unit JSON strings')
      const payload = '{"locale":' + quote(locale) + ',"data":' + data + '}'
      if (fastInitDepth > 0) {
        if (deferredLoads === undefined) deferredLoads = []
        deferredLoads[deferredLoads.length] = () => {
          const status = nativeUnits(payload)
          if (status !== 0) decoded(status)
          invalidateCache()
        }
        return
      }
      const status = nativeUnits(payload)
      if (status !== 0) decoded(status)
      invalidateCache()
    },
    getDefaultLocale(): string {
      return decoded(nativeInfo()).default || ''
    },
    getAvailableLocales(): Set<string> {
      const values = decoded(nativeInfo()).available
      const result = new SetConstructor<string>()
      for (let index = 0; index < values.length; index++)
        apply(setAdd, result, [values[index]])
      return result
    },
  }
  property(methods.getFormat, 'name', 'get format', false, false)
  const descriptor = create(null)
  descriptor.get = methods.getFormat
  descriptor.enumerable = false
  descriptor.configurable = true
  define(prototype, 'format', descriptor)
  const prototypeMethods = [
    'formatToParts',
    'formatRange',
    'formatRangeToParts',
    'resolvedOptions',
  ] as const
  for (let index = 0; index < prototypeMethods.length; index++) {
    const name = prototypeMethods[index]
    property(prototype, name, methods[name])
  }
  const constructorMethods = [
    'supportedLocalesOf',
    '__addLocaleData',
    '__addUnitData',
    'getDefaultLocale',
  ] as const
  for (let index = 0; index < constructorMethods.length; index++) {
    const name = constructorMethods[index]
    property(NumberFormat, name, methods[name])
  }
  const available = create(null)
  available.get = methods.getAvailableLocales
  available.configurable = true
  define(NumberFormat, 'availableLocales', available)
  // ECMA-402 §16.3.7 https://tc39.es/ecma402/#sec-intl.numberformat.prototype-%symbol.tostringtag%
  property(prototype, Symbol.toStringTag, 'Intl.NumberFormat', false, false)
  property(NumberFormat, 'polyfilled', true)
  // ECMA-402 §16.2.1 fixes the constructor's prototype property.
  // https://tc39.es/ecma402/#sec-intl.numberformat.prototype
  const prototypeDescriptor = create(null)
  prototypeDescriptor.writable = false
  define(NumberFormat, 'prototype', prototypeDescriptor)
  // ECMA-402 §8.2.7 exposes %Intl.NumberFormat% on Intl.
  // https://tc39.es/ecma402/#sec-intl.numberformat-intro
  property(intl, 'NumberFormat', NumberFormat)
  function toLocaleNumber(
    value: number | bigint,
    locales: unknown,
    optionsInput: unknown
  ): string {
    if (
      optionsInput === undefined &&
      (locales === undefined || typeof locales === 'string')
    ) {
      const key =
        locales === undefined ? '\x01' : (canonicalCache[locales] ?? locales)
      const cached = defaultHandleCache[key]
      if (cached !== undefined) return formatNumber(cached, value)
      const formatter = initialize(create(prototype), locales, undefined)
      return formatNumber(state(formatter).handle, value)
    }
    const formatter = initialize(create(prototype), locales, optionsInput)
    return formatNumber(state(formatter).handle, value)
  }
  const numberMethods = {
    // ECMA-402 §20.2.1 steps 1–3 validate the receiver, then call FormatNumeric.
    // https://tc39.es/ecma402/#sup-number.prototype.tolocalestring
    toLocaleString(this: unknown) {
      const value = apply(numberValueOf, this, [])
      return toLocaleNumber(value, arguments[0], arguments[1])
    },
  }
  const bigIntMethods = {
    // ECMA-402 §20.3.1 steps 1–3 format the BigInt mathematical value exactly.
    // https://tc39.es/ecma402/#sup-bigint.prototype.tolocalestring
    toLocaleString(this: unknown) {
      const value = apply(bigIntValueOf!, this, []) as bigint
      return toLocaleNumber(value, arguments[0], arguments[1])
    },
  }
  property(Number.prototype, 'toLocaleString', numberMethods.toLocaleString)
  if (bigIntPrototype) {
    property(bigIntPrototype, 'toLocaleString', bigIntMethods.toLocaleString)
  }
})
