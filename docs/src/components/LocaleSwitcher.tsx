import * as React from 'react'
import {Check, Globe} from 'lucide-react'
import {defineMessages, useIntl} from 'react-intl'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from './ui/dropdown-menu'
import {SUPPORTED_LOCALES, useLocale} from '../utils/locale-context'

const messages = defineMessages({
  changeLanguage: {
    id: 'e21j1doPTA',
    defaultMessage: 'Change language',
    description: 'Accessible label for the language switcher dropdown button',
  },
})

export function LocaleSwitcher(): React.ReactElement {
  const intl = useIntl()
  const {locale, setLocale} = useLocale()
  const activeLocale =
    SUPPORTED_LOCALES.find(entry => entry.code === locale) ??
    SUPPORTED_LOCALES[0]

  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <button
          type="button"
          aria-label={intl.formatMessage(messages.changeLanguage)}
          className="inline-flex h-10 items-center gap-2 rounded-lg border border-border bg-popover px-3 text-sm text-muted-foreground transition-colors hover:bg-accent hover:text-accent-foreground"
        >
          <Globe className="h-4 w-4 shrink-0" aria-hidden="true" />
          <span className="hidden sm:inline">{activeLocale.label}</span>
        </button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-48">
        {SUPPORTED_LOCALES.map(entry => {
          const isSelected = entry.code === locale
          return (
            <DropdownMenuItem
              key={entry.code}
              onSelect={() => setLocale(entry.code)}
              className="flex cursor-pointer items-center justify-between gap-2"
            >
              <span>{entry.label}</span>
              {isSelected && (
                <Check className="h-4 w-4 text-primary" aria-hidden="true" />
              )}
            </DropdownMenuItem>
          )
        })}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
