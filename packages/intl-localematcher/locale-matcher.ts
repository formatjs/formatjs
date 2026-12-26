import {BestAvailableLocale} from '#packages/intl-localematcher/abstract/BestAvailableLocale.js'
import {CanonicalizeLocaleList} from '#packages/intl-localematcher/abstract/CanonicalizeLocaleList.js'
import {
  arrayIndexOf,
  nullClassBase,
  RangeErrorConstructor,
  setDataProperty,
  TypeErrorConstructor,
} from '#packages/ecma262-abstract/intrinsics.js'
import {createFromConstructor} from '#packages/ecma262-abstract/intrinsics.js'
import {
  createLocaleListSnapshot,
  findBestMatch,
  splitUnicodeExtension,
} from '#packages/intl-localematcher/abstract/utils.js'

// ECMA-402 §9.2.11 GetOption needs the higher-layer abstract-operation package,
// which itself depends on this one. Read the single string option locally.
const objectCreate = Object.create

export type LocaleMatcherAlgorithm = 'lookup' | 'best fit'

export interface LocaleMatcherOptions {
  algorithm?: LocaleMatcherAlgorithm
}

/**
 * https://tc39.es/proposal-intl-localematcher/#sec-createlocalematchresult
 */
export interface LocaleMatchResult {
  locale: string
  requestedLocale: string
}

const ALGORITHMS: readonly LocaleMatcherAlgorithm[] = ['lookup', 'best fit']

interface LocaleMatcherSlots {
  availableLocales: readonly string[]
  algorithm: LocaleMatcherAlgorithm
}

// ECMA-402 §9.2.6 RequireInternalSlot: the private slots are not observable.
const matcherSlots = new WeakMap<object, LocaleMatcherSlots>()
const readSlots = matcherSlots.get.bind(matcherSlots)
const writeSlots = matcherSlots.set.bind(matcherSlots)

function requireSlots(value: unknown): LocaleMatcherSlots {
  const slots = readSlots(value as object)
  if (slots === undefined) {
    throw new TypeErrorConstructor(
      'Intl.LocaleMatcher method called on incompatible receiver'
    )
  }
  return slots
}

// ECMA-262 §7.3.36 GetOptionsObject, steps 1–3.
function getOptionsObject(options: unknown): object {
  if (options === undefined) {
    return objectCreate(null)
  }
  if (
    (typeof options === 'object' && options !== null) ||
    typeof options === 'function'
  ) {
    return options as object
  }
  throw new TypeErrorConstructor('Options must be an object')
}

// ECMA-402 §9.2.11 GetOption with a string type, a value list and a fallback.
function getStringOption(
  options: object,
  property: string,
  values: readonly string[],
  fallback: string
): string {
  const value = (options as Record<string, unknown>)[property]
  if (value === undefined) return fallback
  if (typeof value !== 'string') {
    throw new TypeErrorConstructor(`Option ${property} must be a string`)
  }
  if (arrayIndexOf(values, value) < 0) {
    throw new RangeErrorConstructor(
      `Value ${value} out of range for Intl.LocaleMatcher options property ${property}`
    )
  }
  return value
}

/**
 * https://tc39.es/proposal-intl-localematcher/#sec-createlocalematchresult
 */
function createLocaleMatchResult(
  locale: string,
  requestedLocale: string
): LocaleMatchResult {
  return {locale, requestedLocale}
}

interface ResolvedMatch {
  locale: string
  requestedLocale: string
}

/**
 * LookupMatchingLocaleByPrefix, extended with [[requestedLocale]].
 * https://tc39.es/proposal-intl-localematcher/#sec-locale-matching-operation-changes
 */
