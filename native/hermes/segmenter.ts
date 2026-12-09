// eslint-disable-next-line no-unused-expressions -- Hermes evaluates this factory.
;(function (native: {
  nativeCreateTyped: (
    locales: string[] | string | undefined,
    lookup: number,
    granularity: number
  ) => object | number
  nativeSupportedTyped: (
    locales: string[] | string | undefined,
    lookup: number
  ) => string[] | number
  nativeResolvedTyped: (
    handle: object,
    make: (locale: string, granularity: string) => () => object
  ) => (() => object) | number
  nativeSegment: (handle: object, input: string) => object | number
  nativeContaining: (
    handle: object,
    index: number
  ) => number | number[] | undefined
  nativeCursor: (handle: object) => object | number
  nativeNext: (handle: object) => number | number[] | undefined
}) {
  'use strict'
  const {
    nativeCreateTyped,
    nativeSupportedTyped,
    nativeResolvedTyped,
    nativeSegment,
    nativeContaining,
    nativeCursor,
    nativeNext,
  } = native
  const {
    wm,
    isObj,
    prop,
    opts: toOpts,
    optIdx,
    optIdxVal,
    canon,
    matchers,
  } = __intl
  const create = Object.create
  const define = Object.defineProperty
  const setPrototypeOf = Object.setPrototypeOf
  const getPrototypeOf = Object.getPrototypeOf
  const objectPrototype = Object.prototype
  const sliceCall = Function.prototype.call.bind(String.prototype.slice) as (
    s: string,
    start: number,
    end: number
  ) => string
  const trunc = Math.trunc
  const BadReceiver = TypeError
  const BadOption = RangeError
  const iteratorSymbol: typeof Symbol.iterator = Symbol.iterator
  const tagSymbol = Symbol.toStringTag
  const iteratorPrototype = getPrototypeOf(getPrototypeOf([][iteratorSymbol]()))
  // eslint-disable-next-line no-undef -- Hermes provides globalThis.
  const intl = globalThis.Intl
  const canonicalize = intl.getCanonicalLocales
  const models = wm<object>()
  const segments = wm<{handle: object; owner: unknown; input: string}>()
  const cursors = wm<{handle: object; owner: unknown; input: string}>()
  const resolvedCache = wm<() => object>()
  const granularities = ['grapheme', 'word', 'sentence']
  const errOpt = 'Invalid Intl.Segmenter option: '
  let handleCache: Record<string, object[]> = create(null)
  let handleCacheLocs = 0
  function buildResolvedFactory(
    locale: string,
    granularity: string
  ): () => object {
    return function makeResolved(): object {
      return {locale, granularity}
    }
  }
  function handle(result: object | number): object {
    if (typeof result === 'number')
      throw new BadOption('Invalid Intl.Segmenter options or locale')
    return result
  }
  function slot<T>(
    table: {get(key: object): T | undefined},
    receiver: unknown
  ): T {
    if (typeof receiver !== 'object' || receiver === null)
      throw new BadReceiver('Incompatible Intl.Segmenter receiver')
    const value = table.get(receiver)
    if (!value) throw new BadReceiver('Incompatible Intl.Segmenter receiver')
    return value
  }
  function record(
    value: number | number[] | undefined,
    input: string
  ): object | undefined {
    if (value === undefined) return undefined
    // CreateSegmentDataObject: ordinary record, specified property order, original input.
    // https://tc39.es/ecma402/#sec-createsegmentdataobject
    if (typeof value === 'number') {
      const low = value % 0x8000000
      const start = (value - low) / 0x8000000
      const len = low >>> 2
      const tag = low & 3
      const segment = sliceCall(input, start, start + len)
      return tag === 0
        ? {segment, index: start, input}
        : {segment, index: start, input, isWordLike: tag === 2}
    }
    const segment = sliceCall(input, value[0], value[1])
    const index = value[0]
    return value[2] === -1
      ? {segment, index, input}
      : {segment, index, input, isWordLike: value[2] === 1}
  }
  // ECMA-402 §19.2 Constructor inherits Function.prototype.
  // https://tc39.es/ecma402/#sec-properties-of-intl-segmenter-constructor
  //
  // ECMA-402 §19.1.1: read prototype, canonicalize, resolve, then read granularity.
  // https://tc39.es/ecma402/#sec-intl.segmenter
  class Segmenter extends null {
    constructor(
      locales: unknown = undefined,
      optionsInput: unknown = undefined
    ) {
      let receiver: object
      if (new.target === Segmenter) {
        receiver = create(prototype)
      } else {
        const requestedPrototype = new.target.prototype
        receiver = create(
          isObj(requestedPrototype) ? requestedPrototype : prototype
        )
      }
      const requested = canon(locales, canonicalize, intl)
      let lookup = 0
      let granularity = 0
      if (optionsInput !== undefined) {
        const opts = toOpts(optionsInput, true)
        const rawMatcher = opts.localeMatcher
        if (rawMatcher !== undefined) {
          lookup =
            rawMatcher === 'best fit'
              ? 0
              : rawMatcher === 'lookup'
                ? 1
                : optIdxVal(rawMatcher, 'localeMatcher', matchers, errOpt) === 0
                  ? 1
                  : 0
        }
        const rawGran = opts.granularity
        if (rawGran !== undefined) {
          granularity =
            rawGran === 'grapheme'
              ? 0
              : rawGran === 'word'
                ? 1
                : rawGran === 'sentence'
                  ? 2
                  : optIdxVal(rawGran, 'granularity', granularities, errOpt)
        }
      }
      if (requested === undefined || typeof requested === 'string') {
        const locKey = requested === undefined ? '\x01' : requested
        const flags = lookup | (granularity << 1)
        let byFlags = handleCache[locKey]
        if (byFlags !== undefined) {
          const cached = byFlags[flags]
          if (cached !== undefined) {
            models.set(receiver, cached)
            return receiver
          }
        }
        const model = handle(nativeCreateTyped(requested, lookup, granularity))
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
          byFlags[flags] = model
        }
        models.set(receiver, model)
        return receiver
      }
      const model = handle(nativeCreateTyped(requested, lookup, granularity))
      models.set(receiver, model)
      return receiver
    }
    static supportedLocalesOf(
      locales: unknown,
      optionsInput: unknown = undefined
    ): string[] {
      // CanonicalizeLocaleList precedes FilterLocales and option access.
      // https://tc39.es/ecma402/#sec-intl.segmenter.supportedlocalesof
      const requested = canon(locales, canonicalize, intl)
      let lookup = 0
      if (optionsInput !== undefined) {
        const opts = toOpts(optionsInput)
        lookup =
          optIdx(opts, 'localeMatcher', matchers, 1, errOpt) === 0 ? 1 : 0
      }
      const result = nativeSupportedTyped(requested, lookup)
      if (typeof result === 'number')
        throw new BadOption('Invalid Intl.Segmenter options or locale')
      return result
    }
  }
  // ECMA-402 §19.3.1: class syntax supplies the prototype's constructor.
  // https://tc39.es/ecma402/#sec-intl.segmenter.prototype.constructor
  //
  // ECMA-402 §19.3 Ordinary prototype inherits Object.prototype and has no instance slots.
  // https://tc39.es/ecma402/#sec-properties-of-intl-segmenter-prototype-object
  const prototype = Segmenter.prototype
  setPrototypeOf(prototype, objectPrototype)
  // ECMA-402 §19.5.2 and §19.6.2 use distinct intrinsic prototypes.
  // https://tc39.es/ecma402/#sec-%intlsegmentsprototype%-object
  // https://tc39.es/ecma402/#sec-%intlsegmentiteratorprototype%-object
  const segmentsPrototype = create(objectPrototype)
  const cursorPrototype = create(iteratorPrototype)
  const members = {
    segment(this: unknown, input: unknown): object {
      // Brand before ToString; keep original JS Segmenter alive through Segments.
      // https://tc39.es/ecma402/#sec-intl.segmenter.prototype.segment
      const model = slot(models, this)
      const value = `${input}`
      const result = create(segmentsPrototype)
      segments.set(result, {
        handle: handle(nativeSegment(model, value)),
        owner: this,
        input: value,
      })
      return result
    },
    resolvedOptions(this: unknown): object {
      // Fresh ordinary result with locale/granularity in table order.
      // https://tc39.es/ecma402/#sec-intl.segmenter.prototype.resolvedoptions
      const model = slot(models, this)
      let make = resolvedCache.get(model)
      if (make === undefined) {
        const out = nativeResolvedTyped(model, buildResolvedFactory)
        if (typeof out === 'number')
          throw new BadOption('Invalid Intl.Segmenter options or locale')
        make = out
        resolvedCache.set(model, make)
      }
      return make()
    },
  }
  const segmentMembers = {
    containing(this: unknown, index: unknown): object | undefined {
      // Brand then ToIntegerOrInfinity. Truncate before bounds: -0.5 becomes -0.
      // Unary + rejects BigInt (including coercion hooks) and Symbol.
      // https://tc39.es/ecma402/#sec-%intlsegmentsprototype%.containing
      const state = slot(segments, this)
      const number = +(index as any)
      const position = number !== number ? 0 : trunc(number)
      if (position < 0 || position >= state.input.length) return undefined
      return record(nativeContaining(state.handle, position), state.input)
    },
    [iteratorSymbol](this: unknown): object {
      // Independent cursor retains original constructing Segmenter and input.
      // ECMA-402 §19.6.1 initializes the cursor at zero.
      // https://tc39.es/ecma402/#sec-%intlsegmentsprototype%-%symbol.iterator%\n      // https://tc39.es/ecma402/#sec-createsegmentiterator
      const state = slot(segments, this)
      const result = create(cursorPrototype)
      cursors.set(result, {
        handle: handle(nativeCursor(state.handle)),
        owner: state.owner,
        input: state.input,
      })
      return result
    },
  }
  const cursorMembers = {
    next(this: unknown): object {
      // Each step returns fresh ordinary {value, done}; exhaustion stays exhausted.
      // https://tc39.es/ecma402/#sec-%intlsegmentiteratorprototype%.next
      const state = slot(cursors, this)
      const value = record(nativeNext(state.handle), state.input)
      return {value, done: value === undefined}
    },
  }
  prop(prototype, 'segment', members.segment)
  prop(prototype, 'resolvedOptions', members.resolvedOptions)
  // ECMA-402 §19.3.4 https://tc39.es/ecma402/#sec-intl.segmenter.prototype-%symbol.tostringtag%
  prop(prototype, tagSymbol, 'Intl.Segmenter', false, false)
  prop(segmentsPrototype, 'containing', segmentMembers.containing)
  prop(segmentsPrototype, iteratorSymbol, segmentMembers[iteratorSymbol])
  prop(cursorPrototype, 'next', cursorMembers.next)
  // https://tc39.es/ecma402/#sec-%intlsegmentiteratorprototype%.%symbol.tostringtag%
  prop(cursorPrototype, tagSymbol, 'Segmenter String Iterator', false, false)
  prop(Segmenter, 'polyfilled', true)
  // ECMA-402 §19.2.1 fixes the constructor's prototype property.
  // https://tc39.es/ecma402/#sec-intl.segmenter.prototype
  const descriptor = create(null)
  descriptor.writable = false
  define(Segmenter, 'prototype', descriptor)
  // ECMA-402 §8.2.10 exposes %Intl.Segmenter% on Intl.
  // https://tc39.es/ecma402/#sec-intl.segmenter-intro
  prop(intl, 'Segmenter', Segmenter)
})
