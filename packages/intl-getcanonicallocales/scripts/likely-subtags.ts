import {outputFileSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'
import likelySubtags from 'cldr-core/supplemental/likelySubtags.json' with {type: 'json'}
import stringify from 'json-stable-stringify'
interface Args {
  out: string
}

function main({out}: Args) {
  outputFileSync(
    out,
    `/* @generated */	
// prettier-ignore  
export const likelySubtags: Record<string, string> = ${stringify(
      likelySubtags.supplemental.likelySubtags,
      {space: 2}
    )};
`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
