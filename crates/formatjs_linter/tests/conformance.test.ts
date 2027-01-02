import {runfiles} from '@bazel/runfiles'
import {Linter} from 'eslint'
import plugin from 'eslint-plugin-formatjs'
import {spawnSync} from 'node:child_process'
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {afterAll, describe, expect, it} from 'vitest'

function resolveCliBinary(): string {
  const workspace = process.env.TEST_WORKSPACE || '_main'
  for (const rel of [
    'crates/formatjs_cli/formatjs_cli',
    'crates/formatjs_cli/formatjs',
  ]) {
    try {
      const resolved = runfiles.resolve(`${workspace}/${rel}`)
      if (existsSync(resolved)) {
        return resolved
      }
    } catch {
      // try next candidate
    }
  }
  throw new Error('Could not locate compiled formatjs_cli binary in runfiles')
}

const CLI_BIN = resolveCliBinary()
const TEMP_ROOT = mkdtempSync(join(tmpdir(), 'formatjs-linter-conformance-'))

afterAll(() => {
  rmSync(TEMP_ROOT, {recursive: true, force: true})
})

interface RustDiagnostic {
  file: string
  line: number
  column: number
  severity: 'error' | 'warn' | 'off'
  rule: string
  message: string
}

interface ConformanceCase {
  name: string
  code: string
  options?: unknown[]
  settings?: Record<string, unknown>
  expectValid?: boolean
  checkFix?: boolean
}

let caseCounter = 0

function runRustLint(
  code: string,
  args: {
    configObj?: Record<string, unknown>
    preset?: 'recommended' | 'strict'
    fix?: boolean
  }
): {diagnostics: RustDiagnostic[]; outputCode: string} {
  const dir = join(TEMP_ROOT, `case-${++caseCounter}`)
  const filePath = join(dir, 'input.tsx')
  const configPath = join(dir, '.oxlintrc.json')
  // Create case subdirectory via mkdtempSync prefix? Just use TEMP_ROOT directly with unique filenames.
  const uniqueFile = join(TEMP_ROOT, `case-${caseCounter}.tsx`)
  const uniqueConfig = join(TEMP_ROOT, `case-${caseCounter}.oxlintrc.json`)
  void filePath
  void configPath

  writeFileSync(uniqueFile, code, 'utf8')

  const cliArgs = ['lint', '--format', 'json']
  if (args.configObj) {
    writeFileSync(uniqueConfig, JSON.stringify(args.configObj), 'utf8')
    cliArgs.push('--config', uniqueConfig)
  } else if (args.preset) {
    cliArgs.push('--preset', args.preset)
  }
  if (args.fix) {
    cliArgs.push('--fix')
  }
  cliArgs.push(uniqueFile)

  const res = spawnSync(CLI_BIN, cliArgs, {
    encoding: 'utf8',
    maxBuffer: 16 * 1024 * 1024,
  })
  if (res.error) {
    throw res.error
  }
  if (!res.stdout.trim()) {
    throw new Error(
      `formatjs_cli produced empty stdout (status=${res.status}): ${res.stderr}`
    )
  }
  const diagnostics = JSON.parse(res.stdout) as RustDiagnostic[]
  const outputCode = readFileSync(uniqueFile, 'utf8')
  return {diagnostics, outputCode}
}

function makeEslintConfig(
  ruleName: string,
  options?: unknown[],
  settings?: Record<string, unknown>
): Linter.Config {
  const ruleEntry: Linter.RuleEntry =
    options && options.length > 0 ? ['error', ...options] : 'error'
  return {
    files: ['**/*.{js,jsx,ts,tsx}'],
    plugins: {formatjs: plugin},
    languageOptions: {
      ecmaVersion: 'latest',
      sourceType: 'module',
      parserOptions: {
        ecmaFeatures: {jsx: true},
      },
    },
    rules: {
      [`formatjs/${ruleName}`]: ruleEntry,
    },
    ...(settings ? {settings: {formatjs: settings}} : {}),
  }
}

function makeRustConfigObj(
  ruleName: string,
  options?: unknown[],
  settings?: Record<string, unknown>
): Record<string, unknown> {
  const ruleEntry =
    options && options.length > 0 ? ['error', ...options] : 'error'
  return {
    rules: {
      [`formatjs/${ruleName}`]: ruleEntry,
    },
    ...(settings ? {settings: {formatjs: settings}} : {}),
  }
}

