import {mkdirSync, readFileSync, writeFileSync} from 'node:fs'
import {basename, join} from 'node:path'
import {parseArgs} from 'node:util'
import {getCanonicalLocales} from '@formatjs/intl-getcanonicallocales'
import {defaultContent} from '@formatjs_generated/cldr.supported-locales/default-content.js'

interface Args {
  outDir: string
  cldrFile?: string[]
}
function main(args: Args) {
  if (!args.outDir) throw new Error('--outDir required')
  mkdirSync(args.outDir, {recursive: true})
  for (const file of args.cldrFile ?? []) {
    const raw = JSON.parse(readFileSync(file, 'utf8')) as {
      locale: string
      data: unknown
    }
    if (!raw.data)
      throw new Error('Missing DisplayNames data for ' + raw.locale)
    const locale = getCanonicalLocales(raw.locale)[0]
    const pack = {
      formatVersion: 1,
      ...raw,
      locale,
      aliases: defaultContent[locale] || [],
    }
    writeFileSync(
      join(args.outDir, basename(file)),
      JSON.stringify(pack) + '\n'
    )
  }
}
if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      outDir: {type: 'string'},
      cldrFile: {type: 'string', multiple: true},
    },
  })
  main(values as Args)
}
