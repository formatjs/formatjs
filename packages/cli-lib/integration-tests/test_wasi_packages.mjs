import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {fileURLToPath} from 'node:url'
import {evaluateStrings} from '../pkg/static-evaluation.js'
import {transformMessages} from '../pkg/transform.js'

const cli = fileURLToPath(
  new URL('../../cli/pkg/bin/formatjs', import.meta.url)
)
const source = "const greeting = 'Hello';\nconst message = greeting + ' world';"
const expression = "greeting + ' world'"
const start = source.indexOf(expression)
const end = start + expression.length

assert.deepEqual(evaluateStrings(source, 'messages.ts', [{start, end}]), [
  {start, end, value: 'Hello world'},
])

assert.deepEqual(
  transformMessages("$t({id: 'a'})", 'messages.ts', {sourceMap: true}),
  {
    code: '$t({id: "a"})',
    mappings: 'AAAA,CAAC,CAAC,CAAC,CAAC,EAAE,CAAC,CAAC,GAAG,CAAC',
  }
)
assert.equal(
  transformMessages(
    "$t({defaultMessage: 'Hi'})",
    'messages.ts',
    {},
    (id, defaultMessage, description) => {
      assert.equal(id, undefined)
      assert.equal(description, undefined)
      return defaultMessage.toLowerCase()
    }
  ).code,
  '$t({id: "hi", defaultMessage: \'Hi\'})'
)
const callbackError = new TypeError('no id')
assert.throws(
  () =>
    transformMessages("$t({defaultMessage: 'Hi'})", 'messages.ts', {}, () => {
      throw callbackError
    }),
  error => error === callbackError
)

const cwd = mkdtempSync(join(tmpdir(), 'formatjs-wasi-'))

function runCli(...args) {
  return execFileSync(process.execPath, [cli, ...args], {
    cwd,
    encoding: 'utf8',
  })
}

try {
  writeFileSync(
    join(cwd, 'messages.tsx'),
    `import {FormattedMessage} from 'react-intl';
export const message = <FormattedMessage id="hello" defaultMessage="Hello world" />;`
  )
  const extracted = JSON.parse(runCli('extract', 'messages.tsx', '--throws'))
  assert.deepEqual(extracted, {hello: {defaultMessage: 'Hello world'}})

  const extractedWithLocation = JSON.parse(
    runCli('extract', 'messages.tsx', '--extract-source-location', '--throws')
  )
  assert.equal(extractedWithLocation.hello.defaultMessage, 'Hello world')
  assert.equal(extractedWithLocation.hello.line, 2)
  assert.equal(extractedWithLocation.hello.col, 23)

  const extractedSimple = JSON.parse(
    runCli('extract', 'messages.tsx', '--format', 'simple', '--throws')
  )
  assert.deepEqual(extractedSimple, {hello: 'Hello world'})

  writeFileSync(join(cwd, 'messages.json'), JSON.stringify(extracted))
  assert.deepEqual(JSON.parse(runCli('compile', '*.json')), {
    hello: 'Hello world',
  })

  writeFileSync(
    join(cwd, 'fr.json'),
    JSON.stringify({hello: 'Bonjour', stale: '{broken'})
  )
  assert.deepEqual(
    JSON.parse(
      runCli(
        'compile',
        'fr.json',
        '--format',
        'simple',
        '--source-catalog',
        'messages.json'
      )
    ),
    {hello: 'Bonjour'}
  )
  runCli(
    'compile',
    'fr.json',
    '--format',
    'simple',
    '--out-folder',
    'compiled',
    '--source-catalog',
    'messages.json'
  )
  assert.deepEqual(
    JSON.parse(readFileSync(join(cwd, 'compiled/fr.json'), 'utf8')),
    {hello: 'Bonjour'}
  )

  mkdirSync(join(cwd, 'values'))
  mkdirSync(join(cwd, 'values-fr'))
  writeFileSync(
    join(cwd, 'values/strings.xml'),
    '<resources><string name="hello">Hello %1$s</string></resources>'
  )
  writeFileSync(
    join(cwd, 'values-fr/strings.xml'),
    '<resources><string name="hello">Bonjour %1$s</string></resources>'
  )
  runCli(
    'verify',
    'values*/strings.xml',
    '--message-syntax',
    'android',
    '--source-locale',
    'en',
    '--structural-equality'
  )

  mkdirSync(join(cwd, 'lang'))
  writeFileSync(
    join(cwd, 'lang/en.json'),
    JSON.stringify({hello: 'Hello {name}'})
  )
  writeFileSync(
    join(cwd, 'lang/fr.json'),
    JSON.stringify({hello: 'Bonjour {name}'})
  )
  writeFileSync(join(cwd, 'lang/es.json'), JSON.stringify({}))
  runCli(
    'verify',
    'lang/*.json',
    '--source-locale',
    'en',
    '--ignore',
    'lang/es.json',
    '--missing-keys',
    '--extra-keys',
    '--structural-equality'
  )

  writeFileSync(
    join(cwd, 'Localizable.xcstrings'),
    JSON.stringify({
      sourceLanguage: 'en',
      version: '1.0',
      strings: {
        hello: {
          localizations: {
            en: {stringUnit: {state: 'translated', value: 'Hello %@'}},
            fr: {stringUnit: {state: 'translated', value: 'Bonjour %1$@'}},
          },
        },
      },
    })
  )
  runCli(
    'verify',
    'Localizable.xcstrings',
    '--message-syntax',
    'apple-printf',
    '--structural-equality'
  )
} finally {
  rmSync(cwd, {force: true, recursive: true})
}
