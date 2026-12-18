import {verifyWithNative} from '#packages/cli-lib/native.js'
import {debug, writeStderr} from '#packages/cli-lib/console_utils.js'

export interface VerifyOpts {
  sourceLocale?: string
  missingKeys: boolean
  extraKeys: boolean
  structuralEquality: boolean
  messageSyntax?: 'icu' | 'java-printf' | 'apple-printf' | 'android'
  ignore?: string[]
  /**
   * Whether to follow symbolic links when traversing directories.
   * Defaults to true for compatibility with pnpm symlinked node_modules.
   */
  followLinks?: boolean
}

export async function verify(
  files: string[],
  {
    sourceLocale,
    missingKeys = false,
    extraKeys = false,
    structuralEquality = false,
    messageSyntax = 'icu',
    ignore,
    followLinks = true,
  }: VerifyOpts
): Promise<void> {
  debug('Checking translation files:')
  files.forEach(fn => debug(fn))

  const report = verifyWithNative(files, {
    sourceLocale,
    ignore,
    missingKeys,
    extraKeys,
    structuralEquality,
    followLinks,
    messageSyntax,
  })

  let exitCode = 0

  for (const [locale, keys] of Object.entries(report.missingKeys)) {
    await writeStderr('---------------------------------\n')
    await writeStderr(`Missing translation keys for locale ${locale}:\n`)
    for (const key of keys) {
      await writeStderr(`${key}\n`)
    }
    exitCode = 1
  }

  for (const [locale, keys] of Object.entries(report.extraKeys)) {
    await writeStderr('---------------------------------\n')
    await writeStderr(`Extra translation keys for locale ${locale}:\n`)
    for (const key of keys) {
      await writeStderr(`${key}\n`)
    }
    exitCode = 1
  }

  for (const [locale, errors] of Object.entries(report.structuralErrors)) {
    await writeStderr('---------------------------------\n')
    await writeStderr(
      `These translation keys for locale ${locale} are structurally different from ${sourceLocale}:\n`
    )
    for (const {key, error} of errors) {
      await writeStderr(`${key}: ${error}\n`)
    }
    exitCode = 1
  }

  for (const issue of report.issues) {
    await writeStderr(`${issue.locale}: ${issue.messageId}: ${issue.error}\n`)
    exitCode = 1
  }

  process.exit(exitCode)
}
