import {outputFileSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'

interface Args {
  out?: string
  locales: string[]
}

function main(args: Args) {
  const {out, locales} = args

  if (!out) {
    throw new Error('--out is required')
  }

  if (locales.length === 0) {
    throw new Error('must have at least one locale')
  }

  const content = `export const supportedLocales: string[] = ${JSON.stringify(locales, null, 2)}\n`

  outputFileSync(out, content)
}

if (import.meta.filename === process.argv[1]) {
  const {values, positionals} = parseArgs({
    options: {out: {type: 'string'}},
    allowPositionals: true,
  })
  main({...values, locales: positionals})
}
