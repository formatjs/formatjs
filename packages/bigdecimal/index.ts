// Division precision: 40 extra digits (matches decimal.js default)
const DIV_PRECISION = 40
const {log10: mathLog10, min: mathMin} = Math
const {isInteger, isNaN, isSafeInteger} = Number
const NumberConstructor = Number
const BigIntConstructor = BigInt
const StringConstructor = String
const parseInteger = parseInt
const create = Object.create
const apply = Reflect.apply
const arrayPush = Array.prototype.push
const {
  indexOf: stringIndexOf,
  repeat: stringRepeat,
  slice: stringSlice,
  trim: stringTrim,
} = String.prototype

const enum SpecialValue {
  NONE = 0,
  NAN = 1,
  POSITIVE_INFINITY = 2,
  NEGATIVE_INFINITY = 3,
}

function removeTrailingZeros(
  mantissa: bigint,
  exponent: number
): [bigint, number] {
  if (mantissa === 0n) return [0n, 0]
  if (mantissa % 10n !== 0n) return [mantissa, exponent]
  // Division commonly leaves 40 decimal zeros. Remove full chunks first.
  while (
    mantissa % 100000000n === 0n &&
    isSafeInteger(exponent) &&
    isSafeInteger(exponent + 8)
  ) {
    mantissa /= 100000000n
    exponent += 8
  }
  while (mantissa % 10n === 0n) {
    mantissa /= 10n
    exponent++
  }
  return [mantissa, exponent]
}

function bigintAbs(n: bigint): bigint {
  return n < 0n ? -n : n
}

function digitCount(n: bigint): number {
  if (n === 0n) return 1
  if (n < 0n) n = -n
  let count = 0
  // Fast path: skip 15 digits at a time
  const big15 = 1000000000000000n
  while (n >= big15) {
    n /= big15
    count += 15
  }
  // Remaining digits
  let r = NumberConstructor(n)
  while (r >= 1) {
    r /= 10
    count++
  }
  return count
}

const TEN_BIGINT = 10n
const SMALL_POWERS_OF_TEN: bigint[] = [1n]

function bigintPow10(n: number): bigint {
  if (n <= 0) return 1n
  // Bound retained powers; division repeatedly needs 10^40.
  if (n <= 64 && isInteger(n)) {
    for (let i = SMALL_POWERS_OF_TEN.length; i <= n; i++) {
      apply(arrayPush, SMALL_POWERS_OF_TEN, [
        SMALL_POWERS_OF_TEN[i - 1] * TEN_BIGINT,
      ])
    }
    return SMALL_POWERS_OF_TEN[n]
  }
  // Build up via repeated squaring
  let result = 1n
  let base = TEN_BIGINT
  let exp = n
  while (exp > 0) {
    if (exp & 1) result *= base
    base *= base
    exp >>= 1
  }
  return result
}

