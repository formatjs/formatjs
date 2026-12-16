import * as React from 'react'
import {useCallback, useEffect, useRef, useState} from 'react'
import {Menu} from 'lucide-react'
import {defineMessages, useIntl} from 'react-intl'
import {Button} from './ui/button'
import {Sheet, SheetContent, SheetTrigger} from './ui/sheet'
import HomeHeader from './home/HomeHeader'
import Sidebar from './Sidebar'
import Breadcrumbs from './Breadcrumbs'
import {TableOfContentsDesktop, TableOfContentsMobile} from './TableOfContents'
import {usePageContext} from '../utils/page-context'
import {
  extractHeadings,
  getActiveHeadingId,
  type TocHeading,
} from '../utils/toc'

const messages = defineMessages({
  docsMenuAria: {
    id: 'c+NDw0ndNg',
    defaultMessage: 'Documentation menu',
    description:
      'Accessible label for the mobile documentation sidebar toggle button',
  },
})

interface LayoutProps {
  children: React.ReactNode
}

export default function Layout({children}: LayoutProps): React.ReactNode {
  const intl = useIntl()
  const {urlPathname} = usePageContext()
  const [mobileOpen, setMobileOpen] = useState(false)
  const [headings, setHeadings] = useState<TocHeading[]>([])
  const [activeId, setActiveId] = useState<string | null>(null)
  const mainRef = useRef<HTMLElement | null>(null)
  const contentRef = useRef<HTMLDivElement | null>(null)

  const syncActiveHeading = useCallback((currentHeadings: TocHeading[]) => {
    const container = mainRef.current
    if (!container || currentHeadings.length === 0) {
      setActiveId(null)
      return
    }
    const containerTop = container.getBoundingClientRect().top
    const positions: Array<{id: string; top: number}> = []
    for (const heading of currentHeadings) {
      const el = document.getElementById(heading.id)
      if (el) {
        positions.push({
          id: heading.id,
          top: el.getBoundingClientRect().top - containerTop,
        })
      }
    }
    setActiveId(getActiveHeadingId(positions))
  }, [])

  useEffect(() => {
    const contentEl = contentRef.current
    if (!contentEl) {
      return
    }

    const update = (): void => {
      const extracted = extractHeadings(contentEl)
      setHeadings(extracted)
      syncActiveHeading(extracted)
    }

    update()

    if (typeof MutationObserver === 'undefined') {
      return
    }

    const observer = new MutationObserver(update)
    observer.observe(contentEl, {childList: true, subtree: true})
    return () => observer.disconnect()
  }, [urlPathname, syncActiveHeading])

  useEffect(() => {
    const container = mainRef.current
    if (!container || headings.length === 0) {
      return
    }

    let rafId = 0
    const onScroll = (): void => {
      if (rafId) {
        return
      }
      rafId = window.requestAnimationFrame(() => {
        rafId = 0
        syncActiveHeading(headings)
      })
    }

    container.addEventListener('scroll', onScroll, {passive: true})
    return () => {
      container.removeEventListener('scroll', onScroll)
      if (rafId) {
        window.cancelAnimationFrame(rafId)
      }
    }
  }, [headings, syncActiveHeading])

  const handleSelectHeading = useCallback((id: string) => {
    const target = document.getElementById(id)
    if (target) {
      target.scrollIntoView({behavior: 'smooth', block: 'start'})
    }
    window.history.replaceState(null, '', `#${id}`)
    setActiveId(id)
  }, [])

  return (
    <div className="flex flex-col h-screen pt-[76px] sm:pt-[88px] bg-gradient-to-br from-gray-950 via-background to-gray-950">
      <HomeHeader />

      <div className="flex flex-grow overflow-hidden">
        {/* Mobile Sidebar Toggle Button */}
        <Sheet open={mobileOpen} onOpenChange={setMobileOpen}>
          <SheetTrigger asChild>
            <Button
              variant="default"
              size="icon"
              aria-label={intl.formatMessage(messages.docsMenuAria)}
              className="fixed top-[84px] sm:top-[96px] start-2.5 z-[1200] md:hidden bg-gradient-to-r from-purple-600 to-indigo-600 hover:from-purple-700 hover:to-indigo-700 shadow-lg"
            >
              <Menu className="h-5 w-5" />
            </Button>
          </SheetTrigger>
          <SheetContent
            side="left"
            className="w-[280px] p-0 top-[76px] h-[calc(100%-76px)] sm:top-[88px] sm:h-[calc(100%-88px)] bg-gray-950 border-purple-500/20"
          >
            <Sidebar />
          </SheetContent>
        </Sheet>

        {/* Permanent Sidebar for Desktop */}
        <aside className="hidden md:block w-[280px] shrink-0 border-e border-purple-500/20 top-[88px] start-0 h-[calc(100%-88px)] fixed overflow-auto z-[1000]">
          <Sidebar />
        </aside>

        <main
          ref={mainRef}
          className={`flex-grow p-6 pt-16 md:p-8 lg:p-10 md:ms-[280px] overflow-auto ${
            headings.length > 0 ? 'xl:me-[240px]' : ''
          }`}
        >
          <div className="max-w-4xl mx-auto">
            <Breadcrumbs />
            <TableOfContentsMobile
              headings={headings}
              activeId={activeId}
              onSelectHeading={handleSelectHeading}
            />
            <div ref={contentRef} className="prose prose-invert max-w-none">
              {children}
            </div>
          </div>
        </main>

        <TableOfContentsDesktop
          headings={headings}
          activeId={activeId}
          onSelectHeading={handleSelectHeading}
        />
      </div>
    </div>
  )
}
