import type {CompactExponentData} from '#packages/ecma402-abstract/types/plural-rules.js'
import aliases from 'cldr-core/supplemental/aliases.json' with {type: 'json'}
import languageMatching from 'cldr-core/supplemental/languageMatching.json' with {type: 'json'}
import parentLocales from 'cldr-core/supplemental/parentLocales.json' with {type: 'json'}

const languageAliases = aliases.supplemental.metadata.alias
  .languageAlias as Record<string, {_replacement?: string}>
const parentLocaleMap = parentLocales.supplemental.parentLocales
  .parentLocale as Record<string, string>
const languageMatches = languageMatching.supplemental.languageMatching[
  'written-new'
].languageMatch as Array<{_desired?: string; _supported?: string}>

/**
 * Returns true if any CLDR plural condition (cardinal or ordinal) can change
 * under compact scaling (which only applies at magnitude >= 3, i.e. >= 1000).
 * Locales whose rules only test bounded small values (< 1000) need no compact
 * exponent table.
 */
export function needsCompactExponents(conditions: Iterable<string>): boolean {
  for (const raw of conditions) {
    const condition = raw.split('@')[0].trim()
    if (!condition) continue
    // %, c/e, and 0-matching rules (scaled values can round to 0 under
    // roundingIncrement >= 2 with maxFD = 0, and 0 * 10^e remains 0).
    if (/%|\b[ce]\b|\b[ni]\s*=\s*0(?![0-9])/.test(condition)) return true
    for (const clause of condition.split(/\bor\b/)) {
      if (!/\b[vwft]\b/.test(clause)) continue
      let boundedBelow1000 = false
      for (const match of clause.matchAll(/\b[ni]\s*=\s*([\d.,]+)/g)) {
        const nums = match[1].match(/\d+/g)
        if (nums && nums.every(n => Number(n) < 1000)) {
          boundedBelow1000 = true
          break
        }
      }
      if (!boundedBelow1000) return true
    }
  }
  return false
}

function addWithParents(target: string[], seen: Set<string>, locale: string) {
  let current: string | undefined = locale
  while (current && !seen.has(current)) {
    seen.add(current)
    target.push(current)
    const explicitParent: string | undefined = parentLocaleMap[current]
    if (explicitParent && explicitParent !== 'root') {
      current = explicitParent
      continue
    }
    const dash = current.lastIndexOf('-')
    current = dash > 0 ? current.slice(0, dash) : undefined
  }
}

function resolveNumbersCandidates(locale: string): string[] {
  const candidates: string[] = []
  const seen = new Set<string>()
  addWithParents(candidates, seen, locale)

  const alias = languageAliases[locale]?._replacement
  if (alias) {
    addWithParents(candidates, seen, alias)
  }

  for (const match of languageMatches) {
    if (match._desired === locale && match._supported) {
      addWithParents(candidates, seen, match._supported)
    }
  }

  addWithParents(candidates, seen, 'und')
  return candidates
}

// LDML Compact Number Formats, steps 3 and 5–6 derive the scale from
// the threshold and zero digits; the literal pattern "0" disables scaling.
// Emits only change-points (when the exponent changes from the previous
// threshold, starting from 0) so lookup via largest threshold <= magnitude
// returns the exact same exponent with half the payload.
// https://unicode.org/reports/tr35/tr35-numbers.html#Compact_Number_Formats
// https://github.com/unicode-org/cldr/blob/acd6d88ae493633240e19a87a721076a8a75c310/docs/ldml/tr35-numbers.md#L442-L458
export async function loadCompactExponents(
  locale: string
): Promise<CompactExponentData> {
  let raw: any
  let resolvedLocale = locale
  for (const candidate of resolveNumbersCandidates(locale)) {
    try {
      const mod = await import(
        `cldr-numbers-full/main/${candidate}/numbers.json`,
        {with: {type: 'json'}}
      )
      raw = mod.default
      resolvedLocale = candidate
      break
    } catch (err: any) {
      if (err?.code === 'ERR_MODULE_NOT_FOUND' || err?.code === 'ENOENT') {
        continue
      }
      throw err
    }
  }
  if (!raw) {
    throw new Error(`Missing CLDR numbers data for locale: ${locale}`)
  }
  const numbers = raw.main[resolvedLocale].numbers
  const formats =
    numbers[`decimalFormats-numberSystem-${numbers.defaultNumberingSystem}`]
  const result: CompactExponentData = {short: {}, long: {}}
  for (const style of ['short', 'long'] as const) {
    const entries: Array<[number, number]> = []
    for (const [key, pattern] of Object.entries(
      formats[style].decimalFormat
    ) as [string, string][]) {
      if (!key.endsWith('-count-other')) continue
      const threshold = key.slice(0, -'-count-other'.length)
      const zeroes = pattern.match(/0+/)
      if (!zeroes) throw new Error(`Missing compact digits: ${locale} ${key}`)
      entries.push([
        threshold.length - 1,
        pattern === '0' ? 0 : threshold.length - zeroes[0].length,
      ])
    }
    entries.sort((a, b) => a[0] - b[0])
    let prevExponent = 0
    for (const [magnitude, exponent] of entries) {
      if (exponent !== prevExponent) {
        result[style][magnitude] = exponent
        prevExponent = exponent
      }
    }
  }
  return result
}
