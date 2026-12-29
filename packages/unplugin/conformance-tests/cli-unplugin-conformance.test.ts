/**
 * Conformance tests: formatjs_cli extract vs @formatjs/unplugin transform
 *
 * Verifies that the unplugin generates the same message IDs as `formatjs_cli extract`
 * both with default options (`flatten=false`) and with flattening enabled
 * (`flatten=true` vs `formatjs_cli extract --flatten`).
 *
 * This ensures that messages extracted at build time by the CLI and messages
 * transformed at bundle time by the Vite/Rollup/esbuild plugin share identical
 * IDs, preventing mismatches in production.
 */
import {execFile as nodeExecFile} from 'child_process'
import {mkdirSync, rmSync, writeFileSync} from 'fs'
import {join, resolve} from 'path'
import {promisify} from 'util'
import {afterAll, beforeAll, describe, expect, test} from 'vitest'
import {transform} from '#packages/unplugin/transform.js'
import {resolveRustBinaryPath} from '#packages/unplugin/conformance-tests/rust-binary-utils.js'

const execFile = promisify(nodeExecFile)

const RUST_BIN_PATH = resolveRustBinaryPath(import.meta.dirname)
const ARTIFACT_PATH = resolve(import.meta.dirname, 'test_artifacts')

/**
 * Extract IDs that the unplugin inserted into the transformed code.
 * Handles both JS form (id: "value") and JSX attribute form (id="value").
 */
function extractPluginIds(code: string): string[] {
  const ids: string[] = []
  for (const match of code.matchAll(/\bid(?::\s*|=)"([^"]+)"/g)) {
    ids.push(match[1])
  }
  return ids.sort()
}

