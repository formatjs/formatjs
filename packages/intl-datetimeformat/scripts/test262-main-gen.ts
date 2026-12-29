import {outputFileSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'
import {readFileSync} from 'fs'

interface Args {
  cldrFile?: string[]
  out: string
}

function main(args: Args) {
  const {out} = args
  const cldrFiles = args.cldrFile ?? []
  cldrFiles.sort()

  // Aggregate all into ../test262-main.js
  const allData = cldrFiles.map(f => {
    const data = JSON.stringify(JSON.parse(readFileSync(f, 'utf-8')))
    return `JSON.parse(${JSON.stringify(data)})`
  })
  outputFileSync(
    out,
    `/* @generated */
// @ts-nocheck
import '#packages/intl-datetimeformat/polyfill-force.js'
import allData from '@formatjs_generated/tz/all-tz.js'
import calendars from '#packages/intl-datetimeformat/calendars/all.js'
Intl.DateTimeFormat.__addCalendarData(...calendars)
Intl.DateTimeFormat.__addLocaleData(${allData.join(',\n')})
Intl.DateTimeFormat.__addTZData(allData)`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      cldrFile: {type: 'string', multiple: true},
      out: {type: 'string'},
    },
  })
  main(values as Args)
}
