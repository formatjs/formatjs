import {outputFileSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'
import regenerate from 'regenerate'
import patternWhiteSpaceCodePoints from '@unicode/unicode-17.0.0/Binary_Property/Pattern_White_Space/code-points.mjs'
import './global.ts'

interface Args {
  out: string
}

function main(args: Args) {
  const set = regenerate().add(patternWhiteSpaceCodePoints)
  outputFileSync(
    args.out,
    `// @generated from regex-gen.ts
export const WHITE_SPACE_REGEX: RegExp = /${set.toString()}/i`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
