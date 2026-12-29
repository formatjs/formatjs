import {mkdirSync, readFileSync, writeFileSync} from 'node:fs'
import {dirname} from 'node:path'
import {parseArgs} from 'node:util'

interface Args {
  input: string
  out: string
}

// ISO 15924 codes for which CLDR has no direction. The variant and alias codes
// name the scripts that they are written in: https://www.unicode.org/iso15924/
const BASE_SCRIPTS: Record<string, readonly string[]> = {
  Aran: ['Arab'],
  Cyrs: ['Cyrl'],
  Geok: ['Geor'],
  Hntl: ['Hant', 'Latn'],
  Hrkt: ['Hira', 'Kana'],
  Latf: ['Latn'],
  Latg: ['Latn'],
  Syre: ['Syrc'],
  Syrj: ['Syrc'],
  Syrn: ['Syrc'],
}

function main(args: Args) {
  const directions: Record<string, 'ltr' | 'rtl'> = {}
  for (const source of readFileSync(args.input, 'utf8').split('\n')) {
    const line = source.split('#', 1)[0].trim()
    if (!line) continue
    const fields = line.split(';').map(value => value.trim())
    if (fields.length < 7 || !/^[A-Z][a-z]{3}$/.test(fields[0])) {
      throw new Error(`Invalid CLDR script metadata: ${line}`)
    }
    if (fields[6] === 'YES') directions[fields[0]] = 'rtl'
    else if (fields[6] === 'NO') directions[fields[0]] = 'ltr'
    else if (fields[6] !== 'UNKNOWN')
      throw new Error(`Unknown direction: ${line}`)
  }
  if (directions.Arab !== 'rtl' || directions.Latn !== 'ltr') {
    throw new Error('Incomplete CLDR script metadata')
  }
  for (const [script, bases] of Object.entries(BASE_SCRIPTS)) {
    const [direction, ...others] = new Set(bases.map(base => directions[base]))
    if (!direction || others.length) {
      throw new Error(`No single base direction for ${script}`)
    }
    directions[script] ??= direction
  }
  const sorted = Object.fromEntries(
    Object.keys(directions)
      .sort()
      .map(key => [key, directions[key]])
  )
  mkdirSync(dirname(args.out), {recursive: true})
  writeFileSync(
    args.out,
    `// @generated\nexport const scriptDirections: Record<string, 'ltr' | 'rtl' | undefined> = ${JSON.stringify(sorted)}\n`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {input: {type: 'string'}, out: {type: 'string'}},
  })
  main(values as Args)
}