function runConformanceCases(ruleName: string, cases: ConformanceCase[]): void {
  const fullRuleId = `formatjs/${ruleName}`

  describe(`rule: ${ruleName}`, () => {
    for (const tc of cases) {
      it(tc.name, () => {
        const linter = new Linter({configType: 'flat'})
        const eslintConfig = makeEslintConfig(ruleName, tc.options, tc.settings)
        const eslintDiags = linter.verify(tc.code, [eslintConfig], {
          filename: 'input.tsx',
        })
        const fatal = eslintDiags.filter(d => d.fatal)
        expect(fatal, `ESLint parse error: ${JSON.stringify(fatal)}`).toEqual(
          []
        )

        const rustConfigObj = makeRustConfigObj(
          ruleName,
          tc.options,
          tc.settings
        )
        const {diagnostics: rustDiags} = runRustLint(tc.code, {
          configObj: rustConfigObj,
        })

        for (const d of eslintDiags) {
          expect(d.ruleId).toBe(fullRuleId)
        }
        for (const d of rustDiags) {
          expect(d.rule).toBe(fullRuleId)
        }

        if (tc.expectValid) {
          expect(
            eslintDiags.length,
            `Expected ESLint valid, got: ${JSON.stringify(eslintDiags)}`
          ).toBe(0)
          expect(
            rustDiags.length,
            `Expected Rust valid, got: ${JSON.stringify(rustDiags)}`
          ).toBe(0)
        } else {
          expect(
            eslintDiags.length,
            `Expected ESLint invalid (>0 diagnostics)`
          ).toBeGreaterThan(0)
          expect(
            rustDiags.length,
            `Expected Rust invalid (>0 diagnostics), ESLint had: ${JSON.stringify(eslintDiags)}`
          ).toBeGreaterThan(0)
          expect(
            rustDiags.length,
            `Diagnostic count mismatch: ESLint=${JSON.stringify(eslintDiags)} vs Rust=${JSON.stringify(rustDiags)}`
          ).toBe(eslintDiags.length)
        }

        if (tc.checkFix) {
          const eslintFixResult = linter.verifyAndFix(tc.code, [eslintConfig], {
            filename: 'input.tsx',
          })
          const {outputCode: rustFixedCode} = runRustLint(tc.code, {
            configObj: rustConfigObj,
            fix: true,
          })
          expect(rustFixedCode).toBe(eslintFixResult.output)
        }
      })
    }
  })
}

// ============================================================================
// 1. Rule-set parity
// ============================================================================
const RUST_TYPE_AWARE_ONLY_RULES = [
  'no-hardcoded-currency',
  'no-hardcoded-locale',
  'no-manual-plural',
  'no-message-concat',
  'no-native-locale-format',
  'no-unlocalized-sort',
]

describe('rule-set parity', () => {
  it('formatjs_cli --list-rules matches eslint-plugin-formatjs rules plus native type-aware rules', () => {
    const res = spawnSync(
      CLI_BIN,
      ['lint', '--list-rules', '--format', 'json'],
      {encoding: 'utf8'}
    )
    if (res.error) throw res.error
    expect(res.status, res.stderr).toBe(0)

    const rustRules = (JSON.parse(res.stdout) as string[]).sort()
    const jsRules = Object.keys(plugin.rules ?? {}).sort()
    expect(rustRules).toEqual(
      [...jsRules, ...RUST_TYPE_AWARE_ONLY_RULES].sort()
    )
    expect(jsRules.length).toBe(26)
    expect(rustRules.length).toBe(32)
  })
})

// ============================================================================
// 2. Per-rule JS-vs-Rust conformance tests (ALL 26 rules)
// ============================================================================

// 1. blocklist-elements
const genderSelect = {
  type: 'select',
  allow: {variable: 'gender', options: ['male', 'female', 'other']},
}
runConformanceCases('blocklist-elements', [
  {
    name: 'valid: allowed gender select',
    expectValid: true,
    options: [[genderSelect]],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{gender, select, female {She} male {He} other {They}}'
})`,
  },
  {
    name: 'valid: plural when selectordinal blocklisted',
    expectValid: true,
    options: [['selectordinal']],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, one {#} other {# more}}'
})`,
  },
  {
    name: 'valid: ignoreTag setting with HTML tag',
    expectValid: true,
    options: [['selectordinal']],
    settings: {ignoreTag: true},
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, one {#} other {# more}} <a href="asd"></a>'
})`,
  },
  {
    name: 'invalid: disallowed select variable',
    options: [[genderSelect]],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{status, select, male {He} female {She} other {They}}'
})`,
  },
  {
    name: 'invalid: select missing allowed option',
    options: [[genderSelect]],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{gender, select, male {He} other {They}}'
})`,
  },
  {
    name: 'invalid: blocklisted selectordinal',
    options: [['selectordinal']],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, selectordinal, one {#st} other {#th}}'
})`,
  },
])

