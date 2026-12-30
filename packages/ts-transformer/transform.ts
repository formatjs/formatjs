import {
  type MessageFormatElement,
  parse,
} from '@formatjs/icu-messageformat-parser'
import {hoistSelectors} from '@formatjs/icu-messageformat-parser/manipulator.js'
import {printAST} from '@formatjs/icu-messageformat-parser/printer.js'
import * as stringifyNs from 'json-stable-stringify'
import {
  isArrayLiteralExpression,
  isAsExpression,
  isBinaryExpression,
  isCallExpression,
  isExpressionWithTypeArguments,
  isIdentifier,
  isJsxAttribute,
  isJsxExpression,
  isJsxOpeningElement,
  isJsxSelfClosingElement,
  isNoSubstitutionTemplateLiteral,
  isNonNullExpression,
  isNumericLiteral,
  isObjectLiteralExpression,
  isParenthesizedExpression,
  isPrefixUnaryExpression,
  isPropertyAccessExpression,
  isPropertyAssignment,
  isSatisfiesExpression,
  isSpreadAssignment,
  isStringLiteral,
  isTaggedTemplateExpression,
  isTypeAssertion,
  SyntaxKind,
  TokenFlags,
  visitEachChild,
  type ArrayLiteralExpression,
  type BinaryExpression,
  type CallExpression,
  type Expression,
  type JsxAttribute,
  type JsxAttributeLike,
  type JsxAttributes,
  type JsxExpression,
  type JsxOpeningElement,
  type JsxSelfClosingElement,
  type Node,
  type NodeArray,
  type ObjectLiteralElementLike,
  type ObjectLiteralExpression,
  type PropertyAssignment,
  type SourceFile,
  type StringLiteral,
} from 'typescript/ast'
import * as f from 'typescript/ast/factory'
import {API, type ScriptKind} from 'typescript/sync'
import {debug} from '#packages/ts-transformer/console_utils.js'
import {decodeJsxEntities} from '#packages/ts-transformer/jsx-entities.js'
import {interpolateName} from '#packages/ts-transformer/interpolate-name.js'
import {normalizeMessageWhitespace} from '#packages/ts-transformer/normalize-whitespace.js'
import {type MessageDescriptor} from '#packages/ts-transformer/types.js'

const stringify = (stringifyNs as any).default || stringifyNs

/**
 * The description text hashed into a generated ID: the string itself, or
 * sorted JSON for an object description, so every extractor generates the
 * same ID for the same message (#8674).
 *
 * @internal
 */
export function stringifyDescription(
  description: string | object | undefined
): string | undefined {
  if (!description) {
    return undefined
  }
  return typeof description === 'string' ? description : stringify(description)
}

export type Extractor = (filePath: string, msgs: MessageDescriptor[]) => void
export type MetaExtractor = (
  filePath: string,
  meta: Record<string, string>
) => void

export type InterpolateNameFn = (
  id?: MessageDescriptor['id'],
  defaultMessage?: MessageDescriptor['defaultMessage'],
  description?: MessageDescriptor['description'],
  filePath?: string
) => string

const MESSAGE_DESC_KEYS: Array<keyof MessageDescriptor> = [
  'id',
  'defaultMessage',
  'description',
]

function primitiveToTSNode(
  v: string | number | boolean
): Expression | undefined {
  return typeof v === 'string'
    ? f.createStringLiteral(v, TokenFlags.None)
    : typeof v === 'number'
      ? f.createNumericLiteral(v + '', TokenFlags.None)
      : typeof v === 'boolean'
        ? f.createKeywordExpression(
            v ? SyntaxKind.TrueKeyword : SyntaxKind.FalseKeyword
          )
        : undefined
}

function isValidIdentifier(k: string): boolean {
  try {
    new Function(`return {${k}:1}`)
    return true
  } catch {
    return false
  }
}

