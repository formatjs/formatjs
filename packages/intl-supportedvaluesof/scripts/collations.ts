import {parseArgs} from 'node:util'
import {outputFileSync} from 'fs-extra/esm'
import collationData from 'cldr-bcp47/bcp47/collation.json' with {type: 'json'}
const {keyword} = collationData
interface Args {
  out: string
}

function main(args: Args) {
  const {out} = args
  const collations = Object.keys(keyword.u.co).filter(k => !k.startsWith('_'))

  // Output numbering systems file
  outputFileSync(
    out,
    `/* @generated */
// prettier-ignore
export const collations = ${JSON.stringify(collations)} as const
export type Collation = typeof collations[number]
    `
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