// 2. enforce-default-message
runConformanceCases('enforce-default-message', [
  {
    name: 'valid: literal defaultMessage in defineMessage',
    expectValid: true,
    options: ['literal'],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'this is default message',
  description: 'asd'
})`,
  },
  {
    name: 'valid: concatenated string literal defaultMessage',
    expectValid: true,
    options: ['literal'],
    code: `intl.formatMessage({
  defaultMessage: 'hello ' + 'world',
  description: 'asd'
})`,
  },
  {
    name: 'valid: dynamic defaultMessage when mode is anything',
    expectValid: true,
    options: ['anything'],
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage defaultMessage={msg} />`,
  },
  {
    name: 'invalid: missing defaultMessage in formatMessage',
    code: `intl.formatMessage({description: 'asd'})`,
  },
  {
    name: 'invalid: missing defaultMessage in FormattedMessage',
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage id="foo" />`,
  },
  {
    name: 'invalid: non-literal defaultMessage when mode is literal',
    options: ['literal'],
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage defaultMessage={msg} />`,
  },
])

// 3. enforce-description
runConformanceCases('enforce-description', [
  {
    name: 'valid: literal description in defineMessage',
    expectValid: true,
    options: ['literal'],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'Hello',
  description: 'greeting'
})`,
  },
  {
    name: 'valid: FormattedMessage with literal description',
    expectValid: true,
    options: ['literal'],
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage defaultMessage="Hello" description={'asd' + 'azz'} />`,
  },
  {
    name: 'invalid: missing description in defineMessage',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, one {#} other {# more}}'
})`,
  },
  {
    name: 'invalid: non-literal description when mode is literal',
    options: ['literal'],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'Hello',
  description: descVar
})`,
  },
])

// 4. enforce-id (autofixable)
runConformanceCases('enforce-id', [
  {
    name: 'valid: matching hash id in formatMessage',
    expectValid: true,
    options: [{idInterpolationPattern: '[sha512:contenthash:base64:6]'}],
    code: `intl.formatMessage({ id: 'j9qhn+', defaultMessage: '{count, plural, one {#} other {# more}}', description: 'asd'})`,
  },
  {
    name: 'valid: matching hash id in FormattedMessage',
    expectValid: true,
    options: [{idInterpolationPattern: '[sha512:contenthash:base64:6]'}],
    code: `<FormattedMessage id="/e77jM" defaultMessage="{count, plural, one {#} other {# more}}" values={{foo: 1}} />`,
  },
  {
    name: 'valid: manual id without interpolation pattern',
    expectValid: true,
    code: `<FormattedMessage id="manual id" defaultMessage="Hello" />`,
  },
  {
    name: 'invalid + autofix: hash id of a JSX message with entities',
    options: [{idInterpolationPattern: '[sha512:contenthash:base64:6]'}],
    checkFix: true,
    code: `<FormattedMessage id="foo" defaultMessage="Fish &amp; chips&nbsp;&#8217;n&apos; peas" description="a &lt; b" />`,
  },
  {
    name: 'invalid: missing id without pattern',
    code: `intl.formatMessage({defaultMessage: 'Hello', description: 'asd'})`,
  },
  {
    name: 'invalid + autofix: wrong hash id in formatMessage',
    options: [{idInterpolationPattern: '[sha512:contenthash:base64:6]'}],
    checkFix: true,
    code: `intl.formatMessage({ id: 'foo', defaultMessage: '{count, plural, one {#} other {# more}}', description: 'asd'})`,
  },
  {
    name: 'invalid + autofix: missing id inserted with pattern',
    options: [{idInterpolationPattern: '[sha512:contenthash:base64:6]'}],
    checkFix: true,
    code: `intl.formatMessage({defaultMessage: '{count, plural, one {#} other {# more}}', description: 'asd'})`,
  },
])

