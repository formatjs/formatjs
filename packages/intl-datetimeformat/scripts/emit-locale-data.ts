import {basename, join} from 'node:path'
import {readFileSync} from 'node:fs'
import {outputFileSync} from 'fs-extra/esm'
import {parseArgs} from 'node:util'
import {
  NodeFlags,
  ScriptKind,
  SyntaxKind,
  TokenFlags,
  type Expression,
} from 'typescript/ast'
import * as f from 'typescript/ast/factory'
import {API} from 'typescript/sync'

interface Args {
  input?: string[]
  outDir: string
  method: string
  queue: string
}

function main(args: Args) {
  const inputs = (args.input ?? []).sort()
  if (!inputs.length || !args.outDir || !args.method || !args.queue) {
    throw new Error('--input, --outDir, --method, and --queue are required')
  }
  const api = new API()
  try {
    const retained = api.createSourceFile('locale.js', '', {
      scriptKind: ScriptKind.JS,
    })
    try {
      const source = retained.sourceFile
      const dateTimeFormat = f.createPropertyAccessExpression(
        f.createIdentifier('Intl'),
        undefined,
        f.createIdentifier('DateTimeFormat'),
        NodeFlags.None
      )
      const method = f.createElementAccessExpression(
        dateTimeFormat,
        undefined,
        f.createStringLiteral(args.method, TokenFlags.None),
        NodeFlags.None
      )
      const queue = f.createElementAccessExpression(
        f.createIdentifier('globalThis'),
        undefined,
        f.createStringLiteral(args.queue, TokenFlags.None),
        NodeFlags.None
      )
      const data = f.createIdentifier('data')
      const call = (expression: Expression, values: Expression[]) =>
        f.createCallExpression(
          expression,
          undefined,
          undefined,
          values,
          NodeFlags.None
        )
      const registration = f.createIfStatement(
        f.createBinaryExpression(
          undefined,
          dateTimeFormat,
          undefined,
          f.createToken(SyntaxKind.AmpersandAmpersandToken),
          f.createBinaryExpression(
            undefined,
            f.createTypeOfExpression(method),
            undefined,
            f.createToken(SyntaxKind.EqualsEqualsEqualsToken),
            f.createStringLiteral('function', TokenFlags.None)
          )
        ),
        f.createBlock(
          [f.createExpressionStatement(call(method, [data]))],
          true
        ),
        f.createBlock(
          [
            f.createExpressionStatement(
              call(
                f.createPropertyAccessExpression(
                  f.createParenthesizedExpression(
                    f.createBinaryExpression(
                      undefined,
                      queue,
                      undefined,
                      f.createToken(SyntaxKind.EqualsToken),
                      f.createBinaryExpression(
                        undefined,
                        queue,
                        undefined,
                        f.createToken(SyntaxKind.BarBarToken),
                        f.createArrayLiteralExpression([])
                      )
                    )
                  ),
                  undefined,
                  f.createIdentifier('push'),
                  NodeFlags.None
                ),
                [data]
              )
            ),
          ],
          true
        )
      )
      const receiver = f.createParenthesizedExpression(
        f.createFunctionExpression(
          undefined,
          undefined,
          undefined,
          undefined,
          [
            f.createParameterDeclaration(
              undefined,
              undefined,
              f.createIdentifier('data')
            ),
          ],
          undefined,
          f.createBlock([registration], true)
        )
      )
      const declaration = api.printer.printFile(
        f.updateSourceFile(
          source,
          [
            f.createExportDeclaration(
              undefined,
              false,
              f.createNamedExports([])
            ),
          ],
          source.endOfFile
        )
      )
      for (const input of inputs) {
        const payload: unknown = JSON.parse(readFileSync(input, 'utf8'))
        const parsed = call(
          f.createPropertyAccessExpression(
            f.createIdentifier('JSON'),
            undefined,
            f.createIdentifier('parse'),
            NodeFlags.None
          ),
          [f.createStringLiteral(JSON.stringify(payload), TokenFlags.None)]
        )
        const statement = f.createExpressionStatement(call(receiver, [parsed]))
        const emitContext = api.printer.createEmitContext()
        emitContext.addSyntheticLeadingComment(
          statement,
          SyntaxKind.MultiLineCommentTrivia,
          ' @generated ',
          true,
          false
        )
        const locale = basename(input, '.json')
        outputFileSync(
          join(args.outDir, locale + '.js'),
          api.printer.printFile(
            f.updateSourceFile(source, [statement], source.endOfFile),
            {emitContext}
          )
        )
        outputFileSync(join(args.outDir, locale + '.d.ts'), declaration)
      }
    } finally {
      retained.dispose()
    }
  } finally {
    api.close()
  }
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      input: {type: 'string', multiple: true},
      outDir: {type: 'string'},
      method: {type: 'string'},
      queue: {type: 'string'},
    },
  })
  main(values as Args)
}
