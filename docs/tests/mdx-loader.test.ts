import {describe, expect, it} from 'vitest'
import {
  createMdxCache,
  getLocalizedMdxKey,
  resolveLocalizedMdxLoader,
  type MdxModuleLoader,
} from '../src/utils/mdx-loader'

describe('getLocalizedMdxKey', () => {
  it('builds the relative glob key for top-level docs', () => {
    expect(getLocalizedMdxKey('es', 'react-intl')).toBe(
      '../../../docs-i18n/es/react-intl.mdx'
    )
  })

  it('builds the relative glob key for nested docs and hyphenated locales', () => {
    expect(getLocalizedMdxKey('zh-Hans', 'getting-started/installation')).toBe(
      '../../../docs-i18n/zh-Hans/getting-started/installation.mdx'
    )
  })
})

describe('resolveLocalizedMdxLoader', () => {
  const esLoader: MdxModuleLoader = async () => ({default: () => null})
  const jaLoader: MdxModuleLoader = async () => ({default: () => null})
  const enLoader: MdxModuleLoader = async () => ({default: () => null})

  const loaders: Record<string, MdxModuleLoader> = {
    '../../../docs-i18n/es/getting-started/installation.mdx': esLoader,
    '../../../docs-i18n/ja/react-intl.mdx': jaLoader,
    '../../../docs-i18n/en/react-intl.mdx': enLoader,
  }

  it('returns undefined for English even if an en key exists', () => {
    expect(
      resolveLocalizedMdxLoader('en', 'react-intl', loaders)
    ).toBeUndefined()
  })

  it('returns the matching loader when locale and docPath exist', () => {
    expect(
      resolveLocalizedMdxLoader('es', 'getting-started/installation', loaders)
    ).toBe(esLoader)
    expect(resolveLocalizedMdxLoader('ja', 'react-intl', loaders)).toBe(
      jaLoader
    )
  })

  it('returns undefined when locale is missing', () => {
    expect(
      resolveLocalizedMdxLoader('fr', 'react-intl', loaders)
    ).toBeUndefined()
  })

  it('returns undefined when docPath is missing for a present locale', () => {
    expect(
      resolveLocalizedMdxLoader('es', 'react-intl', loaders)
    ).toBeUndefined()
  })
})

describe('createMdxCache', () => {
  it('stores and retrieves components keyed by locale and docPath', () => {
    const cache = createMdxCache()
    const EsInstallation = () => null
    const FrInstallation = () => null

    expect(cache.has('es', 'getting-started/installation')).toBe(false)
    expect(cache.get('es', 'getting-started/installation')).toBeUndefined()

    cache.set('es', 'getting-started/installation', EsInstallation)
    cache.set('fr', 'getting-started/installation', FrInstallation)

    expect(cache.has('es', 'getting-started/installation')).toBe(true)
    expect(cache.get('es', 'getting-started/installation')).toBe(EsInstallation)
    expect(cache.get('fr', 'getting-started/installation')).toBe(FrInstallation)
    expect(cache.get('es', 'other-doc')).toBeUndefined()
  })

  it('clears all cached entries', () => {
    const cache = createMdxCache()
    const Component = () => null

    cache.set('ja', 'react-intl', Component)
    expect(cache.has('ja', 'react-intl')).toBe(true)

    cache.clear()
    expect(cache.has('ja', 'react-intl')).toBe(false)
    expect(cache.get('ja', 'react-intl')).toBeUndefined()
  })
})