// 5. enforce-message-types
runConformanceCases('enforce-message-types', [
  {
    name: 'valid: formatMessage with matching placeholder values',
    expectValid: true,
    code: `intl.formatMessage({defaultMessage: 'Hello {count, number}'}, {count: 42})`,
  },
  {
    name: 'valid: FormattedMessage with matching values',
    expectValid: true,
    code: `import {FormattedMessage} from 'react-intl'
const el = <FormattedMessage defaultMessage="Hello {name}" values={{name: 'World'}} />`,
  },
  {
    name: 'valid: ignoreTag skips tag placeholder requirement',
    expectValid: true,
    settings: {ignoreTag: true},
    code: `intl.formatMessage({defaultMessage: '<b>Hello</b>'})`,
  },
  {
    name: 'invalid: missing placeholder value in formatMessage',
    code: `intl.formatMessage({defaultMessage: 'Hello {name}'}, {})`,
  },
  {
    name: 'invalid: invalid ICU syntax',
    code: `intl.formatMessage({defaultMessage: '{unclosed'}, {})`,
  },
])

// 6. enforce-placeholders
runConformanceCases('enforce-placeholders', [
  {
    name: 'valid: all placeholders provided in formatMessage',
    expectValid: true,
    code: `intl.formatMessage({
  defaultMessage: '{count, plural, one {#} other {# more}}',
  description: 'asd'
}, {count: 1})`,
  },
  {
    name: 'valid: FormattedMessage with all values',
    expectValid: true,
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage defaultMessage="{count, plural, one {#} other {# more}} {bar}" values={{count: 1, bar: 2}} />`,
  },
  {
    name: 'valid: ignoreList allows omitted placeholder',
    expectValid: true,
    options: [{ignoreList: ['b']}],
    code: `intl.formatMessage({defaultMessage: '<b>Hello</b> {name}'}, {name: 'world'})`,
  },
  {
    name: 'invalid: missing placeholder in formatMessage',
    code: `intl.formatMessage({
  defaultMessage: '{count, plural, one {#} other {# more}}',
  description: 'asd'
})`,
  },
  {
    name: 'invalid: missing and unused value in formatMessage',
    code: `intl.formatMessage({
  defaultMessage: '{aDifferentKey, plural, one {#} other {# more}}',
  description: 'asd'
}, {foo: 1})`,
  },
  {
    name: 'invalid: FormattedMessage missing and unused values',
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage id="myMessage" defaultMessage="Hello {name}" values={{notName: 'Denis'}} />`,
  },
])

// 7. enforce-plural-rules
runConformanceCases('enforce-plural-rules', [
  {
    name: 'valid: has required one and other',
    expectValid: true,
    options: [{one: true, other: true, zero: false}],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, one {#} other {# more}}',
  description: 'asd'
})`,
  },
  {
    name: 'invalid: forbidden plural rule present',
    options: [{one: false}],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, one {#} other {# more}}'
})`,
  },
  {
    name: 'invalid: missing required plural rule',
    options: [{one: true, two: true}],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, one {#} other {other}}'
})`,
  },
  {
    name: 'invalid: plural inside a select',
    options: [{one: false}],
    code: `<FormattedMessage defaultMessage='{gender, select, male {{count, plural, one {#} other {# more}}} other {none}}'/>`,
  },
  {
    name: 'invalid: plural inside a tag',
    options: [{one: false}],
    code: `<FormattedMessage defaultMessage='<b>{count, plural, one {#} other {# more}}</b>'/>`,
  },
])

// 8. no-camel-case
runConformanceCases('no-camel-case', [
  {
    name: 'valid: lowercase placeholder',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'a {placeholder}',
  description: 'asd'
})`,
  },
  {
    name: 'invalid: camelCase placeholder',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'a {placeHolder}'
})`,
  },
  {
    name: 'valid: uppercase only in a style, a selector and a tag',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '<Link>{at, date, ::MMMd} {kind, select, Foo {a} other {b}}</Link>'
})`,
  },
  {
    name: 'invalid: camelCase number, date, time and select arguments',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{itemCount, number} {startDate, date} {startTime, time, short} {userKind, select, other {x}}'
})`,
  },
  {
    name: 'invalid: camelCase placeholders inside select options and tags',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{kind, select, a {{firstName}} other {<b>{lastName}</b>}}'
})`,
  },
])

