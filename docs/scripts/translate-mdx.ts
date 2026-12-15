#!/usr/bin/env node
import {createHash} from 'crypto'
import {
  existsSync,
  mkdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from 'fs'
import {dirname, join, resolve} from 'path'
import {fileURLToPath, pathToFileURL} from 'url'
import glob from 'fast-glob'
import matter from 'gray-matter'
import minimist from 'minimist'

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
const DEFAULT_SKILL_RELATIVE_PATH = '.agents/skills/translate/SKILL.md'

export const FORMATJS_MDX_COMPONENTS = [
  'Admonition',
  'Tabs',
  'TabItem',
  'IcuEditor',
  'LiveCodeBlock',
] as const

const CODE_BLOCK_MARKER_PREFIX = 'FORMATJS_CODE_BLOCK_'

const FALLBACK_SYSTEM_PROMPT = [
  'Translate technical documentation into the requested target locale.',
  'Preserve source meaning, product terminology, Markdown/MDX structure, and all code identifiers.',
].join('\n')

const MDX_SYSTEM_INSTRUCTIONS = [
  '## MDX Documentation Translation Rules',
  '- Translate prose, headings, list items, table cell text, link text, and human-readable JSX text/props (such as Admonition titles or TabItem labels) into the target locale.',
  `- Preserve every ${CODE_BLOCK_MARKER_PREFIX}<index> placeholder line verbatim and in the exact same position. Do not translate, duplicate, omit, or alter any placeholder.`,
  `- Preserve all MDX/JSX component tags (${FORMATJS_MDX_COMPONENTS.join(', ')}), their nesting, self-closing syntax, and non-prose attributes (such as type, groupId, defaultValue, value).`,
  '- Keep inline code spans (`...`), URLs, file paths, CLI flags, package names, API identifiers, and Markdown syntax intact.',
  '- Return ONLY the translated MDX document without wrapping it in an extra outer markdown code fence.',
].join('\n')

export type MdxManifest = Record<string, Record<string, string>>

export interface MdxValidationResult {
  valid: boolean
  error?: string
}

export interface MdxManifestDiff {
  toTranslate: string[]
  kept: string[]
  removed: string[]
}

export interface MdxTranslateClientConfig {
  apiUrl: string
  apiKey: string
  model: string
  systemPrompt: string
  fetchImpl?: typeof fetch
}

interface ChatCompletionResponse {
  choices?: Array<{
    message?: {
      content?: string | null
    }
  }>
}

function compareKeys(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0
}

export function computeContentHash(content: string): string {
  return createHash('sha256').update(content, 'utf-8').digest('hex')
}

export function protectFencedCodeBlocks(markdown: string): {
  masked: string
  blocks: string[]
} {
  const lines = markdown.split('\n')
  const maskedLines: string[] = []
  const blocks: string[] = []

  let inFence = false
  let fenceChar = ''
  let fenceLength = 0
  let fenceIndent = ''
  let currentBlockLines: string[] = []

  for (const rawLine of lines) {
    const lineNoCr = rawLine.endsWith('\r') ? rawLine.slice(0, -1) : rawLine
    const lineCr = rawLine.endsWith('\r') ? '\r' : ''

    if (!inFence) {
      const openMatch = lineNoCr.match(/^([ \t]*)(`{3,}|~{3,})(.*)$/)
      if (openMatch) {
        const [, indent, fence, info] = openMatch
        // Per CommonMark, backtick fence info strings cannot contain backticks
        if (fence[0] === '`' && info.includes('`')) {
          maskedLines.push(rawLine)
          continue
        }
        inFence = true
        fenceChar = fence[0]
        fenceLength = fence.length
        fenceIndent = indent
        currentBlockLines = [rawLine]
        continue
      }
      maskedLines.push(rawLine)
    } else {
      currentBlockLines.push(rawLine)
      const closePattern = new RegExp(
        `^[ \\t]*${fenceChar}{${fenceLength},}[ \\t]*$`
      )
      if (closePattern.test(lineNoCr)) {
        const blockIndex = blocks.length
        blocks.push(currentBlockLines.join('\n'))
        maskedLines.push(
          `${fenceIndent}${CODE_BLOCK_MARKER_PREFIX}${blockIndex}${lineCr}`
        )
        inFence = false
        fenceChar = ''
        fenceLength = 0
        fenceIndent = ''
        currentBlockLines = []
      }
    }
  }

  // Handle unclosed fence at EOF
  if (inFence && currentBlockLines.length > 0) {
    const blockIndex = blocks.length
    blocks.push(currentBlockLines.join('\n'))
    maskedLines.push(`${fenceIndent}${CODE_BLOCK_MARKER_PREFIX}${blockIndex}`)
  }

  return {
    masked: maskedLines.join('\n'),
    blocks,
  }
}

export function restoreFencedCodeBlocks(
  masked: string,
  blocks: string[]
): string {
  if (blocks.length === 0) {
    return masked
  }

  const standalonePattern = new RegExp(
    `^[ \\t]*${CODE_BLOCK_MARKER_PREFIX}(\\d+)[ \\t]*\\r?$`
  )
  const inlinePattern = new RegExp(`${CODE_BLOCK_MARKER_PREFIX}(\\d+)`, 'g')

  return masked
    .split('\n')
    .map(line => {
      const standaloneMatch = line.match(standalonePattern)
      if (standaloneMatch) {
        const idx = Number.parseInt(standaloneMatch[1], 10)
        if (idx >= 0 && idx < blocks.length) {
          return blocks[idx]
        }
      }
      return line.replace(inlinePattern, (full, idxStr: string) => {
        const idx = Number.parseInt(idxStr, 10)
        return idx >= 0 && idx < blocks.length ? blocks[idx] : full
      })
    })
    .join('\n')
}

export function splitFrontmatter(raw: string): {
  hasFrontmatter: boolean
  data: Record<string, unknown>
  content: string
} {
  if (!/^---\r?\n/.test(raw) || !matter.test(raw)) {
    return {
      hasFrontmatter: false,
      data: {},
      content: raw,
    }
  }

  const parsed = matter(raw)
  return {
    hasFrontmatter: true,
    data: {...(parsed.data as Record<string, unknown>)},
    content: parsed.content,
  }
}

export function joinFrontmatter(
  hasFrontmatter: boolean,
  data: Record<string, unknown>,
  content: string
): string {
  if (!hasFrontmatter) {
    return content
  }
  return matter.stringify(content, data)
}

function stripInlineCodeSpans(markdown: string): string {
  let result = ''
  let i = 0
  while (i < markdown.length) {
    if (markdown[i] === '`') {
      let ticks = 0
      while (i + ticks < markdown.length && markdown[i + ticks] === '`') {
        ticks++
      }
      const delimiter = '`'.repeat(ticks)
      const closeIndex = markdown.indexOf(delimiter, i + ticks)
      if (closeIndex !== -1) {
        i = closeIndex + ticks
        continue
      }
    }
    result += markdown[i]
    i++
  }
  return result
}

interface ComponentTagCounts {
  open: number
  close: number
  selfClosing: number
}

function countJsxComponentTags(
  markdown: string,
  components: readonly string[]
): Record<string, ComponentTagCounts> {
  const cleaned = stripInlineCodeSpans(markdown)
  const counts: Record<string, ComponentTagCounts> = {}
  for (const name of components) {
    counts[name] = {open: 0, close: 0, selfClosing: 0}
  }

  let i = 0
  while (i < cleaned.length) {
    if (cleaned[i] !== '<') {
      i++
      continue
    }

    // Closing tag: </ComponentName>
    if (cleaned[i + 1] === '/') {
      let matchedClose = false
      for (const name of components) {
        if (cleaned.startsWith(name, i + 2)) {
          const afterName = i + 2 + name.length
          const restMatch = cleaned.slice(afterName).match(/^[ \t\r\n]*>/)
          if (restMatch) {
            counts[name].close++
            i = afterName + restMatch[0].length
            matchedClose = true
            break
          }
        }
      }
      if (!matchedClose) {
        i++
      }
      continue
    }

    // Opening or self-closing tag: <ComponentName ...>
    let matchedOpen = false
    for (const name of components) {
      if (cleaned.startsWith(name, i + 1)) {
        const afterName = i + 1 + name.length
        const nextChar = cleaned[afterName]
        if (
          nextChar === '>' ||
          nextChar === '/' ||
          nextChar === ' ' ||
          nextChar === '\t' ||
          nextChar === '\n' ||
          nextChar === '\r'
        ) {
          // Scan to matching '>' at braceDepth 0 and outside quotes
          let j = afterName
          let braceDepth = 0
          let quote: string | null = null
          let closed = false

          while (j < cleaned.length) {
            const ch = cleaned[j]
            if (quote) {
              if (ch === '\\') {
                j += 2
                continue
              }
              if (ch === quote) {
                quote = null
              }
              j++
              continue
            }

            if (ch === '"' || ch === "'" || ch === '`') {
              quote = ch
              j++
              continue
            }

            if (ch === '{') {
              braceDepth++
              j++
              continue
            }

            if (ch === '}') {
              if (braceDepth > 0) {
                braceDepth--
              }
              j++
              continue
            }

            if (ch === '>' && braceDepth === 0) {
              let prev = j - 1
              while (prev >= afterName && /\s/.test(cleaned[prev])) {
                prev--
              }
              if (cleaned[prev] === '/') {
                counts[name].selfClosing++
              } else {
                counts[name].open++
              }
              i = j + 1
              closed = true
              break
            }
            j++
          }

          if (!closed) {
            i = afterName
          }
          matchedOpen = true
          break
        }
      }
    }

    if (!matchedOpen) {
      i++
    }
  }

  return counts
}

export function validateTranslatedMdx(
  sourceMasked: string,
  translatedMasked: string,
  expectedBlockCount: number
): MdxValidationResult {
  if (typeof translatedMasked !== 'string' || !translatedMasked.trim()) {
    return {
      valid: false,
      error: 'Translated MDX output is empty',
    }
  }

  const markerRegex = new RegExp(`${CODE_BLOCK_MARKER_PREFIX}\\w*`, 'g')
  const validMarkerRegex = new RegExp(`^${CODE_BLOCK_MARKER_PREFIX}(\\d+)$`)
  const seenCounts = new Array<number>(expectedBlockCount).fill(0)

  const matches = translatedMasked.match(markerRegex) ?? []
  for (const token of matches) {
    const validMatch = token.match(validMarkerRegex)
    if (!validMatch) {
      return {
        valid: false,
        error: `Unexpected code block marker "${token}"`,
      }
    }
    const idx = Number.parseInt(validMatch[1], 10)
    if (idx < 0 || idx >= expectedBlockCount) {
      return {
        valid: false,
        error: `Unexpected code block marker "${token}" (expected indices 0..${Math.max(0, expectedBlockCount - 1)})`,
      }
    }
    seenCounts[idx]++
  }

  for (let i = 0; i < expectedBlockCount; i++) {
    if (seenCounts[i] === 0) {
      return {
        valid: false,
        error: `Missing code block marker "${CODE_BLOCK_MARKER_PREFIX}${i}"`,
      }
    }
    if (seenCounts[i] > 1) {
      return {
        valid: false,
        error: `Duplicate code block marker "${CODE_BLOCK_MARKER_PREFIX}${i}" (appeared ${seenCounts[i]} times)`,
      }
    }
  }

  const sourceCounts = countJsxComponentTags(
    sourceMasked,
    FORMATJS_MDX_COMPONENTS
  )
  const translatedCounts = countJsxComponentTags(
    translatedMasked,
    FORMATJS_MDX_COMPONENTS
  )

  for (const component of FORMATJS_MDX_COMPONENTS) {
    const src = sourceCounts[component]
    const dst = translatedCounts[component]

    if (dst.open !== dst.close) {
      return {
        valid: false,
        error: `Unbalanced <${component}> JSX tags in translation (open=${dst.open}, close=${dst.close})`,
      }
    }

    if (
      dst.open !== src.open ||
      dst.close !== src.close ||
      dst.selfClosing !== src.selfClosing
    ) {
      return {
        valid: false,
        error: `Mismatched <${component}> JSX component count (expected open=${src.open}, close=${src.close}, selfClosing=${src.selfClosing}; got open=${dst.open}, close=${dst.close}, selfClosing=${dst.selfClosing})`,
      }
    }
  }

  return {valid: true}
}

export function diffMdxManifest(
  sourceHashes: Record<string, string>,
  manifest: MdxManifest,
  locale: string,
  existingRelPaths: Set<string>,
  options: {force?: boolean} = {}
): MdxManifestDiff {
  const {force = false} = options
  const sourcePaths = Object.keys(sourceHashes).sort(compareKeys)
  const sourcePathSet = new Set(sourcePaths)
  const localeManifest = manifest[locale] ?? {}

  const removedSet = new Set<string>()
  for (const existingPath of existingRelPaths) {
    if (!sourcePathSet.has(existingPath)) {
      removedSet.add(existingPath)
    }
  }
  for (const manifestPath of Object.keys(localeManifest)) {
    if (!sourcePathSet.has(manifestPath)) {
      removedSet.add(manifestPath)
    }
  }

  const toTranslate: string[] = []
  const kept: string[] = []

  for (const relPath of sourcePaths) {
    if (
      !force &&
      existingRelPaths.has(relPath) &&
      localeManifest[relPath] === sourceHashes[relPath]
    ) {
      kept.push(relPath)
    } else {
      toTranslate.push(relPath)
    }
  }

  return {
    toTranslate,
    kept,
    removed: Array.from(removedSet).sort(compareKeys),
  }
}

export function serializeManifest(manifest: MdxManifest): string {
  const sorted: MdxManifest = {}
  for (const locale of Object.keys(manifest).sort(compareKeys)) {
    const entries = manifest[locale]
    const sortedEntries: Record<string, string> = {}
    for (const relPath of Object.keys(entries).sort(compareKeys)) {
      sortedEntries[relPath] = entries[relPath]
    }
    sorted[locale] = sortedEntries
  }
  return `${JSON.stringify(sorted, null, 2)}\n`
}

function stripOuterMarkdownFence(text: string): string {
  const trimmed = text.trim()
  const match = trimmed.match(
    /^```(?:mdx|markdown|md)?\r?\n([\s\S]*?)\r?\n```$/
  )
  return match ? match[1] : text
}

async function callChatCompletion(
  config: MdxTranslateClientConfig,
  userPrompt: string,
  jsonMode = false
): Promise<string> {
  const fetchFn = config.fetchImpl ?? fetch

  const payload: Record<string, unknown> = {
    model: config.model,
    temperature: 0.1,
    messages: [
      {role: 'system', content: config.systemPrompt},
      {role: 'user', content: userPrompt},
    ],
  }
  if (jsonMode) {
    payload.response_format = {type: 'json_object'}
  }

  const response = await fetchFn(config.apiUrl, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      Authorization: `Bearer ${config.apiKey}`,
    },
    body: JSON.stringify(payload),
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

  return content
}

async function translateFrontmatterFields(
  fields: Record<string, string>,
  targetLocale: string,
  config: MdxTranslateClientConfig
): Promise<Record<string, string>> {
  const prompt = [
    `Target locale: ${targetLocale}`,
    'Translate the documentation frontmatter fields in the JSON object below into the target locale.',
    'Return ONLY a strict JSON object with the exact same keys and translated string values.',
    JSON.stringify(fields, null, 2),
  ].join('\n\n')

  const raw = await callChatCompletion(config, prompt, true)
  const trimmed = raw.trim()
  const fenceMatch = trimmed.match(/^```(?:json)?\s*([\s\S]*?)\s*```$/i)
  const parsed = JSON.parse(fenceMatch ? fenceMatch[1] : trimmed) as Record<
    string,
    unknown
  >

  const result: Record<string, string> = {}
  for (const key of Object.keys(fields)) {
    const translatedVal = parsed[key]
    result[key] =
      typeof translatedVal === 'string' && translatedVal.trim()
        ? translatedVal
        : fields[key]
  }
  return result
}

export async function translateMdxContent(
  sourceRaw: string,
  targetLocale: string,
  config: MdxTranslateClientConfig
): Promise<string> {
  const {hasFrontmatter, data, content} = splitFrontmatter(sourceRaw)
  const {masked, blocks} = protectFencedCodeBlocks(content)

  const buildBodyPrompt = (retryError?: string, previousOutput?: string) => {
    const parts = [
      `Target locale: ${targetLocale}`,
      'Translate the following MDX documentation content into the target locale.',
      `Preserve every ${CODE_BLOCK_MARKER_PREFIX}<index> placeholder line verbatim and keep all JSX component tags balanced and unchanged.`,
    ]
    if (retryError) {
      parts.push(
        `The previous translation failed validation with the following error:\n${retryError}\nPlease fix this error and return the complete corrected MDX translation.`,
        previousOutput ? `Previous output:\n${previousOutput}` : ''
      )
    }
    parts.push('Source MDX:', masked)
    return parts.filter(Boolean).join('\n\n')
  }

  let translatedMasked = stripOuterMarkdownFence(
    await callChatCompletion(config, buildBodyPrompt())
  )
  let validation = validateTranslatedMdx(
    masked,
    translatedMasked,
    blocks.length
  )

  if (!validation.valid) {
    translatedMasked = stripOuterMarkdownFence(
      await callChatCompletion(
        config,
        buildBodyPrompt(validation.error, translatedMasked)
      )
    )
    validation = validateTranslatedMdx(masked, translatedMasked, blocks.length)
    if (!validation.valid) {
      throw new Error(
        `MDX validation failed for locale "${targetLocale}" after retry: ${validation.error}`
      )
    }
  }

  const restoredContent = restoreFencedCodeBlocks(translatedMasked, blocks)

  const translatedData: Record<string, unknown> = {...data}
  if (hasFrontmatter) {
    const fmToTranslate: Record<string, string> = {}
    if (typeof data.title === 'string' && data.title.trim()) {
      fmToTranslate.title = data.title
    }
    if (typeof data.description === 'string' && data.description.trim()) {
      fmToTranslate.description = data.description
    }
    if (Object.keys(fmToTranslate).length > 0) {
      const translatedFields = await translateFrontmatterFields(
        fmToTranslate,
        targetLocale,
        config
      )
      Object.assign(translatedData, translatedFields)
    }
  }

  return joinFrontmatter(hasFrontmatter, translatedData, restoredContent)
}

function loadSystemPrompt(skillArg?: string): string {
  let basePrompt = FALLBACK_SYSTEM_PROMPT

  if (skillArg) {
    const resolved = resolve(skillArg)
    if (!existsSync(resolved)) {
      throw new Error(`Skill file not found: ${resolved}`)
    }
    basePrompt = readFileSync(resolved, 'utf-8')
  } else {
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
        basePrompt = readFileSync(candidate, 'utf-8')
        break
      }
    }
  }

  return `${basePrompt.trim()}\n\n${MDX_SYSTEM_INSTRUCTIONS}`
}

function loadManifest(manifestPath: string): MdxManifest {
  if (!existsSync(manifestPath)) {
    return {}
  }
  const raw = readFileSync(manifestPath, 'utf-8')
  const parsed = JSON.parse(raw) as unknown
  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    return {}
  }
  return parsed as MdxManifest
}

