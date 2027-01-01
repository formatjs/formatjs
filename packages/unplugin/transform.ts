import {
  transformMessages,
  type ResolveMessageId,
} from '@formatjs/cli-lib/transform'
import {interpolateName, stringifyDescription} from '@formatjs/ts-transformer'
import type {TransformHookFilter} from 'unplugin'

export interface Options {
  overrideIdFn?: (
    id: string | undefined,
    defaultMessage: string | undefined,
    description: string | object | undefined,
    filePath: string
  ) => string
  idInterpolationPattern?: string
  removeDefaultMessage?: boolean
  additionalComponentNames?: string[]
  additionalFunctionNames?: string[]
  ast?: boolean
  preserveWhitespace?: boolean
  flatten?: boolean
  filter?: TransformHookFilter
  sourceMap?: boolean
}

export interface TransformSourceMap {
  version: number
  sources: string[]
  names: string[]
  mappings: string
  toString(): string
  toUrl(): string
}

const DEFAULT_ID_INTERPOLATION_PATTERN = '[sha512:contenthash:base64:6]'

// Other patterns use `interpolateName`, which supports more placeholders, hashes and digests.
const NATIVE_ID_INTERPOLATION_PATTERN =
  /^[^[\]]*\[(?:md5|sha1|sha224|sha256|sha384|sha512):(?:hash|contenthash):(?:hex|base64|base64url):[1-9]\d?\][^[\]]*$/

export const DEFAULT_COMPONENT_NAMES: readonly string[] = ['FormattedMessage']

export const DEFAULT_FUNCTION_NAMES: readonly string[] = [
  'formatMessage',
  '$t',
  '$formatMessage',
  'defineMessage',
  'defineMessages',
]

function createSourceMap(mappings: string): TransformSourceMap {
  const map = {version: 3, sources: [''], names: [], mappings}
  const toString = () => JSON.stringify(map)
  // Not enumerable, so that bundlers only see source map fields.
  return Object.defineProperties<any>(map, {
    toString: {value: toString},
    toUrl: {
      value: () =>
        `data:application/json;charset=utf-8;base64,${Buffer.from(toString()).toString('base64')}`,
    },
  })
}

function createIdResolver(
  {
    overrideIdFn,
    idInterpolationPattern = DEFAULT_ID_INTERPOLATION_PATTERN,
  }: Options,
  moduleId: string
): ResolveMessageId | undefined {
  if (overrideIdFn) {
    return (id, defaultMessage, description) =>
      overrideIdFn(id, defaultMessage, description, moduleId) || undefined
  }
  if (
    !idInterpolationPattern ||
    NATIVE_ID_INTERPOLATION_PATTERN.test(idInterpolationPattern)
  ) {
    return undefined
  }
  return (id, defaultMessage, description) => {
    if (id || !defaultMessage) return id
    const descriptionText = stringifyDescription(description)
    return interpolateName(
      {resourcePath: moduleId} as any,
      idInterpolationPattern,
      {
        content: descriptionText
          ? `${defaultMessage}#${descriptionText}`
          : defaultMessage,
      }
    )
  }
}

export function transform(
  code: string,
  id: string,
  options: Options
): {code: string; map: TransformSourceMap | undefined} | undefined {
  const result = transformMessages(
    code,
    id,
    {
      additionalComponentNames: options.additionalComponentNames,
      additionalFunctionNames: options.additionalFunctionNames,
      ast: options.ast,
      flatten: options.flatten,
      idInterpolationPattern:
        (options.idInterpolationPattern ?? DEFAULT_ID_INTERPOLATION_PATTERN) ||
        undefined,
      preserveWhitespace: options.preserveWhitespace,
      removeDefaultMessage: options.removeDefaultMessage,
      sourceMap: options.sourceMap ?? true,
    },
    createIdResolver(options, id)
  )
  if (!result) return undefined
  return {
    code: result.code,
    map:
      result.mappings === undefined
        ? undefined
        : createSourceMap(result.mappings),
  }
}
