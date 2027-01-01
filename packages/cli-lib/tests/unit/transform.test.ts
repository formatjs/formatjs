import {describe, expect, it, vi} from 'vitest'
import * as native from '#packages/cli-lib/native.js'
import {transformMessages} from '#packages/cli-lib/transform.js'

vi.mock('#packages/cli-lib/native.js', async importOriginal => {
  const actual = await importOriginal<typeof native>()
  return {
    ...actual,
    loadNative: vi.fn(() => actual.loadNative()),
  }
})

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

  it('passes object descriptions to resolveId and hashes them as sorted JSON', () => {
    const objSource = `$t({defaultMessage: 'Save', description: {text: 'Button in the editor', maxLength: 10}})`
    expect(
      transformMessages(objSource, 'a.ts', {
        idInterpolationPattern: '[sha512:contenthash:base64:6]',
      })?.code
    ).toBe(`$t({id: "f3NL2C", defaultMessage: 'Save',})`)

    let seen: string | object | undefined
    transformMessages(objSource, 'a.ts', {}, (_id, _msg, desc) => {
      seen = desc
      return 'custom'
    })
    expect(seen).toEqual({text: 'Button in the editor', maxLength: 10})
  })

  it.each([
    ['malformed JSON', '{not valid json'],
    ['JSON without string kind', '{"kind":123,"message":"bad"}'],
    ['JSON missing kind', '{"message":"bad"}'],
  ])(
    'rethrows original error when native error is %s',
    (_label, errorMessage) => {
      const original = new Error(errorMessage)
      vi.mocked(native.loadNative).mockReturnValueOnce({
        transform() {
          throw original
        },
      } as unknown as ReturnType<typeof native.loadNative>)

      let caught: unknown
      try {
        transformMessages(source, 'a.ts')
      } catch (error) {
        caught = error
      }
      expect(caught).toBe(original)
    }
  )
})
