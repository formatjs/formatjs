import {parseArgs} from 'node:util'
import {readFileSync} from 'fs'
import {outputFileSync} from 'fs-extra/esm'
interface Args {
  input: string
  output: string
}

function main(args: Args) {
  const {input, output} = args
  const zones = new Set(
    readFileSync(input, 'utf8')
      .split('\n')
      // Ignore comments
      .filter(line => !line.startsWith('#'))
      .map(line => line.split('\t')[2])
      .filter(Boolean)
  )
  outputFileSync(
    output,
    `// @generated
// prettier-ignore
export default ${JSON.stringify(Array.from(zones), undefined, 2)}`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {input: {type: 'string'}, output: {type: 'string'}},
  })
  main(values as Args)
}
