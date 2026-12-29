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
    })!.code.matchAll(/\bid="([^"]+)"/g),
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
