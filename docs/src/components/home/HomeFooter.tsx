import * as React from 'react'
import {
  defineMessages,
  FormattedDate,
  FormattedMessage,
  FormattedTime,
  IntlProvider,
  useIntl,
} from 'react-intl'

const messages = defineMessages({
  installation: {
    id: 'zZyh/6YrZP',
    defaultMessage: 'Installation',
    description: 'Footer documentation link to installation guide',
  },
  icuSyntax: {
    id: 'o3EPtK/Vdc',
    defaultMessage: 'ICU message syntax',
    description: 'Footer documentation link to ICU message syntax guide',
  },
  reactIntl: {
    id: '5BGJ9vNB93',
    defaultMessage: 'react-intl',
    description: 'Footer documentation link to react-intl documentation',
  },
  polyfills: {
    id: '7tM7LlK7FT',
    defaultMessage: 'Polyfills',
    description: 'Footer documentation link to polyfills documentation',
  },
  cli: {
    id: 'PNeC8dMU1l',
    defaultMessage: 'CLI',
    description: 'Footer documentation link to CLI documentation',
  },
  rust: {
    id: 'zFAVbgfup7',
    defaultMessage: 'Rust',
    description: 'Footer documentation link to Rust documentation',
  },
  browserFormatted: {
    id: 'wJy1f9zv+p',
    defaultMessage: 'Your browser, formatted',
    description: 'Caption above the live browser locale clock in the footer',
  },
  aboutHeading: {
    id: 'XFMU+SUtXB',
    defaultMessage: 'About FormatJS',
    description: 'Screen-reader heading for the footer section',
  },
  license: {
    id: 'Ub///qtWtA',
    defaultMessage: 'BSD-3-Clause.',
    description: 'Software license notice in the homepage footer',
  },
  docsNavAriaLabel: {
    id: 'bh1eP2XCgb',
    defaultMessage: 'Documentation',
    description: 'Accessible label for the footer documentation links',
  },
  discussionsLead: {
    id: '+cyeiotD//',
    defaultMessage: 'Questions, bugs, proposals',
    description: 'Label above the GitHub Discussions link in the footer',
  },
  githubDiscussions: {
    id: 'V9uPvKBU4W',
    defaultMessage: 'GitHub Discussions',
    description: 'Footer link text to FormatJS GitHub Discussions',
  },
  readTheDocs: {
    id: 'G3+3FmQOSX',
    defaultMessage: 'Read the docs',
    description: 'Footer call-to-action link to documentation',
  },
})

const DOCS = [
  {href: '/docs/getting-started/installation', label: messages.installation},
  {href: '/docs/core-concepts/icu-syntax', label: messages.icuSyntax},
  {href: '/docs/react-intl', label: messages.reactIntl},
  {href: '/docs/polyfills', label: messages.polyfills},
  {href: '/docs/tooling/cli', label: messages.cli},
  {href: '/docs/rust', label: messages.rust},
]

const tile = 'flex flex-col bg-home-surface p-5 lg:min-h-[220px] lg:p-6'
const BRAND_NAME = 'FormatJS'
const NBSP = '\u00a0'
const EM_DASH = '—'

// Locale and time only exist in the browser, so render them after mount to
// keep the prerendered HTML identical to the first client render.
function BrowserClock(): React.ReactNode {
  const [now, setNow] = React.useState<Date | null>(null)
  const [locale, setLocale] = React.useState('en')

  React.useEffect(() => {
    setLocale(navigator.language || 'en')
    setNow(new Date())
    const id = window.setInterval(() => setNow(new Date()), 1000)
    return () => window.clearInterval(id)
  }, [])

  return (
    <>
      <p className="m-0 text-sm text-home-muted">
        <FormattedMessage {...messages.browserFormatted} />
      </p>
      <IntlProvider locale={locale} defaultLocale="en">
        <p className="m-0 text-2xl tabular-nums">{now ? locale : NBSP}</p>
        <p className="m-0 text-2xl tabular-nums">
          {now ? (
            <FormattedTime
              value={now}
              hour="numeric"
              minute="2-digit"
              second="2-digit"
            />
          ) : (
            EM_DASH
          )}
        </p>
        <p className="m-0 mt-auto text-sm text-home-muted">
          {now ? (
            <FormattedDate
              value={now}
              weekday="long"
              day="numeric"
              month="long"
              year="numeric"
            />
          ) : (
            EM_DASH
          )}
        </p>
      </IntlProvider>
    </>
  )
}

