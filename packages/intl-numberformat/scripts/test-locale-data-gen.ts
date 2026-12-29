import {join, basename} from 'path'
import {copyFileSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'
import glob from 'fast-glob'
const globSync = glob.sync

interface Args {
  cldrFolder: string
  locales?: string
  out: string
}

function main(args: Args) {
  const {cldrFolder, locales: localesToGen = '', out} = args
  const allFiles = globSync(join(cldrFolder, '*.json'))
  allFiles.sort()
  const locales = localesToGen
    ? localesToGen.split(',')
    : allFiles.map(f => basename(f, '.json'))

  // Dist all locale files to tests/locale-data
  copyFileSync(join(cldrFolder, `${locales[0]}.json`), out)
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      cldrFolder: {type: 'string'},
      locales: {type: 'string'},
      out: {type: 'string'},
    },
  })
  main(values as Args)
}
