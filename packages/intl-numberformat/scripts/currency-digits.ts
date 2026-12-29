import {parseArgs} from 'node:util'
import {extractCurrencyDigits} from './extract-currencies.ts'
import {outputFileSync} from 'fs-extra/esm'
import stringify from 'json-stable-stringify'
interface Args {
  out: string
}

function main(args: Args) {
  const {out} = args
  // Output currency digits file
  outputFileSync(
    out,
    `export const currencyDigitsData: Record<string, number> = ${stringify(
      extractCurrencyDigits(),
      {space: 2}
    )}`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
