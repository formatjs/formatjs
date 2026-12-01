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
  const module = TurboModuleRegistry.getEnforcing(
    'NativeFormatjsHermesTemporal'
  )
  installed = Boolean(module.install())
  return installed
}

// Importing '@formatjs/react-native-hermes-temporal' installs native Temporal once on Hermes.
install()
