import {describe, expect, it, vi} from 'vitest'
import {
  diffCatalog,
  normalizeSourceCatalog,
  normalizeTranslatedCatalog,
  parseJsonObjectResponse,
  serializeCatalog,
  translateMessagesForLocale,
  validateTranslatedMessage,
  type SourceCatalog,
  type TranslatedCatalog,
} from '../scripts/translate-messages'

describe('diffCatalog', () => {
  it('queues missing keys, keeps existing keys, and prunes removed keys', () => {
    const source: SourceCatalog = {
      b: {defaultMessage: 'Beta', description: 'Second item'},
      a: {defaultMessage: 'Alpha'},
      c: {defaultMessage: 'Gamma'},
    }
    const existing: TranslatedCatalog = {
      a: {defaultMessage: 'Alfa'},
      z: {defaultMessage: 'Obsolete'},
      d: {defaultMessage: 'Removed'},
    }

    const diff = diffCatalog(source, existing)

    expect(Object.keys(diff.toTranslate)).toEqual(['b', 'c'])
    expect(diff.toTranslate).toEqual({
      b: {defaultMessage: 'Beta', description: 'Second item'},
      c: {defaultMessage: 'Gamma'},
    })
    expect(diff.kept).toEqual({
      a: {defaultMessage: 'Alfa'},
    })
    expect(diff.removed).toEqual(['d', 'z'])
  })

  it('returns empty toTranslate and removed when catalogs have identical keys', () => {
    const source: SourceCatalog = {
      hello: {defaultMessage: 'Hello'},
      world: {defaultMessage: 'World'},
    }
    const existing: TranslatedCatalog = {
      hello: {defaultMessage: 'Hola'},
      world: {defaultMessage: 'Mundo'},
    }

    const diff = diffCatalog(source, existing)

    expect(diff.toTranslate).toEqual({})
    expect(diff.kept).toEqual(existing)
    expect(diff.removed).toEqual([])
  })

  it('queues all source keys when force is enabled while still pruning removed keys', () => {
    const source: SourceCatalog = {
      a: {defaultMessage: 'Alpha'},
      b: {defaultMessage: 'Beta'},
    }
    const existing: TranslatedCatalog = {
      a: {defaultMessage: 'Alfa'},
      stale: {defaultMessage: 'Stale'},
    }

    const diff = diffCatalog(source, existing, {force: true})

    expect(Object.keys(diff.toTranslate)).toEqual(['a', 'b'])
    expect(diff.kept).toEqual({})
    expect(diff.removed).toEqual(['stale'])
  })
})

describe('validateTranslatedMessage', () => {
  it('accepts valid plain and ICU messages with matching placeholders and tags', () => {
    expect(validateTranslatedMessage('Hello world', 'Hola mundo')).toEqual({
      valid: true,
    })

    expect(
      validateTranslatedMessage(
        'Welcome, {name}! You have {count, number} items on {date, date, short}.',
        'Bienvenido, {name}. El {date, date, short} tienes {count, number} artículos.'
      )
    ).toEqual({valid: true})

    expect(
      validateTranslatedMessage(
        'Read the <link>documentation</link> for {pkg}.',
        'Lee la <link>documentación</link> de {pkg}.'
      )
    ).toEqual({valid: true})
  })

  it('accepts locale-adapted plural categories', () => {
    const source = '{count, plural, one {# package} other {# packages}}'

    // Japanese uses only "other"
    expect(
      validateTranslatedMessage(
        source,
        '{count, plural, other {# 件のパッケージ}}'
      )
    ).toEqual({valid: true})

    // Arabic uses zero, one, two, few, many, other
    expect(
      validateTranslatedMessage(
        source,
        '{count, plural, zero {لا حزم} one {حزمة واحدة} two {حزمتان} few {# حزم} many {# حزمة} other {# حزمة}}'
      )
    ).toEqual({valid: true})
  })

  it('rejects missing placeholders', () => {
    const result = validateTranslatedMessage('Hello, {name}!', 'Hola!')
    expect(result.valid).toBe(false)
    expect(result.error).toMatch(/variable/i)
  })

  it('rejects renamed placeholders', () => {
    const result = validateTranslatedMessage(
      'Hello, {name}!',
      'Hola, {nombre}!'
    )
    expect(result.valid).toBe(false)
    expect(result.error).toMatch(/Missing variable name/i)
  })

  it('rejects conflicting placeholder types', () => {
    const result = validateTranslatedMessage(
      'Total: {count, number}',
      'Total: {count}'
    )
    expect(result.valid).toBe(false)
    expect(result.error).toMatch(/conflicting types/i)
  })

  it('rejects broken ICU syntax', () => {
    const unclosed = validateTranslatedMessage('Hello {name}', 'Hola {name')
    expect(unclosed.valid).toBe(false)
    expect(unclosed.error).toMatch(/Invalid ICU MessageFormat syntax/i)

    const missingOther = validateTranslatedMessage(
      '{count, plural, one {# item} other {# items}}',
      '{count, plural, one {# artículo}}'
    )
    expect(missingOther.valid).toBe(false)
    expect(missingOther.error).toMatch(/Invalid ICU MessageFormat syntax/i)
  })

  it('rejects extra rich-text tags not present in source', () => {
    const result = validateTranslatedMessage(
      'Click here to continue.',
      'Haz <b>clic</b> aquí para continuar.'
    )
    expect(result.valid).toBe(false)
    expect(result.error).toMatch(/variable/i)
  })

  it('rejects missing rich-text tags present in source', () => {
    const result = validateTranslatedMessage(
      'Click <link>here</link>.',
      'Haz clic aquí.'
    )
    expect(result.valid).toBe(false)
    expect(result.error).toMatch(/variable/i)
  })
})

