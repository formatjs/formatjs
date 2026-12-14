export {Page}

import * as React from 'react'
import {MDXProvider} from '@mdx-js/react'
import {defineMessages, FormattedMessage, useIntl} from 'react-intl'
import {usePageContext} from '../../../utils/page-context'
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

// Eagerly import all MDX files for static page generation.
const modules = import.meta.glob<{default: React.ComponentType}>(
  '../../../docs/**/*.mdx',
  {eager: true}
)

function Page(): React.ReactNode {
  const intl = useIntl()
  const pageContext = usePageContext()
  const path = (pageContext.routeParams as {path?: string})?.path

  const modulePath = `../../../docs/${path}.mdx`
  const module = modules[modulePath]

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

  const MDXContent = module.default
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
          <MDXContent />
        </article>
      </MDXProvider>
    </Layout>
  )
}