export default function HomeFooter(): React.ReactNode {
  const intl = useIntl()

  return (
    <footer
      aria-labelledby="foot-title"
      className="grid grid-cols-2 gap-1.5 p-1.5 sm:grid-cols-12 sm:gap-2 sm:p-2.5"
    >
      <div
        data-reveal
        className={`${tile} order-6 col-span-2 justify-between gap-5 sm:order-none sm:col-span-6 lg:col-span-4`}
      >
        <h2 className="sr-only" id="foot-title">
          <FormattedMessage {...messages.aboutHeading} />
        </h2>
        <p className="m-0 text-2xl leading-[1.3]">
          <FormattedMessage
            id="P4Gd18r+ph"
            defaultMessage="Open source since 2014 and maintained by people who also help write <ecma>ECMA-402</ecma>."
            description="Footer description of FormatJS open-source history and ECMA-402 involvement"
            values={{
              ecma: chunks => (
                <span className="whitespace-nowrap">{chunks}</span>
              ),
            }}
          />
        </p>
        <p className="m-0 text-sm text-home-muted">
          <FormattedMessage {...messages.license} />
        </p>
      </div>
      <nav
        data-reveal
        style={{'--d': '60ms'} as React.CSSProperties}
        aria-label={intl.formatMessage(messages.docsNavAriaLabel)}
        className={`${tile} order-3 col-span-1 sm:order-none sm:col-span-6 lg:col-span-3`}
      >
        <ul className="m-0 grid list-none gap-1.5 p-0">
          {DOCS.map(link => (
            <li key={link.href}>
              <a href={link.href} className="no-underline hover:underline">
                <FormattedMessage {...link.label} />
              </a>
            </li>
          ))}
        </ul>
      </nav>
      <div
        data-reveal
        style={{'--d': '120ms'} as React.CSSProperties}
        className={`${tile} order-5 col-span-2 gap-0.5 sm:order-none sm:col-span-6 lg:col-span-2`}
      >
        <BrowserClock />
      </div>
      <div
        data-reveal
        style={{'--d': '180ms'} as React.CSSProperties}
        className={`${tile} order-4 col-span-1 justify-between gap-4 sm:order-none sm:col-span-6 lg:col-span-3`}
      >
        <p className="m-0 text-sm text-home-muted">
          <FormattedMessage {...messages.discussionsLead} />
        </p>
        <a
          href="https://github.com/formatjs/formatjs/discussions"
          className="text-lg sm:text-2xl"
        >
          <FormattedMessage {...messages.githubDiscussions} />
        </a>
      </div>
      <div className="order-1 col-span-2 flex min-h-40 items-center justify-center overflow-hidden bg-home-ink text-home-bg sm:order-none sm:col-span-12 sm:min-h-[320px] lg:col-span-8">
        <span className="pt-[.06em] text-[15vw] leading-none font-bold tracking-[-0.04em] uppercase lg:text-[9vw]">
          {BRAND_NAME}
        </span>
      </div>
      <a
        href="/docs/getting-started/installation"
        className="group order-2 col-span-2 flex min-h-40 flex-col justify-between bg-primary p-5 text-white no-underline transition-colors hover:bg-brand-hover sm:order-none sm:col-span-12 sm:min-h-[200px] lg:col-span-4 lg:min-h-[320px] lg:p-6"
      >
        <span className="text-2xl font-medium">
          <FormattedMessage {...messages.readTheDocs} />
        </span>
        <svg
          viewBox="0 0 64 64"
          width="64"
          height="64"
          aria-hidden="true"
          className="self-end transition-transform duration-300 group-hover:translate-x-1.5 group-hover:-translate-y-1.5"
        >
          <path
            d="M12 52 52 12M22 12h30v30"
            fill="none"
            stroke="currentColor"
            strokeWidth="4"
          />
        </svg>
      </a>
    </footer>
  )
}