function objToTSNode(obj: object): Expression {
  if (typeof obj === 'object' && !obj) {
    return f.createKeywordExpression(SyntaxKind.NullKeyword)
  }
  const props: PropertyAssignment[] = Object.entries(obj)
    .filter(([_, v]) => typeof v !== 'undefined')
    .map(([k, v]) =>
      f.createPropertyAssignment(
        undefined,
        isValidIdentifier(k)
          ? f.createIdentifier(k)
          : f.createStringLiteral(k, TokenFlags.None),
        undefined,
        undefined,
        primitiveToTSNode(v) ||
          (Array.isArray(v)
            ? f.createArrayLiteralExpression(
                v.filter(n => typeof n !== 'undefined').map(n => objToTSNode(n))
              )
            : objToTSNode(v))
      )
    )
  return f.createObjectLiteralExpression(props)
}

function messageASTToTSNode(
  ast: MessageFormatElement[]
): ArrayLiteralExpression {
  return f.createArrayLiteralExpression(ast.map(el => objToTSNode(el)))
}

// JSON-like literal values in an object description. Anything else
// (identifiers, calls, spreads, computed keys, ...) is dropped, matching
// the other extractors (#8674).
function literalToObj(node: Expression): unknown {
  const n = unwrapTransparentTypeScriptExpression(node)
  if (isNumericLiteral(n)) {
    // Match the CLI's JSON extraction: `1e999` is `null`, `-0` is `0`.
    const value = +n.text
    return Number.isFinite(value) ? value + 0 : null
  }
  if (isStringLiteral(n) || isNoSubstitutionTemplateLiteral(n)) {
    return n.text
  }
  if (isTaggedTemplateExpression(n)) {
    return isNoSubstitutionTemplateLiteral(n.template)
      ? n.template.text
      : undefined
  }
  if (n.kind === SyntaxKind.TrueKeyword) {
    return true
  }
  if (n.kind === SyntaxKind.FalseKeyword) {
    return false
  }
  if (n.kind === SyntaxKind.NullKeyword) {
    return null
  }
  if (isPrefixUnaryExpression(n)) {
    const operand = literalToObj(n.operand)
    if (typeof operand === 'number') {
      if (n.operator === SyntaxKind.MinusToken) {
        return -operand + 0
      }
      if (n.operator === SyntaxKind.PlusToken) {
        return operand
      }
    }
    if (
      operand === null &&
      (n.operator === SyntaxKind.MinusToken ||
        n.operator === SyntaxKind.PlusToken) &&
      (isNumericLiteral(unwrapTransparentTypeScriptExpression(n.operand)) ||
        isPrefixUnaryExpression(
          unwrapTransparentTypeScriptExpression(n.operand)
        ))
    ) {
      // `-1e999` / `+1e999`: the operand already normalized to `null`.
      return null
    }
    return undefined
  }
  if (isBinaryExpression(n) && n.operatorToken.kind === SyntaxKind.PlusToken) {
    const left = literalToObj(n.left)
    const right = literalToObj(n.right)
    return typeof left === 'string' && typeof right === 'string'
      ? left + right
      : undefined
  }
  if (isArrayLiteralExpression(n)) {
    return n.elements.map(element => literalToObj(element) ?? null)
  }
  if (isObjectLiteralExpression(n)) {
    return objectLiteralExpressionToObj(n)
  }
  return undefined
}

function objectLiteralExpressionToObj(obj: ObjectLiteralExpression): object {
  const all: Record<string, unknown> = {}
  for (const prop of obj.properties) {
    if (!isPropertyAssignment(prop) || !prop.name) {
      continue
    }
    let key: string | undefined
    if (isIdentifier(prop.name) || isStringLiteral(prop.name)) {
      key = prop.name.text
    } else if (isNumericLiteral(prop.name)) {
      key = String(+prop.name.text)
    }
    // A literal `__proto__` key sets the prototype instead of defining a
    // property, so it never reaches the extracted description.
    if (key === undefined || key === '__proto__') {
      continue
    }
    const value = literalToObj(prop.initializer)
    if (value !== undefined) {
      all[key] = value
    }
  }
  return all
}