// 9. no-complex-selectors
runConformanceCases('no-complex-selectors', [
  {
    name: 'valid: complexity within limit',
    expectValid: true,
    options: [{limit: 2}],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{p1, plural, one{one} other{other}}'
})`,
  },
  {
    name: 'invalid: complexity exceeds limit',
    options: [{limit: 1}],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{p1, plural, one{one} other{other}} {p2, plural, one{two} other{other}}'
})`,
  },
  {
    name: 'invalid: nested selectors exceed limit',
    options: [{limit: 1}],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{p1, plural, one{{p2, plural, one{two} other{other}}} other{other}}'
})`,
  },
])

// 10. no-count-without-plural
runConformanceCases('no-count-without-plural', [
  {
    name: 'valid: count inside plural',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '{count, plural, one {# source} other {# sources}}'})`,
  },
  {
    name: 'valid: non-count placeholder',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: 'You get {amount} of free credits'})`,
  },
  {
    name: 'valid: custom countPattern excludes seats',
    expectValid: true,
    options: [{countPattern: '^count$'}],
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '{seats} seats left'})`,
  },
  {
    name: 'invalid: bare count before noun',
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '{count} sources'})`,
  },
  {
    name: 'invalid: formatted number count before noun',
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: 'You can attach up to {maxCount, number} files.'})`,
  },
  {
    name: 'invalid: custom countPattern matches seats',
    options: [{countPattern: '^seats$'}],
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '{seats} seats left'})`,
  },
])

// 11. no-emoji
runConformanceCases('no-emoji', [
  {
    name: 'valid: digits, hash, asterisk, copyright are not emojis',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'Step 1 of 5: #hashtag * © 2024',
  description: 'asd'
})`,
  },
  {
    name: 'valid: emoji at or below versionAbove threshold',
    expectValid: true,
    options: [{versionAbove: '12.0'}],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'a 😀',
  description: 'asd'
})`,
  },
  {
    name: 'invalid: emoji disallowed by default',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'Use #hashtag with 🎉',
  description: 'asd'
})`,
  },
  {
    name: 'invalid: emoji above versionAbove threshold',
    options: [{versionAbove: '12.0'}],
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'a 🫠',
  description: 'asd'
})`,
  },
])

// 12. no-id (autofixable)
runConformanceCases('no-id', [
  {
    name: 'valid: formatMessage without id',
    expectValid: true,
    code: `intl.formatMessage({
  defaultMessage: '{count, plural, one {#} other {# more}}',
  description: 'asd'
}, {count: 1})`,
  },
  {
    name: 'valid: FormattedMessage without id',
    expectValid: true,
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage defaultMessage="Hello" />`,
  },
  {
    name: 'invalid + autofix: formatMessage with id',
    checkFix: true,
    code: `intl.formatMessage({ id: 'foo', defaultMessage: 'Hello', description: 'asd'})`,
  },
  {
    name: 'invalid + autofix: FormattedMessage with id',
    checkFix: true,
    code: `<FormattedMessage id="foo" defaultMessage="Hello" />`,
  },
])

// 13. no-invalid-icu
runConformanceCases('no-invalid-icu', [
  {
    name: 'valid: well-formed ICU plural',
    expectValid: true,
    code: `intl.formatMessage({
  defaultMessage: '{count, plural, one {#} other {# more}}',
  description: 'asd'
}, {count: 1})`,
  },
  {
    name: 'invalid: unclosed brace',
    code: `intl.formatMessage({
  defaultMessage: '{count, plural, one {#}',
  description: 'asd'
})`,
  },
  {
    name: 'invalid: missing other clause in plural',
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage defaultMessage="{count, plural, one {#}}" />`,
  },
])

// 14. no-literal-number-symbol
runConformanceCases('no-literal-number-symbol', [
  {
    name: 'valid: ICU percent skeleton',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: 'Price drops {ratio, number, ::percent .##}+'})`,
  },
  {
    name: 'valid: range and arithmetic are not signs',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: 'Pages {start}-{end}'})`,
  },
  {
    name: 'invalid: literal percent adjacent to placeholder',
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: 'Price drops {ratio}%+'})`,
  },
  {
    name: 'invalid: literal currency symbol',
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '\${price}/mo'})`,
  },
  {
    name: 'invalid: literal sign and percent together',
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '+{delta}%'})`,
  },
])

