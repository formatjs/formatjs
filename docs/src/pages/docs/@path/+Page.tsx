export {Page}

import * as React from 'react'
import {MDXProvider} from '@mdx-js/react'
import {defineMessages, FormattedMessage, useIntl} from 'react-intl'
import {usePageContext} from '../../../utils/page-context'
import {useLocale} from '../../../utils/locale-context'
import {
  createMdxCache,
  getLocalizedMdxKey,
  resolveLocalizedMdxLoader,
  type MdxModule,
} from '../../../utils/mdx-loader'
import Layout from '../../../components/Layout'
import Admonition from '../../../components/Admonition'
import {mdxComponents} from '../../../components/MDXComponents'

const HERMES_INTL_PKG = '@formatjs/react-native-hermes-intl'
const HERMES_TEMPORAL_PKG = '@formatjs/react-native-hermes-temporal'
const TEMPORAL_API = 'Temporal'

const messages = defineMessages({
  hermesAdmonitionTitle: {
    id: '/bmVRssr2Y',
    defaultMessage: 'Using Hermes? Prefer native Intl & Temporal',
    description:
      'Title of the tip callout recommending native Hermes Intl and Temporal SDKs',
  },
})

// Eagerly import English MDX files for static page generation and fallback.
const englishModules = import.meta.glob<MdxModule>('../../../docs/**/*.mdx', {
  eager: true,
})

// Lazily import translated MDX files so Vite code-splits each locale/doc chunk.
const localizedLoaders = import.meta.glob<MdxModule>(
  '../../../docs-i18n/**/*.mdx'
)

const localizedMdxCache = createMdxCache()

function Page(): React.ReactNode {
  const intl = useIntl()
  const {locale} = useLocale()
  const pageContext = usePageContext()
  const path = (pageContext.routeParams as {path?: string})?.path

  const localizedKey = path ? getLocalizedMdxKey(locale, path) : null
  const cachedComponent =
    path && locale !== 'en' ? localizedMdxCache.get(locale, path) : undefined
  const localizedLoader = path
    ? resolveLocalizedMdxLoader(locale, path, localizedLoaders)
    : undefined

  const [loadedMdx, setLoadedMdx] = React.useState<{
    key: string
    Component: React.ComponentType
  } | null>(null)

  React.useEffect(() => {
    if (!path || !localizedKey || !localizedLoader) {
      return
    }

    if (localizedMdxCache.has(locale, path)) {
      return
    }

    let cancelled = false

    localizedLoader()
      .then(mod => {
        localizedMdxCache.set(locale, path, mod.default)
        if (!cancelled) {
          setLoadedMdx({key: localizedKey, Component: mod.default})
        }
      })
      .catch(() => {
        // Fall back to English content when localized MDX fails to load.
      })

    return () => {
      cancelled = true
    }
  }, [locale, path, localizedKey, localizedLoader])

  const modulePath = `../../../docs/${path}.mdx`
  const module = englishModules[modulePath]

  if (!module) {
    return (
      <Layout>
        <article className="doc-article">
          <h1>
            <FormattedMessage
              id="ScmBp/+5St"
              defaultMessage="Document not found"
              description="Heading shown when a requested documentation path does not exist"
            />
          </h1>
          <p>
            <FormattedMessage
              id="VUCpnumqx4"
              defaultMessage="Could not find document at path: {path}"
              description="Body text shown when a requested documentation path does not exist"
              values={{path}}
            />
          </p>
        </article>
      </Layout>
    )
  }

  const LocalizedMDXContent =
    cachedComponent ??
    (loadedMdx && loadedMdx.key === localizedKey
      ? loadedMdx.Component
      : undefined)
  const MDXContent = LocalizedMDXContent ?? module.default
  const recommendNativeHermes =
    path === 'polyfills' ||
    path?.startsWith('polyfills/intl-') ||
    path === 'polyfills/temporal' ||
    path === 'guides/react-native-hermes' ||
    path === 'guides/hermes-intl' ||
    path === 'guides/runtime-requirements' ||
    path === 'react-intl'

  return (
    <Layout>
      <MDXProvider components={mdxComponents}>
        <article className="doc-article">
          {recommendNativeHermes && (
            <Admonition
              type="tip"
              title={intl.formatMessage(messages.hermesAdmonitionTitle)}
            >
              <p>
                <FormattedMessage
                  id="WOQEo5KfR0"
                  defaultMessage="We recommend the Rust-backed Hermes SDK ({intlPkg} and {temporalPkg}) over TypeScript polyfills for Hermes apps. It installs twelve Intl APIs and {temporal} before your application JavaScript runs, with locale, calendar, and time-zone data compiled into the SDK."
                  description="First paragraph of the Hermes native Intl and Temporal recommendation callout"
                  values={{
                    intlPkg: <code>{HERMES_INTL_PKG}</code>,
                    temporalPkg: <code>{HERMES_TEMPORAL_PKG}</code>,
                    temporal: <code>{TEMPORAL_API}</code>,
                  }}
                />
              </p>
              <p>
                <FormattedMessage
                  id="PxGlkpFbr9"
                  defaultMessage="<link>Get started with native Intl & Temporal</link>. Native integration requires rebuilding your app. Use TypeScript polyfills when you cannot add native code."
                  description="Second paragraph of the Hermes recommendation callout with a link to the setup guide"
                  values={{
                    link: chunks => (
                      <a
                        href="/docs/guides/hermes-intl"
                        className="font-medium underline underline-offset-4"
                      >
                        {chunks}
                      </a>
                    ),
                  }}
                />
              </p>
            </Admonition>
          )}
          {React.createElement(MDXContent)}
        </article>
      </MDXProvider>
    </Layout>
  )
}
