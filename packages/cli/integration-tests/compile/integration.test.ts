import {exec as nodeExec} from 'child_process'
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'fs'
import {tmpdir} from 'os'
import {join, resolve} from 'path'
import {promisify} from 'util'
import {describe, expect, test} from 'vitest'
import {resolveRustBinaryPath} from '#packages/cli/integration-tests/rust-binary-utils'

const exec = promisify(nodeExec)

const TS_BIN_PATH = require.resolve('@formatjs/cli/bin/formatjs')
const RUST_BIN_PATH = resolveRustBinaryPath(import.meta.dirname)

const ARTIFACT_PATH = resolve(import.meta.dirname, 'test_artifacts')

// Keep the quoted suite names used by the checked-in snapshots.
describe.each([
  {name: 'TypeScript', binPath: TS_BIN_PATH, isRust: false},
  {name: 'Rust', binPath: RUST_BIN_PATH, isRust: true},
])("'$name' CLI", ({binPath, isRust}) => {
  test('basic case: help', async () => {
    await expect(exec(`${binPath} compile --help`)).resolves.toMatchSnapshot()
  }, 20000)

  test('basic case: empty json', async () => {
    await expect(
      exec(`${binPath} compile ${join(import.meta.dirname, 'lang/empty.json')}`)
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('normal json', async () => {
    await expect(
      exec(`${binPath} compile ${join(import.meta.dirname, 'lang/en.json')}`)
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('xx-LS json', async () => {
    await expect(
      exec(
        `${binPath} compile --ast --pseudo-locale xx-LS ${join(
          import.meta.dirname,
          'lang/en.json'
        )}`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('xx-HA json', async () => {
    await expect(
      exec(
        `${binPath} compile --ast --pseudo-locale xx-HA ${join(
          import.meta.dirname,
          'lang/en.json'
        )}`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('xx-AC json', async () => {
    await expect(
      exec(
        `${binPath} compile --ast --pseudo-locale xx-AC ${join(
          import.meta.dirname,
          'lang/en.json'
        )}`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('en-XA json', async () => {
    await expect(
      exec(
        `${binPath} compile --ast --pseudo-locale en-XA ${join(
          import.meta.dirname,
          'lang/en.json'
        )}`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('en-XB json', async () => {
    await expect(
      exec(
        `${binPath} compile --ast --pseudo-locale en-XB ${join(
          import.meta.dirname,
          'lang/en.json'
        )}`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test.skipIf(isRust)(
    'normal json with formatter',
    async () => {
      await expect(
        exec(
          `${binPath} compile ${join(
            import.meta.dirname,
            'lang/en-format.json'
          )} --format ${join(import.meta.dirname, '../formatter.js')}`
        )
      ).resolves.toMatchSnapshot()
    },
    20000
  )

  test('normal json with transifex', async () => {
    await expect(
      exec(
        `${binPath} compile ${join(
          import.meta.dirname,
          'lang/en-transifex.json'
        )} --format transifex`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('normal json with smartling', async () => {
    await expect(
      exec(
        `${binPath} compile ${join(
          import.meta.dirname,
          'lang/en-smartling.json'
        )} --format smartling`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('normal json with simple', async () => {
    await expect(
      exec(
        `${binPath} compile ${join(
          import.meta.dirname,
          'lang/en-simple.json'
        )} --format simple`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('normal json with lokalise', async () => {
    await expect(
      exec(
        `${binPath} compile ${join(
          import.meta.dirname,
          'lang/en-lokalise.json'
        )} --format lokalise`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('normal json with crowdin', async () => {
    await expect(
      exec(
        `${binPath} compile ${join(
          import.meta.dirname,
          'lang/en-crowdin.json'
        )} --format crowdin`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('malformed ICU message json', async () => {
    await expect(
      exec(
        `${binPath} compile ${join(import.meta.dirname, 'lang/malformed-messages.json')}`
      )
    ).rejects.toThrowError('SyntaxError: EXPECT_ARGUMENT_CLOSING_BRACE')
  }, 20000)

  test('skipped malformed ICU message json', async () => {
    const result = await exec(
      `${binPath} compile  --skip-errors ${join(
        import.meta.dirname,
        'lang/malformed-messages.json'
      )}`
    )
    expect(result.stdout).toMatchSnapshot()
    expect(result.stderr).toMatch(
      /^\[@formatjs\/cli\] \[WARN\] Error validating message "my name is {name" with ID "a1dd2" in file .*\/packages\/cli\/integration-tests\/compile\/lang\/malformed-messages\.json/
    )
  }, 20000)

  test('AST', async () => {
    await expect(
      exec(
        `${binPath} compile --ast ${join(import.meta.dirname, 'lang/en.json')}`
      )
    ).resolves.toMatchSnapshot()
  }, 20000)

  test('out-file', async () => {
    const outFilePath = join(ARTIFACT_PATH, 'en.json')
    await expect(
      exec(
        `${binPath} compile ${join(
          import.meta.dirname,
          'lang/en.json'
        )} --out-file ${outFilePath}`
      )
    ).resolves.toMatchSnapshot()
    expect(require(outFilePath)).toMatchSnapshot()
  }, 20000)

  test('out-file --ast', async () => {
    const outFilePath = join(ARTIFACT_PATH, 'ast.json')
    await expect(
      exec(
        `${binPath} compile --ast ${join(
          import.meta.dirname,
          'lang/en.json'
        )} --out-file ${outFilePath}`
      )
    ).resolves.toMatchSnapshot()
    expect(require(outFilePath)).toMatchSnapshot()
  }, 20000)

  test('out-file --ignore-tag', async () => {
    const outFilePath = join(ARTIFACT_PATH, 'ignore-tag.json')
    await expect(
      exec(
        `${binPath} compile --ignore-tag ${join(
          import.meta.dirname,
          'lang/html-messages.json'
        )} --out-file ${outFilePath}`
      )
    ).resolves.toMatchSnapshot()
    expect(require(outFilePath)).toMatchSnapshot()
  }, 20000)

  test('compile glob', async () => {
    await expect(
      exec(`${binPath} compile "${join(import.meta.dirname, 'glob/*.json')}"`)
    ).resolves.toMatchSnapshot()
  })

  test('compile glob with conflict', async () => {
    await expect(
      exec(
        `${binPath} compile "${join(import.meta.dirname, 'glob-conflict/*.json')}"`
      )
    ).rejects.toThrowError(
      'Conflicting ID "a1d12" with different translation found in these 2 files'
    )
  })

  test('compile glob with pnpm-style symlinked node_modules', async () => {
    // Reproduces pnpm's node_modules layout where packages are stored
    // in .pnpm and symlinked into node_modules. This is the exact
    // scenario from issue #6173 that fails without --follow-links.
    const tmp = mkdtempSync(join(tmpdir(), 'formatjs-pnpm-'))
    try {
      // Real package lives in .pnpm store
      const realPkgDir = join(
        tmp,
        'node_modules',
        '.pnpm',
        'some-pkg@1.0.0',
        'node_modules',
        'some-pkg',
        'dist',
        'lang'
      )
      mkdirSync(realPkgDir, {recursive: true})
      writeFileSync(
        join(realPkgDir, 'en.json'),
        JSON.stringify({
          hello: {
            defaultMessage: 'Hello from symlinked package!',
            description: 'Symlink test',
          },
        })
      )
      // Symlink node_modules/some-pkg -> .pnpm/some-pkg@1.0.0/node_modules/some-pkg
      symlinkSync(
        join(
          tmp,
          'node_modules',
          '.pnpm',
          'some-pkg@1.0.0',
          'node_modules',
          'some-pkg'
        ),
        join(tmp, 'node_modules', 'some-pkg')
      )
      const result = await exec(
        `${binPath} compile "${join(tmp, 'node_modules/some-pkg/**/lang/en.json')}"`
      )
      expect(JSON.parse(result.stdout)).toEqual({
        hello: 'Hello from symlinked package!',
      })
    } finally {
      rmSync(tmp, {recursive: true, force: true})
    }
  }, 20000)

  test('--out-folder and --source-catalog project each locale', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'formatjs-out-folder-'))
    try {
      const source = join(tmp, 'source.json')
      const out = join(tmp, 'out')
      writeFileSync(source, JSON.stringify({hello: {defaultMessage: 'Hello'}}))
      const files = Object.entries({fr: 'Bonjour', de: 'Hallo'}).map(
        ([locale, hello]) => {
          const file = join(tmp, `${locale}.json`)
          writeFileSync(file, JSON.stringify({hello, stale: '{broken'}))
          return file
        }
      )
      await exec(
        `${binPath} compile ${files.join(' ')} --format simple --out-folder ${out} --source-catalog ${source}`
      )
      const read = (name: string) =>
        JSON.parse(readFileSync(join(out, name), 'utf8'))
      expect(read('fr.json')).toEqual({hello: 'Bonjour'})
      expect(read('de.json')).toEqual({hello: 'Hallo'})

      await expect(
        exec(
          `${binPath} compile ${files[0]} --out-folder ${out} --out-file ${join(tmp, 'x.json')}`
        )
      ).rejects.toThrowError('cannot be used with')

      await expect(
        exec(`${binPath} compile --out-folder ${join(tmp, 'empty-out')}`)
      ).rejects.toThrowError('No translation files found')
    } finally {
      rmSync(tmp, {recursive: true, force: true})
    }
  }, 20000)

  test('merged compile and compile-folder with --source-catalog', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'formatjs-source-catalog-'))
    try {
      const source = join(tmp, 'source.json')
      const langDir = join(tmp, 'lang')
      const outDir = join(tmp, 'out')
      mkdirSync(langDir)
      writeFileSync(
        source,
        JSON.stringify({
          hello: {defaultMessage: 'Hello'},
          bye: {defaultMessage: 'Bye'},
        })
      )
      const part1 = join(tmp, 'part1.json')
      const part2 = join(tmp, 'part2.json')
      writeFileSync(part1, JSON.stringify({hello: 'Bonjour', stale1: '{bad'}))
      writeFileSync(part2, JSON.stringify({bye: 'Au revoir', stale2: '{bad'}))

      const merged = await exec(
        `${binPath} compile ${part1} ${part2} --format simple --source-catalog ${source}`
      )
      expect(JSON.parse(merged.stdout)).toEqual({
        bye: 'Au revoir',
        hello: 'Bonjour',
      })

      writeFileSync(
        join(langDir, 'fr.json'),
        JSON.stringify({hello: 'Bonjour', stale: '{broken'})
      )
      writeFileSync(
        join(langDir, 'de.json'),
        JSON.stringify({bye: 'Tschuss', stale: '{broken'})
      )
      await exec(
        `${binPath} compile-folder ${langDir} ${outDir} --format simple --source-catalog ${source}`
      )
      expect(JSON.parse(readFileSync(join(outDir, 'fr.json'), 'utf8'))).toEqual(
        {hello: 'Bonjour'}
      )
      expect(JSON.parse(readFileSync(join(outDir, 'de.json'), 'utf8'))).toEqual(
        {bye: 'Tschuss'}
      )
    } finally {
      rmSync(tmp, {recursive: true, force: true})
    }
  }, 20000)

  test('--no-follow-links skips symlinked directories', async () => {
    const tmp = mkdtempSync(join(tmpdir(), 'formatjs-no-follow-'))
    try {
      mkdirSync(join(tmp, 'real'))
      mkdirSync(join(tmp, 'lang'))
      writeFileSync(
        join(tmp, 'real', 'en.json'),
        JSON.stringify({hello: {defaultMessage: 'Hello'}})
      )
      symlinkSync(join(tmp, 'real'), join(tmp, 'lang', 'linked'))
      await expect(
        exec(
          `${binPath} compile "${join(tmp, 'lang/**/*.json')}" --no-follow-links`
        )
      ).rejects.toThrowError('No translation files found')
    } finally {
      rmSync(tmp, {recursive: true, force: true})
    }
  }, 20000)

  test('compile glob with node_modules structure', async () => {
    // Create a temp dir with node_modules structure on the fly
    // to avoid Bazel glob() excluding node_modules directories.
    // This reproduces the exact scenario from issue #6173.
    const tmp = mkdtempSync(join(tmpdir(), 'formatjs-test-'))
    try {
      const langDir = join(tmp, 'node_modules', 'some-pkg', 'dist', 'lang')
      mkdirSync(langDir, {recursive: true})
      writeFileSync(
        join(langDir, 'en.json'),
        JSON.stringify({
          greeting: {
            defaultMessage: 'Hello from package!',
            description: 'Greeting from a nested package',
          },
          farewell: {
            defaultMessage: 'Goodbye from package!',
            description: 'Farewell from a nested package',
          },
        })
      )
      const result = await exec(
        `${binPath} compile "${join(tmp, 'node_modules/**/dist/lang/en.json')}"`
      )
      expect(JSON.parse(result.stdout)).toEqual({
        farewell: 'Goodbye from package!',
        greeting: 'Hello from package!',
      })
    } finally {
      rmSync(tmp, {recursive: true, force: true})
    }
  }, 20000)
})