// 15. no-literal-string-in-jsx
runConformanceCases('no-literal-string-in-jsx', [
  {
    name: 'valid: FormattedMessage defaultMessage is allowed',
    expectValid: true,
    code: `<FormattedMessage defaultMessage="Test" />`,
  },
  {
    name: 'valid: dynamic expression in JSX child and aria-label',
    expectValid: true,
    code: `<div aria-label={f("label")}>{f("message")}</div>`,
  },
  {
    name: 'valid: excluded prop pattern',
    expectValid: true,
    options: [{props: {exclude: [['img', 'alt']]}}],
    code: `<img alt="alt" />`,
  },
  {
    name: 'invalid: literal text child in div',
    code: `<div>Hello world</div>`,
  },
  {
    name: 'valid: translated children of a fragment',
    expectValid: true,
    code: `<>{f("message")} <div>{b}</div></>`,
  },
  {
    name: 'invalid: literal strings in a fragment',
    code: `<>Hello {'world'} {cond ? 'yes' : 'no'}</>`,
  },
  {
    name: 'invalid: literal strings in fragments inside elements and expressions',
    code: `<div><>{'Hello'} <>{'world'}</></>{cond && <>Bye</>}</div>`,
  },
  {
    name: 'invalid: built-in aria-label literal string',
    code: `<div aria-label="Close dialog" />`,
  },
  {
    name: 'invalid: included custom prop pattern',
    options: [{props: {include: [['*', '{label,placeholder,title}']]}}],
    code: `<input placeholder="Enter name" />`,
  },
])

// 16. no-literal-string-in-object
runConformanceCases('no-literal-string-in-object', [
  {
    name: 'valid: translated label property',
    expectValid: true,
    code: `const obj = {
  label: intl.formatMessage({defaultMessage: 'Translated label'})
}`,
  },
  {
    name: 'valid: non-targeted property key',
    expectValid: true,
    code: `const obj = {
  tag: 'Untranslated tag'
}`,
  },
  {
    name: 'invalid: untranslated label string literal',
    code: `const obj = {
  label: 'Untranslated label'
}`,
  },
  {
    name: 'invalid: custom include pattern matches key',
    options: [{include: ['tag']}],
    code: `const obj = {
  tag: 'Untranslated tag'
}`,
  },
])

// 17. no-literal-template-placeholder
runConformanceCases('no-literal-template-placeholder', [
  {
    name: 'valid: normal ICU message and escaped percent',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '50% off, 100% for {user}'})`,
  },
  {
    name: 'valid: nested ICU arguments inside plural',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '{others, plural, =0 {{first}} other {{first} & # more}}'})`,
  },
  {
    name: 'invalid: mustache placeholders',
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: "Its recent '{{direction}}' to '{{event_value}}'."})`,
  },
  {
    name: 'invalid: printf placeholders',
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: 'Uploaded %s of %d files'})`,
  },
])

// 18. no-missing-icu-plural-one-placeholders (autofixable)
runConformanceCases('no-missing-icu-plural-one-placeholders', [
  {
    name: 'valid: plural one branch uses #',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'maximum of {1, plural, one {# item} other {# items}}',
  description: 'asd'
})`,
  },
  {
    name: 'valid: literal 1 outside plural',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '1 should be valid',
  description: 'asd'
})`,
  },
  {
    name: 'invalid + autofix: literal 1 in plural one branch',
    checkFix: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: "maximum of {0, plural, one {1 item} other {# items}}",
  description: 'asd'
})`,
  },
  {
    name: 'invalid + autofix: digit 1 in another number stays',
    checkFix: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: "{0, plural, one {Save 10% on 1 item} other {Save 10% on # items}}",
  description: 'asd'
})`,
  },
  {
    name: 'invalid without autofix: literal 1 only in a select nested in plural one',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: "{0, plural, one {{1, select, male {1 man} other {<b>1</b> person}}} other {# people}}",
  description: 'asd'
})`,
  },
  {
    name: 'invalid + autofix: literal 1 in a nested select stays',
    checkFix: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: "{0, plural, one {1 item {1, select, a {and 1 box} other {}}} other {# items}}",
  description: 'asd'
})`,
  },
])

