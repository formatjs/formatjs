import {writeFileSync} from 'node:fs'
import minimist from 'minimist'
import supplementalCurrencyData from 'cldr-core/supplemental/currencyData.json' with {type: 'json'}
import iso4217MinorUnits from '@formatjs_generated/cldr.core/currencyMinorUnits.js'

interface Args extends minimist.ParsedArgs {
  out: string
}

interface FractionEntry {
  digits: number
  cashDigits?: number
}

interface RegionCurrencyEntry {
  currency: string
  from?: string
  to?: string
  tender?: boolean
}

function normalizeDate(raw: string, bound: 'from' | 'to'): string {
  if (/^\d{4}-\d{2}-\d{2}$/.test(raw)) {
    return raw
  }
  if (/^\d{4}-\d{2}$/.test(raw)) {
    if (bound === 'from') {
      return `${raw}-01`
    }
    const [year, month] = raw.split('-').map(Number)
    const lastDay = new Date(Date.UTC(year, month, 0)).getUTCDate()
    return `${raw}-${String(lastDay).padStart(2, '0')}`
  }
  if (/^\d{4}$/.test(raw)) {
    return bound === 'from' ? `${raw}-01-01` : `${raw}-12-31`
  }
  throw new Error(`Unexpected CLDR currency date format: ${raw}`)
}

function main(args: Args) {
  if (!args.out) {
    throw new Error('--out required')
  }

  const {fractions: rawFractions, region: rawRegions} =
    supplementalCurrencyData.supplemental.currencyData

  const defaultFraction = rawFractions.DEFAULT as {
    _digits?: string
    _cashDigits?: string
  }
  const defaultDigits = Number(defaultFraction._digits ?? '2')

  const fractions: Record<string, FractionEntry> = {}
  for (const [currency, entry] of Object.entries(rawFractions)) {
    if (currency === 'DEFAULT') {
      continue
    }
    const raw = entry as {_digits?: string; _cashDigits?: string}
    const digits =
      raw._digits !== undefined ? Number(raw._digits) : defaultDigits
    const cashDigits =
      raw._cashDigits !== undefined ? Number(raw._cashDigits) : undefined
    if (cashDigits !== undefined && cashDigits !== digits) {
      fractions[currency] = {digits, cashDigits}
    } else if (digits !== defaultDigits) {
      fractions[currency] = {digits}
    }
  }

  const regions: Record<string, RegionCurrencyEntry[]> = {}
  for (const [territory, entries] of Object.entries(rawRegions)) {
    const normalized: RegionCurrencyEntry[] = []
    for (const item of entries) {
      for (const [currency, rawMeta] of Object.entries(item)) {
        const meta = rawMeta as {
          _from?: string
          _to?: string
          _tender?: string
        }
        const entry: RegionCurrencyEntry = {currency}
        if (meta._from) {
          entry.from = normalizeDate(meta._from, 'from')
        }
        if (meta._to) {
          entry.to = normalizeDate(meta._to, 'to')
        }
        if (meta._tender === 'false') {
          entry.tender = false
        }
        normalized.push(entry)
      }
    }
    regions[territory] = normalized
  }

  writeFileSync(
    args.out,
    JSON.stringify({
      minorUnits: iso4217MinorUnits,
      defaultDigits,
      fractions,
      regions,
    }) + '\n'
  )
}

if (import.meta.filename === process.argv[1]) {
  main(minimist<Args>(process.argv.slice(2)))
}
