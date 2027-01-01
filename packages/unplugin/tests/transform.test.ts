import {SourceMap} from 'node:module'
import {describe, expect, test} from 'vitest'
import {transform, type Options} from '#packages/unplugin/transform.js'
import {interpolateName} from '@formatjs/ts-transformer'

function t(
  code: string,
  options: Options = {},
  filename = '/path/to/file.tsx'
) {
  const result = transform(code, filename, options)
  return result?.code ?? code
}

describe('@formatjs/unplugin transform', () => {
  test('parses JSX when the module id has a query or hash (#6895)', () => {
    const input = `export const x = <div>{intl.formatMessage({defaultMessage: "Hello world"})}</div>`
    const options = {
      idInterpolationPattern: '[sha512:contenthash:base64:6]',
      ast: true,
    }
    const expected = transform(input, '/src/route.tsx', options)

    expect(expected).toBeDefined()
    expect(
      transform(input, '/src/route.tsx?tsr-split=component', options)
    ).toEqual(expected)
    expect(transform(input, '/src/route.tsx#route-chunk', options)).toEqual(
      expected
    )
  })

  describe('local string constants (#7682)', () => {
    const options: Options = {
      ast: true,
      overrideIdFn: (_id, message) => message ?? '',
    }

    test.each([
      [
        'module constant',
        `const greeting = 'Hello'; <FormattedMessage defaultMessage={greeting} />`,
      ],
      [
        'native template evaluation',
        "const name = 'lo'; const greeting = `Hel${name}`; <FormattedMessage defaultMessage={greeting} />",
      ],
      [
        'native conditional evaluation',
        "const greeting = true ? 'Hello' : 'Wrong'; <FormattedMessage defaultMessage={greeting} />",
      ],
      [
        'native operator evaluation',
        "const count = 1 + 1; const greeting = count === 2 && 'Hello'; <FormattedMessage defaultMessage={greeting} />",
      ],
      [
        'Unicode source offsets',
        "const other = '😀é'; const greeting = 'Hello'; <FormattedMessage defaultMessage={greeting} />",
      ],
      [
        'component constant',
        `function Greeting() { const greeting = 'Hello'; return <FormattedMessage defaultMessage={greeting} /> }`,
      ],
      [
        'arrow component constant',
        `const Greeting = () => { const greeting = 'Hello'; return <FormattedMessage defaultMessage={greeting} /> }`,
      ],
      [
        'inner constant shadows outer',
        `const greeting = 'Wrong'; { const greeting = 'Hello'; <FormattedMessage defaultMessage={greeting} /> }`,
      ],
      [
        'initializer uses declaration scope',
        `const greeting = 'Hello'; const alias = greeting; { const greeting = 'Wrong'; <FormattedMessage defaultMessage={alias} /> }`,
      ],
      [
        'constant chains and concatenations',
        "const first = 'Hel'; const second = `lo`; const greeting = first + second; <FormattedMessage defaultMessage={greeting} />",
      ],
      [
        'TypeScript assertions',
        `const greeting = ('Hello' as const) satisfies string; <FormattedMessage defaultMessage={greeting!} />`,
      ],
    ])('%s', (_name, source) => {
      const output = t(source, options)
      expect(output).toContain('id="Hello"')
      expect(output).toContain('defaultMessage={[{"type":0,"value":"Hello"}]}')
    })

    test('preserves TypeScript angle assertions during native evaluation', () => {
      const source = `const greeting = <string>'Hello'; defineMessage({defaultMessage: greeting})`
      expect(t(source, options, 'messages.ts')).toContain('id: "Hello"')
    })

    test.each([
      ['defineMessage', `defineMessage({defaultMessage: greeting})`],
      ['defineMessages', `defineMessages({hello: {defaultMessage: greeting}})`],
      ['formatMessage', `intl.formatMessage({defaultMessage: greeting})`],
      ['compiled JSX', `_jsx(FormattedMessage, {defaultMessage: greeting})`],
    ])('%s resolves descriptor values', (_name, expression) => {
      const output = t(`const greeting = 'Hello'; ${expression}`, options)
      expect(output).toContain('id: "Hello"')
      expect(output).toContain('defaultMessage: [{"type":0,"value":"Hello"}]')
    })

    test('resolves id and description constants', () => {
      const source = `const id = 'greeting'; const description = 'Inbox header'; const message = 'Hello'; defineMessage({id, defaultMessage: message, description})`
      const output = t(source, {ast: true})
      expect(output).toContain('id: "greeting"')
      expect(output).toContain('defaultMessage: [{"type":0,"value":"Hello"}]')
      expect(output).not.toContain('message, description')
    })

    test('rewrites shorthand defaultMessage and removes its property', () => {
      const source = `const defaultMessage = 'Hello'; defineMessage({defaultMessage})`
      expect(t(source, options)).toContain(
        'defaultMessage: [{"type":0,"value":"Hello"}]'
      )
      expect(t(source, {removeDefaultMessage: true})).toContain(
        'defineMessage({id: "NhX4DJ", })'
      )
    })

    test('keeps switch discriminants outside the case scope', () => {
      const source = `const greeting = 'Hello'; switch (intl.formatMessage({defaultMessage: greeting})) { default: const greeting = 'Wrong' }`
      expect(t(source, options)).toContain('id: "Hello"')
    })

    test('keeps static-block var declarations inside the class', () => {
      const source = `const greeting = 'Hello'; class Example { static { var greeting = 'Wrong' } } <FormattedMessage defaultMessage={greeting} />`
      expect(t(source, options)).toContain('id="Hello"')
    })

    test('does not leak sibling-block declarations', () => {
      const source = `const greeting = 'Hello'; { const greeting = 'Wrong' } <FormattedMessage defaultMessage={greeting} />`
      expect(t(source, options)).toContain('id="Hello"')
    })

    test.each([
      [
        'parameter',
        `function Greeting(greeting) { return <FormattedMessage defaultMessage={greeting} /> }`,
      ],
      [
        'destructured parameter',
        `function Greeting({greeting}) { return <FormattedMessage defaultMessage={greeting} /> }`,
      ],
      [
        'rest parameter',
        `const Greeting = (...greeting) => <FormattedMessage defaultMessage={greeting} />`,
      ],
      [
        'later const',
        `{ <FormattedMessage defaultMessage={greeting} />; const greeting = 'Wrong' }`,
      ],
      [
        'later let',
        `{ <FormattedMessage defaultMessage={greeting} />; let greeting = 'Wrong' }`,
      ],
      [
        'hoisted var',
        `function Greeting() { <FormattedMessage defaultMessage={greeting} />; { var greeting = 'Wrong' } }`,
      ],
      [
        'function declaration',
        `{ <FormattedMessage defaultMessage={greeting} />; function greeting() {} }`,
      ],
      [
        'class declaration',
        `{ <FormattedMessage defaultMessage={greeting} />; class greeting {} }`,
      ],
      [
        'named function expression',
        `const Greeting = function greeting() { return <FormattedMessage defaultMessage={greeting} /> }`,
      ],
      [
        'catch parameter',
        `try {} catch (greeting) { <FormattedMessage defaultMessage={greeting} /> }`,
      ],
      [
        'destructured declaration',
        `{ const {greeting} = values; <FormattedMessage defaultMessage={greeting} /> }`,
      ],
      [
        'quoted enum member',
        `enum Values { 'greeting' = 'Wrong', other = +intl.formatMessage({defaultMessage: greeting}) }`,
      ],
      [
        'loop binding',
        `for (const greeting of values) { <FormattedMessage defaultMessage={greeting} /> }`,
      ],
      [
        'switch binding',
        `switch (value) { case 1: <FormattedMessage defaultMessage={greeting} />; break; default: const greeting = 'Wrong' }`,
      ],
    ])('%s blocks outer constant', (_name, body) => {
      const source = `const greeting = 'Hello'; ${body}`
      expect(t(source, options)).toBe(source)
    })

    test.each([
      `let greeting = 'Hello'; <FormattedMessage defaultMessage={greeting} />`,
      `var greeting = 'Hello'; <FormattedMessage defaultMessage={greeting} />`,
      `import {greeting} from './messages'; <FormattedMessage defaultMessage={greeting} />`,
      `const greeting = getGreeting(); <FormattedMessage defaultMessage={greeting} />`,
      `const greeting = other; const other = greeting; <FormattedMessage defaultMessage={greeting} />`,
      `const greeting = greeting; <FormattedMessage defaultMessage={greeting} />`,
      `const greeting = 'Hello'; greeting = 'Changed'; <FormattedMessage defaultMessage={greeting} />`,
    ])(
      'leaves mutable, imported, dynamic, or cyclic values unchanged: %s',
      source => {
        expect(t(source, options)).toBe(source)
      }
    )
  })

  describe('id generation', () => {
    test('inserts generated id into formatMessage call', () => {
      const input = `intl.formatMessage({defaultMessage: 'Hello World', description: 'greeting'})`
      expect(t(input)).toBe(
        `intl.formatMessage({id: "zsxcPt", defaultMessage: 'Hello World',})`
      )
    })

    test('inserts generated id into FormattedMessage JSX', () => {
      const input = `<FormattedMessage defaultMessage="Hello World" description="greeting" />`
      expect(t(input)).toBe(
        `<FormattedMessage id="zsxcPt" defaultMessage="Hello World" />`
      )
    })

    test('preserves existing id when no overrideIdFn', () => {
      const input = `intl.formatMessage({id: 'my.id', defaultMessage: 'Hello'})`
      expect(t(input)).toBe(
        `intl.formatMessage({id: "my.id", defaultMessage: 'Hello'})`
      )
    })

    test.each([
      [`id='Say "hi"'`, `id={"Say \\"hi\\""}`],
      [`id={'Say "hi"'}`, `id={"Say \\"hi\\""}`],
      [`id="a\\b"`, `id={"a\\\\b"}`],
      [`id="Terms &amp;amp; conditions"`, `id={"Terms &amp; conditions"}`],
      [`id={'two\\nlines'}`, `id={"two\\nlines"}`],
      [`id="It's <b>ok</b>"`, `id="It's <b>ok</b>"`],
    ])('keeps the value of the JSX attribute %s', (attribute, expected) => {
      expect(t(`<FormattedMessage ${attribute} />`)).toBe(
        `<FormattedMessage ${expected} />`
      )
    })

    test('writes a generated JSX id that contains quotes as an expression', () => {
      const output = t(`<FormattedMessage defaultMessage='Say "hi"' />`, {
        overrideIdFn: (_id, defaultMessage) => defaultMessage ?? '',
      })
      expect(output).toBe(
        `<FormattedMessage id={"Say \\"hi\\""} defaultMessage='Say "hi"' />`
      )
    })

    test('inserts the id after the type arguments of a JSX element', () => {
      const output = t(`<FormattedMessage<Values> defaultMessage="Hello" />`)
      expect(output).toMatch(
        /^<FormattedMessage<Values> id="[^"]+" defaultMessage="Hello" \/>$/
      )
    })

    test('overrideIdFn takes precedence over idInterpolationPattern', () => {
      const input = `intl.formatMessage({defaultMessage: 'Hello', description: 'greeting'})`
      expect(
        t(input, {
          overrideIdFn: (_id, defaultMessage, _description, filePath) =>
            `${filePath}:${defaultMessage}`,
          idInterpolationPattern: '[sha512:contenthash:base64:6]',
        })
      ).toBe(
        `intl.formatMessage({id: "/path/to/file.tsx:Hello", defaultMessage: 'Hello',})`
      )
    })

    test('custom idInterpolationPattern', () => {
      const input = `intl.formatMessage({defaultMessage: 'Hello', description: 'greeting'})`
      expect(
        t(input, {idInterpolationPattern: '[sha512:contenthash:base64:6]'})
      ).toBe(`intl.formatMessage({id: "K+VETU", defaultMessage: 'Hello',})`)
      expect(
        t(input, {idInterpolationPattern: '[sha512:contenthash:hex:8]'})
      ).toBe(`intl.formatMessage({id: "2be5444d", defaultMessage: 'Hello',})`)
    })

    test('generates same id as babel-plugin for same content', () => {
      // The default pattern is [sha512:contenthash:base64:6]
      // Content is `defaultMessage#description` or just `defaultMessage`
      const input = `intl.formatMessage({defaultMessage: 'Hello World', description: 'greeting'})`
      expect(t(input)).toBe(
        `intl.formatMessage({id: "zsxcPt", defaultMessage: 'Hello World',})`
      )
    })
  })

  test('object description is hashed as sorted JSON (#8674)', () => {
    const output = t(
      `defineMessage({defaultMessage: 'Save', description: {text: 'Button in the editor', maxLength: 10}})`,
      {idInterpolationPattern: '[sha512:contenthash:base64:6]'}
    )
    expect(output).toContain('id: "f3NL2C"')
    expect(output).not.toContain('description')
  })

  test('object description uses sorted JSON in non-native interpolation patterns (#8674)', () => {
    const output = t(
      `defineMessage({defaultMessage: 'Save', description: {text: 'Button in the editor', maxLength: 10}})`,
      {idInterpolationPattern: '[content]'}
    )
    expect(output).toContain(
      'id: "Save#{\\"maxLength\\":10,\\"text\\":\\"Button in the editor\\"}"'
    )
    expect(output).not.toContain('description')
  })

  test('overrideIdFn receives the object description (#8674)', () => {
    let seen: string | object | undefined
    t(
      `<FormattedMessage defaultMessage="Save" description={{text: 'Button', nested: {maxLength: 10}}} />`,
      {
        overrideIdFn: (_id, _defaultMessage, description) => {
          seen = description
          return 'x'
        },
      }
    )
    expect(seen).toEqual({text: 'Button', nested: {maxLength: 10}})
  })

  describe('description removal', () => {
    test('removes description from call expression', () => {
      const input = `intl.formatMessage({id: 'test', defaultMessage: 'Hello', description: 'greeting'})`
      expect(t(input)).toBe(
        `intl.formatMessage({id: "test", defaultMessage: 'Hello',})`
      )
    })

    test('removes description from JSX', () => {
      const input = `<FormattedMessage id="test" defaultMessage="Hello" description="greeting" />`
      expect(t(input)).toBe(
        `<FormattedMessage id="test" defaultMessage="Hello" />`
      )
    })

    test('removes description from single-line JSX when description precedes defaultMessage', () => {
      // Regression test for: https://github.com/formatjs/formatjs/issues/6164
      // When description comes before defaultMessage on the same line, the
      // generated code must preserve a space between the tag name and defaultMessage,
      // and the generated id must not be swallowed by the description removal.
      const input = `<FormattedMessage description="Test" defaultMessage="Test" />`
      expect(t(input)).toBe(
        `<FormattedMessage id="Sz8KN3" defaultMessage="Test" />`
      )
    })
  })

  describe('comments and formatting around removed values', () => {
    test.each([
      [
        'a block comment before the comma',
        `defineMessage({id: 'a', description: 'x' /* note */, defaultMessage: 'y'})`,
        `defineMessage({id: "a",defaultMessage: 'y'})`,
      ],
      [
        'a line comment before the comma',
        `defineMessage({id: 'a', description: 'x' // note\n, defaultMessage: 'y'})`,
        `defineMessage({id: "a",defaultMessage: 'y'})`,
      ],
      [
        'commas at the start of the line',
        `defineMessage({\n  id: 'a'\n, description: 'x'\n, defaultMessage: 'y'\n})`,
        `defineMessage({\n  id: "a"\n,defaultMessage: 'y'\n})`,
      ],
      [
        'a comment after the last value',
        `defineMessage({id: 'a', description: 'x' /* one, two */})`,
        `defineMessage({id: "a",/* one, two */})`,
      ],
      [
        'spaces around the equals sign',
        `<FormattedMessage id="a" description = "x" defaultMessage="y" />`,
        `<FormattedMessage id="a" defaultMessage="y" />`,
      ],
      [
        'a line comment above a JSX attribute',
        `<FormattedMessage\n  id="a" // note\n  description="x" defaultMessage="y" />`,
        `<FormattedMessage\n  id="a" // note\n defaultMessage="y" />`,
      ],
    ])('%s', (_name, source, expected) => {
      expect(t(source)).toBe(expected)
    })
  })

  describe('removeDefaultMessage', () => {
    test('removes defaultMessage when option is true', () => {
      const input = `intl.formatMessage({id: 'test', defaultMessage: 'Hello', description: 'greeting'})`
      expect(t(input, {removeDefaultMessage: true})).toBe(
        `intl.formatMessage({id: "test",})`
      )
    })

    test('removes defaultMessage from JSX', () => {
      const input = `<FormattedMessage id="test" defaultMessage="Hello" description="greeting" />`
      expect(t(input, {removeDefaultMessage: true})).toBe(
        `<FormattedMessage id="test" />`
      )
    })
  })

  describe('ast mode', () => {
    test('replaces defaultMessage with parsed AST', () => {
      const input = `intl.formatMessage({defaultMessage: 'Hello {name}', description: 'greeting'})`
      expect(t(input, {ast: true})).toBe(
        `intl.formatMessage({id: "5M51BK", defaultMessage: [{"type":0,"value":"Hello "},{"type":1,"value":"name"}],})`
      )
    })

    test('wraps JSX defaultMessage AST in expression container', () => {
      const input = `<FormattedMessage id="test" defaultMessage="Hello World" />`
      expect(t(input, {ast: true})).toBe(
        `<FormattedMessage id="test" defaultMessage={[{"type":0,"value":"Hello World"}]} />`
      )
    })

    test('parses apostrophe-escaped tag-like literals after flattening', () => {
      const input = `defineMessages({example: {defaultMessage: "The URL is defined as '<Issuer URL>'/.well-known/openid-configuration."}})`
      const flattenedMessage =
        "The URL is defined as '<Issuer URL>'/.well-known/openid-configuration."
      const expectedId = interpolateName(
        {resourcePath: '/path/to/file.tsx'} as any,
        '[sha512:contenthash:base64:6]',
        {content: flattenedMessage}
      )

      expect(t(input, {ast: true, flatten: true})).toBe(
        `defineMessages({example: {id: "${expectedId}", defaultMessage: [{"type":0,"value":"The URL is defined as <Issuer URL>/.well-known/openid-configuration."}]}})`
      )
    })
  })

  describe('defineMessages', () => {
    test('processes multiple descriptors in defineMessages', () => {
      const input = `defineMessages({
  greeting: {
    defaultMessage: 'Hello',
    description: 'greeting'
  },
  farewell: {
    defaultMessage: 'Goodbye',
    description: 'farewell'
  }
})`
      expect(t(input)).toBe(`defineMessages({
  greeting: {id: "K+VETU",${' '}
    defaultMessage: 'Hello',

  },
  farewell: {id: "LELdIQ",${' '}
    defaultMessage: 'Goodbye',

  }
})`)
    })
  })

  describe('defineMessage', () => {
    test('processes single descriptor in defineMessage', () => {
      const input = `defineMessage({defaultMessage: 'Hello', description: 'greeting'})`
      expect(t(input)).toBe(
        `defineMessage({id: "K+VETU", defaultMessage: 'Hello',})`
      )
    })
  })

  describe('function names', () => {
    test('handles $t', () => {
      const input = `$t({defaultMessage: 'Hello', description: 'greeting'})`
      expect(t(input)).toBe(`$t({id: "K+VETU", defaultMessage: 'Hello',})`)
    })

    test('handles $formatMessage', () => {
      const input = `$formatMessage({defaultMessage: 'Hello', description: 'greeting'})`
      expect(t(input)).toBe(
        `$formatMessage({id: "K+VETU", defaultMessage: 'Hello',})`
      )
    })

    test('additional function names', () => {
      const input = `myCustomFn({defaultMessage: 'Hello', description: 'greeting'})`
      expect(t(input, {additionalFunctionNames: ['myCustomFn']})).toBe(
        `myCustomFn({id: "K+VETU", defaultMessage: 'Hello',})`
      )
    })
  })

  describe('component names', () => {
    test('additional component names', () => {
      const input = `<CustomMessage defaultMessage="Hello" description="greeting" />`
      expect(t(input, {additionalComponentNames: ['CustomMessage']})).toBe(
        `<CustomMessage id="K+VETU" defaultMessage="Hello" />`
      )
    })

    test('does not process unknown components', () => {
      const input = `<UnknownComponent defaultMessage="Hello" description="greeting" />`
      expect(t(input)).toBe(input)
    })
  })

  describe('static evaluation', () => {
    test('handles template literals without substitutions', () => {
      const input =
        'intl.formatMessage({defaultMessage: `Hello World`, description: `greeting`})'
      expect(t(input)).toBe(
        'intl.formatMessage({id: "zsxcPt", defaultMessage: `Hello World`,})'
      )
    })

    test('skips template literals with substitutions', () => {
      const input = 'intl.formatMessage({defaultMessage: `Hello ${name}`})'
      expect(t(input)).toBe(input)
    })

    test('handles string concatenation', () => {
      const input = `intl.formatMessage({defaultMessage: 'Hello' + ' World', description: 'greeting'})`
      expect(t(input)).toBe(
        `intl.formatMessage({id: "zsxcPt", defaultMessage: 'Hello' + ' World',})`
      )
    })

    test('skips non-static expressions', () => {
      const input = `intl.formatMessage({defaultMessage: getMessage()})`
      expect(t(input)).toBe(input)
    })
  })

  describe('flatten', () => {
    test('normalizes ICU format and generates ID from flattened message', () => {
      // Message is a top-level plural: ICU format is normalized (spaces removed around commas/braces)
      // This ensures the ID matches formatjs extract with --flatten (Rust CLI: 14X+wqft)
      const input = `<FormattedMessage defaultMessage="{numberOfConsultations, plural, one {# consultation} other {# consultations}}" />`
      expect(
        t(input, {
          idInterpolationPattern: '[sha512:contenthash:base64:8]',
          flatten: true,
        })
      ).toBe(
        `<FormattedMessage id="14X+wqft" defaultMessage="{numberOfConsultations, plural, one {# consultation} other {# consultations}}" />`
      )
    })

    test('hoists select/plural patterns to full sentences', () => {
      const input = `<FormattedMessage defaultMessage="Are you sure you want to delete {count,plural,one {this report template} other {these # report templates}}?" />`
      const flattenedMsg =
        '{count,plural,one{Are you sure you want to delete this report template?} other{Are you sure you want to delete these # report templates?}}'
      const expectedId = interpolateName(
        {resourcePath: '/path/to/file.tsx'} as any,
        '[sha512:contenthash:base64:6]',
        {content: flattenedMsg}
      )
      expect(t(input, {flatten: true})).toBe(
        `<FormattedMessage id="${expectedId}" defaultMessage="Are you sure you want to delete {count,plural,one {this report template} other {these # report templates}}?" />`
      )
    })

    test('generates different ID with flatten vs without', () => {
      const input = `<FormattedMessage defaultMessage="{foo, plural, one {item} other {items}}" />`
      const withFlatten = t(input, {flatten: true})
      const withoutFlatten = t(input, {flatten: false})
      const idWithFlatten = withFlatten.match(/id="([^"]+)"/)?.[1]
      const idWithoutFlatten = withoutFlatten.match(/id="([^"]+)"/)?.[1]
      expect(idWithFlatten).toBeDefined()
      expect(idWithoutFlatten).toBeDefined()
      expect(idWithFlatten).not.toBe(idWithoutFlatten)
    })

    test('defaults flatten to false to match formatjs extract and babel-plugin-formatjs (GH #8357)', () => {
      const input = `<FormattedMessage description="profile.postsCount" defaultMessage="{val, number, ::compact-short group-on-aligned} {val, plural, one {post} other {posts}}" />`
      expect(t(input)).toBe(
        `<FormattedMessage id="PAeBnW" defaultMessage="{val, number, ::compact-short group-on-aligned} {val, plural, one {post} other {posts}}" />`
      )
      expect(t(input, {flatten: true})).toBe(
        `<FormattedMessage id="XkLTlZ" defaultMessage="{val, number, ::compact-short group-on-aligned} {val, plural, one {post} other {posts}}" />`
      )
    })

    test('flatten is a no-op for plain messages without selectors', () => {
      // Plain messages are not affected by hoisting
      const input = `<FormattedMessage defaultMessage="Hello {name}" />`
      const withFlatten = t(input, {flatten: true})
      const withoutFlatten = t(input, {flatten: false})
      expect(withFlatten).toBe(withoutFlatten)
    })
  })

  describe('whitespace', () => {
    test('normalizes whitespace in defaultMessage by default', () => {
      const input = `intl.formatMessage({id: 'test', defaultMessage: '  Hello   World  '})`
      expect(t(input)).toBe(
        `intl.formatMessage({id: "test", defaultMessage: "Hello World"})`
      )
    })

    test('preserves whitespace when option is set', () => {
      const input = `intl.formatMessage({id: 'test', defaultMessage: '  Hello   World  '})`
      expect(t(input, {preserveWhitespace: true})).toBe(
        `intl.formatMessage({id: "test", defaultMessage: '  Hello   World  '})`
      )
    })

    test('preserves JSX defaultMessage source while generating id from normalized message', () => {
      const input = `<FormattedMessage defaultMessage="  Hello   World  " description="greeting" />`
      const expectedId = interpolateName(
        {resourcePath: '/path/to/file.tsx'} as any,
        '[sha512:contenthash:base64:6]',
        {content: 'Hello World#greeting'}
      )

      expect(t(input)).toBe(
        `<FormattedMessage id="${expectedId}" defaultMessage="  Hello   World  " />`
      )
    })

    test('preserves JSX expression defaultMessage source while generating id from normalized message', () => {
      const input = `<FormattedMessage defaultMessage={'  Hello\\n  world  '} description="greeting" />`
      const expectedId = interpolateName(
        {resourcePath: '/path/to/file.tsx'} as any,
        '[sha512:contenthash:base64:6]',
        {content: 'Hello world#greeting'}
      )

      expect(t(input)).toBe(
        `<FormattedMessage id="${expectedId}" defaultMessage={'  Hello\\n  world  '} />`
      )
    })

    test('decodes JSX entities for id generation without rewriting source', () => {
      const input = `<FormattedMessage defaultMessage="She said &quot;hi&quot; &amp; left" description="Owner&apos;s note" />`
      const expectedId = interpolateName(
        {resourcePath: '/path/to/file.tsx'} as any,
        '[sha512:contenthash:base64:6]',
        {content: `She said "hi" & left#Owner's note`}
      )

      expect(t(input)).toBe(
        `<FormattedMessage id="${expectedId}" defaultMessage="She said &quot;hi&quot; &amp; left" />`
      )
    })

    test('decodes JSX bull entity for id generation without rewriting source', () => {
      const input = `<FormattedMessage defaultMessage="&bull;" description="Bullet between option group label and selected value" />`
      const expectedId = interpolateName(
        {resourcePath: '/path/to/file.tsx'} as any,
        '[sha512:contenthash:base64:6]',
        {
          content:
            '\u2022#Bullet between option group label and selected value',
        }
      )

      expect(t(input)).toBe(
        `<FormattedMessage id="${expectedId}" defaultMessage="&bull;" />`
      )
    })

    test('decodes non-core JSX named entities for id generation without rewriting source', () => {
      const input = `<FormattedMessage defaultMessage="&copy; &hellip; &mdash;" description="symbols" />`
      const expectedId = interpolateName(
        {resourcePath: '/path/to/file.tsx'} as any,
        '[sha512:contenthash:base64:6]',
        {content: '\u00a9 \u2026 \u2014#symbols'}
      )

      expect(t(input)).toBe(
        `<FormattedMessage id="${expectedId}" defaultMessage="&copy; &hellip; &mdash;" />`
      )
    })

    test('keeps HTML entities JSX compilers do not decode', () => {
      const expectedId = interpolateName(
        {resourcePath: '/path/to/file.tsx'} as any,
        '[sha512:contenthash:base64:6]',
        {content: '&check; \u2329'}
      )

      expect(t(`<FormattedMessage defaultMessage="&check; &lang;" />`)).toBe(
        `<FormattedMessage id="${expectedId}" defaultMessage="&check; &lang;" />`
      )
    })
  })

  describe('member expressions', () => {
    test('handles intl.formatMessage', () => {
      const input = `intl.formatMessage({defaultMessage: 'Hello', description: 'greeting'})`
      expect(t(input)).toBe(
        `intl.formatMessage({id: "K+VETU", defaultMessage: 'Hello',})`
      )
    })

    test('handles this.props.intl.formatMessage', () => {
      const input = `this.props.intl.formatMessage({defaultMessage: 'Hello', description: 'greeting'})`
      expect(t(input)).toBe(
        `this.props.intl.formatMessage({id: "K+VETU", defaultMessage: 'Hello',})`
      )
    })
  })

  describe('compiled JSX', () => {
    test('handles _jsx(FormattedMessage, { ... })', () => {
      const input = `_jsx(FormattedMessage, { defaultMessage: 'Hello World', description: 'greeting' })`
      expect(t(input)).toBe(
        `_jsx(FormattedMessage, {id: "zsxcPt",  defaultMessage: 'Hello World',})`
      )
    })

    test('handles jsxDEV(FormattedMessage, { ... })', () => {
      const input = `jsxDEV(FormattedMessage, { defaultMessage: 'Hello World', description: 'greeting' })`
      expect(t(input)).toBe(
        `jsxDEV(FormattedMessage, {id: "zsxcPt",  defaultMessage: 'Hello World',})`
      )
    })

    test('handles _jsxs(FormattedMessage, { ... })', () => {
      const input = `_jsxs(FormattedMessage, { defaultMessage: 'Hello World', description: 'greeting' })`
      expect(t(input)).toBe(
        `_jsxs(FormattedMessage, {id: "zsxcPt",  defaultMessage: 'Hello World',})`
      )
    })

    test('handles React.createElement(FormattedMessage, { ... })', () => {
      const input = `React.createElement(FormattedMessage, { defaultMessage: 'Hello World', description: 'greeting' })`
      expect(t(input)).toBe(
        `React.createElement(FormattedMessage, {id: "zsxcPt",  defaultMessage: 'Hello World',})`
      )
    })

    test('preserves existing id in compiled JSX', () => {
      const input = `_jsx(FormattedMessage, { id: 'my.id', defaultMessage: 'Hello', description: 'greeting' })`
      expect(t(input)).toBe(
        `_jsx(FormattedMessage, { id: "my.id", defaultMessage: 'Hello',})`
      )
    })

    test('does not process unknown components in compiled JSX', () => {
      const input = `_jsx(UnknownComponent, { defaultMessage: 'Hello', description: 'greeting' })`
      expect(t(input)).toBe(input)
    })

    test('handles additional component names in compiled JSX', () => {
      const input = `_jsx(CustomMessage, { defaultMessage: 'Hello', description: 'greeting' })`
      expect(t(input, {additionalComponentNames: ['CustomMessage']})).toBe(
        `_jsx(CustomMessage, {id: "K+VETU",  defaultMessage: 'Hello',})`
      )
    })

    test('removeDefaultMessage works with compiled JSX', () => {
      const input = `_jsx(FormattedMessage, { id: 'test', defaultMessage: 'Hello', description: 'greeting' })`
      expect(t(input, {removeDefaultMessage: true})).toBe(
        `_jsx(FormattedMessage, { id: "test",})`
      )
    })
  })

  describe('no-op cases', () => {
    test('returns undefined for files with no descriptors', () => {
      const code = `const x = 1; console.log(x);`
      const result = transform(code, '/path/to/file.ts', {})
      expect(result).toBeUndefined()
    })

    test('$t with no arguments', () => {
      const input = `$t()`
      expect(t(input)).toBe('$t()')
    })
  })

  describe('nested AST traversal', () => {
    test('processes descriptors inside arrow functions', () => {
      const input = `const fn = () => intl.formatMessage({defaultMessage: 'Hello', description: 'greeting'})`
      expect(t(input)).toBe(
        `const fn = () => intl.formatMessage({id: "K+VETU", defaultMessage: 'Hello',})`
      )
    })

    test('processes descriptors inside nested function calls', () => {
      const input = `console.log(intl.formatMessage({defaultMessage: 'Hello', description: 'greeting'}))`
      expect(t(input)).toBe(
        `console.log(intl.formatMessage({id: "K+VETU", defaultMessage: 'Hello',}))`
      )
    })

    test('processes descriptors inside class methods', () => {
      const input = `class Foo {
  render() {
    return intl.formatMessage({defaultMessage: 'Hello', description: 'greeting'})
  }
}`
      expect(t(input)).toBe(`class Foo {
  render() {
    return intl.formatMessage({id: "K+VETU", defaultMessage: 'Hello',})
  }
}`)
    })

    test('processes descriptors inside conditional expressions', () => {
      const input = `const msg = condition ? intl.formatMessage({defaultMessage: 'Yes', description: 'd1'}) : intl.formatMessage({defaultMessage: 'No', description: 'd2'})`
      expect(t(input)).toBe(
        `const msg = condition ? intl.formatMessage({id: "4dbqwv", defaultMessage: 'Yes',}) : intl.formatMessage({id: "g0IRkc", defaultMessage: 'No',})`
      )
    })

    test('processes deeply nested JSX', () => {
      const input = `<div><span><FormattedMessage defaultMessage="Hello" description="greeting" /></span></div>`
      expect(t(input)).toBe(
        `<div><span><FormattedMessage id="K+VETU" defaultMessage="Hello" /></span></div>`
      )
    })

    test('processes mixed call types in one file', () => {
      const input = `
const msg1 = intl.formatMessage({defaultMessage: 'Hello', description: 'd1'})
const msg2 = defineMessage({defaultMessage: 'World', description: 'd2'})
const msgs = defineMessages({
  a: {defaultMessage: 'A', description: 'd3'},
  b: {defaultMessage: 'B', description: 'd4'}
})
const el = <FormattedMessage defaultMessage="JSX" description="d5" />
const compiled = _jsx(FormattedMessage, {defaultMessage: 'Compiled', description: 'd6'})`
      expect(t(input)).toBe(`
const msg1 = intl.formatMessage({id: "nVcyBV", defaultMessage: 'Hello',})
const msg2 = defineMessage({id: "XeyjKd", defaultMessage: 'World',})
const msgs = defineMessages({
  a: {id: "b5o52y", defaultMessage: 'A',},
  b: {id: "ExuBU3", defaultMessage: 'B',}
})
const el = <FormattedMessage id="fLUJfK" defaultMessage="JSX" />
const compiled = _jsx(FormattedMessage, {id: "iWft3o", defaultMessage: 'Compiled',})`)
    })

    test('processes descriptors inside if/else blocks', () => {
      const input = `function foo() {
  if (condition) {
    return intl.formatMessage({defaultMessage: 'Yes', description: 'd1'})
  } else {
    return intl.formatMessage({defaultMessage: 'No', description: 'd2'})
  }
}`
      expect(t(input)).toBe(`function foo() {
  if (condition) {
    return intl.formatMessage({id: "4dbqwv", defaultMessage: 'Yes',})
  } else {
    return intl.formatMessage({id: "g0IRkc", defaultMessage: 'No',})
  }
}`)
    })

    test('processes descriptors inside array/object literals', () => {
      const input = `const arr = [
  intl.formatMessage({defaultMessage: 'First', description: 'd1'}),
  intl.formatMessage({defaultMessage: 'Second', description: 'd2'}),
]`
      expect(t(input)).toBe(`const arr = [
  intl.formatMessage({id: "4uLuio", defaultMessage: 'First',}),
  intl.formatMessage({id: "f2LszX", defaultMessage: 'Second',}),
]`)
    })
  })

  describe('overrideIdFn', () => {
    test('receives all arguments', () => {
      let receivedArgs: any
      const input = `intl.formatMessage({id: 'existing', defaultMessage: 'Hello', description: 'greeting'})`
      t(input, {
        overrideIdFn: (id, defaultMessage, description, filePath) => {
          receivedArgs = {id, defaultMessage, description, filePath}
          return 'custom-id'
        },
      })
      expect(receivedArgs).toEqual({
        id: 'existing',
        defaultMessage: 'Hello',
        description: 'greeting',
        filePath: '/path/to/file.tsx',
      })
    })

    test('updates existing id with overrideIdFn result', () => {
      const input = `intl.formatMessage({id: 'old', defaultMessage: 'Hello'})`
      expect(t(input, {overrideIdFn: () => 'new-id'})).toBe(
        `intl.formatMessage({id: "new-id", defaultMessage: 'Hello'})`
      )
    })
  })
})

