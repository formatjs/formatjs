import * as React from 'react'
import {
  defineMessages,
  FormattedMessage,
  FormattedNumber,
  type MessageDescriptor,
  useIntl,
} from 'react-intl'
import downloadStats from './library-downloads.json'

const downloadCounts: Record<string, number> = downloadStats.downloads
const downloadStart = new Date(`${downloadStats.start}T00:00:00Z`)
const downloadEnd = new Date(`${downloadStats.end}T00:00:00Z`)
const ARROW = '→'

const messages = defineMessages({
  headingLine1: {
    id: 'WmyDTuOmme',
    defaultMessage: 'Pick your stack.',
    description:
      'First line of the libraries showcase section heading on the homepage',
  },
  headingLine2: {
    id: 'qxRzmHYKWs',
    defaultMessage: 'The libraries follow.',
    description:
      'Second line of the libraries showcase section heading on the homepage',
  },
  readTheDocs: {
    id: 'Qrqu2j+pdC',
    defaultMessage: 'Read the docs',
    description: 'Button linking to documentation from the libraries section',
  },
  libraryGroupsAriaLabel: {
    id: 'MwZKONH0I2',
    defaultMessage: 'Library groups',
    description: 'Accessible label for the library category tabs',
  },
  groupReact: {
    id: 'ouP4tydKd1',
    defaultMessage: 'React',
    description: 'Tab label for React libraries',
  },
  groupVue: {
    id: 'geMrTqBtuv',
    defaultMessage: 'Vue & Svelte',
    description: 'Tab label for Vue and Svelte libraries',
  },
  groupCore: {
    id: 'dGPrN9PT+t',
    defaultMessage: 'Core',
    description: 'Tab label for core FormatJS libraries',
  },
  groupPolyfills: {
    id: 'xdpisgFzKW',
    defaultMessage: 'Polyfills',
    description: 'Tab label for ECMA-402 polyfill libraries',
  },
  groupTooling: {
    id: '6q7vYn2G2r',
    defaultMessage: 'Tooling',
    description: 'Tab label for build and CLI tooling libraries',
  },
  groupRust: {
    id: 'I8O9rrF1/9',
    defaultMessage: 'Rust & Python',
    description: 'Tab label for Rust and Python libraries',
  },
  noteReactIntl: {
    id: 'vXi674WK+E',
    defaultMessage: 'Components and hooks for React and React Native',
    description: 'Short description of the react-intl package',
  },
  noteIntl: {
    id: 'qjYEr9Ldog',
    defaultMessage: 'The framework-agnostic core that react-intl is built on',
    description: 'Short description of the @formatjs/intl package',
  },
  noteEslint: {
    id: '2r+58nmX+K',
    defaultMessage: 'Lint rules for message syntax, placeholders and IDs',
    description: 'Short description of the eslint-plugin-formatjs package',
  },
  noteVueIntl: {
    id: 'potyRtKqTO',
    defaultMessage: 'FormatJS bindings for Vue',
    description: 'Short description of the vue-intl package',
  },
  noteSvelteIntl: {
    id: 'xYwAX41geT',
    defaultMessage: 'FormatJS bindings for Svelte',
    description: 'Short description of the @formatjs/svelte-intl package',
  },
  noteIntlMessageformat: {
    id: 'g0idwbwQaI',
    defaultMessage:
      'Formats ICU messages: plurals, selects, dates, numbers, rich text',
    description: 'Short description of the intl-messageformat package',
  },
  noteParser: {
    id: 'h4C76ZAbCn',
    defaultMessage: 'Parses ICU MessageFormat into a typed AST',
    description:
      'Short description of the @formatjs/icu-messageformat-parser package',
  },
  noteSkeleton: {
    id: 'Q0/8tfIX4t',
    defaultMessage: 'Parses ICU number and date skeletons',
    description:
      'Short description of the @formatjs/icu-skeleton-parser package',
  },
  noteLocaleMatcher: {
    id: '2Jx00wHRKl',
    defaultMessage: 'Locale negotiation, as specified by ECMA-402',
    description:
      'Short description of the @formatjs/intl-localematcher package',
  },
  noteNumberFormat: {
    id: 'MUb9sipma8',
    defaultMessage: 'Intl.NumberFormat with units, compact and currency',
    description: 'Short description of the @formatjs/intl-numberformat package',
  },
  noteDateTimeFormat: {
    id: '+VAVlak2Se',
    defaultMessage: 'Intl.DateTimeFormat with time zones and calendars',
    description:
      'Short description of the @formatjs/intl-datetimeformat package',
  },
  notePluralRules: {
    id: 'UA/kWs6FzC',
    defaultMessage: 'Intl.PluralRules from CLDR data',
    description: 'Short description of the @formatjs/intl-pluralrules package',
  },
  noteLocale: {
    id: '7O2pVwdtRt',
    defaultMessage: 'Intl.Locale',
    description: 'Short description of the @formatjs/intl-locale package',
  },
  noteDurationFormat: {
    id: 'I2d1uuyFuu',
    defaultMessage: 'Intl.DurationFormat',
    description:
      'Short description of the @formatjs/intl-durationformat package',
  },
  noteSegmenter: {
    id: '57G78TvKSO',
    defaultMessage: 'Intl.Segmenter for graphemes, words and sentences',
    description: 'Short description of the @formatjs/intl-segmenter package',
  },
  noteCli: {
    id: 'NO/DCc2qi8',
    defaultMessage: 'Extract, compile and verify message catalogs',
    description: 'Short description of the @formatjs/cli package',
  },
  noteTsTransformer: {
    id: 'Mhwecd0jsS',
    defaultMessage:
      'TypeScript transformer that injects IDs and pre-parses messages',
    description: 'Short description of the @formatjs/ts-transformer package',
  },
  noteBabelPlugin: {
    id: 'yXR+VPQk1m',
    defaultMessage: 'The same compile step for Babel',
    description: 'Short description of the babel-plugin-formatjs package',
  },
  noteUnplugin: {
    id: 'Hf029e5SVI',
    defaultMessage:
      'One plugin for Vite, webpack, Rollup, esbuild, Rspack and Rsbuild',
    description: 'Short description of the @formatjs/unplugin package',
  },
  noteRustIntl: {
    id: 'pLY3iTNsY1',
    defaultMessage:
      'Catalogs, locale negotiation and caching for Rust backends',
    description: 'Short description of the formatjs_intl crate',
  },
  noteRustMessageformat: {
    id: 'Csctyv+TB+',
    defaultMessage: 'ICU MessageFormat formatting on ICU4X',
    description: 'Short description of the formatjs_icu_messageformat crate',
  },
  noteRustParser: {
    id: 'XEeNFM/saH',
    defaultMessage: 'The parser, as a strongly typed Rust AST',
    description:
      'Short description of the formatjs_icu_messageformat_parser crate',
  },
  notePyIntl: {
    id: 'LQmqLH+S2W',
    defaultMessage: 'Python bindings to the Rust runtime',
    description: 'Short description of the py_intl package',
  },
})

