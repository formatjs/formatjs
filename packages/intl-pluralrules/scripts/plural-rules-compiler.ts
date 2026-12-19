/**
 * CLDR Plural Rules Compiler
 *
 * Implementation: Compiles CLDR plural rules into optimized JavaScript functions.
 * Replaces the make-plural-compiler dependency.
 *
 * CLDR Spec: Unicode CLDR plural rules specification
 * https://unicode.org/reports/tr35/tr35-numbers.html#Language_Plural_Rules
 *
 * Operand symbols (CLDR spec):
 * - n, i, v, w, f, t: Standard operands
 * - c, e: Compact exponent operands (extension for compact notation)
 *
 * Implementation details:
 * - Uses TypeScript AST to generate optimized JavaScript code
 * - Only generates code for operands actually used in rules
 * - Supports exponent parameter (defaults to 0) for c/e operands
 */

import {
  NodeFlags,
  SyntaxKind,
  TokenFlags,
  type BinaryOperatorSyntaxKind,
  type Expression,
  type Statement,
} from 'typescript/ast'
import * as f from 'typescript/ast/factory'
import {API} from 'typescript/sync'

function binary(
  left: Expression,
  op: BinaryOperatorSyntaxKind,
  right: Expression
): Expression {
  return f.createBinaryExpression(
    undefined,
    left,
    undefined,
    f.createToken(op),
    right
  )
}

function num(value: number): Expression {
  return f.createNumericLiteral(String(value), TokenFlags.None)
}

/**
 * CLDR data structure from cldr-core package
 */
export interface PluralRuleData {
  'plurals-type-cardinal': Record<string, Record<string, string>>
  'plurals-type-ordinal': Record<string, Record<string, string>>
}

/**
 * CLDR Spec: Plural categories
 */
export type PluralCategory = 'zero' | 'one' | 'two' | 'few' | 'many' | 'other'

/**
 * Implementation: Parses a CLDR operand (n, i, v, etc.) with optional modulo into a TypeScript expression
 */
function parseOperand(operandStr: string, modulo?: string): Expression {
  const name = operandStr.trim()
  const operand = f.createIdentifier(name)

  if (modulo) {
    // Extract the divisor from "% 100" format
    const divisor = parseInt(modulo.replace('%', '').trim(), 10)
    if ('nift'.includes(name)) {
      const fraction = name === 'f' || name === 't'
      const args: Expression[] = [
        f.createIdentifier(fraction ? 'fractionStart' : 'integerStart'),
        name === 't'
          ? binary(
              f.createIdentifier('fractionStart'),
              SyntaxKind.PlusToken,
              f.createIdentifier('w')
            )
          : fraction
            ? f.createPropertyAccessExpression(
                f.createIdentifier('numStr'),
                undefined,
                f.createIdentifier('length'),
                NodeFlags.None
              )
            : f.createIdentifier('integerEnd'),
        num(divisor),
      ]
      return f.createCallExpression(
        f.createIdentifier('modDigits'),
        undefined,
        undefined,
        args,
        NodeFlags.None
      )
    }
    return f.createParenthesizedExpression(
      binary(operand, SyntaxKind.PercentToken, num(divisor))
    )
  }

  return operand
}

/**
 * Parses a CLDR value part (single value or range) into a TypeScript expression
 * @param operand - The operand expression (e.g., 'n' or '(n % 100)')
 * @param valuePart - The value part (e.g., '1', '3..10')
 * @param isEquals - true for '=', false for '!='
 */
