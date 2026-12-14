import * as React from 'react'
import {IntlProvider} from 'react-intl'

export const SUPPORTED_LOCALES = [
  {code: 'en', label: 'English'},
  {code: 'es', label: 'Español'},
  {code: 'fr', label: 'Français'},
  {code: 'de', label: 'Deutsch'},
  {code: 'ja', label: '日本語'},
  {code: 'zh-Hans', label: '简体中文'},
  {code: 'pt-BR', label: 'Português (Brasil)'},
  {code: 'ko', label: '한국어'},
  {code: 'ar', label: 'العربية'},
] as const

export type SupportedLocale = (typeof SUPPORTED_LOCALES)[number]['code']

export const DEFAULT_LOCALE: SupportedLocale = 'en'

export const RTL_LOCALES: ReadonlySet<SupportedLocale> =
  new Set<SupportedLocale>(['ar'])

const STORAGE_KEY = 'formatjs-docs-locale'

type IntlMessages = React.ComponentProps<typeof IntlProvider>['messages']

const compiledLocaleModules = import.meta.glob<{default: IntlMessages}>(
  '../compiled-lang/*.json'
)

const SUPPORTED_LOCALE_CODES: readonly SupportedLocale[] =
  SUPPORTED_LOCALES.map(entry => entry.code)

function matchSupportedLocale(
  candidate: string | null | undefined
): SupportedLocale | null {
  if (!candidate) {
    return null
  }

  const normalized = candidate.trim().toLowerCase()
  if (!normalized) {
    return null
  }

  const exact = SUPPORTED_LOCALE_CODES.find(
    code => code.toLowerCase() === normalized
  )
  if (exact) {
    return exact
  }

  const baseLang = normalized.split('-')[0]
  if (baseLang === 'zh') {
    return 'zh-Hans'
  }
  if (baseLang === 'pt') {
    return 'pt-BR'
  }

  const prefixMatch = SUPPORTED_LOCALE_CODES.find(
    code => code.toLowerCase().split('-')[0] === baseLang
  )
  return prefixMatch ?? null
}

function detectClientLocale(): SupportedLocale {
  if (typeof window === 'undefined') {
    return DEFAULT_LOCALE
  }

  try {
    const queryLang = new URLSearchParams(window.location.search).get('lang')
    const matchedQuery = matchSupportedLocale(queryLang)
    if (matchedQuery) {
      return matchedQuery
    }
  } catch {
    // Ignore malformed query strings
  }

  try {
    const stored = window.localStorage.getItem(STORAGE_KEY)
    const matchedStored = matchSupportedLocale(stored)
    if (matchedStored) {
      return matchedStored
    }
  } catch {
    // Ignore storage access errors in restricted browsing contexts
  }

  const browserLanguages =
    typeof navigator !== 'undefined'
      ? navigator.languages && navigator.languages.length > 0
        ? navigator.languages
        : [navigator.language]
      : []

  for (const lang of browserLanguages) {
    const matched = matchSupportedLocale(lang)
    if (matched) {
      return matched
    }
  }

  return DEFAULT_LOCALE
}

export interface LocaleContextValue {
  locale: SupportedLocale
  setLocale: (locale: SupportedLocale) => void
  dir: 'ltr' | 'rtl'
}

const LocaleContext = React.createContext<LocaleContextValue>({
  locale: DEFAULT_LOCALE,
  setLocale: () => {},
  dir: 'ltr',
})

export function LocaleProvider({
  children,
}: {
  children: React.ReactNode
}): React.ReactElement {
  const [locale, setLocaleState] =
    React.useState<SupportedLocale>(DEFAULT_LOCALE)
  const [messages, setMessages] = React.useState<IntlMessages>(undefined)

  React.useEffect(() => {
    const detected = detectClientLocale()
    if (detected !== DEFAULT_LOCALE) {
      setLocaleState(detected)
    }
  }, [])

  const setLocale = React.useCallback((nextLocale: SupportedLocale) => {
    setLocaleState(nextLocale)
    try {
      window.localStorage.setItem(STORAGE_KEY, nextLocale)
    } catch {
      // Ignore storage write errors
    }
  }, [])

  const dir: 'ltr' | 'rtl' = RTL_LOCALES.has(locale) ? 'rtl' : 'ltr'

  React.useEffect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.lang = locale
      document.documentElement.dir = dir
    }
  }, [locale, dir])

  React.useEffect(() => {
    let cancelled = false

    if (locale === DEFAULT_LOCALE) {
      setMessages(undefined)
      return
    }

    const loader = compiledLocaleModules[`../compiled-lang/${locale}.json`]
    if (!loader) {
      setMessages(undefined)
      return
    }

    loader()
      .then(mod => {
        if (!cancelled) {
          setMessages(mod.default)
        }
      })
      .catch(() => {
        if (!cancelled) {
          setMessages(undefined)
        }
      })

    return () => {
      cancelled = true
    }
  }, [locale])

  const contextValue = React.useMemo<LocaleContextValue>(
    () => ({locale, setLocale, dir}),
    [locale, setLocale, dir]
  )

  return (
    <LocaleContext.Provider value={contextValue}>
      <IntlProvider
        locale={locale}
        defaultLocale={DEFAULT_LOCALE}
        messages={messages}
      >
        {children}
      </IntlProvider>
    </LocaleContext.Provider>
  )
}

export function useLocale(): LocaleContextValue {
  return React.useContext(LocaleContext)
}
