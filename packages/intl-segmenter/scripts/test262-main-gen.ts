import {outputFileSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'
interface Args {
  out: string
}

function main(args: Args) {
  const {out} = args

  // Aggregate all into ../test262-main.js
  outputFileSync(
    out,
    `// @generated
// @ts-nocheck
import '#packages/intl-segmenter/polyfill-force.js';
`
  )
}

const {values} = parseArgs({options: {out: {type: 'string'}}})
main(values as Args)
