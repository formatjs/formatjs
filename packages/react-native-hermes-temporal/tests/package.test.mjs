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
import {ensureSdk, parseChecksums} from '../scripts/ensure-sdk.mjs'

test('parseChecksums extracts sha256 entries', () => {
  const hash = 'a'.repeat(64)
  const parsed = parseChecksums(
    `${hash}  formatjs-hermes-intl-android.tar.gz\n${'B'.repeat(64)} *formatjs-hermes-intl-apple.tar.gz\n`
  )
  assert.equal(parsed.get('formatjs-hermes-intl-android.tar.gz'), hash)
  assert.equal(parsed.get('formatjs-hermes-intl-apple.tar.gz'), 'b'.repeat(64))
})

test('ensureSdk honors FORMATJS_HERMES_SDK override and validates sentinel', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'formatjs-temporal-sdk-override-'))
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
  const root = mkdtempSync(join(tmpdir(), 'formatjs-temporal-sdk-http-'))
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

test('ensure-sdk.mjs CLI works when invoked through a symlinked path', () => {
  const root = mkdtempSync(join(tmpdir(), 'formatjs-temporal-sdk-symlink-'))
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