// 19. no-multiple-plurals
runConformanceCases('no-multiple-plurals', [
  {
    name: 'valid: single plural',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{p1, plural, one{one} other{other}}'
})`,
  },
  {
    name: 'invalid: two sibling plurals',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{p1, plural, one{one} other{other}} {p2, plural, one{two} other{other}}'
})`,
  },
  {
    name: 'invalid: nested plurals',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{p1, plural, one{{p2, plural, one{two} other{other}}} other{other}}'
})`,
  },
])

// 20. no-multiple-whitespaces (autofixable)
runConformanceCases('no-multiple-whitespaces', [
  {
    name: 'valid: single spaces only',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'a {placeholder}',
  description: 'asd'
})`,
  },
  {
    name: 'invalid + autofix: multiple spaces in FormattedMessage',
    checkFix: true,
    code: `<FormattedMessage defaultMessage='a   thing'/>`,
  },
  {
    name: 'invalid + autofix: multiple spaces after a tag',
    checkFix: true,
    code: `<FormattedMessage defaultMessage='<b>a</b> b   c'/>`,
  },
  {
    name: 'invalid + autofix: multiple spaces in defineMessage',
    checkFix: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'a   {placeHolder}'
})`,
  },
  {
    name: 'invalid + autofix: quotes, backslashes and newlines in a string literal',
    checkFix: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'Say "hi"  to\\n"a\\\\b"'
})`,
  },
  {
    name: 'invalid + autofix: escaped placeholder in a template literal',
    checkFix: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: \`Total:  \\\${amount}\`
})`,
  },
  {
    name: 'invalid + autofix: quotes and backslashes in a JSX attribute',
    checkFix: true,
    code: `<FormattedMessage defaultMessage='Say "hi"  &quot;a\\b&quot; & c' />`,
  },
])

// 21. no-offset
runConformanceCases('no-offset', [
  {
    name: 'valid: plural without offset',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, one {#} other {# more}}'
})`,
  },
  {
    name: 'invalid: plural with offset:1',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, offset:1 one {#} other {# more}}'
})`,
  },
  {
    name: 'invalid: plural inside a select',
    code: `<FormattedMessage defaultMessage='{gender, select, male {{count, plural, offset:1 one {#} other {# more}}} other {none}}'/>`,
  },
  {
    name: 'invalid: plural inside a tag',
    code: `<FormattedMessage defaultMessage='<b>{count, plural, offset:1 one {#} other {# more}}</b>'/>`,
  },
])

// 22. no-plural-one-without-count
runConformanceCases('no-plural-one-without-count', [
  {
    name: 'valid: plural one branch uses #',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '{count, plural, =1 {Someone joined} one {# member joined} other {# members joined}}'})`,
  },
  {
    name: 'valid: plural one branch uses {count}',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '{count, plural, one {{count} file} other {{count} files}}'})`,
  },
  {
    name: 'invalid: plural one branch omits count',
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '{count, plural, one {Delete file} other {Delete files}}'})`,
  },
  {
    name: 'invalid: two plurals both missing count in one branch',
    code: `import {defineMessage} from 'react-intl'
defineMessage({defaultMessage: '{a, plural, one {An apple} other {# apples}} and {b, plural, one {a pear} other {# pears}}'})`,
  },
])

// 23. no-useless-message
runConformanceCases('no-useless-message', [
  {
    name: 'valid: message with text and placeholder',
    expectValid: true,
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage defaultMessage="Hello {name}" />`,
  },
  {
    name: 'invalid: bare argument placeholder',
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage defaultMessage="{test}" />`,
  },
  {
    name: 'invalid: bare number placeholder',
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage defaultMessage="{test, number}" />`,
  },
  {
    name: 'invalid: bare date placeholder',
    code: `import {FormattedMessage} from 'react-intl'
const a = <FormattedMessage defaultMessage="{test, date}" />`,
  },
])

// 24. prefer-formatted-message
runConformanceCases('prefer-formatted-message', [
  {
    name: 'valid: FormattedMessage in JSX',
    expectValid: true,
    code: `<div><FormattedMessage defaultMessage="test" /></div>`,
  },
  {
    name: 'valid: formatMessage in JSX attribute',
    expectValid: true,
    code: `<img src="/example.png" alt={intl.formatMessage({defaultMessage: 'test'})} />`,
  },
  {
    name: 'invalid: intl.formatMessage in JSX children',
    code: `<div>{intl.formatMessage({defaultMessage: 'test'})}</div>`,
  },
  {
    name: 'invalid: destructured formatMessage in JSX children',
    code: `<div>{formatMessage({defaultMessage: 'test'})}</div>`,
  },
])

