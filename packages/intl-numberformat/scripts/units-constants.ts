import {parseArgs} from 'node:util'
import {SIMPLE_UNITS} from '#packages/ecma402-abstract/IsSanctionedSimpleUnitIdentifier.js'
import {outputFileSync} from 'fs-extra/esm'

interface Args {
  out: string
}

function main(args: Args) {
  const {out} = args

  outputFileSync(
    out,
    `/* @generated */
  // prettier-ignore
  export type Unit =
    ${SIMPLE_UNITS.map(u => `'${u}'`).join(' | ')}
  `
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
