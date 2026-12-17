import {describe, expect, it, vi} from 'vitest'
import {Runfiles} from '@bazel/runfiles'
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'

import compileFolder from '#packages/cli-lib/compile_folder.js'
import {extract} from '#packages/cli-lib/extract.js'
import {
  compileFolderWithNative,
  extractWithNative,
  getInstalledNativePackageCandidates,
  getNativePackageCandidates,
  verifyIcuWithNative,
} from '#packages/cli-lib/native.js'

describe('native package selection', () => {
  it('checks Linux x64 native packages that match os and cpu', () => {
    expect(getNativePackageCandidates('linux', 'x64')).toEqual([
      '@formatjs/cli-native-linux-x64',
      '@formatjs/cli-native-linux-x64-musl',
    ])
  })

  it('checks Linux arm64 native packages that match os and cpu', () => {
    expect(getNativePackageCandidates('linux', 'arm64')).toEqual([
      '@formatjs/cli-native-linux-arm64',
      '@formatjs/cli-native-linux-arm64-musl',
    ])
  })

  it.each([
    ['darwin', 'arm64', '@formatjs/cli-native-darwin-arm64'],
    ['darwin', 'x64', '@formatjs/cli-native-darwin-x64'],
    ['freebsd', 'x64', '@formatjs/cli-native-freebsd-x64'],
    ['win32', 'arm64', '@formatjs/cli-native-win32-arm64'],
    ['win32', 'x64', '@formatjs/cli-native-win32-x64'],
  ] as const)('selects %s %s binding', (platform, arch, name) => {
    expect(getNativePackageCandidates(platform, arch)).toEqual([name])
  })

  it('uses the installed native package when package metadata narrowed it', () => {
    expect(
      getInstalledNativePackageCandidates(
        getNativePackageCandidates('linux', 'x64'),
        candidate => candidate.endsWith('-musl')
      )
    ).toEqual(['@formatjs/cli-native-linux-x64-musl'])
  })
})

describe('native runfiles loading', () => {
  it('loads the binding after changing working directory', async () => {
    vi.resetModules()
    const {loadNative} = await import('#packages/cli-lib/native.js')
    const directory = mkdtempSync(join(tmpdir(), 'formatjs-native-cwd-'))
    const previousDirectory = process.cwd()
    try {
      process.chdir(directory)
      expect(loadNative().supportedBuiltinFormatters()).toContain('simple')
    } finally {
      process.chdir(previousDirectory)
      rmSync(directory, {recursive: true, force: true})
    }
  })

  it('loads the binding from a manifest without a runfiles tree', async () => {
    const binding = new Runfiles().resolveWorkspaceRelative(
      'packages/cli-lib/formatjs_cli_napi.node'
    )
    const workspace =
      process.env.BAZEL_WORKSPACE || process.env.JS_BINARY__WORKSPACE
    const directory = mkdtempSync(join(tmpdir(), 'formatjs-native-manifest-'))
    const manifest = join(directory, 'MANIFEST')
    writeFileSync(
      manifest,
      `${workspace}/packages/cli-lib/formatjs_cli_napi.node ${binding}\n`
    )
    vi.stubEnv('RUNFILES_MANIFEST_FILE', manifest)
    vi.stubEnv('RUNFILES_DIR', undefined)
    vi.stubEnv('RUNFILES', undefined)
    try {
      vi.resetModules()
      const {loadNative} = await import('#packages/cli-lib/native.js')
      expect(loadNative().supportedBuiltinFormatters()).toContain('simple')
    } finally {
      vi.unstubAllEnvs()
      rmSync(directory, {recursive: true, force: true})
    }
  })
})