function lookupMatchingLocaleByPrefix(
  availableLocales: readonly string[],
  requestedLocales: readonly string[]
): ResolvedMatch | undefined {
  for (let index = 0; index < requestedLocales.length; index++) {
    const requestedLocale = requestedLocales[index]
    const {locale} = splitUnicodeExtension(requestedLocale)
    const matched = BestAvailableLocale(availableLocales, locale)
    if (matched) {
      return {locale: matched, requestedLocale}
    }
  }
  return undefined
}

/**
 * LookupMatchingLocaleByBestFit, extended with [[requestedLocale]].
 * Requested Unicode extensions never take part in the selection.
 * https://tc39.es/proposal-intl-localematcher/#sec-locale-matching-operation-changes
 */
function bestFitMatchingLocale(
  availableLocales: readonly string[],
  requestedLocales: readonly string[]
): ResolvedMatch | undefined {
  const noExtensionLocales: string[] = []
  for (let index = 0; index < requestedLocales.length; index++) {
    setDataProperty(
      noExtensionLocales,
      index,
      splitUnicodeExtension(requestedLocales[index]).locale
    )
  }
  // ECMA-402 §9.2.4 keeps best fit implementation-defined; no default fallback.
  const {matchedDesiredLocale, matchedSupportedLocale} = findBestMatch(
    noExtensionLocales,
    availableLocales,
    undefined,
    undefined,
    false
  )
  if (matchedSupportedLocale === undefined) return undefined
  // The winning request keeps its extensions; selection used its base tag.
  const index =
    matchedDesiredLocale === undefined
      ? -1
      : arrayIndexOf(noExtensionLocales, matchedDesiredLocale)
  return {
    locale: matchedSupportedLocale,
    requestedLocale:
      index < 0 ? matchedDesiredLocale! : requestedLocales[index],
  }
}

/**
 * BestFitLocaleMatch: pairwise acceptance for filter().
 * https://tc39.es/proposal-intl-localematcher/#sec-bestfitlocalematch
 */
function bestFitLocaleMatch(
  availableLocales: readonly string[],
  requestedLocale: string
): boolean {
  return (
    bestFitMatchingLocale(availableLocales, [requestedLocale]) !== undefined
  )
}

/**
 * Intl.LocaleMatcher ponyfill.
 * https://tc39.es/proposal-intl-localematcher/#localematcher-objects
 */
export class LocaleMatcher extends nullClassBase {
  // @ts-expect-error TS2377: extends null and returns its own receiver.
  // oxlint-disable-next-line constructor-super -- The constructor returns its allocated receiver.
  constructor(
    availableLocales?: string | readonly string[],
    options?: LocaleMatcherOptions
  ) {
    // ECMA-402 §9.2.6 uses NewTarget to allocate the branded receiver.
    // https://tc39.es/proposal-intl-localematcher/#sec-intl.localematcher
    const receiver = createFromConstructor(new.target, LocaleMatcher.prototype)
    // Step 4: CanonicalizeLocaleList copies and deduplicates the resources.
    const available = CanonicalizeLocaleList(availableLocales)
    // Step 5: available u extensions remain rejected provisionally.
    for (let index = 0; index < available.length; index++) {
      if (splitUnicodeExtension(available[index]).extension) {
        throw new RangeErrorConstructor(
          `Available locale ${available[index]} must not contain a Unicode locale extension`
        )
      }
    }
    // Steps 6–7: options are read once, after the available list is validated.
    const algorithm = getStringOption(
      getOptionsObject(options),
      'algorithm',
      ALGORITHMS,
      'best fit'
    ) as LocaleMatcherAlgorithm
    writeSlots(receiver, {
      availableLocales: createLocaleListSnapshot(available),
      algorithm,
    })
    return receiver
  }

