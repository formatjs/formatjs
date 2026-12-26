import '@formatjs/intl-getcanonicallocales/polyfill-force.js'
import {PluralRules} from '@formatjs/intl-pluralrules'
import {runfiles} from '@bazel/runfiles'
import {spawnSync} from 'node:child_process'
import {readFileSync} from 'node:fs'
import {runInNewContext} from 'node:vm'
import {expect, it} from 'vitest'

const resolve = (path: string) =>
  runfiles.resolve(`${process.env.TEST_WORKSPACE || '_main'}/${path}`)

interface SelectRow {
  locale: string
  type: 'cardinal' | 'ordinal'
  optionsJson: string
  value: string
  category: string
}

interface RangeRow {
  locale: string
  optionsJson: string
  start: string
  end: string
  startCategory: string
  endCategory: string
  icuRaw: string
  icuEcmaIdentity: string
}

function loadLocale(locale: string, loaded: Map<string, string>): string {
  const existing = loaded.get(locale)
  if (existing) return existing
  const pack = readFileSync(
    resolve(`crates/intl_pluralrules/locale-data/${locale}.json`),
    'utf8'
  )
  const raw = runInNewContext(
    '(' +
      readFileSync(
        resolve(`packages/intl-pluralrules/cldr-raw/${locale}.js`),
        'utf8'
      ) +
      ')'
  )
  PluralRules.__addLocaleData(raw)
  loaded.set(locale, pack)
  return pack
}

it('matches ICU4J 79 / ICU4C 79 compact plural selection in both JS and Rust', () => {
  const lines = readFileSync(
    resolve('conformance-tests/icu4j/plural-rules-compact-fixtures.tsv'),
    'utf8'
  )
    .trim()
    .split('\n')
    .slice(1)
  expect(lines.length).toBe(77400)

  const loaded = new Map<string, string>()
  const groups = new Map<
    string,
    {locale: string; optionsJson: string; rows: SelectRow[]}
  >()

  for (const line of lines) {
    const [locale, type, optionsJson, _skeleton, value, category] =
      line.split('\t')
    loadLocale(locale, loaded)
    const key = `${locale}\t${optionsJson}`
    let group = groups.get(key)
    if (!group) {
      group = {locale, optionsJson, rows: []}
      groups.set(key, group)
    }
    group.rows.push({
      locale,
      type: type as 'cardinal' | 'ordinal',
      optionsJson,
      value,
      category,
    })
  }

  const groupList = [...groups.values()]
  const requests = groupList.map(({locale, optionsJson, rows}) => {
    const {
      notation = 'standard',
      compactDisplay = 'short',
      ...digits
    } = JSON.parse(optionsJson)
    return {
      mathematical: true,
      pack: loaded.get(locale)!,
      cases: rows.map(row => ({
        decimal: row.value,
        ordinal: row.type === 'ordinal',
        exponent: 0,
      })),
      ranges: [],
      digits,
      notation,
      compactDisplay,
    }
  })

  const rustRun = spawnSync(
    resolve('crates/intl_pluralrules/conformance'),
    [],
    {
      input: requests.map(req => JSON.stringify(req)).join('\n') + '\n',
      encoding: 'utf8',
      maxBuffer: 64 * 1024 * 1024,
    }
  )
  if (rustRun.error) throw rustRun.error
  expect(rustRun.status, rustRun.stderr).toBe(0)
  const rustResults = rustRun.stdout
    .trim()
    .split('\n')
    .map(line => JSON.parse(line))
  expect(rustResults.length).toBe(groupList.length)

  const mismatches: unknown[] = []
  let semanticOrderDiffs = 0

  for (let i = 0; i < groupList.length; i++) {
    const {locale, optionsJson, rows} = groupList[i]
    const options = JSON.parse(optionsJson)
    const jsRules = {
      cardinal: new PluralRules(locale, {...options, type: 'cardinal'}),
      ordinal: new PluralRules(locale, {...options, type: 'ordinal'}),
    }
    const rustValues: string[] = rustResults[i].values

    for (let j = 0; j < rows.length; j++) {
      const row = rows[j]
      const js = jsRules[row.type].select(row.value as any)
      const rust = rustValues[j]
      if (js !== rust) {
        mismatches.push({kind: 'js-vs-rust', ...row, js, rust})
        continue
      }
      if (js !== row.category) {
        // LDML TR35 §5.1.1 evaluates rules in canonical order (zero, one, two,
        // few, many, other). Under roundingIncrement >= 2 with maxFD = 0, fr
        // and pt can produce 0 M (i = 0, e = 6), matching both one (i = 0..1)
        // and many (e != 0..5). ICU stores rules alphabetically (many before
        // one), whereas LDML TR35 / FormatJS JS + Rust select one.
        if (
          (locale === 'fr' || locale === 'pt') &&
          row.type === 'cardinal' &&
          options.roundingIncrement === 5 &&
          options.maximumFractionDigits === 0 &&
          row.category === 'many' &&
          js === 'one'
        ) {
          semanticOrderDiffs++
          continue
        }
        mismatches.push({kind: 'vs-icu79', ...row, js, rust})
      }
    }
  }

  if (mismatches.length) {
    console.error(
      JSON.stringify({
        count: mismatches.length,
        examples: mismatches.slice(0, 30),
      })
    )
  }
  expect(mismatches).toEqual([])
  expect(semanticOrderDiffs).toBeGreaterThan(0)
}, 120_000)

