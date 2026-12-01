import {
  type MessageFormatElement,
  parse,
  TYPE,
} from '@formatjs/icu-messageformat-parser'
import type {Rule} from 'eslint'
import type {Node} from 'estree-jsx'
import {CORE_MESSAGES} from '#packages/eslint-plugin-formatjs/messages.js'
import {
  extractMessages,
  getSettings,
} from '#packages/eslint-plugin-formatjs/util.js'

// CLDR `one` is not "exactly 1": Russian and Ukrainian use it for 21, 31,
// 101…, and French for 0 and 1.5. A `one` branch that never shows the number
// reads as "a single thing" for all of those. `#` only means this count
// directly in the branch (or inside tags); in a nested plural it is that
// plural's count, and the parser keeps it literal inside a nested select.
function showsCount(
  ast: readonly MessageFormatElement[],
  argument: string
): boolean {
  return ast.some(element => {
    switch (element.type) {
      case TYPE.pound:
        return true
      case TYPE.argument:
      case TYPE.number:
        return element.value === argument
      case TYPE.select:
      case TYPE.plural:
        return Object.values(element.options).some(option =>
          hasArgument(option.value, argument)
        )
      case TYPE.tag:
        return showsCount(element.children, argument)
      default:
        return false
    }
  })
}

function hasArgument(
  ast: readonly MessageFormatElement[],
  argument: string
): boolean {
  return ast.some(element => {
    switch (element.type) {
      case TYPE.argument:
      case TYPE.number:
        return element.value === argument
      case TYPE.select:
      case TYPE.plural:
        return Object.values(element.options).some(option =>
          hasArgument(option.value, argument)
        )
      case TYPE.tag:
        return hasArgument(element.children, argument)
      default:
        return false
    }
  })
}

function findCountlessOne(
  ast: readonly MessageFormatElement[],
  found: Set<string>
): void {
  for (const element of ast) {
    switch (element.type) {
      case TYPE.plural: {
        const one = element.options.one
        if (one && !showsCount(one.value, element.value)) {
          found.add(element.value)
        }
        for (const option of Object.values(element.options)) {
          findCountlessOne(option.value, found)
        }
        break
      }
      case TYPE.select:
        for (const option of Object.values(element.options)) {
          findCountlessOne(option.value, found)
        }
        break
      case TYPE.tag:
        findCountlessOne(element.children, found)
        break
      default:
        break
    }
  }
}

function checkNode(context: Rule.RuleContext, node: Node) {
  const settings = getSettings(context)
  for (const [{message, messageNode}] of extractMessages(node, settings)) {
    if (!message.defaultMessage || !messageNode) {
      continue
    }
    let ast: MessageFormatElement[]
    try {
      ast = parse(message.defaultMessage, {ignoreTag: settings.ignoreTag})
    } catch (e) {
      context.report({
        node: messageNode,
        messageId: 'parseError',
        data: {error: (e as Error).message},
      })
      continue
    }
    const found = new Set<string>()
    findCountlessOne(ast, found)
    for (const argument of found) {
      context.report({
        node: messageNode,
        messageId: 'pluralOneWithoutCount',
        data: {argument},
      })
    }
  }
}

export const name = 'no-plural-one-without-count'

export const rule: Rule.RuleModule = {
  meta: {
    type: 'problem',
    docs: {
      description:
        'Require the `one` plural branch to show the count, since `one` covers numbers other than 1 in many locales',
      url: 'https://formatjs.github.io/docs/tooling/linter#no-plural-one-without-count',
    },
    messages: {
      ...CORE_MESSAGES,
      pluralOneWithoutCount:
        'The `one` branch of `{{argument}}` never shows the count, but `one` also matches 21, 31… in Russian and 0 in French. Show the number with `#`, and move wording meant only for exactly one into `=1 {…}`.',
    },
    schema: [],
  },
  create(context) {
    const callExpressionVisitor = (node: Node) => checkNode(context, node)

    const parserServices = context.sourceCode.parserServices
    if (parserServices?.defineTemplateBodyVisitor) {
      return parserServices.defineTemplateBodyVisitor(
        {CallExpression: callExpressionVisitor},
        {CallExpression: callExpressionVisitor}
      )
    }
    return {
      JSXOpeningElement: (node: Node) => checkNode(context, node),
      CallExpression: callExpressionVisitor,
    }
  },
}