function writeManifest(manifestPath: string, manifest: MdxManifest): void {
  mkdirSync(dirname(manifestPath), {recursive: true})
  writeFileSync(manifestPath, serializeManifest(manifest), 'utf-8')
}

function collectSourceMdxFiles(
  docsDir: string,
  generatedDocsDir?: string
): Map<string, string> {
  const files = new Map<string, string>()

  const scanDir = (dirPath: string) => {
    const resolvedDir = resolve(dirPath)
    if (!existsSync(resolvedDir)) {
      return
    }
    const relPaths = glob.sync('**/*.mdx', {
      cwd: resolvedDir,
      onlyFiles: true,
    })
    for (const relPath of relPaths.sort(compareKeys)) {
      const posixRel = relPath.replace(/\\/g, '/')
      files.set(posixRel, join(resolvedDir, relPath))
    }
  }

  scanDir(docsDir)
  if (generatedDocsDir) {
    scanDir(generatedDocsDir)
  }

  return files
}

function collectExistingLocaleMdxFiles(localeDir: string): Set<string> {
  if (!existsSync(localeDir)) {
    return new Set()
  }
  const relPaths = glob.sync('**/*.mdx', {
    cwd: localeDir,
    onlyFiles: true,
  })
  return new Set(relPaths.map(p => p.replace(/\\/g, '/')))
}

