import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {test} from 'node:test'
import {parseArgs} from 'node:util'
import {createContext, Script} from 'node:vm'
import React from 'react'
import ReactDOMServer from 'react-dom/server'

const {values} = parseArgs({
  options: {
    polyfill: {type: 'string', multiple: true, default: []},
    'intl-messageformat': {type: 'string'},
    'react-intl': {type: 'string'},
  },
})

/**
 * Runs a bundle the way `<script src>` does: as a classic script, with no
 * module system, in a global scope that only has what `globals` puts there.
 */
function loadScript(file: string, globals: Record<string, unknown> = {}) {
  const page = createContext(globals)
  const script = new Script(readFileSync(file, 'utf8'), {filename: file})
  script.runInContext(page)
  // A bundle that leaks its top-level `const`s still loads once. Loading it
  // again collides with them, as a second polyfill on the same page would.
  script.runInContext(page)
  return page
}

for (const file of values.polyfill) {
  test(`${file} loads as a plain script and adds no globals`, () => {
    assert.deepEqual(Object.keys(loadScript(file)), [])
  })
}

test('intl-messageformat formats through the IntlMessageFormat global', () => {
  const page = loadScript(values['intl-messageformat']!)
  assert.deepEqual(Object.keys(page), ['IntlMessageFormat'])

  const {IntlMessageFormat} = page.IntlMessageFormat
  assert.equal(page.IntlMessageFormat.default, IntlMessageFormat)
  assert.equal(
    new IntlMessageFormat(
      '{count, plural, one {# photo} other {# photos}} by {name}',
      'en'
    ).format({count: 2, name: 'Ada'}),
    '2 photos by Ada'
  )
})

test('react-intl renders through the ReactIntl global, reading React from the page', () => {
  const errors: unknown[] = []
  const page = loadScript(values['react-intl']!, {
    React,
    console: {error: (error: unknown) => errors.push(error), warn() {}},
  })
  assert.deepEqual(Object.keys(page).sort(), ['React', 'ReactIntl', 'console'])

  const {IntlProvider, FormattedMessage} = page.ReactIntl
  const render = (id: string) =>
    ReactDOMServer.renderToString(
      React.createElement(
        IntlProvider,
        {locale: 'en', messages: {greeting: 'Hello {name}'}},
        React.createElement(FormattedMessage, {id, values: {name: 'Ada'}})
      )
    )
  assert.equal(render('greeting'), 'Hello Ada')
  assert.deepEqual(errors, [])

  // The default error handler reads process.env.NODE_ENV in the ESM build.
  // There is no `process` here, so it has to be compiled away.
  assert.equal(render('missing'), 'missing')
  assert.match(String(errors[0]), /Missing message: "missing"/)
})