function parseDecimalString(s: string): {
  mantissa: bigint
  exponent: number
  special: SpecialValue
  negativeZero: boolean
} {
  s = apply(stringTrim, s, [])

  if (s === 'NaN') {
    return {
      mantissa: 0n,
      exponent: 0,
      special: SpecialValue.NAN,
      negativeZero: false,
    }
  }
  if (s === 'Infinity' || s === '+Infinity') {
    return {
      mantissa: 0n,
      exponent: 0,
      special: SpecialValue.POSITIVE_INFINITY,
      negativeZero: false,
    }
  }
  if (s === '-Infinity') {
    return {
      mantissa: 0n,
      exponent: 0,
      special: SpecialValue.NEGATIVE_INFINITY,
      negativeZero: false,
    }
  }

  let negative = false
  let idx = 0
  if (s[idx] === '-') {
    negative = true
    idx++
  } else if (s[idx] === '+') {
    idx++
  }

  // Split by 'e' or 'E' for scientific notation
  let eIdx = apply(stringIndexOf, s, ['e', idx])
  if (eIdx === -1) eIdx = apply(stringIndexOf, s, ['E', idx])
  let sciExp = 0
  let numPart: string
  if (eIdx !== -1) {
    const expPart = apply(stringSlice, s, [eIdx + 1])
    if (!isValidExponent(expPart)) {
      throw new Error(`Invalid argument: ${s}`)
    }
    sciExp = parseInteger(expPart, 10)
    numPart = apply(stringSlice, s, [idx, eIdx])
  } else {
    numPart = apply(stringSlice, s, [idx])
  }

  // Split by decimal point
  const dotIdx = apply(stringIndexOf, numPart, ['.'])
  let intPart: string
  let fracPart: string
  if (dotIdx !== -1) {
    intPart = apply(stringSlice, numPart, [0, dotIdx])
    fracPart = apply(stringSlice, numPart, [dotIdx + 1])
  } else {
    intPart = numPart
    fracPart = ''
  }

  if (
    !isDigitString(intPart) ||
    !isDigitString(fracPart) ||
    intPart.length + fracPart.length === 0
  ) {
    throw new Error(`Invalid argument: ${s}`)
  }

  // Combine into mantissa
  const combined = intPart + fracPart
  const exponent = sciExp - fracPart.length

  let firstNonZero = 0
  while (firstNonZero < combined.length && combined[firstNonZero] === '0')
    firstNonZero++
  if (firstNonZero === combined.length) {
    return {
      mantissa: 0n,
      exponent: 0,
      special: SpecialValue.NONE,
      negativeZero: negative,
    }
  }

  let mantissa = BigIntConstructor(combined)
  if (negative) mantissa = -mantissa

  const [normMantissa, normExponent] = removeTrailingZeros(mantissa, exponent)
  return {
    mantissa: normMantissa,
    exponent: normExponent,
    special: SpecialValue.NONE,
    negativeZero: false,
  }
}

function isDigitString(s: string): boolean {
  for (let i = 0; i < s.length; i++) {
    if (s[i] < '0' || s[i] > '9') return false
  }
  return true
}

function isValidExponent(s: string): boolean {
  const start = s[0] === '-' || s[0] === '+' ? 1 : 0
  return s.length > start && isDigitString(apply(stringSlice, s, [start]))
}

export class BigDecimal {
  readonly _mantissa: bigint
  readonly _exponent: number
  readonly _special: SpecialValue
  readonly _negativeZero: boolean

  constructor(value: number | string | bigint) {
    if (typeof value === 'bigint') {
      const normalized = removeTrailingZeros(value, 0)
      this._mantissa = normalized[0]
      this._exponent = normalized[1]
      this._special = SpecialValue.NONE
      this._negativeZero = false
      return
    }

    if (typeof value === 'number') {
      if (isNaN(value)) {
        this._mantissa = 0n
        this._exponent = 0
        this._special = SpecialValue.NAN
        this._negativeZero = false
        return
      }
      if (value === Infinity) {
        this._mantissa = 0n
        this._exponent = 0
        this._special = SpecialValue.POSITIVE_INFINITY
        this._negativeZero = false
        return
      }
      if (value === -Infinity) {
        this._mantissa = 0n
        this._exponent = 0
        this._special = SpecialValue.NEGATIVE_INFINITY
        this._negativeZero = false
        return
      }
      if (value === 0) {
        this._mantissa = 0n
        this._exponent = 0
        this._special = SpecialValue.NONE
        // ECMA-402 §16.5.15 step 4.b preserves a Number's negative zero.
        // https://tc39.es/ecma402/#sec-tointlmathematicalvalue
        this._negativeZero = 1 / value === -Infinity
        return
      }
      if (isSafeInteger(value)) {
        const normalized = removeTrailingZeros(BigIntConstructor(value), 0)
        this._mantissa = normalized[0]
        this._exponent = normalized[1]
        this._special = SpecialValue.NONE
        this._negativeZero = false
        return
      }
      // Convert via string to preserve exact decimal representation
      value = StringConstructor(value)
    }

    const parsed = parseDecimalString(value)
    this._mantissa = parsed.mantissa
    this._exponent = parsed.exponent
    this._special = parsed.special
    this._negativeZero = parsed.negativeZero
  }

