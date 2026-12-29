import {parseArgs} from 'node:util'
import {outputFileSync} from 'fs-extra/esm'
import stringify from 'json-stable-stringify'
import rawTimezones from 'cldr-bcp47/bcp47/timezone.json' with {type: 'json'}

import type {Args} from './common-types.ts'

type Tz = typeof rawTimezones.keyword.u.tz & {
  _alias: never
  _description: never
}
type TzEntry = {
  _alias?: string
  _description: string
  _preferred?: string
  _deprecated?: boolean
  _region?: string
}

const tz = rawTimezones.keyword.u.tz as Tz

function getTimezoneAlias(timezone: TzEntry): string | null {
  let val: string | null

  if (timezone._preferred) {
    const preferredZone = timezone._preferred as keyof Tz
    val = getTimezoneAlias(tz[preferredZone])
  } else if (timezone._alias) {
    val = timezone._alias.split(' ')[0]
  } else {
    val = null
  }

  return val
}

// An explicit region wins. Otherwise only the IDs of length 5 (UN/LOCODE) start
// with their region: https://unicode.org/reports/tr35/#Time_Zone_Identifiers
function getTimezoneTerritory(id: string, timezone: TzEntry): string | null {
  if (timezone._region) {
    return timezone._region.toLowerCase()
  }

  return id.length === 5 ? id.slice(0, 2) : null
}

const LOCATION_TIMEZONE_RE =
  /^(?:Africa|America|Antarctica|Arctic|Asia|Atlantic|Australia|Europe|Indian|Pacific)\//

const territoryToTimezonesMap = Object.keys(tz).reduce(
  (all: Record<string, string[]>, zone: string) => {
    const timezone: TzEntry = tz[zone as keyof typeof tz]

    // A deprecated ID can name a zone in another region: "umjon" (Johnston
    // Atoll) prefers "ushnl", but Pacific/Honolulu is not a zone of "um".
    if (timezone._deprecated) {
      return all
    }

    const territory = getTimezoneTerritory(zone, timezone)
    const val = getTimezoneAlias(timezone)

    // Exclude non-location entries (gmt, unk, utc, utce*, utcw*) so e.g.
    // "gmt" does not leak Etc/GMT into Gambia ("gm").
    if (!territory || !val || !LOCATION_TIMEZONE_RE.test(val)) {
      return all
    }

    if (all[territory]) {
      all[territory].push(val)
    } else {
      all[territory] = [val]
    }

    return all
  },
  // Per the Dec 10, 2026 ECMA-402 TG2 consensus on
  // tc39/proposal-intl-supported-time-zone-options, region "001" maps to UTC.
  {'001': ['UTC']}
)

const territories = Object.keys(territoryToTimezonesMap)

for (const territory of territories) {
  territoryToTimezonesMap[territory] = territoryToTimezonesMap[
    territory
  ].reduce((all: string[], timezone: string) => {
    if (!all.includes(timezone)) {
      all.push(timezone)
    }

    return all
  }, [])
}

async function main(args: Args) {
  const {out} = args

  outputFileSync(
    out,
    `/* @generated */
// prettier-ignore
export const timezones = ${stringify(territoryToTimezonesMap, {
      space: 2,
    })} as const
export type TimezonesTerritory = keyof typeof timezones`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
