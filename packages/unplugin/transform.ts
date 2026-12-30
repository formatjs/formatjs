import {evaluateStrings} from '@formatjs/cli-lib/static-evaluation'
import {parseSync, Visitor} from 'oxc-parser'
import type {CallExpression, JSXOpeningElement} from 'oxc-parser'
import type {TransformHookFilter} from 'unplugin'
import MagicString from 'magic-string'
import {
  decodeJsxEntities,
  interpolateName,
  normalizeMessageWhitespace,
  stringifyDescription,
} from '@formatjs/ts-transformer'
import {parse} from '@formatjs/icu-messageformat-parser'
import {hoistSelectors} from '@formatjs/icu-messageformat-parser/manipulator.js'
import {printAST} from '@formatjs/icu-messageformat-parser/printer.js'

export interface Options {
  overrideIdFn?: (
    id: string | undefined,
    defaultMessage: string | undefined,
    description: string | object | undefined,
    filePath: string
  ) => string
  idInterpolationPattern?: string
  removeDefaultMessage?: boolean
  additionalComponentNames?: string[]
  additionalFunctionNames?: string[]
  ast?: boolean
  preserveWhitespace?: boolean
  flatten?: boolean
  filter?: TransformHookFilter
  sourceMap?: boolean
}

const DEFAULT_ID_INTERPOLATION_PATTERN = '[sha512:contenthash:base64:6]'

export const DEFAULT_COMPONENT_NAMES: readonly string[] = ['FormattedMessage']

export const DEFAULT_FUNCTION_NAMES: readonly string[] = [
  'formatMessage',
  '$t',
  '$formatMessage',
  'defineMessage',
  'defineMessages',
]

interface MessageDescriptor {
  id?: string
  defaultMessage?: string
  description?: string | object
}

interface ValueLocation {
  start: number
  end: number
  value: string
  propertyStart?: number
  shorthand?: string
}

// Whitespace and comments between a property and its comma
const TRAILING_COMMA_REGEX = /(?:\s|\/\/[^\n]*\n|\/\*(?:[^*]|\*(?!\/))*\*\/)*,/y

interface DescriptorLocation {
  id?: ValueLocation
  defaultMessage?: ValueLocation
  description?: ValueLocation
  /** Position right after the opening `{` or element name — stable insertion point for `id` */
  insertionPoint?: number
}

function printJSXAttributeValue(value: string): string {
  const quoted = JSON.stringify(value)
  // JSX strings have no backslash escapes, and they decode entities.
  return quoted === `"${value}"` && !value.includes('&')
    ? quoted
    : `{${quoted}}`
}

