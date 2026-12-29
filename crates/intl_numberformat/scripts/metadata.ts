import {writeFileSync} from 'node:fs'
import {parseArgs} from 'node:util'
import {currencyDigitsData} from '@formatjs_generated/cldr.number/currency-digits.js'
import {digitMapping} from '@formatjs_generated/unicode/digit-mapping.js'
import {SIMPLE_UNITS} from '#packages/ecma402-abstract/IsSanctionedSimpleUnitIdentifier.js'

interface Args {
  out: string
}
function main(args: Args) {
  if (!args.out) throw new Error('--out required')
  writeFileSync(
    args.out,
    JSON.stringify({
      currencyDigits: currencyDigitsData,
      digits: digitMapping,
      units: SIMPLE_UNITS,
    }) + '\n'
  )
}
if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
