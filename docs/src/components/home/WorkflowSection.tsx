import * as React from 'react'
import {
  defineMessages,
  FormattedMessage,
  IntlProvider,
  type MessageDescriptor,
  useIntl,
} from 'react-intl'

const messages = defineMessages<{
  readonly unread: {readonly count: number | bigint}
}>({
  unread: {
    id: 'diELPKJL/m',
    defaultMessage:
      '{count, plural, one {# new message} other {# new messages}}',
    description: 'Inbox header, count of unread mail',
  },
})

const uiMessages = defineMessages({
  heading: {
    id: 'K8P1ILncfy',
    defaultMessage: 'From component to catalog',
    description: 'Heading for the three-step workflow section on the homepage',
  },
  step1Say: {
    id: '/rD3IM2FZf',
    defaultMessage: 'First, declare messages where they render.',
    description: 'First step headline in the FormatJS workflow section',
  },
  step1Sub: {
    id: 'vcU+hY7bv0',
    defaultMessage:
      '<code>defineMessages</code> keeps the English default, a note for translators and a stable ID next to the component that uses it.',
    description: 'First step description in the FormatJS workflow section',
  },
  step2Say: {
    id: 'kGUc43Q+lP',
    defaultMessage: 'Then extract them with one command.',
    description: 'Second step headline in the FormatJS workflow section',
  },
  step2Sub: {
    id: 'gAko+U+7CM',
    defaultMessage:
      '<code>formatjs extract</code> reads your source and writes a catalog your translation tool can open. The CLI ships native binaries for macOS, Linux and Windows.',
    description: 'Second step description in the FormatJS workflow section',
  },
  step3Say: {
    id: 'pgZPFBy8N/',
    defaultMessage: 'Finally, compile and ship each locale.',
    description: 'Third step headline in the FormatJS workflow section',
  },
  step3Sub: {
    id: 'o56vcgtT7Y',
    defaultMessage:
      '<code>formatjs compile --ast</code> pre-parses every translation, so the browser formats messages without loading the parser.',
    description: 'Third step description in the FormatJS workflow section',
  },
  terminalTab: {
    id: 'DCQDg1TrHi',
    defaultMessage: 'Terminal',
    description:
      'Tab label for the terminal command view in the workflow code preview',
  },
  renderedFr: {
    id: 'mIcIr3/wCP',
    defaultMessage: 'Rendered, locale fr',
    description:
      'Caption above the rendered French message preview in the workflow section',
  },
})

const FR_MESSAGES = {
  [messages.unread.id]:
    '{count, plural, one {# nouveau message} other {# nouveaux messages}}',
}

const STEPS: {say: MessageDescriptor; sub: MessageDescriptor}[] = [
  {say: uiMessages.step1Say, sub: uiMessages.step1Sub},
  {say: uiMessages.step2Say, sub: uiMessages.step2Sub},
  {say: uiMessages.step3Say, sub: uiMessages.step3Sub},
]

type TokenKind = 'plain' | 'keyword' | 'string' | 'muted'
type CodeToken = readonly [TokenKind, string]

const TOKEN_CLASSES: Record<TokenKind, string | undefined> = {
  plain: undefined,
  keyword: 'text-[#c9a8e4]',
  string: 'text-[#d7bfa9]',
  muted: 'text-[#8f8f8f]',
}

const SOURCE_TOKENS: readonly CodeToken[] = [
  ['keyword', 'import'],
  ['plain', ' {defineMessages, FormattedMessage} '],
  ['keyword', 'from'],
  ['plain', ' '],
  ['string', "'react-intl'"],
  ['plain', '\n\n'],
  ['keyword', 'const'],
  [
    'plain',
    ' messages = defineMessages({\n  unread: {\n    defaultMessage:\n      ',
  ],
  ['string', "'{count, plural, one {# new message} other {# new messages}}'"],
  ['plain', ',\n    description: '],
  ['string', "'Inbox header, count of unread mail'"],
  ['plain', ',\n  },\n})\n\n'],
  ['keyword', 'export function'],
  ['plain', ' InboxHeader({count}) {\n  '],
  ['keyword', 'return'],
  [
    'plain',
    ' (\n    <h2>\n      <FormattedMessage {...messages.unread} values={{count}} />\n    </h2>\n  )\n}',
  ],
]

const EXTRACT_TOKENS: readonly CodeToken[] = [
  ['muted', '$'],
  ['plain', ' formatjs extract '],
  ['string', "'src/**/*.tsx'"],
  [
    'plain',
    ' \\\n    --out-file lang/en.json \\\n    --id-interpolation-pattern ',
  ],
  ['string', "'[sha512:contenthash:base64:6]'"],
  ['plain', '\n\n'],
  ['muted', 'lang/en.json'],
  ['plain', '\n{\n  '],
  ['string', '"hak27d"'],
  ['plain', ': {\n    '],
  ['string', '"defaultMessage"'],
  ['plain', ': '],
  ['string', '"{count, plural, one {# new message} other {# new messages}}"'],
  ['plain', ',\n    '],
  ['string', '"description"'],
  ['plain', ': '],
  ['string', '"Inbox header, count of unread mail"'],
  ['plain', '\n  }\n}'],
]