export interface Opts {
  /**
   * Parse specific additional custom pragma.
   * This allows you to tag certain file with metadata such as `project`.
   * For example with this file:
   * ```tsx
   * // @intl-meta project:my-custom-project
   * import {FormattedMessage} from 'react-intl';
   * <FormattedMessage defaultMessage="foo" id="bar" />;
   * ```
   * and with option `{pragma: "@intl-meta"}`,
   * we'll parse out `// @intl-meta project:my-custom-project`
   * into `{project: 'my-custom-project'}` in the result file.
   */
  pragma?: string
  /**
   * Whether the metadata about the location of the message in the source file
   * should be extracted. If `true`, then `file`, `start`, and `end`
   * fields will exist for each extracted message descriptors.
   * Defaults to `false`.
   */
  extractSourceLocation?: boolean
  /**
   * Remove `defaultMessage` field in generated js after extraction.
   */
  removeDefaultMessage?: boolean
  /**
   * Additional component names to extract messages from,
   * e.g: `['FormattedFooBarMessage']`.
   */
  additionalComponentNames?: string[]
  /**
   * Additional function names to extract messages from,
   * e.g: `['formatMessage', '$t']`
   * Default to `['formatMessage']`
   */
  additionalFunctionNames?: string[]
  /**
   * Callback function that gets called everytime we encountered something
   * that looks like a MessageDescriptor
   */
  onMsgExtracted?: Extractor
  /**
   * Callback function that gets called when we successfully parsed meta
   * declared in pragma
   */
  onMetaExtracted?: MetaExtractor
  /**
   * webpack-style name interpolation.
   * Can also be a string like '[sha512:contenthash:hex:6]'
   */
  overrideIdFn?: InterpolateNameFn | string
  /**
   * Whether to compile `defaultMessage` to AST.
   * This is no-op if `removeDefaultMessage` is `true`
   */
  ast?: boolean
  /**
   * Whether to preserve whitespace and newlines.
   */
  preserveWhitespace?: boolean
  /**
   * Whether to hoist selectors & flatten sentences
   */
  flatten?: boolean
  /**
   * Whether to throw on errors extracting messages.
   * When false, invalid messages are skipped with a warning.
   * Defaults to true.
   */
  throws?: boolean
  /**
   * Callback for reporting errors when throws is false.
   */
  onMsgError?: (filePath: string, error: Error) => void
}

export interface TransformOpts extends Opts {
  /**
   * Virtual or real file path used for ID interpolation, error messages, and
   * inferring `scriptKind` (e.g., `.tsx` vs `.ts`). Defaults to `'file.tsx'`.
   */
  fileName?: string
  /**
   * Explicit TypeScript `ScriptKind`. Inferred from `fileName` when omitted.
   */
  scriptKind?: ScriptKind
  /**
   * Optional reusable `typescript/sync` `API` instance. When omitted, a
   * temporary `API` instance is created and closed around the transform.
   */
  api?: API
}

const DEFAULT_OPTS: Opts = {
  onMsgExtracted: () => undefined,
  onMetaExtracted: () => undefined,
}

function isMultipleMessageDecl(node: CallExpression): boolean {
  return (
    isIdentifier(node.expression) && node.expression.text === 'defineMessages'
  )
}

function isSingularMessageDecl(
  node: CallExpression | JsxOpeningElement | JsxSelfClosingElement,
  additionalComponentNames: string[]
): boolean {
  const compNames = new Set([
    'FormattedMessage',
    'defineMessage',
    'formatMessage',
    '$formatMessage',
    '$t',
    ...additionalComponentNames,
  ])
  let fnName = ''
  if (isCallExpression(node) && isIdentifier(node.expression)) {
    fnName = node.expression.text
  } else if (isJsxOpeningElement(node) && isIdentifier(node.tagName)) {
    fnName = node.tagName.text
  } else if (isJsxSelfClosingElement(node) && isIdentifier(node.tagName)) {
    fnName = node.tagName.text
  }
  return compNames.has(fnName)
}

function evaluateStringConcat(
  node: BinaryExpression
): [result: string, isStaticallyEvaluatable: boolean] {
  const right = unwrapTransparentTypeScriptExpression(node.right)
  const left = unwrapTransparentTypeScriptExpression(node.left)
  if (!isStringLiteral(right)) {
    return ['', false]
  }
  if (isStringLiteral(left)) {
    return [left.text + right.text, true]
  }
  if (isBinaryExpression(left)) {
    const [result, isStatic] = evaluateStringConcat(left)
    return [result + right.text, isStatic]
  }
  return ['', false]
}

