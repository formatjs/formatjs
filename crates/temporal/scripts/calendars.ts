import {writeFileSync} from 'node:fs'
import {deflateSync} from 'node:zlib'
import {parseArgs} from 'node:util'
import {chinese} from '@formatjs_generated/icu.calendar/chinese.js'
import {dangi} from '@formatjs_generated/icu.calendar/dangi.js'
import {ummAlQura} from '@formatjs_generated/icu.calendar/umm-al-qura.js'

interface Args {
  out: string
}
interface LunarData {
  firstYear: number
  endDay: number
  checkpoints: number[]
  monthCheckpoints: number[]
  dictionary: number[]
  years: string
}
function integer(value: number): string {
  if (!Number.isSafeInteger(value)) throw new Error('Invalid calendar integer')
  return String(value)
}
function numbers(values: readonly number[]): string {
  return `&[${values.map(integer).join(',')}]`
}
function byteString(bytes: Uint8Array): string {
  let out = 'b"'
  for (let i = 0; i < bytes.length; i++) {
    const b = bytes[i]
    if (b === 0x22) out += '\\"'
    else if (b === 0x5c) out += '\\\\'
    else if (b >= 0x20 && b <= 0x7e) out += String.fromCharCode(b)
    else out += `\\x${b.toString(16).padStart(2, '0')}`
  }
  return `${out}"`
}
function lunar(name: string, data: LunarData): string {
  if (!/^[A-Za-z0-9_-]+$/.test(data.years) || data.years.length % 2 !== 0)
    throw new Error('Invalid calendar year encoding')
  if (data.checkpoints.length === 0)
    throw new Error('Invalid calendar checkpoints')
  const compressed = deflateSync(Buffer.from(data.years, 'ascii'), {level: 9})
  return `pub(super) static ${name}: CompressedLunisolarData = CompressedLunisolarData { first_year: ${integer(data.firstYear)}, start_day: ${integer(data.checkpoints[0])}, end_day: ${integer(data.endDay)}, dictionary: ${numbers(data.dictionary)}, years_zlib: ${byteString(compressed)} };`
}
function main(args: Args): void {
  if (!args.out) throw new Error('--out required')
  writeFileSync(
    args.out,
    `// @generated from pinned @formatjs_generated/icu.calendar; do not edit.\n${lunar('CHINESE', chinese)}\n${lunar('DANGI', dangi)}\npub(super) static UMM_AL_QURA: UmmAlQuraData<'static> = UmmAlQuraData { first_year: ${integer(ummAlQura.firstYear)}, start_days: ${numbers(ummAlQura.startDays)}, month_lengths: ${numbers(ummAlQura.monthLengths)} };\n`
  )
}
if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
