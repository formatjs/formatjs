import {
  name,
  rule,
} from '#packages/eslint-plugin-formatjs/rules/prefer-full-sentence.js'
import {
  defineMessage,
  dynamicMessage,
  emptyFnCall,
  noMatch,
  spreadJsx,
} from '#packages/eslint-plugin-formatjs/tests/fixtures'
import {ruleTester} from '#packages/eslint-plugin-formatjs/tests/util'

ruleTester.run(name, rule, {
  valid: [
    {
      code: `defineMessage({defaultMessage: 'One line<br>another line'})`,
      settings: {formatjs: {ignoreTag: true}},
    },
    {
      code: `import {defineMessage} from 'react-intl'; defineMessage({defaultMessage: '{day, selectordinal, one {#st of every month} two {#nd of every month} few {#rd of every month} other {#th of every month}}'})`,
    },
    {
      code: `import {defineMessage} from 'react-intl'; defineMessage({defaultMessage: '{day, selectordinal, other {毎月#日}}'})`,
    },
    {
      code: `import {defineMessage} from 'react-intl'; defineMessage({defaultMessage: '{day, selectordinal, other {<b>#th</b> {kind, select, short {#th} other {#th day}}}}'})`,
    },
    {
      code: `import {defineMessage} from 'react-intl'; defineMessage({defaultMessage: '{count, plural, other {On the {day, selectordinal, other {#th}} day}}'})`,
    },
    defineMessage,
    dynamicMessage,
    noMatch,
    spreadJsx,
    emptyFnCall,
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: 'Hello world'
      })
    `,
    },
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: 'Hello {name}'
      })
    `,
    },
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: '{count} items'
      })
    `,
    },
    // Plural branches without leading/trailing whitespace
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: '{count, plural, one {# item} other {# items}}'
      })
    `,
    },
    // Select branches without leading/trailing whitespace
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: '{gender, select, male {He said} female {She said} other {They said}}'
      })
    `,
    },
    // Message with only whitespace (edge case — ignored)
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: ' '
      })
    `,
    },
  ],
  invalid: [
    // A message that can't be parsed doesn't hide the ones after it.
    {
      code: `
defineMessages({
  first: {defaultMessage: '{'},
  second: {defaultMessage: 'Hello '},
})`,
      errors: [{messageId: 'parseError'}, {messageId: 'trailingWhitespace'}],
    },
    {
      code: `import {defineMessage} from 'react-intl'; defineMessage({defaultMessage: '{count, plural, other {#items}}'})`,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `import {defineMessage} from 'react-intl'; defineMessage({defaultMessage: '{day, selectordinal, other {#th with {count, plural, other {#items}}}}'})`,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `import {defineMessage} from 'react-intl'; defineMessage({defaultMessage: '{day, selectordinal, other {#th {name}day}}'})`,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `import {defineMessage} from 'react-intl'; defineMessage({defaultMessage: '{day, selectordinal, other { #th}}'})`,
      errors: [{messageId: 'leadingWhitespace'}],
    },
    // Leading whitespace
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: ' Hello world'})`,
      errors: [{messageId: 'leadingWhitespace'}],
    },
    // Trailing whitespace
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: 'Hello world '})`,
      errors: [{messageId: 'trailingWhitespace'}],
    },
    // Both leading and trailing whitespace
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: ' Hello world '})`,
      errors: [
        {messageId: 'leadingWhitespace'},
        {messageId: 'trailingWhitespace'},
      ],
    },
    // Leading whitespace before placeholder
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: ' {name} said hello'})`,
      errors: [{messageId: 'leadingWhitespace'}],
    },
    // Trailing whitespace after placeholder
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: 'Hello {name} '})`,
      errors: [{messageId: 'trailingWhitespace'}],
    },
    // Placeholder joined to a unit
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: '{count}day'})`,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    // Formatted placeholder joined to a unit abbreviation
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: '{size, number}MB'})`,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    // Word joined before a placeholder
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: 'USD{amount}'})`,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    // Pound placeholder joined to a pluralized unit
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: '{count, plural, one {#day} other {#days}}'})`,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    // JSX
    {
      code: `<FormattedMessage defaultMessage=" hello" />`,
      errors: [{messageId: 'leadingWhitespace'}],
    },
    // Template literal
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: \` hello\`})`,
      errors: [{messageId: 'leadingWhitespace'}],
    },
    // Leading whitespace inside plural branch
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: '{count, plural, one { # item} other {# items}}'
      })
    `,
      errors: [{messageId: 'leadingWhitespace'}],
    },
    // Trailing whitespace inside select branch
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: '{gender, select, male {He said } other {They said}}'
      })
    `,
      errors: [{messageId: 'trailingWhitespace'}],
    },
  ],
})

const notationOptions = [
  {
    allowlist: [
      {argument: 'version', prefix: 'v'},
      {argument: 'quarter', prefix: 'Q'},
      {argument: 'generation', suffix: 'G'},
    ],
  },
]

ruleTester.run(`${name} allowlist`, rule, {
  valid: [
    {
      code: `<FormattedMessage defaultMessage="v{version}" />`,
      options: notationOptions,
    },
    {
      code: `defineMessage({defaultMessage: 'Compare v{version} and Q{quarter, number}'})`,
      options: notationOptions,
    },
    {
      code: `defineMessage({defaultMessage: '版本{version}'})`,
      options: [{allowlist: [{argument: 'version', prefix: '版本'}]}],
    },
    {
      code: `defineMessage({defaultMessage: '{generation}G'})`,
      options: notationOptions,
    },
    {
      code: `defineMessage({defaultMessage: '{count, plural, one {<b>v{version}</b>} other {v{version}}}'})`,
      options: notationOptions,
    },
  ],
  invalid: [
    {
      code: `<FormattedMessage defaultMessage="v{version}" />`,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `defineMessage({defaultMessage: 'v{revision}'})`,
      options: notationOptions,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `defineMessage({defaultMessage: 'previewv{version}'})`,
      options: notationOptions,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `defineMessage({defaultMessage: 'é_2v{version}'})`,
      options: notationOptions,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `defineMessage({defaultMessage: '{generation}GHz'})`,
      options: notationOptions,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `defineMessage({defaultMessage: 'pre\u200dv{version}'})`,
      options: notationOptions,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `defineMessage({defaultMessage: 'v{version} {'})`,
      options: notationOptions,
      errors: [{messageId: 'parseError'}],
    },
    {
      code: `defineMessage({defaultMessage: 'q{quarter}'})`,
      options: notationOptions,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `defineMessage({defaultMessage: '{version}v'})`,
      options: notationOptions,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `defineMessage({defaultMessage: 'v{version}days'})`,
      options: notationOptions,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `defineMessage({defaultMessage: ' v{version} '})`,
      options: notationOptions,
      errors: [
        {messageId: 'leadingWhitespace'},
        {messageId: 'trailingWhitespace'},
      ],
    },
    {
      code: `defineMessage({defaultMessage: 'v{version} {count}day'})`,
      options: notationOptions,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
    {
      code: `defineMessage({defaultMessage: 'v{version, select, other {latest}}'})`,
      options: notationOptions,
      errors: [{messageId: 'placeholderAdjacentToWord'}],
    },
  ],
})