type Library = {name: string; note: MessageDescriptor; href: string}

const npm = (name: string): string => `https://www.npmjs.com/package/${name}`
const crate = (name: string): string => `https://crates.io/crates/${name}`

const GROUPS: {
  id: string
  name: MessageDescriptor
  docs: string
  items: Library[]
}[] = [
  {
    id: 'react',
    name: messages.groupReact,
    docs: '/docs/react-intl',
    items: [
      {
        name: 'react-intl',
        note: messages.noteReactIntl,
        href: npm('react-intl'),
      },
      {
        name: '@formatjs/intl',
        note: messages.noteIntl,
        href: npm('@formatjs/intl'),
      },
      {
        name: 'eslint-plugin-formatjs',
        note: messages.noteEslint,
        href: npm('eslint-plugin-formatjs'),
      },
    ],
  },
  {
    id: 'vue',
    name: messages.groupVue,
    docs: '/docs/vue-intl',
    items: [
      {
        name: 'vue-intl',
        note: messages.noteVueIntl,
        href: npm('vue-intl'),
      },
      {
        name: '@formatjs/svelte-intl',
        note: messages.noteSvelteIntl,
        href: npm('@formatjs/svelte-intl'),
      },
    ],
  },
  {
    id: 'core',
    name: messages.groupCore,
    docs: '/docs/intl-messageformat',
    items: [
      {
        name: 'intl-messageformat',
        note: messages.noteIntlMessageformat,
        href: npm('intl-messageformat'),
      },
      {
        name: '@formatjs/icu-messageformat-parser',
        note: messages.noteParser,
        href: npm('@formatjs/icu-messageformat-parser'),
      },
      {
        name: '@formatjs/icu-skeleton-parser',
        note: messages.noteSkeleton,
        href: npm('@formatjs/icu-skeleton-parser'),
      },
      {
        name: '@formatjs/intl-localematcher',
        note: messages.noteLocaleMatcher,
        href: npm('@formatjs/intl-localematcher'),
      },
    ],
  },
  {
    id: 'polyfills',
    name: messages.groupPolyfills,
    docs: '/docs/polyfills',
    items: [
      {
        name: '@formatjs/intl-numberformat',
        note: messages.noteNumberFormat,
        href: npm('@formatjs/intl-numberformat'),
      },
      {
        name: '@formatjs/intl-datetimeformat',
        note: messages.noteDateTimeFormat,
        href: npm('@formatjs/intl-datetimeformat'),
      },
      {
        name: '@formatjs/intl-pluralrules',
        note: messages.notePluralRules,
        href: npm('@formatjs/intl-pluralrules'),
      },
      {
        name: '@formatjs/intl-locale',
        note: messages.noteLocale,
        href: npm('@formatjs/intl-locale'),
      },
      {
        name: '@formatjs/intl-durationformat',
        note: messages.noteDurationFormat,
        href: npm('@formatjs/intl-durationformat'),
      },
      {
        name: '@formatjs/intl-segmenter',
        note: messages.noteSegmenter,
        href: npm('@formatjs/intl-segmenter'),
      },
    ],
  },
  {
    id: 'tooling',
    name: messages.groupTooling,
    docs: '/docs/tooling/cli',
    items: [
      {
        name: '@formatjs/cli',
        note: messages.noteCli,
        href: npm('@formatjs/cli'),
      },
      {
        name: '@formatjs/ts-transformer',
        note: messages.noteTsTransformer,
        href: npm('@formatjs/ts-transformer'),
      },
      {
        name: 'babel-plugin-formatjs',
        note: messages.noteBabelPlugin,
        href: npm('babel-plugin-formatjs'),
      },
      {
        name: '@formatjs/unplugin',
        note: messages.noteUnplugin,
        href: npm('@formatjs/unplugin'),
      },
    ],
  },
  {
    id: 'rust',
    name: messages.groupRust,
    docs: '/docs/rust',
    items: [
      {
        name: 'formatjs_intl',
        note: messages.noteRustIntl,
        href: crate('formatjs_intl'),
      },
      {
        name: 'formatjs_icu_messageformat',
        note: messages.noteRustMessageformat,
        href: crate('formatjs_icu_messageformat'),
      },
      {
        name: 'formatjs_icu_messageformat_parser',
        note: messages.noteRustParser,
        href: crate('formatjs_icu_messageformat_parser'),
      },
      {
        name: 'py_intl',
        note: messages.notePyIntl,
        href: 'https://pypi.org/project/py_intl/',
      },
    ],
  },
]

