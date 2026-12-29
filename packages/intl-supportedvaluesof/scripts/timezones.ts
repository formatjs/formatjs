import {parseArgs} from 'node:util'
import {outputFileSync} from 'fs-extra/esm'
import primary from '@formatjs_generated/tz/primary.js'

// Location-based primary IANA time zones (associated with a region in zone.tab /
// CLDR timezone.xml) all start with a continent or ocean prefix.
// Per the Dec 10, 2026 ECMA-402 TG2 consensus on
// tc39/proposal-intl-supported-time-zone-options, Intl.supportedValuesOf("timeZone")
// returns location-based primary time zones plus "UTC" (excluding fixed-offset
// Etc/GMT* zones and legacy POSIX zones like EST5EDT/CST6CDT/MST7MDT/PST8PDT).
const LOCATION_TIMEZONE_RE =
  /^(?:Africa|America|Antarctica|Arctic|Asia|Atlantic|Australia|Europe|Indian|Pacific)\//

interface Args {
  out: string
  zone: string[]
}
function main(args: Args) {
  const timezones = new Set<string>(args.zone ?? [])
  // DateTimeFormat preserves aliases; enumeration must contain only primary
  // location-based identifiers plus UTC.
  const primaries = new Set<string>(['UTC'])
  for (const name of timezones) {
    const canonical = primary[name as keyof typeof primary] ?? name
    if (LOCATION_TIMEZONE_RE.test(canonical)) {
      primaries.add(canonical)
    }
  }
  outputFileSync(
    args.out,
    `/* @generated */
// prettier-ignore
export const timezones = ${JSON.stringify([...primaries].sort())} as const
export type Timezone = typeof timezones[number]
    `
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {out: {type: 'string'}, zone: {type: 'string', multiple: true}},
  })
  main(values as Args)
}
