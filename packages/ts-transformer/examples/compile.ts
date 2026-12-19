import {readFileSync} from 'fs'
import {API, JsxEmit, ModuleKind, ScriptTarget} from 'typescript/sync'
import {transform, type MessageDescriptor} from '../'

export default function compile(
  input: string
): Record<string, MessageDescriptor> {
  const msgs: Record<string, MessageDescriptor> = {}
  const api = new API()
  try {
    const sourceText = readFileSync(input, 'utf8')
    const transformed = transform(sourceText, {
      fileName: input,
      api,
      overrideIdFn: '[hash:base64:10]',
      onMsgExtracted: (_, extracted) => {
        for (const msg of extracted) {
          msgs[msg.id] = msg
        }
      },
    })
    api.transpileModule(transformed, {
      fileName: input,
      compilerOptions: {
        jsx: JsxEmit.React,
        module: ModuleKind.CommonJS,
        target: ScriptTarget.ES2015,
      },
    })
  } finally {
    api.close()
  }

  return msgs
}
