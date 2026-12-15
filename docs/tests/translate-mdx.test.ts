import {describe, expect, it, vi} from 'vitest'
import {
  computeContentHash,
  diffMdxManifest,
  joinFrontmatter,
  protectFencedCodeBlocks,
  restoreFencedCodeBlocks,
  serializeManifest,
  splitFrontmatter,
  translateMdxContent,
  validateTranslatedMdx,
  type MdxManifest,
} from '../scripts/translate-mdx'

describe('computeContentHash', () => {
  it('returns deterministic SHA-256 hex digests', () => {
    const hashA = computeContentHash('# Hello FormatJS\n')
    const hashB = computeContentHash('# Hello FormatJS\n')
    const hashC = computeContentHash('# Hello FormatJS!\n')

    expect(hashA).toMatch(/^[0-9a-f]{64}$/)
    expect(hashA).toBe(hashB)
    expect(hashA).not.toBe(hashC)
  })
})

describe('protectFencedCodeBlocks and restoreFencedCodeBlocks', () => {
  it('protects and restores standard backtick fences and tsx live meta strings byte-for-byte', () => {
    const md = [
      '# Usage',
      '',
      'Install the package:',
      '',
      '```sh',
      'npm install react-intl',
      '```',
      '',
      'Try it live:',
      '',
      '```tsx live',
      'function App() {',
      '  return <FormattedMessage id="hi" defaultMessage="Hello $& $1" />',
      '}',
      '```',
      '',
      'Done.',
    ].join('\n')

    const {masked, blocks} = protectFencedCodeBlocks(md)

    expect(blocks).toHaveLength(2)
    expect(masked).toContain('FORMATJS_CODE_BLOCK_0')
    expect(masked).toContain('FORMATJS_CODE_BLOCK_1')
    expect(masked).not.toContain('npm install react-intl')
    expect(masked).not.toContain('tsx live')

    expect(restoreFencedCodeBlocks(masked, blocks)).toBe(md)
  })

  it('handles nested 4-backtick fences containing 3-backtick fences', () => {
    const md = [
      'Example markdown:',
      '',
      '````mdx',
      'Here is a code block:',
      '```ts',
      'const x = 1',
      '```',
      '````',
      '',
      'After nested fence.',
    ].join('\n')

    const {masked, blocks} = protectFencedCodeBlocks(md)

    expect(blocks).toHaveLength(1)
    expect(masked).toBe(
      [
        'Example markdown:',
        '',
        'FORMATJS_CODE_BLOCK_0',
        '',
        'After nested fence.',
      ].join('\n')
    )
    expect(restoreFencedCodeBlocks(masked, blocks)).toBe(md)
  })

  it('handles tilde fences', () => {
    const md = [
      'Before tilde:',
      '~~~json',
      '{"hello": "world"}',
      '~~~',
      'After tilde.',
    ].join('\n')

    const {masked, blocks} = protectFencedCodeBlocks(md)

    expect(blocks).toHaveLength(1)
    expect(masked).toContain('FORMATJS_CODE_BLOCK_0')
    expect(masked).not.toContain('"hello"')
    expect(restoreFencedCodeBlocks(masked, blocks)).toBe(md)
  })

  it('handles indented fences up to 3 spaces and inside list items', () => {
    const md = [
      '1. First step:',
      '',
      '   ```ts',
      '   const a = 1',
      '   ```',
      '',
      '   - Nested item:',
      '',
      '     ```sh',
      '     echo "nested"',
      '     ```',
    ].join('\n')

    const {masked, blocks} = protectFencedCodeBlocks(md)

    expect(blocks).toHaveLength(2)
    expect(masked).toContain('   FORMATJS_CODE_BLOCK_0')
    expect(masked).toContain('     FORMATJS_CODE_BLOCK_1')
    expect(restoreFencedCodeBlocks(masked, blocks)).toBe(md)

    // Even if a translator strips leading spaces on the marker line, original block indentation is preserved
    const unindentedMasked = masked
      .replace('   FORMATJS_CODE_BLOCK_0', 'FORMATJS_CODE_BLOCK_0')
      .replace('     FORMATJS_CODE_BLOCK_1', 'FORMATJS_CODE_BLOCK_1')
    expect(restoreFencedCodeBlocks(unindentedMasked, blocks)).toBe(md)
  })

  it('does not treat inline backtick code spans as fences and preserves CRLF', () => {
    const md = 'Use ```foo``` inline.\r\n\r\n```ts\r\nconst x = 1\r\n```\r\n'
    const {masked, blocks} = protectFencedCodeBlocks(md)

    expect(blocks).toHaveLength(1)
    expect(masked).toContain('Use ```foo``` inline.')
    expect(restoreFencedCodeBlocks(masked, blocks)).toBe(md)
  })
})

