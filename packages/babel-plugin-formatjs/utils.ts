import type * as t from '@babel/types'
import {parse} from '@formatjs/icu-messageformat-parser'
import {hoistSelectors} from '@formatjs/icu-messageformat-parser/manipulator.js'
import {printAST} from '@formatjs/icu-messageformat-parser/printer.js'
import {
  interpolateName,
  normalizeMessageWhitespace,
  stringifyDescription,
} from '@formatjs/ts-transformer'

import {type NodePath} from '@babel/core'
import {
  type ExtractedMessageDescriptor,
  type MessageDescriptor,
  type MessageDescriptorPath,
  type Options,
} from '#packages/babel-plugin-formatjs/types.js'

const DESCRIPTOR_PROPS = new Set<keyof MessageDescriptorPath>([
  'id',
  'description',
  'defaultMessage',
])

export function unwrapExpression(path: NodePath<any>): NodePath<any> {
  while (
    path.isTSAsExpression() ||
    path.isTSSatisfiesExpression() ||
    path.isTSNonNullExpression() ||
    path.isTSTypeAssertion() ||
    path.isTypeCastExpression() ||
    path.isParenthesizedExpression()
  ) {
    path = path.get('expression') as NodePath<any>
  }
  return path
}

function evaluatePath(path: NodePath<any>): string {
  const evaluated = unwrapExpression(path).evaluate()
  if (evaluated.confident) {
    return evaluated.value
  }

  throw path.buildCodeFrameError(
    '[React Intl] Messages must be statically evaluate-able for extraction.'
  )
}

export function getMessageDescriptorKey(path: NodePath<any>): string {
  if (path.isIdentifier() || path.isJSXIdentifier()) {
    return path.node.name
  }

  return evaluatePath(path)
}

function getMessageDescriptorValue(
  path?:
    | NodePath<t.StringLiteral>
    | NodePath<t.JSXExpressionContainer>
    | NodePath<t.TemplateLiteral>,
  isMessageNode?: boolean
) {
  if (!path) {
    return ''
  }
  if (path.isJSXExpressionContainer()) {
    // If this is already compiled, no need to recompiled it
    if (
      isMessageNode &&
      unwrapExpression(path.get('expression')).isArrayExpression()
    ) {
      return ''
    }
    path = path.get('expression') as NodePath<t.StringLiteral>
  }

  // Always trim the Message Descriptor values.
  const descriptorValue = evaluatePath(path)

  return descriptorValue
}

// JSON-like literal values in an object description. Anything else
// (identifiers, calls, spreads, computed keys, ...) is dropped, matching
// the other extractors (#8674).
function literalToObj(node: t.Node): unknown {
  switch (node.type) {
    case 'StringLiteral':
    case 'BooleanLiteral':
      return node.value
    case 'NumericLiteral':
      // Match the CLI's JSON extraction: `1e999` is `null`, `-0` is `0`.
      return Number.isFinite(node.value) ? node.value + 0 : null
    case 'NullLiteral':
      return null
    case 'TemplateLiteral':
      return node.expressions.length === 0
        ? (node.quasis[0].value.cooked ?? undefined)
        : undefined
    case 'TaggedTemplateExpression':
      return literalToObj(node.quasi)
    case 'UnaryExpression': {
      const operand = literalToObj(node.argument)
      if (typeof operand === 'number') {
        if (node.operator === '-') {
          return -operand + 0
        }
        if (node.operator === '+') {
          return operand
        }
      }
      let argument: t.Node = node.argument
      while (
        argument.type === 'TSAsExpression' ||
        argument.type === 'TSSatisfiesExpression' ||
        argument.type === 'TSNonNullExpression' ||
        argument.type === 'TSTypeAssertion' ||
        argument.type === 'TypeCastExpression' ||
        argument.type === 'ParenthesizedExpression'
      ) {
        argument = argument.expression
      }
      if (
        operand === null &&
        (node.operator === '-' || node.operator === '+') &&
        (argument.type === 'NumericLiteral' ||
          argument.type === 'UnaryExpression')
      ) {
        // `-1e999` / `+1e999`: the operand already normalized to `null`.
        return null
      }
      return undefined
    }
    case 'BinaryExpression': {
      if (node.operator !== '+') {
        return undefined
      }
      const left = literalToObj(node.left)
      const right = literalToObj(node.right)
      return typeof left === 'string' && typeof right === 'string'
        ? left + right
        : undefined
    }
    case 'ArrayExpression':
      return node.elements.map(element =>
        element ? (literalToObj(element) ?? null) : null
      )
    case 'ObjectExpression':
      return objectExpressionToObj(node)
    case 'TSAsExpression':
    case 'TSSatisfiesExpression':
    case 'TSNonNullExpression':
    case 'TSTypeAssertion':
    case 'TypeCastExpression':
    case 'ParenthesizedExpression':
      return literalToObj(node.expression)
    default:
      return undefined
  }
}

function objectExpressionToObj(node: t.ObjectExpression): object {
  const all: Record<string, unknown> = {}
  for (const prop of node.properties) {
    if (prop.type !== 'ObjectProperty' || prop.computed) {
      continue
    }
    let key: string | undefined
    if (prop.key.type === 'Identifier' || prop.key.type === 'StringLiteral') {
      key = prop.key.type === 'Identifier' ? prop.key.name : prop.key.value
    } else if (prop.key.type === 'NumericLiteral') {
      key = String(prop.key.value)
    }
    // A literal `__proto__` key sets the prototype instead of defining a
    // property, so it never reaches the extracted description.
    if (key === undefined || key === '__proto__') {
      continue
    }
    const value = literalToObj(prop.value)
    if (value !== undefined) {
      all[key] = value
    }
  }
  return all
}

