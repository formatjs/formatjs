import * as React from 'react'
import {defineMessages, useIntl} from 'react-intl'

const messages = defineMessages({
  title: {
    id: 'dMq9Sn1Yrf',
    defaultMessage:
      'FormatJS - Internationalize your web apps on the client & server',
    description: 'Homepage HTML document title',
  },
  description: {
    id: '+1id0Ppr6s',
    defaultMessage:
      'Industry-standard i18n libraries for JavaScript. FormatJS provides modular libraries for formatting numbers, dates, and strings for React, Vue, and vanilla JS. Built on ICU Message syntax and ECMA-402.',
    description: 'Homepage meta description for search engines',
  },
  ogTitle: {
    id: '0vCAoR371T',
    defaultMessage: 'FormatJS - Internationalize your web apps',
    description: 'Homepage Open Graph and Twitter card title',
  },
  ogDescription: {
    id: 'Moh3tVccCL',
    defaultMessage:
      'Industry-standard i18n libraries for JavaScript. Built on ICU Message syntax.',
    description: 'Homepage Open Graph and Twitter card description',
  },
})

const OG_IMAGE_URL = 'https://formatjs.github.io/img/og-card.png'
const OG_IMAGE_ALT =
  'FormatJS - Internationalize your web apps on the client & server'

export function Head(): React.ReactNode {
  const intl = useIntl()
  const title = intl.formatMessage(messages.title)
  const description = intl.formatMessage(messages.description)
  const ogTitle = intl.formatMessage(messages.ogTitle)
  const ogDescription = intl.formatMessage(messages.ogDescription)

  return (
    <>
      <title>{title}</title>
      <meta name="description" content={description} />
      <meta property="og:title" content={ogTitle} />
      <meta property="og:description" content={ogDescription} />
      <meta property="og:type" content="website" />
      <meta property="og:url" content="https://formatjs.github.io/" />
      <meta property="og:image" content={OG_IMAGE_URL} />
      <meta property="og:image:width" content="1200" />
      <meta property="og:image:height" content="630" />
      <meta property="og:image:alt" content={OG_IMAGE_ALT} />
      <meta name="twitter:card" content="summary_large_image" />
      <meta name="twitter:title" content={ogTitle} />
      <meta name="twitter:description" content={ogDescription} />
      <meta name="twitter:image" content={OG_IMAGE_URL} />
      <link rel="canonical" href="https://formatjs.github.io/" />
      <link rel="preconnect" href="https://fonts.googleapis.com" />
      <link
        rel="preconnect"
        href="https://fonts.gstatic.com"
        crossOrigin="anonymous"
      />
      <link
        rel="stylesheet"
        href="https://fonts.googleapis.com/css2?family=Jost:wght@400;500;700&display=swap"
      />
    </>
  )
}
