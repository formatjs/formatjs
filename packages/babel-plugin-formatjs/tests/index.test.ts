import * as path from 'path'

import {transformFileSync, transformSync, type PluginItem} from '@babel/core'
import plugin from '#packages/babel-plugin-formatjs/index.js'
import {
  type Options,
  type ExtractedMessageDescriptor,
} from '#packages/babel-plugin-formatjs/types.js'
import {expect, test} from 'vitest'
function transformAndCheck(fn: string, opts: Options = {}) {
  const filePath = path.join(import.meta.dirname, 'fixtures', `${fn}.js`)
  const messages: ExtractedMessageDescriptor[] = []
  const meta = {}
  const {code} = transform(filePath, {
    pragma: '@react-intl',
    ...opts,
    onMsgExtracted(_, msgs) {
      messages.push(...msgs)
    },
    onMetaExtracted(_, m) {
      Object.assign(meta, m)
    },
  })
  return {
    data: {messages, meta},
    code: code?.trim(),
  }
}

test('additionalComponentNames', function () {
  transformAndCheck('additionalComponentNames', {
    additionalComponentNames: ['CustomMessage'],
  })
})

test('additionalFunctionNames', function () {
  transformAndCheck('additionalFunctionNames', {
    additionalFunctionNames: ['t'],
  })
})

test('ast', function () {
  transformAndCheck('ast', {
    ast: true,
  })
})

test('defineMessage', function () {
  transformAndCheck('defineMessage')
})

test('object description is hashed as sorted JSON (#8674)', function () {
  const messages: ExtractedMessageDescriptor[] = []
  const {code} = transformSync(
    `defineMessages({save: {defaultMessage: 'Save', description: {text: 'Button in the editor', maxLength: 10}}})`,
    {
      configFile: false,
      babelrc: false,
      filename: 'messages.js',
      plugins: [
        [
          plugin,
          {
            idInterpolationPattern: '[sha512:contenthash:base64:6]',
            onMsgExtracted: (_: string, msgs: ExtractedMessageDescriptor[]) =>
              messages.push(...msgs),
          } as Options,
        ],
      ],
    }
  )!
  expect(code).toContain('id: "f3NL2C"')
  expect(messages).toEqual([
    {
      id: 'f3NL2C',
      defaultMessage: 'Save',
      description: {text: 'Button in the editor', maxLength: 10},
    },
  ])
})

test('overrideIdFn receives the object description (#8674)', function () {
  let seen: string | object | undefined
  transformSync(
    `defineMessage({defaultMessage: 'Save', description: {text: 'Button', nested: {maxLength: 10}}})`,
    {
      configFile: false,
      babelrc: false,
      filename: 'messages.js',
      plugins: [
        [
          plugin,
          {
            overrideIdFn: (
              _id?: string,
              _defaultMessage?: string,
              description?: string | object
            ) => {
              seen = description
              return 'x'
            },
          } as Options,
        ],
      ],
    }
  )
  expect(seen).toEqual({text: 'Button', nested: {maxLength: 10}})
})

test('descriptionsAsObjects', function () {
  transformAndCheck('descriptionsAsObjects')
})

test('defineMessages', function () {
  transformAndCheck('defineMessages')
})
test('empty', function () {
  transformAndCheck('empty')
})
test('extractFromFormatMessageCall', function () {
  transformAndCheck('extractFromFormatMessageCall')
})
test('extractFromFormatMessageCallStateless', function () {
  transformAndCheck('extractFromFormatMessageCallStateless')
})
test('formatMessageCall', function () {
  transformAndCheck('formatMessageCall')
})
test('FormattedMessage', () => {
  expect(transformAndCheck('FormattedMessage')).toEqual({
    code: `import React, { Component } from 'react';
import { FormattedMessage } from 'react-intl';
import { jsx as _jsx } from "react/jsx-runtime";
export default class Foo extends Component {
  render() {
    return /*#__PURE__*/_jsx(FormattedMessage, {
      id: "foo.bar.baz",
      defaultMessage: "Hello World!"
    });
  }
}`,
    data: {
      messages: [
        {
          defaultMessage: 'Hello World!',
          description: 'The default message.',
          id: 'foo.bar.baz',
        },
      ],
      meta: {},
    },
  })
})
test('inline', function () {
  transformAndCheck('inline')
})
test('templateLiteral', function () {
  transformAndCheck('templateLiteral')
})

test('idInterpolationPattern', function () {
  transformAndCheck('idInterpolationPattern', {
    idInterpolationPattern: '[folder].[name].[sha512:contenthash:hex:6]',
  })
})

test('idInterpolationPattern default', function () {
  transformAndCheck('idInterpolationPattern')
})

