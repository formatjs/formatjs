import {mkdtempSync, rmSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {describe, expect, it} from 'vitest'
import {verifyWithNative} from '#packages/cli-lib/native.js'

function verifyJavaPrintf(
  catalogs: Record<string, unknown>,
  sourceLocale: string
) {
  const directory = mkdtempSync(join(tmpdir(), 'formatjs-java-printf-'))
  try {
    const filePaths = Object.entries(catalogs).map(([locale, content]) => {
      const fullPath = join(directory, `${locale}.json`)
      writeFileSync(fullPath, JSON.stringify(content))
      return fullPath
    })
    return verifyWithNative(filePaths, {
      sourceLocale,
      structuralEquality: true,
      messageSyntax: 'java-printf',
    }).issues
  } finally {
    rmSync(directory, {recursive: true, force: true})
  }
}

describe('Java printf native verification', () => {
  it('round-trips catalogs and structured diagnostics through the Rust binding', () => {
    expect(
      verifyJavaPrintf(
        {
          en: {message: '%s %d'},
          fr: {message: '%2$d %1$s %<s'},
        },
        'en'
      )
    ).toEqual([])
    expect(
      verifyJavaPrintf(
        {
          en: {screen: {title: '%s %d'}},
          fr: {screen: {title: '%1$d'}},
        },
        'en'
      )
    ).toEqual([
      {
        locale: 'fr',
        messageId: 'screen.title',
        error:
          'Incompatible argument 1: {String} vs {Integer}; Missing argument 2',
      },
    ])
  })

  it('reports source syntax and malformed catalog locations without exiting Node', () => {
    expect(verifyJavaPrintf({en: {invalid: '%q'}, fr: {}}, 'en')).toEqual([
      {
        locale: 'en',
        messageId: 'invalid',
        error:
          "Invalid Java printf syntax: UnknownConversion('q') at bytes 0..2",
      },
    ])
    expect(() => verifyJavaPrintf({en: {list: ['%s']}}, 'en')).toThrow(
      /locale en.*string at list/
    )
    expect(() => verifyJavaPrintf({fr: {}}, 'en')).toThrow(
      /Missing source en.json/
    )
  })
})
