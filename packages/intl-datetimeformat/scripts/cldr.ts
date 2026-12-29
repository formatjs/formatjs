import {basename, join} from 'path'
import {outputJsonSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'
import {readFileSync} from 'fs'

interface Args {
  cldrFile?: string[]
  outDir: string
}
function main(args: Args) {
  const {outDir} = args
  const cldrFiles = args.cldrFile ?? []
  cldrFiles.sort()
  cldrFiles.forEach(cldrFile => {
    const locale = basename(cldrFile, '.json')
    const raw = JSON.parse(readFileSync(cldrFile, 'utf8'))
    const {calendarData: _calendars, formats, ...data} = raw.data
    outputJsonSync(join(outDir, locale + '.json'), {
      ...raw,
      data: {
        ...data,
        ...(_calendars?.iso8601
          ? {calendarData: {iso8601: _calendars.iso8601}}
          : {}),
        formats: {gregory: formats.gregory, iso8601: formats.iso8601},
      },
    })
  })
}
if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      cldrFile: {type: 'string', multiple: true},
      outDir: {type: 'string'},
    },
  })
  main(values as Args)
}