function unwrapTransparentTypeScriptExpression(node: Expression): Expression {
  let current = node
  while (
    isAsExpression(current) ||
    isSatisfiesExpression(current) ||
    isNonNullExpression(current) ||
    isTypeAssertion(current) ||
    isParenthesizedExpression(current)
  ) {
    current = current.expression
  }
  return current
}

function unwrapObjectLiteralExpression(
  node: Expression | undefined
): ObjectLiteralExpression | undefined {
  if (!node) {
    return undefined
  }
  const expression = unwrapTransparentTypeScriptExpression(node)
  return isObjectLiteralExpression(expression) ? expression : undefined
}

function extractMessageDescriptor(
  node: ObjectLiteralExpression | JsxOpeningElement | JsxSelfClosingElement,
  {
    overrideIdFn,
    extractSourceLocation,
    preserveWhitespace,
    flatten,
    throws = true,
    onMsgError,
  }: Opts,
  sf: SourceFile
): MessageDescriptor | undefined {
  let extractionError: Error | null = null

  function handleError(errorMsg: string, errorNode?: Node): void {
    let locationMsg = errorMsg
    if (errorNode) {
      const {line, character} = sf.getLineAndCharacterOfPosition(
        errorNode.getStart(sf)
      )
      locationMsg = `${sf.fileName}:${line + 1}:${character + 1} ${errorMsg}`
    }
    const error = new Error(locationMsg)
    if (throws) {
      throw error
    }
    extractionError = error
    if (onMsgError) {
      onMsgError(sf.fileName, error)
    }
  }

  let properties:
    | NodeArray<ObjectLiteralElementLike>
    | NodeArray<JsxAttributeLike>
    | undefined = undefined
  if (isObjectLiteralExpression(node)) {
    properties = node.properties
  } else if (isJsxOpeningElement(node) || isJsxSelfClosingElement(node)) {
    properties = node.attributes.properties
  }
  const msg: MessageDescriptor = {id: ''}
  if (!properties) {
    return
  }

  properties.forEach(prop => {
    const name = 'name' in prop ? prop.name : undefined
    const initializer: Expression | JsxExpression | undefined =
      isPropertyAssignment(prop) || isJsxAttribute(prop)
        ? prop.initializer
        : undefined

    if (name && isIdentifier(name) && initializer) {
      const value = isPropertyAssignment(prop)
        ? unwrapTransparentTypeScriptExpression(prop.initializer)
        : initializer
      // {id: 'id'}
      if (isStringLiteral(value)) {
        // The parser keeps entities such as `&amp;` in JSX attribute strings,
        // but the JSX compiler decodes them.
        const text = isJsxAttribute(prop)
          ? decodeJsxEntities(value.text)
          : value.text
        switch (name.text) {
          case 'id':
            msg.id = text
            break
          case 'defaultMessage':
            msg.defaultMessage = text
            break
          case 'description':
            msg.description = text
            break
        }
      }
      // {id: `id`}
      else if (isNoSubstitutionTemplateLiteral(value)) {
        switch (name.text) {
          case 'id':
            msg.id = value.text
            break
          case 'defaultMessage':
            msg.defaultMessage = value.text
            break
          case 'description':
            msg.description = value.text
            break
        }
      }
      // {id: dedent`id`}
      // GH #5069: Only check for substitutions on message-related props
      else if (isTaggedTemplateExpression(value)) {
        const isMessageProp =
          name.text === 'id' ||
          name.text === 'defaultMessage' ||
          name.text === 'description'
        if (!isMessageProp) {
          return
        }

        const {template} = value
        if (!isNoSubstitutionTemplateLiteral(template)) {
          handleError(
            '[FormatJS] Tagged template expression must be no substitution',
            prop
          )
          return
        }

        switch (name.text) {
          case 'id':
            msg.id = template.text
            break
          case 'defaultMessage':
            msg.defaultMessage = template.text
            break
          case 'description':
            msg.description = template.text
            break
        }
      } else if (isJsxExpression(value) && value.expression) {
        const expression = unwrapTransparentTypeScriptExpression(
          value.expression
        )
        // <FormattedMessage foo={'barbaz'} />
        if (isStringLiteral(expression)) {
          switch (name.text) {
            case 'id':
              msg.id = expression.text
              break
            case 'defaultMessage':
              msg.defaultMessage = expression.text
              break
            case 'description':
              msg.description = expression.text
              break
          }
        }
        // description={{custom: 1}}
        else if (
          isObjectLiteralExpression(expression) &&
          name.text === 'description'
        ) {
          msg.description = objectLiteralExpressionToObj(expression)
        }
        // <FormattedMessage foo={`bar`} />
        else if (isNoSubstitutionTemplateLiteral(expression)) {
          switch (name.text) {
            case 'id':
              msg.id = expression.text
              break
            case 'defaultMessage':
              msg.defaultMessage = expression.text
              break
            case 'description':
              msg.description = expression.text
              break
          }
        }
        // <FormattedMessage foo={dedent`dedent Hello World!`} />
        // GH #5069: Only check for substitutions on message-related props
        else if (isTaggedTemplateExpression(expression)) {
          const isMessageProp =
            name.text === 'id' ||
            name.text === 'defaultMessage' ||
            name.text === 'description'
          if (!isMessageProp) {
            return
          }

          const {template} = expression
          if (!isNoSubstitutionTemplateLiteral(template)) {
            handleError(
              '[FormatJS] Tagged template expression must be no substitution',
              prop
            )
            return
          }
          switch (name.text) {
            case 'id':
              msg.id = template.text
              break
            case 'defaultMessage':
              msg.defaultMessage = template.text
              break
            case 'description':
              msg.description = template.text
              break
          }
        }
        // <FormattedMessage foo={'bar' + 'baz'} />
        else if (isBinaryExpression(expression)) {
          const [result, isStatic] = evaluateStringConcat(expression)
          if (isStatic) {
            switch (name.text) {
              case 'id':
                msg.id = result
                break
              case 'defaultMessage':
                msg.defaultMessage = result
                break
              case 'description':
                msg.description = result
                break
            }
          } else if (
            MESSAGE_DESC_KEYS.includes(name.text as keyof MessageDescriptor) &&
            name.text !== 'description'
          ) {
            handleError(
              `[FormatJS] \`${name.text}\` must be a string literal or statically evaluable expression to be extracted.`,
              prop
            )
            return
          }
        }
        // Non-static JSX expression for defaultMessage or id
        else if (
          MESSAGE_DESC_KEYS.includes(name.text as keyof MessageDescriptor) &&
          name.text !== 'description'
        ) {
          handleError(
            `[FormatJS] \`${name.text}\` must be a string literal to be extracted.`,
            prop
          )
          return
        }
      }
      // {defaultMessage: 'asd' + bar'}
      else if (isBinaryExpression(value)) {
        const [result, isStatic] = evaluateStringConcat(value)
        if (isStatic) {
          switch (name.text) {
            case 'id':
              msg.id = result
              break
            case 'defaultMessage':
              msg.defaultMessage = result
              break
            case 'description':
              msg.description = result
              break
          }
        } else if (
          MESSAGE_DESC_KEYS.includes(name.text as keyof MessageDescriptor) &&
          name.text !== 'description'
        ) {
          handleError(
            `[FormatJS] \`${name.text}\` must be a string literal or statically evaluable expression to be extracted.`,
            prop
          )
          return
        }
      }
      // description: {custom: 1}
      else if (
        isObjectLiteralExpression(value) &&
        name.text === 'description'
      ) {
        msg.description = objectLiteralExpressionToObj(value)
      }
      // Non-static value for defaultMessage or id
      else if (
        MESSAGE_DESC_KEYS.includes(name.text as keyof MessageDescriptor) &&
        name.text !== 'description'
      ) {
        handleError(
          `[FormatJS] \`${name.text}\` must be a string literal to be extracted.`,
          prop
        )
        return
      }
    }
  })

  if (extractionError) {
    return
  }
  if (!msg.defaultMessage && !msg.id) {
    return
  }

  if (msg.defaultMessage && !preserveWhitespace) {
    msg.defaultMessage = normalizeMessageWhitespace(msg.defaultMessage)
  }
  // GH #3537: Apply flatten transformation before calling overrideIdFn
  // so that the ID generation sees the same message format as the final output
  if (flatten && msg.defaultMessage) {
    try {
      msg.defaultMessage = printAST(
        hoistSelectors(parse(msg.defaultMessage, {captureEscapes: true}))
      )
    } catch (e: any) {
      const {line, character} = sf.getLineAndCharacterOfPosition(node.pos)
      throw new Error(
        `[formatjs] Cannot flatten message in file "${sf.fileName}" at line ${line + 1}, column ${character + 1}${msg.id ? ` with id "${msg.id}"` : ''}: ${e.message}\nMessage: ${msg.defaultMessage}`
      )
    }
  }
  if (msg.defaultMessage && overrideIdFn) {
    switch (typeof overrideIdFn) {
      case 'string':
        if (!msg.id) {
          const descriptionText = stringifyDescription(msg.description)
          msg.id = interpolateName(
            {resourcePath: sf.fileName} as any,
            overrideIdFn,
            {
              content: descriptionText
                ? `${msg.defaultMessage}#${descriptionText}`
                : msg.defaultMessage,
            }
          )
        }
        break
      case 'function':
        msg.id = overrideIdFn(
          msg.id,
          msg.defaultMessage,
          msg.description,
          sf.fileName
        )
        break
    }
  }
  if (extractSourceLocation) {
    return {
      ...msg,
      file: sf.fileName,
      start: node.pos,
      end: node.end,
    }
  }
  return msg
}

