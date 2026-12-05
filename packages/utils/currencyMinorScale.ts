import cldrCurrencyMinorUnits from '@formatjs_generated/cldr.core/currencyMinorUnits.js'

/**
 * Returns the number of minor units (decimal places) for a given currency code
 * from CLDR supplemental currencyData.
 *
 * @param currencyCode - The 3-letter currency code (e.g., 'USD', 'EUR').
 * @returns The number of CLDR fraction digits for the specified currency.
 * @throws Will throw an error if the currency code is unknown.
 */
function currencyMinorUnits(currencyCode: string): number {
  const minorUnits =
    cldrCurrencyMinorUnits[
      currencyCode.toUpperCase() as keyof typeof cldrCurrencyMinorUnits
    ]
  if (minorUnits == null) {
    throw new Error(`Unknown currency code: ${currencyCode}`)
  }

  return minorUnits
}

/**
 * Returns the minor unit scale for a given currency code from CLDR
 * supplemental currencyData.
 *
 * The minor unit scale is 10 raised to the number of CLDR fraction digits used
 * for the currency. For example, USD has 2 decimal places, so the minor unit
 * scale is 100.
 *
 * @param currencyCode - The 3-letter currency code (e.g., 'USD', 'EUR').
 * @returns The minor unit scale as a power of 10.
 */
export function currencyMinorScale(currencyCode: string): number {
  return 10 ** currencyMinorUnits(currencyCode)
}
