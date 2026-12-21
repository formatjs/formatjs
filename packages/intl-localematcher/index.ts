import {CanonicalizeLocaleList} from '#packages/intl-localematcher/abstract/CanonicalizeLocaleList.js'
import {ResolveLocale} from '#packages/intl-localematcher/abstract/ResolveLocale.js'
import {setDataProperty} from '#packages/intl-localematcher/abstract/intrinsics.js'
import {
  findBestMatch,
  splitUnicodeExtension,
} from '#packages/intl-localematcher/abstract/utils.js'

export interface Opts {
  algorithm: 'lookup' | 'best fit'
}

export function match(
  requestedLocales: readonly string[],
  availableLocales: readonly string[],
  defaultLocale: string,
  opts?: Opts
): string {
  const canonicalizedRequested = CanonicalizeLocaleList(requestedLocales)
  if (opts?.algorithm === 'lookup') {
    return ResolveLocale(
      availableLocales,
      canonicalizedRequested,
      {
        localeMatcher: 'lookup',
      },
      [],
      undefined,
      () => defaultLocale
    ).locale
  }

  // Keep public match() strictly ICU4J LocaleMatcher-conformant (no ECMA-402
  // BestFitMatcher prefix fallback).
  const noExtensionLocales: string[] = []
  for (let index = 0; index < canonicalizedRequested.length; index++) {
    setDataProperty(
      noExtensionLocales,
      `${index}`,
      splitUnicodeExtension(canonicalizedRequested[index]).locale
    )
  }
  return (
    findBestMatch(
      noExtensionLocales,
      availableLocales,
      undefined,
      defaultLocale,
      false
    ).matchedSupportedLocale ?? defaultLocale
  )
}

export {LocaleMatcher} from '#packages/intl-localematcher/locale-matcher.js'
export type {
  LocaleMatcherAlgorithm,
  LocaleMatcherOptions,
  LocaleMatchResult,
} from '#packages/intl-localematcher/locale-matcher.js'

export {
  FilterLocales,
  LookupSupportedLocales,
} from '#packages/intl-localematcher/abstract/LookupSupportedLocales.js'
export {ResolveLocale} from '#packages/intl-localematcher/abstract/ResolveLocale.js'
