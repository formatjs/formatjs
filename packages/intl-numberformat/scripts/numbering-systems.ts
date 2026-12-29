import {parseArgs} from 'node:util'
import {outputFileSync} from 'fs-extra/esm'
import {extractNumberingSystemNames} from './extract-numbers.ts'
interface Args {
  out: string
}

async function main(args: Args) {
  const {out} = args
  const {names, numeric, candidates} = await extractNumberingSystemNames()

  // Output numbering systems file
  outputFileSync(
    out,
    `export const numberingSystemNames: ReadonlyArray<string> = ${JSON.stringify(names)};
export const numericNumberingSystemNames: ReadonlyArray<string> = ${JSON.stringify(numeric)};
export const numberingSystemCandidateLocales: Readonly<Record<string, readonly string[]>> = ${JSON.stringify(candidates)};`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  await main(values as Args)
}