describe('overrideIdFn contract', () => {
  test('passes undefined for missing values and the full module id', () => {
    const calls: unknown[][] = []
    transform(
      `$t({defaultMessage: 'Hello   world'}); $t({id: 'a', description: 'd'})`,
      '/src/a.tsx?query',
      {
        overrideIdFn: (...args) => {
          calls.push(args)
          return 'x'
        },
      }
    )
    expect(calls).toEqual([
      [undefined, 'Hello world', undefined, '/src/a.tsx?query'],
      ['a', undefined, 'd', '/src/a.tsx?query'],
    ])
  })

  test('keeps the source id when the result is empty', () => {
    expect(
      t(`$t({id: 'a', defaultMessage: 'Hi'})`, {overrideIdFn: () => ''})
    ).toBe(`$t({id: 'a', defaultMessage: 'Hi'})`)
  })

  test.each([new TypeError('no id'), 'no id', null])(
    'rethrows %s unchanged',
    thrown => {
      let caught: unknown = 'nothing'
      try {
        t(`$t({defaultMessage: 'Hi'})`, {
          overrideIdFn: () => {
            throw thrown
          },
        })
      } catch (error) {
        caught = error
      }
      expect(caught).toBe(thrown)
    }
  )
})

describe('id interpolation patterns', () => {
  test.each([
    '[sha512:contenthash:base64:6]',
    'app.[md5:hash:hex:8]',
    '[sha1:contenthash:base64url:10]',
    '[contenthash:5]',
    '[path][name]-[sha256:hash:base64:4]',
    'static',
  ])('%s matches interpolateName', pattern => {
    const id = '/src/dir/file.tsx'
    const expected = interpolateName({resourcePath: id} as any, pattern, {
      content: 'Hi é😀#desc',
    })
    expect(
      t(
        `$t({defaultMessage: 'Hi é😀', description: 'desc'})`,
        {idInterpolationPattern: pattern},
        id
      )
    ).toBe(`$t({id: ${JSON.stringify(expected)}, defaultMessage: 'Hi é😀',})`)
  })

  test('an empty pattern disables id generation', () => {
    expect(t(`$t({defaultMessage: 'Hi'})`, {idInterpolationPattern: ''})).toBe(
      `$t({defaultMessage: 'Hi'})`
    )
  })
})

