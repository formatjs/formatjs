import type {TurboModule} from 'react-native'
import {TurboModuleRegistry} from 'react-native'

export interface Spec extends TurboModule {
  // oxlint-disable-next-line typescript/no-wrapper-object-types -- react-native-codegen maps `Object` to jsi::Object
  readonly install: (extensions?: Object) => boolean
}

export default TurboModuleRegistry.get<Spec>('NativeFormatjsHermesIntl')
