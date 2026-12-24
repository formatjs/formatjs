import '@formatjs/intl-getcanonicallocales/polyfill-force.js'
import {
  DisplayNames,
  type DisplayNamesOptions,
} from '@formatjs/intl-displaynames'
import {runfiles} from '@bazel/runfiles'
import {spawnSync} from 'node:child_process'
import {readFileSync} from 'node:fs'
import {expect, it} from 'vitest'

const resolve = (path: string) =>
  runfiles.resolve(`${process.env.TEST_WORKSPACE || '_main'}/${path}`)

interface Row {
  options: DisplayNamesOptions
  code: string
  expected: string
}

it('matches ICU4C names for every type and style', () => {
  const locales = new Map<string, Row[]>()
  const rows = readFileSync(
    resolve('conformance-tests/icu4c/displaynames-fixtures.tsv'),
    'utf8'
  )
    .trimEnd()
    .split('\n')
    .slice(1)
  expect(rows).toHaveLength(1701)
  for (const row of rows) {
    const [type, style, languageDisplay, locale, code, expected] =
      row.split('\t')
    const group = locales.get(locale) ?? []
    // Without a fallback, a missing name cannot pass as its code.
    group.push({
      options: {
        type,
        style,
        fallback: 'none',
        ...(languageDisplay && {languageDisplay}),
      } as DisplayNamesOptions,
      code,
      expected,
    })
    locales.set(locale, group)
  }

  const mismatches: string[] = []
  for (const [locale, group] of locales) {
    DisplayNames.__addLocaleData(
      JSON.parse(
        readFileSync(
          resolve(`packages/intl-displaynames/cldr-raw/${locale}.json`),
          'utf8'
        )
      )
    )
    const pack = readFileSync(
      resolve(`crates/intl_displaynames/locale-data/${locale}.json`),
      'utf8'
    )
    const result = spawnSync(
      resolve('crates/intl_displaynames/conformance'),
      [],
      {
        input:
          JSON.stringify({
            pack,
            cases: group.map(({options, code}) => ({options, codes: [code]})),
          }) + '\n',
        encoding: 'utf8',
        maxBuffer: 16 * 1024 * 1024,
      }
    )
    if (result.error) throw result.error
    expect(result.status, result.stderr).toBe(0)
    const rust = JSON.parse(result.stdout)
    group.forEach(({options, code, expected}, index) => {
      const actual = {
        TS: new DisplayNames(locale, options).of(code),
        Rust: rust[index].values[0].value,
      }
      for (const [engine, value] of Object.entries(actual))
        if (value !== expected)
          mismatches.push(
            `${locale} ${options.type} ${options.style} ${options.languageDisplay ?? ''} ${code}: ICU=${expected}; ${engine}=${value}`
          )
    })
  }
  expect(mismatches).toEqual([])
}, 120_000)
