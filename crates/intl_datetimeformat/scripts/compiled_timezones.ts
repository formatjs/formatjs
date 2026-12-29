import {writeFileSync} from 'node:fs'
import {parseArgs} from 'node:util'
import packed from '@formatjs_generated/tz/all-tz.js'
import type {
  PackedTimeZoneData,
  TimeZoneFutureRule,
  TimeZoneTransitionRule,
} from '#packages/ecma402-abstract/types/date-time.js'

interface Args {
  out: string
}

interface ParsedTransition {
  seconds: number | null // null represents i64::MIN
  offsetSeconds: number
  inDst: boolean
}

interface ParsedZone {
  key: string
  name: string
  transitions: ParsedTransition[]
  future: TimeZoneFutureRule | undefined
}

const I32_MIN = -2147483648
const I32_MAX = 2147483647
const MAX_OFFSET_31 = 1073741823
const MIN_OFFSET_31 = -1073741824

function assertInt(value: number): number {
  if (!Number.isSafeInteger(value)) throw new Error('Invalid timezone integer')
  return value
}

function base36(value: string): number {
  if (!/^-?[0-9a-z]+$/.test(value)) throw new Error('Invalid timezone base36')
  const number = Number.parseInt(value, 36)
  return assertInt(number)
}

function index(value: string, maximum: number): number {
  if (!/^(?:0|[1-9][0-9]*)$/.test(value))
    throw new Error('Invalid timezone index')
  const number = Number(value)
  if (!Number.isSafeInteger(number) || number >= maximum)
    throw new Error('Timezone index out of range')
  return number
}

function pushUvarint(out: number[], value: number): void {
  if (!Number.isSafeInteger(value) || value < 0)
    throw new Error('Negative uvarint')
  let v = value
  while (v >= 0x80) {
    out.push((v % 0x80) | 0x80)
    v = Math.floor(v / 0x80)
  }
  out.push(v)
}

function pushSvarint(out: number[], value: number): void {
  const zigzag = value >= 0 ? value * 2 : -value * 2 - 1
  pushUvarint(out, zigzag)
}

function writeRule(
  buf: Buffer,
  offset: number,
  rule: TimeZoneTransitionRule | undefined
): void {
  if (!rule) {
    buf.writeUInt8(0, offset)
    buf.writeUInt8(0, offset + 1)
    buf.writeUInt16LE(0, offset + 2)
    buf.writeInt32LE(0, offset + 4)
    return
  }
  const seconds = assertInt(rule.seconds)
  if (seconds < I32_MIN || seconds > I32_MAX)
    throw new Error('Future rule seconds out of i32 range')
  if (rule.kind === 'month') {
    const month = assertInt(rule.month)
    const week = assertInt(rule.week)
    const weekday = assertInt(rule.weekday)
    if (
      month < 1 ||
      month > 12 ||
      week < 1 ||
      week > 5 ||
      weekday < 0 ||
      weekday > 6
    ) {
      throw new Error('Invalid month future rule')
    }
    buf.writeUInt8(1, offset)
    buf.writeUInt8(month, offset + 1)
    buf.writeUInt16LE((week << 8) | weekday, offset + 2)
    buf.writeInt32LE(seconds, offset + 4)
  } else {
    const day = assertInt(rule.day)
    if (day < 0 || day > 365) throw new Error('Invalid day future rule')
    buf.writeUInt8(rule.kind === 'day' ? 2 : 3, offset)
    buf.writeUInt8(0, offset + 1)
    buf.writeUInt16LE(day, offset + 2)
    buf.writeInt32LE(seconds, offset + 4)
  }
}

function encodeFutureRule(value: TimeZoneFutureRule): Buffer {
  const std = assertInt(value.standardOffset)
  if (std <= I32_MIN || std > I32_MAX)
    throw new Error('Future standardOffset out of range')
  let dst = I32_MIN
  if (value.daylightOffset !== undefined) {
    if (!value.start || !value.end)
      throw new Error('Missing timezone future rule')
    dst = assertInt(value.daylightOffset)
    if (dst <= I32_MIN || dst > I32_MAX)
      throw new Error('Future daylightOffset out of range')
  } else if (value.start || value.end) {
    throw new Error('Unexpected timezone future rule')
  }
  const buf = Buffer.alloc(24)
  buf.writeInt32LE(std, 0)
  buf.writeInt32LE(dst, 4)
  writeRule(buf, 8, value.start)
  writeRule(buf, 16, value.end)
  return buf
}

