import {
  createUnplugin,
  type TransformHookFilter,
  type UnpluginFactory,
  type UnpluginInstance,
} from 'unplugin'
import {
  DEFAULT_COMPONENT_NAMES,
  DEFAULT_FUNCTION_NAMES,
  transform,
  type Options,
} from '#packages/unplugin/transform.js'

export type {Options} from '#packages/unplugin/transform.js'

const DEFAULT_ID_FILTER: NonNullable<TransformHookFilter['id']> = {
  include: /\.[jt]sx?(?:[?#].*)?$/,
  exclude: /node_modules/,
}

function escapeRegExp(value: string): string {
  return value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}

function buildCodeFilter(options: Options): RegExp {
  const identifiers = new Set<string>()
  for (const name of [
    ...DEFAULT_COMPONENT_NAMES,
    ...DEFAULT_FUNCTION_NAMES,
    ...(options.additionalComponentNames ?? []),
    ...(options.additionalFunctionNames ?? []),
  ]) {
    if (name) identifiers.add(name)
  }
  return new RegExp(Array.from(identifiers, escapeRegExp).join('|'))
}

function resolveTransformFilter(options: Options): TransformHookFilter {
  const {filter} = options
  if (!filter) {
    return {
      id: DEFAULT_ID_FILTER,
      code: {include: buildCodeFilter(options)},
    }
  }
  if (filter.id !== undefined && filter.code !== undefined) {
    return filter
  }
  return {
    ...filter,
    id: filter.id === undefined ? DEFAULT_ID_FILTER : filter.id,
    code:
      filter.code === undefined
        ? {include: buildCodeFilter(options)}
        : filter.code,
  }
}

export const unpluginFactory: UnpluginFactory<Options | undefined> = (
  options = {}
) => ({
  name: 'formatjs',
  enforce: 'pre' as const,
  transform: {
    filter: resolveTransformFilter(options),
    handler(code: string, id: string) {
      return transform(code, id, options)
    },
  },
})

export const unplugin: UnpluginInstance<Options | undefined> =
  /* #__PURE__ */ createUnplugin(unpluginFactory)

export default unplugin
