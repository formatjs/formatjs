import * as React from 'react'
import {useEffect, useRef, useState} from 'react'
import {ChevronDown, List} from 'lucide-react'
import {defineMessages, useIntl} from 'react-intl'
import type {TocHeading} from '../utils/toc'

const messages = defineMessages({
  onThisPage: {
    id: '+x64SrmV3v',
    defaultMessage: 'On this page',
    description:
      'Heading and accessible label for the in-page table of contents subnavigation',
  },
})

interface TableOfContentsProps {
  headings: TocHeading[]
  activeId: string | null
  onSelectHeading: (id: string) => void
}

function handleHeadingClick(
  event: React.MouseEvent<HTMLAnchorElement>,
  id: string,
  onSelectHeading: (id: string) => void
): void {
  if (
    event.metaKey ||
    event.ctrlKey ||
    event.shiftKey ||
    event.altKey ||
    event.button !== 0
  ) {
    return
  }
  event.preventDefault()
  onSelectHeading(id)
}

export function TableOfContentsDesktop({
  headings,
  activeId,
  onSelectHeading,
}: TableOfContentsProps): React.ReactNode {
  const intl = useIntl()
  const activeLinkRef = useRef<HTMLAnchorElement | null>(null)

  useEffect(() => {
    activeLinkRef.current?.scrollIntoView({
      block: 'nearest',
      behavior: 'auto',
    })
  }, [activeId])

  if (headings.length === 0) {
    return null
  }

  const label = intl.formatMessage(messages.onThisPage)

  return (
    <aside
      aria-label={label}
      className="hidden xl:block w-[240px] shrink-0 border-s border-purple-500/20 top-[88px] end-0 h-[calc(100%-88px)] fixed overflow-y-auto z-[900] bg-gradient-to-b from-background/80 to-gray-950/50 backdrop-blur-sm"
    >
      <nav className="py-5 px-4">
        <h3 className="mb-3 text-xs font-bold text-purple-400 uppercase tracking-wider">
          {label}
        </h3>
        <ul className="space-y-1 border-s border-purple-500/20">
          {headings.map(heading => {
            const isActive = heading.id === activeId
            return (
              <li key={heading.id}>
                <a
                  ref={isActive ? activeLinkRef : undefined}
                  href={`#${heading.id}`}
                  onClick={event =>
                    handleHeadingClick(event, heading.id, onSelectHeading)
                  }
                  aria-current={isActive ? 'location' : undefined}
                  className={`block -ms-px border-s-2 py-1 text-[13px] leading-snug transition-colors break-words ${
                    heading.level === 3 ? 'ps-5' : 'ps-3'
                  } ${
                    isActive
                      ? 'border-purple-400 text-purple-300 font-medium'
                      : 'border-transparent text-gray-400 hover:text-gray-200 hover:border-purple-500/40'
                  }`}
                >
                  {heading.text}
                </a>
              </li>
            )
          })}
        </ul>
      </nav>
    </aside>
  )
}

export function TableOfContentsMobile({
  headings,
  activeId,
  onSelectHeading,
}: TableOfContentsProps): React.ReactNode {
  const intl = useIntl()
  const [open, setOpen] = useState(false)

  if (headings.length === 0) {
    return null
  }

  const label = intl.formatMessage(messages.onThisPage)
  const activeHeading = headings.find(heading => heading.id === activeId)

  return (
    <div className="xl:hidden mb-6 rounded-lg border border-purple-500/20 bg-gray-950/70 backdrop-blur-sm">
      <button
        type="button"
        onClick={() => setOpen(prev => !prev)}
        aria-expanded={open}
        className="w-full flex items-center justify-between gap-2 px-4 py-2.5 text-sm text-gray-200 hover:text-white transition-colors"
      >
        <span className="flex items-center gap-2 min-w-0">
          <List className="h-4 w-4 shrink-0 text-purple-400" />
          <span className="font-semibold text-purple-300 shrink-0">
            {label}
          </span>
          {activeHeading && (
            <span className="text-gray-400 truncate text-xs">
              {activeHeading.text}
            </span>
          )}
        </span>
        <ChevronDown
          className={`h-4 w-4 shrink-0 text-gray-400 transition-transform duration-200 ${
            open ? 'rotate-180' : ''
          }`}
        />
      </button>
      {open && (
        <nav
          aria-label={label}
          className="border-t border-purple-500/20 px-3 py-2 max-h-72 overflow-y-auto"
        >
          <ul className="space-y-0.5">
            {headings.map(heading => {
              const isActive = heading.id === activeId
              return (
                <li key={heading.id}>
                  <a
                    href={`#${heading.id}`}
                    onClick={event => {
                      handleHeadingClick(event, heading.id, onSelectHeading)
                      setOpen(false)
                    }}
                    aria-current={isActive ? 'location' : undefined}
                    className={`block rounded-md py-1.5 text-sm transition-colors break-words ${
                      heading.level === 3 ? 'ps-6 pe-2' : 'px-2'
                    } ${
                      isActive
                        ? 'bg-purple-500/15 text-purple-300 font-medium'
                        : 'text-gray-400 hover:text-white hover:bg-white/5'
                    }`}
                  >
                    {heading.text}
                  </a>
                </li>
              )
            })}
          </ul>
        </nav>
      )}
    </div>
  )
}
