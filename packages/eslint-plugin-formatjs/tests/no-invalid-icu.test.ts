import {
  name,
  rule,
} from '#packages/eslint-plugin-formatjs/rules/no-invalid-icu.js'
import {
  dynamicMessage,
  emptyFnCall,
  noMatch,
  spreadJsx,
} from '#packages/eslint-plugin-formatjs/tests/fixtures'
import {ruleTester} from '#packages/eslint-plugin-formatjs/tests/util'

ruleTester.run(name, rule, {
  valid: [
    {
      code: `intl.formatMessage({
      defaultMessage: '{count, plural, one {#} other {# more}}',
      description: 'asd'
  }, {count: 1})`,
    },
    {
      code: `this.intl.formatMessage({
      defaultMessage: '{count, plural, one {#} other {# more}}',
      description: 'asd'
  }, {count: 1})`,
    },
    {
      code: `IntlStore.intl.formatMessage({
      defaultMessage: '{count, plural, one {#} other {# more}}',
      description: 'asd'
  }, {count: 1})`,
    },
    {
      code: `intl.formatMessage({
    defaultMessage: '{count, plural, one {#} other {# more}}',
    description: 'asd'
  }, {'count': 1})`,
    },
    {
      code: `import {FormattedMessage} from 'react-intl'
  const a = <FormattedMessage
  defaultMessage="{count, plural, one {#} other {# more}}"
  values={{ count: 1}} />
        `,
    },
    {
      code: `import {FormattedMessage} from 'react-intl'
  const a = <FormattedMessage
  defaultMessage="{count, plural, one {#} other {# more}} {bar}"
  values={{ 'count': 1, bar: 2}} />
        `,
    },
    {
      code: `import {defineMessages, _} from 'react-intl'
  defineMessages({
    foo: {
      defaultMessage: '{count, plural, one {#} other {# more}}',
      description: 'asd'
    }
  })
  defineMessage({
    defaultMessage: '{count, plural, one {#} other {# more}}',
    description: 'asd'
  })
  `,
    },
    {
      code: `
  intl.formatMessage({
    defaultMessage: '{count, plural, one {<a>#</a>} other {# more}}',
    description: 'asd'
  }, {
    count: 1,
    a: (...chunks) => <a>{chunks}</a>
  })
  `,
    },
    {
      code: `
  intl.formatMessage({
    defaultMessage: '{count, plural, one {<a>#</a>} other {# more}}',
    description: 'asd'
  }, {
    ...foo,
    count: 1,
    a: (...chunks) => <a>{chunks}</a>
  })
  `,
    },
    dynamicMessage,
    noMatch,
    spreadJsx,
    emptyFnCall,
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{count, plural, one {#} other {# more}}',
          description: 'asd'
      })`,
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '<b>foo</b>',
          description: 'asd'
      })`,
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{gender, select, female {She} male {He}}',
        })`,
      options: [{requiresOtherClause: {select: false}}],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{count, plural, one {{gender, select, female {She} male {He}}} other {#}}',
        })`,
      options: [{requiresOtherClause: {select: false}}],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{count, plural, one {# item}}',
        })`,
      options: [{requiresOtherClause: {plural: false}}],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{place, selectordinal, one {#st}}',
        })`,
      options: [{requiresOtherClause: {selectordinal: false}}],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{gender, select, female {{count, plural, one {{place, selectordinal, one {#st}}}}} male {He}}',
        })`,
      options: [{requiresOtherClause: false}],
    },
  ],
  invalid: [
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{gender, select, female {She} male {He}}',
        })`,
      errors: [
        {
          messageId: 'parseError',
          data: {
            error: 'MISSING_OTHER_CLAUSE',
          },
        },
      ],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{count, plural, one {# item}}',
        })`,
      options: [{requiresOtherClause: {select: false}}],
      errors: [
        {
          messageId: 'parseError',
          data: {
            error: 'MISSING_OTHER_CLAUSE',
          },
        },
      ],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{place, selectordinal, one {#st}}',
        })`,
      options: [{requiresOtherClause: {select: false}}],
      errors: [
        {
          messageId: 'parseError',
          data: {
            error: 'MISSING_OTHER_CLAUSE',
          },
        },
      ],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{gender, select, female {{count, plural, one {# item}}} male {He}}',
        })`,
      options: [{requiresOtherClause: {select: false}}],
      errors: [
        {
          messageId: 'parseError',
          data: {
            error: 'MISSING_OTHER_CLAUSE',
          },
        },
      ],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '<b>{count, plural, one {# item}}</b>',
        })`,
      options: [{requiresOtherClause: {select: false}}],
      errors: [
        {
          messageId: 'parseError',
          data: {
            error: 'MISSING_OTHER_CLAUSE',
          },
        },
      ],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{place, selectordinal, one {#st}}',
        })`,
      options: [{requiresOtherClause: {plural: false}}],
      errors: [
        {
          messageId: 'parseError',
          data: {
            error: 'MISSING_OTHER_CLAUSE',
          },
        },
      ],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{count, plural, one {# item}}',
        })`,
      options: [{requiresOtherClause: {selectordinal: false}}],
      errors: [
        {
          messageId: 'parseError',
          data: {
            error: 'MISSING_OTHER_CLAUSE',
          },
        },
      ],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{gender, select, female {She} male {He}}',
        })`,
      options: [{requiresOtherClause: {plural: false, selectordinal: false}}],
      errors: [
        {
          messageId: 'parseError',
          data: {
            error: 'MISSING_OTHER_CLAUSE',
          },
        },
      ],
    },
    {
      code: `
        intl.formatMessage({
          defaultMessage: '{count, plural, {#} other {# more}}',
          description: 'asd'
        }, {
          count: 1
        })`,
      errors: [
        {
          messageId: 'parseError',
          data: {
            error: 'EXPECT_PLURAL_ARGUMENT_SELECTOR',
          },
        },
      ],
    },

    {
      code: `
        intl.formatMessage({
          defaultMessage: "{aDifferentKey, plur {#} other {# more}}" },
          { count: 1 }
        )`,
      errors: [
        {
          messageId: 'parseError',
          data: {error: 'INVALID_ARGUMENT_TYPE'},
        },
      ],
    },

    {
      code: `
        this.intl.formatMessage({
          defaultMessage: "{aDifferentKey, plur {#} other {# more}}" },
          { count: 1 }
        )`,
      errors: [
        {
          messageId: 'parseError',
          data: {error: 'INVALID_ARGUMENT_TYPE'},
        },
      ],
    },

    {
      code: `
        IntlStore.intl.formatMessage({
          defaultMessage: "{aDifferentKey, plur {#} other {# more}}" },
          { count: 1 }
        )`,
      errors: [
        {
          messageId: 'parseError',
          data: {error: 'INVALID_ARGUMENT_TYPE'},
        },
      ],
    },
  ],
})