it('matches ICU4J 79 / ICU4C 79 compact plural ranges in both JS and Rust', () => {
  const lines = readFileSync(
    resolve('conformance-tests/icu4j/plural-rules-compact-range-fixtures.tsv'),
    'utf8'
  )
    .trim()
    .split('\n')
    .slice(1)
  expect(lines.length).toBe(1584)

  const loaded = new Map<string, string>()
  const rangeTables = new Map<string, Record<string, string>>()
  const groups = new Map<
    string,
    {locale: string; optionsJson: string; rows: RangeRow[]}
  >()

  for (const line of lines) {
    const [
      locale,
      optionsJson,
      _skeleton,
      start,
      end,
      startCategory,
      endCategory,
      icuRaw,
      icuEcmaIdentity,
    ] = line.split('\t')
    const pack = loadLocale(locale, loaded)
    if (!rangeTables.has(locale)) {
      rangeTables.set(locale, JSON.parse(pack).ranges.cardinal)
    }
    const key = `${locale}\t${optionsJson}`
    let group = groups.get(key)
    if (!group) {
      group = {locale, optionsJson, rows: []}
      groups.set(key, group)
    }
    group.rows.push({
      locale,
      optionsJson,
      start,
      end,
      startCategory,
      endCategory,
      icuRaw,
      icuEcmaIdentity,
    })
  }

  const groupList = [...groups.values()]
  const requests = groupList.map(({locale, optionsJson, rows}) => {
    const {
      notation = 'standard',
      compactDisplay = 'short',
      ...digits
    } = JSON.parse(optionsJson)
    return {
      mathematical: true,
      pack: loaded.get(locale)!,
      cases: [],
      ranges: rows.map(row => ({
        start: row.start,
        end: row.end,
        ordinal: false,
      })),
      digits,
      notation,
      compactDisplay,
    }
  })

  const rustRun = spawnSync(
    resolve('crates/intl_pluralrules/conformance'),
    [],
    {
      input: requests.map(req => JSON.stringify(req)).join('\n') + '\n',
      encoding: 'utf8',
      maxBuffer: 32 * 1024 * 1024,
    }
  )
  if (rustRun.error) throw rustRun.error
  expect(rustRun.status, rustRun.stderr).toBe(0)
  const rustResults = rustRun.stdout
    .trim()
    .split('\n')
    .map(line => JSON.parse(line))
  expect(rustResults.length).toBe(groupList.length)

  const mismatches: unknown[] = []
  let missingPairFallbackDiffs = 0

  for (let i = 0; i < groupList.length; i++) {
    const {locale, optionsJson, rows} = groupList[i]
    const options = JSON.parse(optionsJson)
    const jsRule = new PluralRules(locale, {...options, type: 'cardinal'})
    const rustRanges: string[] = rustResults[i].ranges
    const cldrTable = rangeTables.get(locale)!

    for (let j = 0; j < rows.length; j++) {
      const row = rows[j]
      const js = jsRule.selectRange(row.start as any, row.end as any)
      const rust = rustRanges[j]
      if (js !== rust) {
        mismatches.push({kind: 'js-vs-rust', ...row, js, rust})
        continue
      }
      if (js !== row.icuEcmaIdentity) {
        // LDML TR35 §5.1.4 / ICU4X falls back to endCategory when a
        // (startCategory, endCategory) pair is absent from CLDR pluralRanges,
        // whereas ICU4J/ICU4C falls back to "other".
        const pairKey = `${row.startCategory}_${row.endCategory}`
        if (
          !(pairKey in cldrTable) &&
          row.icuEcmaIdentity === 'other' &&
          js === row.endCategory
        ) {
          missingPairFallbackDiffs++
          continue
        }
        mismatches.push({kind: 'vs-icu79', ...row, js, rust})
      }
    }
  }

  if (mismatches.length) {
    console.error(
      JSON.stringify({
        count: mismatches.length,
        examples: mismatches.slice(0, 30),
      })
    )
  }
  expect(mismatches).toEqual([])
  expect(missingPairFallbackDiffs).toBeGreaterThanOrEqual(0)
}, 120_000)
