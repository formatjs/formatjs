import {
  type MessageFormatElement,
  isPluralElement,
  isSelectElement,
  isTagElement,
  parse,
} from '@formatjs/icu-messageformat-parser'
import type {Node} from 'estree-jsx'
import type {Rule} from 'eslint'
import {
  extractMessages,
  getSettings,
} from '#packages/eslint-plugin-formatjs/util.js'
import {CORE_MESSAGES} from '#packages/eslint-plugin-formatjs/messages.js'

export const name = 'no-invalid-icu'

interface RequiresOtherClauseOptions {
  select: boolean
  plural: boolean
  selectordinal: boolean
}

interface RuleOptions {
  requiresOtherClause?: boolean | Partial<RequiresOtherClauseOptions>
}

function resolveRequiresOtherClause(
  option: RuleOptions['requiresOtherClause']
): RequiresOtherClauseOptions {
  if (typeof option === 'boolean') {
    return {
      select: option,
      plural: option,
      selectordinal: option,
    }
  }
  return {
    select: option?.select ?? true,
    plural: option?.plural ?? true,
    selectordinal: option?.selectordinal ?? true,
  }
}

function hasMissingOtherClause(
  ast: MessageFormatElement[],
  requiresOther: RequiresOtherClauseOptions
): boolean {
  for (const el of ast) {
    if (isSelectElement(el)) {
      if (
        requiresOther.select &&
        !Object.prototype.hasOwnProperty.call(el.options, 'other')
      ) {
        return true
      }
      for (const option of Object.values(el.options)) {
        if (hasMissingOtherClause(option.value, requiresOther)) {
          return true
        }
      }
    } else if (isPluralElement(el)) {
      const requires =
        el.pluralType === 'ordinal'
          ? requiresOther.selectordinal
          : requiresOther.plural
      if (
        requires &&
        !Object.prototype.hasOwnProperty.call(el.options, 'other')
      ) {
        return true
      }
      for (const option of Object.values(el.options)) {
        if (hasMissingOtherClause(option.value, requiresOther)) {
          return true
        }
      }
    } else if (isTagElement(el)) {
      if (hasMissingOtherClause(el.children, requiresOther)) {
        return true
      }
    }
  }
  return false
}

function checkNode(context: Rule.RuleContext, node: Node) {
  const settings = getSettings(context)
  let msgs
  try {
    msgs = extractMessages(node, settings)
  } catch (e) {
    // GH #5069: Handle errors from extractMessages (e.g., tagged templates with substitutions)
    context.report({
      node,
      messageId: 'parseError',
      data: {
        error: (e as Error).message,
      },
    })
    return
  }

  if (!msgs.length) {
    return
  }

  const ruleOptions = context.options[0] as RuleOptions | undefined
  const requiresOther = resolveRequiresOtherClause(
    ruleOptions?.requiresOtherClause
  )
  const requiresAllOther =
    requiresOther.select && requiresOther.plural && requiresOther.selectordinal
  const requiresAnyOther =
    requiresOther.select || requiresOther.plural || requiresOther.selectordinal

  for (const [
    {
      message: {defaultMessage},
      messageNode,
    },
  ] of msgs) {
    if (!defaultMessage || !messageNode) {
      continue
    }

    try {
      const ast = parse(defaultMessage, {
        ignoreTag: settings.ignoreTag,
        requiresOtherClause: requiresAllOther,
      })
      if (
        !requiresAllOther &&
        requiresAnyOther &&
        hasMissingOtherClause(ast, requiresOther)
      ) {
        context.report({
          node: messageNode,
          messageId: 'parseError',
          data: {
            error: 'MISSING_OTHER_CLAUSE',
          },
        })
      }
    } catch (e) {
      context.report({
        node: messageNode,
        messageId: 'parseError',
        data: {
          error: (e as Error).message,
        },
      })
    }
  }
}

export const rule: Rule.RuleModule = {
  meta: {
    type: 'problem',
    docs: {
      description: `Make sure ICU messages are formatted correctly with no bad select statements, plurals, etc.`,
    },
    fixable: 'code',
    schema: [
      {
        type: 'object',
        properties: {
          requiresOtherClause: {
            oneOf: [
              {type: 'boolean'},
              {
                type: 'object',
                properties: {
                  select: {type: 'boolean'},
                  plural: {type: 'boolean'},
                  selectordinal: {type: 'boolean'},
                },
                additionalProperties: false,
              },
            ],
          },
        },
        additionalProperties: false,
      },
    ],
    messages: CORE_MESSAGES,
  },
  create(context) {
    const callExpressionVisitor = (node: Node) => checkNode(context, node)

    const parserServices = context.sourceCode.parserServices
    if (parserServices?.defineTemplateBodyVisitor) {
      return parserServices.defineTemplateBodyVisitor(
        {
          CallExpression: callExpressionVisitor,
        },
        {
          CallExpression: callExpressionVisitor,
        }
      )
    }
    return {
      JSXOpeningElement: (node: Node) => checkNode(context, node),
      CallExpression: callExpressionVisitor,
    }
  },
}