function main(args: Args): void {
  if (!args.out) throw new Error('--out required')
  const data: PackedTimeZoneData = packed
  const offsets = data.offsets.split('|').map(base36)
  const abbreviations = data.abbrvs.split('|')
  const keys = new Set<string>()
  const names = new Set<string>()
  const zones: ParsedZone[] = []

  for (const packedZone of data.zones) {
    const [name, ...parts] = packedZone.split('|')
    if (!name || !/^[A-Za-z0-9._+/-]+$/.test(name))
      throw new Error('Invalid timezone name')
    const key = name.toUpperCase()
    if (keys.has(key)) throw new Error(`Duplicate timezone key: ${key}`)
    keys.add(key)
    names.add(name)

    let previous = -Infinity
    const transitions: ParsedTransition[] = []
    for (const [position, part] of parts.entries()) {
      const fields = part.split(',')
      if (fields.length !== 4) throw new Error('Invalid timezone transition')
      const [timestamp, abbreviation, offset, dst] = fields
      index(abbreviation, abbreviations.length)
      const seconds = offsets[index(offset, offsets.length)]
      if (seconds < MIN_OFFSET_31 || seconds > MAX_OFFSET_31)
        throw new Error('Timezone offset out of 31-bit range')
      if (dst !== '0' && dst !== '1')
        throw new Error('Invalid timezone DST flag')
      if (position === 0) {
        if (timestamp !== '') throw new Error('Missing timezone initial offset')
        transitions.push({
          seconds: null,
          offsetSeconds: seconds,
          inDst: dst === '1',
        })
      } else {
        const epoch = base36(timestamp)
        if (epoch <= previous) throw new Error('Unsorted timezone transitions')
        previous = epoch
        transitions.push({
          seconds: epoch,
          offsetSeconds: seconds,
          inDst: dst === '1',
        })
      }
    }
    if (transitions.length === 0) throw new Error('Empty timezone record')
    zones.push({
      key,
      name,
      transitions,
      future: data.future?.[name],
    })
  }

  if (Object.keys(data.future ?? {}).some(name => !names.has(name)))
    throw new Error('Orphan timezone future rule')

  zones.sort((a, b) => (a.key < b.key ? -1 : a.key > b.key ? 1 : 0))

  // Deduplicate (offsetSeconds, inDst) pairs.
  const offsetMap = new Map<number, number>()
  const uniqueOffsets: number[] = []
  function internOffset(seconds: number, inDst: boolean): number {
    const packedVal = (seconds << 1) | (inDst ? 1 : 0)
    const existing = offsetMap.get(packedVal)
    if (existing !== undefined) return existing
    const id = uniqueOffsets.length
    uniqueOffsets.push(packedVal)
    offsetMap.set(packedVal, id)
    return id
  }

  // Deduplicate FutureRule records.
  const futureMap = new Map<string, number>()
  const uniqueFutures: Buffer[] = []
  function internFuture(rule: TimeZoneFutureRule | undefined): number {
    if (!rule) return 0xffff
    const encoded = encodeFutureRule(rule)
    const hex = encoded.toString('hex')
    const existing = futureMap.get(hex)
    if (existing !== undefined) return existing
    const id = uniqueFutures.length
    if (id >= 0xffff) throw new Error('Too many unique future rules')
    uniqueFutures.push(encoded)
    futureMap.set(hex, id)
    return id
  }

  // Deduplicate transition tables (delta60-varint encoded).
  const transTableMap = new Map<string, number>()
  const transTables: Buffer[] = []
  function internTransitions(transitions: ParsedTransition[]): number {
    const bytes: number[] = []
    pushUvarint(bytes, transitions.length)
    let prev: number | null = null
    for (let i = 0; i < transitions.length; i++) {
      const tr = transitions[i]
      const offId = internOffset(tr.offsetSeconds, tr.inDst)
      if (i === 0) {
        if (tr.seconds !== null)
          throw new Error('First transition must be i64::MIN')
        pushUvarint(bytes, offId)
      } else {
        const sec = tr.seconds!
        if (prev === null) {
          pushSvarint(bytes, sec)
        } else {
          const delta = sec - prev
          if (delta <= 0) throw new Error('Non-increasing transition delta')
          if (delta % 60 === 0) {
            pushUvarint(bytes, (delta / 60) * 2)
          } else {
            pushUvarint(bytes, delta * 2 + 1)
          }
        }
        prev = sec
        pushUvarint(bytes, offId)
      }
    }
    const buf = Buffer.from(bytes)
    const key = buf.toString('hex')
    const existing = transTableMap.get(key)
    if (existing !== undefined) return existing
    const id = transTables.length
    if (id >= 0xffff) throw new Error('Too many unique transition tables')
    transTables.push(buf)
    transTableMap.set(key, id)
    return id
  }

  // Build flat names section and zone index records.
  const nameChunks: Buffer[] = []
  let namesLen = 0
  const zoneRecords: Buffer[] = []
  for (const zone of zones) {
    const nameBuf = Buffer.from(zone.name, 'utf8')
    if (nameBuf.length > 255) throw new Error('Timezone name too long')
    if (namesLen > 0xffff) throw new Error('Timezone names exceed u16')
    const transId = internTransitions(zone.transitions)
    const futureId = internFuture(zone.future)
    const rec = Buffer.alloc(8)
    rec.writeUInt16LE(namesLen, 0)
    rec.writeUInt8(nameBuf.length, 2)
    rec.writeUInt8(0, 3)
    rec.writeUInt16LE(transId, 4)
    rec.writeUInt16LE(futureId, 6)
    zoneRecords.push(rec)
    nameChunks.push(nameBuf)
    namesLen += nameBuf.length
  }

  // Assemble binary blob.
  const header = Buffer.alloc(16)
  header.write('FJTZ', 0, 'ascii')
  header.writeUInt16LE(zones.length, 4)
  header.writeUInt16LE(uniqueOffsets.length, 6)
  header.writeUInt16LE(uniqueFutures.length, 8)
  header.writeUInt16LE(transTables.length, 10)
  header.writeUInt32LE(namesLen, 12)

  const offsetTable = Buffer.alloc(uniqueOffsets.length * 4)
  for (let i = 0; i < uniqueOffsets.length; i++) {
    offsetTable.writeInt32LE(uniqueOffsets[i], i * 4)
  }

  const transOffsets = Buffer.alloc((transTables.length + 1) * 4)
  let transCursor = 0
  for (let i = 0; i < transTables.length; i++) {
    transOffsets.writeUInt32LE(transCursor, i * 4)
    transCursor += transTables[i].length
  }
  transOffsets.writeUInt32LE(transCursor, transTables.length * 4)

  const blob = Buffer.concat([
    header,
    offsetTable,
    ...uniqueFutures,
    ...zoneRecords,
    ...nameChunks,
    transOffsets,
    ...transTables,
  ])

  writeFileSync(args.out, blob)
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({options: {out: {type: 'string'}}})
  main(values as Args)
}