describe('splitFrontmatter and joinFrontmatter', () => {
  it('splits and rejoins frontmatter while preserving non-translated fields', () => {
    const raw = [
      '---',
      'id: installation',
      'title: Installation Guide',
      'description: How to install FormatJS',
      'slug: /getting-started/installation',
      'sidebar_position: 1',
      '---',
      '',
      '# Installation',
      '',
      'Welcome!',
    ].join('\n')

    const split = splitFrontmatter(raw)
    expect(split.hasFrontmatter).toBe(true)
    expect(split.data).toEqual({
      id: 'installation',
      title: 'Installation Guide',
      description: 'How to install FormatJS',
      slug: '/getting-started/installation',
      sidebar_position: 1,
    })
    expect(split.content).toContain('# Installation')

    const rejoined = joinFrontmatter(
      split.hasFrontmatter,
      {
        ...split.data,
        title: 'Guía de instalación',
        description: 'Cómo instalar FormatJS',
      },
      '\n# Instalación\n\n¡Bienvenido!\n'
    )
    const reparsed = splitFrontmatter(rejoined)
    expect(reparsed.hasFrontmatter).toBe(true)
    expect(reparsed.data).toEqual({
      id: 'installation',
      title: 'Guía de instalación',
      description: 'Cómo instalar FormatJS',
      slug: '/getting-started/installation',
      sidebar_position: 1,
    })
    expect(reparsed.content).toContain('# Instalación')
  })

  it('passes through documents without frontmatter unchanged', () => {
    const raw = '# Title\n\nSome text\n\n---\n\nMore text\n'
    const split = splitFrontmatter(raw)

    expect(split.hasFrontmatter).toBe(false)
    expect(split.data).toEqual({})
    expect(split.content).toBe(raw)
    expect(
      joinFrontmatter(split.hasFrontmatter, split.data, split.content)
    ).toBe(raw)
  })
})