const COMPILE_TOKENS: readonly CodeToken[] = [
  ['muted', '$'],
  [
    'plain',
    ' formatjs compile lang/fr.json --ast \\\n    --out-file compiled-lang/fr.json\n\n',
  ],
  ['muted', 'compiled-lang/fr.json'],
  ['plain', '\n{'],
  ['string', '"hak27d"'],
  ['plain', ': [{'],
  ['string', '"type"'],
  ['plain', ': 6, '],
  ['string', '"value"'],
  ['plain', ': '],
  ['string', '"count"'],
  ['plain', ',\n  '],
  ['string', '"options"'],
  ['plain', ': {'],
  ['string', '"one"'],
  ['plain', ': …, '],
  ['string', '"other"'],
  ['plain', ': …}}]}'],
]

function CodeSnippet({
  tokens,
}: {
  tokens: readonly CodeToken[]
}): React.ReactNode {
  return (
    <pre>
      <code>
        {tokens.map(([kind, text], idx) => {
          const className = TOKEN_CLASSES[kind]
          return className ? (
            <span key={idx} className={className}>
              {text}
            </span>
          ) : (
            <React.Fragment key={idx}>{text}</React.Fragment>
          )
        })}
      </code>
    </pre>
  )
}

export default function WorkflowSection(): React.ReactNode {
  const intl = useIntl()
  const [active, setActive] = React.useState(0)
  const steps = React.useRef<(HTMLDivElement | null)[]>([])

  // The pinned pane follows whichever statement sits in the middle band.
  React.useEffect(() => {
    if (!('IntersectionObserver' in window)) {
      return
    }
    const observer = new IntersectionObserver(
      entries => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            setActive(Number((entry.target as HTMLElement).dataset.step))
          }
        }
      },
      {rootMargin: '-45% 0px -45% 0px'}
    )
    steps.current.forEach(el => el && observer.observe(el))
    return () => observer.disconnect()
  }, [])

  const tabs = [
    'Inbox.tsx',
    intl.formatMessage(uiMessages.terminalTab),
    'compiled-lang/fr.json',
  ]

  return (
    <section
      id="workflow"
      aria-labelledby="flow-title"
      className="block bg-home-surface pb-20 sm:grid sm:grid-cols-12 sm:gap-6 sm:px-[clamp(20px,2.2vw,32px)] sm:pt-20 sm:pb-[120px]"
    >
      <div className="px-[clamp(20px,2.2vw,32px)] pt-12 sm:col-span-5 sm:px-0 sm:pt-0">
        {STEPS.map((step, i) => (
          <div
            key={i}
            data-step={i}
            ref={el => {
              steps.current[i] = el
            }}
            className="flex min-h-[60svh] flex-col justify-center sm:min-h-[80vh] sm:last:min-h-[70vh]"
          >
            {i === 0 && (
              <h2
                id="flow-title"
                className="m-0 mb-12 text-[26px] leading-[1.1] font-bold tracking-[-0.02em] sm:text-[clamp(28px,2.6vw,40px)]"
              >
                <FormattedMessage {...uiMessages.heading} />
              </h2>
            )}
            <p
              className={`m-0 mb-3.5 max-w-[18ch] text-2xl leading-[1.15] font-medium transition-colors duration-300 sm:text-[clamp(24px,2.6vw,40px)] ${i === active ? 'text-home-ink' : 'text-home-muted'}`}
            >
              <FormattedMessage {...step.say} />
            </p>
            <p
              className={`m-0 max-w-[40ch] transition-colors duration-300 ${i === active ? 'text-home-ink' : 'text-home-muted'}`}
            >
              <FormattedMessage
                {...step.sub}
                values={{code: chunks => <code>{chunks}</code>}}
              />
            </p>
          </div>
        ))}
      </div>

      <div className="sticky top-0 z-[2] grid h-[46svh] place-items-center self-start bg-primary p-3 sm:top-[14vh] sm:col-span-6 sm:col-start-7 sm:mt-[14vh] sm:h-[min(72vh,600px)] sm:p-8">
        <div className="flex size-full max-w-[640px] flex-col overflow-hidden rounded-lg bg-[#121212] text-[13px] sm:text-sm">
          <div className="flex gap-0.5 bg-[#1e1e1e] px-1.5 pt-1.5">
            {tabs.map((tab, i) => (
              <span
                key={i}
                className={`rounded-t-md px-3.5 py-2 whitespace-nowrap transition-colors duration-200 ${i === active ? 'bg-[#121212] text-home-ink' : 'text-[#8f8f8f]'}`}
              >
                {tab}
              </span>
            ))}
          </div>
          <div
            key={active}
            className="home-pane-in flex flex-1 flex-col overflow-hidden px-5 py-[18px] [&_pre]:m-0 [&_pre]:leading-[1.6] [&_pre]:break-words [&_pre]:whitespace-pre-wrap [&_pre]:text-[#e6e6e6]"
          >
            {active === 0 && <CodeSnippet tokens={SOURCE_TOKENS} />}
            {active === 1 && <CodeSnippet tokens={EXTRACT_TOKENS} />}
            {active === 2 && (
              <>
                <CodeSnippet tokens={COMPILE_TOKENS} />
                <div
                  lang="fr"
                  className="mt-auto grid gap-1 rounded-md bg-home-ink px-[18px] py-4 text-home-bg"
                >
                  <span className="text-sm text-[#555]">
                    <FormattedMessage {...uiMessages.renderedFr} />
                  </span>
                  <span className="text-xl font-bold sm:text-2xl">
                    <IntlProvider
                      locale="fr"
                      defaultLocale="en"
                      messages={FR_MESSAGES}
                    >
                      <FormattedMessage
                        {...messages.unread}
                        values={{count: 3}}
                      />
                    </IntlProvider>
                  </span>
                </div>
              </>
            )}
          </div>
        </div>
      </div>
    </section>
  )
}