  // Private constructor for internal use
  private static _create(
    mantissa: bigint,
    exponent: number,
    special: SpecialValue,
    negativeZero: boolean
  ): BigDecimal {
    const bd = create(BigDecimal.prototype) as BigDecimal
    ;(bd as any)._mantissa = mantissa
    ;(bd as any)._exponent = exponent
    ;(bd as any)._special = special
    ;(bd as any)._negativeZero = negativeZero
    return bd
  }

  // Auto-coerce to BigDecimal for decimal.js compat
  private static _coerce(v: BigDecimal | number | string | bigint): BigDecimal {
    return v instanceof BigDecimal ? v : new BigDecimal(v)
  }

  // --- Arithmetic ---

  times(y: BigDecimal | number | string | bigint): BigDecimal {
    const other = BigDecimal._coerce(y)
    if (this._special || other._special) {
      return this._specialArith(other, 'times')
    }
    if (this._mantissa === 0n || other._mantissa === 0n) {
      const negZero = this._isSignNegative()
        ? !other._isSignNegative()
        : other._isSignNegative()
      return BigDecimal._create(0n, 0, SpecialValue.NONE, negZero)
    }
    const m = this._mantissa * other._mantissa
    const e = this._exponent + other._exponent
    const [nm, ne] = removeTrailingZeros(m, e)
    return BigDecimal._create(nm, ne, SpecialValue.NONE, false)
  }

  div(y: BigDecimal | number | string | bigint): BigDecimal {
    const other = BigDecimal._coerce(y)
    if (this._special || other._special) {
      return this._specialArith(other, 'div')
    }
    if (other._mantissa === 0n) {
      if (this._mantissa === 0n) {
        return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
      }
      const neg = this._isSignNegative() !== other._isSignNegative()
      return BigDecimal._create(
        0n,
        0,
        neg ? SpecialValue.NEGATIVE_INFINITY : SpecialValue.POSITIVE_INFINITY,
        false
      )
    }
    if (this._mantissa === 0n) {
      const negZero = this._isSignNegative() !== other._isSignNegative()
      return BigDecimal._create(0n, 0, SpecialValue.NONE, negZero)
    }
    const exponent = this._exponent - other._exponent
    const newExponent = exponent - DIV_PRECISION
    // Powers of ten only shift scale. Preserve legacy unsafe-exponent arithmetic.
    if (
      (other._mantissa === 1n || other._mantissa === -1n) &&
      isSafeInteger(exponent) &&
      isSafeInteger(newExponent)
    ) {
      return BigDecimal._create(
        other._mantissa === 1n ? this._mantissa : -this._mantissa,
        exponent === 0 ? 0 : exponent,
        SpecialValue.NONE,
        false
      )
    }
    // Scale numerator for precision
    const scaledNumerator = this._mantissa * bigintPow10(DIV_PRECISION)
    const quotient = scaledNumerator / other._mantissa
    const [nm, ne] = removeTrailingZeros(quotient, newExponent)
    return BigDecimal._create(nm, ne, SpecialValue.NONE, false)
  }

  plus(y: BigDecimal | number | string | bigint): BigDecimal {
    const other = BigDecimal._coerce(y)
    if (this._special || other._special) {
      return this._specialArith(other, 'plus')
    }
    if (this._mantissa === 0n && other._mantissa === 0n) {
      // -0 + -0 = -0, otherwise 0
      const negZero = this._negativeZero && other._negativeZero
      return BigDecimal._create(0n, 0, SpecialValue.NONE, negZero)
    }
    if (this._mantissa === 0n) return other
    if (other._mantissa === 0n) return this

    // Align exponents
    let m1 = this._mantissa
    let m2 = other._mantissa
    const e1 = this._exponent
    const e2 = other._exponent
    const minE = mathMin(e1, e2)
    if (e1 > minE) m1 *= bigintPow10(e1 - minE)
    if (e2 > minE) m2 *= bigintPow10(e2 - minE)

    const sum = m1 + m2
    if (sum === 0n) {
      return BigDecimal._create(0n, 0, SpecialValue.NONE, false)
    }
    const normalized = removeTrailingZeros(sum, minE)
    return BigDecimal._create(
      normalized[0],
      normalized[1],
      SpecialValue.NONE,
      false
    )
  }

