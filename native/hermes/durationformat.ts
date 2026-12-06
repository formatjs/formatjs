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
    ) => object
  ) => object | number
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
  const apply = Reflect.apply,
    create = Object.create,
    define = Object.defineProperty
  const object = Object,
    objectPrototype = Object.prototype,
    setPrototype = Object.setPrototypeOf
  const parse = JSON.parse,
    charCodeAt = String.prototype.charCodeAt
  const getSlot = WeakMap.prototype.get,
    setSlot = WeakMap.prototype.set
  const getDescriptor = Object.getOwnPropertyDescriptor
  const integer = Number.isInteger
  const SetConstructor = Set,
    setAdd = Set.prototype.add
  const BadReceiver = TypeError,
    BadOption = RangeError,
    BadData = Error
  // ECMA-402 §13.4 Instance slots live in the native handle.
  // https://tc39.es/ecma402/#sec-properties-of-intl-durationformat-instances
  const slots = new WeakMap<object, object>()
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
  const readOrder = [3, 4, 8, 7, 5, 1, 9, 6, 2, 0]
  const styleNames = ['long', 'short', 'narrow', 'digital']
  const unitStyleNames = ['long', 'short', 'narrow', 'numeric', '2-digit']
  const displayNames = ['always', 'auto']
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
  function makeResolved(
    locale: string,
    numberingSystem: string,
    style: number,
    unitStylesBits: number,
    unitDisplaysBits: number,
    fractionalDigits: number
  ): object {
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
    return fractionalDigits < 0
      ? {
          locale,
          numberingSystem,
          style: styleNames[style],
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
        }
      : {
          locale,
          numberingSystem,
          style: styleNames[style],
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
        }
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
  // ECMA-402 §§9.2.8 step 3 and 9.2.9 step 1 use different option coercions.
  // https://tc39.es/ecma402/#sec-resolveoptions
  // https://tc39.es/ecma402/#sec-filterlocales
  function options(value: unknown, strict = false): any {
    if (value === undefined) return create(null)
    if (
      value === null ||
      (strict && typeof value !== 'object' && typeof value !== 'function')
    )
      throw new BadReceiver('options must be an object')
    return object(value)
  }
  function option(
    opts: any,
    key: string,
    choices: string[] | undefined
  ): string | undefined {
    const value = opts[key]
    if (value === undefined) return undefined
    const text = `${value}`
    if (choices === undefined) return text
    for (let index = 0; index < choices.length; index++)
      if (text === choices[index]) return text
    throw new BadOption('Invalid Intl.DurationFormat option: ' + key)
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
  function slot(receiver: unknown): object {
    const value = apply(getSlot, slots, [receiver])
    if (!value)
      throw new BadReceiver('Incompatible Intl.DurationFormat receiver')
    return value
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
        for (let position = 0; position < readOrder.length; position++) {
          const index = readOrder[position],
            value = input[fields[index]]
          if (value !== undefined) {
            const numeric = +value
            // ECMA-402 §13.5.2 rejects non-integral coercion results.
            // https://tc39.es/ecma402/#sec-tointegerifintegral
            if (!integer(numeric))
              throw new BadOption('Duration fields must be finite integers')
            defined |= 1 << index
            if (index === 0) v0 = numeric
            else if (index === 1) v1 = numeric
            else if (index === 2) v2 = numeric
            else if (index === 3) v3 = numeric
            else if (index === 4) v4 = numeric
            else if (index === 5) v5 = numeric
            else if (index === 6) v6 = numeric
            else if (index === 7) v7 = numeric
            else if (index === 8) v8 = numeric
            else v9 = numeric
          }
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
  // ECMA-402 §13.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-intl-durationformat-constructor
  class DurationFormat extends null {
    // ECMA-402 §13.1.1 steps 1–2 allocate from NewTarget.
    // https://tc39.es/ecma402/#sec-Intl.DurationFormat
    constructor(
      locales: unknown = undefined,
      optionsInput: unknown = undefined
    ) {
      const requestedPrototype = new.target.prototype
      const receiver = create(
        requestedPrototype !== null &&
          (typeof requestedPrototype === 'object' ||
            typeof requestedPrototype === 'function')
          ? requestedPrototype
          : prototype
      )
      // ECMA-402 §13.1.1 steps 3–11 resolve locale and numbering before style.
      // https://tc39.es/ecma402/#sec-Intl.DurationFormat
      // ECMA-402 §9.2.8 steps 2–7 canonicalize locales before reading options.
      // https://tc39.es/ecma402/#sec-resolveoptions
      const requested = apply(canonicalize, intl, [locales]) as string[]
      if (optionsInput === undefined) {
        const model = handle(
          nativeCreateTyped(requested, 0, undefined, 1, 0, 0, undefined)
        )
        apply(setSlot, slots, [receiver, model])
        return receiver
      }
      const opts = options(optionsInput, true)
      const matcher = option(opts, 'localeMatcher', ['lookup', 'best fit'])
      const system = option(opts, 'numberingSystem', undefined)
      if (system !== undefined && !unicodeType(system))
        throw new BadOption('Invalid numberingSystem')
      const construction = handle(
        nativeBeginTyped(requested, matcher === 'lookup' ? 1 : 0, system)
      )
      // ECMA-402 §13.1.1 steps 12–15 read style, then unit options in table order.
      // https://tc39.es/ecma402/#sec-Intl.DurationFormat
      const styleText = option(opts, 'style', styleNames)
      const baseStyle =
        styleText === undefined
          ? 1
          : styleText === 'long'
            ? 0
            : styleText === 'short'
              ? 1
              : styleText === 'narrow'
                ? 2
                : 3
      // ECMA-402 §13.5.6 steps 1 and 5–7 validate style before reading display,
      // and validate display + preceding style before moving to the next unit.
      // https://tc39.es/ecma402/#sec-getdurationunitoptions
      let previous = 0 // 0=none, 1=long, 2=short, 3=narrow, 4=numeric, 5=2-digit, 6=fractional
      let unitStylesBits = 0
      let unitDisplaysBits = 0
      for (let index = 0; index < 10; index++) {
        const rawStyle = option(opts, fields[index], unitStyleNames)
        const inputStyle =
          rawStyle === undefined
            ? 0
            : rawStyle === 'long'
              ? 1
              : rawStyle === 'short'
                ? 2
                : rawStyle === 'narrow'
                  ? 3
                  : rawStyle === 'numeric'
                    ? 4
                    : 5
        const isClock = index >= 4 && index <= 6
        const isSubsecond = index >= 7
        if (
          (inputStyle === 4 || inputStyle === 5) &&
          !isClock &&
          !(inputStyle === 4 && isSubsecond)
        )
          throw new BadOption(
            'Invalid Intl.DurationFormat option: ' + fields[index]
          )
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
        const rawDisplay = option(opts, displayFields[index], displayNames)
        const inputDisplay =
          rawDisplay === undefined ? 0 : rawDisplay === 'always' ? 1 : 2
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
          throw new BadOption(
            'Invalid Intl.DurationFormat option: ' + displayFields[index]
          )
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
      // ECMA-402 §13.1.1 steps 16–17 read fractionalDigits last.
      // https://tc39.es/ecma402/#sec-Intl.DurationFormat
      const rawDigits = opts.fractionalDigits
      const digits = rawDigits === undefined ? undefined : +rawDigits
      const model = handle(
        nativeFinishTyped(
          construction,
          baseStyle,
          unitStylesBits >>> 0,
          unitDisplaysBits >>> 0,
          digits
        )
      )
      apply(setSlot, slots, [receiver, model])
      return receiver
    }
    static supportedLocalesOf(
      locales: unknown,
      optionsInput: unknown = undefined
    ): string[] {
      // ECMA-402 §13.2.2 steps 2–3 canonicalize locales before filtering.
      // https://tc39.es/ecma402/#sec-Intl.DurationFormat.supportedLocalesOf
      const requested = apply(canonicalize, intl, [locales]) as string[]
      const matcher = option(options(optionsInput), 'localeMatcher', [
        'lookup',
        'best fit',
      ])
      const out = nativeSupportedTyped(requested, matcher === 'lookup' ? 1 : 0)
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
      check(nativeUnits(pack))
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
      check(nativeLoad(kind, pack))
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
      const out = nativeResolvedTyped(slot(this), makeResolved)
      if (typeof out === 'number') check(out)
      return out as object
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
  // ECMA-402 §13.3.5 https://tc39.es/ecma402/#sec-Intl.DurationFormat.prototype-%symbol.tostringtag%
  property(prototype, Symbol.toStringTag, 'Intl.DurationFormat', false, false)
  property(DurationFormat, 'polyfilled', true)
  property(DurationFormat, '__addTemporalNamespace', addTemporalNamespace)
  const available = create(null)
  available.get = methods.getAvailableLocales
  available.configurable = true
  define(DurationFormat, 'availableLocales', available)
  // ECMA-402 §8.2.4 exposes %Intl.DurationFormat% on Intl.
  // https://tc39.es/ecma402/#sec-intl.durationformat-intro
  property(intl, 'DurationFormat', DurationFormat)
})
