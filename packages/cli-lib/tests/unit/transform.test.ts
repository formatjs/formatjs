import {describe, expect, it} from 'vitest'
import {transformMessages} from '#packages/cli-lib/transform.js'

describe('transformMessages', () => {
  const source = `$t({defaultMessage: 'Hello', description: 'd'}); $t({id: 'b'})`

  it('returns undefined when there are no messages', () => {
    expect(transformMessages('foo()', 'a.ts')).toBeUndefined()
  })

  it('generates IDs from the pattern', () => {
    expect(
      transformMessages(source, 'a.ts', {
        idInterpolationPattern: '[sha512:contenthash:base64:6]',
      })?.code
    ).toMatch(
      /^\$t\(\{id: "[\w+/]{6}", defaultMessage: 'Hello',\}\); \$t\(\{id: "b"\}\)$/
    )
  })

  it('resolves IDs in source order and only maps on request', () => {
    const calls: unknown[][] = []
    const resolveId = (...args: unknown[]) => {
      calls.push(args)
      return calls.length === 1 ? 'first' : undefined
    }
    expect(transformMessages(source, 'a.ts', {}, resolveId)).toEqual({
      code: `$t({id: "first", defaultMessage: 'Hello',}); $t({id: 'b'})`,
    })
    expect(calls).toEqual([
      [undefined, 'Hello', 'd'],
      ['b', undefined, undefined],
    ])
  })
})
