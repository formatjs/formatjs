import * as React from 'react'

interface UpdateLink {
  label: string
  href: string
}

interface UpdateEntry {
  badge: string
  dateTime: string
  dateLabel: string
  title: string
  description: string
  links: UpdateLink[]
}

const UPDATES: UpdateEntry[] = [
  {
    badge: 'New release',
    dateTime: '2026-12-13',
    dateLabel: 'December 13, 2026',
    title: 'Native Hermes Intl & Temporal SDK.',
    description:
      'Twelve Rust-backed Intl APIs and Temporal for Hermes, with prebuilt libraries and locale data—no Rust toolchain required. Autolinked for React Native 0.76+ New Architecture or direct CMake integration.',
    links: [
      {label: 'Hermes Intl guide', href: '/docs/guides/hermes-intl'},
      {label: 'React Native guide', href: '/docs/guides/react-native-hermes'},
    ],
  },
  {
    badge: 'New release',
    dateTime: '2026-11-17',
    dateLabel: 'November 17, 2026',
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
        <div className="mt-4 space-y-5">
          {UPDATES.map(update => (
            <article
              key={update.title}
              className="grid gap-5 border-l-4 border-primary bg-home-surface p-5 sm:p-7 lg:grid-cols-[180px_1fr] lg:gap-10"
            >
              <div className="flex items-center gap-3 text-sm lg:flex-col lg:items-start lg:gap-2">
                <span className="font-medium text-home-ink">
                  {update.badge}
                </span>
                <time dateTime={update.dateTime} className="text-home-muted">
                  {update.dateLabel}
                </time>
              </div>
              <div>
                <h3 className="m-0 text-[clamp(1.5rem,1.1rem+1.5vw,2.25rem)] leading-tight font-bold tracking-tight">
                  {update.title}
                </h3>
                <p className="mt-3 mb-0 max-w-[760px] text-base leading-relaxed text-home-muted">
                  {update.description}
                </p>
                <div className="mt-5 flex flex-wrap gap-x-6 gap-y-3 text-base font-medium">
                  {update.links.map(link => (
                    <a
                      key={link.href}
                      href={link.href}
                      className="underline decoration-primary decoration-2 underline-offset-4 hover:text-home-muted"
                    >
                      {link.label}
                    </a>
                  ))}
                </div>
              </div>
            </article>
          ))}
        </div>
      </div>
    </section>
  )
}
