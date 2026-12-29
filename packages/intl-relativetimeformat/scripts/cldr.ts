import {join, basename} from 'path'
import {outputFileSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'
import {readFileSync} from 'fs'
interface Args {
  cldrFile?: string[]
  outDir: string
}
function main(args: Args) {
  const {outDir} = args
  const cldrFiles = args.cldrFile ?? []
  cldrFiles.sort()
  cldrFiles.forEach(cldrFile => {
    const locale = basename(cldrFile, '.json')
    // Dist all locale files to locale-data (JS)
    const data = readFileSync(cldrFile, 'utf8')
    outputFileSync(
      join(outDir, locale + '.js'),
      `/* @generated */
// prettier-ignore
;(function (data) {
  if (Intl.RelativeTimeFormat && typeof Intl.RelativeTimeFormat.__addLocaleData === 'function') {
    Intl.RelativeTimeFormat.__addLocaleData(data)
  } else {
    (globalThis.__FORMATJS_RELATIVETIMEFORMAT_DATA__ = globalThis.__FORMATJS_RELATIVETIMEFORMAT_DATA__ || []).push(data)
  }
})(${data});
`
    )
    outputFileSync(join(outDir, locale + '.d.ts'), 'export {}')
  })
}
if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      cldrFile: {type: 'string', multiple: true},
      outDir: {type: 'string'},
    },
  })
  main(values as Args)
}