describe('native ICU verification', () => {
  it('passes valid catalogs with no issues', () => {
    expect(
      verifyIcuWithNative(
        {
          en: {greeting: 'Hello {name}', nested: {count: '{n, number}'}},
          fr: {greeting: 'Bonjour {name}', nested: {count: '{n, number}'}},
        },
        'en',
        true,
        true,
        true
      )
    ).toEqual({
      missingKeys: {},
      extraKeys: {},
      structuralErrors: {},
    })
  })

  it('reports missing keys, extra keys, and structural errors', () => {
    const report = verifyIcuWithNative(
      {
        en: {
          greeting: 'Hello {name}',
          nested: {child: 'Child'},
          typed: '{n, number}',
          broken: 'Valid {x}',
        },
        fr: {
          greeting: 'Bonjour {name}',
          extra: 'Obsolete',
          typed: '{n, date}',
          broken: 'Invalid {x',
        },
      },
      'en',
      true,
      true,
      true
    )

    expect(report.missingKeys).toEqual({fr: ['nested', 'nested.child']})
    expect(report.extraKeys).toEqual({fr: ['extra']})
    expect(report.structuralErrors.fr).toEqual([
      {key: 'broken', error: 'EXPECT_ARGUMENT_CLOSING_BRACE'},
      {
        key: 'typed',
        error: '[typed] Missing variable n of type number in message',
      },
    ])
  })

  it('throws when source locale is missing without exiting Node', () => {
    expect(() =>
      verifyIcuWithNative({fr: {greeting: 'Bonjour'}}, 'en', true, false, false)
    ).toThrow(/Missing source en\.json file/)
  })
})

describe('native compileFolder', () => {
  it('compiles files in batch with built-in formatters and AST mode', async () => {
    const directory = mkdtempSync(join(tmpdir(), 'formatjs-compile-folder-'))
    const srcDir = join(directory, 'src')
    const outDir = join(directory, 'out')
    const astOutDir = join(directory, 'out-ast')
    try {
      const enFile = join(directory, 'en.json')
      const frFile = join(directory, 'fr.json')
      writeFileSync(
        enFile,
        JSON.stringify({hello: {defaultMessage: 'Hello {name}'}})
      )
      writeFileSync(
        frFile,
        JSON.stringify({hello: {defaultMessage: 'Bonjour {name}'}})
      )

      await compileFolder([enFile, frFile], outDir)
      expect(JSON.parse(readFileSync(join(outDir, 'en.json'), 'utf8'))).toEqual(
        {hello: 'Hello {name}'}
      )
      expect(JSON.parse(readFileSync(join(outDir, 'fr.json'), 'utf8'))).toEqual(
        {hello: 'Bonjour {name}'}
      )

      compileFolderWithNative([enFile], astOutDir, {ast: true})
      const astCompiled = JSON.parse(
        readFileSync(join(astOutDir, 'en.json'), 'utf8')
      )
      expect(Array.isArray(astCompiled.hello)).toBe(true)

      // Custom JS formatter falls back cleanly
      const customOutDir = join(directory, 'out-custom')
      const customFile = join(directory, 'custom.json')
      writeFileSync(customFile, JSON.stringify({hello: {text: 'Hi'}}))
      await compileFolder([customFile], customOutDir, {
        format: {
          format: msgs => msgs,
          compile: msgs =>
            Object.fromEntries(
              Object.entries(msgs as Record<string, {text: string}>).map(
                ([k, v]) => [k, v.text]
              )
            ),
        },
      })
      expect(
        JSON.parse(readFileSync(join(customOutDir, 'custom.json'), 'utf8'))
      ).toEqual({hello: 'Hi'})
    } finally {
      rmSync(directory, {recursive: true, force: true})
      rmSync(srcDir, {recursive: true, force: true})
    }
  })
})

describe('native extract fast path', () => {
  it('extracts files directly through native binding with built-in formatters', async () => {
    const directory = mkdtempSync(join(tmpdir(), 'formatjs-extract-fast-'))
    try {
      const filePath = join(directory, 'messages.tsx')
      writeFileSync(
        filePath,
        `import {FormattedMessage} from 'react-intl'
export const App = () => <FormattedMessage id="hello" defaultMessage="Hello world" description="Greeting" />`
      )

      const nativeResult = JSON.parse(
        extractWithNative([filePath], {format: 'simple', throws: true})
      )
      expect(nativeResult).toEqual({hello: 'Hello world'})

      const fastPathResult = JSON.parse(
        await extract([filePath], {format: 'simple', throws: true})
      )
      expect(fastPathResult).toEqual({hello: 'Hello world'})

      const defaultResult = JSON.parse(
        await extract([filePath], {throws: true})
      )
      expect(defaultResult).toEqual({
        hello: {defaultMessage: 'Hello world', description: 'Greeting'},
      })
    } finally {
      rmSync(directory, {recursive: true, force: true})
    }
  })
})
