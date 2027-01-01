import {ruleTester} from '#packages/eslint-plugin-formatjs/tests/util'
import {
  rule,
  name,
} from '#packages/eslint-plugin-formatjs/rules/no-camel-case.js'
import {
  dynamicMessage,
  noMatch,
  spreadJsx,
  emptyFnCall,
  defineMessage,
} from '#packages/eslint-plugin-formatjs/tests/fixtures'

ruleTester.run(name, rule, {
  valid: [defineMessage, dynamicMessage, noMatch, spreadJsx, emptyFnCall],
  invalid: [
    {
      code: `
              import {defineMessage} from 'react-intl'
              defineMessage({
                  defaultMessage: 'a {placeHolder}'
              })`,
      errors: [{messageId: 'camelcase'}],
    },
    {
      code: `
              import {defineMessage} from 'react-intl'
              defineMessage({
                  defaultMessage: '{itemCount, number} {startDate, date} {startTime, time} {userKind, select, other {x}}'
              })`,
      errors: Array.from({length: 4}, () => ({messageId: 'camelcase'})),
    },
    {
      code: `
              import {defineMessage} from 'react-intl'
              defineMessage({
                  defaultMessage: '{kind, select, a {{firstName}} other {<b>{lastName}</b>}}'
              })`,
      errors: [{messageId: 'camelcase'}, {messageId: 'camelcase'}],
    },
  ],
})
