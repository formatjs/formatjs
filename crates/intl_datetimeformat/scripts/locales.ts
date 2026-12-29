import {writeFileSync} from 'node:fs'
import {parseArgs} from 'node:util'
import {defaultContent} from '@formatjs_generated/cldr.supported-locales/default-content.js'

interface Args {
  out: string
}
function main(args: Args) {
  if (!args.out) throw new Error('--out required')
  writeFileSync(args.out, JSON.stringify(defaultContent) + '\n')
}
if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
