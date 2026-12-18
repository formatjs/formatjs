import {basename} from 'path'
import {
  verifyAndroidResourcesWithNative,
  verifyAppleResourcesWithNative,
  verifyIcuWithNative,
} from '#packages/cli-lib/native.js'
import {debug, writeStderr} from '#packages/cli-lib/console_utils.js'
import {checkJavaPrintfStructure} from '#packages/cli-lib/verify/checkJavaPrintfStructure.js'
import {readFile} from 'node:fs/promises'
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
  }: VerifyOpts
): Promise<void> {
  debug('Checking translation files:')
  files.forEach(fn => debug(fn))

  if (messageSyntax === 'apple-printf' || messageSyntax === 'android') {
    const resources = await Promise.all(
      files.map(async filename => ({
        filename,
        content: await readFile(filename),
      }))
    )
    const verifyResources =
      messageSyntax === 'android'
        ? verifyAndroidResourcesWithNative
        : verifyAppleResourcesWithNative
    const issues = verifyResources(
      resources,
      sourceLocale,
      missingKeys,
      extraKeys,
      structuralEquality
    )
    for (const issue of issues) {
      writeStderr(`${issue.locale}: ${issue.messageId}: ${issue.error}\n`)
    }
    process.exit(issues.length ? 1 : 0)
  }
  if (!sourceLocale)
    throw new Error('--source-locale is required for verify command')

  const translationFilesContents = (
    await Promise.all(
      files.map(async fn => [
        basename(fn, '.json'),
        JSON.parse(await readFile(fn, 'utf8')),
      ])
    )
  ).reduce<Record<string, object>>((all, [locale, content]) => {
    all[locale] = content
    return all
  }, {})
  debug('Verifying files:', files)

  let exitCode = 0

  const checkIcuStructural = structuralEquality && messageSyntax === 'icu'
  if (missingKeys || extraKeys || checkIcuStructural) {
    const report = verifyIcuWithNative(
      translationFilesContents,
      sourceLocale,
      missingKeys,
      extraKeys,
      checkIcuStructural
    )

    for (const [locale, keys] of Object.entries(report.missingKeys)) {
      writeStderr('---------------------------------\n')
      writeStderr(`Missing translation keys for locale ${locale}:\n`)
      for (const key of keys) {
        writeStderr(`${key}\n`)
      }
      exitCode = 1
    }

    for (const [locale, keys] of Object.entries(report.extraKeys)) {
      writeStderr('---------------------------------\n')
      writeStderr(`Extra translation keys for locale ${locale}:\n`)
      for (const key of keys) {
        writeStderr(`${key}\n`)
      }
      exitCode = 1
    }

    for (const [locale, errors] of Object.entries(report.structuralErrors)) {
      writeStderr('---------------------------------\n')
      writeStderr(
        `These translation keys for locale ${locale} are structurally different from ${sourceLocale}:\n`
      )
      for (const {key, error} of errors) {
        writeStderr(`${key}: ${error}\n`)
      }
      exitCode = 1
    }
  }

  if (
    structuralEquality &&
    messageSyntax === 'java-printf' &&
    !(await checkJavaPrintfStructure(translationFilesContents, sourceLocale))
  ) {
    exitCode = 1
  }

  process.exit(exitCode)
}
