#!/usr/bin/env node
import {
  existsSync,
  mkdirSync,
  readFileSync,
  realpathSync,
  writeFileSync,
} from 'fs'
import {dirname, join, resolve} from 'path'
import {fileURLToPath, pathToFileURL} from 'url'
import {isStructurallySame, parse} from '@formatjs/icu-messageformat-parser'
import minimist from 'minimist'

export interface SourceMessage {
  defaultMessage: string
  description?: string
}

export type SourceCatalog = Record<string, SourceMessage>

export interface TranslatedMessage {
  defaultMessage: string
}

export type TranslatedCatalog = Record<string, TranslatedMessage>

export interface CatalogDiff {
  toTranslate: SourceCatalog
  kept: TranslatedCatalog
  removed: string[]
}

export interface ValidationResult {
  valid: boolean
  error?: string
}

export interface TranslateClientConfig {
  apiUrl: string
  apiKey: string
  model: string
  systemPrompt: string
  batchSize?: number
  fetchImpl?: typeof fetch
}

export const DEFAULT_LOCALES = [
  'es',
  'fr',
  'de',
  'ja',
  'zh-Hans',
  'pt-BR',
  'ko',
  'ar',
] as const

export const DEFAULT_API_URL =
  'https://models.github.ai/inference/chat/completions'
export const DEFAULT_MODEL = 'openai/gpt-4.1-mini'
export const DEFAULT_BATCH_SIZE = 30
const DEFAULT_SKILL_RELATIVE_PATH = '.agents/skills/translate/SKILL.md'

const FALLBACK_SYSTEM_PROMPT = [
  'Translate UI messages into the requested target locale.',
  'Preserve all ICU MessageFormat syntax, argument names, argument types, rich-text tags, skeletons, and meaning.',
  'Adapt plural categories to valid CLDR categories for the target locale while keeping the required other branch.',
  'Return strictly a JSON object mapping each message id to its translated string.',
].join('\n')

function compareKeys(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0
}

export function normalizeSourceCatalog(source: SourceCatalog): SourceCatalog {
  const sorted: SourceCatalog = {}
  for (const id of Object.keys(source).sort(compareKeys)) {
    const entry = source[id]
    sorted[id] =
      entry.description !== undefined
        ? {
            defaultMessage: entry.defaultMessage,
            description: entry.description,
          }
        : {
            defaultMessage: entry.defaultMessage,
          }
  }
  return sorted
}

export function normalizeTranslatedCatalog(
  catalog: TranslatedCatalog
): TranslatedCatalog {
  const sorted: TranslatedCatalog = {}
  for (const id of Object.keys(catalog).sort(compareKeys)) {
    sorted[id] = {
      defaultMessage: catalog[id].defaultMessage,
    }
  }
  return sorted
}

export function serializeCatalog(
  catalog: SourceCatalog | TranslatedCatalog
): string {
  const sorted: Record<string, SourceMessage | TranslatedMessage> = {}
  for (const id of Object.keys(catalog).sort(compareKeys)) {
    const entry = catalog[id]
    if ('description' in entry && entry.description !== undefined) {
      sorted[id] = {
        defaultMessage: entry.defaultMessage,
        description: entry.description,
      }
    } else {
      sorted[id] = {
        defaultMessage: entry.defaultMessage,
      }
    }
  }
  return `${JSON.stringify(sorted, null, 2)}\n`
}

export function diffCatalog(
  source: SourceCatalog,
  existing: TranslatedCatalog,
  options: {force?: boolean} = {}
): CatalogDiff {
  const {force = false} = options
  const toTranslate: SourceCatalog = {}
  const kept: TranslatedCatalog = {}
  const removed: string[] = []

  const sourceIds = Object.keys(source).sort(compareKeys)
  const sourceIdSet = new Set(sourceIds)

  for (const id of Object.keys(existing).sort(compareKeys)) {
    if (!sourceIdSet.has(id)) {
      removed.push(id)
    }
  }

  for (const id of sourceIds) {
    const existingEntry = existing[id]
    if (
      !force &&
      existingEntry &&
      typeof existingEntry.defaultMessage === 'string'
    ) {
      kept[id] = {defaultMessage: existingEntry.defaultMessage}
    } else {
      const entry = source[id]
      toTranslate[id] =
        entry.description !== undefined
          ? {
              defaultMessage: entry.defaultMessage,
              description: entry.description,
            }
          : {defaultMessage: entry.defaultMessage}
    }
  }

  return {toTranslate, kept, removed}
}

