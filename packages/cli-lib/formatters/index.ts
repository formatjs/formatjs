import type {Comparator} from 'json-stable-stringify'
import {resolve} from 'path'
import {pathToFileURL} from 'url'
import {type MessageDescriptor} from '#packages/cli-lib/types.js'

export type FormatFn<T = Record<string, MessageDescriptor>> = (
  msgs: Record<string, MessageDescriptor>
) => T

export type CompileFn<T = Record<string, MessageDescriptor>> = (
  msgs: T
) => Record<string, string>

export type SerializeFn<T = Record<string, MessageDescriptor>> = (
  msgs: T
) => string

export interface Formatter<T> {
  serialize?: SerializeFn<T>
  format: FormatFn<T>
  compile: CompileFn<T>
  compareMessages?: Comparator
}

export async function resolveCustomFormatter(
  format: string | Formatter<unknown>
): Promise<Formatter<unknown>> {
  if (typeof format !== 'string') {
    return format
  }
  try {
    // eslint-disable-next-line import/dynamic-import-chunkname
    return import(pathToFileURL(resolve(process.cwd(), format)).href)
  } catch (e) {
    console.error(`Cannot resolve formatter ${format}`)
    throw e
  }
}