describe('validateTranslatedMdx', () => {
  it('accepts valid MDX with matching code markers and balanced JSX components', () => {
    const source = [
      '# Getting Started',
      '',
      'Mention `<Tabs>` in inline code.',
      '',
      '<Admonition type="tip" title="Pro tip">',
      'Read carefully.',
      '</Admonition>',
      '',
      '<Tabs',
      '  defaultValue="npm"',
      '  values={[{label: "npm", value: "npm"}, {label: "yarn", value: "yarn"}]}',
      '>',
      '<TabItem value="npm">',
      'FORMATJS_CODE_BLOCK_0',
      '</TabItem>',
      '<TabItem value="yarn">',
      'FORMATJS_CODE_BLOCK_1',
      '</TabItem>',
      '</Tabs>',
      '',
      '<IcuEditor message="Hello {name}" />',
    ].join('\n')

    const translated = [
      '# Primeros pasos',
      '',
      'Menciona `<Tabs>` en código en línea.',
      '',
      '<Admonition type="tip" title="Consejo">',
      'Lee con atención.',
      '</Admonition>',
      '',
      '<Tabs',
      '  defaultValue="npm"',
      '  values={[{label: "npm", value: "npm"}, {label: "yarn", value: "yarn"}]}',
      '>',
      '<TabItem value="npm">',
      'FORMATJS_CODE_BLOCK_0',
      '</TabItem>',
      '<TabItem value="yarn">',
      'FORMATJS_CODE_BLOCK_1',
      '</TabItem>',
      '</Tabs>',
      '',
      '<IcuEditor message="Hola {name}" />',
    ].join('\n')

    expect(validateTranslatedMdx(source, translated, 2)).toEqual({valid: true})
  })

  it('rejects empty output', () => {
    const res = validateTranslatedMdx('# Hello', '   \n  ', 0)
    expect(res.valid).toBe(false)
    expect(res.error).toMatch(/empty/i)
  })

  it('rejects missing code block markers', () => {
    const source = 'Intro\nFORMATJS_CODE_BLOCK_0\nFORMATJS_CODE_BLOCK_1'
    const translated = 'Introducción\nFORMATJS_CODE_BLOCK_0'

    const res = validateTranslatedMdx(source, translated, 2)
    expect(res.valid).toBe(false)
    expect(res.error).toMatch(
      /Missing code block marker.*FORMATJS_CODE_BLOCK_1/
    )
  })

  it('rejects duplicate code block markers', () => {
    const source = 'Intro\nFORMATJS_CODE_BLOCK_0'
    const translated =
      'Introducción\nFORMATJS_CODE_BLOCK_0\nFORMATJS_CODE_BLOCK_0'

    const res = validateTranslatedMdx(source, translated, 1)
    expect(res.valid).toBe(false)
    expect(res.error).toMatch(
      /Duplicate code block marker.*FORMATJS_CODE_BLOCK_0/
    )
  })

  it('rejects unexpected code block markers', () => {
    const source = 'Intro\nFORMATJS_CODE_BLOCK_0'
    const translated =
      'Introducción\nFORMATJS_CODE_BLOCK_0\nFORMATJS_CODE_BLOCK_9'

    const res = validateTranslatedMdx(source, translated, 1)
    expect(res.valid).toBe(false)
    expect(res.error).toMatch(
      /Unexpected code block marker.*FORMATJS_CODE_BLOCK_9/
    )
  })

  it('rejects unbalanced JSX component tags', () => {
    const source = '<Admonition type="note">\nNote\n</Admonition>'
    const translated = '<Admonition type="note">\nNota'

    const res = validateTranslatedMdx(source, translated, 0)
    expect(res.valid).toBe(false)
    expect(res.error).toMatch(/Unbalanced <Admonition>/)
  })

  it('rejects mismatched JSX component counts compared to source', () => {
    const source = '<LiveCodeBlock code="x" />\n<IcuEditor />'
    const translated = '<LiveCodeBlock code="x" />'

    const res = validateTranslatedMdx(source, translated, 0)
    expect(res.valid).toBe(false)
    expect(res.error).toMatch(/Mismatched <IcuEditor>/)
  })
})

describe('diffMdxManifest', () => {
  it('queues new, changed, and missing-on-disk files; keeps unchanged; prunes removed', () => {
    const sourceHashes: Record<string, string> = {
      'guides/b.mdx': 'hash-b-new',
      'guides/a.mdx': 'hash-a',
      'guides/c.mdx': 'hash-c',
      'guides/d.mdx': 'hash-d',
    }
    const manifest: MdxManifest = {
      es: {
        'guides/a.mdx': 'hash-a',
        'guides/b.mdx': 'hash-b-old',
        'guides/d.mdx': 'hash-d',
        'guides/obsolete-manifest.mdx': 'hash-old',
      },
    }
    const existingRelPaths = new Set([
      'guides/a.mdx',
      'guides/b.mdx',
      'guides/obsolete-disk.mdx',
    ])

    const diff = diffMdxManifest(sourceHashes, manifest, 'es', existingRelPaths)

    expect(diff.kept).toEqual(['guides/a.mdx'])
    expect(diff.toTranslate).toEqual([
      'guides/b.mdx',
      'guides/c.mdx',
      'guides/d.mdx',
    ])
    expect(diff.removed).toEqual([
      'guides/obsolete-disk.mdx',
      'guides/obsolete-manifest.mdx',
    ])
  })

  it('queues all source files when force is true while still pruning removed', () => {
    const sourceHashes = {'a.mdx': 'h1', 'b.mdx': 'h2'}
    const manifest: MdxManifest = {
      fr: {'a.mdx': 'h1', 'stale.mdx': 'h0'},
    }
    const existing = new Set(['a.mdx', 'stale.mdx'])

    const diff = diffMdxManifest(sourceHashes, manifest, 'fr', existing, {
      force: true,
    })

    expect(diff.toTranslate).toEqual(['a.mdx', 'b.mdx'])
    expect(diff.kept).toEqual([])
    expect(diff.removed).toEqual(['stale.mdx'])
  })
})