const registry = (href: string): string =>
  href.includes('crates.io')
    ? 'crates.io'
    : href.includes('pypi')
      ? 'PyPI'
      : 'npm'

const band =
  'grid min-h-[76px] items-center gap-1 p-4 no-underline transition-[background-color,transform] duration-200 hover:translate-x-1 sm:grid-cols-[1fr_auto] sm:gap-6 sm:py-3 sm:pr-6 sm:pl-5'

export default function LibrariesSection(): React.ReactNode {
  const intl = useIntl()
  const [selected, setSelected] = React.useState(GROUPS[0].id)
  const tabs = React.useRef<Record<string, HTMLButtonElement | null>>({})
  const group = GROUPS.find(g => g.id === selected) ?? GROUPS[0]
  const dateRange = intl.formatDateTimeRange(downloadStart, downloadEnd, {
    month: 'short',
    day: 'numeric',
    year: 'numeric',
    timeZone: 'UTC',
  })

  const onKeyDown = (e: React.KeyboardEvent, index: number): void => {
    const delta = (
      {ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1} as Record<
        string,
        number
      >
    )[e.key]
    if (!delta) {
      return
    }
    e.preventDefault()
    const next = GROUPS[(index + delta + GROUPS.length) % GROUPS.length]
    setSelected(next.id)
    tabs.current[next.id]?.focus()
  }

  return (
    <section
      id="libraries"
      aria-labelledby="libs-title"
      className="px-[clamp(20px,2.2vw,32px)] pt-[140px] pb-[100px] sm:pt-[200px] sm:pb-[120px]"
    >
      <div className="flex flex-col items-stretch justify-between gap-8 sm:flex-row sm:items-end">
        <h2
          id="libs-title"
          data-reveal
          className="m-0 text-[clamp(2rem,1.3rem+3.2vw,4rem)] leading-[1.02] font-bold tracking-[-0.025em]"
        >
          <span className="text-home-muted">
            <FormattedMessage {...messages.headingLine1} />
          </span>
          <br />
          <FormattedMessage {...messages.headingLine2} />
        </h2>
        <a
          href="/docs/getting-started/installation"
          className="inline-flex min-h-12 items-center justify-center bg-primary px-5 font-medium text-white no-underline transition-colors hover:bg-brand-hover"
        >
          <FormattedMessage {...messages.readTheDocs} />
        </a>
      </div>

      <div
        data-reveal
        style={{'--d': '120ms'} as React.CSSProperties}
        className="mt-12 grid grid-cols-1 gap-4 sm:grid-cols-[170px_1fr] sm:gap-7"
      >
        <div
          role="tablist"
          aria-label={intl.formatMessage(messages.libraryGroupsAriaLabel)}
          aria-orientation="vertical"
          className="sticky top-0 z-[2] grid grid-cols-3 content-start gap-1.5 bg-home-bg py-2 sm:static sm:grid-cols-1 sm:py-0"
        >
          {GROUPS.map((g, i) => {
            const on = g.id === selected
            return (
              <button
                key={g.id}
                ref={el => {
                  tabs.current[g.id] = el
                }}
                id={`tab-${g.id}`}
                type="button"
                role="tab"
                aria-selected={on}
                aria-controls="library-panel"
                tabIndex={on ? 0 : -1}
                onClick={() => setSelected(g.id)}
                onKeyDown={e => onKeyDown(e, i)}
                className={`grid min-h-14 cursor-pointer gap-0.5 px-2.5 py-2 text-left transition-[background-color,transform] duration-200 active:scale-[0.98] sm:min-h-16 sm:px-4 sm:py-2.5 ${on ? 'bg-home-ink text-home-bg' : 'bg-home-surface hover:bg-home-raised'}`}
              >
                <b className="font-medium">
                  <FormattedMessage {...g.name} />
                </b>
                <small
                  className={`text-sm ${on ? 'text-[#444]' : 'text-home-muted'}`}
                >
                  <FormattedMessage
                    id="1jJoWjvEuZ"
                    defaultMessage="{count, plural, one {# package} other {# packages}}"
                    description="Number of packages in a library group tab"
                    values={{count: g.items.length}}
                  />
                </small>
              </button>
            )
          })}
        </div>

        <div
          id="library-panel"
          role="tabpanel"
          aria-labelledby={`tab-${group.id}`}
          className="grid content-start gap-1"
        >
          <p className="m-0 pb-3 text-sm text-home-muted">
            <FormattedMessage
              id="HNVLbGWI4h"
              defaultMessage="Downloads · last 30 days ({dateRange})"
              description="Header showing the 30-day date range for package download counts"
              values={{dateRange}}
            />
          </p>
          {group.items.map((item, i) => {
            const count = downloadCounts[item.name]
            const reg = registry(item.href)
            const noteText = intl.formatMessage(item.note)
            return (
              <a
                key={`${group.id}-${item.name}`}
                href={item.href}
                aria-label={intl.formatMessage(
                  {
                    id: 'Q4GbwbHy+o',
                    defaultMessage:
                      '{name}: {note}. {count, plural, one {# download in the last 30 days on {registry}.} other {# downloads in the last 30 days on {registry}.}}',
                    description:
                      'Accessible label for a library card with its description, 30-day download count, and package registry',
                  },
                  {
                    name: item.name,
                    note: noteText,
                    count,
                    registry: reg,
                  }
                )}
                style={{'--i': i} as React.CSSProperties}
                className={`home-pane-in ${band} ${i % 2 ? 'bg-home-band' : 'bg-home-surface'} hover:bg-home-raised`}
              >
                <span>
                  <span className="font-medium break-words">{item.name}</span>
                  <span className="block text-sm text-home-muted">
                    <FormattedMessage {...item.note} />
                  </span>
                </span>
                <span
                  className="text-sm text-home-muted sm:text-right"
                  title={intl.formatMessage(
                    {
                      id: '3z0IcyvoOs',
                      defaultMessage:
                        '{count, plural, one {# download in the last 30 days ({dateRange})} other {# downloads in the last 30 days ({dateRange})}}',
                      description:
                        'Tooltip showing exact 30-day download count and date range for a package',
                    },
                    {
                      count,
                      dateRange,
                    }
                  )}
                >
                  <span className="block font-medium text-home-ink">
                    <span aria-hidden="true">
                      <FormattedNumber
                        value={count}
                        notation="compact"
                        maximumFractionDigits={1}
                      />
                    </span>
                    <span className="sr-only">
                      <FormattedMessage
                        id="pqIVlA9kk5"
                        defaultMessage="{count, plural, one {# download in the last 30 days} other {# downloads in the last 30 days}}"
                        description="Screen-reader text for a package 30-day download count"
                        values={{count}}
                      />
                    </span>
                  </span>
                  <span>{reg}</span>
                </span>
              </a>
            )
          })}
          <a
            key={`${group.id}-docs`}
            href={group.docs}
            style={{'--i': group.items.length} as React.CSSProperties}
            className={`home-pane-in ${band} grid-cols-[1fr_auto] bg-primary text-white hover:bg-brand-hover`}
          >
            <span className="font-medium">
              <FormattedMessage
                id="/mfV3aCdC+"
                defaultMessage="Read the {group} guide"
                description="Link to the documentation guide for the selected library group"
                values={{group: intl.formatMessage(group.name)}}
              />
            </span>
            <span aria-hidden="true" className="text-2xl">
              {ARROW}
            </span>
          </a>
        </div>
      </div>
    </section>
  )
}
