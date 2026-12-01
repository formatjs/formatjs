import {
  name,
  rule,
} from '#packages/eslint-plugin-formatjs/rules/no-plural-one-without-count.js'
import {
  defineMessage,
  dynamicMessage,
  emptyFnCall,
  noMatch,
  spreadJsx,
} from '#packages/eslint-plugin-formatjs/tests/fixtures'
import {ruleTester} from '#packages/eslint-plugin-formatjs/tests/util'

const message = (defaultMessage: string) => `
  import {defineMessage} from 'react-intl'
  defineMessage({defaultMessage: ${JSON.stringify(defaultMessage)}})
`

const invalid = (defaultMessage: string, ...args: string[]) => ({
  code: message(defaultMessage),
  errors: args.map(argument => ({
    messageId: 'pluralOneWithoutCount',
    data: {argument},
  })),
})

ruleTester.run(name, rule, {
  valid: [
    defineMessage,
    dynamicMessage,
    noMatch,
    spreadJsx,
    emptyFnCall,
    message(
      '{count, plural, =1 {Someone joined the channel} one {# member joined the channel} other {# members joined the channel}}'
    ),
    message('{count, plural, =1 {Delete file} other {Delete files}}'),
    message('{count, plural, one {{count} file} other {{count} files}}'),
    message(
      '{count, plural, one {{count, number} file} other {{count, number} files}}'
    ),
    message('{count, plural, one {<b>#</b> file} other {<b>#</b> files}}'),
    message(
      '{count, plural, one {{gender, select, female {She has {count} file} other {They have {count} file}}} other {# files}}'
    ),
    message(
      '{count, plural, one {{others, plural, =0 {{count} file} other {{count} file and # more}}} other {# files}}'
    ),
    message(
      '{place, selectordinal, one {#st} two {#nd} few {#rd} other {#th}}'
    ),
    message('{count, plural, other {# files}}'),
  ],
  invalid: [
    invalid(
      '{count, plural, one {Someone joined the channel} other {# members joined the channel}}',
      'count'
    ),
    invalid('{count, plural, one {Delete file} other {Delete files}}', 'count'),
    invalid(
      '{count, plural, =1 {Someone joined} one {Someone joined} other {# joined}}',
      'count'
    ),
    invalid('{place, selectordinal, one {first} other {#th}}', 'place'),
    // ICU only replaces `#` directly in a plural branch; inside a nested
    // select it prints a literal "#".
    invalid(
      '{count, plural, one {{gender, select, female {She has # file} other {They have # file}}} other {# files}}',
      'count'
    ),
    // `#` in a nested plural is the nested count, not the outer one.
    invalid(
      '{files, plural, one {{folders, plural, one {# folder} other {# folders}}} other {# files}}',
      'files'
    ),
    invalid(
      '{a, plural, one {An apple} other {# apples}} and {b, plural, one {a pear} other {# pears}}',
      'a',
      'b'
    ),
    invalid(
      '{gender, select, female {{count, plural, one {her file} other {her # files}}} other {{count, plural, one {# file} other {# files}}}}',
      'count'
    ),
    invalid(
      '<b>{count, plural, one {A new message} other {# new messages}}</b>',
      'count'
    ),
  ],
})
