// eslint-disable-next-line no-unused-expressions -- Hermes evaluates this factory.
;(function (native: {
  nativeLoad: (kind: number, pack: string) => number
  nativeUnits: (pack: string) => number
  nativeInfo: () => string | number
  nativeSupportedTyped: (
    locales: string[] | string | undefined,
    lookup: number
  ) => string[] | number
  nativeBeginTyped: (
    locales: string[] | string | undefined,
    localeMatcher: number,
    numberingSystem: string | undefined
  ) => object | number
  nativeFinishTyped: (
    construction: object,
    style: number,
    unitStylesBits: number,
    unitDisplaysBits: number,
    fractionalDigits: number | undefined
  ) => object | number
  nativeCreateTyped: (
    locales: string[] | string | undefined,
    localeMatcher: number,
    numberingSystem: string | undefined,
    style: number,
    unitStylesBits: number,
    unitDisplaysBits: number,
    fractionalDigits: number | undefined
  ) => object | number
  nativeResolvedTyped: (
    handle: object,
    make: (
      locale: string,
      numberingSystem: string,
      style: number,
      unitStylesBits: number,
      unitDisplaysBits: number,
      fractionalDigits: number
    ) => () => object
  ) => (() => object) | number
  nativeFormatUtf8: (
    handle: object,
    v0: number,
    v1: number,
    v2: number,
    v3: number,
    v4: number,
    v5: number,
    v6: number,
    v7: number,
    v8: number,
    v9: number,
    defined: number
  ) => string | number
  nativeFormatParts: (
    handle: object,
    v0: number,
    v1: number,
    v2: number,
    v3: number,
    v4: number,
    v5: number,
    v6: number,
    v7: number,
    v8: number,
    v9: number,
    defined: number
  ) => unknown[] | number
}) {
  'use strict'
  const {
    nativeLoad,
    nativeUnits,
    nativeInfo,
    nativeSupportedTyped,
    nativeBeginTyped,
    nativeFinishTyped,
    nativeCreateTyped,
    nativeResolvedTyped,
    nativeFormatUtf8,
    nativeFormatParts,
  } = native
  const {
    wm,
    isObj,
    prop,
    opts: toOpts,
    optIdx,
    optIdxVal,
    canon,
    uType,
    matchers,
  } = __intl
  const apply = Reflect.apply
  const create = Object.create
  const define = Object.defineProperty
  const objectPrototype = Object.prototype
  const setPrototype = Object.setPrototypeOf
  const parse = JSON.parse
  const getDescriptor = Object.getOwnPropertyDescriptor
  const integer = Number.isInteger
  const SetConstructor = Set
  const setAdd = Set.prototype.add
  const BadReceiver = TypeError
  const BadOption = RangeError
  const BadData = Error
  const errOpt = 'Invalid Intl.DurationFormat option: '
  // ECMA-402 §13.4 Instance slots live in the native handle.
  // https://tc39.es/ecma402/#sec-properties-of-intl-durationformat-instances
  const slots = wm<object>()
  const resolvedCache = wm<() => object>()
  let simpleHandleCache: Record<string, object[]> = create(null)
  let simpleHandleLocs = 0
  let fullHandleCache: Record<string, object> = create(null)
  let fullHandleSize = 0
  let hasData = false
  let fastInitDepth = 0
  const deferredLoads: [number, string][] = []
  function invalidateCaches(): void {
    simpleHandleCache = create(null)
    simpleHandleLocs = 0
    fullHandleCache = create(null)
    fullHandleSize = 0
  }
  function flushDeferredLoads(): void {
    while (deferredLoads.length > 0) {
      const item = deferredLoads.shift()!
      if (item[0] === 2) check(nativeUnits(item[1]))
      else check(nativeLoad(item[0], item[1]))
    }
    invalidateCaches()
  }
  const root = globalThis as any
  const intl = root.Intl || (root.Intl = {})
  const canonicalize = intl.getCanonicalLocales
  if (typeof canonicalize !== 'function')
    throw new BadReceiver(
      'Install Intl.getCanonicalLocales before DurationFormat'
    )
  const fields = [
    'years',
    'months',
    'weeks',
    'days',
    'hours',
    'minutes',
    'seconds',
    'milliseconds',
    'microseconds',
    'nanoseconds',
  ]
  const displayFields = [
    'yearsDisplay',
    'monthsDisplay',
    'weeksDisplay',
    'daysDisplay',
    'hoursDisplay',
    'minutesDisplay',
    'secondsDisplay',
    'millisecondsDisplay',
    'microsecondsDisplay',
    'nanosecondsDisplay',
  ]
  const styleNames = ['long', 'short', 'narrow', 'digital'] as const
  const unitStyleNames = [
    'long',
    'short',
    'narrow',
    'numeric',
    '2-digit',
  ] as const
  const displayNames = ['always', 'auto'] as const
  const partTypeNames = [
    'literal',
    'integer',
    'group',
    'decimal',
    'fraction',
    'minusSign',
    'plusSign',
    'unit',
    'nan',
    'infinity',
    'compact',
    'exponentSeparator',
    'exponentMinusSign',
    'exponentInteger',
    'percentSign',
    'currency',
    'approximatelySign',
  ]
  const partUnitNames = [
    undefined,
    'year',
    'month',
    'week',
    'day',
    'hour',
    'minute',
    'second',
    'millisecond',
    'microsecond',
    'nanosecond',
  ]
  const temporalReaders: {
    constructor: any
    from: Function
    getters: ((this: object) => number)[]
  }[] = []
  function addTemporalNamespace(namespace: any): void {
    const constructor = namespace?.Duration
    if (!constructor) return
    for (let index = 0; index < temporalReaders.length; index++)
      if (temporalReaders[index].constructor === constructor) return
    const from = constructor.from
    if (typeof from !== 'function') return
    const getters: ((this: object) => number)[] = []
    for (let index = 0; index < fields.length; index++) {
      const getter = getDescriptor(constructor.prototype, fields[index])?.get
      if (typeof getter !== 'function') return
      getters[index] = getter
    }
    temporalReaders[temporalReaders.length] = {constructor, from, getters}
  }
  addTemporalNamespace(root.Temporal)
  function check(status: number): void {
    if (status === 0) return
    if (status === 4) throw new BadReceiver('Invalid Intl.DurationFormat value')
    if (status === 5)
      throw new BadData('Missing Intl.DurationFormat dependency data')
    throw new BadOption(
      'Invalid Intl.DurationFormat option, value or locale data'
    )
  }
  function decoded(value: string | number): any {
    if (typeof value === 'number') check(value)
    return parse(value as string)
  }
  function handle(value: object | number): object {
    if (typeof value === 'number') check(value)
    return value as object
  }
  function buildResolvedFactory(
    locale: string,
    numberingSystem: string,
    style: number,
    unitStylesBits: number,
    unitDisplaysBits: number,
    fractionalDigits: number
  ): () => object {
    const resolvedStyle = styleNames[style]
    const years = unitStyleNames[unitStylesBits & 7]
    const months = unitStyleNames[(unitStylesBits >>> 3) & 7]
    const weeks = unitStyleNames[(unitStylesBits >>> 6) & 7]
    const days = unitStyleNames[(unitStylesBits >>> 9) & 7]
    const hours = unitStyleNames[(unitStylesBits >>> 12) & 7]
    const minutes = unitStyleNames[(unitStylesBits >>> 15) & 7]
    const seconds = unitStyleNames[(unitStylesBits >>> 18) & 7]
    const milliseconds = unitStyleNames[(unitStylesBits >>> 21) & 7]
    const microseconds = unitStyleNames[(unitStylesBits >>> 24) & 7]
    const nanoseconds = unitStyleNames[(unitStylesBits >>> 27) & 7]
    const yearsDisplay = displayNames[unitDisplaysBits & 1]
    const monthsDisplay = displayNames[(unitDisplaysBits >>> 1) & 1]
    const weeksDisplay = displayNames[(unitDisplaysBits >>> 2) & 1]
    const daysDisplay = displayNames[(unitDisplaysBits >>> 3) & 1]
    const hoursDisplay = displayNames[(unitDisplaysBits >>> 4) & 1]
    const minutesDisplay = displayNames[(unitDisplaysBits >>> 5) & 1]
    const secondsDisplay = displayNames[(unitDisplaysBits >>> 6) & 1]
    const millisecondsDisplay = displayNames[(unitDisplaysBits >>> 7) & 1]
    const microsecondsDisplay = displayNames[(unitDisplaysBits >>> 8) & 1]
    const nanosecondsDisplay = displayNames[(unitDisplaysBits >>> 9) & 1]
    if (fractionalDigits < 0) {
      return () => ({
        locale,
        numberingSystem,
        style: resolvedStyle,
        years,
        yearsDisplay,
        months,
        monthsDisplay,
        weeks,
        weeksDisplay,
        days,
        daysDisplay,
        hours,
        hoursDisplay,
        minutes,
        minutesDisplay,
        seconds,
        secondsDisplay,
        milliseconds,
        millisecondsDisplay,
        microseconds,
        microsecondsDisplay,
        nanoseconds,
        nanosecondsDisplay,
      })
    }
    return () => ({
      locale,
      numberingSystem,
      style: resolvedStyle,
      years,
      yearsDisplay,
      months,
      monthsDisplay,
      weeks,
      weeksDisplay,
      days,
      daysDisplay,
      hours,
      hoursDisplay,
      minutes,
      minutesDisplay,
      seconds,
      secondsDisplay,
      milliseconds,
      millisecondsDisplay,
      microseconds,
      microsecondsDisplay,
      nanoseconds,
      nanosecondsDisplay,
      fractionalDigits,
    })
  }
  function slot(receiver: unknown): object {
    const value = slots.get(receiver as object)
    if (!value)
      throw new BadReceiver('Incompatible Intl.DurationFormat receiver')
    return value
  }
  function intField(value: unknown): number {
    const numeric = +(value as any)
    // ECMA-402 §13.5.2 rejects non-integral coercion results.
    // https://tc39.es/ecma402/#sec-tointegerifintegral
    if (!integer(numeric))
      throw new BadOption('Duration fields must be finite integers')
    return numeric
  }
  function format(receiver: unknown, input: any, toParts: boolean): any {
    // ECMA-402 §§13.3.3–13.3.4 steps 2–4 check the receiver before reading fields.
    // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.format
    // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.formatToParts
    const model = slot(receiver)
    if (typeof input === 'string' && temporalReaders.length) {
      const reader = temporalReaders[temporalReaders.length - 1]
      input = apply(reader.from, reader.constructor, [input])
    }
    let v0 = 0,
      v1 = 0,
      v2 = 0,
      v3 = 0,
      v4 = 0,
      v5 = 0,
      v6 = 0,
      v7 = 0,
      v8 = 0,
      v9 = 0
    let defined = 0
    if (
      input !== null &&
      (typeof input === 'object' || typeof input === 'function')
    ) {
      let branded = false
      for (
        let readerIndex = 0;
        readerIndex < temporalReaders.length;
        readerIndex++
      ) {
        const temporalGetters = temporalReaders[readerIndex].getters
        try {
          v0 = apply(temporalGetters[0], input, [])
          branded = true
        } catch {
          /* Ordinary records keep their specified getter order. */
        }
        if (branded) {
          v1 = apply(temporalGetters[1], input, [])
          v2 = apply(temporalGetters[2], input, [])
          v3 = apply(temporalGetters[3], input, [])
          v4 = apply(temporalGetters[4], input, [])
          v5 = apply(temporalGetters[5], input, [])
          v6 = apply(temporalGetters[6], input, [])
          v7 = apply(temporalGetters[7], input, [])
          v8 = apply(temporalGetters[8], input, [])
          v9 = apply(temporalGetters[9], input, [])
          defined = 1023
          break
        }
      }
      if (!branded) {
        // Read in exact ECMA-402 alphabetical order: days, hours, microseconds,
        // milliseconds, minutes, months, nanoseconds, seconds, weeks, years.
        let raw = input.days
        if (raw !== undefined) {
          v3 = intField(raw)
          defined |= 8
        }
        raw = input.hours
        if (raw !== undefined) {
          v4 = intField(raw)
          defined |= 16
        }
        raw = input.microseconds
        if (raw !== undefined) {
          v8 = intField(raw)
          defined |= 256
        }
        raw = input.milliseconds
        if (raw !== undefined) {
          v7 = intField(raw)
          defined |= 128
        }
        raw = input.minutes
        if (raw !== undefined) {
          v5 = intField(raw)
          defined |= 32
        }
        raw = input.months
        if (raw !== undefined) {
          v1 = intField(raw)
          defined |= 2
        }
        raw = input.nanoseconds
        if (raw !== undefined) {
          v9 = intField(raw)
          defined |= 512
        }
        raw = input.seconds
        if (raw !== undefined) {
          v6 = intField(raw)
          defined |= 64
        }
        raw = input.weeks
        if (raw !== undefined) {
          v2 = intField(raw)
          defined |= 4
        }
        raw = input.years
        if (raw !== undefined) {
          v0 = intField(raw)
          defined |= 1
        }
      }
    } else if (typeof input === 'string') {
      throw new BadOption('Invalid duration format')
    } else {
      throw new BadReceiver('Invalid duration')
    }
    // ECMA-402 §13.5.3 steps 23–25 validate the record after all JS reads.
    // https://tc39.es/ecma402/#sec-todurationrecord
    const out = toParts
      ? nativeFormatParts(
          model,
          v0,
          v1,
          v2,
          v3,
          v4,
          v5,
          v6,
          v7,
          v8,
          v9,
          defined
        )
      : nativeFormatUtf8(model, v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, defined)
    if (typeof out === 'number') check(out)
    if (!toParts) return out
    const flat = out as unknown[]
    const count = flat.length >>> 1
    const result = new Array(count)
    for (let i = 0, j = 0; i < count; i++, j += 2) {
      const meta = flat[j]
      const value = flat[j + 1] as string
      if (typeof meta === 'number') {
        const type = partTypeNames[meta & 255]
        const unitCode = meta >>> 8
        result[i] =
          unitCode === 0
            ? {type, value}
            : {type, value, unit: partUnitNames[unitCode]}
      } else {
        const custom = meta as [string, string | undefined]
        const type = custom[0]
        const unit = custom[1]
        result[i] = unit === undefined ? {type, value} : {type, value, unit}
      }
    }
    return result
  }
  function cacheSimple(locKey: string, flags: number, model: object): void {
    if (locKey.length > 64) return
    let byFlags = simpleHandleCache[locKey]
    if (byFlags === undefined) {
      if (simpleHandleLocs >= 32) {
        simpleHandleCache = create(null)
        simpleHandleLocs = 0
      }
      byFlags = []
      simpleHandleCache[locKey] = byFlags
      simpleHandleLocs++
    }
    byFlags[flags] = model
  }
  // ECMA-402 §13.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-intl-durationformat-constructor
  class DurationFormat extends null {
    // ECMA-402 §13.1.1 steps 1–2 allocate from NewTarget.
    // https://tc39.es/ecma402/#sec-Intl.DurationFormat
    constructor(
      locales: unknown = undefined,
      optionsInput: unknown = undefined
    ) {
      let receiver: object
      if (new.target === DurationFormat) {
        receiver = create(prototype)
      } else {
        const requestedPrototype = new.target.prototype
        receiver = create(
          isObj(requestedPrototype) ? requestedPrototype : prototype
        )
      }
      // ECMA-402 §13.1.1 steps 3–11 resolve locale and numbering before style.
      // https://tc39.es/ecma402/#sec-Intl.DurationFormat
      // ECMA-402 §9.2.8 steps 2–7 canonicalize locales before reading options.
      // https://tc39.es/ecma402/#sec-resolveoptions
      const requested = canon(locales, canonicalize, intl)
      if (optionsInput === undefined) {
        if (requested === undefined || typeof requested === 'string') {
          const locKey = requested === undefined ? '\x01' : requested
          const byFlags = simpleHandleCache[locKey]
          if (byFlags !== undefined) {
            const cached = byFlags[2]
            if (cached !== undefined) {
              slots.set(receiver, cached)
              return receiver
            }
          }
          const model = handle(
            nativeCreateTyped(requested, 0, undefined, 1, 0, 0, undefined)
          )
          hasData = true
          cacheSimple(locKey, 2, model)
          slots.set(receiver, model)
          return receiver
        }
        const model = handle(
          nativeCreateTyped(requested, 0, undefined, 1, 0, 0, undefined)
        )
        hasData = true
        slots.set(receiver, model)
        return receiver
      }
      const opts = toOpts(optionsInput, true)
      const rawMatcher = opts.localeMatcher
      const lookup =
        rawMatcher === undefined
          ? 0
          : rawMatcher === 'best fit'
            ? 0
            : rawMatcher === 'lookup'
              ? 1
              : optIdxVal(rawMatcher, 'localeMatcher', matchers, errOpt) === 0
                ? 1
                : 0
      const rawSystem = opts.numberingSystem
      let system: string | undefined
      if (rawSystem !== undefined) {
        system = `${rawSystem}`
        if (!uType(system)) throw new BadOption('Invalid numberingSystem')
      }
      let construction: object | undefined
      if (!hasData) {
        construction = handle(nativeBeginTyped(requested, lookup, system))
      }
      fastInitDepth++
      try {
        // ECMA-402 §13.1.1 steps 12–15 read style, then unit options in table order.
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat
        const rawStyle = opts.style
        const baseStyle =
          rawStyle === undefined
            ? 1
            : rawStyle === 'short'
              ? 1
              : rawStyle === 'long'
                ? 0
                : rawStyle === 'narrow'
                  ? 2
                  : rawStyle === 'digital'
                    ? 3
                    : optIdxVal(rawStyle, 'style', styleNames, errOpt)
        // ECMA-402 §13.5.6 steps 1 and 5–7 validate style before reading display,
        // and validate display + preceding style before moving to the next unit.
        // https://tc39.es/ecma402/#sec-getdurationunitoptions
        let unitStylesBits = 0
        let unitDisplaysBits = 0
        let firstVal: unknown
        let stop = 20
        if ((firstVal = opts.years) !== undefined) stop = 0
        else if ((firstVal = opts.yearsDisplay) !== undefined) stop = 1
        else if ((firstVal = opts.months) !== undefined) stop = 2
        else if ((firstVal = opts.monthsDisplay) !== undefined) stop = 3
        else if ((firstVal = opts.weeks) !== undefined) stop = 4
        else if ((firstVal = opts.weeksDisplay) !== undefined) stop = 5
        else if ((firstVal = opts.days) !== undefined) stop = 6
        else if ((firstVal = opts.daysDisplay) !== undefined) stop = 7
        else if ((firstVal = opts.hours) !== undefined) stop = 8
        else if ((firstVal = opts.hoursDisplay) !== undefined) stop = 9
        else if ((firstVal = opts.minutes) !== undefined) stop = 10
        else if ((firstVal = opts.minutesDisplay) !== undefined) stop = 11
        else if ((firstVal = opts.seconds) !== undefined) stop = 12
        else if ((firstVal = opts.secondsDisplay) !== undefined) stop = 13
        else if ((firstVal = opts.milliseconds) !== undefined) stop = 14
        else if ((firstVal = opts.millisecondsDisplay) !== undefined) stop = 15
        else if ((firstVal = opts.microseconds) !== undefined) stop = 16
        else if ((firstVal = opts.microsecondsDisplay) !== undefined) stop = 17
        else if ((firstVal = opts.nanoseconds) !== undefined) stop = 18
        else if ((firstVal = opts.nanosecondsDisplay) !== undefined) stop = 19
        if (stop < 20) {
          let previous = 0 // 0=none, 1=long, 2=short, 3=narrow, 4=numeric, 5=2-digit, 6=fractional
          for (let index = 0; index < 10; index++) {
            const sPos = index << 1
            const rawUnitStyle =
              sPos < stop
                ? undefined
                : sPos === stop
                  ? firstVal
                  : opts[fields[index]]
            const inputStyle =
              rawUnitStyle === undefined
                ? 0
                : optIdxVal(
                    rawUnitStyle,
                    fields[index],
                    unitStyleNames,
                    errOpt
                  ) + 1
            const isClock = index >= 4 && index <= 6
            const isSubsecond = index >= 7
            if (
              (inputStyle === 4 || inputStyle === 5) &&
              !isClock &&
              !(inputStyle === 4 && isSubsecond)
            )
              throw new BadOption(errOpt + fields[index])
            let displayDefault = 1 // 1=always, 2=auto
            let resolvedStyle: number
            if (inputStyle !== 0) {
              resolvedStyle = inputStyle
            } else if (baseStyle === 3) {
              if (!isClock) displayDefault = 2
              resolvedStyle = isClock || isSubsecond ? 4 : 2
            } else if (previous === 4 || previous === 5 || previous === 6) {
              if (index !== 5 && index !== 6) displayDefault = 2
              resolvedStyle = 4
            } else {
              displayDefault = 2
              resolvedStyle = baseStyle === 0 ? 1 : baseStyle === 2 ? 3 : 2
            }
            if (resolvedStyle === 4 && isSubsecond) {
              resolvedStyle = 6
              displayDefault = 2
            }
            const dPos = sPos + 1
            const rawDisplay =
              dPos < stop
                ? undefined
                : dPos === stop
                  ? firstVal
                  : opts[displayFields[index]]
            const inputDisplay =
              rawDisplay === undefined
                ? 0
                : rawDisplay === 'always'
                  ? 1
                  : rawDisplay === 'auto'
                    ? 2
                    : optIdxVal(
                        rawDisplay,
                        displayFields[index],
                        displayNames,
                        errOpt
                      ) + 1
            const resolvedDisplay =
              inputDisplay === 0 ? displayDefault : inputDisplay
            if (
              (resolvedDisplay === 1 && resolvedStyle === 6) ||
              (previous === 6 && resolvedStyle !== 6) ||
              ((previous === 4 || previous === 5) &&
                resolvedStyle !== 4 &&
                resolvedStyle !== 5 &&
                resolvedStyle !== 6)
            )
              throw new BadOption(errOpt + displayFields[index])
            if (
              (index === 5 || index === 6) &&
              (previous === 4 || previous === 5)
            ) {
              resolvedStyle = 5
            }
            if (index >= 4 && index <= 8) previous = resolvedStyle
            unitStylesBits |= inputStyle << (index * 3)
            unitDisplaysBits |= inputDisplay << (index * 2)
          }
        }
        // ECMA-402 §13.1.1 steps 16–17 read fractionalDigits last.
        // https://tc39.es/ecma402/#sec-Intl.DurationFormat
        const rawDigits = opts.fractionalDigits
        const digits = rawDigits === undefined ? undefined : +rawDigits
        const uStyles = unitStylesBits >>> 0
        const uDisplays = unitDisplaysBits >>> 0
        if (construction !== undefined) {
          const model = handle(
            nativeFinishTyped(
              construction,
              baseStyle,
              uStyles,
              uDisplays,
              digits
            )
          )
          hasData = true
          if (
            (requested === undefined || typeof requested === 'string') &&
            system === undefined &&
            uStyles === 0 &&
            uDisplays === 0 &&
            digits === undefined
          ) {
            cacheSimple(
              requested === undefined ? '\x01' : requested,
              lookup | (baseStyle << 1),
              model
            )
          }
          slots.set(receiver, model)
          return receiver
        }
        if (requested === undefined || typeof requested === 'string') {
          const locKey = requested === undefined ? '\x01' : requested
          if (
            system === undefined &&
            uStyles === 0 &&
            uDisplays === 0 &&
            digits === undefined
          ) {
            const flags = lookup | (baseStyle << 1)
            const byFlags = simpleHandleCache[locKey]
            if (byFlags !== undefined) {
              const cached = byFlags[flags]
              if (cached !== undefined) {
                slots.set(receiver, cached)
                return receiver
              }
            }
            const model = handle(
              nativeCreateTyped(
                requested,
                lookup,
                undefined,
                baseStyle,
                0,
                0,
                undefined
              )
            )
            cacheSimple(locKey, flags, model)
            slots.set(receiver, model)
            return receiver
          }
          const cacheKey =
            locKey +
            '\x00' +
            lookup +
            '\x00' +
            (system ?? '') +
            '\x00' +
            baseStyle +
            '\x00' +
            uStyles +
            '\x00' +
            uDisplays +
            '\x00' +
            (digits === undefined ? '' : digits)
          const cached = fullHandleCache[cacheKey]
          if (cached !== undefined) {
            slots.set(receiver, cached)
            return receiver
          }
          const model = handle(
            nativeCreateTyped(
              requested,
              lookup,
              system,
              baseStyle,
              uStyles,
              uDisplays,
              digits
            )
          )
          if (cacheKey.length <= 128) {
            if (fullHandleSize >= 64) {
              fullHandleCache = create(null)
              fullHandleSize = 0
            }
            fullHandleCache[cacheKey] = model
            fullHandleSize++
          }
          slots.set(receiver, model)
          return receiver
        }
        const model = handle(
          nativeCreateTyped(
            requested,
            lookup,
            system,
            baseStyle,
            uStyles,
            uDisplays,
            digits
          )
        )
        slots.set(receiver, model)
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
      // ECMA-402 §13.2.2 steps 2–3 canonicalize locales before filtering.
      // https://tc39.es/ecma402/#sec-Intl.DurationFormat.supportedLocalesOf
      const requested = apply(canonicalize, intl, [locales]) as string[]
      const matcher = optIdx(
        toOpts(optionsInput),
        'localeMatcher',
        matchers,
        1,
        errOpt
      )
      const out = nativeSupportedTyped(requested, matcher === 0 ? 1 : 0)
      if (typeof out === 'number') check(out)
      return out as string[]
    }
    static __addNumberFormatData(...packs: unknown[]): void {
      load(0, packs)
    }
    static __addListFormatData(...packs: unknown[]): void {
      load(1, packs)
    }
    static __addNumberFormatUnitData(pack: unknown): void {
      if (typeof pack !== 'string')
        throw new BadReceiver('Expected number unit JSON string')
      if (fastInitDepth > 0) {
        deferredLoads.push([2, pack])
        return
      }
      check(nativeUnits(pack))
      invalidateCaches()
    }
    static getDefaultLocale(): string {
      return decoded(nativeInfo()).default
    }
  }
  function load(kind: number, packs: unknown[]): void {
    for (let index = 0; index < packs.length; index++) {
      const pack = packs[index]
      if (typeof pack !== 'string')
        throw new BadReceiver('Expected native locale JSON string')
      if (fastInitDepth > 0) {
        deferredLoads.push([kind, pack])
        continue
      }
      check(nativeLoad(kind, pack))
      invalidateCaches()
    }
  }
  // ECMA-402 §§13.2.1 and 13.3.1: class syntax supplies both prototype links.
  // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype
  // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.constructor
  //
  // ECMA-402 §13.3 Ordinary prototype inherits Object.prototype and has no instance slots.
  // https://tc39.es/ecma402/#sec-properties-of-intl-durationformat-prototype-object
  const prototype = DurationFormat.prototype
  setPrototype(prototype, objectPrototype)
  const methods = {
    format(this: unknown, duration: unknown): string {
      return format(this, duration, false)
    },
    // ECMA-402 §13.3.4 uses the same record conversion as format.
    // https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.formatToParts
    formatToParts(this: unknown, duration: unknown): object[] {
      return format(this, duration, true)
    },
    resolvedOptions(this: unknown): object {
      // ECMA-402 §13.3.2 https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype.resolvedOptions
      const model = slot(this)
      let make = resolvedCache.get(model)
      if (make === undefined) {
        const out = nativeResolvedTyped(model, buildResolvedFactory)
        if (typeof out === 'number') check(out)
        make = out as () => object
        resolvedCache.set(model, make)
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
    prop(prototype, names[index], methods[names[index]])
  // ECMA-402 §13.3.5 https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype-%symbol.tostringtag%
  prop(prototype, Symbol.toStringTag, 'Intl.DurationFormat', false, false)
  prop(DurationFormat, 'polyfilled', true)
  prop(DurationFormat, '__addTemporalNamespace', addTemporalNamespace)
  const available = create(null)
  available.get = methods.getAvailableLocales
  available.configurable = true
  define(DurationFormat, 'availableLocales', available)
  // ECMA-402 §8.2.4 exposes %Intl.DurationFormat% on Intl.
  // https://tc39.es/ecma402/#sec-intl.durationformat-intro
  prop(intl, 'DurationFormat', DurationFormat)
})