/**
 * Check if node is `foo.bar.formatMessage` node
 */
function isMemberMethodFormatMessageCall(
  node: CallExpression,
  additionalFunctionNames: string[]
): boolean {
  const fnNames = new Set([
    'formatMessage',
    '$formatMessage',
    ...additionalFunctionNames,
  ])
  const method = node.expression

  // Handle foo.formatMessage()
  if (isPropertyAccessExpression(method)) {
    return fnNames.has(method.name.text)
  }

  // GH #4471: Handle foo.formatMessage<T>?.() - when both generics and optional chaining are used
  if (isExpressionWithTypeArguments(method)) {
    const expr = method.expression
    if (isPropertyAccessExpression(expr)) {
      return fnNames.has(expr.name.text)
    }
  }

  // Handle formatMessage()
  return isIdentifier(method) && fnNames.has(method.text)
}

function extractMessageFromJsxComponent(
  node: JsxSelfClosingElement,
  opts: Opts,
  sf: SourceFile
): JsxSelfClosingElement
function extractMessageFromJsxComponent(
  node: JsxOpeningElement,
  opts: Opts,
  sf: SourceFile
): JsxOpeningElement
function extractMessageFromJsxComponent(
  node: JsxOpeningElement | JsxSelfClosingElement,
  opts: Opts,
  sf: SourceFile
): JsxOpeningElement | JsxSelfClosingElement {
  const {onMsgExtracted} = opts
  if (!isSingularMessageDecl(node, opts.additionalComponentNames || [])) {
    return node
  }
  const msg = extractMessageDescriptor(node, opts, sf)
  if (!msg) {
    return node
  }
  if (typeof onMsgExtracted === 'function') {
    onMsgExtracted(sf.fileName, [msg])
  }

  const newProps = generateNewProperties(
    node.attributes,
    {
      defaultMessage: opts.removeDefaultMessage
        ? undefined
        : msg.defaultMessage,
      id: msg.id,
    },
    opts.ast
  )

  if (isJsxOpeningElement(node)) {
    return f.updateJsxOpeningElement(
      node,
      node.tagName,
      node.typeArguments,
      f.createJsxAttributes(newProps)
    )
  }

  return f.updateJsxSelfClosingElement(
    node,
    node.tagName,
    node.typeArguments,
    f.createJsxAttributes(newProps)
  )
}

