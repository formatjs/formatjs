import {basename, join} from 'path'
import {outputJsonSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'
import {readFileSync} from 'fs'

interface Args {
  cldrFile?: string[]
  outDir: string
  calendar: string
}
function main(args: Args) {
  if (!args.calendar) throw new Error('--calendar is required')
  const cldrFiles = (args.cldrFile ?? []).sort()
  for (const cldrFile of cldrFiles) {
    const locale = basename(cldrFile, '.json')
    const raw = JSON.parse(readFileSync(cldrFile, 'utf8'))
    const calendar = args.calendar
    const data = raw.data.calendarData?.[calendar]
    const formats = raw.data.formats[calendar]
    if (!data || !formats)
      throw new Error(`Missing ${calendar} data for ${locale}`)
    outputJsonSync(join(args.outDir, locale + '.json'), {
      locale,
      calendar,
      data,
      formats,
    })
  }
}
if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      cldrFile: {type: 'string', multiple: true},
      outDir: {type: 'string'},
      calendar: {type: 'string'},
    },
  })
  main(values as Args)
}
