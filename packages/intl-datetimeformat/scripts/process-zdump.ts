import {readFile as _readFile} from 'fs'
import {outputFileSync} from 'fs-extra/esm'
import stringify from 'json-stable-stringify'
import {parseArgs, promisify} from 'node:util'
import metaZones from 'cldr-core/supplemental/metaZones.json' with {type: 'json'}
import {pack} from './packer.ts'
import {type UnpackedData, type ZoneData} from '../types.ts'
import type {TimeZoneFutureRule} from '#packages/ecma402-abstract/types/date-time.js'

export interface MetaZoneDstOverride {
  from: number
  to: number
  stdOffset: number
  dstOffset: number
}

function parseMetaZoneOffsetSeconds(value: string): number {
  const match = /^([+-])(\d{2})(?::(\d{2})(?::(\d{2}))?)?$/.exec(value)
  if (!match) {
    throw new Error(`Invalid CLDR metazone offset: ${value}`)
  }
  const sign = match[1] === '-' ? -1 : 1
  const hours = Number(match[2])
  const minutes = match[3] ? Number(match[3]) : 0
  const seconds = match[4] ? Number(match[4]) : 0
  return sign * (hours * 3600 + minutes * 60 + seconds)
}

function parseMetaZoneTimestampSeconds(
  value: string | undefined,
  fallback: number
): number {
  if (!value) return fallback
  const ms = Date.parse(`${value.replace(' ', 'T')}Z`)
  if (!Number.isFinite(ms)) {
    throw new Error(`Invalid CLDR metazone timestamp: ${value}`)
  }
  return ms / 1000
}

export function extractMetaZoneDstOverrides(
  timezoneTree: Record<string, unknown> = metaZones.supplemental.metaZones
    .metazoneInfo.timezone
): Record<string, MetaZoneDstOverride[]> {
  const result: Record<string, MetaZoneDstOverride[]> = {}
  function walk(node: unknown, prefix: string[]): void {
    if (Array.isArray(node)) {
      const overrides: MetaZoneDstOverride[] = []
      for (const entry of node) {
        const uses = (entry as {usesMetazone?: Record<string, string>})
          ?.usesMetazone
        if (!uses?._stdOffset || !uses?._dstOffset) continue
        overrides.push({
          from: parseMetaZoneTimestampSeconds(uses._from, -Infinity),
          to: parseMetaZoneTimestampSeconds(uses._to, Infinity),
          stdOffset: parseMetaZoneOffsetSeconds(uses._stdOffset),
          dstOffset: parseMetaZoneOffsetSeconds(uses._dstOffset),
        })
      }
      if (overrides.length > 0) {
        overrides.sort((a, b) => a.from - b.from)
        result[prefix.join('/')] = overrides
      }
      return
    }
    if (node && typeof node === 'object') {
      for (const [key, value] of Object.entries(node)) {
        walk(value, [...prefix, key])
      }
    }
  }
  walk(timezoneTree, [])
  return result
}

export function resolveMetaZoneDst(
  overrides: readonly MetaZoneDstOverride[] | undefined,
  epochSeconds: number,
  totalOffsetSeconds: number,
  tzifDst: number
): number {
  if (!overrides) return tzifDst
  for (const override of overrides) {
    if (epochSeconds >= override.from && epochSeconds < override.to) {
      // Check _dstOffset first to match ICU4C/ICU4J/ICU4X.
      if (totalOffsetSeconds === override.dstOffset) return 1
      if (totalOffsetSeconds === override.stdOffset) return 0
      return tzifDst
    }
  }
  return tzifDst
}