  minus(y: BigDecimal | number | string | bigint): BigDecimal {
    return this.plus(BigDecimal._coerce(y).negated())
  }

  mod(y: BigDecimal | number | string | bigint): BigDecimal {
    const other = BigDecimal._coerce(y)
    if (this._special || other._special) {
      if (
        this._special === SpecialValue.NAN ||
        other._special === SpecialValue.NAN
      ) {
        return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
      }
      if (
        this._special === SpecialValue.POSITIVE_INFINITY ||
        this._special === SpecialValue.NEGATIVE_INFINITY
      ) {
        return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
      }
      if (
        other._special === SpecialValue.POSITIVE_INFINITY ||
        other._special === SpecialValue.NEGATIVE_INFINITY
      ) {
        return this
      }
    }
    if (other._mantissa === 0n) {
      return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
    }
    if (this._mantissa === 0n) {
      return this
    }

    // Align exponents
    let m1 = this._mantissa
    let m2 = other._mantissa
    const e1 = this._exponent
    const e2 = other._exponent
    const minE = mathMin(e1, e2)
    if (e1 > minE) m1 *= bigintPow10(e1 - minE)
    if (e2 > minE) m2 *= bigintPow10(e2 - minE)

    const remainder = m1 % m2
    if (remainder === 0n) {
      return BigDecimal._create(0n, 0, SpecialValue.NONE, false)
    }
    const [nm, ne] = removeTrailingZeros(remainder, minE)
    return BigDecimal._create(nm, ne, SpecialValue.NONE, false)
  }

  abs(): BigDecimal {
    if (this._special === SpecialValue.NAN) return this
    if (this._special === SpecialValue.NEGATIVE_INFINITY) {
      return BigDecimal._create(0n, 0, SpecialValue.POSITIVE_INFINITY, false)
    }
    return BigDecimal._create(
      bigintAbs(this._mantissa),
      this._exponent,
      this._special,
      false
    )
  }

  negated(): BigDecimal {
    if (this._special === SpecialValue.NAN) return this
    if (this._special === SpecialValue.POSITIVE_INFINITY) {
      return BigDecimal._create(0n, 0, SpecialValue.NEGATIVE_INFINITY, false)
    }
    if (this._special === SpecialValue.NEGATIVE_INFINITY) {
      return BigDecimal._create(0n, 0, SpecialValue.POSITIVE_INFINITY, false)
    }
    if (this._mantissa === 0n) {
      return BigDecimal._create(0n, 0, SpecialValue.NONE, !this._negativeZero)
    }
    return BigDecimal._create(
      -this._mantissa,
      this._exponent,
      SpecialValue.NONE,
      false
    )
  }

  pow(n: number): BigDecimal {
    if (this._special === SpecialValue.NAN) return this
    if (n === 0) return new BigDecimal(1)
    if (n < 0) {
      return new BigDecimal(1).div(this.pow(-n))
    }
    if (this._special === SpecialValue.POSITIVE_INFINITY) return this
    if (this._special === SpecialValue.NEGATIVE_INFINITY) {
      return n % 2 === 0
        ? BigDecimal._create(0n, 0, SpecialValue.POSITIVE_INFINITY, false)
        : this
    }
    if (this._mantissa === 0n) return new BigDecimal(0)
    const m = this._mantissa ** BigIntConstructor(n)
    const e = this._exponent * n
    const [nm, ne] = removeTrailingZeros(m, e)
    return BigDecimal._create(nm, ne, SpecialValue.NONE, false)
  }