export function validateTranslatedMessage(
  sourceMessage: string,
  translatedMessage: string
): ValidationResult {
  if (typeof translatedMessage !== 'string') {
    return {
      valid: false,
      error: `Expected translated message to be a string, got ${typeof translatedMessage}`,
    }
  }

  let sourceAst
  try {
    sourceAst = parse(sourceMessage)
  } catch (err) {
    return {
      valid: false,
      error: `Failed to parse source ICU message: ${err instanceof Error ? err.message : String(err)}`,
    }
  }

  let translatedAst
  try {
    translatedAst = parse(translatedMessage)
  } catch (err) {
    return {
      valid: false,
      error: `Invalid ICU MessageFormat syntax: ${err instanceof Error ? err.message : String(err)}`,
    }
  }

  try {
    const structural = isStructurallySame(sourceAst, translatedAst)
    if (!structural.success) {
      return {
        valid: false,
        error:
          structural.error?.message ||
          'Translated ICU message structure does not match source message',
      }
    }
  } catch (err) {
    return {
      valid: false,
      error: err instanceof Error ? err.message : String(err),
    }
  }

  return {valid: true}
}

export function parseJsonObjectResponse(raw: string): Record<string, unknown> {
  const trimmed = raw.trim()
  const fenceMatch = trimmed.match(/^```(?:json)?\s*([\s\S]*?)\s*```$/i)
  const jsonText = fenceMatch ? fenceMatch[1] : trimmed
  const parsed = JSON.parse(jsonText)
  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    throw new Error('Model response must be a JSON object mapping id to string')
  }
  return parsed as Record<string, unknown>
}

interface ChatCompletionResponse {
  choices?: Array<{
    message?: {
      content?: string | null
    }
  }>
}

async function requestTranslations(
  locale: string,
  batch: SourceCatalog,
  config: TranslateClientConfig,
  retryErrors?: Record<string, {previous: unknown; error: string}>
): Promise<Record<string, unknown>> {
  const fetchFn = config.fetchImpl ?? fetch

  const instructions = [
    `Target locale: ${locale}`,
    'Translate every message in the input JSON object into the target locale.',
    'Return ONLY a strict JSON object mapping each message id to its translated defaultMessage string: {"<id>": "<translated string>"}.',
    'Include every input id exactly once. Do not wrap values in objects.',
  ]

  if (retryErrors && Object.keys(retryErrors).length > 0) {
    instructions.push(
      'The previous attempt had ICU validation errors. Fix every listed error while preserving all placeholder names, types, and rich-text tags:',
      JSON.stringify(retryErrors, null, 2)
    )
  }

  instructions.push('Input messages:', JSON.stringify(batch, null, 2))

  const response = await fetchFn(config.apiUrl, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      Authorization: `Bearer ${config.apiKey}`,
    },
    body: JSON.stringify({
      model: config.model,
      temperature: 0.1,
      response_format: {type: 'json_object'},
      messages: [
        {role: 'system', content: config.systemPrompt},
        {role: 'user', content: instructions.join('\n\n')},
      ],
    }),
  })

  if (!response.ok) {
    const body = await response.text()
    throw new Error(
      `Translation API request failed (${response.status} ${response.statusText}): ${body}`
    )
  }

  const data = (await response.json()) as ChatCompletionResponse
  const content = data.choices?.[0]?.message?.content
  if (typeof content !== 'string' || !content.trim()) {
    throw new Error('Translation API returned an empty message content')
  }

  return parseJsonObjectResponse(content)
}