describe('formatjs_cli vs @formatjs/unplugin conformance', () => {
  if (!RUST_BIN_PATH) {
    test.skip('Rust CLI not available — skipping conformance tests', () => {})
    return
  }

  beforeAll(() => {
    mkdirSync(ARTIFACT_PATH, {recursive: true})
  })

  afterAll(() => {
    rmSync(ARTIFACT_PATH, {recursive: true, force: true})
  })

  /**
   * Assert that `formatjs_cli extract` and the unplugin transform produce
   * identical IDs for the given code under both default (`flatten=false`) and
   * flattened (`flatten=true` / `--flatten`) modes.
   */
  async function assertConformance(
    code: string,
    filename: string,
    additionalFunctionNames: string[] = []
  ) {
    const tempFile = join(ARTIFACT_PATH, filename)
    writeFileSync(tempFile, code)

    for (const flatten of [false, true]) {
      const cliArgs = [
        'extract',
        ...(flatten ? ['--flatten'] : []),
        ...additionalFunctionNames.flatMap(name => [
          '--additional-function-names',
          name,
        ]),
        tempFile,
      ]
      const {stdout} = await execFile(RUST_BIN_PATH!, cliArgs)
      const cliOutput: Record<string, {defaultMessage: string}> =
        JSON.parse(stdout)
      const cliIds = Object.keys(cliOutput).sort()

      const result = transform(
        code,
        tempFile,
        flatten
          ? {additionalFunctionNames, flatten: true}
          : {additionalFunctionNames}
      )
      expect(result, 'unplugin should transform the code').toBeDefined()
      const pluginIds = extractPluginIds(result!.code)

      expect(cliIds.length).toBeGreaterThan(0)
      expect(pluginIds).toEqual(cliIds)
    }
  }

  test('escape spellings produce the same IDs in TS and Rust', async () => {
    const messages = [
      "a''''{x}",
      "'{a''''b}'",
      "{x}''{y}",
      "don't {s, select, other {change}} this",
      "{s, select, other {yes}} '{tail",
    ]
    await assertConformance(
      messages
        .map(
          message =>
            `defineMessage({defaultMessage: ${JSON.stringify(message)}});`
        )
        .join('\n'),
      'escape-tokens.ts'
    )
  })

  test('entities in JSX attributes produce the same IDs', async () => {
    await assertConformance(
      `import {FormattedMessage} from 'react-intl';
       const messages = <>
         <FormattedMessage defaultMessage="Fish &amp; chips" />
         <FormattedMessage defaultMessage="a&nbsp;b" description="1 &lt; 2" />
         <FormattedMessage defaultMessage="It&#8217;s &#x1F600; &quot;ok&quot;" />
         <FormattedMessage defaultMessage="AT&T &unknown; &amp;lt;" />
         <FormattedMessage defaultMessage={'raw &amp; text'} />
       </>;`,
      'jsx-entities.tsx'
    )
  })

  test('empty descriptions preserve generated IDs', async () => {
    await assertConformance(
      `import {FormattedMessage, defineMessage} from 'react-intl';
       const messages = <>
         <FormattedMessage defaultMessage="My message with empty description" description="" />
         <FormattedMessage defaultMessage="My message" description="some description" />
         <FormattedMessage defaultMessage="Missing description" />
       </>;
       defineMessage({defaultMessage: 'Empty object description', description: ''});`,
      'empty-description.tsx'
    )
  })

  test.each([
    'formatMessage',
    '$formatMessage',
    '$t',
    'wrappedIntl.formatMessage',
    'this.props.wrappedIntl.formatMessage',
    'getIntl().formatMessage',
    'wrappedIntl.$formatMessage',
    'wrappedIntl.$t',
    'wrappedIntl?.formatMessage',
    'wrappedIntl.formatMessage?.',
    'wrappedIntl?.formatMessage?.',
    'defineMessage',
    'messages.defineMessage',
    'customMessage',
    'helpers.customMessage',
  ])('recognizes %s with a wrapped descriptor', async callee => {
    await assertConformance(
      `${callee}(({defaultMessage: 'Hello'} as const satisfies MessageDescriptor)!)`,
      'wrapped-receiver.ts',
      ['customMessage']
    )
  })

  const descriptorWrappers = [
    (expression: string) => expression,
    (expression: string) => `(${expression})`,
    (expression: string) => `${expression} as const`,
    (expression: string) => `${expression} satisfies MessageDescriptor`,
    (expression: string) => `${expression}!`,
    (expression: string) => `<MessageDescriptor>${expression}`,
    (expression: string) =>
      `(${expression} as const satisfies MessageDescriptor)!`,
  ]
  for (const [mapIndex, wrapMap] of descriptorWrappers.entries()) {
    for (const [
      descriptorIndex,
      wrapDescriptor,
    ] of descriptorWrappers.entries()) {
      test(`namespaced defineMessages wrappers ${mapIndex}/${descriptorIndex}`, async () => {
        await assertConformance(
          `messages.defineMessages(${wrapMap(`{hello: ${wrapDescriptor(`{defaultMessage: 'Hello'}`)}}`)})`,
          'wrapped-map.ts'
        )
      })
    }
  }

  test('quoted descriptor keys', async () => {
    await assertConformance(
      `wrappedIntl.formatMessage({'defaultMessage': 'Hello', 'description': 'Greeting'})`,
      'quoted-keys.ts'
    )
  })

  test('plain formatMessage without description', async () => {
    await assertConformance(
      `intl.formatMessage({defaultMessage: 'Hello World'})`,
      'plain-no-desc.tsx'
    )
  })

  test('plain formatMessage with description', async () => {
    await assertConformance(
      `intl.formatMessage({defaultMessage: 'Hello World', description: 'greeting'})`,
      'plain-with-desc.tsx'
    )
  })

  test('plural message — flatten hoists selectors', async () => {
    await assertConformance(
      `intl.formatMessage({defaultMessage: '{count, plural, one {# item} other {# items}}'})`,
      'plural.tsx'
    )
  })

  test('plural embedded in sentence — flatten produces full phrases', async () => {
    await assertConformance(
      `<FormattedMessage defaultMessage="Are you sure you want to delete {count,plural,one {this template} other {these # templates}}?" />`,
      'plural-sentence.tsx'
    )
  })

  test('plural with number skeleton matches CLI with and without flatten (GH #8357)', async () => {
    await assertConformance(
      `<FormattedMessage description="profile.postsCount" defaultMessage="{val, number, ::compact-short group-on-aligned} {val, plural, one {post} other {posts}}" />`,
      'plural-number-skeleton.tsx'
    )
  })

  test('plural with =N exact selector — branches ordered LDML, exact last', async () => {
    await assertConformance(
      `intl.formatMessage({defaultMessage: '{count, plural, =0 {No items} one {# item} other {# items}}'})`,
      'plural-exact-selector.tsx'
    )
  })

  test('select with non-alphabetical branches — keys sorted', async () => {
    await assertConformance(
      `intl.formatMessage({defaultMessage: '{gender, select, male {He} female {She} other {They}}'})`,
      'select-unsorted.tsx'
    )
  })

  test('select with astral branch key — keys sorted like Rust', async () => {
    const message =
      '{kind, select, \u{10000} {Astral} \uE000 {Private} other {Other}}'
    await assertConformance(
      `intl.formatMessage({defaultMessage: ${JSON.stringify(message)}})`,
      'select-astral-key.tsx'
    )
  })

  test('JSX FormattedMessage with description', async () => {
    await assertConformance(
      `<FormattedMessage defaultMessage="Hello World" description="greeting" />`,
      'jsx-with-desc.tsx'
    )
  })

  test('defineMessages with multiple messages', async () => {
    await assertConformance(
      `defineMessages({
  greeting: {defaultMessage: 'Hello', description: 'greeting'},
  farewell: {defaultMessage: 'Goodbye', description: 'farewell'},
})`,
      'define-messages.tsx'
    )
  })

  test('whitespace is normalized before ID generation', async () => {
    await assertConformance(
      `intl.formatMessage({defaultMessage: '  Hello   World  '})`,
      'whitespace.tsx'
    )
  })

  test('escaped Unicode whitespace is normalized before ID generation', async () => {
    await assertConformance(
      `intl.formatMessage({defaultMessage: "🤖\\u0085\\u2002Conversations"})`,
      'escaped-unicode-whitespace.tsx'
    )
  })

  test('apostrophe-escaped tag-like literals stay parseable after flattening', async () => {
    await assertConformance(
      `defineMessages({
  example: {
    defaultMessage: "The URL is defined as '<Issuer URL>'/.well-known/openid-configuration.",
  },
})`,
      'escaped-tag-like-literal.tsx'
    )
  })

  test('adjacent literal syntax stays parseable after flattening', async () => {
    await assertConformance(
      `defineMessages({
  example: {
    defaultMessage: 'Use }} to close',
  },
})`,
      'adjacent-literal-syntax.tsx'
    )
  })

  test('TypeScript satisfies expressions are transparent for extraction', async () => {
    await assertConformance(
      `type DefaultMessage = string
intl.formatMessage({
  defaultMessage: \`Hello from satisfies\` satisfies DefaultMessage,
})`,
      'satisfies-expression.tsx'
    )
  })

  test('TypeScript as expressions are transparent for extraction', async () => {
    await assertConformance(
      `type DefaultMessage = string
<FormattedMessage defaultMessage={'Hello from as' as DefaultMessage} />`,
      'as-expression.tsx'
    )
  })
}, 30000)
