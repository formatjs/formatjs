import {type NumberFormatOptions} from '#packages/ecma402-abstract/types/number.js'
import {
  type ExtendedNumberFormatOptions,
  isArgumentElement,
  isDateElement,
  isDateTimeSkeleton,
  isLiteralElement,
  isNumberElement,
  isNumberSkeleton,
  isPluralElement,
  isPoundElement,
  isSelectElement,
  isTagElement,
  isTimeElement,
  type MessageFormatElement,
} from '@formatjs/icu-messageformat-parser'
import {
  ErrorCode,
  FormatError,
  InvalidValueError,
  InvalidValueTypeError,
  MissingValueError,
} from '#packages/intl-messageformat/error.js'

declare global {
  namespace FormatjsIntl {
    interface Message {}
    interface IntlConfig {}
    interface Formats {}
  }
}

type Format<Source = string> = Source extends keyof FormatjsIntl.Formats
  ? FormatjsIntl.Formats[Source]
  : string

export interface Formats {
  number: Record<Format<'number'>, NumberFormatOptions>
  date: Record<Format<'date'>, Intl.DateTimeFormatOptions>
  time: Record<Format<'time'>, Intl.DateTimeFormatOptions>
}

export interface FormatterCache {
  number: Record<string, NumberFormatOptions>
  dateTime: Record<string, Intl.DateTimeFormat>
  pluralRules: Record<string, Intl.PluralRules>
}

export interface Formatters {
  getNumberFormat(
    locals?: string | string[],
    opts?: NumberFormatOptions
  ): Intl.NumberFormat
  getDateTimeFormat(
    ...args: ConstructorParameters<typeof Intl.DateTimeFormat>
  ): Intl.DateTimeFormat
  getPluralRules(
    ...args: ConstructorParameters<typeof Intl.PluralRules>
  ): Intl.PluralRules
}

export enum PART_TYPE {
  literal,
  object,
}

export interface LiteralPart {
  type: PART_TYPE.literal
  value: string
}

export interface ObjectPart<T = any> {
  type: PART_TYPE.object
  value: T
}

export type MessageFormatPart<T> = LiteralPart | ObjectPart<T>

export type PrimitiveType =
  | string
  | number
  | bigint
  | boolean
  | null
  | undefined
  | Date

function mergeLiteral<T>(
  parts: MessageFormatPart<T>[]
): MessageFormatPart<T>[] {
  if (parts.length < 2) {
    return parts
  }
  return parts.reduce((all, part) => {
    const lastPart = all[all.length - 1]
    if (
      !lastPart ||
      lastPart.type !== PART_TYPE.literal ||
      part.type !== PART_TYPE.literal
    ) {
      all.push(part)
    } else {
      lastPart.value += part.value
    }
    return all
  }, [] as MessageFormatPart<T>[])
}

export function isFormatXMLElementFn<T>(
  el: PrimitiveType | T | FormatXMLElementFn<T>
): el is FormatXMLElementFn<T> {
  return typeof el === 'function'
}

// ES2026 lets `Intl.PluralRules#select` take a bigint, but current engines such
// as Node still throw a TypeError, so convert to a number first. CLDR integer
// rules depend only on the magnitude's trailing digits and whether it is small,
// so a large bigint keeps its last 15 digits below a leading 1 that stays exact.
function toPluralOperand(value: number | bigint): number {
  if (typeof value === 'number') {
    return value
  }
  const zero = BigInt(0)
  const abs = value < zero ? -value : value
  if (abs <= BigInt(Number.MAX_SAFE_INTEGER)) {
    return Number(value)
  }
  const modulus = BigInt(1e15)
  return Number(modulus + (abs % modulus))
}

// The formats carry the configured time zone. Dates and times without a named
// format have to take it from there.
function withTimeZone(
  formats: Record<string, Intl.DateTimeFormatOptions>,
  options?: Intl.DateTimeFormatOptions
): Intl.DateTimeFormatOptions | undefined {
  const timeZone = formats.medium?.timeZone
  return timeZone ? {timeZone, ...options} : options
}