describe('serializeManifest', () => {
  it('sorts locales and paths deterministically with 2-space indent and trailing newline', () => {
    const manifestA: MdxManifest = {
      ja: {'z.mdx': '2', 'a.mdx': '1'},
      de: {'b.mdx': '3'},
    }
    const manifestB: MdxManifest = {
      de: {'b.mdx': '3'},
      ja: {'a.mdx': '1', 'z.mdx': '2'},
    }

    const outA = serializeManifest(manifestA)
    const outB = serializeManifest(manifestB)

    expect(outA).toBe(outB)
    expect(outA).toBe(
      `{
  "de": {
    "b.mdx": "3"
  },
  "ja": {
    "a.mdx": "1",
    "z.mdx": "2"
  }
}
`
    )
  })
})

describe('translateMdxContent', () => {
  const baseConfig = {
    apiUrl: 'https://example.invalid/chat/completions',
    apiKey: 'test-key',
    model: 'test-model',
    systemPrompt: 'Translate MDX.',
  }

  function makeResponse(content: string) {
    return new Response(
      JSON.stringify({
        choices: [{message: {content}}],
      }),
      {status: 200, headers: {'Content-Type': 'application/json'}}
    )
  }

  it('translates body and frontmatter title/description while preserving other keys and code blocks', async () => {
    const source = [
      '---',
      'id: intro',
      'title: Introduction',
      'description: Learn FormatJS',
      'sidebar_position: 2',
      '---',
      '',
      '# Introduction',
      '',
      '```tsx live',
      'const msg = "Hello"',
      '```',
    ].join('\n')

    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(
        makeResponse('\n# Introducción\n\nFORMATJS_CODE_BLOCK_0\n')
      )
      .mockResolvedValueOnce(
        makeResponse(
          JSON.stringify({
            title: 'Introducción',
            description: 'Aprende FormatJS',
          })
        )
      )

    const result = await translateMdxContent(source, 'es', {
      ...baseConfig,
      fetchImpl: fetchMock as unknown as typeof fetch,
    })

    expect(fetchMock).toHaveBeenCalledTimes(2)
    const parsed = splitFrontmatter(result)
    expect(parsed.hasFrontmatter).toBe(true)
    expect(parsed.data).toEqual({
      id: 'intro',
      title: 'Introducción',
      description: 'Aprende FormatJS',
      sidebar_position: 2,
    })
    expect(parsed.content).toContain('# Introducción')
    expect(parsed.content).toContain('```tsx live\nconst msg = "Hello"\n```')
  })

  it('retries once with validation error feedback when first attempt drops a code block marker', async () => {
    const source = '# Hello\n\n```sh\nnpm i react-intl\n```\n'

    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(makeResponse('# Hola\n\nSin bloque\n'))
      .mockResolvedValueOnce(
        makeResponse('```mdx\n# Hola\n\nFORMATJS_CODE_BLOCK_0\n```')
      )

    const result = await translateMdxContent(source, 'es', {
      ...baseConfig,
      fetchImpl: fetchMock as unknown as typeof fetch,
    })

    expect(fetchMock).toHaveBeenCalledTimes(2)
    const retryPayload = JSON.parse(String(fetchMock.mock.calls[1][1]?.body))
    expect(retryPayload.messages[1].content).toContain(
      'Missing code block marker'
    )
    expect(result).toBe('# Hola\n\n```sh\nnpm i react-intl\n```')
  })

  it('throws when validation still fails after retry', async () => {
    const source = '<Admonition type="tip">\nHello\n</Admonition>'

    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(makeResponse('<Admonition type="tip">\nHola'))
      .mockResolvedValueOnce(makeResponse('<Admonition type="tip">\nHola'))

    await expect(
      translateMdxContent(source, 'es', {
        ...baseConfig,
        fetchImpl: fetchMock as unknown as typeof fetch,
      })
    ).rejects.toThrow(/MDX validation failed for locale "es" after retry/)

    expect(fetchMock).toHaveBeenCalledTimes(2)
  })
})