function getDescriptionValue(
  path?: MessageDescriptorPath['description']
): string | object | undefined {
  if (!path) {
    return undefined
  }
  const expression = path.isJSXExpressionContainer()
    ? unwrapExpression(path.get('expression') as NodePath<any>)
    : unwrapExpression(path as NodePath<any>)
  if (expression.isObjectExpression()) {
    return objectExpressionToObj(expression.node)
  }
  return getMessageDescriptorValue(path)
}

export function createMessageDescriptor(
  propPaths: [
    NodePath<t.JSXIdentifier> | NodePath<t.Identifier>,
    NodePath<t.StringLiteral> | NodePath<t.JSXExpressionContainer>,
  ][]
): MessageDescriptorPath {
  return propPaths.reduce(
    (hash: MessageDescriptorPath, [keyPath, valuePath]) => {
      const key = getMessageDescriptorKey(
        keyPath
      ) as keyof MessageDescriptorPath

      if (DESCRIPTOR_PROPS.has(key)) {
        hash[key] = valuePath
      }

      return hash
    },
    {
      id: undefined,
      defaultMessage: undefined,
      description: undefined,
    }
  )
}

export function evaluateMessageDescriptor(
  descriptorPath: MessageDescriptorPath,
  isJSXSource = false,
  filename: string | undefined,
  idInterpolationPattern?: string,
  overrideIdFn?: Options['overrideIdFn'],
  preserveWhitespace?: Options['preserveWhitespace'],
  flatten?: Options['flatten']
): MessageDescriptor {
  let id = getMessageDescriptorValue(descriptorPath.id)
  let defaultMessage = getICUMessageValue(
    descriptorPath.defaultMessage,
    {
      isJSXSource,
    },
    preserveWhitespace
  )
  const description = getDescriptionValue(descriptorPath.description)

  // GH #3537: Apply flatten transformation before calling overrideIdFn
  // so that the ID generation sees the same message format as the final output
  if (flatten && defaultMessage) {
    try {
      defaultMessage = printAST(
        hoistSelectors(parse(defaultMessage, {captureEscapes: true}))
      )
    } catch (e: any) {
      const loc = descriptorPath.defaultMessage?.node.loc
      const locationStr = loc
        ? ` at line ${loc.start.line}, column ${loc.start.column + 1}`
        : ''
      throw new Error(
        `[formatjs] Cannot flatten message in file "${filename}"${locationStr}${id ? ` with id "${id}"` : ''}: ${e.message}\nMessage: ${defaultMessage}`
      )
    }
  }

  if (overrideIdFn) {
    id = overrideIdFn(id, defaultMessage, description, filename)
  } else if (!id && idInterpolationPattern && defaultMessage) {
    const descriptionText = stringifyDescription(description)
    id = interpolateName(
      {resourcePath: filename} as any,
      idInterpolationPattern,
      {
        content: descriptionText
          ? `${defaultMessage}#${descriptionText}`
          : defaultMessage,
      }
    )
  }
  const descriptor: MessageDescriptor = {
    id,
  }

  if (description) {
    descriptor.description = description
  }
  if (defaultMessage) {
    descriptor.defaultMessage = defaultMessage
  }

  return descriptor
}

function getICUMessageValue(
  messagePath?:
    | NodePath<t.StringLiteral>
    | NodePath<t.TemplateLiteral>
    | NodePath<t.JSXExpressionContainer>,
  {isJSXSource = false} = {},
  preserveWhitespace?: Options['preserveWhitespace']
) {
  if (!messagePath) {
    return ''
  }
  let message = getMessageDescriptorValue(messagePath, true)

  if (!preserveWhitespace) {
    message = normalizeMessageWhitespace(message)
  }

  try {
    parse(message)
  } catch (parseError) {
    if (
      isJSXSource &&
      messagePath.isLiteral() &&
      message.indexOf('\\\\') >= 0
    ) {
      throw messagePath.buildCodeFrameError(
        '[React Intl] Message failed to parse. ' +
          'It looks like `\\`s were used for escaping, ' +
          "this won't work with JSX string literals. " +
          'Wrap with `{}`. ' +
          'See: http://facebook.github.io/react/docs/jsx-gotchas.html'
      )
    }

    throw messagePath.buildCodeFrameError(
      '[React Intl] Message failed to parse. ' +
        'See: https://formatjs.github.io/docs/core-concepts/icu-syntax' +
        `\n${parseError}`
    )
  }
  return message
}
const EXTRACTED = Symbol('FormatJSExtracted')
/**
 * Tag a node as extracted
 * Store this in the node itself so that multiple passes work. Specifically
 * if we remove `description` in the 1st pass, 2nd pass will fail since
 * it expect `description` to be there.
 * HACK: We store this in the node instance since this persists across
 * multiple plugin runs
 * @param path
 */
export function tagAsExtracted(path: NodePath<any>): void {
  path.node[EXTRACTED] = true
}
/**
 * Check if a node was extracted
 * @param path
 */
export function wasExtracted(path: NodePath<any>): boolean {
  return !!path.node[EXTRACTED]
}

/**
 * Store a message in our global messages
 * @param messageDescriptor
 * @param path
 * @param opts
 * @param filename
 * @param messages
 */
export function storeMessage(
  {id, description, defaultMessage}: MessageDescriptor,
  path: NodePath<any>,
  {extractSourceLocation}: Options,

  filename: string | undefined,
  messages: ExtractedMessageDescriptor[]
): void {
  if (!id && !defaultMessage) {
    throw path.buildCodeFrameError(
      '[React Intl] Message Descriptors require an `id` or `defaultMessage`.'
    )
  }

  let loc = {}
  if (extractSourceLocation) {
    loc = {
      file: filename,
      ...path.node.loc,
    }
  }
  messages.push({id, description, defaultMessage, ...loc})
}