test('GH #2663', function () {
  const filePath = path.join(import.meta.dirname, 'fixtures', `2663.js`)
  const messages: ExtractedMessageDescriptor[] = []
  const meta = {}

  const {code} = transformFileSync(filePath, {
    presets: ['@babel/preset-env', '@babel/preset-react'],
    plugins: [
      [
        plugin,
        {
          pragma: '@react-intl',
          onMsgExtracted(_, msgs) {
            messages.push(...msgs)
          },
          onMetaExtracted(_, m) {
            Object.assign(meta, m)
          },
        } as Options,
        Date.now() + '' + ++cacheBust,
      ],
    ],
  })!

  expect({
    data: {messages, meta},
    code: code?.trim(),
  }).toMatchSnapshot()
})

test('GH #6928 - does not force JSX parsing onto plain .ts files', function () {
  const filePath = path.join(import.meta.dirname, 'fixtures', '6928.ts')
  const messages: ExtractedMessageDescriptor[] = []

  const {code} = transformFileSync(filePath, {
    parserOpts: {plugins: ['typescript']},
    plugins: [
      [
        plugin,
        {
          onMsgExtracted(_, msgs) {
            messages.push(...msgs)
          },
        } as Options,
        Date.now() + '' + ++cacheBust,
      ],
    ],
  })!

  expect(code).toMatch(/<T,?>\(x: T\): T => x/)
  expect(messages).toEqual([
    {
      defaultMessage: 'Hello World!',
      description: 'The default message.',
      id: 'foo.bar.baz',
    },
  ])
})

test('GH #6928 - extracts from .tsx when the user enables JSX', function () {
  const filePath = path.join(import.meta.dirname, 'fixtures', '6928.tsx')
  const messages: ExtractedMessageDescriptor[] = []

  transformFileSync(filePath, {
    parserOpts: {plugins: ['typescript', 'jsx']},
    plugins: [
      [
        plugin,
        {
          onMsgExtracted(_, msgs) {
            messages.push(...msgs)
          },
        } as Options,
        Date.now() + '' + ++cacheBust,
      ],
    ],
  })!

  expect(messages).toEqual([
    {
      defaultMessage: 'Hello World!',
      description: 'The default message.',
      id: 'foo.bar.baz',
    },
  ])
})

test('GH #6928 - does not enable JSX syntax on its own', function () {
  const filePath = path.join(import.meta.dirname, 'fixtures', '6928.tsx')

  expect(() =>
    transformFileSync(filePath, {
      parserOpts: {plugins: ['typescript']},
      plugins: [[plugin, {} as Options, Date.now() + '' + ++cacheBust]],
    })
  ).toThrow(/Unexpected token/)
})

test('overrideIdFn', function () {
  transformAndCheck('overrideIdFn', {
    overrideIdFn: (
      id?: string,
      defaultMessage?: string,
      description?: string | object,
      filePath?: string
    ) => {
      const filename = path.basename(filePath!)
      return `${filename}.${id}.${defaultMessage!.length}.${typeof description}`
    },
  })
})
test('removeDefaultMessage', function () {
  transformAndCheck('removeDefaultMessage', {
    removeDefaultMessage: true,
  })
})
test('removeDefaultMessage + overrideIdFn', function () {
  transformAndCheck('removeDefaultMessage', {
    removeDefaultMessage: true,
    overrideIdFn: (
      id?: string,
      defaultMessage?: string,
      description?: string | object,
      filePath?: string
    ) => {
      const filename = path.basename(filePath!)
      return `${filename}.${id}.${defaultMessage!.length}.${typeof description}`
    },
  })
})
test('preserveWhitespace', function () {
  transformAndCheck('preserveWhitespace', {
    preserveWhitespace: true,
  })
})

test('extractSourceLocation', function () {
  const filePath = path.join(
    import.meta.dirname,
    'fixtures',
    'extractSourceLocation.js'
  )
  const messages: ExtractedMessageDescriptor[] = []
  const meta = {}

  const {code} = transform(filePath, {
    pragma: '@react-intl',
    extractSourceLocation: true,
    onMsgExtracted(_, msgs) {
      messages.push(...msgs)
    },
    onMetaExtracted(_, m) {
      Object.assign(meta, m)
    },
  })
  expect(code?.trim()).toMatchSnapshot()
  expect(messages.map(m => m.file).filter(Boolean)).toHaveLength(1)
  expect(meta).toMatchSnapshot()
})

test('Properly throws parse errors', () => {
  expect(() =>
    transform(path.join(import.meta.dirname, 'fixtures', 'icuSyntax.js'))
  ).toThrow('SyntaxError: MALFORMED_ARGUMENT')
})

test('GH #4161 - flatten error should include file and line information', () => {
  expect(() =>
    transform(path.join(import.meta.dirname, 'fixtures', 'flattenError.js'), {
      flatten: true,
    })
  ).toThrow(
    /\[formatjs\] Cannot flatten message in file.*flattenError\.js.*at line \d+, column \d+.*with id "test\.message".*Cannot hoist plural\/select within a tag element/
  )
})

test('skipExtractionFormattedMessage', function () {
  transformAndCheck('skipExtractionFormattedMessage')
})

