declare const __intl: {
  wm<V>(): WeakMap<object, V>
  isObj(value: unknown): boolean
  prop(
    target: object,
    key: PropertyKey,
    value: unknown,
    enumerable?: boolean,
    writable?: boolean
  ): void
  opts(value: unknown, strict?: boolean, required?: boolean): any
  opt(
    opts: any,
    key: string,
    choices: readonly string[],
    fallback: string,
    errPrefix: string
  ): string
  optUndef(
    opts: any,
    key: string,
    choices: readonly string[] | undefined,
    errPrefix: string
  ): string | undefined
  optIdx(
    opts: any,
    key: string,
    choices: readonly string[],
    fallback: number,
    errPrefix: string
  ): number
  optIdxVal(
    value: unknown,
    key: string,
    choices: readonly string[],
    errPrefix: string
  ): number
  canon(
    locales: unknown,
    canonicalize: Function,
    intl: object
  ): string | string[] | undefined
  canonGet(locale: string): string | undefined
  uType(text: string): boolean
  supFlags(
    requested: string[],
    flags: number | string,
    onErr: (code: number) => any
  ): string[]
  math(value: unknown): {text: string; bigint: boolean; string: boolean}
  readonly matchers: readonly ['lookup', 'best fit']
  readonly styles: readonly ['long', 'short', 'narrow']
}