export function applyMetaZoneOverrides(
  transitions: [number | null, string, number, number][],
  future: TimeZoneFutureRule | undefined,
  overrides: readonly MetaZoneDstOverride[] | undefined
): {
  transitions: [number | null, string, number, number][]
  future: TimeZoneFutureRule | undefined
} {
  let adjustedTransitions = transitions
  if (overrides && overrides.length > 0) {
    const boundarySet = new Set<number>()
    for (const override of overrides) {
      if (Number.isFinite(override.from)) boundarySet.add(override.from)
      if (Number.isFinite(override.to)) boundarySet.add(override.to)
    }
    const boundaries = [...boundarySet].sort((a, b) => a - b)

    adjustedTransitions = []
    for (let i = 0; i < transitions.length; i++) {
      const [timestamp, abbreviation, offset, tzifDst] = transitions[i]
      const startSec = timestamp ?? -Infinity
      const endSec =
        i + 1 < transitions.length
          ? (transitions[i + 1][0] ?? Infinity)
          : Infinity
      let currentDst = resolveMetaZoneDst(overrides, startSec, offset, tzifDst)
      adjustedTransitions.push([timestamp, abbreviation, offset, currentDst])
      for (const boundary of boundaries) {
        if (boundary <= startSec) continue
        if (boundary >= endSec) break
        const nextDst = resolveMetaZoneDst(overrides, boundary, offset, tzifDst)
        if (nextDst !== currentDst) {
          adjustedTransitions.push([boundary, abbreviation, offset, nextDst])
          currentDst = nextDst
        }
      }
    }
  }

  let adjustedFuture = future
  if (adjustedFuture) {
    if (
      adjustedFuture.daylightOffset === undefined ||
      !adjustedFuture.start ||
      !adjustedFuture.end
    ) {
      // Omit redundant fixed-offset future rules so the terminal transition
      // preserves both the UTC offset and CLDR-resolved DST designation.
      const last = adjustedTransitions[adjustedTransitions.length - 1]
      if (last && last[2] === adjustedFuture.standardOffset) {
        adjustedFuture = undefined
      }
    } else if (overrides && overrides.length > 0) {
      const stdDst = resolveMetaZoneDst(
        overrides,
        Number.MAX_SAFE_INTEGER,
        adjustedFuture.standardOffset,
        0
      )
      const dstDst = resolveMetaZoneDst(
        overrides,
        Number.MAX_SAFE_INTEGER,
        adjustedFuture.daylightOffset,
        1
      )
      if (stdDst === 1 && dstDst === 0) {
        // Flip TZif negative-DST rules (e.g. Europe/Dublin) so inDST matches
        // CLDR's _stdOffset/_dstOffset while preserving exact UTC transition instants.
        adjustedFuture = {
          standardOffset: adjustedFuture.daylightOffset,
          daylightOffset: adjustedFuture.standardOffset,
          start: adjustedFuture.end,
          end: adjustedFuture.start,
        }
      }
    }
  }

  return {transitions: adjustedTransitions, future: adjustedFuture}
}

const readFile = promisify(_readFile)
interface Args {
  files: string[]
  polyfill?: boolean
  golden?: boolean
  json?: boolean
  out: string
}

const SPACE_REGEX = /[\s\t]+/

const MONTHS = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec',
]

function pad(n: number) {
  if (n < 10) {
    return `0${n}`
  }
  return n
}