function setAttributesInObject(
  node: ObjectLiteralExpression,
  msg: MessageDescriptor,
  ast?: boolean
): ObjectLiteralExpression {
  const newProps: ObjectLiteralElementLike[] = []
  let insertAt = 0
  let hasRuntimeId = false

  for (const prop of node.properties) {
    if (isSpreadAssignment(prop)) {
      newProps.push(prop)
      // Extracted values must win over whatever the spread contains
      insertAt = newProps.length
      hasRuntimeId = true
      continue
    }
    const key = prop.name && isIdentifier(prop.name) ? prop.name.text : ''
    if (MESSAGE_DESC_KEYS.includes(key as keyof MessageDescriptor)) {
      // `{id}` and `{defaultMessage}` are not extracted, so keep them unless
      // there is an extracted value to replace them with
      if (
        isPropertyAssignment(prop) ||
        key === 'description' ||
        msg[key as keyof MessageDescriptor]
      ) {
        continue
      }
      hasRuntimeId ||= key === 'id'
    }
    newProps.push(prop)
  }

  const msgProps: PropertyAssignment[] = []
  if (msg.id || !hasRuntimeId) {
    msgProps.push(
      f.createPropertyAssignment(
        undefined,
        f.createIdentifier('id'),
        undefined,
        undefined,
        f.createStringLiteral(msg.id, TokenFlags.None)
      )
    )
  }
  if (msg.defaultMessage) {
    msgProps.push(
      f.createPropertyAssignment(
        undefined,
        f.createIdentifier('defaultMessage'),
        undefined,
        undefined,
        ast
          ? messageASTToTSNode(parse(msg.defaultMessage))
          : f.createStringLiteral(msg.defaultMessage, TokenFlags.None)
      )
    )
  }
  newProps.splice(insertAt, 0, ...msgProps)
  return f.createObjectLiteralExpression(newProps)
}

