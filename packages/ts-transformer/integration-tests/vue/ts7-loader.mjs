import {transform} from '@formatjs/ts-transformer'
import {API, ModuleKind, ScriptTarget} from 'typescript/sync'

export default function ts7Loader(source) {
  const options = this.getOptions()
  const fileName = this.resourcePath.endsWith('.vue')
    ? `${this.resourcePath}.ts`
    : this.resourcePath
  const api = new API()
  try {
    const transformed = transform(source, {
      fileName,
      api,
      ...options,
    })
    const {outputText} = api.transpileModule(transformed, {
      fileName,
      compilerOptions: {
        module: ModuleKind.ESNext,
        target: ScriptTarget.ESNext,
      },
    })
    return outputText
  } finally {
    api.close()
  }
}