  /**
   * https://tc39.es/proposal-intl-localematcher/#sec-intl.localematcher.prototype.match
   */
  match(
    requestedLocales?: string | readonly string[]
  ): LocaleMatchResult | undefined {
    const slots = requireSlots(this)
    const requested = CanonicalizeLocaleList(requestedLocales)
    const available = slots.availableLocales
    if (requested.length === 0 || available.length === 0) return undefined
    const match =
      slots.algorithm === 'lookup'
        ? lookupMatchingLocaleByPrefix(available, requested)
        : bestFitMatchingLocale(available, requested)
    if (match === undefined) return undefined
    return createLocaleMatchResult(match.locale, match.requestedLocale)
  }

  /**
   * https://tc39.es/proposal-intl-localematcher/#sec-intl.localematcher.prototype.matchall
   */
  matchAll(requestedLocales?: string | readonly string[]): LocaleMatchResult[] {
    const slots = requireSlots(this)
    const requested = CanonicalizeLocaleList(requestedLocales)
    const available = slots.availableLocales
    const results: LocaleMatchResult[] = []
    const seen: string[] = []
    for (let index = 0; index < requested.length; index++) {
      const match =
        slots.algorithm === 'lookup'
          ? lookupMatchingLocaleByPrefix(available, [requested[index]])
          : bestFitMatchingLocale(available, [requested[index]])
      // Step 7.a: a repeated resource is dropped without a second search.
      if (match !== undefined && arrayIndexOf(seen, match.locale) < 0) {
        setDataProperty(seen, seen.length, match.locale)
        setDataProperty(
          results,
          results.length,
          createLocaleMatchResult(match.locale, match.requestedLocale)
        )
      }
    }
    return results
  }

  /**
   * https://tc39.es/proposal-intl-localematcher/#sec-intl.localematcher.prototype.filter
   */
  filter(requestedLocales?: string | readonly string[]): LocaleMatchResult[] {
    const slots = requireSlots(this)
    const requested = CanonicalizeLocaleList(requestedLocales)
    const available = slots.availableLocales
    const results: LocaleMatchResult[] = []
    const seen: string[] = []
    // Lookup acceptance runs prefix lookup against each candidate alone.
    const single: string[][] = []
    for (let index = 0; index < available.length; index++) {
      single[index] = [available[index]]
    }
    for (let index = 0; index < requested.length; index++) {
      const requestedLocale = requested[index]
      for (let candidate = 0; candidate < available.length; candidate++) {
        const availableLocale = available[candidate]
        if (arrayIndexOf(seen, availableLocale) >= 0) continue
        const accepted =
          slots.algorithm === 'lookup'
            ? lookupMatchingLocaleByPrefix(single[candidate], [
                requestedLocale,
              ]) !== undefined
            : bestFitLocaleMatch(single[candidate], requestedLocale)
        if (accepted) {
          setDataProperty(seen, seen.length, availableLocale)
          setDataProperty(
            results,
            results.length,
            createLocaleMatchResult(availableLocale, requestedLocale)
          )
        }
      }
    }
    return results
  }
}

// ECMA-402 §9.2.6: the prototype object inherits Object.prototype.
// https://tc39.es/proposal-intl-localematcher/#sec-properties-of-intl-localematcher-prototype-object
Object.setPrototypeOf(LocaleMatcher.prototype, Object.prototype)

// ECMA-402 §9.2.6: the constructor's [[Prototype]] is %Function.prototype%.
Object.setPrototypeOf(LocaleMatcher, Function.prototype)

try {
  // https://tc39.es/proposal-intl-localematcher/#sec-intl.localematcher.prototype-tostringtag
  if (typeof Symbol !== 'undefined') {
    Object.defineProperty(LocaleMatcher.prototype, Symbol.toStringTag, {
      value: 'Intl.LocaleMatcher',
      writable: false,
      enumerable: false,
      configurable: true,
    })
  }

  // https://tc39.es/proposal-intl-localematcher/#sec-intl.localematcher
  Object.defineProperty(LocaleMatcher, 'length', {
    value: 1,
    writable: false,
    enumerable: false,
    configurable: true,
  })
} catch {
  // Meta fix so the constructor shape matches the proposal.
}