const GOLDEN_TIMEZONES = new Set([
  'Africa/Abidjan',
  'Africa/Accra',
  'Africa/Algiers',
  'Africa/Bissau',
  'Africa/Cairo',
  'Africa/Casablanca',
  'Africa/Ceuta',
  'Africa/El_Aaiun',
  'Africa/Johannesburg',
  'Africa/Khartoum',
  'Africa/Lagos',
  'Africa/Maputo',
  'Africa/Monrovia',
  'Africa/Nairobi',
  'Africa/Ndjamena',
  'Africa/Tripoli',
  'Africa/Tunis',
  'Africa/Windhoek',
  'America/Anchorage',
  'America/Araguaina',
  'America/Asuncion',
  'America/Bahia_Banderas',
  'America/Bahia',
  'America/Barbados',
  'America/Belem',
  'America/Belize',
  'America/Bogota',
  'America/Boise',
  'America/Campo_Grande',
  'America/Cancun',
  'America/Caracas',
  'America/Cayenne',
  'America/Cayman',
  'America/Chicago',
  'America/Chihuahua',
  'America/Costa_Rica',
  'America/Cuiaba',
  'America/Curacao',
  'America/Dawson_Creek',
  'America/Denver',
  'America/Detroit',
  'America/Edmonton',
  'America/Eirunepe',
  'America/El_Salvador',
  'America/Fortaleza',
  'America/Glace_Bay',
  'America/Godthab',
  'America/Guatemala',
  'America/Guayaquil',
  'America/Guyana',
  'America/Halifax',
  'America/Havana',
  'America/Hermosillo',
  'America/Jamaica',
  'America/Juneau',
  'America/La_Paz',
  'America/Lima',
  'America/Los_Angeles',
  'America/Maceio',
  'America/Managua',
  'America/Manaus',
  'America/Martinique',
  'America/Matamoros',
  'America/Mazatlan',
  'America/Merida',
  'America/Mexico_City',
  'America/Moncton',
  'America/Monterrey',
  'America/Montevideo',
  'America/Nassau',
  'America/New_York',
  'America/Ojinaga',
  'America/Panama',
  'America/Paramaribo',
  'America/Phoenix',
  'America/Port_of_Spain',
  'America/Port-au-Prince',
  'America/Porto_Velho',
  'America/Puerto_Rico',
  'America/Recife',
  'America/Regina',
  'America/Rio_Branco',
  'America/Santa_Isabel',
  'America/Santarem',
  'America/Santiago',
  'America/Santo_Domingo',
  'America/Sao_Paulo',
  'America/St_Johns',
  'America/Swift_Current',
  'America/Tegucigalpa',
  'America/Thunder_Bay',
  'America/Tijuana',
  'America/Toronto',
  'America/Vancouver',
  'America/Whitehorse',
  'America/Winnipeg',
  'America/Yellowknife',
  'Asia/Almaty',
  'Asia/Amman',
  'Asia/Anadyr',
  'Asia/Aqtau',
  'Asia/Aqtobe',
  'Asia/Ashgabat',
  'Asia/Baghdad',
  'Asia/Baku',
  'Asia/Bangkok',
  'Asia/Beirut',
  'Asia/Bishkek',
  'Asia/Brunei',
  'Asia/Chita',
  'Asia/Choibalsan',
  'Asia/Colombo',
  'Asia/Damascus',
  'Asia/Dhaka',
  'Asia/Dili',
  'Asia/Dubai',
  'Asia/Dushanbe',
  'Asia/Gaza',
  'Asia/Hebron',
  'Asia/Ho_Chi_Minh',
  'Asia/Hong_Kong',
  'Asia/Hovd',
  'Asia/Irkutsk',
  'Asia/Jakarta',
  'Asia/Jayapura',
  'Asia/Jerusalem',
  'Asia/Kabul',
  'Asia/Kamchatka',
  'Asia/Karachi',
  'Asia/Kathmandu',
  'Asia/Kolkata',
  'Asia/Krasnoyarsk',
  'Asia/Kuala_Lumpur',
  'Asia/Kuching',
  'Asia/Macau',
  'Asia/Magadan',
  'Asia/Makassar',
  'Asia/Manila',
  'Asia/Nicosia',
  'Asia/Novokuznetsk',
  'Asia/Novosibirsk',
  'Asia/Omsk',
  'Asia/Oral',
  'Asia/Pontianak',
  'Asia/Pyongyang',
  'Asia/Qatar',
  'Asia/Qyzylorda',
  'Asia/Rangoon',
  'Asia/Riyadh',
  'Asia/Sakhalin',
  'Asia/Samarkand',
  'Asia/Seoul',
  'Asia/Shanghai',
  'Asia/Singapore',
  'Asia/Taipei',
  'Asia/Tashkent',
  'Asia/Tbilisi',
  'Asia/Tehran',
  'Asia/Thimphu',
  'Asia/Tokyo',
  'Asia/Tomsk',
  'Asia/Ulaanbaatar',
  'Asia/Urumqi',
  'Asia/Vladivostok',
  'Asia/Yakutsk',
  'Asia/Yekaterinburg',
  'Asia/Yerevan',
  'Atlantic/Azores',
  'Atlantic/Bermuda',
  'Atlantic/Canary',
  'Atlantic/Cape_Verde',
  'Atlantic/Faroe',
  'Atlantic/Madeira',
  'Atlantic/Reykjavik',
  'Australia/Adelaide',
  'Australia/Brisbane',
  'Australia/Broken_Hill',
  'Australia/Darwin',
  'Australia/Hobart',
  'Australia/Melbourne',
  'Australia/Perth',
  'Australia/Sydney',
  'Europe/Amsterdam',
  'Europe/Andorra',
  'Europe/Athens',
  'Europe/Belgrade',
  'Europe/Berlin',
  'Europe/Brussels',
  'Europe/Bucharest',
  'Europe/Budapest',
  'Europe/Chisinau',
  'Europe/Copenhagen',
  'Europe/Dublin',
  'Europe/Gibraltar',
  'Europe/Helsinki',
  'Europe/Istanbul',
  'Europe/Kaliningrad',
  'Europe/Kiev',
  'Europe/Kirov',
  'Europe/Lisbon',
  'Europe/London',
  'Europe/Luxembourg',
  'Europe/Madrid',
  'Europe/Malta',
  'Europe/Minsk',
  'Europe/Monaco',
  'Europe/Moscow',
  'Europe/Oslo',
  'Europe/Paris',
  'Europe/Prague',
  'Europe/Riga',
  'Europe/Rome',
  'Europe/Samara',
  'Europe/Simferopol',
  'Europe/Sofia',
  'Europe/Stockholm',
  'Europe/Tallinn',
  'Europe/Tirane',
  'Europe/Uzhgorod',
  'Europe/Vienna',
  'Europe/Vilnius',
  'Europe/Volgograd',
  'Europe/Warsaw',
  'Europe/Zaporozhye',
  'Europe/Zurich',
  'Indian/Mahe',
  'Indian/Maldives',
  'Indian/Mauritius',
  'Indian/Reunion',
  'Pacific/Apia',
  'Pacific/Auckland',
  'Pacific/Bougainville',
  'Pacific/Chuuk',
  'Pacific/Efate',
  'Pacific/Fiji',
  'Pacific/Galapagos',
  'Pacific/Guadalcanal',
  'Pacific/Guam',
  'Pacific/Honolulu',
  'Pacific/Kwajalein',
  'Pacific/Majuro',
  'Pacific/Norfolk',
  'Pacific/Noumea',
  'Pacific/Palau',
  'Pacific/Pohnpei',
  'Pacific/Port_Moresby',
  'Pacific/Rarotonga',
  'Pacific/Tahiti',
  'Pacific/Tarawa',
  'Pacific/Tongatapu',
  'Pacific/Wake',
])

