import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs'
import http from 'node:http'
import {tmpdir} from 'node:os'
import {dirname, join, resolve} from 'node:path'
import test from 'node:test'
import {fileURLToPath} from 'node:url'
import {
  ensureSdk,
  parseChecksums,
  resolveDefaultCacheRoot,
} from '../scripts/ensure-sdk.mjs'

test('parseChecksums extracts sha256 entries', () => {
  const hash = 'a'.repeat(64)
  const parsed = parseChecksums(
    `${hash}  formatjs-hermes-intl-android.tar.gz\n${'B'.repeat(64)} *formatjs-hermes-intl-apple.tar.gz\n`
  )
  assert.equal(parsed.get('formatjs-hermes-intl-android.tar.gz'), hash)
  assert.equal(parsed.get('formatjs-hermes-intl-apple.tar.gz'), 'b'.repeat(64))
})

test('ensureSdk honors FORMATJS_HERMES_SDK override and validates sentinel', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'formatjs-sdk-override-'))
  try {
    mkdirSync(join(dir, 'cmake'), {recursive: true})
    writeFileSync(join(dir, 'cmake', 'FormatJSIntl.cmake'), '# stub\n')

    const resolved = await ensureSdk('android', {FORMATJS_HERMES_SDK: dir})
    assert.equal(resolved, dir)

    await assert.rejects(
      () => ensureSdk('apple', {FORMATJS_HERMES_SDK: dir}),
      /missing lib\/aarch64-apple-ios\/libformatjs_intl_hermes\.a/
    )
  } finally {
    rmSync(dir, {recursive: true, force: true})
  }
})

test('ensureSdk downloads, verifies sha256, extracts, caches, and rejects bad checksum', async () => {
  const root = mkdtempSync(join(tmpdir(), 'formatjs-sdk-http-'))
  const src = join(root, 'sdk-src')
  const archivePath = join(root, 'formatjs-hermes-intl-android.tar.gz')
  const cacheDir = join(root, 'cache')

  mkdirSync(join(src, 'cmake'), {recursive: true})
  writeFileSync(join(src, 'cmake', 'FormatJSIntl.cmake'), '# verified\n')
  execFileSync('tar', ['-czf', archivePath, '-C', src, '.'])

  const archiveBytes = readFileSync(archivePath)
  const validSha = createHash('sha256').update(archiveBytes).digest('hex')
  let checksumsBody = `${validSha}  formatjs-hermes-intl-android.tar.gz\n`
  let requests = 0

  const server = http.createServer((req, res) => {
    requests += 1
    if (req.url === '/checksums.txt') {
      res.writeHead(200, {'content-type': 'text/plain'})
      res.end(checksumsBody)
      return
    }
    if (req.url === '/formatjs-hermes-intl-android.tar.gz') {
      res.writeHead(200, {'content-type': 'application/gzip'})
      res.end(archiveBytes)
      return
    }
    res.writeHead(404)
    res.end()
  })

  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve))
  const {port} = server.address()
  const baseUrl = `http://127.0.0.1:${port}`

  try {
    const first = await ensureSdk('android', {
      FORMATJS_HERMES_SDK_VERSION: '9.9.9',
      FORMATJS_HERMES_SDK_CACHE: cacheDir,
      FORMATJS_HERMES_SDK_BASE_URL: baseUrl,
    })
    assert.equal(requests, 2)
    assert.equal(
      readFileSync(join(first, 'cmake', 'FormatJSIntl.cmake'), 'utf8'),
      '# verified\n'
    )

    // Second call hits cache with zero HTTP requests.
    const second = await ensureSdk('android', {
      FORMATJS_HERMES_SDK_VERSION: '9.9.9',
      FORMATJS_HERMES_SDK_CACHE: cacheDir,
      FORMATJS_HERMES_SDK_BASE_URL: baseUrl,
    })
    assert.equal(second, first)
    assert.equal(requests, 2)

    // Mismatched checksum fails before extraction.
    checksumsBody = `${'0'.repeat(64)}  formatjs-hermes-intl-android.tar.gz\n`
    await assert.rejects(
      () =>
        ensureSdk('android', {
          FORMATJS_HERMES_SDK_VERSION: '9.9.8',
          FORMATJS_HERMES_SDK_CACHE: cacheDir,
          FORMATJS_HERMES_SDK_BASE_URL: baseUrl,
        }),
      /SHA-256 mismatch/
    )
  } finally {
    server.close()
    rmSync(root, {recursive: true, force: true})
  }
})

