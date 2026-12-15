import * as React from 'react'
import {Menu as MenuIcon} from 'lucide-react'
import {defineMessages, FormattedMessage, useIntl} from 'react-intl'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '../ui/dropdown-menu'
import {LocaleSwitcher} from '../LocaleSwitcher'
import {SearchBar} from '../SearchBar'

const messages = defineMessages({
  docs: {
    id: 'geBXL33QDe',
    defaultMessage: 'Docs',
    description: 'Primary navigation link to documentation',
  },
  updates: {
    id: 'zLBgDJ9RC0',
    defaultMessage: 'Updates',
    description: 'Primary navigation link to recent updates section',
  },
  libraries: {
    id: 'lFzNc3jPNI',
    defaultMessage: 'Libraries',
    description: 'Primary navigation link to libraries section',
  },
  icuSyntax: {
    id: 'OKbkKGww9M',
    defaultMessage: 'ICU syntax',
    description: 'Primary navigation link to ICU message syntax documentation',
  },
  github: {
    id: 'tDnaMBFLsi',
    defaultMessage: 'GitHub',
    description: 'Primary navigation link to the FormatJS GitHub repository',
  },
  homeAriaLabel: {
    id: 'BVzyOdggkz',
    defaultMessage: 'FormatJS home',
    description: 'Accessible label for the FormatJS logo link to the homepage',
  },
  primaryNavAriaLabel: {
    id: 'yOOKpAeAFI',
    defaultMessage: 'Primary',
    description: 'Accessible label for the primary navigation landmark',
  },
  installationGuide: {
    id: 'bNp3f4bx8i',
    defaultMessage: 'Installation guide',
    description: 'Header call-to-action link to the installation guide',
  },
  navigationMenuAriaLabel: {
    id: 'YsRvd0rdmJ',
    defaultMessage: 'Navigation menu',
    description: 'Accessible label for the mobile navigation menu button',
  },
})

const navLinks = [
  {
    key: 'docs',
    label: messages.docs,
    href: '/docs/getting-started/installation',
  },
  {key: 'updates', label: messages.updates, href: '/#updates'},
  {key: 'libraries', label: messages.libraries, href: '/#libraries'},
  {
    key: 'icuSyntax',
    label: messages.icuSyntax,
    href: '/docs/core-concepts/icu-syntax',
  },
  {
    key: 'github',
    label: messages.github,
    href: 'https://github.com/formatjs/formatjs',
  },
]

export default function HomeHeader(): React.ReactNode {
  const intl = useIntl()

  return (
    <header className="absolute inset-x-0 top-0 z-20 flex items-center gap-4 px-[clamp(20px,2.2vw,32px)] py-4 md:gap-8 md:py-5">
      <a
        href="/"
        aria-label={intl.formatMessage(messages.homeAriaLabel)}
        className="inline-flex items-center gap-2.5 text-lg font-bold tracking-tight no-underline"
      >
        <img src="/img/logo-icon.svg" alt="" width={26} height={28} />
        {/* oxlint-disable-next-line formatjs/no-literal-string-in-jsx */}
        <span>FormatJS</span>
      </a>

      <nav
        aria-label={intl.formatMessage(messages.primaryNavAriaLabel)}
        className="ml-auto hidden items-center gap-7 lg:flex"
      >
        {navLinks.map(link => (
          <a
            key={link.key}
            href={link.href}
            className="font-medium no-underline hover:underline"
          >
            <FormattedMessage {...link.label} />
          </a>
        ))}
      </nav>

      <div className="ml-auto flex items-center gap-3 lg:ml-0">
        <SearchBar />
        <div className="hidden sm:block">
          <LocaleSwitcher />
        </div>
        <a
          href="/docs/getting-started/installation"
          className="hidden min-h-12 items-center bg-primary px-5 font-medium text-white no-underline transition-colors hover:bg-brand-hover sm:inline-flex"
        >
          <FormattedMessage {...messages.installationGuide} />
        </a>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <button
              type="button"
              aria-label={intl.formatMessage(messages.navigationMenuAriaLabel)}
              className="inline-flex size-11 items-center justify-center bg-home-raised lg:hidden"
            >
              <MenuIcon className="size-5" />
            </button>
          </DropdownMenuTrigger>
          <DropdownMenuContent
            align="end"
            className="w-56 border-home-raised bg-home-surface"
          >
            {[
              ...navLinks,
              {
                key: 'installationGuide',
                label: messages.installationGuide,
                href: navLinks[0].href,
              },
            ].map(link => (
              <DropdownMenuItem key={link.key} asChild>
                <a href={link.href} className="cursor-pointer text-home-ink">
                  <FormattedMessage {...link.label} />
                </a>
              </DropdownMenuItem>
            ))}
            <div className="border-t border-home-raised px-2 py-2 sm:hidden">
              <LocaleSwitcher />
            </div>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </header>
  )
}