export function transform(
  code: string,
  id: string,
  options: Options
):
  | {code: string; map: ReturnType<MagicString['generateMap']> | undefined}
  | undefined {
  const {
    overrideIdFn,
    idInterpolationPattern = DEFAULT_ID_INTERPOLATION_PATTERN,
    removeDefaultMessage = false,
    additionalComponentNames = [],
    additionalFunctionNames = [],
    ast: preParseAst = false,
    preserveWhitespace = false,
    flatten = false,
    sourceMap = true,
  } = options

  const componentNames = new Set([
    ...DEFAULT_COMPONENT_NAMES,
    ...additionalComponentNames,
  ])
  const functionNames = new Set([
    ...DEFAULT_FUNCTION_NAMES,
    ...additionalFunctionNames,
  ])
  // Compiled JSX runtime functions: _jsx(Component, props), React.createElement(Component, props)
  const jsxRuntimeFunctions = new Set([
    'jsx',
    '_jsx',
    'jsxs',
    '_jsxs',
    'jsxDEV',
    '_jsxDEV',
    'createElement',
  ])

  const filename = id.replace(/[?#].*$/, '')
  const result = parseSync(filename, code, {sourceType: 'module'})
  const program = result.program
  let evaluatedStrings: Map<string, string> | undefined

  let s: MagicString | undefined

  function unwrapTransparentTypeScriptExpression(node: any): any {
    let current = node
    while (
      current?.type === 'ParenthesizedExpression' ||
      current?.type === 'TSAsExpression' ||
      current?.type === 'TSSatisfiesExpression' ||
      current?.type === 'TSTypeAssertion' ||
      current?.type === 'TSNonNullExpression'
    ) {
      current = current.expression
    }
    return current
  }

  function unwrapObjectExpression(node: any): any {
    const expression = unwrapTransparentTypeScriptExpression(node)
    return expression?.type === 'ObjectExpression' ? expression : undefined
  }

  function getStaticValue(node: any): string | undefined {
    node = unwrapTransparentTypeScriptExpression(node)
    if (!node) return undefined
    if (node.type === 'StringLiteral' || node.type === 'Literal') {
      if (typeof node.value === 'string') return node.value
      return undefined
    }
    if (node.type === 'ArrayExpression' || node.type === 'ObjectExpression')
      return undefined
    if (!evaluatedStrings) {
      const spans: {start: number; end: number}[] = []
      const fields = new Set(['id', 'defaultMessage', 'description'])
      const collect = (value: any) => {
        value = unwrapTransparentTypeScriptExpression(value)
        if (value) spans.push({start: value.start, end: value.end})
      }
      new Visitor({
        Property(property: any) {
          if (fields.has(property.key?.name ?? property.key?.value))
            collect(property.value)
        },
        JSXAttribute(attribute: any) {
          if (
            fields.has(attribute.name?.name) &&
            attribute.value?.type === 'JSXExpressionContainer'
          ) {
            collect(attribute.value.expression)
          }
        },
      }).visit(program)
      evaluatedStrings = new Map(
        evaluateStrings(code, filename, spans).map(value => [
          `${value.start}:${value.end}`,
          value.value,
        ])
      )
    }
    return evaluatedStrings.get(`${node.start}:${node.end}`)
  }

  // JSON-like literal values in an object description. Anything else
  // (identifiers, calls, spreads, computed keys, ...) is dropped, matching
  // the other extractors (#8674).
  function literalToObj(node: any): unknown {
    node = unwrapTransparentTypeScriptExpression(node)
    if (!node) return undefined
    switch (node.type) {
      case 'Literal':
      case 'StringLiteral':
      case 'NumericLiteral':
      case 'BooleanLiteral':
        if (typeof node.value === 'number') {
          // Match the CLI's JSON extraction: `1e999` is `null`, `-0` is `0`.
          return Number.isFinite(node.value) ? node.value + 0 : null
        }
        return typeof node.value === 'string' ||
          typeof node.value === 'boolean' ||
          node.value === null
          ? node.value
          : undefined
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
          if (node.operator === '-') return -operand + 0
          if (node.operator === '+') return operand
        }
        const argument = unwrapTransparentTypeScriptExpression(node.argument)
        if (
          operand === null &&
          (node.operator === '-' || node.operator === '+') &&
          (argument.type === 'NumericLiteral' ||
            typeof argument.value === 'number' ||
            argument.type === 'UnaryExpression')
        ) {
          // `-1e999` / `+1e999`: the operand already normalized to `null`.
          return null
        }
        return undefined
      }
      case 'BinaryExpression': {
        if (node.operator !== '+') return undefined
        const left = literalToObj(node.left)
        const right = literalToObj(node.right)
        return typeof left === 'string' && typeof right === 'string'
          ? left + right
          : undefined
      }
      case 'ArrayExpression':
        return node.elements.map((element: any) =>
          element ? (literalToObj(element) ?? null) : null
        )
      case 'ObjectExpression':
        return objectExpressionToObj(node)
      default:
        return undefined
    }
  }

  function objectExpressionToObj(node: any): object {
    const all: Record<string, unknown> = {}
    for (const prop of node.properties) {
      if (
        (prop.type !== 'Property' && prop.type !== 'ObjectProperty') ||
        prop.computed ||
        prop.method ||
        (prop.kind && prop.kind !== 'init')
      ) {
        continue
      }
      let key: string | undefined
      if (prop.key.type === 'Identifier') {
        key = prop.key.name
      } else if (
        prop.key.type === 'Literal' ||
        prop.key.type === 'StringLiteral' ||
        prop.key.type === 'NumericLiteral'
      ) {
        if (
          typeof prop.key.value === 'string' ||
          typeof prop.key.value === 'number'
        ) {
          key = String(prop.key.value)
        }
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

  function extractDescriptor(
    objNode: any
  ):
    | {descriptor: MessageDescriptor; locations: DescriptorLocation}
    | undefined {
    const properties = objNode.properties
    const descriptor: MessageDescriptor = {}
    const locations: DescriptorLocation = {}

    // Use the position right after `{` as a stable insertion point
    locations.insertionPoint = objNode.start + 1

    for (const prop of properties) {
      if (prop.type !== 'Property' && prop.type !== 'ObjectProperty') continue
      const key = prop.key
      let name: string | undefined
      if (key.type === 'Identifier') name = key.name
      else if (key.type === 'StringLiteral' || key.type === 'Literal') {
        name = key.value as string
      }
      if (!name) continue
      if (name !== 'id' && name !== 'defaultMessage' && name !== 'description')
        continue
      const keyName: keyof MessageDescriptor = name

      const valueNode = unwrapTransparentTypeScriptExpression(prop.value)
      const val =
        name === 'description' && valueNode?.type === 'ObjectExpression'
          ? objectExpressionToObj(valueNode)
          : getStaticValue(valueNode)
      if (val === undefined) continue

      if (keyName === 'description') {
        descriptor.description = val
      } else {
        descriptor[keyName] = val as string
      }
      locations[keyName] = {
        start: prop.value.start,
        end: prop.value.end,
        value: typeof val === 'string' ? val : '',
        propertyStart: prop.start,
        shorthand: prop.shorthand ? name : undefined,
      }
    }

    if (!descriptor.defaultMessage && !descriptor.id) return undefined
    return {descriptor, locations}
  }

  function extractJSXDescriptor(
    elementNode: any
  ):
    | {descriptor: MessageDescriptor; locations: DescriptorLocation}
    | undefined {
    const attributes = elementNode.attributes || []
    const descriptor: MessageDescriptor = {}
    const locations: DescriptorLocation = {}

    // Always insert after the element name and its type arguments so the id
    // survives even when the first attribute (e.g. description) is removed.
    locations.insertionPoint =
      elementNode.typeArguments?.end ?? elementNode.name.end

    for (const attr of attributes) {
      if (attr.type !== 'JSXAttribute') continue
      const attrName = attr.name
      if (!attrName || attrName.type !== 'JSXIdentifier') continue
      const n = attrName.name
      if (n !== 'id' && n !== 'defaultMessage' && n !== 'description') continue
      const keyName: keyof MessageDescriptor = n

      let val: string | object | undefined
      const valueNode = attr.value
      if (!valueNode) continue

      if (valueNode.type === 'StringLiteral' || valueNode.type === 'Literal') {
        val = decodeJsxEntities(valueNode.value as string)
      } else if (valueNode.type === 'JSXExpressionContainer') {
        const expression = unwrapTransparentTypeScriptExpression(
          valueNode.expression
        )
        val =
          n === 'description' && expression?.type === 'ObjectExpression'
            ? objectExpressionToObj(expression)
            : getStaticValue(valueNode.expression)
      }

      if (val === undefined) continue

      if (keyName === 'description') {
        descriptor.description = val
      } else {
        descriptor[keyName] = val as string
      }
      locations[keyName] = {
        start: attr.value.start,
        end: attr.value.end,
        value: typeof val === 'string' ? val : '',
        propertyStart: attr.start,
      }
    }

    if (!descriptor.defaultMessage && !descriptor.id) return undefined
    return {descriptor, locations}
  }

  function processDescriptor(
    descriptor: MessageDescriptor,
    locations: DescriptorLocation,
    isJSX: boolean
  ): void {
    let {defaultMessage, description} = descriptor
    let existingId = descriptor.id

    // Normalize whitespace on defaultMessage
    if (defaultMessage && !preserveWhitespace) {
      defaultMessage = normalizeMessageWhitespace(defaultMessage)
    }

    // Apply flatten transformation (hoist selectors + normalize ICU format via printAST)
    // This must happen before ID generation so the ID matches formatjs extract and babel-plugin-formatjs
    if (flatten && defaultMessage) {
      try {
        defaultMessage = printAST(
          hoistSelectors(parse(defaultMessage, {captureEscapes: true}))
        )
      } catch {
        // If parsing fails, keep the original message
      }
    }

    // Generate ID
    let newId = existingId
    if (overrideIdFn) {
      newId = overrideIdFn(existingId, defaultMessage, description, id)
    } else if (!existingId && idInterpolationPattern && defaultMessage) {
      const descriptionText = stringifyDescription(description)
      newId = interpolateName(
        {resourcePath: id} as any,
        idInterpolationPattern,
        {
          content: descriptionText
            ? `${defaultMessage}#${descriptionText}`
            : defaultMessage,
        }
      )
    }

    if (!newId && !defaultMessage) return

    if (!s) s = new MagicString(code)

    // Insert/update id
    if (newId) {
      if (locations.id) {
        // Replace existing id value
        s.overwrite(
          locations.id.start,
          locations.id.end,
          isJSX
            ? printJSXAttributeValue(newId)
            : `${locations.id.shorthand ? 'id: ' : ''}${JSON.stringify(newId)}`
        )
      } else if (locations.insertionPoint != null) {
        // Insert id at a stable position (after `{` for objects, before first attr for JSX)
        if (isJSX) {
          s.appendLeft(
            locations.insertionPoint,
            ` id=${printJSXAttributeValue(newId)}`
          )
        } else {
          s.appendRight(
            locations.insertionPoint,
            `id: ${JSON.stringify(newId)}, `
          )
        }
      }
    }

    // Remove description
    if (locations.description) {
      if (isJSX) {
        // For JSX, we need to remove the whole attribute including the key
        // Find the JSX attribute that contains this value
        removeJSXAttribute(locations.description)
      } else {
        removeObjectProperty(locations.description)
      }
    }

    // Handle defaultMessage
    if (locations.defaultMessage) {
      if (removeDefaultMessage) {
        if (isJSX) {
          removeJSXAttribute(locations.defaultMessage)
        } else {
          removeObjectProperty(locations.defaultMessage)
        }
      } else if (defaultMessage) {
        if (preParseAst) {
          const parsed = parse(defaultMessage)
          const jsonStr = JSON.stringify(parsed)
          s.overwrite(
            locations.defaultMessage.start,
            locations.defaultMessage.end,
            isJSX
              ? `{${jsonStr}}`
              : `${locations.defaultMessage.shorthand ? 'defaultMessage: ' : ''}${jsonStr}`
          )
        } else if (
          !isJSX &&
          defaultMessage !== locations.defaultMessage.value
        ) {
          // Whitespace was normalized, update the value
          s.overwrite(
            locations.defaultMessage.start,
            locations.defaultMessage.end,
            `${locations.defaultMessage.shorthand ? 'defaultMessage: ' : ''}${JSON.stringify(defaultMessage)}`
          )
        }
      }
    }
  }

  function removeObjectProperty(loc: ValueLocation): void {
    if (!s) return
    let propStart = loc.propertyStart ?? loc.start

    let propEnd = loc.end
    // Walk forward past trailing comma and whitespace
    let j = loc.end
    while (j < code.length && (code[j] === ' ' || code[j] === '\t')) j++
    TRAILING_COMMA_REGEX.lastIndex = j
    if (TRAILING_COMMA_REGEX.test(code)) {
      j = TRAILING_COMMA_REGEX.lastIndex
      // Also skip whitespace after comma
      while (j < code.length && (code[j] === ' ' || code[j] === '\t')) j++
      // Skip one newline
      if (j < code.length && code[j] === '\n') j++
      else if (j < code.length && code[j] === '\r') {
        j++
        if (j < code.length && code[j] === '\n') j++
      }
    }
    propEnd = j

    // Also remove leading whitespace/newline
    let k = propStart - 1
    while (k >= 0 && (code[k] === ' ' || code[k] === '\t')) k--
    if (k >= 0 && (code[k] === '\n' || code[k] === ',')) {
      propStart = k + 1
    }

    s.remove(propStart, propEnd)
  }

  function isAtLineEnd(position: number): boolean {
    let i = position
    while (code[i] === ' ' || code[i] === '\t') i++
    return code[i] === '\n' || code[i] === '\r'
  }

  function removeJSXAttribute(loc: ValueLocation): void {
    if (!s) return
    const attrStart = loc.propertyStart ?? loc.start
    const attrEnd = loc.end

    // Remove leading whitespace/newline before attribute name.
    // We intentionally do NOT consume trailing whitespace so that when attributes
    // are on the same line the space before the next attribute is preserved.
    // e.g. `<FM description="x" defaultMessage="y" />` → `<FM defaultMessage="y" />`
    let k = attrStart - 1
    while (k >= 0 && (code[k] === ' ' || code[k] === '\t')) k--
    // Also include the preceding newline for multi-line JSX so the whole line is
    // removed. Keep it when more code follows, as a comment may end at it.
    if (isAtLineEnd(attrEnd)) {
      if (k >= 0 && code[k] === '\n') k--
      if (k >= 0 && code[k] === '\r') k--
    }
    const removeStart = k + 1

    s.remove(removeStart, attrEnd)
  }

  function getCalleeName(node: any): string | undefined {
    if (node.type === 'Identifier') return node.name
    if (
      node.type === 'MemberExpression' ||
      node.type === 'OptionalMemberExpression'
    ) {
      if (node.property?.type === 'Identifier') return node.property.name
    }
    return undefined
  }

  function handleCallExpression(node: CallExpression): void {
    const calleeName = getCalleeName(node.callee)

    // Handle compiled JSX: _jsx(FormattedMessage, { id, description, defaultMessage })
    if (calleeName && jsxRuntimeFunctions.has(calleeName)) {
      const firstArg = node.arguments?.[0]
      const componentName =
        firstArg?.type === 'Identifier' ? firstArg.name : undefined
      if (componentName && componentNames.has(componentName)) {
        const propsArg = unwrapObjectExpression(node.arguments?.[1])
        if (propsArg) {
          const result = extractDescriptor(propsArg)
          if (result) {
            processDescriptor(result.descriptor, result.locations, false)
          }
        }
      }
    }

    if (calleeName && functionNames.has(calleeName)) {
      if (calleeName === 'defineMessages') {
        // Process each value in the object
        const arg = unwrapObjectExpression(node.arguments?.[0])
        if (arg) {
          for (const prop of arg.properties) {
            if (prop.type === 'Property') {
              const value = unwrapObjectExpression(prop.value)
              if (!value) continue
              const result = extractDescriptor(value)
              if (result) {
                processDescriptor(result.descriptor, result.locations, false)
              }
            }
          }
        }
      } else {
        const arg = unwrapObjectExpression(node.arguments?.[0])
        if (arg) {
          const result = extractDescriptor(arg)
          if (result) {
            processDescriptor(result.descriptor, result.locations, false)
          }
        }
      }
    }
  }

  function handleJSXOpeningElement(node: JSXOpeningElement): void {
    const name =
      node.name?.type === 'JSXIdentifier' ? node.name.name : undefined
    if (name && componentNames.has(name)) {
      const result = extractJSXDescriptor(node)
      if (result) {
        processDescriptor(result.descriptor, result.locations, true)
      }
    }
  }

  const visitor = new Visitor({
    CallExpression: handleCallExpression,
    JSXOpeningElement: handleJSXOpeningElement,
  })

  visitor.visit(program)

  if (!s) return undefined

  return {
    code: s.toString(),
    map: sourceMap ? s.generateMap({hires: 'boundary'}) : undefined,
  }
}
