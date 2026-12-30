import {
  parseDateTimeSkeleton,
  parseNumberSkeleton,
} from '#packages/icu-skeleton-parser/index.js'
import {parseNumberSkeletonFromString} from '#packages/icu-skeleton-parser/number.js'
import {test, expect} from 'vitest'

const dateTimeSkeletonResults = {
  "yyyy.MM.dd G 'at' HH:mm:ss zzzz": {
    day: '2-digit',
    era: 'short',
    hour: '2-digit',
    hourCycle: 'h23',
    minute: '2-digit',
    month: '2-digit',
    second: '2-digit',
    timeZoneName: 'long',
    year: 'numeric',
  },
  "EEE, MMM d, ''yy": {
    day: 'numeric',
    month: 'short',
    weekday: 'short',
    year: '2-digit',
  },
  'EEEE, d MMMM yyyy': {
    day: 'numeric',
    month: 'long',
    weekday: 'long',
    year: 'numeric',
  },
  'h:mm a': {
    hour: 'numeric',
    hour12: true,
    hourCycle: 'h12',
    minute: '2-digit',
  },
  eee: {
    weekday: 'short',
  },
  eeee: {
    weekday: 'long',
  },
  eeeee: {
    weekday: 'narrow',
  },
  eeeeee: {
    weekday: 'short',
  },
  ccc: {
    weekday: 'short',
  },
  cccc: {
    weekday: 'long',
  },
  ccccc: {
    weekday: 'narrow',
  },
  cccccc: {
    weekday: 'short',
  },
  EEEEEE: {
    weekday: 'short',
  },
  b: {
    dayPeriod: 'short',
  },
  bbb: {
    dayPeriod: 'short',
  },
  bbbb: {
    dayPeriod: 'long',
  },
  bbbbb: {
    dayPeriod: 'narrow',
  },
  B: {
    dayPeriod: 'short',
  },
  BBB: {
    dayPeriod: 'short',
  },
  BBBB: {
    dayPeriod: 'long',
  },
  BBBBB: {
    dayPeriod: 'narrow',
  },
  S: {
    fractionalSecondDigits: 1,
  },
  SS: {
    fractionalSecondDigits: 2,
  },
  SSS: {
    fractionalSecondDigits: 3,
  },
  'HH:mm:ss.SSS': {
    hour: '2-digit',
    hourCycle: 'h23',
    minute: '2-digit',
    second: '2-digit',
    fractionalSecondDigits: 3,
  },
  jmm: {
    hour: 'numeric',
    minute: '2-digit',
  },
  jjmm: {
    hour: '2-digit',
    minute: '2-digit',
  },
  Cmm: {
    hour: 'numeric',
    minute: '2-digit',
  },
  Jmm: {
    hour: 'numeric',
    hourCycle: 'h23',
    minute: '2-digit',
  },
  O: {
    timeZoneName: 'shortOffset',
  },
  OOOO: {
    timeZoneName: 'longOffset',
  },
  v: {
    timeZoneName: 'shortGeneric',
  },
  vvvv: {
    timeZoneName: 'longGeneric',
  },
  '': {},
}

test.each(Object.entries(dateTimeSkeletonResults))(
  'case: %s',
  (skeleton, expected) => {
    expect(parseDateTimeSkeleton(skeleton)).toEqual(expected)
  }
)

test.each(['e', 'ee', 'c', 'cc', 'SSSS', 'A', 'OO', 'OOO', 'vv', 'vvv', 'Z'])(
  '[parseDateTimeSkeleton] invalid case: %s',
  skeleton => {
    expect(() => parseDateTimeSkeleton(skeleton)).toThrow(RangeError)
  }
)

