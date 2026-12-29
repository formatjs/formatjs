import {mkdirSync, readFileSync, writeFileSync} from 'node:fs'
import {dirname} from 'node:path'
import {parseArgs} from 'node:util'
import {
  isExpressionStatement,
  isFunctionExpression,
  isParenthesizedExpression,
  isStringLiteral,
  ScriptKind,
  SyntaxKind,
} from 'typescript/ast'
import {
  API,
  DiagnosticCategory,
  ModuleDetectionKind,
  ModuleKind,
  ScriptTarget,
} from 'typescript/sync'

interface Args {
  input?: string[]
  name?: string[]
  shared?: string
  out: string
  bundle?: boolean
  factory?: boolean
}

function transpileFactory(
  api: API,
  input: string,
  expectedParams: number
): string {
  const result = api.transpileModule(readFileSync(input, 'utf8'), {
    fileName: input,
    reportDiagnostics: true,
    compilerOptions: {
      target: ScriptTarget.ES2020,
      module: ModuleKind.ESNext,
      moduleDetection: ModuleDetectionKind.Legacy,
      removeComments: true,
    },
  })
  if (
    result.diagnostics?.some(item => item.category === DiagnosticCategory.Error)
  ) {
    throw new Error(`Invalid extension factory: ${input}`)
  }
  const retained = api.createSourceFile(input, result.outputText, {
    scriptKind: ScriptKind.JS,
  })
  try {
    const file = retained.sourceFile
    const statements = file.statements.filter(
      item => item.kind !== SyntaxKind.EmptyStatement
    )
    // TypeScript can emit a script prologue outside the already-strict factory.
    if (
      statements[0] &&
      isExpressionStatement(statements[0]) &&
      isStringLiteral(statements[0].expression) &&
      statements[0].expression.text === 'use strict'
    )
      statements.shift()
    if (statements.length !== 1 || !isExpressionStatement(statements[0])) {
      throw new Error(`Expected one extension factory expression: ${input}`)
    }
    let factory = statements[0].expression
    while (isParenthesizedExpression(factory)) factory = factory.expression
    if (
      !isFunctionExpression(factory) ||
      factory.parameters.length !== expectedParams
    ) {
      throw new Error(
        `Expected a factory accepting ${expectedParams} parameter(s): ${input}`
      )
    }
    const text = factory.getText(file)
    // Trim leading indentation and blank lines to shrink intl.inc / source parse time
    // whenever no template literal spans multiple lines.
    if (!/`[^`]*\n/.test(text)) {
      return text.replace(/^[ \t]+/gm, '').replace(/\n+/g, '\n')
    }
    return text
  } finally {
    retained.dispose()
  }
}

function main(args: Args) {
  const inputs = args.input ?? []
  const names = args.name ?? ['IntlGetCanonicalLocales']
  if (!inputs.length || inputs.length !== names.length) {
    throw new Error('Each extension input needs one name')
  }
  if (args.factory && (inputs.length !== 1 || args.bundle)) {
    throw new Error('Factory output requires one input and no bundle')
  }
  const api = new API()
  let shared: string | undefined
  let factories: string[]
  try {
    shared = args.shared ? transpileFactory(api, args.shared, 0) : undefined
    factories = inputs.map((input, index) => {
      if (!/^Intl[A-Za-z]+$/.test(names[index])) {
        throw new Error('Invalid Intl extension name')
      }
      return transpileFactory(api, input, 1)
    })
  } finally {
    api.close()
  }
  // Both source startup and precompiled setup use the same transpiled factory.
  const extension = factories
    .map((factory, index) => `extensions.${names[index]} = ${factory};\n`)
    .join('')
  const sharedInit = shared ? `var __intl = (${shared})();\n` : ''
  const sharedExtInit = shared
    ? `var __intl = extensions.__intl || (extensions.__intl = (${shared})());\n`
    : ''
  const output = args.factory
    ? shared
      ? `(function () {\n'use strict';\n${sharedInit}return ${factories[0]};\n})();\n`
      : `(${factories[0]});\n`
    : args.bundle
      ? `(function () {\n'use strict';\nvar extensions = {};\n${sharedInit}${extension}return extensions;\n})();\n`
      : `${sharedExtInit}${extension}`
  mkdirSync(dirname(args.out), {recursive: true})
  writeFileSync(args.out, output)
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      input: {type: 'string', multiple: true},
      name: {type: 'string', multiple: true},
      shared: {type: 'string'},
      out: {type: 'string'},
      bundle: {type: 'boolean'},
      factory: {type: 'boolean'},
    },
  })
  main(values as Args)
}
