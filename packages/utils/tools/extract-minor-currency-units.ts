import currencyData from 'cldr-core/supplemental/currencyData.json' with {type: 'json'}
import {outputFileSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'

interface Args {
  out: string
}

function main(args: Args) {
  const {fractions, region} = currencyData.supplemental.currencyData
  const defaultDigits = Number(fractions.DEFAULT._digits)
  const codes = new Set<string>()

  for (const code of Object.keys(fractions)) {
    if (code !== 'DEFAULT') {
      codes.add(code)
    }
  }
  for (const entries of Object.values(region)) {
    for (const item of entries) {
      for (const code of Object.keys(item)) {
        codes.add(code)
      }
    }
  }

  const data: Record<string, number> = {}
  for (const code of Array.from(codes).sort()) {
    const entry = fractions[code as keyof typeof fractions] as
      | {_digits?: string}
      | undefined
    data[code] =
      entry?._digits !== undefined ? Number(entry._digits) : defaultDigits
  }

  outputFileSync(
    args.out,
    `
      // This is a generated file. Do not edit directly.
      export default ${JSON.stringify(data, null, 2)} as const;`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