function parseValuePart(
  operand: Expression,
  valuePart: string,
  isEquals: boolean
): Expression {
  valuePart = valuePart.trim()

  if (valuePart.includes('..')) {
    // Range: "3..10" → (n >= 3 && n <= 10)
    const [start, end] = valuePart.split('..').map(s => parseInt(s.trim(), 10))
    const rangeExpr = binary(
      binary(operand, SyntaxKind.GreaterThanEqualsToken, num(start)),
      SyntaxKind.AmpersandAmpersandToken,
      binary(operand, SyntaxKind.LessThanEqualsToken, num(end))
    )

    if (isEquals) {
      return f.createParenthesizedExpression(rangeExpr)
    } else {
      // Negate: !(n >= 3 && n <= 10) → (n < 3 || n > 10)
      return f.createParenthesizedExpression(
        binary(
          binary(operand, SyntaxKind.LessThanToken, num(start)),
          SyntaxKind.BarBarToken,
          binary(operand, SyntaxKind.GreaterThanToken, num(end))
        )
      )
    }
  } else {
    // Single value: "1" → n === 1
    const value = parseInt(valuePart, 10)
    return binary(
      operand,
      isEquals
        ? SyntaxKind.EqualsEqualsEqualsToken
        : SyntaxKind.ExclamationEqualsEqualsToken,
      num(value)
    )
  }
}

/**
 * Parses a CLDR comparison into a TypeScript expression
 * Examples:
 * - "n = 1" → n === 1
 * - "n % 10 = 3..4,9" → ((n % 10) >= 3 && (n % 10) <= 4) || (n % 10) === 9
 * - "n % 100 != 12..14" → ((n % 100) < 12 || (n % 100) > 14)
 */
function parseComparison(comparisonStr: string): Expression {
  // Pattern: "operand [% divisor] [!]= value[,value]..."
  const pattern = /([nivwftce])\s*(%\s*\d+)?\s*(!=|=)\s*([\d.,]+)/
  const match = comparisonStr.match(pattern)

  if (!match) {
    throw new Error(`Invalid comparison: ${comparisonStr}`)
  }

  const [, operandStr, modulo, op, values] = match
  const isEquals = op === '='
  const operand = parseOperand(operandStr, modulo)

  // Split values by comma
  const valueParts = values.split(',').map(v => v.trim())

  let comparison: Expression
  if (valueParts.length === 1) {
    // Single value or range
    comparison = parseValuePart(operand, valueParts[0], isEquals)
  } else {
    // Multiple values/ranges
    const expressions = valueParts.map(part =>
      parseValuePart(operand, part, isEquals)
    )

    // Combine with OR for '=', AND for '!='
    comparison = expressions.reduce((acc, expr) =>
      f.createParenthesizedExpression(
        binary(
          acc,
          isEquals
            ? SyntaxKind.BarBarToken
            : SyntaxKind.AmpersandAmpersandToken,
          expr
        )
      )
    )
  }
  if (operandStr === 'n') {
    // CLDR '=' tests membership in integer values/ranges. Fractional n cannot
    // satisfy it; '!=' is its complement. Visible zero fractions remain integers.
    // https://unicode.org/reports/tr35/tr35-numbers.html#Plural_rules_syntax
    const fractional = binary(
      f.createIdentifier('w'),
      SyntaxKind.ExclamationEqualsEqualsToken,
      num(0)
    )
    comparison = f.createParenthesizedExpression(
      binary(
        isEquals
          ? f.createPrefixUnaryExpression(
              SyntaxKind.ExclamationToken,
              fractional
            )
          : fractional,
        isEquals ? SyntaxKind.AmpersandAmpersandToken : SyntaxKind.BarBarToken,
        comparison
      )
    )
  }
  return comparison
}

/**
 * Parses a CLDR condition string into a TypeScript expression
 */
function parseCondition(condition: string): Expression {
  // Remove sample integers/decimals (everything after @)
  condition = condition.split('@')[0].trim()

  if (!condition) {
    // Empty condition → true
    return f.createKeywordExpression(SyntaxKind.TrueKeyword)
  }

  // Split by 'or' first (lower precedence)
  const orParts = condition.split(/\bor\b/).map(s => s.trim())

  if (orParts.length > 1) {
    const expressions = orParts.map(part => {
      // Within each OR part, split by 'and' (higher precedence)
      const andParts = part.split(/\band\b/).map(s => s.trim())

      if (andParts.length > 1) {
        const andExpressions = andParts.map(parseComparison)
        return andExpressions.reduce((acc, expr) =>
          binary(acc, SyntaxKind.AmpersandAmpersandToken, expr)
        )
      } else {
        return parseComparison(andParts[0])
      }
    })

    return expressions.reduce((acc, expr) =>
      binary(acc, SyntaxKind.BarBarToken, expr)
    )
  } else {
    // No OR, check for AND
    const andParts = condition.split(/\band\b/).map(s => s.trim())

    if (andParts.length > 1) {
      const expressions = andParts.map(parseComparison)
      return expressions.reduce((acc, expr) =>
        binary(acc, SyntaxKind.AmpersandAmpersandToken, expr)
      )
    } else {
      // Single comparison
      return parseComparison(condition)
    }
  }
}