const numberSkeletonResults = {
  'unit/fluid-ounce': {style: 'unit', unit: 'fluid-ounce'},
  'unit/kilometer-per-hour': {style: 'unit', unit: 'kilometer-per-hour'},
  'unit/meter-per-second': {style: 'unit', unit: 'meter-per-second'},
  'unit/meter': {style: 'unit', unit: 'meter'},
  'measure-unit/volume-fluid-ounce': {style: 'unit', unit: 'fluid-ounce'},
  'measure-unit/speed-kilometer-per-hour': {
    style: 'unit',
    unit: 'kilometer-per-hour',
  },
  'measure-unit/length-meter per-measure-unit': {
    style: 'unit',
    unit: 'meter',
  },
  'measure-unit/length-meter per-measure-unit/duration-': {
    style: 'unit',
    unit: 'meter',
  },
  'measure-unit/length- per-measure-unit/duration-second': {
    style: 'unit',
    unit: '',
  },
  'measure-unit/length-meter per-measure-unit/duration-second': {
    style: 'unit',
    unit: 'meter-per-second',
  },
  'per-measure-unit/duration-hour unit-width-full-name measure-unit/length-kilometer':
    {
      currencyDisplay: 'name',
      style: 'unit',
      unit: 'kilometer-per-hour',
      unitDisplay: 'long',
    },
  'percent .##': {
    maximumFractionDigits: 2,
    style: 'percent',
  },
  '.##': {
    maximumFractionDigits: 2,
  },
  '.##/w': {
    maximumFractionDigits: 2,
    trailingZeroDisplay: 'stripIfInteger',
  },
  '.': {
    maximumFractionDigits: 0,
  },
  '% .##': {
    maximumFractionDigits: 2,
    style: 'percent',
  },
  '.##/@##r': {
    maximumFractionDigits: 2,
    maximumSignificantDigits: 3,
    minimumSignificantDigits: 1,
    roundingPriority: 'morePrecision',
  },
  '.##/@##s': {
    maximumFractionDigits: 2,
    maximumSignificantDigits: 3,
    minimumSignificantDigits: 1,
    roundingPriority: 'lessPrecision',
  },
  '@ rounding-mode-floor': {
    maximumSignificantDigits: 1,
    minimumSignificantDigits: 1,
    roundingMode: 'floor',
  },
  'percent .000*': {
    minimumFractionDigits: 3,
    style: 'percent',
  },
  '@@@+': {
    minimumSignificantDigits: 3,
  },
  '@@@*': {
    minimumSignificantDigits: 3,
  },
  '@@@*r': {
    minimumSignificantDigits: 3,
    roundingPriority: 'morePrecision',
  },
  '@@@*s': {
    minimumSignificantDigits: 3,
    roundingPriority: 'lessPrecision',
  },
  '.00/@@@*r': {
    maximumFractionDigits: 2,
    minimumFractionDigits: 2,
    minimumSignificantDigits: 3,
    roundingPriority: 'morePrecision',
  },
  '.00/@@@*s': {
    maximumFractionDigits: 2,
    minimumFractionDigits: 2,
    minimumSignificantDigits: 3,
    roundingPriority: 'lessPrecision',
  },
  'currency/USD @@*': {
    currency: 'USD',
    minimumSignificantDigits: 2,
    style: 'currency',
  },
  'percent .0###': {
    maximumFractionDigits: 4,
    minimumFractionDigits: 1,
    style: 'percent',
  },
  'percent .00/@##': {
    maximumFractionDigits: 2,
    maximumSignificantDigits: 3,
    minimumFractionDigits: 2,
    minimumSignificantDigits: 1,
    style: 'percent',
  },
  'percent .00/@@@': {
    maximumFractionDigits: 2,
    maximumSignificantDigits: 3,
    minimumFractionDigits: 2,
    minimumSignificantDigits: 3,
    style: 'percent',
  },
  'percent .00/@@@@*': {
    maximumFractionDigits: 2,
    minimumFractionDigits: 2,
    minimumSignificantDigits: 4,
    style: 'percent',
  },
  'percent scale/0.01': {
    scale: 0.01,
    style: 'percent',
  },
  'currency/CAD .': {
    currency: 'CAD',
    maximumFractionDigits: 0,
    style: 'currency',
  },
  '.00/w currency/CAD': {
    currency: 'CAD',
    maximumFractionDigits: 2,
    minimumFractionDigits: 2,
    style: 'currency',
    trailingZeroDisplay: 'stripIfInteger',
  },
  'currency/GBP .0*/@@@': {
    currency: 'GBP',
    maximumSignificantDigits: 3,
    minimumFractionDigits: 1,
    minimumSignificantDigits: 3,
    style: 'currency',
  },
  'currency/GBP .00##/@@@': {
    currency: 'GBP',
    maximumFractionDigits: 4,
    maximumSignificantDigits: 3,
    minimumFractionDigits: 2,
    minimumSignificantDigits: 3,
    style: 'currency',
  },
  'currency/GBP .00##/@@@ unit-width-full-name': {
    currency: 'GBP',
    currencyDisplay: 'name',
    maximumFractionDigits: 4,
    maximumSignificantDigits: 3,
    minimumFractionDigits: 2,
    minimumSignificantDigits: 3,
    style: 'currency',
    unitDisplay: 'long',
  },
  'currency/SEK unit-width-short': {
    currency: 'SEK',
    currencyDisplay: 'symbol',
    style: 'currency',
    unitDisplay: 'short',
  },
  'currency/SEK unit-width-iso-code': {
    currency: 'SEK',
    currencyDisplay: 'code',
    style: 'currency',
  },
  'measure-unit/length-meter .00##/@@@': {
    maximumFractionDigits: 4,
    maximumSignificantDigits: 3,
    minimumFractionDigits: 2,
    minimumSignificantDigits: 3,
    style: 'unit',
    unit: 'meter',
  },
  'measure-unit/length-meter .00##/@@@ unit-width-full-name': {
    currencyDisplay: 'name',
    maximumFractionDigits: 4,
    maximumSignificantDigits: 3,
    minimumFractionDigits: 2,
    minimumSignificantDigits: 3,
    style: 'unit',
    unit: 'meter',
    unitDisplay: 'long',
  },
  'compact-short': {
    compactDisplay: 'short',
    notation: 'compact',
  },
  'compact-long': {
    compactDisplay: 'long',
    notation: 'compact',
  },
  scientific: {
    notation: 'scientific',
  },
  'scientific/sign-always': {
    notation: 'scientific',
    signDisplay: 'always',
  },
  'scientific/+ee/sign-always': {
    notation: 'scientific',
    signDisplay: 'always',
  },
  engineering: {
    notation: 'engineering',
  },
  'engineering/sign-except-zero': {
    notation: 'engineering',
    signDisplay: 'exceptZero',
  },
  'notation-simple': {
    notation: 'standard',
  },
  'sign-auto': {
    signDisplay: 'auto',
  },
  'sign-always': {
    signDisplay: 'always',
  },
  '+!': {
    signDisplay: 'always',
  },
  'sign-never': {
    signDisplay: 'never',
  },
  '+_': {
    signDisplay: 'never',
  },
  'sign-accounting': {
    currencySign: 'accounting',
  },
  '()': {
    currencySign: 'accounting',
  },
  'sign-accounting-always': {
    currencySign: 'accounting',
    signDisplay: 'always',
  },
  '()!': {
    currencySign: 'accounting',
    signDisplay: 'always',
  },
  'sign-except-zero': {
    signDisplay: 'exceptZero',
  },
  '+?': {
    signDisplay: 'exceptZero',
  },
  'sign-accounting-except-zero': {
    currencySign: 'accounting',
    signDisplay: 'exceptZero',
  },
  '()?': {
    currencySign: 'accounting',
    signDisplay: 'exceptZero',
  },
  'sign-negative': {
    signDisplay: 'negative',
  },
  '+-': {
    signDisplay: 'negative',
  },
  'sign-accounting-negative': {
    currencySign: 'accounting',
    signDisplay: 'negative',
  },
  '()-': {
    currencySign: 'accounting',
    signDisplay: 'negative',
  },
  'group-min2': {
    useGrouping: 'min2',
  },
  ',?': {
    useGrouping: 'min2',
  },
  'group-auto': {
    useGrouping: 'auto',
  },
  'compact-short group-auto': {
    compactDisplay: 'short',
    notation: 'compact',
    useGrouping: 'auto',
  },
  'group-on-aligned': {
    useGrouping: 'always',
  },
  ',!': {
    useGrouping: 'always',
  },
  'base-unit': {
    style: 'decimal',
  },
  latin: {
    numberingSystem: 'latn',
  },
  'numbering-system/arab': {
    numberingSystem: 'arab',
  },
  'numbering-system/deva': {
    numberingSystem: 'deva',
  },
  'precision-increment/0.05': {
    roundingIncrement: 5,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  },
  'precision-increment/0.50': {
    roundingIncrement: 50,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  },
  'precision-increment/5': {
    roundingIncrement: 5,
    minimumFractionDigits: 0,
    maximumFractionDigits: 0,
  },
  'precision-increment/0.25': {
    roundingIncrement: 25,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  },
  'precision-increment/0.01': {
    roundingIncrement: 1,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  },
  'precision-increment/5.00': {
    roundingIncrement: 500,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  },
  'precision-increment/5000': {
    roundingIncrement: 5000,
    minimumFractionDigits: 0,
    maximumFractionDigits: 0,
  },
  'precision-increment/0.05/w': {
    roundingIncrement: 5,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
    trailingZeroDisplay: 'stripIfInteger',
  },
  'rounding-mode-half-ceiling': {
    roundingMode: 'halfCeil',
  },
  'rounding-mode-half-floor': {
    roundingMode: 'halfFloor',
  },
  'precision-integer/w': {
    maximumFractionDigits: 0,
    trailingZeroDisplay: 'stripIfInteger',
  },
  './w': {
    maximumFractionDigits: 0,
    trailingZeroDisplay: 'stripIfInteger',
  },
  '@@/w': {
    minimumSignificantDigits: 2,
    maximumSignificantDigits: 2,
    trailingZeroDisplay: 'stripIfInteger',
  },
  '@@*/w': {
    minimumSignificantDigits: 2,
    trailingZeroDisplay: 'stripIfInteger',
  },
  '@@##/w': {
    minimumSignificantDigits: 2,
    maximumSignificantDigits: 4,
    trailingZeroDisplay: 'stripIfInteger',
  },
  '.00/@@r/w': {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
    minimumSignificantDigits: 2,
    maximumSignificantDigits: 2,
    roundingPriority: 'morePrecision',
    trailingZeroDisplay: 'stripIfInteger',
  },
  '.00/@@s/w': {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
    minimumSignificantDigits: 2,
    maximumSignificantDigits: 2,
    roundingPriority: 'lessPrecision',
    trailingZeroDisplay: 'stripIfInteger',
  },
  'precision-unlimited': {
    minimumFractionDigits: 0,
    maximumFractionDigits: 100,
  },
  '.*': {
    minimumFractionDigits: 0,
    maximumFractionDigits: 100,
  },
  'precision-unlimited/w': {
    minimumFractionDigits: 0,
    maximumFractionDigits: 100,
    trailingZeroDisplay: 'stripIfInteger',
  },
  '.*/w': {
    minimumFractionDigits: 0,
    maximumFractionDigits: 100,
    trailingZeroDisplay: 'stripIfInteger',
  },
  'precision-currency-standard': {},
  'currency/USD precision-currency-standard': {
    style: 'currency',
    currency: 'USD',
  },
  'currency/USD precision-currency-standard/w': {
    style: 'currency',
    currency: 'USD',
    trailingZeroDisplay: 'stripIfInteger',
  },
  '###': {},
  '#': {},
  r: {},
  s: {},
  '000': {
    minimumIntegerDigits: 3,
  },
  'integer-width/*000': {
    minimumIntegerDigits: 3,
  },
  E0: {
    minimumIntegerDigits: 1,
    notation: 'scientific',
  },
  'E+!00': {
    minimumIntegerDigits: 2,
    notation: 'scientific',
    signDisplay: 'always',
  },
  'EE+?000': {
    minimumIntegerDigits: 3,
    notation: 'engineering',
    signDisplay: 'exceptZero',
  },
  '%x100': {
    style: 'percent',
  },
}