test('index.js is a safe no-op when not running under Hermes', async () => {
  const {install, isHermes} = await import('../src/index.js')
  assert.equal(isHermes(), false)
  assert.equal(install(), false)
})

test('extensions.js exports all twelve pre-bundled Intl extension factories', async () => {
  const {default: createExtensions} = await import('../src/extensions.js')
  const extensions = createExtensions()
  const expectedNames = [
    'IntlGetCanonicalLocales',
    'IntlSupportedValuesOf',
    'IntlLocale',
    'IntlPluralRules',
    'IntlListFormat',
    'IntlDisplayNames',
    'IntlSegmenter',
    'IntlCollator',
    'IntlNumberFormat',
    'IntlRelativeTimeFormat',
    'IntlDateTimeFormat',
    'IntlDurationFormat',
  ]
  for (const name of expectedNames) {
    assert.equal(
      typeof extensions[name],
      'function',
      `expected ${name} to be a factory function`
    )
  }
})

test('ensure-sdk.mjs CLI works when invoked through a symlinked path', () => {
  const root = mkdtempSync(join(tmpdir(), 'formatjs-sdk-symlink-'))
  try {
    const sdkDir = join(root, 'sdk')
    mkdirSync(join(sdkDir, 'cmake'), {recursive: true})
    writeFileSync(join(sdkDir, 'cmake', 'FormatJSIntl.cmake'), '# stub\n')

    const scriptTarget = resolve(
      dirname(fileURLToPath(import.meta.url)),
      '../scripts/ensure-sdk.mjs'
    )
    const symlinkScript = join(root, 'ensure-sdk-link.mjs')
    symlinkSync(scriptTarget, symlinkScript)

    const stdout = execFileSync(process.execPath, [symlinkScript, 'android'], {
      env: {...process.env, FORMATJS_HERMES_SDK: sdkDir},
      encoding: 'utf8',
    }).trim()
    assert.equal(stdout, sdkDir)
  } finally {
    rmSync(root, {recursive: true, force: true})
  }
})