/**
 * Extracts plural category from rule key
 * "pluralRule-count-one" → "one"
 */
function extractCategory(ruleKey: string): PluralCategory {
  const match = ruleKey.match(/pluralRule-count-(.+)/)
  return (match?.[1] as PluralCategory) || 'other'
}

/**
 * Compiles CLDR plural rules into a JavaScript function using TypeScript AST
 */
export class PluralRulesCompiler {
  private cardinalRules: Map<PluralCategory, string> = new Map()
  private ordinalRules: Map<PluralCategory, string> = new Map()

  constructor(
    private locale: string,
    cardinalData?: Record<string, string>,
    ordinalData?: Record<string, string>
  ) {
    if (cardinalData) {
      for (const [ruleKey, condition] of Object.entries(cardinalData)) {
        const category = extractCategory(ruleKey)
        this.cardinalRules.set(category, condition)
      }
    }

    if (ordinalData) {
      for (const [ruleKey, condition] of Object.entries(ordinalData)) {
        const category = extractCategory(ruleKey)
        this.ordinalRules.set(category, condition)
      }
    }
  }

  /**
   * Get available plural categories
   */
  get categories(): {cardinal: PluralCategory[]; ordinal: PluralCategory[]} {
    const cardinalCats = Array.from(this.cardinalRules.keys())
    const ordinalCats = Array.from(this.ordinalRules.keys())

    // Always include 'other' as it's the default
    if (!cardinalCats.includes('other')) {
      cardinalCats.push('other')
    }
    if (!ordinalCats.includes('other')) {
      ordinalCats.push('other')
    }

    return {
      cardinal: cardinalCats.sort(),
      ordinal: ordinalCats.sort(),
    }
  }

  /**
   * Detects which operands are used in the plural rules
   */
  usesCompactExponent(): boolean {
    const operands = this.detectUsedOperands()
    return operands.has('c') || operands.has('e')
  }

  private detectUsedOperands(): Set<string> {
    const used = new Set<string>()

    // Check all conditions in both cardinal and ordinal rules
    const allConditions = [
      ...Array.from(this.cardinalRules.values()),
      ...Array.from(this.ordinalRules.values()),
    ]

    for (const condition of allConditions) {
      // Match operand identifiers (n, i, v, w, f, t, c, e)
      const pattern = /\b([nivwftce])\b/g
      let match: RegExpExecArray | null
      while ((match = pattern.exec(condition)) !== null) {
        used.add(match[1])
      }
    }

    return used
  }

  /**
   * Implementation: Gets operands with their dependencies in the correct order
   * Ensures dependencies are calculated before their dependents
   */
  private getOperandsInOrder(used: Set<string>): Array<[string, string]> {
    // CLDR Spec: Operand definitions
    // https://unicode.org/reports/tr35/tr35-numbers.html#Operands
    // Format: [symbol, JavaScript expression, dependencies]
    const allOperands: Array<[string, string, string[]]> = [
      // Relations on n test integers only. The w guard rejects fractions.
      ['n', 'readDigits(integerStart, integerEnd)', ['w']],
      // CLDR spec: i = integer digits of n
      ['i', used.has('n') ? 'n' : 'readDigits(integerStart, integerEnd)', []],
      // CLDR spec: v = number of visible fraction digits in n, with trailing zeros
      ['v', 'numStr.length - fractionStart', []],
      // CLDR spec: w = number of visible fraction digits in n, without trailing zeros
      [
        'w',
        '(() => { let end = numStr.length; while (end > fractionStart && numStr[end - 1] === "0") end--; return end - fractionStart; })()',
        [],
      ],
      // CLDR spec: f = visible fractional digits in n, with trailing zeros
      ['f', 'readDigits(fractionStart, numStr.length)', []],
      // CLDR spec: t = visible fractional digits in n, without trailing zeros
      ['t', 'readDigits(fractionStart, fractionStart + w)', ['w']],
      // CLDR spec: c = compact decimal exponent (extension for compact notation)
      ['c', 'exponent', []],
      // CLDR spec: e = compact decimal exponent (synonym for c)
      ['e', 'exponent', []],
    ]

    const needed = new Set(used)

    // Add dependencies
    for (const [name, , deps] of allOperands) {
      if (used.has(name)) {
        for (const dep of deps) {
          needed.add(dep)
        }
      }
    }

    // Filter and return operands that are needed
    return allOperands
      .filter(([name]) => needed.has(name))
      .map(([name, expr]) => [name, expr])
  }

