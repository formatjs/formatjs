import {usePageContext} from '../../../utils/page-context'
import * as React from 'react'
import * as docsMetadata from '../../../docs-metadata.generated.json'

type Metadata = {
  title: string
  description: string
}

const metadata = (docsMetadata as any).default as Record<string, Metadata>

const OG_IMAGE_URL = 'https://formatjs.github.io/img/og-card.png'
const OG_IMAGE_ALT =
  'FormatJS - Internationalize your web apps on the client & server'

export function Head(): React.ReactNode {
  const pageContext = usePageContext()
  const path = (pageContext.routeParams as {path?: string})?.path || ''

  // Use pre-extracted metadata from build-time processing
  const docMeta = metadata[path] || {
    title: 'Documentation',
    description:
      'FormatJS documentation. Industry-standard internationalization libraries for JavaScript.',
  }

  const fullTitle = `${docMeta.title} | FormatJS`
  const description = docMeta.description
  const url = `https://formatjs.github.io/docs/${path}`

  return (
    <>
      <title>{fullTitle}</title>
      <meta name="description" content={description} />
      <meta property="og:title" content={fullTitle} />
      <meta property="og:description" content={description} />
      <meta property="og:type" content="article" />
      <meta property="og:url" content={url} />
      <meta property="og:image" content={OG_IMAGE_URL} />
      <meta property="og:image:width" content="1200" />
      <meta property="og:image:height" content="630" />
      <meta property="og:image:alt" content={OG_IMAGE_ALT} />
      <meta name="twitter:card" content="summary_large_image" />
      <meta name="twitter:title" content={fullTitle} />
      <meta name="twitter:description" content={description} />
      <meta name="twitter:image" content={OG_IMAGE_URL} />
      <link rel="canonical" href={url} />
    </>
  )
}
