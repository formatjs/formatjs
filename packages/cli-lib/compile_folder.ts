import {outputFile} from 'fs-extra/esm'
import {basename, join} from 'path'
import {
  type Opts,
  compile,
  isBuiltinFormatter,
} from '#packages/cli-lib/compile.js'
import {compileFolderWithNative} from '#packages/cli-lib/native.js'
export default async function compileFolder(
  files: string[],
  outFolder: string,
  opts: Opts = {}
): Promise<void[]> {
  opts.signal?.throwIfAborted()

  if (!opts.format || isBuiltinFormatter(opts.format)) {
    compileFolderWithNative(files, outFolder, {
      ast: opts.ast,
      format: typeof opts.format === 'string' ? opts.format : undefined,
      followLinks: opts.followLinks,
      ignoreTag: opts.ignoreTag,
      pseudoLocale: opts.pseudoLocale,
      skipErrors: opts.skipErrors,
    })
    return files.map(() => undefined)
  }

  const results = await Promise.all(files.map(f => compile([f], opts)))
  const outFiles = files.map(f => join(outFolder, basename(f)))

  return Promise.all(
    outFiles.map((outFile, i) => outputFile(outFile, results[i] + '\n'))
  )
}
