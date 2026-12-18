import {mkdtemp, rm, writeFile} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {afterAll, beforeAll, describe, expect, it} from 'vitest'
import {compile, type PseudoLocale} from '#packages/cli-lib/compile.js'

const pseudoLocales: Array<{name: string; pseudoLocale: PseudoLocale}> = [
  {name: 'en-LS', pseudoLocale: 'xx-LS'},
  {name: 'en-AC', pseudoLocale: 'xx-AC'},
  {name: 'en-HA', pseudoLocale: 'xx-HA'},
  {name: 'en-XA', pseudoLocale: 'en-XA'},
  {name: 'en-XB', pseudoLocale: 'en-XB'},
]

const messages = {
  literal: 'Find Help Online',
  noLeadingLiteral: '{foo} bar',
  leadingLiteral: 'foo {bar}',
  plural: 'foo {bar, plural, =1 {1 bar} other {# bars}}',
  trailingTag: 'Foo <a>bar</a>',
  noLiteral: '{foo}',
}

let testDir: string
let inputFile: string

beforeAll(async () => {
  testDir = await mkdtemp(join(tmpdir(), 'formatjs-pseudo-locale-'))
  inputFile = join(testDir, 'messages.json')
  await writeFile(inputFile, JSON.stringify(messages))
})

afterAll(async () => {
  await rm(testDir, {force: true, recursive: true})
})

for (const {name, pseudoLocale} of pseudoLocales) {
  describe(`pseudo-locale ${name}`, () => {
    let compiled: Record<string, unknown>

    beforeAll(async () => {
      compiled = JSON.parse(
        await compile([inputFile], {
          ast: true,
          format: 'simple',
          pseudoLocale,
        })
      )
    })

    it('works with a string literal', () => {
      expect(compiled.literal).toMatchSnapshot()
    })

    it('works with message that does not start with a literal element', () => {
      expect(compiled.noLeadingLiteral).toMatchSnapshot()
    })

    it('works with a message that starts with a literal element', () => {
      expect(compiled.leadingLiteral).toMatchSnapshot()
    })

    it('works with a message that has a plural element', () => {
      expect(compiled.plural).toMatchSnapshot()
    })

    it('works with messages that ends with a tag', () => {
      expect(compiled.trailingTag).toMatchSnapshot()
    })

    it('works with message that does not contain a literal element', () => {
      expect(compiled.noLiteral).toMatchSnapshot()
    })
  })
}