describe('invalid input', () => {
  test('ast mode throws the message parser error', () => {
    expect(() =>
      t(`$t({id: 'a', defaultMessage: 'Hi {name'})`, {ast: true})
    ).toThrow(
      expect.objectContaining({
        name: 'SyntaxError',
        message: 'EXPECT_ARGUMENT_CLOSING_BRACE',
        originalMessage: 'Hi {name',
        location: {
          start: {offset: 3, line: 1, column: 4},
          end: {offset: 8, line: 1, column: 9},
        },
      })
    )
  })

  test('flatten keeps a message that is not valid ICU', () => {
    expect(
      t(`$t({id: 'a', defaultMessage: 'Hi {name'})`, {flatten: true})
    ).toBe(`$t({id: "a", defaultMessage: 'Hi {name'})`)
  })

  test('a syntax error only matters when a value needs evaluation', () => {
    expect(t(`$t({id: 'a'}); const a`)).toBe(`$t({id: "a"}); const a`)
    expect(() =>
      transform(`$t({id: value}); const a`, '/a.ts?query', {})
    ).toThrow('Unable to parse /a.ts for static evaluation')
  })
})

describe('source maps', () => {
  function expectMapped(code: string, options: Options, tokens: string[]) {
    const result = transform(code, '/a.tsx', options)!
    const map = new SourceMap(JSON.parse(result.map!.toString()))
    const position = (text: string, offset: number) => {
      const lines = text.slice(0, offset).split('\n')
      return [lines.length - 1, lines.at(-1)!.length] as const
    }
    for (const token of tokens) {
      const [line, column] = position(result.code, result.code.indexOf(token))
      const [originalLine, originalColumn] = position(code, code.indexOf(token))
      expect(map.findEntry(line, column), token).toMatchObject({
        generatedLine: line,
        generatedColumn: column,
        originalLine,
        originalColumn,
      })
    }
  }

  test('maps code around inserted, replaced and removed values', () => {
    expectMapped(
      `const before = 1
const a = $t({
  description: 'gone',
  defaultMessage: 'Hello   {name}',
}, sameLine)
const b = <FormattedMessage
  description="gone"
  defaultMessage="Hi"
  values={after}
/>
last()`,
      {ast: true},
      ['before', '$t', 'defaultMessage', 'sameLine', 'values', 'after', 'last']
    )
  })

  test('uses UTF-16 columns and supports CRLF', () => {
    expectMapped(
      `const s = 'é😀'; $t({description: '😀',\r\n  defaultMessage: 'a  b'}); after()\r\nlast()`,
      {},
      ['$t', 'defaultMessage', 'after', 'last']
    )
  })

  test('counts every ECMAScript line break', () => {
    const lines = (code: string) =>
      transform(code, '/a.ts', {})!.map!.mappings.split(';').length
    expect(lines(`a\r\nb\rc\nd\u2028e\u2029$t({id: 'a'})`)).toBe(6)
    expect(lines(`$t({id: 'a\u2028b'})`)).toBe(2)
    // A carriage return before a line feed is part of the line break.
    expect(transform(`$t({id: 'a'})\r\n`, '/a.ts', {})!.map!.mappings).toBe(
      `${transform(`$t({id: 'a'})`, '/a.ts', {})!.map!.mappings};`
    )
  })

  test('has a stable shape', () => {
    const {map} = transform(`$t({id: 'a'})`, '/a.ts', {})!
    expect(map).toEqual({
      version: 3,
      sources: [''],
      names: [],
      mappings: 'AAAA,CAAC,CAAC,CAAC,CAAC,EAAE,CAAC,CAAC,GAAG,CAAC',
    })
    expect(Object.keys(map!)).toEqual([
      'version',
      'sources',
      'names',
      'mappings',
    ])
    const [, base64] = map!.toUrl().split('base64,')
    expect(Buffer.from(base64, 'base64').toString()).toBe(map!.toString())
  })
})

