// eslint-disable-next-line no-unused-expressions -- Hermes evaluates this factory.
;(function (native: {
  fallbackSymbol: symbol
  nativeLoad: (kind: number, pack: string) => number
  nativeInfo: () => string | number
  nativeCalendars: () => string | number
  nativeDefaultZone: (zone: string) => number
  nativeHasZone: (zone: string) => boolean | number
  nativeLoadCalendar: (pack: string) => number
  nativeCalendar: (
    name: string,
    callback: (milliseconds: number) => string
  ) => number
  nativeSupported: (request: string) => string | number
  nativeReleaseConstruction: (handle: object) => void
  nativeQuery: (handle: object, request: string) => string | number
  nativeFormatNumber: (handle: object, value: number) => string | number
  nativeCreateDefault: (
    locales: string | string[] | undefined,
    dateLocale: number
  ) => object | number
  nativeBeginResolve: (
    locales: string | string[] | undefined,
    localeMatcher: number,
    calendar: string | undefined,
    numberingSystem: string | undefined,
    hour12: number,
    hourCycle: number
  ) => object | number
  nativeZoneTyped: (handle: object, zone: string | undefined) => number
  nativeCaptureAndCreate: (
    handle: object,
    weekday: number,
    era: number,
    year: number,
    month: number,
    day: number,
    dayPeriod: number,
    hour: number,
    minute: number,
    second: number,
    fractionalSecondDigits: number,
    timeZoneName: number,
    formatMatcher: number,
    dateStyle: number,
    timeStyle: number,
    zonedLocale: number,
    dateLocale: number
  ) => object | number
  nativeFormatToPartsNumber: (
    handle: object,
    value: number
  ) => object[] | number
  nativeFormatRangeNumbers: (
    handle: object,
    first: number,
    second: number
  ) => string | number
  nativeFormatRangeToPartsNumbers: (
    handle: object,
    first: number,
    second: number
  ) => object[] | number
  nativeResolvedOptions: (
    handle: object,
    builder: (
      locale: string,
      calendar: string,
      numberingSystem: string,
      timeZone: string,
      hourCycle: number,
      hour12: number,
      weekday: number,
      era: number,
      year: number,
      month: number,
      day: number,
      dayPeriod: number,
      hour: number,
      minute: number,
      second: number,
      fractionalSecondDigits: number,
      timeZoneName: number,
      dateStyle: number,
      timeStyle: number
    ) => object
  ) => object | number
  nativeSupportedTyped: (
    locales: string[] | undefined,
    lookup: boolean
  ) => string[] | number
  nativeCreateTypedFull: (
    locales: string | string[] | undefined,
    resolvePacked: number,
    calendar: string | undefined,
    numberingSystem: string | undefined,
    timeZone: string | undefined,
    compLo: number,
    compHi: number,
    createPacked: number
  ) => object | number
  nativeBindFormat: (handle: object) => (value: number) => string | number
}) {
  'use strict'
  const {
    fallbackSymbol,
    nativeLoad,
    nativeInfo,
    nativeCalendars,
    nativeDefaultZone,
    nativeHasZone,
    nativeLoadCalendar,
    nativeCalendar,
    nativeReleaseConstruction,
    nativeQuery,
    nativeFormatNumber,
    nativeCreateDefault,
    nativeBeginResolve,
    nativeZoneTyped,
    nativeCaptureAndCreate,
    nativeCreateTypedFull,
    nativeBindFormat,
    nativeFormatToPartsNumber,
    nativeFormatRangeNumbers,
    nativeFormatRangeToPartsNumbers,
    nativeResolvedOptions,
    nativeSupportedTyped,
  } = native
  const apply = Reflect.apply,
    create = Object.create,
    define = Object.defineProperty,
    getPrototypeOf = Object.getPrototypeOf,
    descriptor = Object.getOwnPropertyDescriptor,
    assign = Object.assign,
    object = Object,
    objectPrototype = Object.prototype,
    string = String,
    bigInt = BigInt,
    symbolFor = Symbol.for,
    floor = Math.floor,
    parse = JSON.parse,
    stringify = JSON.stringify,
    charCodeAt = String.prototype.charCodeAt,
    isPrototypeOf = Object.prototype.isPrototypeOf,
    getSlot = WeakMap.prototype.get,
    setSlot = WeakMap.prototype.set,
    setAdd = Set.prototype.add,
    SetConstructor = Set,
    BadReceiver = TypeError,
    BadOption = RangeError,
    dateGetTime = Date.prototype.getTime,
    dateNow = Date.now
  const root = globalThis as any
  const intl = root.Intl || (root.Intl = {})
  const hostTimeZoneProvider = (() => {
    try {
      const Constructor = intl.DateTimeFormat
      if (typeof Constructor !== 'function' || Constructor.polyfilled) return
      const resolvedOptions = Constructor.prototype?.resolvedOptions
      if (typeof resolvedOptions === 'function')
        return {Constructor, resolvedOptions}
    } catch {
      // A partial host Intl can fail before the time-zone query.
    }
  })()
  let hostZoneChecked = false
  let lastHostZone: string | undefined
  const LOCALE_DATE_CACHE_LIMIT = 64
  const localeDateCache = new Map<string, Slot>()
  const CANONICAL_LOCALE_CACHE_LIMIT = 128
  const canonicalLocaleCache = new Map<string, string>()
  define(canonicalLocaleCache, 'get', {
    value: Map.prototype.get,
    writable: false,
    enumerable: false,
    configurable: false,
  })
  define(canonicalLocaleCache, 'set', {
    value: Map.prototype.set,
    writable: false,
    enumerable: false,
    configurable: false,
  })
  const VALID_ZONE_CACHE_LIMIT = 128
  const validZones = new Set<string>()
  define(validZones, 'has', {
    value: Set.prototype.has,
    writable: false,
    enumerable: false,
    configurable: false,
  })
  define(validZones, 'add', {
    value: setAdd,
    writable: false,
    enumerable: false,
    configurable: false,
  })
  define(validZones, 'clear', {
    value: Set.prototype.clear,
    writable: false,
    enumerable: false,
    configurable: false,
  })
  let resolvedOnce = false
  let hasTemporalReaders = false
  let fastInitDepth = 0
  let deferredLoads: Array<() => void> | undefined
  function flushDeferredLoads(): void {
    const queue = deferredLoads
    deferredLoads = undefined
    if (queue !== undefined) {
      for (let index = 0; index < queue.length; index++) queue[index]()
    }
  }
  const DEFAULT_HANDLE_CACHE_LIMIT = 32
  let defaultNoArgHandle: object | undefined
  let defaultHandleCache: Record<string, object> = create(null)
  let defaultHandleCacheSize = 0
  const CTOR_HANDLE_CACHE_LIMIT = 64
  let ctorHandleCache: Record<string, object> = create(null)
  let ctorHandleCacheSize = 0
  let cacheEpoch = 0
  function invalidateCache(): void {
    cacheEpoch++
    localeDateCache.clear()
    validZones.clear()
    defaultNoArgHandle = undefined
    defaultHandleCache = create(null)
    defaultHandleCacheSize = 0
    ctorHandleCache = create(null)
    ctorHandleCacheSize = 0
  }
  function rememberValidZone(zone: string): void {
    if (validZones.size < VALID_ZONE_CACHE_LIMIT) validZones.add(zone)
  }
  function cacheSet(key: string, value: Slot): void {
    if (localeDateCache.size >= LOCALE_DATE_CACHE_LIMIT) {
      const oldest = localeDateCache.keys().next().value
      if (oldest !== undefined) localeDateCache.delete(oldest)
    }
    localeDateCache.set(key, value)
  }
  const canonicalize = intl.getCanonicalLocales
  if (typeof canonicalize !== 'function')
    throw new BadReceiver(
      'Install Intl.getCanonicalLocales before DateTimeFormat'
    )
  // ECMA-402 §11.4: the handle owns formatter state and the wrapper holds [[BoundFormat]].
  // https://tc39.es/ecma402/#sec-properties-of-intl-datetimeformat-instances
  type Slot = {
    handle: object
    callbacks: object
    bound: ((value?: unknown) => string) | undefined
    resolved?: () => object
  }
  const resolvedCache = new WeakMap<object, () => object>()
  const resolvedGetDesc = create(null)
  resolvedGetDesc.value = getSlot
  resolvedGetDesc.writable = false
  resolvedGetDesc.enumerable = false
  resolvedGetDesc.configurable = false
  define(resolvedCache, 'get', resolvedGetDesc)
  const resolvedSetDesc = create(null)
  resolvedSetDesc.value = setSlot
  resolvedSetDesc.writable = false
  resolvedSetDesc.enumerable = false
  resolvedSetDesc.configurable = false
  define(resolvedCache, 'set', resolvedSetDesc)
  const slots = new WeakMap<object, Slot>()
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
  const callbacks = create(null)
  const readers: {kind: string; read: Function}[] = []
  const namespaces = new WeakSet<object>()
  const hasNamespace = WeakSet.prototype.has,
    addNamespace = WeakSet.prototype.add
  const kinds = [
    'PlainDate',
    'PlainYearMonth',
    'PlainMonthDay',
    'PlainTime',
    'PlainDateTime',
    'Instant',
    'ZonedDateTime',
  ]
  function addTemporalNamespace(temporal: any): void {
    if (
      temporal === null ||
      (typeof temporal !== 'object' && typeof temporal !== 'function') ||
      apply(hasNamespace, namespaces, [temporal])
    )
      return
    for (let index = 0; index < kinds.length; index++) {
      const kind = kinds[index]
      const prototype = temporal[kind]?.prototype
      if (!prototype) continue
      const reader = descriptor(
        prototype,
        kind === 'Instant' || kind === 'ZonedDateTime'
          ? 'epochNanoseconds'
          : 'toString'
      )
      const read =
        kind === 'Instant' || kind === 'ZonedDateTime'
          ? reader?.get
          : reader?.value
      if (typeof read === 'function') {
        readers[readers.length] = {kind, read}
        hasTemporalReaders = true
      }
    }
    apply(addNamespace, namespaces, [temporal])
  }
  addTemporalNamespace(root.Temporal)
  const plainOptions = create(null)
  plainOptions.calendarName = 'always'
  function property(
    target: object,
    key: PropertyKey,
    value: unknown,
    writable = true,
    enumerable = false
  ): void {
    const attributes = create(null)
    attributes.value = value
    attributes.writable = writable
    attributes.configurable = true
    attributes.enumerable = enumerable
    define(target, key, attributes)
  }
  function checked(status: number): void {
    if (status === 4)
      throw new BadReceiver('Invalid Intl.DateTimeFormat value or options')
    if (status !== 0)
      throw new BadOption('Invalid Intl.DateTimeFormat value, options or data')
  }
  function decoded(value: string | number): any {
    if (typeof value === 'number') checked(value)
    return parse(value as string)
  }
  function handle(value: object | number): object {
    if (typeof value === 'number') {
      checked(value)
      throw new BadReceiver('Missing native formatter')
    }
    return value
  }
  function quote(value: string): string {
    return stringify(value)!
  }
  function record(value: any, keys: readonly string[]): string {
    let result = '{',
      separator = ''
    for (let index = 0; index < keys.length; index++) {
      const key = keys[index],
        item = value[key]
      if (item === undefined) continue
      result +=
        separator +
        quote(key) +
        ':' +
        (typeof item === 'string' ? quote(item) : `${item}`)
      separator = ','
    }
    return result + '}'
  }
  // ECMA-402 §9.2.10 defaults undefined to an empty null-prototype object.
  // https://tc39.es/ecma402/#sec-coerceoptionstoobject
  function options(value: unknown): any {
    if (value === undefined) return create(null)
    if (value === null) throw new BadReceiver('Options cannot be null')
    return object(value)
  }
  // ECMA-402 §20.4.1–3.
  // https://tc39.es/ecma402/#sup-properties-of-the-date-prototype-object
  function localDate(
    receiver: unknown,
    locales: unknown,
    optionsInput: unknown,
    mode: 'all' | 'date' | 'time'
  ): string {
    const milliseconds = apply(dateGetTime, receiver, []) as number
    if (milliseconds !== milliseconds) return 'Invalid Date'
    if (
      optionsInput === undefined &&
      (locales === undefined || typeof locales === 'string')
    ) {
      const key = mode + '\0' + (locales === undefined ? '\x01' : locales)
      const cached = localeDateCache.get(key)
      if (cached !== undefined) return formatNumberDirect(cached, milliseconds)
      const formatter = initialize(
        create(prototype),
        locales,
        undefined,
        undefined,
        mode
      )
      const state = slot(formatter)
      cacheSet(key, state)
      return formatNumberDirect(state, milliseconds)
    }
    const formatter = initialize(
      create(prototype),
      locales,
      optionsInput,
      undefined,
      mode,
      true
    )
    return formatNumberDirect(slot(formatter), milliseconds)
  }
  // ECMA-402 §9.2.11 uses GetOption for string fields and their defaults.
  // https://tc39.es/ecma402/#sec-getoption
  function option(
    value: any,
    key: string,
    choices?: readonly string[],
    fallback?: string
  ): string | undefined {
    const item = value[key]
    if (item === undefined) return fallback
    const text = `${item}`
    if (choices === undefined) return text
    for (let index = 0; index < choices.length; index++)
      if (choices[index] === text) return text
    throw new BadOption('Invalid Intl.DateTimeFormat option: ' + key)
  }
  function matchOptionCode(
    item: unknown,
    key: string,
    choices: readonly string[]
  ): number {
    const text = `${item}`
    for (let index = 0; index < choices.length; index++)
      if (choices[index] === text) return index + 1
    throw new BadOption('Invalid Intl.DateTimeFormat option: ' + key)
  }
  function optionCode(
    value: any,
    key: string,
    choices: readonly string[],
    fallback = 0
  ): number {
    const item = value[key]
    if (item === undefined) return fallback
    return matchOptionCode(item, key, choices)
  }
  function dateLocaleCode(mode?: 'all' | 'date' | 'time'): number {
    if (mode === 'all') return 1
    if (mode === 'date') return 2
    if (mode === 'time') return 3
    return 0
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
  // The constructor's prototype is fixed. Walk the receiver's prototype chain
  // without consulting Symbol.hasInstance.
  // https://tc39.es/ecma262/#sec-ordinaryhasinstance
  function hasDateTimeFormatPrototype(receiver: unknown): boolean {
    return apply(isPrototypeOf, prototype, [receiver])
  }
  // ECMA-402 §11.5.13 unwraps only format and resolvedOptions.
  // https://tc39.es/ecma402/#sec-unwrapdatetimeformat
  function unwrapSlow(receiver: unknown): Slot {
    if (hasDateTimeFormatPrototype(receiver)) {
      return slot((receiver as Record<symbol, unknown>)[fallbackSymbol])
    }
    return slot(receiver)
  }
  // ECMA-402 §11.1.2 step 18 reads the host's zone for omitted options.
  // https://tc39.es/ecma402/#sec-createdatetimeformat
  function updateHostTimeZone(): void {
    hostZoneChecked = true
    if (!hostTimeZoneProvider) return
    const {Constructor, resolvedOptions} = hostTimeZoneProvider
    let zone: string | undefined
    try {
      const resolved = apply(resolvedOptions, new Constructor(), [])
      // ECMA-402 §11.3.2 step 5 creates an own data property for the zone.
      // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
      const field = descriptor(resolved, 'timeZone')
      const value = field && descriptor(field, 'value')?.value
      if (typeof value === 'string') zone = value
    } catch {
      // A partial host Intl may not supply a timezone.
    }
    if (zone === lastHostZone) return
    checked(nativeDefaultZone('{"hostTimeZone":' + quote(zone ?? '') + '}'))
    lastHostZone = zone
    invalidateCache()
  }
  function ensureHostTimeZone(): void {
    if (!hostZoneChecked) updateHostTimeZone()
  }
  function slot(receiver: unknown): Slot {
    const value = slots.get(receiver as object)
    if (!value)
      throw new BadReceiver('Incompatible Intl.DateTimeFormat receiver')
    return value
  }
  function value(input: unknown, allowNow: boolean): string {
    // ECMA-402 §11.3.3 step 4.a.i and §11.3.6 step 3.a call %Date.now%.
    // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.format
    // https://tc39.es/ecma402/#sec-Intl.DateTimeFormat.prototype.formatToParts
    if (input === undefined && allowNow) input = dateNow()
    if (input !== null && typeof input === 'object' && readers.length) {
      let isDate = false
      try {
        apply(dateGetTime, input, [])
        isDate = true
      } catch {
        /* Intrinsic brand check. */
      }
      if (!isDate) {
        for (let index = 0; index < readers.length; index++) {
          const {kind, read} = readers[index]
          let result: unknown
          try {
            result = apply(read, input, [plainOptions])
          } catch {
            continue
          }
          if (kind === 'ZonedDateTime') return '{"type":"zoned"}'
          if (kind === 'Instant')
            return (
              '{"type":"epoch","kind":"Instant","value":' +
              quote(`${result}`) +
              '}'
            )
          return (
            '{"type":"plain","kind":' +
            quote(kind) +
            ',"iso":' +
            quote(`${result}`) +
            '}'
          )
        }
      }
    }
    const number = +(input as any)
    return (
      '{"type":"number","value":' +
      quote(number === 0 && 1 / number === -Infinity ? '-0' : `${number}`) +
      '}'
    )
  }
  function isTemporalCandidate(input: unknown): boolean {
    if (input === null || typeof input !== 'object' || !readers.length)
      return false
    try {
      apply(dateGetTime, input, [])
      return false
    } catch {
      /* Intrinsic brand check. */
      return true
    }
  }
  function formatNumberDirect(state: Slot, ms: number): string {
    const result = nativeFormatNumber(state.handle, ms)
    if (typeof result === 'number') checked(result)
    return result as string
  }
  function formatToPartsNumberDirect(state: Slot, ms: number): object[] {
    const result = nativeFormatToPartsNumber(state.handle, ms)
    if (typeof result === 'number') checked(result)
    return result as object[]
  }
  function formatToPartsSingle(state: Slot, input: unknown): object[] {
    if (typeof input === 'number')
      return formatToPartsNumberDirect(state, input)
    if (input === undefined) return formatToPartsNumberDirect(state, dateNow())
    if (readers.length !== 0 && isTemporalCandidate(input))
      return single(state, input, 'parts')
    return formatToPartsNumberDirect(state, +(input as any))
  }
  function single(state: Slot, input: unknown, operation: string): any {
    const request =
      '{"op":' + quote(operation) + ',"value":' + value(input, true) + '}'
    return decoded(nativeQuery(state.handle, request))
  }
  function range(
    receiver: unknown,
    first: unknown,
    second: unknown,
    operation: string
  ): any {
    // ECMA-402 §§11.3.4–5 steps 2–5 check both arguments before coercion.
    // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatRange
    // https://tc39.es/ecma402/#sec-Intl.DateTimeFormat.prototype.formatRangeToParts
    const state = slot(receiver)
    if (first === undefined || second === undefined)
      throw new BadReceiver('startDate/endDate cannot be undefined')
    // Both coercions finish before Rust applies TimeClip in §11.5.8 steps 1–4.
    // https://tc39.es/ecma402/#sec-partitiondatetimerangepattern
    const firstValue = value(first, false),
      secondValue = value(second, false)
    return decoded(
      nativeQuery(
        state.handle,
        '{"op":' +
          quote(operation) +
          ',"first":' +
          firstValue +
          ',"second":' +
          secondValue +
          '}'
      )
    )
  }
  function formatRangeToPartsDirect(
    receiver: unknown,
    first: unknown,
    second: unknown
  ): object[] {
    const state = slot(receiver)
    if (first === undefined || second === undefined)
      throw new BadReceiver('startDate/endDate cannot be undefined')
    if (isTemporalCandidate(first) || isTemporalCandidate(second))
      return range(receiver, first, second, 'rangeParts')
    const firstMs = +(first as any),
      secondMs = +(second as any)
    const result = nativeFormatRangeToPartsNumbers(
      state.handle,
      firstMs,
      secondMs
    )
    if (typeof result === 'number') checked(result)
    return result as object[]
  }
  const localeMatchers = ['best fit', 'lookup']
  const hourCycles = ['h11', 'h12', 'h23', 'h24']
  const textWidths = ['narrow', 'short', 'long']
  const numericWidths = ['2-digit', 'numeric']
  const monthWidths = ['2-digit', 'numeric', 'narrow', 'short', 'long']
  const zoneWidths = [
    'long',
    'short',
    'longOffset',
    'shortOffset',
    'longGeneric',
    'shortGeneric',
  ]
  const formatMatchers = ['best fit', 'basic']
  const styles = ['full', 'long', 'medium', 'short']
  // ECMA-402 §11.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-intl-datetimeformat-constructor
  //
  // ECMA-402 §11.1.1 dispatches calls and construction to CreateDateTimeFormat.
  // https://tc39.es/ecma402/#sec-intl.datetimeformat
  function DateTimeFormat(
    this: any,
    locales?: unknown,
    optionsInput?: unknown
  ): any {
    if (new.target !== undefined) {
      if (
        new.target !== DateTimeFormat &&
        getPrototypeOf(this) === objectPrototype
      ) {
        const targetProto = (new.target as any).prototype
        if (
          targetProto === null ||
          (typeof targetProto !== 'object' && typeof targetProto !== 'function')
        ) {
          return initialize(create(prototype), locales, optionsInput)
        }
      }
      return initialize(this, locales, optionsInput)
    }
    const formatter = initialize(create(prototype), locales, optionsInput)
    // ECMA-402 §11.1.1.1 wraps the receiver after creating the formatter.
    // https://tc39.es/ecma402/#sec-chaindatetimeformat
    if (hasDateTimeFormatPrototype(this)) {
      const descriptor = create(null)
      descriptor.value = formatter
      descriptor.writable = false
      descriptor.enumerable = false
      descriptor.configurable = false
      define(this, fallbackSymbol, descriptor)
      return this
    }
    return formatter
  }
  type TemporalValue = {
    kind: string
    calendar?: string
    epochNanoseconds: bigint
    timeZone?: string
  }
  type ComponentCodes = [
    number,
    number,
    number,
    number,
    number,
    number,
    number,
    number,
    number,
    number,
    number,
  ]
  type LateCodes = [number, number, number, number, number]
  // ECMA-402 §11.1.2 step 25 reads components in Table 16 order.
  // https://tc39.es/ecma402/#table-datetimeformat-components
  function readComponents(opts: any): ComponentCodes {
    const weekday = optionCode(opts, 'weekday', textWidths)
    const era = optionCode(opts, 'era', textWidths)
    const year = optionCode(opts, 'year', numericWidths)
    const month = optionCode(opts, 'month', monthWidths)
    const day = optionCode(opts, 'day', numericWidths)
    const dayPeriod = optionCode(opts, 'dayPeriod', textWidths)
    const hour = optionCode(opts, 'hour', numericWidths)
    const minute = optionCode(opts, 'minute', numericWidths)
    const second = optionCode(opts, 'second', numericWidths)
    // ECMA-402 §9.2.13 steps 2–4 check bounds before truncation.
    // https://tc39.es/ecma402/#sec-defaultnumberoption
    let fractionalSecondDigits = 0
    const rawFsd = opts.fractionalSecondDigits
    if (rawFsd !== undefined) {
      const digits = +(rawFsd as any)
      if (!(digits >= 1 && digits <= 3))
        throw new BadOption('Invalid fractionalSecondDigits')
      fractionalSecondDigits = floor(digits)
    }
    const timeZoneName = optionCode(opts, 'timeZoneName', zoneWidths)
    return [
      weekday,
      era,
      year,
      month,
      day,
      dayPeriod,
      hour,
      minute,
      second,
      fractionalSecondDigits,
      timeZoneName,
    ]
  }
  function readLate(
    opts: any,
    temporal?: TemporalValue,
    dateLocale?: 'all' | 'date' | 'time'
  ): LateCodes {
    // ECMA-402 §11.1.2 steps 26–30 read the matcher, then both styles.
    // https://tc39.es/ecma402/#sec-createdatetimeformat
    const formatMatcher =
      optionCode(opts, 'formatMatcher', formatMatchers, 1) - 1
    const dateStyle = optionCode(opts, 'dateStyle', styles)
    const timeStyle = optionCode(opts, 'timeStyle', styles)
    // ECMA-402 §11.1.2 steps 31.b–c reject styles outside the required fields.
    // https://tc39.es/ecma402/#sec-createdatetimeformat
    if (dateLocale === 'date' && timeStyle !== 0)
      throw new BadReceiver('timeStyle is not valid for toLocaleDateString')
    if (dateLocale === 'time' && dateStyle !== 0)
      throw new BadReceiver('dateStyle is not valid for toLocaleTimeString')
    let zonedLocale = 0
    if (temporal) {
      if (temporal.kind === 'PlainTime' && dateStyle !== 0)
        throw new BadReceiver('dateStyle is not valid for PlainTime')
      if (
        (temporal.kind === 'PlainDate' ||
          temporal.kind === 'PlainYearMonth' ||
          temporal.kind === 'PlainMonthDay') &&
        timeStyle !== 0
      )
        throw new BadReceiver('timeStyle is not valid for plain dates')
      if (temporal.kind === 'ZonedDateTime') zonedLocale = 1
    }
    return [
      formatMatcher,
      dateStyle,
      timeStyle,
      zonedLocale,
      dateLocaleCode(dateLocale),
    ]
  }
  function localeDateKey(
    dateLocale: 'all' | 'date' | 'time' | undefined,
    requested: string[] | undefined,
    localeMatcher: number,
    calendar: string | undefined,
    numberingSystem: string | undefined,
    hour12Code: number,
    hourCycle: number,
    zoneStr: string | undefined,
    c: ComponentCodes,
    l: LateCodes
  ): string {
    return (
      (dateLocale ?? '') +
      '\x02' +
      (requested ? requested.join(',') : '') +
      '\0' +
      localeMatcher +
      ',' +
      (calendar ?? '') +
      ',' +
      (numberingSystem ?? '') +
      ',' +
      hour12Code +
      ',' +
      hourCycle +
      '\0' +
      (zoneStr === undefined ? '\x01' : zoneStr) +
      '\0' +
      c[0] +
      ',' +
      c[1] +
      ',' +
      c[2] +
      ',' +
      c[3] +
      ',' +
      c[4] +
      ',' +
      c[5] +
      ',' +
      c[6] +
      ',' +
      c[7] +
      ',' +
      c[8] +
      ',' +
      c[9] +
      ',' +
      c[10] +
      '\0' +
      l[0] +
      ',' +
      l[1] +
      ',' +
      l[2] +
      ',' +
      l[3] +
      ',' +
      l[4]
    )
  }
  function initialize(
    receiver: any,
    locales: unknown,
    optionsInput: unknown,
    temporal?: TemporalValue,
    dateLocale?: 'all' | 'date' | 'time',
    cacheable?: boolean
  ): any {
    const startEpoch = cacheEpoch
    // ECMA-402 §9.2.8 steps 1–6 read locales before options and descriptors.
    // https://tc39.es/ecma402/#sec-resolveoptions
    let requested: string[] | undefined
    let localeArg: string | string[] | undefined
    if (typeof locales === 'string') {
      const cachedLocale = canonicalLocaleCache.get(locales)
      if (cachedLocale !== undefined) {
        localeArg = cachedLocale
        if (cacheable) requested = [cachedLocale]
      } else {
        const list = canonicalize(locales) as string[]
        requested = list
        if (list.length === 1) {
          localeArg = list[0]
          if (canonicalLocaleCache.size < CANONICAL_LOCALE_CACHE_LIMIT)
            canonicalLocaleCache.set(locales, list[0])
        } else {
          localeArg = list
        }
      }
    } else if (locales !== undefined) {
      requested = canonicalize(locales) as string[]
      localeArg = requested.length === 1 ? requested[0] : requested
    }
    if (optionsInput === undefined && temporal === undefined) {
      ensureHostTimeZone()
      let model: object
      if (localeArg === undefined && dateLocale === undefined) {
        if (defaultNoArgHandle !== undefined && cacheEpoch === startEpoch) {
          model = defaultNoArgHandle
        } else {
          model = handle(nativeCreateDefault(undefined, 0))
          resolvedOnce = true
          if (cacheEpoch === startEpoch) defaultNoArgHandle = model
        }
      } else if (
        (localeArg === undefined || typeof localeArg === 'string') &&
        cacheEpoch === startEpoch
      ) {
        const dlCode = dateLocaleCode(dateLocale)
        const key = (localeArg ?? '') + '\0' + dlCode
        const cached = defaultHandleCache[key]
        if (cached !== undefined) {
          model = cached
        } else {
          model = handle(nativeCreateDefault(localeArg, dlCode))
          resolvedOnce = true
          if (cacheEpoch === startEpoch) {
            if (defaultHandleCacheSize >= DEFAULT_HANDLE_CACHE_LIMIT) {
              defaultHandleCache = create(null)
              defaultHandleCacheSize = 0
            }
            defaultHandleCache[key] = model
            defaultHandleCacheSize++
          }
        }
      } else {
        model = handle(
          nativeCreateDefault(localeArg, dateLocaleCode(dateLocale))
        )
        resolvedOnce = true
      }
      const state: Slot = {handle: model, callbacks, bound: undefined}
      slots.set(receiver, state)
      return receiver
    }
    const opts = options(optionsInput)
    const rawLocaleMatcher = opts.localeMatcher
    const localeMatcher =
      rawLocaleMatcher === undefined
        ? 0
        : matchOptionCode(rawLocaleMatcher, 'localeMatcher', localeMatchers) - 1
    const rawCalendar = opts.calendar
    const calendar = rawCalendar === undefined ? undefined : `${rawCalendar}`
    if (calendar !== undefined && !unicodeType(calendar))
      throw new BadOption('Malformed calendar')
    const rawNumberingSystem = opts.numberingSystem
    const numberingSystem =
      rawNumberingSystem === undefined ? undefined : `${rawNumberingSystem}`
    if (numberingSystem !== undefined && !unicodeType(numberingSystem))
      throw new BadOption('Malformed numbering system')
    const hour12 = opts.hour12
    const hour12Code = hour12 === undefined ? 0 : hour12 ? 2 : 1
    const rawHourCycle = opts.hourCycle
    const hourCycle =
      rawHourCycle === undefined
        ? 0
        : matchOptionCode(rawHourCycle, 'hourCycle', hourCycles)
    if (!cacheable && resolvedOnce) {
      fastInitDepth++
      try {
        let zone = opts.timeZone
        if (temporal?.kind === 'ZonedDateTime') {
          if (zone !== undefined)
            throw new BadReceiver(
              'timeZone option conflicts with ZonedDateTime'
            )
          zone = temporal.timeZone
        }
        if (zone === undefined) ensureHostTimeZone()
        const zoneStr = zone === undefined ? undefined : `${zone}`
        if (zoneStr === undefined || validZones.has(zoneStr)) {
          const rawWeekday = opts.weekday
          const weekday =
            rawWeekday === undefined
              ? 0
              : matchOptionCode(rawWeekday, 'weekday', textWidths)
          const rawEra = opts.era
          const era =
            rawEra === undefined
              ? 0
              : matchOptionCode(rawEra, 'era', textWidths)
          const rawYear = opts.year
          const year =
            rawYear === undefined
              ? 0
              : matchOptionCode(rawYear, 'year', numericWidths)
          const rawMonth = opts.month
          const month =
            rawMonth === undefined
              ? 0
              : matchOptionCode(rawMonth, 'month', monthWidths)
          const rawDay = opts.day
          const day =
            rawDay === undefined
              ? 0
              : matchOptionCode(rawDay, 'day', numericWidths)
          const rawDayPeriod = opts.dayPeriod
          const dayPeriod =
            rawDayPeriod === undefined
              ? 0
              : matchOptionCode(rawDayPeriod, 'dayPeriod', textWidths)
          const rawHour = opts.hour
          const hour =
            rawHour === undefined
              ? 0
              : matchOptionCode(rawHour, 'hour', numericWidths)
          const rawMinute = opts.minute
          const minute =
            rawMinute === undefined
              ? 0
              : matchOptionCode(rawMinute, 'minute', numericWidths)
          const rawSecond = opts.second
          const second =
            rawSecond === undefined
              ? 0
              : matchOptionCode(rawSecond, 'second', numericWidths)
          let fractionalSecondDigits = 0
          const rawFsd = opts.fractionalSecondDigits
          if (rawFsd !== undefined) {
            const digits = +(rawFsd as any)
            if (!(digits >= 1 && digits <= 3))
              throw new BadOption('Invalid fractionalSecondDigits')
            fractionalSecondDigits = floor(digits)
          }
          const rawTimeZoneName = opts.timeZoneName
          const timeZoneName =
            rawTimeZoneName === undefined
              ? 0
              : matchOptionCode(rawTimeZoneName, 'timeZoneName', zoneWidths)
          const rawFormatMatcher = opts.formatMatcher
          const formatMatcher =
            rawFormatMatcher === undefined
              ? 0
              : matchOptionCode(
                  rawFormatMatcher,
                  'formatMatcher',
                  formatMatchers
                ) - 1
          const rawDateStyle = opts.dateStyle
          const dateStyle =
            rawDateStyle === undefined
              ? 0
              : matchOptionCode(rawDateStyle, 'dateStyle', styles)
          const rawTimeStyle = opts.timeStyle
          const timeStyle =
            rawTimeStyle === undefined
              ? 0
              : matchOptionCode(rawTimeStyle, 'timeStyle', styles)
          if (dateLocale === 'date' && timeStyle !== 0)
            throw new BadReceiver(
              'timeStyle is not valid for toLocaleDateString'
            )
          if (dateLocale === 'time' && dateStyle !== 0)
            throw new BadReceiver(
              'dateStyle is not valid for toLocaleTimeString'
            )
          let zonedLocale = 0
          if (temporal) {
            if (temporal.kind === 'PlainTime' && dateStyle !== 0)
              throw new BadReceiver('dateStyle is not valid for PlainTime')
            if (
              (temporal.kind === 'PlainDate' ||
                temporal.kind === 'PlainYearMonth' ||
                temporal.kind === 'PlainMonthDay') &&
              timeStyle !== 0
            )
              throw new BadReceiver('timeStyle is not valid for plain dates')
            if (temporal.kind === 'ZonedDateTime') zonedLocale = 1
          }
          const compLo =
            weekday |
            (era << 4) |
            (year << 8) |
            (month << 12) |
            (day << 16) |
            (dayPeriod << 20)
          const compHi =
            hour |
            (minute << 4) |
            (second << 8) |
            (fractionalSecondDigits << 12) |
            (timeZoneName << 16)
          const createPacked =
            formatMatcher |
            (dateStyle << 4) |
            (timeStyle << 8) |
            (zonedLocale << 12) |
            (dateLocaleCode(dateLocale) << 16)
          const resolvePacked =
            localeMatcher | (hour12Code << 2) | (hourCycle << 4)
          let model: object
          if (
            (localeArg === undefined || typeof localeArg === 'string') &&
            cacheEpoch === startEpoch
          ) {
            const key =
              (localeArg ?? '') +
              '\0' +
              resolvePacked +
              ',' +
              (calendar ?? '') +
              ',' +
              (numberingSystem ?? '') +
              '\0' +
              (zoneStr === undefined ? '\x01' : zoneStr) +
              '\0' +
              compLo +
              ',' +
              compHi +
              ',' +
              createPacked
            const cached = ctorHandleCache[key]
            if (cached !== undefined) {
              model = cached
            } else {
              model = handle(
                nativeCreateTypedFull(
                  localeArg,
                  resolvePacked,
                  calendar,
                  numberingSystem,
                  zoneStr,
                  compLo,
                  compHi,
                  createPacked
                )
              )
              if (cacheEpoch === startEpoch) {
                if (ctorHandleCacheSize >= CTOR_HANDLE_CACHE_LIMIT) {
                  ctorHandleCache = create(null)
                  ctorHandleCacheSize = 0
                }
                ctorHandleCache[key] = model
                ctorHandleCacheSize++
              }
            }
          } else {
            model = handle(
              nativeCreateTypedFull(
                localeArg,
                resolvePacked,
                calendar,
                numberingSystem,
                zoneStr,
                compLo,
                compHi,
                createPacked
              )
            )
          }
          const state: Slot = {handle: model, callbacks, bound: undefined}
          slots.set(receiver, state)
          return receiver
        }
        const construction = handle(
          nativeBeginResolve(
            localeArg,
            localeMatcher,
            calendar,
            numberingSystem,
            hour12Code,
            hourCycle
          )
        )
        let released = false
        try {
          checked(nativeZoneTyped(construction, zoneStr))
          rememberValidZone(zoneStr)
          const c = readComponents(opts)
          const l = readLate(opts, temporal, dateLocale)
          released = true
          const model = handle(
            nativeCaptureAndCreate(
              construction,
              c[0],
              c[1],
              c[2],
              c[3],
              c[4],
              c[5],
              c[6],
              c[7],
              c[8],
              c[9],
              c[10],
              l[0],
              l[1],
              l[2],
              l[3],
              l[4]
            )
          )
          const state: Slot = {handle: model, callbacks, bound: undefined}
          slots.set(receiver, state)
          return receiver
        } finally {
          if (!released) nativeReleaseConstruction(construction)
        }
      } finally {
        if (--fastInitDepth === 0 && deferredLoads !== undefined)
          flushDeferredLoads()
      }
    }
    if (cacheable && localeDateCache.size > 0) {
      const zone = opts.timeZone
      const zoneStr = zone === undefined ? undefined : `${zone}`
      if (zoneStr === undefined) ensureHostTimeZone()
      if (zoneStr === undefined || nativeHasZone(zoneStr) === true) {
        const c = readComponents(opts)
        const l = readLate(opts, temporal, dateLocale)
        const key = localeDateKey(
          dateLocale,
          requested,
          localeMatcher,
          calendar,
          numberingSystem,
          hour12Code,
          hourCycle,
          zoneStr,
          c,
          l
        )
        if (cacheEpoch === startEpoch) {
          const cached = localeDateCache.get(key)
          if (cached !== undefined) {
            slots.set(receiver, cached)
            return receiver
          }
        }
        const construction = handle(
          nativeBeginResolve(
            localeArg,
            localeMatcher,
            calendar,
            numberingSystem,
            hour12Code,
            hourCycle
          )
        )
        let released = false
        try {
          checked(nativeZoneTyped(construction, zoneStr))
          released = true
          const model = handle(
            nativeCaptureAndCreate(
              construction,
              c[0],
              c[1],
              c[2],
              c[3],
              c[4],
              c[5],
              c[6],
              c[7],
              c[8],
              c[9],
              c[10],
              l[0],
              l[1],
              l[2],
              l[3],
              l[4]
            )
          )
          const state: Slot = {handle: model, callbacks, bound: undefined}
          if (cacheEpoch === startEpoch) cacheSet(key, state)
          slots.set(receiver, state)
          return receiver
        } finally {
          if (!released) nativeReleaseConstruction(construction)
        }
      }
      const construction = handle(
        nativeBeginResolve(
          localeArg,
          localeMatcher,
          calendar,
          numberingSystem,
          hour12Code,
          hourCycle
        )
      )
      let released = false
      try {
        checked(nativeZoneTyped(construction, zoneStr))
        const c = readComponents(opts)
        const l = readLate(opts, temporal, dateLocale)
        released = true
        const model = handle(
          nativeCaptureAndCreate(
            construction,
            c[0],
            c[1],
            c[2],
            c[3],
            c[4],
            c[5],
            c[6],
            c[7],
            c[8],
            c[9],
            c[10],
            l[0],
            l[1],
            l[2],
            l[3],
            l[4]
          )
        )
        const state: Slot = {handle: model, callbacks, bound: undefined}
        if (cacheEpoch === startEpoch) {
          cacheSet(
            localeDateKey(
              dateLocale,
              requested,
              localeMatcher,
              calendar,
              numberingSystem,
              hour12Code,
              hourCycle,
              zoneStr,
              c,
              l
            ),
            state
          )
        }
        slots.set(receiver, state)
        return receiver
      } finally {
        if (!released) nativeReleaseConstruction(construction)
      }
    }
    // ECMA-402 §11.1.2 steps 2–14 retain locale data before reading timeZone.
    // https://tc39.es/ecma402/#sec-createdatetimeformat
    const construction = handle(
      nativeBeginResolve(
        localeArg,
        localeMatcher,
        calendar,
        numberingSystem,
        hour12Code,
        hourCycle
      )
    )
    resolvedOnce = true
    let released = false
    try {
      let zone = opts.timeZone
      if (temporal?.kind === 'ZonedDateTime') {
        if (zone !== undefined)
          throw new BadReceiver('timeZone option conflicts with ZonedDateTime')
        zone = temporal.timeZone
      }
      // The Temporal integration reads timeZone before looking up the host default.
      // https://github.com/tc39/ecma402/pull/1044
      if (zone === undefined) ensureHostTimeZone()
      // ECMA-402 §11.1.2 step 18 uses GetOption, which throws for Symbols.
      // https://tc39.es/ecma402/#sec-createdatetimeformat
      // https://tc39.es/ecma402/#sec-getoption
      const zoneStr = zone === undefined ? undefined : `${zone}`
      checked(nativeZoneTyped(construction, zoneStr))
      if (zoneStr !== undefined) rememberValidZone(zoneStr)
      const c = readComponents(opts)
      const l = readLate(opts, temporal, dateLocale)
      released = true
      const model = handle(
        nativeCaptureAndCreate(
          construction,
          c[0],
          c[1],
          c[2],
          c[3],
          c[4],
          c[5],
          c[6],
          c[7],
          c[8],
          c[9],
          c[10],
          l[0],
          l[1],
          l[2],
          l[3],
          l[4]
        )
      )
      // ECMA-402 §11.1.2 steps 33–35 finish the private state and return.
      // https://tc39.es/ecma402/#sec-createdatetimeformat
      const state: Slot = {handle: model, callbacks, bound: undefined}
      if (cacheable && cacheEpoch === startEpoch) {
        cacheSet(
          localeDateKey(
            dateLocale,
            requested,
            localeMatcher,
            calendar,
            numberingSystem,
            hour12Code,
            hourCycle,
            zoneStr,
            c,
            l
          ),
          state
        )
      }
      slots.set(receiver, state)
      return receiver
    } finally {
      if (!released) nativeReleaseConstruction(construction)
    }
  }
  function formatTemporal(
    value: TemporalValue,
    locales: unknown,
    optionsInput: unknown
  ): string {
    const formatter = initialize(
      create(prototype),
      locales,
      optionsInput,
      value
    )
    const input = create(null)
    input.type = 'epoch'
    input.kind = value.kind === 'ZonedDateTime' ? 'Instant' : value.kind
    input.value = `${value.epochNanoseconds}`
    input.calendar = value.calendar
    return decoded(
      nativeQuery(
        slot(formatter).handle,
        '{"op":"format","value":' +
          record(input, ['type', 'kind', 'value', 'calendar']) +
          '}'
      )
    ) as string
  }
  // ECMA-402 §11.3 Ordinary prototype inherits Object.prototype and has no instance slots.
  // https://tc39.es/ecma402/#sec-properties-of-intl-datetimeformat-prototype-object
  const prototype = DateTimeFormat.prototype
  const RESOLVED_HOUR_CYCLE = [undefined, 'h11', 'h12', 'h23', 'h24'] as const
  const RESOLVED_TEXT_WIDTH = [undefined, 'narrow', 'short', 'long'] as const
  const RESOLVED_NUMERIC_WIDTH = [undefined, '2-digit', 'numeric'] as const
  const RESOLVED_MONTH_WIDTH = [
    undefined,
    '2-digit',
    'numeric',
    'narrow',
    'short',
    'long',
  ] as const
  const RESOLVED_ZONE_WIDTH = [
    undefined,
    'long',
    'short',
    'longOffset',
    'shortOffset',
    'longGeneric',
    'shortGeneric',
  ] as const
  const RESOLVED_STYLE = [undefined, 'full', 'long', 'medium', 'short'] as const
  function buildResolvedFactory(
    locale: string,
    calendar: string,
    numberingSystem: string,
    timeZone: string,
    hourCycle: number,
    hour12: number,
    weekday: number,
    era: number,
    year: number,
    month: number,
    day: number,
    dayPeriod: number,
    hour: number,
    minute: number,
    second: number,
    fractionalSecondDigits: number,
    timeZoneName: number,
    dateStyle: number,
    timeStyle: number
  ): () => object {
    if (
      dateStyle === 0 &&
      timeStyle === 0 &&
      hourCycle === 0 &&
      hour12 === 0 &&
      weekday === 0 &&
      era === 0 &&
      year > 0 &&
      month > 0 &&
      day > 0 &&
      dayPeriod === 0 &&
      hour === 0 &&
      minute === 0 &&
      second === 0 &&
      fractionalSecondDigits === 0 &&
      timeZoneName === 0
    ) {
      const y = RESOLVED_NUMERIC_WIDTH[year]
      const m = RESOLVED_MONTH_WIDTH[month]
      const d = RESOLVED_NUMERIC_WIDTH[day]
      return () => ({
        locale,
        calendar,
        numberingSystem,
        timeZone,
        year: y,
        month: m,
        day: d,
      })
    }
    if (dateStyle > 0 && timeStyle === 0 && hourCycle === 0 && hour12 === 0) {
      const ds = RESOLVED_STYLE[dateStyle]
      return () => ({
        locale,
        calendar,
        numberingSystem,
        timeZone,
        dateStyle: ds,
      })
    }
    if (dateStyle > 0 && timeStyle > 0 && hourCycle > 0 && hour12 > 0) {
      const hc = RESOLVED_HOUR_CYCLE[hourCycle]
      const h12 = hour12 === 2
      const ds = RESOLVED_STYLE[dateStyle]
      const ts = RESOLVED_STYLE[timeStyle]
      return () => ({
        locale,
        calendar,
        numberingSystem,
        timeZone,
        hourCycle: hc,
        hour12: h12,
        dateStyle: ds,
        timeStyle: ts,
      })
    }
    if (
      dateStyle === 0 &&
      timeStyle === 0 &&
      hourCycle > 0 &&
      hour12 > 0 &&
      weekday === 0 &&
      era === 0 &&
      year > 0 &&
      month > 0 &&
      day > 0 &&
      dayPeriod === 0 &&
      hour > 0 &&
      minute > 0 &&
      second > 0 &&
      fractionalSecondDigits === 0 &&
      timeZoneName === 0
    ) {
      const hc = RESOLVED_HOUR_CYCLE[hourCycle]
      const h12 = hour12 === 2
      const y = RESOLVED_NUMERIC_WIDTH[year]
      const m = RESOLVED_MONTH_WIDTH[month]
      const d = RESOLVED_NUMERIC_WIDTH[day]
      const h = RESOLVED_NUMERIC_WIDTH[hour]
      const min = RESOLVED_NUMERIC_WIDTH[minute]
      const s = RESOLVED_NUMERIC_WIDTH[second]
      return () => ({
        locale,
        calendar,
        numberingSystem,
        timeZone,
        hourCycle: hc,
        hour12: h12,
        year: y,
        month: m,
        day: d,
        hour: h,
        minute: min,
        second: s,
      })
    }
    // Use a null-prototype template so Object.prototype setters cannot fire;
    // object spread uses CopyDataProperties (CreateDataPropertyOrThrow) on a fresh object.
    const template: Record<string, unknown> = create(null)
    template.locale = locale
    template.calendar = calendar
    template.numberingSystem = numberingSystem
    template.timeZone = timeZone
    if (hourCycle > 0) template.hourCycle = RESOLVED_HOUR_CYCLE[hourCycle]
    if (hour12 > 0) template.hour12 = hour12 === 2
    if (weekday > 0) template.weekday = RESOLVED_TEXT_WIDTH[weekday]
    if (era > 0) template.era = RESOLVED_TEXT_WIDTH[era]
    if (year > 0) template.year = RESOLVED_NUMERIC_WIDTH[year]
    if (month > 0) template.month = RESOLVED_MONTH_WIDTH[month]
    if (day > 0) template.day = RESOLVED_NUMERIC_WIDTH[day]
    if (dayPeriod > 0) template.dayPeriod = RESOLVED_TEXT_WIDTH[dayPeriod]
    if (hour > 0) template.hour = RESOLVED_NUMERIC_WIDTH[hour]
    if (minute > 0) template.minute = RESOLVED_NUMERIC_WIDTH[minute]
    if (second > 0) template.second = RESOLVED_NUMERIC_WIDTH[second]
    if (fractionalSecondDigits > 0)
      template.fractionalSecondDigits = fractionalSecondDigits
    if (timeZoneName > 0)
      template.timeZoneName = RESOLVED_ZONE_WIDTH[timeZoneName]
    if (dateStyle > 0) template.dateStyle = RESOLVED_STYLE[dateStyle]
    if (timeStyle > 0) template.timeStyle = RESOLVED_STYLE[timeStyle]
    return () => ({...template})
  }
  const methods = {
    // ECMA-402 §11.3.2.
    // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.resolvedoptions
    resolvedOptions(this: unknown): object {
      const state = slots.get(this as object) ?? unwrapSlow(this)
      let factory = state.resolved
      if (factory === undefined) {
        factory = resolvedCache.get(state.handle)
        if (factory === undefined) {
          const result = nativeResolvedOptions(
            state.handle,
            buildResolvedFactory
          )
          if (typeof result === 'number') checked(result)
          factory = result as () => object
          resolvedCache.set(state.handle, factory)
        }
        state.resolved = factory
      }
      return factory()
    },
    // ECMA-402 §11.3.3 steps 2–5 unwrap, brand-check, and cache [[BoundFormat]].
    // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.format
    getFormat(this: unknown): (value?: unknown) => string {
      const state = slots.get(this as object) ?? unwrapSlow(this)
      let bound = state.bound
      if (bound === undefined) {
        const fmt = nativeBindFormat(state.handle)
        bound = (input?: unknown): string => {
          let ms: number
          if (typeof input === 'number') {
            ms = input
          } else if (input === undefined) {
            ms = dateNow()
          } else if (hasTemporalReaders && isTemporalCandidate(input)) {
            return single(state, input, 'format')
          } else {
            ms = +(input as any)
          }
          const result = fmt(ms)
          if (typeof result === 'number') checked(result)
          return result as string
        }
        property(bound, 'name', '', false)
        state.bound = bound
      }
      return bound
    },
    // ECMA-402 §11.3.6.
    // https://tc39.es/ecma402/#sec-Intl.DateTimeFormat.prototype.formatToParts
    formatToParts(this: unknown, input?: unknown): object[] {
      return formatToPartsSingle(slot(this), input)
    },
    // ECMA-402 §11.3.4.
    // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.formatRange
    formatRange(this: unknown, first: unknown, second: unknown): string {
      const state = slots.get(this as object)
      if (!state)
        throw new BadReceiver('Incompatible Intl.DateTimeFormat receiver')
      let firstMs: number
      let secondMs: number
      if (typeof first === 'number' && typeof second === 'number') {
        firstMs = first
        secondMs = second
      } else {
        if (first === undefined || second === undefined)
          throw new BadReceiver('startDate/endDate cannot be undefined')
        if (
          hasTemporalReaders &&
          (isTemporalCandidate(first) || isTemporalCandidate(second))
        )
          return range(this, first, second, 'range')
        firstMs = +(first as any)
        secondMs = +(second as any)
      }
      const result = nativeFormatRangeNumbers(state.handle, firstMs, secondMs)
      if (typeof result === 'number') checked(result)
      return result as string
    },
    // ECMA-402 §11.3.5.
    // https://tc39.es/ecma402/#sec-Intl.DateTimeFormat.prototype.formatRangeToParts
    formatRangeToParts(
      this: unknown,
      first: unknown,
      second: unknown
    ): object[] {
      return formatRangeToPartsDirect(this, first, second)
    },
    // ECMA-402 §11.2.2: canonicalize before reading FilterLocales options.
    // https://tc39.es/ecma402/#sec-intl.datetimeformat.supportedlocalesof
    supportedLocalesOf(locales: unknown, optionsInput?: unknown): string[] {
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
      if (typeof result === 'number') checked(result)
      return result as string[]
    },
    __addLocaleData(...packs: unknown[]): void {
      load(0, packs)
    },
    __addCalendarLocaleData(...packs: unknown[]): void {
      load(1, packs)
    },
    __addTZData(pack: unknown): void {
      load(2, [pack])
    },
    __setDefaultTimeZone(zone?: unknown): void {
      checked(
        nativeDefaultZone(zone === undefined ? 'null' : quote(string(zone)))
      )
      invalidateCache()
    },
    getDefaultTimeZone(): string {
      updateHostTimeZone()
      return decoded(nativeInfo()).timeZone
    },
    getDefaultLocale(): string {
      return decoded(nativeInfo()).default || ''
    },
    __addCalendarData(...packs: any[]): void {
      for (let index = 0; index < packs.length; index++)
        registerCalendar(packs[index])
    },
    get availableLocales(): Set<string> {
      const values = decoded(nativeInfo()).available,
        result = new SetConstructor<string>()
      for (let index = 0; index < values.length; index++)
        apply(setAdd, result, [values[index]])
      return result
    },
  }
  // Default Hermes needs a per-call scope for each retained callback.
  function registerCalendar(pack: any): void {
    if (typeof pack === 'string') {
      checked(nativeLoadCalendar(pack))
      invalidateCache()
      return
    }
    const {calendar, dateFromTime} = pack
    const name = string(calendar)
    const registry = (DateTimeFormat as any).calendarData
    property(registry, name, dateFromTime, true, true)
    const wrapper = (milliseconds: number): string => {
      const current = (DateTimeFormat as any).calendarData
      const raw = assign(
        create(null),
        apply(current[name], current, [milliseconds])
      )
      const fields = create(null)
      const names = [
        'era',
        'year',
        'month',
        'day',
        'monthNameIndex',
        'monthNumber',
        'leapMonth',
        'relatedYear',
        'yearName',
      ]
      for (let index = 0; index < names.length; index++) {
        const key = names[index]
        fields[key] = raw[key]
      }
      return record(fields, names)
    }
    property(callbacks, name, wrapper)
    checked(nativeCalendar(name, wrapper))
    invalidateCache()
  }
  let timeZoneDataGeneration = {}
  function load(kind: number, packs: unknown[]): void {
    for (let index = 0; index < packs.length; index++) {
      const pack = packs[index]
      if (typeof pack !== 'string')
        throw new BadReceiver('Expected native DateTimeFormat JSON pack')
      if (fastInitDepth > 0) {
        if (deferredLoads === undefined) deferredLoads = []
        deferredLoads[deferredLoads.length] = () =>
          checked(nativeLoad(kind, pack))
      } else {
        checked(nativeLoad(kind, pack))
      }
    }
    if (kind === 2) timeZoneDataGeneration = {}
    invalidateCache()
  }
  const TEMPORAL_INSTANT_LIMIT = bigInt('8640000000000000000000')
  define(
    methods.formatToParts,
    symbolFor('@formatjs/intl-datetimeformat/queryTemporalTimeZone'),
    {
      value(
        this: unknown,
        instant: unknown,
        direction?: unknown
      ): bigint | null | undefined {
        const state = slots.get(this as object)
        if (
          !state ||
          typeof instant !== 'bigint' ||
          instant < -TEMPORAL_INSTANT_LIMIT ||
          instant > TEMPORAL_INSTANT_LIMIT
        )
          return undefined
        if (
          direction !== undefined &&
          direction !== 'next' &&
          direction !== 'previous'
        )
          return undefined
        const payload =
          direction === undefined
            ? '{"op":"temporalTimeZone","instant":"' + string(instant) + '"}'
            : '{"op":"temporalTimeZone","instant":"' +
              string(instant) +
              '","direction":"' +
              direction +
              '"}'
        const raw = decoded(nativeQuery(state.handle, payload))
        if (raw === null) return null
        return typeof raw === 'string' ? bigInt(raw) : undefined
      },
    }
  )
  define(
    methods.formatToParts,
    symbolFor('@formatjs/intl-datetimeformat/timeZoneDataGeneration'),
    {value: () => timeZoneDataGeneration}
  )
  const instanceNames = [
    'resolvedOptions',
    'formatToParts',
    'formatRange',
    'formatRangeToParts',
  ] as const
  for (let index = 0; index < instanceNames.length; index++)
    property(prototype, instanceNames[index], methods[instanceNames[index]])
  // ECMA-402 §11.3.3 steps 2–5 unwrap, brand-check, and cache [[BoundFormat]].
  // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.format
  property(methods.getFormat, 'name', 'get format', false)
  const format = create(null)
  format.get = methods.getFormat
  format.configurable = true
  define(prototype, 'format', format)
  const staticNames = [
    'supportedLocalesOf',
    '__addLocaleData',
    '__addCalendarLocaleData',
    '__addTZData',
    '__setDefaultTimeZone',
    'getDefaultTimeZone',
    'getDefaultLocale',
    '__addCalendarData',
  ] as const
  for (let index = 0; index < staticNames.length; index++)
    property(DateTimeFormat, staticNames[index], methods[staticNames[index]])
  property(methods.supportedLocalesOf, 'length', 1, false)
  const available = create(null)
  available.get = descriptor(methods, 'availableLocales')!.get
  available.configurable = true
  define(DateTimeFormat, 'availableLocales', available)
  // ECMA-402 §6.9.1 uses calendars from every loaded locale.
  // https://tc39.es/ecma402/#sec-availablecalendars
  const calendars = create(null)
  calendars.value = (): string[] => decoded(nativeCalendars())
  define(
    DateTimeFormat,
    Symbol.for('@formatjs/intl-datetimeformat/availableCalendars'),
    calendars
  )
  // ECMA-402 §6.5.2 resolves zones independently of locale data.
  // https://tc39.es/ecma402/#sec-getavailablenamedtimezoneidentifier
  const zones = create(null)
  zones.value = (name: string): boolean => {
    const result = nativeHasZone(name)
    if (typeof result === 'boolean') return result
    checked(result)
    return false
  }
  define(
    DateTimeFormat,
    Symbol.for('@formatjs/intl-datetimeformat/hasTimeZone'),
    zones
  )
  property(DateTimeFormat, 'calendarData', create(null))
  property(DateTimeFormat, '__addTemporalNamespace', addTemporalNamespace)
  property(DateTimeFormat, '__formatTemporal', formatTemporal)
  property(DateTimeFormat, 'polyfilled', true)
  property(DateTimeFormat, 'relevantExtensionKeys', ['nu', 'ca', 'hc'])
  property(DateTimeFormat, 'length', 0, false)
  // ECMA-402 §11.3.1 exposes the public constructor on its prototype.
  // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype.constructor
  property(prototype, 'constructor', DateTimeFormat)
  // ECMA-402 §11.3.7 https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype-%symbol.tostringtag%
  property(prototype, Symbol.toStringTag, 'Intl.DateTimeFormat', false)
  // ECMA-402 §11.2.1 fixes the constructor's prototype property.
  // https://tc39.es/ecma402/#sec-intl.datetimeformat.prototype
  const attributes = create(null)
  attributes.writable = false
  define(DateTimeFormat, 'prototype', attributes)
  // ECMA-402 §8.2.2 exposes %Intl.DateTimeFormat% on Intl.
  // https://tc39.es/ecma402/#sec-intl.datetimeformat-intro
  property(intl, 'DateTimeFormat', DateTimeFormat)
  // ECMA-262 §10.3. These methods have no [[Construct]].
  // https://tc39.es/ecma262/#sec-built-in-function-objects
  const dateMethods = {
    // ECMA-402 §20.4.1 steps 5–6.
    // https://tc39.es/ecma402/#sup-date.prototype.tolocalestring
    toLocaleString(this: unknown) {
      return localDate(this, arguments[0], arguments[1], 'all')
    },
    // ECMA-402 §20.4.2 steps 5–6.
    // https://tc39.es/ecma402/#sup-date.prototype.tolocaledatestring
    toLocaleDateString(this: unknown) {
      return localDate(this, arguments[0], arguments[1], 'date')
    },
    // ECMA-402 §20.4.3 steps 5–6.
    // https://tc39.es/ecma402/#sup-date.prototype.tolocaletimestring
    toLocaleTimeString(this: unknown) {
      return localDate(this, arguments[0], arguments[1], 'time')
    },
  }
  property(Date.prototype, 'toLocaleString', dateMethods.toLocaleString)
  property(Date.prototype, 'toLocaleDateString', dateMethods.toLocaleDateString)
  property(Date.prototype, 'toLocaleTimeString', dateMethods.toLocaleTimeString)
})
