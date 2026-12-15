import * as React from 'react'
import {
  defineMessages,
  FormattedDate,
  FormattedMessage,
  type MessageDescriptor,
  useIntl,
} from 'react-intl'

const messages = defineMessages({
  heading: {
    id: '5u+nAkz6C6',
    defaultMessage: 'Recent updates',
    description: 'Heading for the recent updates section on the homepage',
  },
  tablistAriaLabel: {
    id: 'rzneZLgrYh',
    defaultMessage: 'Recent updates',
    description: 'Accessible label for the recent updates tab list',
  },
  newReleaseBadge: {
    id: 'FYvwDlvGJ6',
    defaultMessage: 'New release',
    description: 'Badge label for a new release announcement',
  },
  linterNavTitle: {
    id: 'lwl31lUffq',
    defaultMessage: 'Native Rust Linter',
    description: 'Tab title for the native Rust linter update',
  },
  linterTitle: {
    id: 'dVYKdToLA/',
    defaultMessage: 'Native Rust Linter and formatjs lint.',
    description: 'Headline for the native Rust linter release announcement',
  },
  linterDescription: {
    id: '+8DnsaV84O',
    defaultMessage:
      'All 26 FormatJS lint rules with autofix in a standalone Rust crate and CLI command. Powered by OXC with ESLint and oxlintrc JSON config compatibility—no Node.js runtime required.',
    description: 'Summary of the native Rust linter release',
  },
  cliLintGuideLink: {
    id: 'f0eDsMUo/9',
    defaultMessage: 'CLI lint guide',
    description: 'Link to the formatjs lint CLI documentation',
  },
  rustLinterGuideLink: {
    id: 'UxVOhsqg5g',
    defaultMessage: 'Rust crate guide',
    description: 'Link to the Rust formatjs_linter crate documentation',
  },
  hermesNavTitle: {
    id: 'Wp//wURE1o',
    defaultMessage: 'Hermes Intl & Temporal SDK',
    description: 'Tab title for the Hermes Intl and Temporal SDK update',
  },
  hermesTitle: {
    id: 'm59gDRZ5A3',
    defaultMessage: 'Native Hermes Intl & Temporal SDK.',
    description:
      'Headline for the Hermes Intl and Temporal SDK release announcement',
  },
  hermesDescription: {
    id: '/ymrHt4Id+',
    defaultMessage:
      'Twelve Rust-backed Intl APIs and Temporal for Hermes, with prebuilt libraries and locale data—no Rust toolchain required. Autolinked for React Native 0.76+ New Architecture or direct CMake integration.',
    description: 'Summary of the Hermes Intl and Temporal SDK release',
  },
  hermesGuideLink: {
    id: 'VupiCyju/9',
    defaultMessage: 'Hermes Intl guide',
    description: 'Link to the Hermes Intl documentation guide',
  },
  reactNativeGuideLink: {
    id: 'wn7r/htw0k',
    defaultMessage: 'React Native guide',
    description: 'Link to the React Native Hermes documentation guide',
  },
  temporalNavTitle: {
    id: 'lkswp7JfPc',
    defaultMessage: 'Temporal 1.0',
    description: 'Tab title for the Temporal 1.0 update',
  },
  temporalTitle: {
    id: 'NfCsGVaGIp',
    defaultMessage: 'Temporal 1.0, in TypeScript and Rust.',
    description: 'Headline for the Temporal 1.0 release announcement',
  },
  temporalDescription: {
    id: 'umWCQynj3J',
    defaultMessage:
      'Dates, times, calendars, and time zones. Use the TypeScript polyfill on the web or Hermes, or the Rust core in native apps. Checked with Test262 and independent ICU oracles.',
    description: 'Summary of the Temporal 1.0 release',
  },
  typescriptGuideLink: {
    id: 'AOZfiFbfFQ',
    defaultMessage: 'TypeScript guide',
    description: 'Link to the TypeScript Temporal polyfill guide',
  },
  rustGuideLink: {
    id: 'gjkaxGy2Qt',
    defaultMessage: 'Rust guide',
    description: 'Link to the Rust Temporal guide',
  },
})

interface UpdateLink {
  label: MessageDescriptor
  href: string
}

interface UpdateEntry {
  id: string
  badge: MessageDescriptor
  dateTime: string
  date: Date
  navTitle: MessageDescriptor
  title: MessageDescriptor
  description: MessageDescriptor
  links: UpdateLink[]
}

