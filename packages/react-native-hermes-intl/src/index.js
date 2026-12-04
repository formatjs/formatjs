import createExtensions from './extensions.js'

let installed = false

export function isHermes() {
  return (
    typeof globalThis.HermesInternal === 'object' &&
    globalThis.HermesInternal !== null
  )
}

export function install() {
  if (installed || !isHermes()) {
    return installed
  }
  const {TurboModuleRegistry} = require('react-native')
  const module = TurboModuleRegistry.getEnforcing('NativeFormatjsHermesIntl')
  installed = Boolean(module.install(createExtensions()))
  return installed
}

// Importing '@formatjs/react-native-hermes-intl' installs native Intl once on Hermes.
install()
