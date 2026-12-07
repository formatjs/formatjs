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
  nativeCreateDefault: (locales: string | string[]) => object | number
  nativeResolveTyped: (
    locales: string | string[],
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
    ) => object
  ) => object | number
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
    nativeCreateDefault,
    nativeResolveTyped,
    nativeCreateTyped,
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
  const objectKeys = Object.keys
  const setPrototypeOf = Object.setPrototypeOf
  const object = Object
  const objectPrototype = Object.prototype
  const isPrototypeOf = Object.prototype.isPrototypeOf
  const floor = Math.floor
  const parse = JSON.parse
  const stringify = JSON.stringify
  const charCodeAt = String.prototype.charCodeAt
  const upper = String.prototype.toUpperCase
  const indexOf = String.prototype.indexOf
  const slice = String.prototype.slice
  const numberValueOf = Number.prototype.valueOf
  const bigIntPrototype =
    typeof BigInt === 'function' ? BigInt.prototype : undefined
  const bigIntValueOf = bigIntPrototype?.valueOf
  const ProxyConstructor = Proxy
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
  function optionIndex(
    opts: any,
    name: string,
    values: readonly string[],
    fallback: number
  ): number {
    const raw = opts[name]
    if (raw === undefined) return fallback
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
    const position = apply(indexOf, unit, ['-per-']) as number
    return (
      position >= 0 &&
      table[apply(slice, unit, [0, position])] === true &&
      table[apply(slice, unit, [position + 5])] === true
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
  let cacheEpoch = 0
  function invalidateCache(): void {
    cacheEpoch++
    localeNumberCache.clear()
  }
  function cacheSet(key: string, handle: object): void {
    if (localeNumberCache.size >= LOCALE_NUMBER_CACHE_LIMIT) {
      const oldest = localeNumberCache.keys().next().value
      if (oldest !== undefined) localeNumberCache.delete(oldest)
    }
    localeNumberCache.set(key, handle)
  }
  function resolveSeed(
    locales: string | string[],
    lookup: boolean,
    numberingSystem: string | undefined
  ): object {
    const resolved = nativeResolveTyped(locales, lookup, numberingSystem)
    if (typeof resolved === 'number') decoded(resolved)
    return resolved as object
  }
  function initialize(
    locales: unknown,
    optionsInput: unknown,
    newTarget: any,
    cacheable?: boolean
  ): object {
    const startEpoch = cacheEpoch
    // ECMA-402 §16.1.1: allocate before locale and option coercion.
    // The construct trap prevents Hermes from reading the prototype twice.
    // https://tc39.es/ecma402/#sec-intl.numberformat
    const requestedPrototype = newTarget.prototype
    const receiver = create(
      isObject(requestedPrototype) ? requestedPrototype : prototype
    )
    const canonicalLocales = canonicalize(locales) as string[]
    const localeArg: string | string[] =
      canonicalLocales.length === 1 ? canonicalLocales[0] : canonicalLocales
    if (optionsInput === undefined) {
      const result = nativeCreateDefault(localeArg)
      if (typeof result === 'number') decoded(result)
      const value: State = {handle: result as object, bound: undefined}
      slots.set(receiver, value)
      return receiver
    }
    const opts = options(optionsInput)
    const lookup =
      optionIndex(opts, 'localeMatcher', LOCALE_MATCHER_VALUES, 0) === 1
    const numberingSystem = option(
      opts,
      'numberingSystem',
      undefined,
      undefined
    )
    if (numberingSystem !== undefined && !unicodeType(numberingSystem))
      throw new BadOption('Invalid numberingSystem')
    let seed: object | undefined =
      cacheable && localeNumberCache.size > 0
        ? undefined
        : resolveSeed(localeArg, lookup, numberingSystem)
    // ECMA-402 §16.1.3 reads style, currency, and unit options in order.
    // https://tc39.es/ecma402/#sec-setnumberformatunitoptions
    const style = optionIndex(opts, 'style', STYLE_VALUES, 0)
    let currency = option(opts, 'currency', undefined, undefined)
    // ECMA-402 §6.3.1 requires exactly three ASCII letters.
    // https://tc39.es/ecma402/#sec-iswellformedcurrencycode
    if (currency !== undefined) {
      if (currency.length !== 3) throw new BadOption('Invalid currency')
      for (let index = 0; index < 3; index++) {
        const code = apply(charCodeAt, currency, [index]) as number
        if (!((code >= 65 && code <= 90) || (code >= 97 && code <= 122)))
          throw new BadOption('Invalid currency')
      }
      currency = apply(upper, currency, []) as string
    }
    if (style === 2 && currency === undefined)
      throw new BadReceiver('currency must be defined')
    const currencyDisplay = optionIndex(
      opts,
      'currencyDisplay',
      CURRENCY_DISPLAY_VALUES,
      0
    )
    const currencySign = optionIndex(
      opts,
      'currencySign',
      CURRENCY_SIGN_VALUES,
      0
    )
    const unit = option(opts, 'unit', undefined, undefined)
    if (unit !== undefined && !validUnit(unit))
      throw new BadOption('Invalid unit')
    if (style === 3 && unit === undefined)
      throw new BadReceiver('unit must be defined')
    const unitDisplay = optionIndex(opts, 'unitDisplay', UNIT_DISPLAY_VALUES, 0)
    const notation = optionIndex(opts, 'notation', NOTATION_VALUES, 0)
    // ECMA-402 §16.1.2 reads precision values, then coerces active branches.
    // https://tc39.es/ecma402/#sec-setnumberformatdigitoptions
    const minInt = number(opts.minimumIntegerDigits, 1, 21, 1)
    const minFraction = opts.minimumFractionDigits,
      maxFraction = opts.maximumFractionDigits
    const minSignificant = opts.minimumSignificantDigits,
      maxSignificant = opts.maximumSignificantDigits
    const increment = number(opts.roundingIncrement, 1, 5000, 1)!
    if (increment !== 1) {
      let valid = false
      for (let index = 0; index < INCREMENTS.length; index++)
        if (increment === INCREMENTS[index]) {
          valid = true
          break
        }
      if (!valid) throw new BadOption('Invalid roundingIncrement')
    }
    const roundingMode = optionIndex(
      opts,
      'roundingMode',
      ROUNDING_MODE_VALUES,
      0
    )
    const priority = optionIndex(
      opts,
      'roundingPriority',
      ROUNDING_PRIORITY_VALUES,
      0
    )
    const trailingZeroDisplay = optionIndex(
      opts,
      'trailingZeroDisplay',
      TRAILING_ZERO_VALUES,
      0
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
      minFrac = number(minFraction, 0, 100, undefined)
      maxFrac = number(maxFraction, 0, 100, undefined)
    }
    // Resolve precision/defaults and reject increment conflicts before the next Get.
    let resolvedMinFrac: number | undefined
    let resolvedMaxFrac: number | undefined
    if (needFraction) {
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
    const compactDisplay = optionIndex(
      opts,
      'compactDisplay',
      COMPACT_DISPLAY_VALUES,
      0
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
    const signDisplay = optionIndex(opts, 'signDisplay', SIGN_DISPLAY_VALUES, 0)
    // ECMA-402 §16.4: the handle owns resolved state and the wrapper caches [[BoundFormat]].
    // https://tc39.es/ecma402/#sec-properties-of-intl-numberformat-instances
    let handle: object
    if (cacheable && cacheEpoch === startEpoch) {
      const key =
        '\x02' +
        (typeof localeArg === 'string' ? localeArg : tags(canonicalLocales)) +
        '|' +
        (lookup ? 1 : 0) +
        '|' +
        (numberingSystem ?? '') +
        '|' +
        style +
        '|' +
        (currency ?? '') +
        '|' +
        currencyDisplay +
        '|' +
        currencySign +
        '|' +
        (unit ?? '') +
        '|' +
        unitDisplay +
        '|' +
        notation +
        '|' +
        compactDisplay +
        '|' +
        useGrouping +
        '|' +
        signDisplay +
        '|' +
        roundingMode +
        '|' +
        priority +
        '|' +
        trailingZeroDisplay +
        '|' +
        (minInt ?? '') +
        '|' +
        (minFrac ?? '') +
        '|' +
        (maxFrac ?? '') +
        '|' +
        (minSig ?? '') +
        '|' +
        (maxSig ?? '') +
        '|' +
        increment
      const cached = localeNumberCache.get(key)
      if (cached !== undefined) {
        handle = cached
      } else {
        if (seed === undefined)
          seed = resolveSeed(localeArg, lookup, numberingSystem)
        const created = nativeCreateTyped(
          seed,
          style,
          currency,
          currencyDisplay,
          currencySign,
          unit,
          unitDisplay,
          notation,
          compactDisplay,
          useGrouping,
          signDisplay,
          roundingMode,
          priority,
          trailingZeroDisplay,
          minInt,
          minFrac,
          maxFrac,
          minSig,
          maxSig,
          increment
        )
        if (typeof created === 'number') decoded(created)
        handle = created as object
        if (cacheEpoch === startEpoch) cacheSet(key, handle)
      }
    } else {
      if (seed === undefined)
        seed = resolveSeed(localeArg, lookup, numberingSystem)
      const created = nativeCreateTyped(
        seed,
        style,
        currency,
        currencyDisplay,
        currencySign,
        unit,
        unitDisplay,
        notation,
        compactDisplay,
        useGrouping,
        signDisplay,
        roundingMode,
        priority,
        trailingZeroDisplay,
        minInt,
        minFrac,
        maxFrac,
        minSig,
        maxSig,
        increment
      )
      if (typeof created === 'number') decoded(created)
      handle = created as object
    }
    const value: State = {handle, bound: undefined}
    slots.set(receiver, value)
    return receiver
  }
  // ECMA-402 §16.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-intl-numberformat-constructor
  let NumberFormat: any = function (
    this: any,
    locales: unknown = undefined,
    optionsInput: unknown = undefined
  ): object {
    const receiver = initialize(locales, optionsInput, NumberFormat)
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
  NumberFormat = new ProxyConstructor(NumberFormat, {
    // The private proxy handler has no inherited traps.
    // https://tc39.es/ecma262/#sec-proxy-object-internal-methods-and-internal-slots-get-p-receiver
    __proto__: null,
    construct(_target, args, newTarget): object {
      return initialize(
        args.length > 0 ? args[0] : undefined,
        args.length > 1 ? args[1] : undefined,
        newTarget
      )
    },
  } as ProxyHandler<Function>)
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
  function buildResolved(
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
  ): object {
    if (
      minFrac >= 0 &&
      maxFrac >= 0 &&
      minSig < 0 &&
      maxSig < 0 &&
      compactDisplay === 0
    ) {
      if (style === 0 || style === 1) {
        return {
          locale,
          numberingSystem,
          style: RESOLVED_STYLE[style],
          minimumIntegerDigits: minInt,
          minimumFractionDigits: minFrac,
          maximumFractionDigits: maxFrac,
          useGrouping: RESOLVED_USE_GROUPING[useGrouping],
          notation: RESOLVED_NOTATION[notation],
          signDisplay: RESOLVED_SIGN_DISPLAY[signDisplay],
          roundingIncrement,
          roundingMode: RESOLVED_ROUNDING_MODE[roundingMode],
          roundingPriority: RESOLVED_ROUNDING_PRIORITY[roundingPriority],
          trailingZeroDisplay: RESOLVED_TRAILING_ZERO[trailingZeroDisplay],
        }
      }
      if (style === 3 && unit !== undefined && unitDisplay > 0) {
        return {
          locale,
          numberingSystem,
          style: 'unit',
          unit,
          unitDisplay: RESOLVED_UNIT_DISPLAY[unitDisplay],
          minimumIntegerDigits: minInt,
          minimumFractionDigits: minFrac,
          maximumFractionDigits: maxFrac,
          useGrouping: RESOLVED_USE_GROUPING[useGrouping],
          notation: RESOLVED_NOTATION[notation],
          signDisplay: RESOLVED_SIGN_DISPLAY[signDisplay],
          roundingIncrement,
          roundingMode: RESOLVED_ROUNDING_MODE[roundingMode],
          roundingPriority: RESOLVED_ROUNDING_PRIORITY[roundingPriority],
          trailingZeroDisplay: RESOLVED_TRAILING_ZERO[trailingZeroDisplay],
        }
      }
      if (
        style === 2 &&
        currency !== undefined &&
        currencyDisplay > 0 &&
        currencySign > 0
      ) {
        return {
          locale,
          numberingSystem,
          style: 'currency',
          currency,
          currencyDisplay: RESOLVED_CURRENCY_DISPLAY[currencyDisplay],
          currencySign: RESOLVED_CURRENCY_SIGN[currencySign],
          minimumIntegerDigits: minInt,
          minimumFractionDigits: minFrac,
          maximumFractionDigits: maxFrac,
          useGrouping: RESOLVED_USE_GROUPING[useGrouping],
          notation: RESOLVED_NOTATION[notation],
          signDisplay: RESOLVED_SIGN_DISPLAY[signDisplay],
          roundingIncrement,
          roundingMode: RESOLVED_ROUNDING_MODE[roundingMode],
          roundingPriority: RESOLVED_ROUNDING_PRIORITY[roundingPriority],
          trailingZeroDisplay: RESOLVED_TRAILING_ZERO[trailingZeroDisplay],
        }
      }
    }
    // Use a null-prototype object while assigning so Object.prototype setters
    // cannot fire, then attach Object.prototype once at the end.
    const result: Record<string, unknown> = create(null)
    result.locale = locale
    result.numberingSystem = numberingSystem
    result.style = RESOLVED_STYLE[style]
    if (currency !== undefined) result.currency = currency
    if (currencyDisplay > 0)
      result.currencyDisplay = RESOLVED_CURRENCY_DISPLAY[currencyDisplay]
    if (currencySign > 0)
      result.currencySign = RESOLVED_CURRENCY_SIGN[currencySign]
    if (unit !== undefined) result.unit = unit
    if (unitDisplay > 0) result.unitDisplay = RESOLVED_UNIT_DISPLAY[unitDisplay]
    result.minimumIntegerDigits = minInt
    if (minFrac >= 0) result.minimumFractionDigits = minFrac
    if (maxFrac >= 0) result.maximumFractionDigits = maxFrac
    if (minSig >= 0) result.minimumSignificantDigits = minSig
    if (maxSig >= 0) result.maximumSignificantDigits = maxSig
    result.useGrouping = RESOLVED_USE_GROUPING[useGrouping]
    result.notation = RESOLVED_NOTATION[notation]
    if (compactDisplay > 0)
      result.compactDisplay = RESOLVED_COMPACT_DISPLAY[compactDisplay]
    result.signDisplay = RESOLVED_SIGN_DISPLAY[signDisplay]
    result.roundingIncrement = roundingIncrement
    result.roundingMode = RESOLVED_ROUNDING_MODE[roundingMode]
    result.roundingPriority = RESOLVED_ROUNDING_PRIORITY[roundingPriority]
    result.trailingZeroDisplay = RESOLVED_TRAILING_ZERO[trailingZeroDisplay]
    return setPrototypeOf(result, objectPrototype)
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
      const result = nativeResolvedOptions(value.handle, buildResolved)
      if (typeof result === 'number') decoded(result)
      return result as object
    },
    // ECMA-402 §16.3.3 validates the receiver and caches the bound formatter.
    // https://tc39.es/ecma402/#sec-intl.numberformat.prototype.format
    getFormat(this: unknown): (value: unknown) => string {
      const value = slots.get(this as object) ?? unwrapSlow(this)
      let bound = value.bound
      if (bound === undefined) {
        const handle = value.handle
        bound = (input: unknown): string => {
          if (typeof input === 'number') {
            const result = nativeFormatNumber(handle, input)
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
        const status = nativeLoad(pack)
        if (status !== 0) decoded(status)
      }
      invalidateCache()
    },
    __addUnitData(locale: unknown, data: unknown): void {
      if (typeof locale !== 'string' || typeof data !== 'string')
        throw new BadReceiver('Expected locale and unit JSON strings')
      const status = nativeUnits(
        '{"locale":' + quote(locale) + ',"data":' + data + '}'
      )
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
      const key = locales === undefined ? '\x01' : locales
      const cached = localeNumberCache.get(key)
      if (cached !== undefined) return formatNumber(cached, value)
      const formatter = initialize(locales, undefined, NumberFormat)
      const handle = state(formatter).handle
      cacheSet(key, handle)
      return formatNumber(handle, value)
    }
    const formatter = initialize(locales, optionsInput, NumberFormat, true)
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