  floor(): BigDecimal {
    if (this._special !== SpecialValue.NONE) return this
    if (this._mantissa === 0n) return this
    if (this._exponent >= 0) return this // already an integer

    const divisor = bigintPow10(-this._exponent)
    const m = this._mantissa
    let q = m / divisor

    // Floor: round toward -infinity
    // For negative numbers with remainder, subtract 1
    if (m < 0n && m % divisor !== 0n) {
      q -= 1n
    }

    if (q === 0n) {
      // Check if we should return -0
      const negZero = this._mantissa < 0n
      return BigDecimal._create(0n, 0, SpecialValue.NONE, negZero)
    }
    const [nm, ne] = removeTrailingZeros(q, 0)
    return BigDecimal._create(nm, ne, SpecialValue.NONE, false)
  }

  ceil(): BigDecimal {
    if (this._special !== SpecialValue.NONE) return this
    if (this._mantissa === 0n) return this
    if (this._exponent >= 0) return this // already an integer

    const divisor = bigintPow10(-this._exponent)
    const m = this._mantissa
    let q = m / divisor

    // Ceil: round toward +infinity
    // For positive numbers with remainder, add 1
    if (m > 0n && m % divisor !== 0n) {
      q += 1n
    }

    if (q === 0n) {
      return BigDecimal._create(0n, 0, SpecialValue.NONE, false)
    }
    const [nm, ne] = removeTrailingZeros(q, 0)
    return BigDecimal._create(nm, ne, SpecialValue.NONE, false)
  }

  log(base: number): BigDecimal {
    if (this._special === SpecialValue.NAN) return this
    if (this._special === SpecialValue.NEGATIVE_INFINITY) {
      return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
    }
    if (this._special === SpecialValue.POSITIVE_INFINITY) {
      return BigDecimal._create(0n, 0, SpecialValue.POSITIVE_INFINITY, false)
    }
    if (this._mantissa < 0n) {
      return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
    }
    if (this._mantissa === 0n) {
      return BigDecimal._create(0n, 0, SpecialValue.NEGATIVE_INFINITY, false)
    }

    if (base === 10) {
      return this._log10()
    }

    // General case: log_b(x) = log10(x) / log10(b)
    const log10x = this._log10()
    const log10b = new BigDecimal(mathLog10(base))
    return log10x.div(log10b)
  }

  private _log10(): BigDecimal {
    // log10(mantissa * 10^exponent) = log10(mantissa) + exponent
    const absMantissa = bigintAbs(this._mantissa)
    const digits = digitCount(absMantissa)
    // integerPart = digits - 1 + exponent (this is floor(log10(x)) for exact powers)

    // For high precision: compute log10 of the mantissa
    // Normalize mantissa to [1, 10) by dividing by 10^(digits-1)
    // Then log10(mantissa) = (digits-1) + log10(normalized)
    // Total = (digits-1) + log10(normalized) + exponent

    // Get the leading ~17 significant digits for Math.log10
    // Use log laws: log10(leading × 10^shift) = log10(leading) + shift
    // This avoids Math.pow(10, shift) overflow for shift > 308
    let log10Mantissa: number
    if (digits <= 17) {
      log10Mantissa = mathLog10(NumberConstructor(absMantissa))
    } else {
      const shift = digits - 17
      const leading = absMantissa / bigintPow10(shift)
      log10Mantissa = mathLog10(NumberConstructor(leading)) + shift
    }

    // Total log10 = log10(mantissa) + exponent
    const totalLog10 = log10Mantissa + this._exponent

    // Convert to BigDecimal with ~18 digits of precision
    // We use String conversion to preserve precision
    return new BigDecimal(totalLog10)
  }

  // --- Comparison ---

  eq(y: BigDecimal | number | string | bigint): boolean {
    const other = BigDecimal._coerce(y)
    if (
      this._special === SpecialValue.NAN ||
      other._special === SpecialValue.NAN
    )
      return false
    if (this._special !== other._special) return false
    if (this._special !== SpecialValue.NONE) return true // both same special
    if (this._mantissa === 0n && other._mantissa === 0n) return true // 0 == -0
    return (
      this._mantissa === other._mantissa && this._exponent === other._exponent
    )
  }

