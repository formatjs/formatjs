import {parseArgs} from 'node:util'
import {readFileSync} from 'fs'
import {outputFileSync} from 'fs-extra/esm'
import stringify from 'json-stable-stringify'

interface Args {
  input?: string[]
  out: string
}
export function parseLinks(source: string): Record<string, string> {
  const links: Record<string, string> = Object.create(null)
  for (const line of source.split('\n')) {
    const [kind, target, alias] = line.trim().split(/\s+/)
    if (kind === 'Link' && target && alias) links[alias] = target
  }
  return links
}
function main(args: Args) {
  const {input: inputs = [], out} = args
  const linkMap = parseLinks(
    inputs.map(path => readFileSync(path, 'utf8')).join('\n')
  )
  outputFileSync(
    out,
    `// @generated
// prettier-ignore
export default ${stringify(linkMap, {space: 2})}`
  )
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {input: {type: 'string', multiple: true}, out: {type: 'string'}},
  })
  main(values as Args)
}
