import {parseArgs} from 'node:util'
import {outputFileSync} from 'fs-extra/esm'
import {SIMPLE_UNITS} from '../../ecma402-abstract/IsSanctionedSimpleUnitIdentifier.js'

interface Args {
  out: string
}

function main(args: Args) {
  const {out} = args

  outputFileSync(
    out,
    `/* @generated */
// prettier-ignore
export const units = ${JSON.stringify(SIMPLE_UNITS)} as const
export type Unit = typeof units[number]`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