function validateBatchResponse(
  batch: SourceCatalog,
  rawTranslations: Record<string, unknown>
): {
  valid: TranslatedCatalog
  invalid: Record<string, {previous: unknown; error: string}>
} {
  const valid: TranslatedCatalog = {}
  const invalid: Record<string, {previous: unknown; error: string}> = {}

  for (const id of Object.keys(batch).sort(compareKeys)) {
    const candidate = rawTranslations[id]
    if (typeof candidate !== 'string') {
      invalid[id] = {
        previous: candidate,
        error:
          candidate === undefined
            ? `Missing translation for message id "${id}"`
            : `Expected string translation for "${id}", got ${typeof candidate}`,
      }
      continue
    }

    const check = validateTranslatedMessage(batch[id].defaultMessage, candidate)
    if (check.valid) {
      valid[id] = {defaultMessage: candidate}
    } else {
      invalid[id] = {
        previous: candidate,
        error: check.error || 'Unknown ICU validation error',
      }
    }
  }

  return {valid, invalid}
}

export async function translateMessagesForLocale(
  locale: string,
  toTranslate: SourceCatalog,
  config: TranslateClientConfig
): Promise<TranslatedCatalog> {
  const ids = Object.keys(toTranslate).sort(compareKeys)
  if (ids.length === 0) {
    return {}
  }

  const batchSize = config.batchSize ?? DEFAULT_BATCH_SIZE
  const translated: TranslatedCatalog = {}
  const permanentFailures: Array<{id: string; error: string}> = []

  for (let i = 0; i < ids.length; i += batchSize) {
    const chunkIds = ids.slice(i, i + batchSize)
    const batch: SourceCatalog = {}
    for (const id of chunkIds) {
      batch[id] = toTranslate[id]
    }

    const firstRaw = await requestTranslations(locale, batch, config)
    const firstResult = validateBatchResponse(batch, firstRaw)
    Object.assign(translated, firstResult.valid)

    const invalidIds = Object.keys(firstResult.invalid)
    if (invalidIds.length > 0) {
      const retryBatch: SourceCatalog = {}
      for (const id of invalidIds) {
        retryBatch[id] = batch[id]
      }

      const retryRaw = await requestTranslations(
        locale,
        retryBatch,
        config,
        firstResult.invalid
      )
      const retryResult = validateBatchResponse(retryBatch, retryRaw)
      Object.assign(translated, retryResult.valid)

      for (const id of Object.keys(retryResult.invalid)) {
        permanentFailures.push({
          id,
          error: retryResult.invalid[id].error,
        })
      }
    }
  }

  if (permanentFailures.length > 0) {
    const details = permanentFailures
      .map(f => `  - ${f.id}: ${f.error}`)
      .join('\n')
    throw new Error(
      `Validation failed for ${permanentFailures.length} message(s) in locale "${locale}" after retry:\n${details}`
    )
  }

  return translated
}

function readJsonFile<T>(filePath: string): T {
  const raw = readFileSync(filePath, 'utf-8')
  return JSON.parse(raw) as T
}

function loadSystemPrompt(skillArg?: string): string {
  if (skillArg) {
    const resolved = resolve(skillArg)
    if (!existsSync(resolved)) {
      throw new Error(`Skill file not found: ${resolved}`)
    }
    return readFileSync(resolved, 'utf-8')
  }

  const candidates = [resolve(process.cwd(), DEFAULT_SKILL_RELATIVE_PATH)]
  if (process.env.BUILD_WORKSPACE_DIRECTORY) {
    candidates.push(
      resolve(
        process.env.BUILD_WORKSPACE_DIRECTORY,
        DEFAULT_SKILL_RELATIVE_PATH
      )
    )
  }

  for (const candidate of candidates) {
    if (existsSync(candidate)) {
      return readFileSync(candidate, 'utf-8')
    }
  }

  return FALLBACK_SYSTEM_PROMPT
}

function writeCatalogFile(
  filePath: string,
  catalog: SourceCatalog | TranslatedCatalog
): void {
  mkdirSync(dirname(filePath), {recursive: true})
  writeFileSync(filePath, serializeCatalog(catalog), 'utf-8')
}