// JSX attribute strings have entities but no backslash escapes, while the printer
// escapes them like JS strings. Print anything it could change as `{"..."}`.
function createJsxAttributeValue(text: string): StringLiteral | JsxExpression {
  const literal = f.createStringLiteral(text, TokenFlags.None)
  return /[&"\\]|[^ -~]/.test(text)
    ? f.createJsxExpression(undefined, literal)
    : literal
}

function generateNewProperties(
  node: JsxAttributes,
  msg: MessageDescriptor,
  ast?: boolean
): JsxAttributeLike[] {
  const newProps: JsxAttributeLike[] = []
  let insertAt = 0

  for (const prop of node.properties) {
    if (!isJsxAttribute(prop)) {
      newProps.push(prop)
      // Extracted values must win over whatever the spread contains
      insertAt = newProps.length
      continue
    }
    if (
      isIdentifier(prop.name) &&
      MESSAGE_DESC_KEYS.includes(prop.name.text as keyof MessageDescriptor)
    ) {
      continue
    }
    newProps.push(prop)
  }

  const msgProps: JsxAttribute[] = []
  // Without an extracted id, the spread may be what provides it
  if (msg.id || !insertAt) {
    msgProps.push(
      f.createJsxAttribute(
        f.createIdentifier('id'),
        createJsxAttributeValue(msg.id)
      )
    )
  }
  if (msg.defaultMessage) {
    msgProps.push(
      f.createJsxAttribute(
        f.createIdentifier('defaultMessage'),
        ast
          ? f.createJsxExpression(
              undefined,
              messageASTToTSNode(parse(msg.defaultMessage))
            )
          : createJsxAttributeValue(msg.defaultMessage)
      )
    )
  }
  newProps.splice(insertAt, 0, ...msgProps)
  return newProps
}

function extractMessagesFromCallExpression(
  node: CallExpression,
  opts: Opts,
  sf: SourceFile
): CallExpression {
  const {onMsgExtracted, additionalFunctionNames} = opts
  if (isMultipleMessageDecl(node)) {
    const [arg, ...restArgs] = node.arguments
    const descriptorsObj = unwrapObjectLiteralExpression(arg)
    if (descriptorsObj) {
      const properties = descriptorsObj.properties
      // Not every property is a message, so keep the result at the index of its property
      const msgByProp = properties.map(prop => {
        const descriptor =
          isPropertyAssignment(prop) &&
          unwrapObjectLiteralExpression(prop.initializer)
        return descriptor
          ? extractMessageDescriptor(descriptor, opts, sf)
          : undefined
      })
      const msgs = msgByProp.filter((msg): msg is MessageDescriptor => !!msg)
      if (!msgs.length) {
        return node
      }
      debug('Multiple messages extracted from "%s": %s', sf.fileName, msgs)
      if (typeof onMsgExtracted === 'function') {
        onMsgExtracted(sf.fileName, msgs)
      }

      const clonedProperties = properties.map((prop, i) => {
        const msg = msgByProp[i]
        const descriptor =
          msg &&
          isPropertyAssignment(prop) &&
          unwrapObjectLiteralExpression(prop.initializer)
        if (!descriptor) {
          return prop
        }

        return f.createPropertyAssignment(
          undefined,
          prop.name,
          undefined,
          undefined,
          setAttributesInObject(
            descriptor,
            {
              defaultMessage: opts.removeDefaultMessage
                ? undefined
                : msg.defaultMessage,
              id: msg.id,
            },
            opts.ast
          )
        )
      })
      const clonedDescriptorsObj =
        f.createObjectLiteralExpression(clonedProperties)
      return f.updateCallExpression(
        node,
        node.expression,
        node.questionDotToken,
        node.typeArguments,
        [clonedDescriptorsObj, ...restArgs]
      )
    }
  } else if (
    isSingularMessageDecl(node, opts.additionalComponentNames || []) ||
    isMemberMethodFormatMessageCall(node, additionalFunctionNames || [])
  ) {
    const [descriptorsObj, ...restArgs] = node.arguments
    const descriptor = unwrapObjectLiteralExpression(descriptorsObj)
    if (descriptor) {
      const msg = extractMessageDescriptor(descriptor, opts, sf)
      if (!msg) {
        return node
      }
      debug('Message extracted from "%s": %s', sf.fileName, msg)
      if (typeof onMsgExtracted === 'function') {
        onMsgExtracted(sf.fileName, [msg])
      }

      return f.updateCallExpression(
        node,
        node.expression,
        node.questionDotToken,
        node.typeArguments,
        [
          setAttributesInObject(
            descriptor,
            {
              defaultMessage: opts.removeDefaultMessage
                ? undefined
                : msg.defaultMessage,
              id: msg.id,
            },
            opts.ast
          ),
          ...restArgs,
        ]
      )
    }
  }
  return node
}

const PRAGMA_REGEX = /^\/\/ @([^\s]*) (.*)$/m

function visitNode(node: Node, sf: SourceFile, opts: Opts): Node {
  const newNode = isCallExpression(node)
    ? extractMessagesFromCallExpression(node, opts, sf)
    : isJsxOpeningElement(node) || isJsxSelfClosingElement(node)
      ? extractMessageFromJsxComponent(node as JsxOpeningElement, opts, sf)
      : node
  return visitEachChild(newNode, child => visitNode(child, sf, opts))
}

/**
 * Transform an already-parsed TypeScript 7 `SourceFile` AST in place (returning
 * the transformed `SourceFile`).
 */
export function transformSourceFile(
  sf: SourceFile,
  opts: Opts = {}
): SourceFile {
  const mergedOpts: Opts = {...DEFAULT_OPTS, ...opts}
  debug('Transforming options', mergedOpts)
  const pragmaResult = PRAGMA_REGEX.exec(sf.text)
  if (pragmaResult) {
    debug('Pragma found', pragmaResult)
    const [, pragma, kvString] = pragmaResult
    if (pragma === mergedOpts.pragma) {
      const kvs = kvString.split(' ')
      const result: Record<string, string> = {}
      for (const kv of kvs) {
        const [k, v] = kv.split(':')
        result[k] = v
      }
      debug('Pragma extracted', result)
      if (typeof mergedOpts.onMetaExtracted === 'function') {
        mergedOpts.onMetaExtracted(sf.fileName, result)
      }
    }
  }
  return visitEachChild(sf, child => visitNode(child, sf, mergedOpts))
}

/**
 * Transform TypeScript/TSX/JS/JSX source text using TypeScript 7's
 * `typescript/ast` + `typescript/sync` APIs and return the transformed source.
 */
export function transform(
  sourceText: string,
  opts: TransformOpts = {}
): string {
  const {fileName = 'file.tsx', scriptKind, api: providedApi, ...rest} = opts
  const api = providedApi ?? new API()
  try {
    const retained = api.createSourceFile(
      fileName,
      sourceText,
      scriptKind !== undefined ? {scriptKind} : undefined
    )
    try {
      const transformed = transformSourceFile(retained.sourceFile, rest)
      return api.printer.printFile(transformed)
    } finally {
      retained.dispose()
    }
  } finally {
    if (!providedApi) {
      api.close()
    }
  }
}
