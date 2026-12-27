import {Locale} from '#packages/intl-locale/index.js'
import {runfiles} from '@bazel/runfiles'
import {spawnSync} from 'node:child_process'
import {readFileSync} from 'node:fs'
import {expect, it} from 'vitest'

const rows = readFileSync(
  runfiles.resolveWorkspaceRelative(
    'conformance-tests/icu4j/locale-text-info-fixtures.tsv'
  ),
  'utf8'
)
  .trimEnd()
  .split('\n')
  .map(row => row.split('\t'))

// ICU has no direction for these codes. They use their base script's.
const variants = new Map([
  ['Aran', 'Arab'],
  ['Cyrs', 'Cyrl'],
  ['Geok', 'Geor'],
  ['Hntl', 'Hant'],
  ['Hrkt', 'Kana'],
  ['Latf', 'Latn'],
  ['Latg', 'Latn'],
  ['Syre', 'Syrc'],
  ['Syrj', 'Syrc'],
  ['Syrn', 'Syrc'],
])
const scripts = new Map(
  rows.filter(([kind]) => kind === 'script').map(([, code, dir]) => [code, dir])
)
// CLDR marks Braille's direction UNKNOWN, and Test262 requires undefined:
// intl402/Locale/prototype/getTextInfo/script-metadata-rtl-is-unknown.js
expect(scripts.get('Brai')).toBe('ltr')
scripts.set('Brai', 'none')
const cases = rows.map(([kind, code, direction]) => ({
  tag: kind === 'script' ? `und-${code}` : code,
  direction:
    kind === 'script' ? scripts.get(variants.get(code) ?? code) : direction,
}))

function differences(actual: Array<string | undefined>) {
  return cases.flatMap(({tag, direction}, index) =>
    (actual[index] ?? 'none') === direction
      ? []
      : [{tag, actual: actual[index], expected: direction}]
  )
}

it('reads the ICU directions', () => {
  expect(scripts.size).toBeGreaterThan(200)
  expect(rows.length - scripts.size).toBeGreaterThan(700)
  for (const variant of variants.keys())
    expect(scripts.get(variant), variant).toBe('none')
})

it('matches ICU 79 in TypeScript', () => {
  expect(
    differences(cases.map(({tag}) => new Locale(tag).getTextInfo().direction))
  ).toEqual([])
})

it('matches ICU 79 in Rust', () => {
  const result = spawnSync(
    runfiles.resolveWorkspaceRelative('crates/intl_locale/conformance'),
    [],
    {
      input: cases.map(({tag}) => JSON.stringify({tag}) + '\n').join(''),
      encoding: 'utf8',
      maxBuffer: 32 * 1024 * 1024,
    }
  )
  expect(result.status, result.stderr).toBe(0)
  const actual = result.stdout
    .trimEnd()
    .split('\n')
    .map(line => JSON.parse(line).textInfo.direction ?? undefined)
  expect(actual).toHaveLength(cases.length)
  expect(differences(actual)).toEqual([])
})