function utTimeToSeconds(utTime: string) {
  const [, month, date, hourMinSec, year] = utTime.split(SPACE_REGEX)
  const [hour, min, sec] = hourMinSec.split(':')
  return (
    new Date(
      `${year}-${pad(MONTHS.indexOf(month) + 1)}-${pad(
        +date
      )}T${hour}:${min}:${sec}Z`
    ).getTime() / 1e3
  )
}

const LINE_REGEX = /^(.*?)\s+(.*?) UTC? = (.*?) isdst=(0|1) gmtoff=(.*?)$/i

export function processZone(
  content: string,
  {zones, abbrvs, offsets}: UnpackedData,
  golden?: boolean
): void {
  const lines = content.split('\n')
  for (const line of lines) {
    if (line.endsWith('NULL')) {
      continue
    }
    const chunks = LINE_REGEX.exec(line)
    if (!chunks) {
      continue
    }

    const [, zonePath, utTime, localTime, dst, offsetStr] = chunks
    const timestamp = utTimeToSeconds(utTime)
    if (!Number.isFinite(timestamp)) continue
    const zone = zonePath.split('zic/')[1]
    if (golden && !GOLDEN_TIMEZONES.has(zone)) {
      continue
    }
    const abbrv = localTime.split(SPACE_REGEX).pop()!
    let abbrvIndex = abbrvs.indexOf(abbrv)
    if (abbrvIndex < 0) {
      abbrvIndex = abbrvs.length
      abbrvs.push(abbrv)
    }
    const offset = +offsetStr
    let offsetIndex = offsets.indexOf(offset)
    if (offsetIndex < 0) {
      offsetIndex = offsets.length
      offsets.push(offset)
    }
    if (!zones[zone]) {
      zones[zone] = [['', abbrvIndex, offsetIndex, +dst]]
    } else {
      zones[zone].push([timestamp, abbrvIndex, offsetIndex, +dst])
    }
  }
}

