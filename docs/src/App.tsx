import * as React from 'react'
import {defineMessages, useIntl} from 'react-intl'
import * as docsMetadata from './docs-metadata.generated.json'
import {
  handleNavigationClick,
  NAVIGATION_EVENT,
} from './utils/client-navigation'
import {LocaleProvider} from './utils/locale-context'
import {PageContextProvider} from './utils/page-context'
import {Page as DocsPage} from './pages/docs/@path/+Page'
import Home from './pages/Home'
import './styles/global.css'
import 'prismjs/themes/prism-tomorrow.css'

const metadata = (docsMetadata as any).default as Record<
  string,
  {title: string; description: string}
>

const messages = defineMessages({
  homeTitle: {
    id: 'uWdVGxZMVq',
    defaultMessage:
      'FormatJS - Internationalize your web apps on the client & server',
    description: 'Document title for the FormatJS homepage',
  },
  defaultDocTitle: {
    id: 'pdtlx2zPAH',
    defaultMessage: 'Documentation',
    description:
      'Fallback document title when a documentation page has no title metadata',
  },
})

function AppContent({
  pathname: initialPathname,
}: {
  pathname: string
}): React.ReactNode {
  const intl = useIntl()
  const [pathname, setPathname] = React.useState(initialPathname)

  React.useEffect(() => {
    const updatePathname = (): void => {
      setPathname(window.location.pathname)
    }

    document.addEventListener('click', handleNavigationClick)
    window.addEventListener('popstate', updatePathname)
    window.addEventListener(NAVIGATION_EVENT, updatePathname)

    return () => {
      document.removeEventListener('click', handleNavigationClick)
      window.removeEventListener('popstate', updatePathname)
      window.removeEventListener(NAVIGATION_EVENT, updatePathname)
    }
  }, [])

  React.useEffect(() => {
    if (pathname === '/') {
      document.title = intl.formatMessage(messages.homeTitle)
      document
        .querySelector('link[rel="canonical"]')
        ?.setAttribute('href', 'https://formatjs.github.io/')
      return
    }

    const path = pathname.replace(/^\/docs\//, '').replace(/\/$/, '')
    const docMetadata = metadata[path]

    document.title = intl.formatMessage(
      {
        id: 'VLdaj9+eyh',
        defaultMessage: '{title} | FormatJS',
        description:
          'Document title template for documentation pages; FormatJS is a brand name',
      },
      {
        title:
          docMetadata?.title || intl.formatMessage(messages.defaultDocTitle),
      }
    )

    if (docMetadata) {
      document
        .querySelector('meta[name="description"]')
        ?.setAttribute('content', docMetadata.description)
    }

    document
      .querySelector('link[rel="canonical"]')
      ?.setAttribute('href', `https://formatjs.github.io/docs/${path}`)
  }, [pathname, intl])

  return (
    <PageContextProvider pathname={pathname}>
      {pathname === '/' ? <Home /> : <DocsPage />}
    </PageContextProvider>
  )
}

export function App({
  pathname: initialPathname,
}: {
  pathname: string
}): React.ReactNode {
  return (
    <LocaleProvider>
      <AppContent pathname={initialPathname} />
    </LocaleProvider>
  )
}