// 25. prefer-full-sentence
runConformanceCases('prefer-full-sentence', [
  {
    name: 'valid: full sentence with placeholder',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'Hello {name}'
})`,
  },
  {
    name: 'valid: selectordinal full sentence',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{day, selectordinal, one {#st of every month} two {#nd of every month} few {#rd of every month} other {#th of every month}}'
})`,
  },
  {
    name: 'invalid: placeholder adjacent to word',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, other {#items}}'
})`,
  },
  {
    name: 'invalid: leading whitespace in branch',
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{day, selectordinal, other { #th}}'
})`,
  },
])

// 26. prefer-pound-in-plural (autofixable)
runConformanceCases('prefer-pound-in-plural', [
  {
    name: 'valid: already uses # in plural',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'I have {count, plural, one {an apple} other {# apples}}.'
})`,
  },
  {
    name: 'valid: argument repeated in plural with offset',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, offset:1 one {{count} guests} other {{count} guests}}'
})`,
  },
  {
    name: 'valid: argument in a select nested in plural',
    expectValid: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: '{count, plural, one {# man} other {{gender, select, male {{count} men} other {<b>{count}</b> people}}}}'
})`,
  },
  {
    name: 'invalid + autofix: argument before plural',
    checkFix: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: \`I have {count} {
    count, plural,
      one {apple}
      other {apples}
  }.\`
})`,
  },
  {
    name: 'invalid + autofix: argument repeated inside plural branches',
    checkFix: true,
    code: `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: \`I have {
    count, plural,
      one {{count} apple}
      other {{count} apples}
  }.\`
})`,
  },
])

// ============================================================================
// 3. Preset conformance tests (recommended & strict)
// ============================================================================
describe('preset conformance', () => {
  const cleanSnippet = `import {FormattedMessage} from 'react-intl'
export function Clean({count}) {
  return (
    <FormattedMessage
      id="5F/1+vP5yA"
      defaultMessage="{count, plural, one {# item} other {# items}}"
      description="Item count label"
      values={{count}}
    />
  )
}
`

  const dirtySnippet = `import {defineMessage} from 'react-intl'
defineMessage({
  defaultMessage: 'Hello   world 🎉'
})
export function Dirty() {
  return <input placeholder="Type here" />
}
`

  for (const preset of ['recommended', 'strict'] as const) {
    it(`${preset} preset produces matching results on clean TSX`, () => {
      const linter = new Linter({configType: 'flat'})
      const eslintDiags = linter.verify(
        cleanSnippet,
        [
          {
            ...plugin.configs[preset],
            files: ['**/*.{js,jsx,ts,tsx}'],
          },
          {
            files: ['**/*.{js,jsx,ts,tsx}'],
            languageOptions: {
              ecmaVersion: 'latest',
              sourceType: 'module',
              parserOptions: {ecmaFeatures: {jsx: true}},
            },
          },
        ],
        {filename: 'clean.tsx'}
      )
      const {diagnostics: rustDiags} = runRustLint(cleanSnippet, {preset})

      const eslintSummary = eslintDiags
        .map(d => `${d.ruleId}:${d.severity === 2 ? 'error' : 'warn'}`)
        .sort()
      const rustSummary = rustDiags.map(d => `${d.rule}:${d.severity}`).sort()
      expect(rustSummary).toEqual(eslintSummary)
    })

    it(`${preset} preset produces matching results on dirty TSX`, () => {
      const linter = new Linter({configType: 'flat'})
      const eslintDiags = linter.verify(
        dirtySnippet,
        [
          {
            ...plugin.configs[preset],
            files: ['**/*.{js,jsx,ts,tsx}'],
          },
          {
            files: ['**/*.{js,jsx,ts,tsx}'],
            languageOptions: {
              ecmaVersion: 'latest',
              sourceType: 'module',
              parserOptions: {ecmaFeatures: {jsx: true}},
            },
          },
        ],
        {filename: 'dirty.tsx'}
      )
      const {diagnostics: rustDiags} = runRustLint(dirtySnippet, {preset})

      expect(eslintDiags.length).toBeGreaterThan(0)
      const eslintSummary = eslintDiags
        .map(d => `${d.ruleId}:${d.severity === 2 ? 'error' : 'warn'}`)
        .sort()
      const rustSummary = rustDiags.map(d => `${d.rule}:${d.severity}`).sort()
      expect(rustSummary).toEqual(eslintSummary)
    })
  }
})
