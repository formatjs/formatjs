import {transformSync} from '@babel/core'
import {Runfiles} from '@bazel/runfiles'
import {transform as tsTransform} from '@formatjs/ts-transformer'
import {transform as unpluginTransform} from '@formatjs/unplugin/transform'
import babelPlugin from 'babel-plugin-formatjs'
import {execFile as nodeExecFile} from 'node:child_process'
import {mkdtempSync, rmSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {promisify} from 'node:util'
import {afterAll, expect, test} from 'vitest'

const ID_PATTERN = '[sha512:contenthash:base64:6]'

const execFile = promisify(nodeExecFile)
const binary = new Runfiles().resolveWorkspaceRelative(
  'crates/formatjs_cli/formatjs_cli'
)
const directory = mkdtempSync(join(tmpdir(), 'jsx-entities-conformance-'))
afterAll(() => rmSync(directory, {recursive: true, force: true}))

interface Message {
  id?: string
  defaultMessage?: string
  description?: unknown
}

function byId(messages: Message[]) {
  return Object.fromEntries(
    messages.map(({id, defaultMessage, description}) => [
      id,
      {defaultMessage, ...(description ? {description} : {})},
    ])
  )
}

async function extractAll(source: string) {
  const filename = join(directory, 'messages.tsx')
  writeFileSync(filename, source)
  const {stdout} = await execFile(binary, [
    'extract',
    '--id-interpolation-pattern',
    ID_PATTERN,
    filename,
  ])

  const babel: Message[] = []
  transformSync(source, {
    filename,
    configFile: false,
    babelrc: false,
    parserOpts: {plugins: ['typescript', 'jsx']},
    plugins: [
      [
        babelPlugin,
        {
          idInterpolationPattern: ID_PATTERN,
          onMsgExtracted: (_: string, messages: Message[]) =>
            babel.push(...messages),
        },
      ],
    ],
  })

  const ts: Message[] = []
  tsTransform(source, {
    fileName: filename,
    overrideIdFn: ID_PATTERN,
    onMsgExtracted: (_, messages) => ts.push(...messages),
  })

  // The unplugin has no extraction callback, so record what it generates IDs from
  const unplugin: Message[] = []
  unpluginTransform(source, filename, {
    overrideIdFn: (_id, defaultMessage, description) => {
      unplugin.push({defaultMessage, description})
      return 'id'
    },
  })
  const unpluginIds = [
    ...unpluginTransform(source, filename, {
      idInterpolationPattern: ID_PATTERN,
    })!.code.matchAll(/\bid(?::\s*|=)"([^"]+)"/g),
  ].map(match => match[1])

  return {
    cli: JSON.parse(stdout),
    babel: byId(babel),
    ts: byId(ts),
    unplugin: byId(unplugin.map((m, i) => ({...m, id: unpluginIds[i]}))),
  }
}

test('Fish &amp; chips has the ID of the decoded message', async () => {
  const expected = {
    KTJyj1: {defaultMessage: 'Fish & chips', description: 'd'},
  }
  expect(
    await extractAll(
      `<FormattedMessage defaultMessage="Fish &amp; chips" description="d" />`
    )
  ).toEqual({
    cli: expected,
    babel: expected,
    ts: expected,
    unplugin: expected,
  })
})

test.each([
  ['&amp; &lt;b&gt;x&lt;/b&gt; &quot;q&quot;', '& <b>x</b> "q"'],
  ['It&apos;s it&#39;s it&#x27;s', "It's it's it's"],
  ['a&nbsp;b &copy; &hellip; &#8217; &#x1F600;', 'a\u00a0b © … ’ 😀'],
  // Different characters in HTML5
  ['&lang;x&rang;', '\u2329x\u232a'],
  // Not decoded twice
  ['&amp;lt; &amp;amp;', '&lt; &amp;'],
  // Not entities in JSX
  ['AT&T &unknown; &check; &#X27; &amp', 'AT&T &unknown; &check; &#X27; &amp'],
])('all extractors agree on %s', async (source, decoded) => {
  const {cli, babel, ts, unplugin} = await extractAll(
    `<FormattedMessage defaultMessage="m ${source} m" description="d ${source}" />`
  )
  expect(Object.values(cli)).toEqual([
    {
      // Whitespace is only normalized in `defaultMessage`
      defaultMessage: `m ${decoded.replace('\u00a0', ' ')} m`,
      description: `d ${decoded}`,
    },
  ])
  expect(babel).toEqual(cli)
  expect(ts).toEqual(cli)
  expect(unplugin).toEqual(cli)
})