test.each(Object.entries(numberSkeletonResults))(
  '[parseNumberSkeleton] case: %s',
  (skeleton, expected) => {
    expect(
      parseNumberSkeleton(parseNumberSkeletonFromString(skeleton))
    ).toEqual(expected)
  }
)

test.each([
  'precision-increment',
  'precision-increment/0',
  'precision-increment/0.00',
  'precision-increment/3',
  'precision-increment/0.03',
  'precision-increment/10000',
  'precision-increment/abc',
  'precision-increment/-5',
])('[parseNumberSkeleton] invalid precision-increment: %s', skeleton => {
  expect(() =>
    parseNumberSkeleton(parseNumberSkeletonFromString(skeleton))
  ).toThrow(RangeError)
})

test('[parseNumberSkeleton] all 15 ECMA-402 sanctioned rounding increments', () => {
  for (const inc of [
    1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 2500, 5000,
  ]) {
    expect(
      parseNumberSkeleton(
        parseNumberSkeletonFromString(`precision-increment/${inc}`)
      )
    ).toEqual({
      roundingIncrement: inc,
      minimumFractionDigits: 0,
      maximumFractionDigits: 0,
    })
  }
})

test('[parseNumberSkeleton] stateless regex parsing across repeated calls', () => {
  for (let i = 0; i < 3; i++) {
    expect(
      parseNumberSkeleton(parseNumberSkeletonFromString('.00 @@'))
    ).toEqual({
      minimumFractionDigits: 2,
      maximumFractionDigits: 2,
      minimumSignificantDigits: 2,
      maximumSignificantDigits: 2,
    })
  }
})