const SPECIAL_CASES = [
  'Etc/GMT-14',
  'Etc/GMT-13',
  'Etc/GMT-12',
  'Etc/GMT-11',
  'Etc/GMT-10',
  'Etc/GMT-9',
  'Etc/GMT-8',
  'Etc/GMT-7',
  'Etc/GMT-6',
  'Etc/GMT-5',
  'Etc/GMT-4',
  'Etc/GMT-3',
  'Etc/GMT-2',
  'Etc/GMT-1',
  'Etc/GMT+1',
  'Etc/GMT+2',
  'Etc/GMT+3',
  'Etc/GMT+4',
  'Etc/GMT+5',
  'Etc/GMT+6',
  'Etc/GMT+7',
  'Etc/GMT+8',
  'Etc/GMT+9',
  'Etc/GMT+10',
  'Etc/GMT+11',
  'Etc/GMT+12',
].map(tz => {
  const offsetInHours = tz.split(/([-+]\d{1,2})/)[1]
  const offsetInHoursNum = +offsetInHours
  const abbrv =
    offsetInHoursNum > 0
      ? `GMT-${offsetInHoursNum}`
      : `GMT+${-offsetInHoursNum}`

  return `zic/${tz}  Mon Jan 1 00:00:00 0000 UTC = doesnotmatter ${abbrv} isdst=0 gmtoff=${
    -offsetInHoursNum * 3600
  }`
})

async function main(args: Args) {
  const {files: inputs, polyfill, out, golden} = args
  inputs.sort() // sort so result is stable

  const zones: Record<string, ZoneData[]> = {}
  const abbrvs: string[] = []
  const offsets: number[] = []
  const data: UnpackedData = {
    zones,
    abbrvs,
    offsets,
  }

  const metaZoneOverrides = extractMetaZoneDstOverrides()
  const contents = await Promise.all(
    inputs.map((input: string) => readFile(input, 'utf8'))
  )

  for (const content of contents) {
    const zone = JSON.parse(content) as {
      name: string
      transitions: [number | null, string, number, number][]
      future?: TimeZoneFutureRule
    }
    if (golden && !GOLDEN_TIMEZONES.has(zone.name)) continue
    const adjusted = applyMetaZoneOverrides(
      zone.transitions,
      zone.future,
      metaZoneOverrides[zone.name]
    )
    zones[zone.name] = adjusted.transitions.map(
      ([timestamp, abbreviation, offset, dst]) => {
        let abbreviationIndex = abbrvs.indexOf(abbreviation)
        if (abbreviationIndex < 0)
          abbreviationIndex = abbrvs.push(abbreviation) - 1
        let offsetIndex = offsets.indexOf(offset)
        if (offsetIndex < 0) offsetIndex = offsets.push(offset) - 1
        return [timestamp ?? '', abbreviationIndex, offsetIndex, dst]
      }
    )
    if (adjusted.future) (data.future ??= {})[zone.name] = adjusted.future
  }
  processZone(SPECIAL_CASES.join('\n'), data, golden)

  if (args.json) {
    outputFileSync(out, stringify(pack(data)) + '\n')
  } else if (polyfill) {
    outputFileSync(
      out,
      `// @generated
// prettier-ignore
if ('DateTimeFormat' in Intl && Intl.DateTimeFormat.__addTZData) {
  Intl.DateTimeFormat.__addTZData(${stringify(pack(data), {space: 2})}) 
}`
    )
  } else {
    outputFileSync(
      out,
      `// @generated
// prettier-ignore
type TransitionRule =
  | {kind: 'month'; month: number; week: number; weekday: number; seconds: number}
  | {kind: 'day' | 'julian'; day: number; seconds: number}
const data: {
  abbrvs: string;
  offsets: string;
  zones: string[];
  future?: Record<string, {
    standardOffset: number;
    daylightOffset?: number;
    start?: TransitionRule;
    end?: TransitionRule;
  }>;
} = ${stringify(pack(data), {
        space: 2,
      })}
export default data`
    )
  }
}

if (import.meta.filename === process.argv[1]) {
  const {values, positionals} = parseArgs({
    options: {
      polyfill: {type: 'boolean'},
      golden: {type: 'boolean'},
      json: {type: 'boolean'},
      out: {type: 'string'},
    },
    allowPositionals: true,
  })
  main({...values, files: positionals} as Args)
}
