#!/usr/bin/env node
import {execFileSync} from 'node:child_process'
import {createHash} from 'node:crypto'
import {
  createWriteStream,
  existsSync,
  mkdirSync,
  readFileSync,
  realpathSync,
  renameSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import {homedir} from 'node:os'
import {dirname, join, resolve} from 'node:path'
import {Readable} from 'node:stream'
import {pipeline} from 'node:stream/promises'
import {fileURLToPath} from 'node:url'

const PACKAGE_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..')

const PLATFORM_SENTINELS = {
  android: 'cmake/FormatJSIntl.cmake',
  apple: 'lib/aarch64-apple-ios/libformatjs_intl_hermes.a',
  desktop: 'cmake/FormatJSIntl.cmake',
}

const LOCALE_SUFFIXES = {
  chromium: '',
  all: '-all-locales',
}

export function parseChecksums(text) {
  const map = new Map()
  for (const line of text.split(/\r?\n/)) {
    const trimmed = line.trim()
    if (!trimmed) continue
    const match = trimmed.match(/^([0-9a-fA-F]{64})\s+\*?(.+)$/)
    if (match) {
      map.set(match[2].trim(), match[1].toLowerCase())
    }
  }
  return map
}

async function sha256File(filePath) {
  const hash = createHash('sha256')
  hash.update(readFileSync(filePath))
  return hash.digest('hex')
}

async function downloadFile(url, destPath) {
  const response = await fetch(url, {redirect: 'follow'})
  if (!response.ok || !response.body) {
    throw new Error(`HTTP ${response.status} downloading ${url}`)
  }
  await pipeline(Readable.fromWeb(response.body), createWriteStream(destPath))
}

export function resolveDefaultCacheRoot(
  env = process.env,
  platform = process.platform,
  getHomeDir = homedir
) {
  if (env.FORMATJS_HERMES_SDK_CACHE) {
    return resolve(env.FORMATJS_HERMES_SDK_CACHE)
  }
  if (env.XDG_CACHE_HOME) {
    return join(resolve(env.XDG_CACHE_HOME), 'formatjs-hermes-sdk')
  }
  if (platform === 'win32' && env.LOCALAPPDATA) {
    return join(resolve(env.LOCALAPPDATA), 'formatjs-hermes-sdk')
  }
  let home = ''
  try {
    home = getHomeDir()
  } catch {
    home = ''
  }
  if (!home) {
    return join(PACKAGE_ROOT, '.formatjs-hermes-sdk')
  }
  if (platform === 'darwin') {
    return join(home, 'Library', 'Caches', 'formatjs-hermes-sdk')
  }
  if (platform === 'win32') {
    return join(home, 'AppData', 'Local', 'formatjs-hermes-sdk')
  }
  return join(home, '.cache', 'formatjs-hermes-sdk')
}

export async function ensureSdk(platform, env = process.env) {
  if (!(platform in PLATFORM_SENTINELS)) {
    throw new Error(
      `Unsupported platform "${platform}". Expected one of: ${Object.keys(PLATFORM_SENTINELS).join(', ')}`
    )
  }

  const sentinel = PLATFORM_SENTINELS[platform]

  if (env.FORMATJS_HERMES_SDK) {
    const override = resolve(env.FORMATJS_HERMES_SDK)
    if (!existsSync(join(override, sentinel))) {
      throw new Error(
        `FORMATJS_HERMES_SDK (${override}) is missing ${sentinel}`
      )
    }
    return override
  }

  const locales = env.FORMATJS_HERMES_SDK_LOCALES || 'chromium'
  if (!(locales in LOCALE_SUFFIXES)) {
    throw new Error(
      `Unsupported FORMATJS_HERMES_SDK_LOCALES "${locales}". Expected "chromium" or "all"`
    )
  }
  const localeSuffix = LOCALE_SUFFIXES[locales]

  const pkg = JSON.parse(
    readFileSync(join(PACKAGE_ROOT, 'package.json'), 'utf8')
  )
  const version = env.FORMATJS_HERMES_SDK_VERSION || pkg.formatjs?.sdkVersion
  if (!version) {
    throw new Error('Unable to determine FormatJS Hermes SDK version')
  }

  const cacheRoot = resolveDefaultCacheRoot(env)
  const targetDir = join(cacheRoot, version, `${platform}${localeSuffix}`)
  const markerPath = join(targetDir, '.formatjs-sdk-complete')

  if (existsSync(markerPath) && existsSync(join(targetDir, sentinel))) {
    return targetDir
  }

  const archiveName = `formatjs-hermes-intl-${platform}${localeSuffix}.tar.gz`
  const baseUrl = (
    env.FORMATJS_HERMES_SDK_BASE_URL ||
    `https://github.com/formatjs/formatjs/releases/download/formatjs-hermes-intl_v${version}`
  ).replace(/\/+$/, '')

  mkdirSync(dirname(targetDir), {recursive: true})
  const stagingDir = `${targetDir}.tmp-${process.pid}-${Date.now()}`
  const extractDir = join(stagingDir, 'sdk')
  const archivePath = join(stagingDir, archiveName)
  mkdirSync(extractDir, {recursive: true})

  try {
    const checksumsResponse = await fetch(`${baseUrl}/checksums.txt`, {
      redirect: 'follow',
    })
    if (!checksumsResponse.ok) {
      throw new Error(
        `HTTP ${checksumsResponse.status} downloading ${baseUrl}/checksums.txt`
      )
    }
    const checksums = parseChecksums(await checksumsResponse.text())
    const expectedHash = checksums.get(archiveName)
    if (!expectedHash) {
      throw new Error(`checksums.txt does not contain ${archiveName}`)
    }

    await downloadFile(`${baseUrl}/${archiveName}`, archivePath)
    const actualHash = await sha256File(archivePath)
    if (actualHash !== expectedHash) {
      throw new Error(
        `SHA-256 mismatch for ${archiveName}: expected ${expectedHash}, got ${actualHash}`
      )
    }

    execFileSync('tar', ['-xmzf', archivePath, '-C', extractDir], {
      stdio: 'pipe',
    })
    if (!existsSync(join(extractDir, sentinel))) {
      throw new Error(`Extracted ${archiveName} is missing ${sentinel}`)
    }

    writeFileSync(
      join(extractDir, '.formatjs-sdk-complete'),
      JSON.stringify({version, platform, locales, sha256: actualHash}) + '\n'
    )
    rmSync(targetDir, {recursive: true, force: true})
    renameSync(extractDir, targetDir)
  } finally {
    rmSync(stagingDir, {recursive: true, force: true})
  }

  return targetDir
}

function isCliEntrypoint() {
  if (!process.argv[1]) {
    return false
  }
  try {
    return (
      realpathSync(process.argv[1]) ===
      realpathSync(fileURLToPath(import.meta.url))
    )
  } catch {
    return resolve(process.argv[1]) === fileURLToPath(import.meta.url)
  }
}

if (isCliEntrypoint()) {
  const platform = process.argv[2]
  if (!platform) {
    process.stderr.write('Usage: ensure-sdk.mjs <android|apple|desktop>\n')
    process.exit(2)
  }
  ensureSdk(platform)
    .then(sdkPath => {
      process.stdout.write(`${sdkPath}\n`)
    })
    .catch(err => {
      process.stderr.write(
        `${err instanceof Error ? err.message : String(err)}\n`
      )
      process.exit(1)
    })
}