  /**
   * Implementation: Compiles CLDR plural rules into a JavaScript function string
   *
   * Uses TypeScript AST to generate optimized code that:
   * 1. Parses the number string (if operands are needed)
   * 2. Calculates only the operands used in the rules
   * 3. Evaluates conditions and returns the appropriate plural category
   *
   * Generated function signature: function(num, isOrdinal, exponent = 0)
   *
   * @returns JavaScript function code as a string
   */
  compile(): string {
    const statements: Statement[] = []

    // Implementation: Only generate code for operands actually used in the rules
    // This reduces generated code size and improves performance
    const usedOperands = this.detectUsedOperands()
    const operands = this.getOperandsInOrder(usedOperands)
    const preciseModulo = [
      ...this.cardinalRules.values(),
      ...this.ordinalRules.values(),
    ].some(condition => /\b[nift]\s*%/.test(condition.split('@')[0]))
    if (preciseModulo)
      statements.push(
        f.createExpressionStatement(f.createIdentifier('__MOD_DIGITS__'))
      )

    if (operands.length > 0) {
      statements.push(
        f.createExpressionStatement(f.createIdentifier('__DECIMAL_SETUP__'))
      )
    }

    for (const [name] of operands) {
      statements.push(
        f.createVariableStatement(
          undefined,
          f.createVariableDeclarationList(
            [
              f.createVariableDeclaration(
                f.createIdentifier(name),
                undefined,
                undefined,
                // Parse the expression string into an AST node
                f.createIdentifier(`__EXPR_${name}__`)
              ),
            ],
            NodeFlags.Const
          )
        )
      )
    }

    // Build if-else chain for ordinal and cardinal rules
    const cardinalBlock = this.buildRulesBlock(this.cardinalRules)
    const ordinalBlock = this.buildRulesBlock(this.ordinalRules)

    // Only generate if/else when at least one branch has rules
    if (ordinalBlock.length > 0 || cardinalBlock.length > 0) {
      statements.push(
        f.createIfStatement(
          f.createIdentifier('isOrdinal'),
          f.createBlock(ordinalBlock, true),
          f.createBlock(cardinalBlock, true)
        )
      )
    }

    // return 'other';
    statements.push(
      f.createReturnStatement(f.createStringLiteral('other', TokenFlags.None))
    )

    // Create function declaration
    const func = f.createFunctionDeclaration(
      undefined,
      undefined,
      f.createIdentifier('pluralRule'),
      undefined,
      [
        f.createParameterDeclaration(
          undefined,
          undefined,
          f.createIdentifier('num'),
          undefined,
          undefined,
          undefined
        ),
        f.createParameterDeclaration(
          undefined,
          undefined,
          f.createIdentifier('isOrdinal'),
          undefined,
          undefined,
          undefined
        ),
        f.createParameterDeclaration(
          undefined,
          undefined,
          f.createIdentifier('exponent'),
          undefined,
          undefined,
          num(0)
        ),
      ],
      undefined,
      f.createBlock(statements, true)
    )

    // Print to JavaScript source code
    const api = new API()
    let code: string
    try {
      code = api.printer.printNode(func)
    } finally {
      api.close()
    }
    // ECMA-402 §17.5.1 receives a private decimal string. Indexed reads
    // implement LDML operands without invoking user code or updating RegExp statics.
    // https://tc39.es/ecma402/#sec-pluralruleselect
    // https://unicode.org/reports/tr35/tr35-numbers.html#Operands
    if (operands.length > 0) {
      code = code.replace(
        '__DECIMAL_SETUP__;',
        `const numStr = '' + num;
      const integerStart = numStr[0] === '-' || numStr[0] === '+' ? 1 : 0;
      let integerEnd = integerStart;
      while (integerEnd < numStr.length && numStr[integerEnd] !== '.') integerEnd++;
      const fractionStart = integerEnd < numStr.length ? integerEnd + 1 : integerEnd;
      function readDigits(start, end) {
        let value = 0;
        for (let index = start; index < end; index++) {
          value = value * 10 + +numStr[index];
        }
        return value;
      }`
      )
    }
    if (preciseModulo) {
      // Reduce decimal digits before Number conversion. CLDR divisors stay
      // small, so each intermediate remains exact even for BigInt-sized inputs.
      code = code.replace(
        '__MOD_DIGITS__;',
        `function modDigits(start, end, divisor) {
        let value = 0;
        for (let index = start; index < end; index++) {
          value = (value * 10 + +numStr[index]) % divisor;
        }
        return value;
      }`
      )
    }

    // Replace placeholder expressions with actual expressions (only for used operands)
    const exprReplacements: Record<string, string> = {}
    for (const [name, expr] of operands) {
      exprReplacements[`__EXPR_${name}__`] = expr
    }

    for (const [placeholder, expr] of Object.entries(exprReplacements)) {
      code = code.replace(placeholder, expr)
    }

    // Convert function declaration to function expression for serialization
    // Change "function pluralRule(...) { ... }" to "function(...) { ... }"
    code = code.replace(/^function\s+pluralRule/, 'function')

    return code
  }