async function main(): Promise<void> {
  const argv = minimist(process.argv.slice(2), {
    string: [
      'docs-dir',
      'generated-docs-dir',
      'out-dir',
      'locales',
      'max-files',
      'api-url',
      'model',
      'skill',
    ],
    boolean: ['force', 'dry-run'],
    default: {
      'docs-dir': 'docs/src/docs',
      'out-dir': 'docs/src/docs-i18n',
      locales: DEFAULT_LOCALES.join(','),
      force: false,
      'dry-run': false,
    },
  })

  const docsDir = resolve(String(argv['docs-dir']))
  const generatedDocsDir = argv['generated-docs-dir']
    ? resolve(String(argv['generated-docs-dir']))
    : undefined
  const outDir = resolve(String(argv['out-dir']))
  const locales = String(argv.locales)
    .split(',')
    .map(l => l.trim())
    .filter(Boolean)
  const force = Boolean(argv.force)
  const dryRun = Boolean(argv['dry-run'])

  let maxFiles: number | undefined
  if (
    argv['max-files'] !== undefined &&
    String(argv['max-files']).trim() !== ''
  ) {
    maxFiles = Number.parseInt(String(argv['max-files']), 10)
    if (!Number.isInteger(maxFiles) || maxFiles <= 0) {
      console.error('--max-files must be a positive integer')
      process.exit(1)
    }
  }

  const sourceFiles = collectSourceMdxFiles(docsDir, generatedDocsDir)
  const sourceContents = new Map<string, string>()
  const sourceHashes: Record<string, string> = {}

  for (const [relPath, absPath] of sourceFiles.entries()) {
    const raw = readFileSync(absPath, 'utf-8')
    sourceContents.set(relPath, raw)
    sourceHashes[relPath] = computeContentHash(raw)
  }

  const manifestPath = join(outDir, '.manifest.json')
  const manifest = loadManifest(manifestPath)

  const apiUrl =
    argv['api-url'] || process.env.TRANSLATE_API_URL || DEFAULT_API_URL
  const apiKey =
    process.env.TRANSLATE_API_KEY ||
    process.env.OPENAI_API_KEY ||
    process.env.GITHUB_TOKEN ||
    ''
  const model = argv.model || process.env.TRANSLATE_MODEL || DEFAULT_MODEL
  let systemPrompt: string | undefined

  for (const locale of locales) {
    const localeDir = join(outDir, locale)
    const existingRelPaths = collectExistingLocaleMdxFiles(localeDir)
    const {toTranslate, kept, removed} = diffMdxManifest(
      sourceHashes,
      manifest,
      locale,
      existingRelPaths,
      {force}
    )

    const scheduled =
      maxFiles !== undefined ? toTranslate.slice(0, maxFiles) : toTranslate

    if (scheduled.length === 0 && removed.length === 0) {
      console.log(`[${locale}] Up to date (${kept.length} MDX files)`)
      continue
    }

    if (dryRun) {
      console.log(
        `[dry-run] [${locale}] toTranslate=${toTranslate.length} (scheduled=${scheduled.length}), kept=${kept.length}, removed=${removed.length}`
      )
      continue
    }

    if (!manifest[locale]) {
      manifest[locale] = {}
    }

    if (removed.length > 0) {
      for (const relPath of removed) {
        rmSync(join(localeDir, relPath), {force: true})
        delete manifest[locale][relPath]
      }
      writeManifest(manifestPath, manifest)
      console.log(`[${locale}] Removed ${removed.length} obsolete MDX file(s)`)
    }

    if (scheduled.length > 0) {
      if (!apiKey) {
        throw new Error(
          'Missing API key. Set TRANSLATE_API_KEY, OPENAI_API_KEY, or GITHUB_TOKEN.'
        )
      }
      if (systemPrompt === undefined) {
        systemPrompt = loadSystemPrompt(argv.skill)
      }

      const config: MdxTranslateClientConfig = {
        apiUrl,
        apiKey,
        model,
        systemPrompt,
      }

      console.log(
        `[${locale}] Translating ${scheduled.length} of ${toTranslate.length} MDX file(s) using ${model}...`
      )

      for (const relPath of scheduled) {
        const sourceRaw = sourceContents.get(relPath)
        if (sourceRaw === undefined) {
          continue
        }
        const translatedMdx = await translateMdxContent(
          sourceRaw,
          locale,
          config
        )
        const targetPath = join(localeDir, relPath)
        mkdirSync(dirname(targetPath), {recursive: true})
        writeFileSync(targetPath, translatedMdx, 'utf-8')
        manifest[locale][relPath] = sourceHashes[relPath]
        writeManifest(manifestPath, manifest)
      }

      console.log(
        `[${locale}] Completed ${scheduled.length} MDX translation(s) (kept=${kept.length}, removed=${removed.length})`
      )
    }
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
    console.error('MDX translation failed:', err)
    process.exit(1)
  })
}
