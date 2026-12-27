import {Locale} from '#packages/intl-locale/index.js'
import {getTimeZonePreferenceForRegion} from '#packages/intl-locale/preference-data.js'
import {runfiles} from '@bazel/runfiles'
import {readFileSync} from 'node:fs'
import {expect, it} from 'vitest'

const icu = new Map(
  readFileSync(
    runfiles.resolveWorkspaceRelative(
      'conformance-tests/icu4j/locale-time-zone-fixtures.tsv'
    ),
    'utf8'
  )
    .trimEnd()
    .split('\n')
    .map((row): [string, string[]] => {
      const [region, zones] = row.split('\t')
      return [region, zones ? zones.split(' ') : []]
    })
)
// ICU has no location zones for the world. ECMA-402 TG2 chose UTC.
icu.set('001', ['UTC'])

it('matches ICU 79 location zones for every region code', () => {
  expect(icu.size).toBe(26 * 26 + 1000)
  const differences: unknown[] = []
  for (const [region, expected] of icu) {
    const actual = getTimeZonePreferenceForRegion(region)
    if (actual.join() !== expected.join())
      differences.push({region, actual, expected})

    // A deprecated region such as "BU" is replaced before the lookup.
    const locale = new Locale(`und-${region}`)
    const zones = locale.getTimeZones()
    const canonical = icu.get(locale.region!)
    if (zones?.join() !== canonical?.join())
      differences.push({
        tag: locale.toString(),
        actual: zones,
        expected: canonical,
      })
  }
  expect(differences).toEqual([])
})