test('ensureSdk supports FORMATJS_HERMES_SDK_LOCALES variants, isolates cache, and rejects invalid values', async () => {
  const root = mkdtempSync(join(tmpdir(), 'formatjs-sdk-locales-'))
  const cacheDir = join(root, 'cache')

  const makeArchive = (name, marker) => {
    const src = join(root, `src-${name}`)
    const archivePath = join(root, name)
    mkdirSync(join(src, 'cmake'), {recursive: true})
    writeFileSync(join(src, 'cmake', 'FormatJSIntl.cmake'), `${marker}\n`)
    execFileSync('tar', ['-czf', archivePath, '-C', src, '.'])
    const bytes = readFileSync(archivePath)
    const sha = createHash('sha256').update(bytes).digest('hex')
    return {bytes, sha}
  }

  const chromium = makeArchive(
    'formatjs-hermes-intl-android.tar.gz',
    '# chromium'
  )
  const allLocales = makeArchive(
    'formatjs-hermes-intl-android-all-locales.tar.gz',
    '# all-locales'
  )
  const checksumsBody = [
    `${chromium.sha}  formatjs-hermes-intl-android.tar.gz`,
    `${allLocales.sha}  formatjs-hermes-intl-android-all-locales.tar.gz`,
  ].join('\n')

  const requestedUrls = []
  const server = http.createServer((req, res) => {
    requestedUrls.push(req.url)
    if (req.url === '/checksums.txt') {
      res.writeHead(200, {'content-type': 'text/plain'})
      res.end(`${checksumsBody}\n`)
      return
    }
    if (req.url === '/formatjs-hermes-intl-android.tar.gz') {
      res.writeHead(200, {'content-type': 'application/gzip'})
      res.end(chromium.bytes)
      return
    }
    if (req.url === '/formatjs-hermes-intl-android-all-locales.tar.gz') {
      res.writeHead(200, {'content-type': 'application/gzip'})
      res.end(allLocales.bytes)
      return
    }
    res.writeHead(404)
    res.end()
  })

  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve))
  const {port} = server.address()
  const baseUrl = `http://127.0.0.1:${port}`

  try {
    const defaultDir = await ensureSdk('android', {
      FORMATJS_HERMES_SDK_VERSION: '9.9.9',
      FORMATJS_HERMES_SDK_CACHE: cacheDir,
      FORMATJS_HERMES_SDK_BASE_URL: baseUrl,
    })
    assert.equal(defaultDir, join(cacheDir, '9.9.9', 'android'))
    assert.equal(
      readFileSync(join(defaultDir, 'cmake', 'FormatJSIntl.cmake'), 'utf8'),
      '# chromium\n'
    )

    // Explicit "chromium" hits the same cache directory without new HTTP requests.
    const explicitChromiumDir = await ensureSdk('android', {
      FORMATJS_HERMES_SDK_VERSION: '9.9.9',
      FORMATJS_HERMES_SDK_CACHE: cacheDir,
      FORMATJS_HERMES_SDK_BASE_URL: baseUrl,
      FORMATJS_HERMES_SDK_LOCALES: 'chromium',
    })
    assert.equal(explicitChromiumDir, defaultDir)
    assert.equal(requestedUrls.length, 2)

    // "all" downloads the -all-locales archive into a separate cache directory.
    const allDir = await ensureSdk('android', {
      FORMATJS_HERMES_SDK_VERSION: '9.9.9',
      FORMATJS_HERMES_SDK_CACHE: cacheDir,
      FORMATJS_HERMES_SDK_BASE_URL: baseUrl,
      FORMATJS_HERMES_SDK_LOCALES: 'all',
    })
    assert.equal(allDir, join(cacheDir, '9.9.9', 'android-all-locales'))
    assert.notEqual(allDir, defaultDir)
    assert.equal(
      readFileSync(join(allDir, 'cmake', 'FormatJSIntl.cmake'), 'utf8'),
      '# all-locales\n'
    )
    assert.ok(
      requestedUrls.includes('/formatjs-hermes-intl-android-all-locales.tar.gz')
    )

    // Switching back to default still serves the chromium cache cleanly.
    const backToDefault = await ensureSdk('android', {
      FORMATJS_HERMES_SDK_VERSION: '9.9.9',
      FORMATJS_HERMES_SDK_CACHE: cacheDir,
      FORMATJS_HERMES_SDK_BASE_URL: baseUrl,
    })
    assert.equal(backToDefault, defaultDir)
    assert.equal(requestedUrls.length, 4)

    // Invalid value fails with a clear error.
    await assert.rejects(
      () =>
        ensureSdk('android', {
          FORMATJS_HERMES_SDK_VERSION: '9.9.9',
          FORMATJS_HERMES_SDK_CACHE: cacheDir,
          FORMATJS_HERMES_SDK_BASE_URL: baseUrl,
          FORMATJS_HERMES_SDK_LOCALES: 'en,fr',
        }),
      /Expected "chromium" or "all"/
    )
  } finally {
    server.close()
    rmSync(root, {recursive: true, force: true})
  }
})

test('resolveDefaultCacheRoot uses OS user cache directory by default and honors overrides', () => {
  const pkgRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..')

  assert.equal(
    resolveDefaultCacheRoot(
      {FORMATJS_HERMES_SDK_CACHE: '/custom/cache'},
      'linux',
      () => '/home/alice'
    ),
    resolve('/custom/cache')
  )
  assert.equal(
    resolveDefaultCacheRoot(
      {XDG_CACHE_HOME: '/xdg/cache'},
      'linux',
      () => '/home/alice'
    ),
    join(resolve('/xdg/cache'), 'formatjs-hermes-sdk')
  )
  assert.equal(
    resolveDefaultCacheRoot({}, 'darwin', () => '/Users/alice'),
    join('/Users/alice', 'Library', 'Caches', 'formatjs-hermes-sdk')
  )
  assert.equal(
    resolveDefaultCacheRoot({}, 'linux', () => '/home/alice'),
    join('/home/alice', '.cache', 'formatjs-hermes-sdk')
  )
  assert.equal(
    resolveDefaultCacheRoot(
      {LOCALAPPDATA: '/Users/alice/AppData/Local'},
      'win32',
      () => '/Users/alice'
    ),
    join(resolve('/Users/alice/AppData/Local'), 'formatjs-hermes-sdk')
  )
  assert.equal(
    resolveDefaultCacheRoot({}, 'win32', () => '/Users/alice'),
    join('/Users/alice', 'AppData', 'Local', 'formatjs-hermes-sdk')
  )
  assert.equal(
    resolveDefaultCacheRoot({}, 'linux', () => {
      throw new Error('no home')
    }),
    join(pkgRoot, '.formatjs-hermes-sdk')
  )
  assert.equal(
    resolveDefaultCacheRoot({}, 'linux', () => ''),
    join(pkgRoot, '.formatjs-hermes-sdk')
  )
})
