import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {createRequire} from 'node:module'

const require = createRequire(import.meta.url)

// Load the public entrypoint first so release-please initializes its built-in
// strategy graph before the deep imports below.
const {VERSION} = require('release-please')
const {Bazel} = require('release-please/build/src/strategies/bazel')
const {Python} = require('release-please/build/src/strategies/python')
const {Simple} = require('release-please/build/src/strategies/simple')
const {Version} = require('release-please/build/src/version')
const {parse} = require('yaml')

const SENTINEL_VERSION = '99.88.77'
const config = JSON.parse(readFileSync('release-please-config.json', 'utf8'))
const releasedVersions = JSON.parse(
  readFileSync('.release-please-manifest.json', 'utf8')
)
const releaseNotesConfig = parse(readFileSync('.github/release.yml', 'utf8'))
const logger = {
  debug() {},
  error() {},
  info() {},
  warn() {},
}
let checked = 0

assert.equal(VERSION, '17.6.0')
assert.equal(config['changelog-type'], 'default')
assert.deepEqual(releaseNotesConfig.changelog.exclude.authors, [
  'renovate[bot]',
])

for (const [path, packageConfig] of Object.entries(config.packages)) {
  if (!path.startsWith('packages/')) {
    continue
  }

  const releaseType =
    packageConfig['release-type'] ?? config['release-type'] ?? 'node'
  assert.equal(releaseType, 'bazel', `${path} must use the Bazel strategy`)

  const strategy = new Bazel({
    changelogNotes: {buildNotes: async () => '* fixture'},
    component: packageConfig.component,
    extraFiles: packageConfig['extra-files'] ?? config['extra-files'],
    github: {
      repository: {
        defaultBranch: 'main',
        owner: 'formatjs',
        repo: 'formatjs',
      },
    },
    logger,
    packageName: packageConfig['package-name'],
    path,
    skipChangelog: true,
    targetBranch: 'main',
    versionFile: packageConfig['version-file'] ?? config['version-file'],
  })
  const candidate = await strategy.buildReleasePullRequest(
    [],
    undefined,
    false,
    [],
    {newVersion: Version.parse(SENTINEL_VERSION)}
  )
  assert(candidate, `${path} did not produce a release candidate`)

  const packageJsonPath = `${path}/package.json`
  const packageJsonUpdate = candidate.updates.find(
    update => update.path === packageJsonPath
  )
  assert(
    packageJsonUpdate,
    `${path} did not generate a package.json version update`
  )
  assert.equal(packageJsonUpdate.createIfMissing, false)

  const updated = packageJsonUpdate.updater.updateContent(
    readFileSync(packageJsonPath, 'utf8')
  )
  assert.equal(JSON.parse(updated).version, SENTINEL_VERSION)
  checked++
}

assert(checked > 0, 'no npm release packages were checked')
console.log(`Verified ${checked} Release Please package.json updates`)

const pythonPackages = [
  'python/icu_skeleton_parser',
  'python/icu_messageformat_parser',
  'python/icu_messageformat',
  'python/intl',
]
let checkedPython = 0

for (const path of pythonPackages) {
  const packageConfig = config.packages[path]
  assert(packageConfig, `${path} is missing from Release Please config`)
  assert.equal(packageConfig['release-type'], 'python')
  assert.equal(packageConfig['changelog-type'], 'default')
  const releasedVersion = releasedVersions[path]
  assert(releasedVersion, `${path} is missing from Release Please manifest`)
  const file = `${path}/BUILD.bazel`
  const content = readFileSync(file, 'utf8')
  assert(
    content.includes(`version = "${releasedVersion}"`),
    `${file} version does not match Release Please manifest`
  )

  const strategy = new Python({
    changelogNotes: {buildNotes: async () => '* fixture'},
    component: packageConfig.component,
    extraFiles: packageConfig['extra-files'],
    github: {
      repository: {
        defaultBranch: 'main',
        owner: 'formatjs',
        repo: 'formatjs',
      },
      findFilesByFilenameAndRef: async () => [],
      getFileContentsOnBranch: async () => {
        throw new Error('not found')
      },
    },
    logger,
    packageName: packageConfig['package-name'],
    path,
    skipChangelog: true,
    targetBranch: 'main',
  })
  const candidate = await strategy.buildReleasePullRequest(
    [],
    undefined,
    false,
    [],
    {newVersion: Version.parse(SENTINEL_VERSION)}
  )
  assert(candidate, `${path} did not produce a release candidate`)

  const update = candidate.updates.find(candidate => candidate.path === file)
  assert(update, `${path} did not update ${file}`)
  const updated = update.updater.updateContent(content)
  assert(updated.includes(SENTINEL_VERSION), `${file} version did not update`)
  checkedPython++
}

assert.equal(checkedPython, 4)
console.log(`Verified ${checkedPython} Release Please Python package updates`)

const sdkPath = 'native/hermes'
const sdkConfig = config.packages[sdkPath]
const sdkStrategy = new Simple({
  changelogNotes: {buildNotes: async () => '* SDK fixture'},
  component: sdkConfig.component,
  extraFiles: sdkConfig['extra-files'],
  github: {
    repository: {defaultBranch: 'main', owner: 'formatjs', repo: 'formatjs'},
  },
  logger,
  packageName: sdkConfig['package-name'],
  path: sdkPath,
  skipChangelog: true,
  targetBranch: 'main',
  versionFile: sdkConfig['version-file'],
})
const sdkCandidate = await sdkStrategy.buildReleasePullRequest(
  [],
  undefined,
  false,
  [],
  {newVersion: Version.parse(SENTINEL_VERSION)}
)
assert(sdkCandidate)
const sdkVersionUpdate = sdkCandidate.updates.find(
  update => update.path === 'native/hermes/version.txt'
)
assert(sdkVersionUpdate, 'SDK release must update its packaged version')
assert.equal(
  sdkVersionUpdate.updater.updateContent('0.1.0\n'),
  SENTINEL_VERSION + '\n'
)
const sdkModuleUpdate = sdkCandidate.updates.find(
  update => update.path === 'native/hermes/package/SDK.MODULE.bazel'
)
assert(sdkModuleUpdate, 'SDK release must update the consumer module version')
assert.match(
  sdkModuleUpdate.updater.updateContent(
    readFileSync('native/hermes/package/SDK.MODULE.bazel', 'utf8')
  ),
  new RegExp(`version = "${SENTINEL_VERSION.replaceAll('.', '\\.')}"`)
)
for (const wrapperPkg of [
  'packages/react-native-hermes-intl/package.json',
  'packages/react-native-hermes-temporal/package.json',
]) {
  const wrapperUpdate = sdkCandidate.updates.find(
    update => update.path === wrapperPkg
  )
  assert(wrapperUpdate, `SDK release must update ${wrapperPkg}`)
  const updatedPkg = JSON.parse(
    wrapperUpdate.updater.updateContent(readFileSync(wrapperPkg, 'utf8'))
  )
  assert.equal(updatedPkg.formatjs.sdkVersion, SENTINEL_VERSION)
}
console.log('Verified SDK release version propagation')
