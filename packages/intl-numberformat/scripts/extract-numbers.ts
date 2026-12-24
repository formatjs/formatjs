/*
 * Copyright 2015, Yahoo Inc.
 * Copyrights licensed under the New BSD License.
 * See the accompanying LICENSE file for terms.
 */
import NumbersData from 'cldr-numbers-full/main/ar/numbers.json' with {type: 'json'}
import numberingSystems from 'cldr-core/supplemental/numberingSystems.json' with {type: 'json'}
import {
  type RawNumberData,
  type SymbolsData,
  type CompactPatternMap,
  type LDMLPluralRuleMap,
  type DecimalFormatNum,
  type RawCurrencyData,
} from '#packages/ecma402-abstract/types/number.js'
import {invariant} from '#packages/ecma402-abstract/utils.js'
import AVAILABLE_LOCALES from 'cldr-core/availableLocales.json' with {type: 'json'}
import {
  collapseCompactPatterns,
  collapseUnitPattern,
  PLURAL_RULES,
} from './number-data/utils.ts'

export type Numbers = (typeof NumbersData)['main']['ar']['numbers']

const COUNTS = [
  '1000',
  '10000',
  '100000',
  '1000000',
  '10000000',
  '100000000',
  '1000000000',
  '10000000000',
  '100000000000',
  '1000000000000',
  '10000000000000',
  '100000000000000',
] as Array<DecimalFormatNum>

function reduceNumCount<
  T extends
    Numbers['decimalFormats-numberSystem-latn']['long']['decimalFormat'],
>(d: T): Record<DecimalFormatNum, CompactPatternMap> {
  return COUNTS.reduce(
    (all: Record<DecimalFormatNum, CompactPatternMap>, num) => {
      all[num] = collapseCompactPatterns(
        PLURAL_RULES.reduce(
          (all: LDMLPluralRuleMap<string>, pl) => {
            all[pl] = d[`${num}-count-${pl}` as '1000-count-one']
            return all
          },
          {other: d[`${num}-count-other` as '1000-count-other']}
        ),
        (d as Record<string, string | undefined>)[`${num}-count-1`]
      )
      return all
    },
    {} as Record<DecimalFormatNum, CompactPatternMap>
  )
}

function extractNumbers(d: Numbers): RawNumberData {
  const nu =
    d.defaultNumberingSystem === 'latn'
      ? ['latn']
      : [d.defaultNumberingSystem, 'latn']
  return {
    minimumGroupingDigits: Number(d.minimumGroupingDigits),
    nu,
    symbols: nu.reduce((all: Record<string, SymbolsData>, ns) => {
      const rangePattern =
        d[`miscPatterns-numberSystem-${ns}` as 'miscPatterns-numberSystem-latn']
          .range
      // ECMA-402 §16.5.18 steps 7–8 preserve the complete separator.
      // https://tc39.es/ecma402/#sec-partitionnumberrangepattern
      invariant(
        rangePattern.startsWith('{0}') && rangePattern.endsWith('{1}'),
        `Unsupported number range pattern: ${rangePattern}`
      )
      const rangeSign = rangePattern.slice(3, -3)

      all[ns] = {
        ...d[`symbols-numberSystem-${ns}` as 'symbols-numberSystem-latn'],
        rangeSign,
      }
      return all
    }, {}),
    percent: nu.reduce((all: RawNumberData['percent'], ns) => {
      all[ns] =
        d[
          `percentFormats-numberSystem-${ns}` as 'percentFormats-numberSystem-latn'
        ].standard
      return all
    }, {}),
    decimal: nu.reduce((all: RawNumberData['decimal'], ns) => {
      const decimalData =
        d[
          `decimalFormats-numberSystem-${ns}` as 'decimalFormats-numberSystem-latn'
        ]
      const longData = decimalData.long.decimalFormat
      const shortData = decimalData.short.decimalFormat

      invariant(
        decimalData.standard.includes('.'),
        `Decimal pattern does not contain decimal point: ${decimalData.standard}`
      )

      all[ns] = {
        standard: decimalData.standard,
        long: reduceNumCount(longData),
        short: reduceNumCount(shortData),
      }
      return all
    }, {}),
    currency: nu.reduce((all: RawNumberData['currency'], ns) => {
      const currency =
        d[
          `currencyFormats-numberSystem-${ns}` as 'currencyFormats-numberSystem-latn'
        ]
      const {currencySpacing, standard, accounting} = currency
      all[ns] = {
        currencySpacing: {
          beforeInsertBetween: currencySpacing.beforeCurrency.insertBetween,
          afterInsertBetween: currencySpacing.afterCurrency.insertBetween,
        },
        standard,
        accounting,
        unitPattern: collapseUnitPattern(
          PLURAL_RULES.reduce(
            (all: LDMLPluralRuleMap<string>, pl) => {
              all[pl] =
                currency[`unitPattern-count-${pl}` as 'unitPattern-count-other']
              return all
            },
            {other: currency['unitPattern-count-other']}
          )
        ),
      } as RawCurrencyData
      return all
    }, {}),
  }
}

async function loadNumberData(locale: string): Promise<Numbers> {
  const {default: data} = (await import(
    `cldr-numbers-full/main/${locale}/numbers.json`,
    {with: {type: 'json'}}
  )) as {default: typeof NumbersData}
  return data.main[locale as 'ar'].numbers
}

async function loadNumbers(locale: string): Promise<RawNumberData> {
  try {
    return extractNumbers(await loadNumberData(locale))
  } catch (e) {
    console.error('Issue processing numbers data for ' + locale)
    throw e
  }
}

export async function generateDataForLocales(
  locales: string[] = AVAILABLE_LOCALES.availableLocales.full
): Promise<Record<string, RawNumberData>> {
  const data = await Promise.all(locales.map(loadNumbers))
  return data.reduce((all: Record<string, RawNumberData>, d, i) => {
    all[locales[i]] = d
    return all
  }, {})
}

export async function extractNumberingSystemNames() {
  const systems = Object.entries(numberingSystems.supplemental.numberingSystems)
  const candidates = new Map<string, Set<string>>()
  // LDML algorithmic rules can name a locale, and locale data can name
  // traditional and financial systems under otherNumberingSystems.
  // https://unicode.org/reports/tr35/tr35-numbers.html#Numbering_Systems
  for (const [name, system] of systems) {
    if (system._type !== 'algorithmic') continue
    const locales = new Set(['en'])
    const rule = system._rules.split('/')
    if (rule.length === 3) locales.add(rule[0].replaceAll('_', '-'))
    candidates.set(name, locales)
  }
  const locales = AVAILABLE_LOCALES.availableLocales.full
  const data = await Promise.all(locales.map(loadNumberData))
  for (const [index, numbers] of data.entries()) {
    for (const name of Object.values(numbers.otherNumberingSystems ?? {}))
      candidates.get(name)?.add(locales[index])
  }
  return {
    names: systems.map(([name]) => name),
    // CLDR 49 numeric systems match ECMA-402 Table 30.
    // https://tc39.es/ecma402/#table-numbering-system-digits
    numeric: systems
      .filter(([, system]) => system._type === 'numeric')
      .map(([name]) => name),
    candidates: Object.fromEntries(
      [...candidates].map(([name, locales]) => [name, [...locales]])
    ),
  }
}