  private _compareTo(other: BigDecimal): number {
    // Returns -1, 0, 1
    if (
      this._special === SpecialValue.NAN ||
      other._special === SpecialValue.NAN
    ) {
      return NaN
    }

    // Handle infinities
    if (this._special === SpecialValue.POSITIVE_INFINITY) {
      return other._special === SpecialValue.POSITIVE_INFINITY ? 0 : 1
    }
    if (this._special === SpecialValue.NEGATIVE_INFINITY) {
      return other._special === SpecialValue.NEGATIVE_INFINITY ? 0 : -1
    }
    if (other._special === SpecialValue.POSITIVE_INFINITY) return -1
    if (other._special === SpecialValue.NEGATIVE_INFINITY) return 1

    // Both finite - treat zeros as equal regardless of sign
    const thisZero = this._mantissa === 0n
    const otherZero = other._mantissa === 0n
    if (thisZero && otherZero) return 0
    if (thisZero) return other._mantissa > 0n ? -1 : 1
    if (otherZero) return this._mantissa > 0n ? 1 : -1

    // Different signs
    const thisNeg = this._mantissa < 0n
    const otherNeg = other._mantissa < 0n
    if (thisNeg !== otherNeg) return thisNeg ? -1 : 1

    // Same sign - align exponents and compare
    let m1 = this._mantissa
    let m2 = other._mantissa
    const e1 = this._exponent
    const e2 = other._exponent
    const minE = mathMin(e1, e2)
    if (e1 > minE) m1 *= bigintPow10(e1 - minE)
    if (e2 > minE) m2 *= bigintPow10(e2 - minE)

    if (m1 < m2) return -1
    if (m1 > m2) return 1
    return 0
  }

  lessThan(y: BigDecimal | number | string | bigint): boolean {
    const c = this._compareTo(BigDecimal._coerce(y))
    return c === -1
  }

  greaterThan(y: BigDecimal | number | string | bigint): boolean {
    const c = this._compareTo(BigDecimal._coerce(y))
    return c === 1
  }

  lessThanOrEqualTo(y: BigDecimal | number | string | bigint): boolean {
    const c = this._compareTo(BigDecimal._coerce(y))
    return c === 0 || c === -1
  }

  greaterThanOrEqualTo(y: BigDecimal | number | string | bigint): boolean {
    const c = this._compareTo(BigDecimal._coerce(y))
    return c === 0 || c === 1
  }

  // --- Queries ---

  isZero(): boolean {
    return this._special === SpecialValue.NONE && this._mantissa === 0n
  }

  isNaN(): boolean {
    return this._special === SpecialValue.NAN
  }

  isFinite(): boolean {
    return this._special === SpecialValue.NONE
  }

  isNegative(): boolean {
    if (this._special === SpecialValue.NAN) return false
    if (this._special === SpecialValue.NEGATIVE_INFINITY) return true
    if (this._special === SpecialValue.POSITIVE_INFINITY) return false
    if (this._mantissa === 0n) return this._negativeZero
    return this._mantissa < 0n
  }

  isPositive(): boolean {
    if (this._special === SpecialValue.NAN) return false
    if (this._special === SpecialValue.POSITIVE_INFINITY) return true
    if (this._special === SpecialValue.NEGATIVE_INFINITY) return false
    if (this._mantissa === 0n) return !this._negativeZero
    return this._mantissa > 0n
  }

  isInteger(): boolean {
    if (this._special !== SpecialValue.NONE) return false
    if (this._mantissa === 0n) return true
    return this._exponent >= 0
  }

  // --- Conversion ---

  toJSON(): string {
    return this.toString()
  }

  toNumber(): number {
    if (this._special === SpecialValue.NAN) return NaN
    if (this._special === SpecialValue.POSITIVE_INFINITY) return Infinity
    if (this._special === SpecialValue.NEGATIVE_INFINITY) return -Infinity
    if (this._mantissa === 0n) return this._negativeZero ? -0 : 0
    if (this._exponent === 0) return NumberConstructor(this._mantissa)
    return NumberConstructor(this.toString())
  }

