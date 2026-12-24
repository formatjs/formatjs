import {NumberFormat} from '@formatjs/intl-numberformat'
import {runfiles} from '@bazel/runfiles'
import {readFileSync} from 'node:fs'
import {expect, it} from 'vitest'
import {
  parseNumberSkeleton,
  parseNumberSkeletonFromString,
} from '#packages/icu-skeleton-parser/index.js'

const resolve = (path: string) =>
  runfiles.resolve(`${process.env.TEST_WORKSPACE || '_main'}/${path}`)

it('formats currency unit widths like ICU', () => {
  const rows = readFileSync(
    resolve('conformance-tests/icu4j/number-skeleton-currency-width.tsv'),
    'utf8'
  )
    .trimEnd()
    .split('\n')
    .slice(1)
    .map(row => row.split('\t'))
  expect(rows).toHaveLength(840)
  for (const locale of new Set(rows.map(([locale]) => locale)))
    NumberFormat.__addLocaleData(
      JSON.parse(
        readFileSync(
          resolve(`crates/intl_numberformat/locale-data/${locale}.json`),
          'utf8'
        )
      )
    )
  const mismatches: string[] = []
  for (const [locale, skeleton, value, expected] of rows) {
    const options = parseNumberSkeleton(parseNumberSkeletonFromString(skeleton))
    const actual = new NumberFormat(locale, options).format(Number(value))
    if (actual !== expected)
      mismatches.push(
        `${locale} ${skeleton} ${value}: ICU=${expected}; TS=${actual}`
      )
  }
  expect(mismatches).toEqual([])
})
