import * as React from 'react'

interface UpdateLink {
  label: string
  href: string
}

interface UpdateEntry {
  id: string
  badge: string
  dateTime: string
  dateLabel: string
  navTitle: string
  title: string
  description: string
  links: UpdateLink[]
}

const UPDATES: UpdateEntry[] = [
  {
    id: 'hermes-intl',
    badge: 'New release',
    dateTime: '2026-12-13',
    dateLabel: 'December 13, 2026',
    navTitle: 'Hermes Intl & Temporal SDK',
    title: 'Native Hermes Intl & Temporal SDK.',
    description:
      'Twelve Rust-backed Intl APIs and Temporal for Hermes, with prebuilt libraries and locale data—no Rust toolchain required. Autolinked for React Native 0.76+ New Architecture or direct CMake integration.',
    links: [
      {label: 'Hermes Intl guide', href: '/docs/guides/hermes-intl'},
      {label: 'React Native guide', href: '/docs/guides/react-native-hermes'},
    ],
  },
  {
    id: 'temporal-1-0',
    badge: 'New release',
    dateTime: '2026-11-17',
    dateLabel: 'November 17, 2026',
    navTitle: 'Temporal 1.0',
    title: 'Temporal 1.0, in TypeScript and Rust.',
    description:
      'Dates, times, calendars, and time zones. Use the TypeScript polyfill on the web or Hermes, or the Rust core in native apps. Checked with Test262 and independent ICU oracles.',
    links: [
      {label: 'TypeScript guide', href: '/docs/polyfills/temporal'},
      {label: 'Rust guide', href: '/docs/rust/temporal'},
    ],
  },
]

export default function RecentUpdatesSection(): React.ReactNode {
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
          Recent updates
        </h2>
        <div className="mt-4 grid bg-home-surface lg:grid-cols-[260px_1fr]">
          <div
            role="tablist"
            aria-label="Recent updates"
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
                  <span className="text-sm font-medium">{update.navTitle}</span>
                  <time
                    dateTime={update.dateTime}
                    className="text-xs text-home-muted"
                  >
                    {update.dateLabel}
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
              <span className="font-medium text-home-ink">{active.badge}</span>
              <time dateTime={active.dateTime} className="text-home-muted">
                {active.dateLabel}
              </time>
            </div>
            <h3 className="m-0 mt-3 text-[clamp(1.5rem,1.1rem+1.5vw,2.25rem)] leading-tight font-bold tracking-tight">
              {active.title}
            </h3>
            <p className="mt-3 mb-0 max-w-[760px] text-base leading-relaxed text-home-muted">
              {active.description}
            </p>
            <div className="mt-5 flex flex-wrap gap-x-6 gap-y-3 text-base font-medium">
              {active.links.map(link => (
                <a
                  key={link.href}
                  href={link.href}
                  className="underline decoration-primary decoration-2 underline-offset-4 hover:text-home-muted"
                >
                  {link.label}
                </a>
              ))}
            </div>
          </article>
        </div>
      </div>
    </section>
  )
}