async function main(): Promise<void> {
  const argv = minimist(process.argv.slice(2), {
    string: ['source', 'lang-dir', 'locales', 'skill', 'batch-size'],
    boolean: ['dry-run', 'sync-source', 'force'],
    default: {
      locales: DEFAULT_LOCALES.join(','),
      'dry-run': false,
      'sync-source': false,
      force: false,
    },
  })

  const sourcePath: string | undefined = argv.source
  const langDir: string | undefined = argv['lang-dir']

  if (!sourcePath) {
    console.error('--source parameter is required')
    process.exit(1)
  }
  if (!langDir) {
    console.error('--lang-dir parameter is required')
    process.exit(1)
  }

  const locales = String(argv.locales)
    .split(',')
    .map(l => l.trim())
    .filter(Boolean)
  const dryRun = Boolean(argv['dry-run'])
  const syncSource = Boolean(argv['sync-source'])
  const force = Boolean(argv.force)
  const batchSize = argv['batch-size']
    ? Number.parseInt(argv['batch-size'], 10)
    : DEFAULT_BATCH_SIZE

  if (!Number.isInteger(batchSize) || batchSize <= 0) {
    console.error('--batch-size must be a positive integer')
    process.exit(1)
  }

  const sourceCatalog = normalizeSourceCatalog(
    readJsonFile<SourceCatalog>(resolve(sourcePath))
  )
  const resolvedLangDir = resolve(langDir)

  if (syncSource) {
    const enPath = join(resolvedLangDir, 'en.json')
    if (dryRun) {
      console.log(
        `[dry-run] Would sync ${Object.keys(sourceCatalog).length} source messages to ${enPath}`
      )
    } else {
      writeCatalogFile(enPath, sourceCatalog)
      console.log(
        `Synced ${Object.keys(sourceCatalog).length} source messages to ${enPath}`
      )
    }
  }

  const apiUrl = process.env.TRANSLATE_API_URL || DEFAULT_API_URL
  const apiKey =
    process.env.TRANSLATE_API_KEY ||
    process.env.OPENAI_API_KEY ||
    process.env.GITHUB_TOKEN ||
    ''
  const model = process.env.TRANSLATE_MODEL || DEFAULT_MODEL
  let systemPrompt: string | undefined

  for (const locale of locales) {
    const localePath = join(resolvedLangDir, `${locale}.json`)
    const existing: TranslatedCatalog = existsSync(localePath)
      ? readJsonFile<TranslatedCatalog>(localePath)
      : {}

    const {toTranslate, kept, removed} = diffCatalog(sourceCatalog, existing, {
      force,
    })
    const toTranslateCount = Object.keys(toTranslate).length

    if (toTranslateCount === 0 && removed.length === 0) {
      console.log(
        `[${locale}] Up to date (${Object.keys(kept).length} messages)`
      )
      continue
    }

    if (dryRun) {
      console.log(
        `[dry-run] [${locale}] toTranslate=${toTranslateCount}, kept=${Object.keys(kept).length}, removed=${removed.length}`
      )
      continue
    }

    let newlyTranslated: TranslatedCatalog = {}
    if (toTranslateCount > 0) {
      if (!apiKey) {
        throw new Error(
          'Missing API key. Set TRANSLATE_API_KEY, OPENAI_API_KEY, or GITHUB_TOKEN.'
        )
      }
      if (systemPrompt === undefined) {
        systemPrompt = loadSystemPrompt(argv.skill)
      }

      console.log(
        `[${locale}] Translating ${toTranslateCount} message(s) using ${model}...`
      )
      newlyTranslated = await translateMessagesForLocale(locale, toTranslate, {
        apiUrl,
        apiKey,
        model,
        systemPrompt,
        batchSize,
      })
    }

    const merged = normalizeTranslatedCatalog({
      ...kept,
      ...newlyTranslated,
    })
    writeCatalogFile(localePath, merged)
    console.log(
      `[${locale}] Wrote ${Object.keys(merged).length} message(s) (translated=${toTranslateCount}, kept=${Object.keys(kept).length}, removed=${removed.length})`
    )
  }
}

function isMainModule(): boolean {
  if (!process.argv[1]) {
    return false
  }
  try {
    return (
      realpathSync(fileURLToPath(import.meta.url)) ===
      realpathSync(process.argv[1])
    )
  } catch {
    return import.meta.url === pathToFileURL(process.argv[1]).href
  }
}

if (isMainModule()) {
  main().catch(err => {
    console.error('Translation failed:', err)
    process.exit(1)
  })
}
