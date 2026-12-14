import * as React from 'react'
import {defineMessages, useIntl} from 'react-intl'
import {Alert, AlertDescription, AlertTitle} from './ui/alert'
import {Info, Lightbulb, AlertTriangle, AlertCircle} from 'lucide-react'

interface AdmonitionProps {
  type?: 'note' | 'tip' | 'info' | 'caution' | 'warning' | 'danger'
  title?: string
  children: React.ReactNode
}

const typeToTitleMessages = defineMessages({
  note: {
    id: 'pXRUBVxWhS',
    defaultMessage: 'Note',
    description: 'Default heading for a note admonition callout',
  },
  tip: {
    id: 'lZ8BgafTMM',
    defaultMessage: 'Tip',
    description: 'Default heading for a tip admonition callout',
  },
  info: {
    id: 'AXUfexJfF7',
    defaultMessage: 'Info',
    description: 'Default heading for an info admonition callout',
  },
  caution: {
    id: 'KbXWc3O7ec',
    defaultMessage: 'Caution',
    description: 'Default heading for a caution admonition callout',
  },
  warning: {
    id: 'q+O8tqQM+e',
    defaultMessage: 'Warning',
    description: 'Default heading for a warning admonition callout',
  },
  danger: {
    id: 'SERABOsTT7',
    defaultMessage: 'Danger',
    description: 'Default heading for a danger admonition callout',
  },
})

const typeToIcon = {
  note: Info,
  tip: Lightbulb,
  info: Info,
  caution: AlertTriangle,
  warning: AlertTriangle,
  danger: AlertCircle,
} as const

const typeToClassName = {
  note: 'border-blue-500 bg-blue-950 text-blue-100',
  tip: 'border-green-500 bg-green-950 text-green-100',
  info: 'border-blue-500 bg-blue-950 text-blue-100',
  caution: 'border-yellow-500 bg-yellow-950 text-yellow-100',
  warning: 'border-orange-500 bg-orange-950 text-orange-100',
  danger: 'border-red-500 bg-red-950 text-red-100',
} as const

export default function Admonition({
  type = 'note',
  title,
  children,
}: AdmonitionProps): React.ReactNode {
  const intl = useIntl()
  const defaultTitle = intl.formatMessage(typeToTitleMessages[type])
  const Icon = typeToIcon[type]
  const className = typeToClassName[type]

  return (
    <Alert className={`my-4 ${className}`}>
      <Icon className="h-4 w-4" />
      {(title || defaultTitle) && (
        <AlertTitle>{title || defaultTitle}</AlertTitle>
      )}
      <AlertDescription>{children}</AlertDescription>
    </Alert>
  )
}