describe('deterministic JSON serialization', () => {
  it('sorts keys in code-unit order and ends with a single trailing newline', () => {
    const catalogA: TranslatedCatalog = {
      zKey: {defaultMessage: 'Z'},
      aKey: {defaultMessage: 'A'},
      BKey: {defaultMessage: 'B'},
    }
    const catalogB: TranslatedCatalog = {
      aKey: {defaultMessage: 'A'},
      BKey: {defaultMessage: 'B'},
      zKey: {defaultMessage: 'Z'},
    }

    const serializedA = serializeCatalog(catalogA)
    const serializedB = serializeCatalog(catalogB)

    expect(serializedA).toBe(serializedB)
    expect(serializedA.endsWith('\n')).toBe(true)
    expect(serializedA.endsWith('\n\n')).toBe(false)
    expect(Object.keys(JSON.parse(serializedA))).toEqual([
      'BKey',
      'aKey',
      'zKey',
    ])
  })

  it('normalizes source and translated catalogs deterministically', () => {
    const source = normalizeSourceCatalog({
      b: {description: 'B desc', defaultMessage: 'Beta'},
      a: {defaultMessage: 'Alpha'},
    })

    expect(serializeCatalog(source)).toBe(
      `{
  "a": {
    "defaultMessage": "Alpha"
  },
  "b": {
    "defaultMessage": "Beta",
    "description": "B desc"
  }
}
`
    )

    const translated = normalizeTranslatedCatalog({
      b: {defaultMessage: 'Beta'},
      a: {defaultMessage: 'Alpha'},
    })
    expect(serializeCatalog(translated)).toBe(
      `{
  "a": {
    "defaultMessage": "Alpha"
  },
  "b": {
    "defaultMessage": "Beta"
  }
}
`
    )
  })
})

describe('parseJsonObjectResponse', () => {
  it('parses plain and fenced JSON objects', () => {
    expect(parseJsonObjectResponse('{"a": "Hola"}')).toEqual({a: 'Hola'})
    expect(parseJsonObjectResponse('```json\n{"a": "Hola"}\n```')).toEqual({
      a: 'Hola',
    })
  })
})

describe('translateMessagesForLocale', () => {
  it('skips API calls when there are no messages to translate', async () => {
    const fetchMock = vi.fn()
    const result = await translateMessagesForLocale(
      'es',
      {},
      {
        apiUrl: 'https://example.invalid/chat/completions',
        apiKey: 'test-key',
        model: 'test-model',
        systemPrompt: 'Translate',
        fetchImpl: fetchMock as unknown as typeof fetch,
      }
    )

    expect(result).toEqual({})
    expect(fetchMock).not.toHaveBeenCalled()
  })

  it('retries invalid translations once with validation error feedback', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(
        new Response(
          JSON.stringify({
            choices: [
              {
                message: {
                  content: JSON.stringify({
                    ok: 'Hola',
                    bad: 'Bienvenido',
                  }),
                },
              },
            ],
          }),
          {status: 200, headers: {'Content-Type': 'application/json'}}
        )
      )
      .mockResolvedValueOnce(
        new Response(
          JSON.stringify({
            choices: [
              {
                message: {
                  content: JSON.stringify({
                    bad: 'Bienvenido, {name}',
                  }),
                },
              },
            ],
          }),
          {status: 200, headers: {'Content-Type': 'application/json'}}
        )
      )

    const result = await translateMessagesForLocale(
      'es',
      {
        ok: {defaultMessage: 'Hello'},
        bad: {defaultMessage: 'Welcome, {name}'},
      },
      {
        apiUrl: 'https://example.invalid/chat/completions',
        apiKey: 'test-key',
        model: 'test-model',
        systemPrompt: 'Translate',
        fetchImpl: fetchMock as unknown as typeof fetch,
      }
    )

    expect(fetchMock).toHaveBeenCalledTimes(2)
    const retryBody = JSON.parse(String(fetchMock.mock.calls[1][1]?.body))
    expect(retryBody.messages[1].content).toContain(
      'Different number of variables'
    )
    expect(result).toEqual({
      ok: {defaultMessage: 'Hola'},
      bad: {defaultMessage: 'Bienvenido, {name}'},
    })
  })

  it('throws when a translation remains invalid after retry', async () => {
    const invalidResponse = () =>
      new Response(
        JSON.stringify({
          choices: [
            {
              message: {
                content: JSON.stringify({
                  broken: 'Hola {name',
                }),
              },
            },
          ],
        }),
        {status: 200, headers: {'Content-Type': 'application/json'}}
      )

    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(invalidResponse())
      .mockResolvedValueOnce(invalidResponse())

    await expect(
      translateMessagesForLocale(
        'es',
        {broken: {defaultMessage: 'Hello {name}'}},
        {
          apiUrl: 'https://example.invalid/chat/completions',
          apiKey: 'test-key',
          model: 'test-model',
          systemPrompt: 'Translate',
          fetchImpl: fetchMock as unknown as typeof fetch,
        }
      )
    ).rejects.toThrow(/Validation failed for 1 message\(s\) in locale "es"/)

    expect(fetchMock).toHaveBeenCalledTimes(2)
  })
})