// TODO(skeleton): add skeleton support
export function formatToParts<T>(
  els: MessageFormatElement[],
  locales: string | string[],
  formatters: Formatters,
  formats: Formats,
  values?: Record<string, PrimitiveType | T | FormatXMLElementFn<T>>,
  currentPluralValue?: number | bigint,
  // For debugging
  originalMessage?: string
): MessageFormatPart<T>[] {
  // Hot path for straight simple msg translations
  if (els.length === 1 && isLiteralElement(els[0])) {
    return [
      {
        type: PART_TYPE.literal,
        value: els[0].value,
      },
    ]
  }
  const result: MessageFormatPart<T>[] = []
  for (const el of els) {
    // Exit early for string parts.
    if (isLiteralElement(el)) {
      result.push({
        type: PART_TYPE.literal,
        value: el.value,
      })
      continue
    }
    // TODO: should this part be literal type?
    // Replace `#` in plural rules with the actual numeric value.
    if (isPoundElement(el)) {
      if (
        typeof currentPluralValue === 'number' ||
        typeof currentPluralValue === 'bigint'
      ) {
        result.push({
          type: PART_TYPE.literal,
          value: formatters.getNumberFormat(locales).format(currentPluralValue),
        })
      }
      continue
    }

    const {value: varName} = el

    // Enforce that all required values are provided by the caller.
    if (!(values && varName in values)) {
      throw new MissingValueError(varName, originalMessage)
    }

    let value = values[varName]
    if (isArgumentElement(el)) {
      if (
        !value ||
        typeof value === 'string' ||
        typeof value === 'number' ||
        typeof value === 'bigint'
      ) {
        value =
          typeof value === 'string' ||
          typeof value === 'number' ||
          typeof value === 'bigint'
            ? String(value)
            : ''
      }
      result.push({
        type: typeof value === 'string' ? PART_TYPE.literal : PART_TYPE.object,
        value,
      } as ObjectPart<T>)
      continue
    }

    // Recursively format plural and select parts' option — which can be a
    // nested pattern structure. The choosing of the option to use is
    // abstracted-by and delegated-to the part helper object.
    if (isDateElement(el)) {
      const style =
        typeof el.style === 'string'
          ? formats.date[el.style]
          : isDateTimeSkeleton(el.style)
            ? withTimeZone(formats.date, el.style.parsedOptions)
            : withTimeZone(formats.date)
      result.push({
        type: PART_TYPE.literal,
        value: formatters
          .getDateTimeFormat(locales, style)
          .format(value as number),
      })
      continue
    }
    if (isTimeElement(el)) {
      const style =
        typeof el.style === 'string'
          ? formats.time[el.style]
          : isDateTimeSkeleton(el.style)
            ? withTimeZone(formats.time, el.style.parsedOptions)
            : formats.time.medium
      result.push({
        type: PART_TYPE.literal,
        value: formatters
          .getDateTimeFormat(locales, style)
          .format(value as number),
      })
      continue
    }
    if (isNumberElement(el)) {
      const style =
        typeof el.style === 'string'
          ? formats.number[el.style]
          : isNumberSkeleton(el.style)
            ? el.style.parsedOptions
            : undefined

      const scale = style && (style as ExtendedNumberFormatOptions).scale
      if (scale !== undefined) {
        // Handle bigint scale multiplication
        // BigInt can only be multiplied by BigInt
        if (typeof value === 'bigint') {
          // Check if scale is a safe integer that can be converted to BigInt
          if (!Number.isInteger(scale)) {
            throw new TypeError(
              `Cannot apply fractional scale ${scale} to bigint value. Scale must be an integer when formatting bigint.`
            )
          }
          value = value * BigInt(scale)
        } else {
          value = (value as number) * scale
        }
      }
      result.push({
        type: PART_TYPE.literal,
        value: formatters
          .getNumberFormat(locales, style)
          .format(value as number | bigint),
      })
      continue
    }
    if (isTagElement(el)) {
      const {children, value} = el
      const formatFn = values[value]
      if (!isFormatXMLElementFn<T>(formatFn)) {
        throw new InvalidValueTypeError(value, 'function', originalMessage)
      }
      const parts = formatToParts<T>(
        children,
        locales,
        formatters,
        formats,
        values,
        currentPluralValue
      )
      let chunks = formatFn(parts.map(p => p.value))
      if (!Array.isArray(chunks)) {
        chunks = [chunks]
      }
      result.push(
        ...chunks.map((c): MessageFormatPart<T> => {
          return {
            type: typeof c === 'string' ? PART_TYPE.literal : PART_TYPE.object,
            value: c,
          } as MessageFormatPart<T>
        })
      )
    }
    if (isSelectElement(el)) {
      // GH #4490: Use hasOwnProperty to avoid prototype chain issues with keys like "constructor"
      const key = value as string
      const opt =
        (Object.prototype.hasOwnProperty.call(el.options, key)
          ? el.options[key]
          : undefined) || el.options.other
      if (!opt) {
        throw new InvalidValueError(
          el.value,
          value,
          Object.keys(el.options),
          originalMessage
        )
      }
      result.push(
        ...formatToParts(opt.value, locales, formatters, formats, values)
      )
      continue
    }
    if (isPluralElement(el)) {
      // Subtract in bigint so `#` keeps every digit of a large value.
      const pluralValue =
        typeof value === 'bigint'
          ? value - BigInt(el.offset || 0)
          : (value as number) - (el.offset || 0)
      // GH #4490: Use hasOwnProperty to avoid prototype chain issues
      const exactKey = `=${value}`
      let opt = Object.prototype.hasOwnProperty.call(el.options, exactKey)
        ? el.options[exactKey]
        : undefined
      if (!opt) {
        if (!Intl.PluralRules) {
          throw new FormatError(
            `Intl.PluralRules is not available in this environment.
Try polyfilling it using "@formatjs/intl-pluralrules"
`,
            ErrorCode.MISSING_INTL_API,
            originalMessage
          )
        }
        const rule = formatters
          .getPluralRules(locales, {type: el.pluralType})
          .select(toPluralOperand(pluralValue))
        opt =
          (Object.prototype.hasOwnProperty.call(el.options, rule)
            ? el.options[rule]
            : undefined) || el.options.other
      }
      if (!opt) {
        throw new InvalidValueError(
          el.value,
          value,
          Object.keys(el.options),
          originalMessage
        )
      }
      result.push(
        ...formatToParts(
          opt.value,
          locales,
          formatters,
          formats,
          values,
          pluralValue
        )
      )
      continue
    }
  }
  return mergeLiteral(result)
}

export type FormatXMLElementFn<T, R = string | T | (string | T)[]> = (
  parts: Array<string | T>
) => R