describe('@formatjs/unplugin factory', () => {
  // Helper to get the plugin object from the factory
  // The factory signature is (options, meta) per unplugin's UnpluginFactory type
  function getPlugin(factory: Function, options: Options = {}): any {
    return factory(options, {framework: 'vite'})
  }

  test('unpluginFactory returns correct plugin shape', async () => {
    const {unpluginFactory} = await import('../index.js')
    const plugin = getPlugin(unpluginFactory)
    expect(plugin.name).toBe('formatjs')
    expect(plugin.enforce).toBe('pre')
    expect(plugin.transformInclude).toBeUndefined()
    expect(typeof plugin.transform).toBe('object')
    expect(plugin.transform.filter).toBeDefined()
    expect(typeof plugin.transform.handler).toBe('function')
  })

  test('default transform filter matches JS/TS files outside node_modules', async () => {
    const {unpluginFactory} = await import('../index.js')
    const plugin = getPlugin(unpluginFactory)
    const idFilter = plugin.transform.filter.id

    expect(idFilter.include.test('/src/App.tsx')).toBe(true)
    expect(idFilter.include.test('/src/utils.ts')).toBe(true)
    expect(idFilter.include.test('/src/main.js')).toBe(true)
    expect(idFilter.include.test('/src/App.jsx')).toBe(true)
    expect(idFilter.include.test('/src/styles.css')).toBe(false)
    expect(idFilter.exclude.test('/node_modules/react/index.js')).toBe(true)
  })

  test('default transform filter ignores query/hash on the id (#6455)', async () => {
    const {unpluginFactory} = await import('../index.js')
    const plugin = getPlugin(unpluginFactory)
    const idFilter = plugin.transform.filter.id

    // React Router splits routes that export clientLoader/clientAction into
    // virtual chunk modules — IDs come in with a `?route-chunk=...` query.
    expect(idFilter.include.test('/src/route.tsx?route-chunk=main')).toBe(true)
    expect(idFilter.include.test('/src/route.ts?v=123')).toBe(true)
    expect(idFilter.include.test('/src/route.tsx#anchor')).toBe(true)
    expect(idFilter.exclude.test('/node_modules/foo/index.js?v=123')).toBe(true)
  })

  test('custom transform filter is forwarded to unplugin', async () => {
    const {unpluginFactory} = await import('../index.js')
    const filter = {
      id: /\/node_modules\/@my-org\/learning-block\/.*\.tsx?$/,
      code: /FormattedMessage|defineMessages?|formatMessage|defaultMessage/,
    }
    const plugin = getPlugin(unpluginFactory, {filter})

    expect(plugin.transform.filter).toBe(filter)
    expect(plugin.transformInclude).toBeUndefined()
  })

  test('default transform filter.code matches built-in FormatJS identifiers and rejects non-matching files', async () => {
    const {unpluginFactory} = await import('../index.js')
    const plugin = getPlugin(unpluginFactory)
    const codeInclude: RegExp = plugin.transform.filter.code.include

    expect(codeInclude).toBeInstanceOf(RegExp)
    expect(codeInclude.test('<FormattedMessage defaultMessage="Hi" />')).toBe(
      true
    )
    expect(codeInclude.test('intl.formatMessage({defaultMessage: "Hi"})')).toBe(
      true
    )
    expect(codeInclude.test('intl.$t({defaultMessage: "Hi"})')).toBe(true)
    expect(
      codeInclude.test('intl.$formatMessage({defaultMessage: "Hi"})')
    ).toBe(true)
    expect(codeInclude.test('defineMessage({defaultMessage: "Hi"})')).toBe(true)
    expect(
      codeInclude.test('defineMessages({greeting: {defaultMessage: "Hi"}})')
    ).toBe(true)

    expect(
      codeInclude.test('export const add = (a: number, b: number) => a + b')
    ).toBe(false)
    expect(
      codeInclude.test(
        'import React from "react"; export default () => <div />'
      )
    ).toBe(false)
    // `$t` must be escaped so `t` alone does not match
    expect(codeInclude.test('const t = 1')).toBe(false)
  })

  test('default transform filter.code includes escaped additionalComponentNames and additionalFunctionNames', async () => {
    const {unpluginFactory} = await import('../index.js')
    const plugin = getPlugin(unpluginFactory, {
      additionalComponentNames: ['CustomMessage', 'FormattedMessage'],
      additionalFunctionNames: ['$customFn', 'i18n.t', '$customFn'],
    })
    const codeInclude: RegExp = plugin.transform.filter.code.include

    expect(codeInclude.test('<CustomMessage defaultMessage="Hi" />')).toBe(true)
    expect(codeInclude.test('$customFn({defaultMessage: "Hi"})')).toBe(true)
    expect(codeInclude.test('i18n.t({defaultMessage: "Hi"})')).toBe(true)
    // Escaped metacharacters should not match unescaped equivalents
    expect(codeInclude.test('customFn({defaultMessage: "Hi"})')).toBe(false)
    expect(codeInclude.test('i18nxt({defaultMessage: "Hi"})')).toBe(false)
    // Duplicates are removed
    expect(codeInclude.source.match(/\$customFn/g)?.length).toBe(1)
    expect(codeInclude.source.match(/FormattedMessage/g)?.length).toBe(1)
  })

  test('partial custom filter fills in missing default id or code filter', async () => {
    const {unpluginFactory} = await import('../index.js')

    const idOnlyFilter = {
      id: /\/custom\/.*\.tsx?$/,
    }
    const idOnlyPlugin = getPlugin(unpluginFactory, {
      filter: idOnlyFilter,
      additionalFunctionNames: ['$myTranslate'],
    })
    expect(idOnlyPlugin.transform.filter.id).toBe(idOnlyFilter.id)
    expect(idOnlyPlugin.transform.filter.code.include).toBeInstanceOf(RegExp)
    expect(
      idOnlyPlugin.transform.filter.code.include.test('$myTranslate({})')
    ).toBe(true)

    const codeOnlyFilter = {
      code: /MyCustomMarker/,
    }
    const codeOnlyPlugin = getPlugin(unpluginFactory, {
      filter: codeOnlyFilter,
    })
    expect(codeOnlyPlugin.transform.filter.code).toBe(codeOnlyFilter.code)
    expect(
      codeOnlyPlugin.transform.filter.id.include.test('/src/App.tsx')
    ).toBe(true)
    expect(
      codeOnlyPlugin.transform.filter.id.exclude.test(
        '/node_modules/pkg/index.js'
      )
    ).toBe(true)
  })

  test('transform processes formatjs descriptors', async () => {
    const {unpluginFactory} = await import('../index.js')
    const plugin = getPlugin(unpluginFactory)
    const result = plugin.transform.handler(
      `intl.formatMessage({defaultMessage: 'Hello', description: 'greeting'})`,
      '/src/App.tsx'
    )
    expect(result).toBeDefined()
    expect(result.code).toBe(
      `intl.formatMessage({id: "K+VETU", defaultMessage: 'Hello',})`
    )
  })

  test('transform returns undefined for non-formatjs code', async () => {
    const {unpluginFactory} = await import('../index.js')
    const plugin = getPlugin(unpluginFactory)
    const result = plugin.transform.handler(
      `const x = 1; console.log(x);`,
      '/src/utils.ts'
    )
    expect(result).toBeUndefined()
  })

  test('sourceMap defaults to true and can be disabled with sourceMap: false', async () => {
    const {unpluginFactory} = await import('../index.js')
    const input = `intl.formatMessage({defaultMessage: 'Hello', description: 'greeting'})`

    const defaultPlugin = getPlugin(unpluginFactory)
    const withMap = defaultPlugin.transform.handler(input, '/src/App.tsx')
    expect(withMap).toBeDefined()
    expect(withMap.map).toBeDefined()
    expect(withMap.map.mappings).toBeTruthy()

    const noMapPlugin = getPlugin(unpluginFactory, {sourceMap: false})
    const withoutMap = noMapPlugin.transform.handler(input, '/src/App.tsx')
    expect(withoutMap).toBeDefined()
    expect(withoutMap.code).toBe(withMap.code)
    expect(withoutMap.map).toBeUndefined()
  })
})