const UPDATES: UpdateEntry[] = [
  {
    id: 'formatjs-linter',
    badge: messages.newReleaseBadge,
    dateTime: '2026-12-15',
    date: new Date('2026-12-15T00:00:00Z'),
    navTitle: messages.linterNavTitle,
    title: messages.linterTitle,
    description: messages.linterDescription,
    links: [
      {label: messages.cliLintGuideLink, href: '/docs/tooling/cli#linting'},
      {label: messages.rustLinterGuideLink, href: '/docs/rust/linter'},
    ],
  },
  {
    id: 'hermes-intl',
    badge: messages.newReleaseBadge,
    dateTime: '2026-12-13',
    date: new Date('2026-12-13T00:00:00Z'),
    navTitle: messages.hermesNavTitle,
    title: messages.hermesTitle,
    description: messages.hermesDescription,
    links: [
      {label: messages.hermesGuideLink, href: '/docs/guides/hermes-intl'},
      {
        label: messages.reactNativeGuideLink,
        href: '/docs/guides/react-native-hermes',
      },
    ],
  },
  {
    id: 'temporal-1-0',
    badge: messages.newReleaseBadge,
    dateTime: '2026-11-17',
    date: new Date('2026-11-17T00:00:00Z'),
    navTitle: messages.temporalNavTitle,
    title: messages.temporalTitle,
    description: messages.temporalDescription,
    links: [
      {label: messages.typescriptGuideLink, href: '/docs/polyfills/temporal'},
      {label: messages.rustGuideLink, href: '/docs/rust/temporal'},
    ],
  },
]

export default function RecentUpdatesSection(): React.ReactNode {
  const intl = useIntl()
  const [activeIndex, setActiveIndex] = React.useState(0)
  const active = UPDATES[activeIndex] ?? UPDATES[0]
  const panelId = `update-panel-${active.id}`

  return (
    <section
      id="updates"
      aria-labelledby="updates-title"
      className="px-[clamp(20px,2.2vw,32px)] pt-24 sm:pt-28"
    >
      <div className="mx-auto max-w-[1320px]">
        <h2
          id="updates-title"
          className="m-0 text-sm font-medium tracking-wide text-home-muted"
        >
          <FormattedMessage {...messages.heading} />
        </h2>
        <div className="mt-4 grid bg-home-surface lg:grid-cols-[260px_1fr]">
          <div
            role="tablist"
            aria-label={intl.formatMessage(messages.tablistAriaLabel)}
            className="flex overflow-x-auto border-b border-white/10 lg:flex-col lg:overflow-x-visible lg:border-r lg:border-b-0"
          >
            {UPDATES.map((update, index) => {
              const selected = index === activeIndex
              return (
                <button
                  key={update.id}
                  id={`update-tab-${update.id}`}
                  type="button"
                  role="tab"
                  aria-selected={selected}
                  aria-controls={`update-panel-${update.id}`}
                  onClick={() => setActiveIndex(index)}
                  className={`flex shrink-0 cursor-pointer flex-col items-start gap-1 border-b-2 px-5 py-4 text-left transition-colors lg:border-b-0 lg:border-l-4 lg:py-5 ${
                    selected
                      ? 'border-primary bg-home-raised text-home-ink'
                      : 'border-transparent text-home-muted hover:bg-home-raised/60 hover:text-home-ink'
                  }`}
                >
                  <span className="text-sm font-medium">
                    <FormattedMessage {...update.navTitle} />
                  </span>
                  <time
                    dateTime={update.dateTime}
                    className="text-xs text-home-muted"
                  >
                    <FormattedDate
                      value={update.date}
                      year="numeric"
                      month="long"
                      day="numeric"
                      timeZone="UTC"
                    />
                  </time>
                </button>
              )
            })}
          </div>
          <article
            key={active.id}
            id={panelId}
            role="tabpanel"
            aria-labelledby={`update-tab-${active.id}`}
            className="home-pane-in p-5 sm:p-7 lg:p-9"
          >
            <div className="flex items-center gap-3 text-sm">
              <span className="font-medium text-home-ink">
                <FormattedMessage {...active.badge} />
              </span>
              <time dateTime={active.dateTime} className="text-home-muted">
                <FormattedDate
                  value={active.date}
                  year="numeric"
                  month="long"
                  day="numeric"
                  timeZone="UTC"
                />
              </time>
            </div>
            <h3 className="m-0 mt-3 text-[clamp(1.5rem,1.1rem+1.5vw,2.25rem)] leading-tight font-bold tracking-tight">
              <FormattedMessage {...active.title} />
            </h3>
            <p className="mt-3 mb-0 max-w-[760px] text-base leading-relaxed text-home-muted">
              <FormattedMessage {...active.description} />
            </p>
            <div className="mt-5 flex flex-wrap gap-x-6 gap-y-3 text-base font-medium">
              {active.links.map(link => (
                <a
                  key={link.href}
                  href={link.href}
                  className="underline decoration-primary decoration-2 underline-offset-4 hover:text-home-muted"
                >
                  <FormattedMessage {...link.label} />
                </a>
              ))}
            </div>
          </article>
        </div>
      </div>
    </section>
  )
}