test('throws defaults to true for non-static descriptors', function () {
  expect(() => transformAndCheck('throwsFalse')).toThrow(
    '[React Intl] Messages must be statically evaluate-able for extraction.'
  )
})

test('throws false skips non-static descriptors and keeps extracting static ones', function () {
  const errors: Error[] = []
  const result = transformAndCheck('throwsFalse', {
    throws: false,
    onMsgError(_, error) {
      errors.push(error)
    },
  })

  expect(errors).toHaveLength(5)
  expect(errors.every(error => error.message.includes('statically'))).toBe(true)
  expect(result.data.messages.map(message => message.defaultMessage)).toEqual([
    'Static defineMessages message',
    'Static formatMessage message',
    'Nested static formatMessage message',
    'Static JSX message',
  ])
  expect(result.code).toContain('id: window.location.hash')
  expect(result.code).toContain('id: status')
  expect(result.code).toContain('defaultMessage: getDynamicMessage()')
  expect(result.code).toContain('Agent.Details.Status.')
})

// See: https://github.com/formatjs/formatjs/issues/3589#issuecomment-1532461569
test('jsxNestedInCallExpr', () => {
  transformAndCheck('jsxNestedInCallExpr')
})

// GH #4471: Test optional chaining with formatMessage
test('optionalChaining', () => {
  const result = transformAndCheck('optionalChaining')
  expect(result.data.messages).toEqual([
    {
      defaultMessage: 'Normal call',
      description: 'Test normal formatMessage call',
      id: 'YWtvBT',
    },
    {
      defaultMessage: 'With optional chaining',
      description: 'Test formatMessage with optional chaining',
      id: 'vB3haT',
    },
    {
      defaultMessage: 'Nested optional chaining',
      description: 'Test nested optional chaining',
      id: 'vfvOrL',
    },
  ])
})

let cacheBust = 1

function transform(
  filePath: string,
  options: Options = {},
  {multiplePasses = false} = {}
) {
  function getPluginConfig(): PluginItem {
    return [plugin, options, Date.now() + '' + ++cacheBust]
  }

  return transformFileSync(filePath, {
    presets: [
      [
        '@babel/preset-env',
        {
          targets: {
            node: '14',
            esmodules: true,
          },
          modules: false,
          ignoreBrowserslistConfig: true,
        },
      ],
      '@babel/preset-react',
    ],
    plugins: multiplePasses
      ? [getPluginConfig(), getPluginConfig()]
      : [getPluginConfig()],
  })!
}

test('$t with no arguments', () => {
  expect(transformAndCheck('shorthandT')).toEqual({
    code: '$t();',
    data: {
      messages: [],
      meta: {},
    },
  })
})

// GH #3537: Test flatten with overrideIdFn
test('GH #3537: flatten with overrideIdFn', function () {
  const result = transformAndCheck('flattenWithOverrideIdFn', {
    flatten: true,
    overrideIdFn: (
      _id?: string,
      defaultMessage?: string,
      _description?: string | object
    ) => {
      // The overrideIdFn should receive the flattened message
      // Generate ID based on message length to verify the message is flattened
      return `msg_${defaultMessage?.length || 0}`
    },
  })

  // Verify that the messages were extracted
  expect(result.data.messages).toHaveLength(2)

  // First message should have flattened content
  // Original: "I have {count, plural, one{a dog} other{many dogs}}"
  // Flattened: "{count,plural,one{I have a dog} other{I have many dogs}}" (56 chars)
  expect(result.data.messages[0].defaultMessage).toBe(
    '{count,plural,one{I have a dog} other{I have many dogs}}'
  )
  // ID should be based on flattened message length (56 chars)
  expect(result.data.messages[0].id).toBe('msg_56')

  // Second message should have flattened content with # replaced by {variable, number}
  // Original: "{topicCount, plural, one {# topic} other {# topics}} and {noteCount, plural, one {# note} other {# notes}}"
  // Flattened: "{topicCount,plural,one{{noteCount,plural,one{{topicCount, number} topic and # note} other{{topicCount, number} topic and # notes}}} other{{noteCount,plural,one{{topicCount, number} topics and # note} other{{topicCount, number} topics and # notes}}}}" (249 chars)
  expect(result.data.messages[1].defaultMessage).toBe(
    '{topicCount,plural,one{{noteCount,plural,one{{topicCount, number} topic and # note} other{{topicCount, number} topic and # notes}}} other{{noteCount,plural,one{{topicCount, number} topics and # note} other{{topicCount, number} topics and # notes}}}}'
  )
  // ID should be based on flattened message length (249 chars)
  expect(result.data.messages[1].id).toBe('msg_249')
})

test('flatten preserves literal pounds inside tags nested in plurals', () => {
  const result = transformAndCheck('flattenLiteralPoundsInPluralTag', {
    flatten: true,
  })

  expect(result.data.messages[0].defaultMessage).toBe(
    "{count,plural,other{<b>'##'</b>}}"
  )
})
