import {loadNative} from '#packages/cli-lib/native.js'

export interface TransformMessagesOptions {
  additionalComponentNames?: string[]
  additionalFunctionNames?: string[]
  ast?: boolean
  flatten?: boolean
  /** Pattern for messages without an ID. Not used with `resolveId`. */
  idInterpolationPattern?: string
  preserveWhitespace?: boolean
  removeDefaultMessage?: boolean
  sourceMap?: boolean
}

export interface TransformMessagesResult {
  code: string
  /** Source map v3 `mappings`. */
  mappings?: string
}

/** Return the new ID, or `undefined` to keep the message without one. */
export type ResolveMessageId = (
  id: string | undefined,
  defaultMessage: string | undefined,
  description: string | object | undefined
) => string | undefined

function toMessageSyntaxError(error: unknown): unknown {
  if (!(error instanceof Error) || !error.message.startsWith('{')) return error
  try {
    const parsed: unknown = JSON.parse(error.message)
    if (
      typeof parsed !== 'object' ||
      parsed === null ||
      typeof (parsed as {kind?: unknown}).kind !== 'string'
    ) {
      return error
    }
    const {kind, location, message} = parsed as {
      kind: string
      location?: unknown
      message?: unknown
    }
    // Same shape as errors from `@formatjs/icu-messageformat-parser`.
    return Object.assign(SyntaxError(kind), {
      location,
      originalMessage: message,
    })
  } catch {
    return error
  }
}

/**
 * Rewrite the message descriptors in a source file. Returns `undefined` when there are none.
 * `moduleId` is the file path, optionally with a query or a hash.
 */
export function transformMessages(
  source: string,
  moduleId: string,
  opts: TransformMessagesOptions = {},
  resolveId?: ResolveMessageId
): TransformMessagesResult | undefined {
  const native = loadNative()
  if (typeof native.transform !== 'function') {
    throw new Error(
      'Installed FormatJS native package does not support source transforms; update @formatjs/cli-lib and its native package.'
    )
  }
  let callbackError: {error: unknown} | undefined
  try {
    const result = native.transform(
      source,
      moduleId,
      opts,
      resolveId &&
        ((id, defaultMessage, descriptionJson) => {
          try {
            // Native code passes null for missing values, and JSON for descriptions
            // so both strings and objects round-trip across NAPI and WASI.
            const description: string | object | undefined =
              descriptionJson != null ? JSON.parse(descriptionJson) : undefined
            return resolveId(
              id ?? undefined,
              defaultMessage ?? undefined,
              description
            )
          } catch (error) {
            callbackError = {error}
            throw error
          }
        })
    )
    return result ?? undefined
  } catch (error) {
    // Keep the identity of errors that the callback throws.
    throw callbackError ? callbackError.error : toMessageSyntaxError(error)
  }
}