  toString(): string {
    if (this._special === SpecialValue.NAN) return 'NaN'
    if (this._special === SpecialValue.POSITIVE_INFINITY) return 'Infinity'
    if (this._special === SpecialValue.NEGATIVE_INFINITY) return '-Infinity'
    if (this._mantissa === 0n) return '0'

    const negative = this._mantissa < 0n
    const absStr = `${bigintAbs(this._mantissa)}`
    const prefix = negative ? '-' : ''

    if (this._exponent === 0) {
      return prefix + absStr
    }

    if (this._exponent > 0) {
      // Append zeros
      return prefix + absStr + apply(stringRepeat, '0', [this._exponent])
    }

    // Negative exponent: insert decimal point
    const decimalPlaces = -this._exponent
    if (decimalPlaces < absStr.length) {
      const split = absStr.length - decimalPlaces
      const intPart = apply(stringSlice, absStr, [0, split])
      const fracPart = apply(stringSlice, absStr, [split])
      return prefix + intPart + '.' + fracPart
    } else {
      // Need leading zeros: 0.000...digits
      const leadingZeros = decimalPlaces - absStr.length
      return prefix + '0.' + apply(stringRepeat, '0', [leadingZeros]) + absStr
    }
  }

  // --- Static ---

  static pow(base: number | BigDecimal, exp: number | BigDecimal): BigDecimal {
    const n = typeof exp === 'number' ? exp : exp.toNumber()
    if (typeof base === 'number' && base === 10) {
      // Trivial: 10^n = mantissa=1, exponent=n
      return BigDecimal._create(1n, n, SpecialValue.NONE, false)
    }
    const bd = base instanceof BigDecimal ? base : new BigDecimal(base)
    return bd.pow(n)
  }

  static set(_config: Record<string, unknown>): void {
    // No-op: only used for { toExpPos: 100 } in ecma402-abstract
  }

  // --- Internal helpers ---

  private _isSignNegative(): boolean {
    if (this._special === SpecialValue.NEGATIVE_INFINITY) return true
    if (this._mantissa < 0n) return true
    if (this._mantissa === 0n) return this._negativeZero
    return false
  }

  private _specialArith(
    other: BigDecimal,
    op: 'times' | 'div' | 'plus'
  ): BigDecimal {
    const a = this._special
    const b = other._special

    // NaN propagates
    if (a === SpecialValue.NAN || b === SpecialValue.NAN) {
      return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
    }

    const aNeg = this._isSignNegative()
    const bNeg = other._isSignNegative()
    const aInf =
      a === SpecialValue.POSITIVE_INFINITY ||
      a === SpecialValue.NEGATIVE_INFINITY
    const bInf =
      b === SpecialValue.POSITIVE_INFINITY ||
      b === SpecialValue.NEGATIVE_INFINITY

    if (op === 'times') {
      if (aInf || bInf) {
        if (
          (aInf && other._mantissa === 0n && !bInf) ||
          (bInf && this._mantissa === 0n && !aInf)
        ) {
          return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
        }
        const neg = aNeg !== bNeg
        return BigDecimal._create(
          0n,
          0,
          neg ? SpecialValue.NEGATIVE_INFINITY : SpecialValue.POSITIVE_INFINITY,
          false
        )
      }
    }

    if (op === 'div') {
      if (aInf && bInf) {
        return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
      }
      if (aInf) {
        const neg = aNeg !== bNeg
        return BigDecimal._create(
          0n,
          0,
          neg ? SpecialValue.NEGATIVE_INFINITY : SpecialValue.POSITIVE_INFINITY,
          false
        )
      }
      if (bInf) {
        const negZero = aNeg !== bNeg
        return BigDecimal._create(0n, 0, SpecialValue.NONE, negZero)
      }
    }

    if (op === 'plus') {
      if (aInf && bInf) {
        if (aNeg !== bNeg) {
          return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
        }
        return this
      }
      if (aInf) return this
      if (bInf) return other
    }

    // One is special (infinity), one is finite - shouldn't reach here for plus
    // but handle edge cases
    return BigDecimal._create(0n, 0, SpecialValue.NAN, false)
  }
}

// Alias for drop-in decimal.js compatibility
export {BigDecimal as Decimal}
export default BigDecimal
