import type * as React from 'react'

export type MdxModule = {default: React.ComponentType}

export type MdxModuleLoader = () => Promise<MdxModule>

export interface MdxCache {
  get(locale: string, docPath: string): React.ComponentType | undefined
  set(locale: string, docPath: string, component: React.ComponentType): void
  has(locale: string, docPath: string): boolean
  clear(): void
}

export function getLocalizedMdxKey(locale: string, docPath: string): string {
  return `../../../docs-i18n/${locale}/${docPath}.mdx`
}

export function resolveLocalizedMdxLoader(
  locale: string,
  docPath: string,
  localizedLoaders: Record<string, MdxModuleLoader>
): MdxModuleLoader | undefined {
  if (locale === 'en') {
    return undefined
  }
  const key = getLocalizedMdxKey(locale, docPath)
  if (!Object.prototype.hasOwnProperty.call(localizedLoaders, key)) {
    return undefined
  }
  return localizedLoaders[key]
}

export function createMdxCache(): MdxCache {
  const cache = new Map<string, React.ComponentType>()

  return {
    get(locale: string, docPath: string): React.ComponentType | undefined {
      return cache.get(getLocalizedMdxKey(locale, docPath))
    },
    set(locale: string, docPath: string, component: React.ComponentType): void {
      cache.set(getLocalizedMdxKey(locale, docPath), component)
    },
    has(locale: string, docPath: string): boolean {
      return cache.has(getLocalizedMdxKey(locale, docPath))
    },
    clear(): void {
      cache.clear()
    },
  }
}
