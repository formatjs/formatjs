import {extractRelativeFields, getAllLocales} from './extract-relative.ts'
import {join} from 'path'
import {outputFileSync} from 'fs-extra/esm'
import stringify from 'json-stable-stringify'

import {parseArgs} from 'node:util'

interface Args {
  outDir: string
}

async function main(args: Args) {
  const {outDir} = args
  const locales = await getAllLocales()
  const data = await extractRelativeFields(locales)
  locales.forEach(locale =>
    outputFileSync(
      join(outDir, `${locale}.json`),
      stringify(
        {
          data: data[locale],
          locale,
        },
        {space: 2}
      )
    )
  )
}

const {values} = parseArgs({options: {outDir: {type: 'string'}}})
main(values as Args)
