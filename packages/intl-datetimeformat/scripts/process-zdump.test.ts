import {expect, it} from 'vitest'
import {
  applyMetaZoneOverrides,
  extractMetaZoneDstOverrides,
  processZone,
  resolveMetaZoneDst,
} from './process-zdump.js'
import {pack} from './packer.js'
import type {UnpackedData} from '../types.js'

it('ignores out-of-range zdump end markers instead of packing NaN as a base-36 transition', () => {
  const data: UnpackedData = {zones: {}, abbrvs: [], offsets: []}
  processZone(
    [
      'zic/Africa/Abidjan  Sun Dec 31 23:59:59 1911 UT = Sun Dec 31 23:43:51 1911 LMT isdst=0 gmtoff=-968',
      'zic/Africa/Abidjan  Mon Jan 1 00:00:00 1912 UT = Mon Jan 1 00:00:00 1912 GMT isdst=0 gmtoff=0',
      'zic/Africa/Abidjan  Thu Dec 31 23:59:59 292277026596 UT = Thu Dec 31 23:59:59 292277026596 GMT isdst=0 gmtoff=0',
    ].join('\n'),
    data
  )
  expect(data.zones['Africa/Abidjan']).toEqual([
    ['', 0, 0, 0],
    [-1830384000, 1, 1, 0],
  ])
  expect(pack(data).zones).toEqual(['Africa/Abidjan|,0,0,0|-u9rhc0,1,1,0'])
})

it('extracts CLDR metazone stdOffset/dstOffset overrides for permanent and negative DST zones', () => {
  const overrides = extractMetaZoneDstOverrides()
  expect(Object.keys(overrides).sort()).toEqual([
    'Africa/Windhoek',
    'America/Coyhaique',
    'America/Edmonton',
    'America/Inuvik',
    'America/Punta_Arenas',
    'America/Vancouver',
    'America/Winnipeg',
    'Europe/Dublin',
  ])
  expect(overrides['America/Winnipeg']).toEqual([
    {from: -Infinity, to: Infinity, stdOffset: -21600, dstOffset: -18000},
  ])
  expect(overrides['Europe/Dublin']).toEqual([
    {
      from: Date.parse('1971-10-31T02:00:00Z') / 1000,
      to: Infinity,
      stdOffset: 0,
      dstOffset: 3600,
    },
  ])
})

it('checks dstOffset before stdOffset when resolving metazone DST overrides', () => {
  const same = [
    {from: -Infinity, to: Infinity, stdOffset: 3600, dstOffset: 3600},
  ]
  expect(resolveMetaZoneDst(same, 0, 3600, 0)).toBe(1)
  expect(resolveMetaZoneDst(same, 0, 7200, 0)).toBe(0)
})

it('applies metazone overrides to permanent-DST, bounded, and negative-DST zones', () => {
  const overrides = extractMetaZoneDstOverrides()

  // Permanent DST (America/Winnipeg): post-2026-11-01 transition stays DST and omits fixed future.
  const winnipeg = applyMetaZoneOverrides(
    [
      [null, 'LMT', -23316, 0],
      [1762066800, 'CST', -21600, 0],
      [1772956800, 'CDT', -18000, 1],
      [1793516400, 'EST', -18000, 0],
    ],
    {standardOffset: -18000},
    overrides['America/Winnipeg']
  )
  expect(winnipeg.transitions).toEqual([
    [null, 'LMT', -23316, 0],
    [1762066800, 'CST', -21600, 0],
    [1772956800, 'CDT', -18000, 1],
    [1793516400, 'EST', -18000, 1],
  ])
  expect(winnipeg.future).toBeUndefined()

  // Bounded override (Africa/Windhoek): splits terminal transition at _to boundary back to standard.
  const windhoek = applyMetaZoneOverrides(
    [
      [null, 'LMT', 4104, 0],
      [764200800, 'WAT', 3600, 1],
      [1504400400, 'CAT', 7200, 0],
    ],
    {standardOffset: 7200},
    overrides['Africa/Windhoek']
  )
  expect(windhoek.transitions).toEqual([
    [null, 'LMT', 4104, 0],
    [764200800, 'WAT', 3600, 0],
    [1504400400, 'CAT', 7200, 1],
    [Date.parse('2017-10-23T22:00:00Z') / 1000, 'CAT', 7200, 0],
  ])
  expect(windhoek.future).toBeUndefined()

  // Negative DST (Europe/Dublin): flips transition flags and swaps recurring future rule.
  const dublin = applyMetaZoneOverrides(
    [
      [null, 'LMT', -1521, 0],
      [57722400, 'GMT', 0, 1],
      [69818400, 'IST', 3600, 0],
    ],
    {
      standardOffset: 3600,
      daylightOffset: 0,
      start: {kind: 'month', month: 10, week: 5, weekday: 0, seconds: 7200},
      end: {kind: 'month', month: 3, week: 5, weekday: 0, seconds: 3600},
    },
    overrides['Europe/Dublin']
  )
  expect(dublin.transitions).toEqual([
    [null, 'LMT', -1521, 0],
    [57722400, 'GMT', 0, 0],
    [69818400, 'IST', 3600, 1],
  ])
  expect(dublin.future).toEqual({
    standardOffset: 0,
    daylightOffset: 3600,
    start: {kind: 'month', month: 3, week: 5, weekday: 0, seconds: 3600},
    end: {kind: 'month', month: 10, week: 5, weekday: 0, seconds: 7200},
  })
})
