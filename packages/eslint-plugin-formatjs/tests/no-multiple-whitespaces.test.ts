import {
  name,
  rule,
} from '#packages/eslint-plugin-formatjs/rules/no-multiple-whitespaces.js'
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
    defineMessage,
    dynamicMessage,
    noMatch,
    spreadJsx,
    emptyFnCall,
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: \`a {
          b, select,
            c {d}
            other {e}
        }\`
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
  second: {defaultMessage: 'two  spaces'},
})`,
      errors: [{messageId: 'parseError'}, {messageId: 'noMultipleWhitespaces'}],
      output: `
defineMessages({
  first: {defaultMessage: '{'},
  second: {defaultMessage: "two spaces"},
})`,
    },
    {
      code: "import {defineMessage} from 'react-intl';defineMessage({defaultMessage: 'a \
                  {placeHolder}'})",
      errors: [
        {
          messageId: 'noMultipleWhitespaces',
        },
      ],
      output: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: "a {placeHolder}"})`,
    },
    {
      code: "<FormattedMessage defaultMessage='<b>a</b> b   c'/>",
      errors: [
        {
          messageId: 'noMultipleWhitespaces',
        },
      ],
      output: `<FormattedMessage defaultMessage="<b>a</b> b c"/>`,
    },
    {
      code: "<FormattedMessage defaultMessage='a   thing'/>",
      errors: [
        {
          messageId: 'noMultipleWhitespaces',
        },
      ],
      output: `<FormattedMessage defaultMessage="a thing"/>`,
    },
    {
      code: `
              import {defineMessage} from 'react-intl'
              defineMessage({
                  defaultMessage: 'a   {placeHolder}'
              })`,
      errors: [
        {
          messageId: 'noMultipleWhitespaces',
        },
      ],
      output: `
              import {defineMessage} from 'react-intl'
              defineMessage({
                  defaultMessage: "a {placeHolder}"
              })`,
    },
    {
      code: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`hello     {a, select,
            b {{c, plural, one {  d} other { #}}}
            other {e}
          }\`
        })
      `,
      errors: [
        {
          messageId: 'noMultipleWhitespaces',
        },
      ],
      output: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`hello {a, select,
            b {{c, plural, one { d} other { #}}}
            other {e}
          }\`
        })
      `,
    },
    // Backslash escapes in the template literals
    {
      code: "import {defineMessage} from 'react-intl';defineMessage({defaultMessage: `a\\\\  \\`  {placeHolder}`})",
      errors: [
        {
          messageId: 'noMultipleWhitespaces',
        },
      ],
      output:
        "import {defineMessage} from 'react-intl';defineMessage({defaultMessage: `a\\\\ \\` {placeHolder}`})",
    },
    {
      code: "import {defineMessage} from 'react-intl';defineMessage({defaultMessage: `<em>a  b</em>`})",
      errors: [{messageId: 'noMultipleWhitespaces'}],
      output:
        "import {defineMessage} from 'react-intl';defineMessage({defaultMessage: `<em>a b</em>`})",
    },
    {
      code: "import {defineMessage} from 'react-intl';defineMessage({defaultMessage: `Total:  \\${amount}`})",
      errors: [{messageId: 'noMultipleWhitespaces'}],
      output:
        "import {defineMessage} from 'react-intl';defineMessage({defaultMessage: `Total: \\${amount}`})",
    },
    // Quotes, backslashes and newlines in string literals
    {
      code: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: 'Say "hi"  to\\n"a\\\\b"'})`,
      errors: [{messageId: 'noMultipleWhitespaces'}],
      output: `import {defineMessage} from 'react-intl';defineMessage({defaultMessage: "Say \\"hi\\" to\\n\\"a\\\\b\\""})`,
    },
    // JSX attributes have no backslash escapes
    {
      code: `<FormattedMessage defaultMessage='Say "hi"  &quot;a\\b&quot; & c' />`,
      errors: [{messageId: 'noMultipleWhitespaces'}],
      output: `<FormattedMessage defaultMessage="Say &quot;hi&quot; &quot;a\\b&quot; & c" />`,
    },
    // Multi-line JSX attribute
    {
      code: `<FormattedMessage defaultMessage="a\n  b" />`,
      errors: [{messageId: 'noMultipleWhitespaces'}],
      output: `<FormattedMessage defaultMessage="a b" />`,
    },
  ],
})
