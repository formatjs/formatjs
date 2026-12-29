import {outputFileSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'

interface Args {
  out: string
  locale: string
  type: string
}

function main(args: Args) {
  const {out, locale, type} = args

  if (!out) {
    throw new Error('--out is required')
  }

  if (!locale) {
    throw new Error('--locale is required')
  }

  if (!type) {
    throw new Error('--type is required')
  }

  const pluralLocale = locale.split('-')[0]

  const content = `import "@formatjs/intl-pluralrules/locale-data/${pluralLocale}.js"
import { test } from "#packages/intl-numberformat/tests/${type}/${type}Test"
import localeData from "#packages/intl-numberformat/tests/locale-data/${locale}.json" with {type: 'json'}
test("${locale}", localeData);
`

  outputFileSync(out, content)
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      out: {type: 'string'},
      locale: {type: 'string'},
      type: {type: 'string'},
    },
  })
  main(values as Args)
}