  /**
   * Builds statements for the given rules
   */
  private buildRulesBlock(rules: Map<PluralCategory, string>): Statement[] {
    const statements: Statement[] = []

    // CLDR rules can overlap. Evaluate in semantic order, not alphabetically.
    // https://github.com/unicode-org/cldr/blob/acd6d88ae493633240e19a87a721076a8a75c310/docs/ldml/tr35-numbers.md#L1300-L1306
    const categories: PluralCategory[] = ['zero', 'one', 'two', 'few', 'many']

    for (const category of categories) {
      const condition = rules.get(category)
      if (condition) {
        try {
          const conditionExpr = parseCondition(condition)
          statements.push(
            f.createIfStatement(
              conditionExpr,
              f.createReturnStatement(
                f.createStringLiteral(category, TokenFlags.None)
              )
            )
          )
        } catch (error) {
          console.warn(
            `Failed to parse condition for ${this.locale}/${category}: ${condition}`,
            error
          )
        }
      }
    }

    return statements
  }
}

/**
 * Loads CLDR plural rules data and creates a compiler
 */
export function loadPluralRules(
  cardinalsData: PluralRuleData['plurals-type-cardinal'],
  ordinalsData: PluralRuleData['plurals-type-ordinal']
): Map<
  string,
  {
    fn: string
    categories: {cardinal: PluralCategory[]; ordinal: PluralCategory[]}
  }
> {
  const compiled = new Map<
    string,
    {
      fn: string
      categories: {cardinal: PluralCategory[]; ordinal: PluralCategory[]}
    }
  >()

  // Get all unique locales
  const locales = new Set([
    ...Object.keys(cardinalsData),
    ...Object.keys(ordinalsData),
  ])

  for (const locale of locales) {
    const cardinalRules = cardinalsData[locale]
    const ordinalRules = ordinalsData[locale]

    const compiler = new PluralRulesCompiler(
      locale,
      cardinalRules,
      ordinalRules
    )

    compiled.set(locale, {
      fn: compiler.compile(),
      categories: compiler.categories,
    })
  }

  return compiled
}
