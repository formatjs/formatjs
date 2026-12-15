import * as React from 'react'
import {useState} from 'react'
import {Menu} from 'lucide-react'
import {defineMessages, useIntl} from 'react-intl'
import {Button} from './ui/button'
import {Sheet, SheetContent, SheetTrigger} from './ui/sheet'
import HomeHeader from './home/HomeHeader'
import Sidebar from './Sidebar'
import Breadcrumbs from './Breadcrumbs'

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
  const [mobileOpen, setMobileOpen] = useState(false)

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

        <main className="flex-grow p-6 pt-16 md:p-8 lg:p-10 md:ms-[280px] overflow-auto">
          <div className="max-w-4xl mx-auto">
            <Breadcrumbs />
            <div className="prose prose-invert max-w-none">{children}</div>
          </div>
        </main>
      </div>
    </div>
  )
}
