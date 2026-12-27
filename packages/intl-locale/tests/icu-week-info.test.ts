import {Locale} from '#packages/intl-locale/index.js'
import {runfiles} from '@bazel/runfiles'
import {spawnSync} from 'node:child_process'
import {readFileSync} from 'node:fs'
import {expect, it} from 'vitest'

// Each value is the first day, a tab, then the weekend days: "7\t67".
const icu = new Map(
  readFileSync(
    runfiles.resolveWorkspaceRelative(
      'conformance-tests/icu4j/locale-week-info-fixtures.tsv'
    ),
    'utf8'
  )
    .trimEnd()
    .split('\n')
    .map(row => {
      const tab = row.indexOf('\t')
      return [row.slice(0, tab), row.slice(tab + 1)]
    })
)

// ECMA-402 canonicalizes region codes that CLDR has replaced. ICU's week data
// lookup does not, so these use the row of the replacement region.
const replacements = new Map(
  Object.entries({
    '840': 'US',
    AN: 'CW',
    BU: 'MM',
    CS: 'RS',
    CT: 'KI',
    DD: 'DE',
    DY: 'BJ',
    FQ: 'AQ',
    FX: 'FR',
    HV: 'BF',
    JT: 'UM',
    MI: 'UM',
    NH: 'VU',
    NQ: 'AQ',
    NT: 'SA',
    PC: 'FM',
    PU: 'UM',
    PZ: 'PA',
    QU: 'EU',
    RH: 'ZW',
    SU: 'RU',
    TP: 'TL',
    UK: 'GB',
    VD: 'VN',
    WK: 'UM',
    YD: 'YE',
    YU: 'RS',
    ZR: 'CD',
  })
)

function icuIgnoresOverride(region: string) {
  return ['en-US', 'ar-EG'].every(
    locale =>
      icu.get(`${locale}-u-rg-${region.toLowerCase()}zzzz`) === icu.get(locale)
  )
}

function expected(tag: string) {
  const override = /-rg-(\w+)zzzz/.exec(tag)?.[1]
  // UTS #35 only allows regular regions in `rg`, so ICU ignores the world (001)
  // and the unknown region (ZZ). ECMA-402 uses any region that has week data,
  // and our CLDR table has both.
  if (override === '001' || override === 'zz') return icu.get('und-001')

  const region = override ?? /^und-(\w+)/.exec(tag)?.[1]
  const replacement = region && replacements.get(region.toUpperCase())
  if (replacement)
    return expected(
      override
        ? tag.replace(`-rg-${region}`, `-rg-${replacement.toLowerCase()}`)
        : tag.replace(region, replacement)
    )

  // Only a valid `fw` or `rg` comes before the calendar, but ICU drops the ISO
  // 8601 Monday if either keyword is present.
  // https://unicode.org/reports/tr35/tr35-dates.html#first-day-overrides
  if (
    /-ca-iso8601-(fw|rg)-/.test(tag) &&
    !/-fw-(?!xyz)/.test(tag) &&
    (override ? icuIgnoresOverride(override) : !tag.includes('-rg-'))
  )
    return icu.get(tag)?.replace(/^\d/, '1')

  return icu.get(tag)
}

function differences(actual: Array<{firstDay: number; weekend: number[]}>) {
  return [...icu.keys()].flatMap((tag, index) => {
    const {firstDay, weekend} = actual[index]
    const result = `${firstDay}\t${weekend.join('')}`
    return result === expected(tag)
      ? []
      : [{tag, actual: result, expected: expected(tag)}]
  })
}

it('reads the ICU week data', () => {
  const regions = [...icu.keys()].flatMap(
    tag => /^und-([A-Z]{2})$/.exec(tag)?.[1] ?? []
  )
  expect(icu.size).toBeGreaterThan(9000)
  expect(regions).toHaveLength(26 * 26)
  // The 249 assigned ISO 3166 regions, and AC, CP, CQ, DG, EA, IC, TA and XK.
  expect(regions.filter(region => !icuIgnoresOverride(region))).toHaveLength(
    257
  )
})

it('needs each exception', () => {
  for (const region of ['001', '419', 'ZZ', ...replacements.keys()])
    expect(icuIgnoresOverride(region), region).toBe(true)
  for (const keyword of ['fw-xyz', 'rg-qqzzzz'])
    expect(icu.get(`en-US-u-ca-iso8601-${keyword}`)).toBe('7\t67')
})

it('matches ICU 79 in TypeScript', () => {
  expect(
    differences([...icu.keys()].map(tag => new Locale(tag).getWeekInfo()))
  ).toEqual([])
})

it('matches ICU 79 in Rust', () => {
  const result = spawnSync(
    runfiles.resolveWorkspaceRelative('crates/intl_locale/conformance'),
    [],
    {
      input: [...icu.keys()].map(tag => JSON.stringify({tag}) + '\n').join(''),
      encoding: 'utf8',
      maxBuffer: 32 * 1024 * 1024,
    }
  )
  expect(result.status, result.stderr).toBe(0)
  const actual = result.stdout
    .trimEnd()
    .split('\n')
    .map(line => JSON.parse(line).weekInfo)
  expect(actual).toHaveLength(icu.size)
  expect(differences(actual)).toEqual([])
})