test.each([
  [`'See you soon. ' + 'Bye. '`, 'See you soon. Bye.'],
  [`' Hello' + ' world'`, 'Hello world'],
  [
    `'It shipped. ' + ' It arrives tomorrow.'`,
    'It shipped. It arrives tomorrow.',
  ],
  [`'a\\n' + 'b' + '\\tc'`, 'a b c'],
])('all extractors normalize whitespace in %s', async (source, message) => {
  for (const code of [
    `<FormattedMessage defaultMessage={${source}} description={'d ' + ' e '} />`,
    `intl.formatMessage({defaultMessage: ${source}, description: 'd ' + ' e '})`,
  ]) {
    const {cli, babel, ts, unplugin} = await extractAll(code)
    expect(Object.values(cli)).toEqual([
      {defaultMessage: message, description: 'd  e '},
    ])
    expect(babel).toEqual(cli)
    expect(ts).toEqual(cli)
    expect(unplugin).toEqual(cli)
  }
})

test('object descriptions give the same ID in all extractors (#8674)', async () => {
  const expected = {
    f3NL2C: {
      defaultMessage: 'Save',
      description: {maxLength: 10, text: 'Button in the editor'},
    },
  }
  expect(
    await extractAll(
      `<FormattedMessage defaultMessage="Save" description={{text: 'Button in the editor', maxLength: 10}} />`
    )
  ).toEqual({
    cli: expected,
    babel: expected,
    ts: expected,
    unplugin: expected,
  })
})

test('different object descriptions produce distinct IDs in all extractors (#8674)', async () => {
  const result = await extractAll(
    `<><FormattedMessage defaultMessage="Save" description={{text: 'A'}} /><FormattedMessage defaultMessage="Save" description={{text: 'B'}} /></>`
  )
  expect(Object.keys(result.cli)).toHaveLength(2)
  expect(result.babel).toEqual(result.cli)
  expect(result.ts).toEqual(result.cli)
  expect(result.unplugin).toEqual(result.cli)
})

test('nested object descriptions give the same ID in all extractors (#8674)', async () => {
  const expected = {
    qOAgMs: {
      defaultMessage: 'Save',
      description: {
        empty: {},
        'quoted key': {nested: [1, -2.5, true, null, 'x']},
      },
    },
  }
  expect(
    await extractAll(
      `<FormattedMessage defaultMessage="Save" description={{'quoted key': {nested: [1, -2.5, true, null, 'x']}, empty: {}}} />`
    )
  ).toEqual({
    cli: expected,
    babel: expected,
    ts: expected,
    unplugin: expected,
  })
})

test('non-literal object description entries are dropped by all extractors (#8674)', async () => {
  const expected = {
    WuTgf5: {
      defaultMessage: 'Save',
      description: {
        '10': 'ten',
        arr: [null, null, 1],
        paren: 'y',
        wrapped: 'x',
      },
    },
  }
  expect(
    await extractAll(
      `<FormattedMessage defaultMessage="Save" description={{...{spread: 1}, ['computed']: 2, ident: someVar, call: makeDescription(), __proto__: {polluted: true}, 10: 'ten', arr: [someVar, , 1], wrapped: ('x' as const), paren: ('y')}} />`
    )
  ).toEqual({
    cli: expected,
    babel: expected,
    ts: expected,
    unplugin: expected,
  })
})

test('an object description with only non-literal entries hashes as {} (#8674)', async () => {
  const expected = {
    '9FDF16': {defaultMessage: 'Save', description: {}},
  }
  expect(
    await extractAll(
      `<FormattedMessage defaultMessage="Save" description={{text: someVar}} />`
    )
  ).toEqual({
    cli: expected,
    babel: expected,
    ts: expected,
    unplugin: expected,
  })
})

test('object description keys sort by UTF-16 code unit in all extractors (#8674)', async () => {
  const expected = {
    '7IGIJa': {
      defaultMessage: 'Save',
      description: {'😀': 1, '\uE000': 2},
    },
  }
  expect(
    await extractAll(
      `<FormattedMessage defaultMessage="Save" description={{'\uE000': 2, '😀': 1}} />`
    )
  ).toEqual({
    cli: expected,
    babel: expected,
    ts: expected,
    unplugin: expected,
  })
})

test('string concatenation and templates in object descriptions agree (#8674)', async () => {
  const expected = {
    'mPl/eC': {
      defaultMessage: 'Save',
      description: {concat: 'ab', tagged: 'c', tpl: 'd'},
    },
  }
  expect(
    await extractAll(
      "<FormattedMessage defaultMessage=\"Save\" description={{concat: 'a' + 'b', tagged: dedent`c`, tpl: `d`}} />"
    )
  ).toEqual({
    cli: expected,
    babel: expected,
    ts: expected,
    unplugin: expected,
  })
})

test('numeric object description values agree in all extractors (#8674)', async () => {
  const expected = {
    eG4q7X: {
      defaultMessage: 'Save',
      description: {
        big: 1e21,
        inf: null,
        maxSafe: 9007199254740992,
        negInf: null,
        negZero: 0,
        small: 1e-7,
      },
    },
  }
  expect(
    await extractAll(
      `<FormattedMessage defaultMessage="Save" description={{big: 1e21, small: 1e-7, inf: 1e999, negInf: -(-1e999), negZero: -0, maxSafe: 9007199254740992}} />`
    )
  ).toEqual({
    cli: expected,
    babel: expected,
    ts: expected,
    unplugin: expected,
  })
})
