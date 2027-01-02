import {
  name,
  rule,
} from '#packages/eslint-plugin-formatjs/rules/prefer-pound-in-plural.js'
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
    // With an offset, `#` is not the argument value
    `defineMessage({defaultMessage: '{count, plural, offset:1 one {{count} guests} other {{count} guests}}'})`,
    `defineMessage({defaultMessage: '{count} {count, plural, offset:1 one {guest} other {guests}}'})`,
    `defineMessage({defaultMessage: '{count}{count, plural, offset:1 one {st} other {th}}'})`,
    // Inside a nested select, `#` is plain text
    `defineMessage({defaultMessage: '{count, plural, one {# man} other {{gender, select, male {{count} men} other {<b>{count}</b> people}}}}'})`,
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: \`I have {
          count, plural,
            one {an apple}
            other {# apples}
        }.\`
      })
    `,
    },
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: \`I have {
          count, plural,
            one {an apple}
            other {some apples}
        }.\`
      })
    `,
    },
    // Ignore number argument with style option
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: \`I have {count, number, integer} {
          count, plural,
            one {apple}
            other {apples}
        }.\`
      })
    `,
    },
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: \`I have {
          count, plural,
            one {{count, number, integer} apple}
            other {{count, number, integer} apples}
        }.\`
      })
    `,
    },
    // Does not reach into nested plural argument
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: \`I have {
          appleCount, plural,
            one {{
              pearCount, plural,
                one {an apple and a pear}
                other {an apple and # pears}
            }}
            other {{
              pearCount, plural,
                one {{appleCount} apple and a pear}
                other {{appleCount} apple and # pears}
            }}
        }.\`
      })
    `,
    },
    // Checks the matching argument name
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: \`I have {meh} {
          count, plural,
            one {apple}
            other {apples}
        }.\`
      })
    `,
    },
    {
      code: `
      import {defineMessage} from 'react-intl'
      defineMessage({
        defaultMessage: \`I have {
          count, plural,
            one {{meh} apple}
            other {{meh} apples}
        }.\`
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
  second: {defaultMessage: '{n, plural, other {{n} items}}'},
})`,
      errors: [{messageId: 'parseError'}, {messageId: 'preferPoundInPlurals'}],
      output: `
defineMessages({
  first: {defaultMessage: '{'},
  second: {defaultMessage: "{n, plural, other {# items}}"},
})`,
    },
    // Sink the argument preceding the plural argument as `#` into the plural clauses.
    {
      code: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {count} {
            count, plural,
              one {apple}
              other {apples}
          }.\`
        })
      `,
      errors: [{messageId: 'preferPoundInPlurals'}],
      output: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {
            count, plural,
              one {# apple}
              other {# apples}
          }.\`
        })
      `,
    },
    {
      code: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {count, number} {
            count, plural,
              one {apple}
              other {apples}
          }.\`
        })
      `,
      errors: [{messageId: 'preferPoundInPlurals'}],
      output: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {
            count, plural,
              one {# apple}
              other {# apples}
          }.\`
        })
      `,
    },
    // Replace the argument in the plural clause with `#` if applicable.
    {
      code: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {
            count, plural,
              one {{count} apple}
              other {{count} apples}
          }.\`
        })
      `,
      errors: [{messageId: 'preferPoundInPlurals'}],
      output: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {
            count, plural,
              one {# apple}
              other {# apples}
          }.\`
        })
      `,
    },
    {
      code: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {
            count, plural,
              one {{count, number} apple}
              other {{count, number} apples}
          }.\`
        })
      `,
      errors: [{messageId: 'preferPoundInPlurals'}],
      output: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {
            count, plural,
              one {# apple}
              other {# apples}
          }.\`
        })
      `,
    },
    // Empty clause
    {
      code: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {count} {
            count, plural,
              one {apple}
              other {}
          }.\`
        })
      `,
      errors: [{messageId: 'preferPoundInPlurals'}],
      output: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {
            count, plural,
              one {# apple}
              other {# }
          }.\`
        })
      `,
    },
    // Complex example with tags and select argument, where `#` is plain text
    {
      code: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {
            count, plural,
              one {<b>{count}</b> apple}
              other {{
                hasPears, select,
                  true {<b>{count}</b> apples and some pears}
                  other {<b>{count}</b> apples}
              }}
          }.\`
        })
      `,
      errors: [{messageId: 'preferPoundInPlurals'}],
      output: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {
            count, plural,
              one {<b>#</b> apple}
              other {{
                hasPears, select,
                  true {<b>{count}</b> apples and some pears}
                  other {<b>{count}</b> apples}
              }}
          }.\`
        })
      `,
    },
    // Select ordinal
    {
      code: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I won the {ranking}{
            ranking, selectordinal,
              one {st}
              two {nd}
              few {rd}
              other {th}
          } place.\`
        })
      `,
      errors: [{messageId: 'preferPoundInPlurals'}],
      output: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I won the {
            ranking, selectordinal,
              one {#st}
              two {#nd}
              few {#rd}
              other {#th}
          } place.\`
        })
      `,
    },
    // Two cases together
    {
      code: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {count} {
            count, plural,
              one {{count} apple}
              other {{count} apples}
          }.\`
        })
      `,
      errors: [{messageId: 'preferPoundInPlurals'}],
      output: `
        import {defineMessage} from 'react-intl'
        defineMessage({
          defaultMessage: \`I have {
            count, plural,
              one {# # apple}
              other {# # apples}
          }.\`
        })
      `,
    },
  ],
})
