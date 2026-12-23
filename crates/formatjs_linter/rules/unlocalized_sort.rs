use crate::diagnostic::LintDiagnostic;
use crate::rules::LintContext;
use crate::rules::usage::{is_canonical_order, is_identifier_list};
use oxc::ast_visit::{Visit, walk};
use oxc_ast::AstKind;
use oxc_ast::ast::{
    ArrowFunctionExpression, BinaryExpression, BindingPattern, CallExpression, ChainElement, Class,
    Expression, Function, UnaryOperator,
};
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::BinaryOperator;

const RULE: &str = "no-unlocalized-sort";

const SORT_METHODS: &[&str] = &["sort", "toSorted"];

fn extract_member_call<'a>(call: &'a CallExpression<'a>) -> Option<(Span, &'a str)> {
    match call.callee.without_parentheses() {
        Expression::StaticMemberExpression(m) => Some((
            m.object.without_parentheses().span(),
            m.property.name.as_str(),
        )),
        Expression::ComputedMemberExpression(m) => {
            if let Expression::StringLiteral(s) = m.expression.without_parentheses() {
                Some((m.object.without_parentheses().span(), s.value.as_str()?))
            } else {
                None
            }
        }
        Expression::ChainExpression(chain) => match &chain.expression {
            ChainElement::StaticMemberExpression(m) => Some((
                m.object.without_parentheses().span(),
                m.property.name.as_str(),
            )),
            ChainElement::ComputedMemberExpression(m) => {
                if let Expression::StringLiteral(s) = m.expression.without_parentheses() {
                    Some((m.object.without_parentheses().span(), s.value.as_str()?))
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => None,
    }
}

fn receiver_expression<'r, 'a>(call: &'r CallExpression<'a>) -> Option<&'r Expression<'a>> {
    match call.callee.without_parentheses() {
        Expression::StaticMemberExpression(member) => Some(&member.object),
        Expression::ComputedMemberExpression(member) => Some(&member.object),
        _ => None,
    }
}

fn unwrap_ts_and_parens<'a>(mut expr: &'a Expression<'a>) -> &'a Expression<'a> {
    loop {
        expr = expr.without_parentheses();
        match expr {
            Expression::TSAsExpression(e) => expr = &e.expression,
            Expression::TSSatisfiesExpression(e) => expr = &e.expression,
            Expression::TSNonNullExpression(e) => expr = &e.expression,
            Expression::TSTypeAssertion(e) => expr = &e.expression,
            _ => return expr,
        }
    }
}

fn is_undefined_expr(expr: &Expression<'_>) -> bool {
    match unwrap_ts_and_parens(expr) {
        Expression::Identifier(id) => id.name == "undefined",
        Expression::UnaryExpression(u) => u.operator == UnaryOperator::Void,
        _ => false,
    }
}

/// Returns `Some(name)` if `expr` is directly the identifier `param_a`/`param_b` or a simple
/// string-normalizing call on it (such as `a.toLowerCase()`, `a.toUpperCase()`, `a.trim()`,
/// `a.normalize()`, or `String(a)`). Does NOT match property accesses like `a.length` or
/// indexed lookups like `priority[a]`.
fn matched_param_name<'a>(
    expr: &Expression<'_>,
    param_a: &'a str,
    param_b: &'a str,
) -> Option<&'a str> {
    match unwrap_ts_and_parens(expr) {
        Expression::Identifier(id) => {
            if id.name == param_a {
                Some(param_a)
            } else if id.name == param_b {
                Some(param_b)
            } else {
                None
            }
        }
        Expression::CallExpression(call) => match unwrap_ts_and_parens(&call.callee) {
            Expression::StaticMemberExpression(m)
                if matches!(
                    m.property.name.as_str(),
                    "toLowerCase"
                        | "toUpperCase"
                        | "toLocaleLowerCase"
                        | "toLocaleUpperCase"
                        | "trim"
                        | "trimStart"
                        | "trimEnd"
                        | "normalize"
                ) =>
            {
                matched_param_name(&m.object, param_a, param_b)
            }
            Expression::Identifier(id) if id.name == "String" && call.arguments.len() == 1 => call
                .arguments[0]
                .as_expression()
                .and_then(|arg| matched_param_name(arg, param_a, param_b)),
            _ => None,
        },
        _ => None,
    }
}

struct NaiveComparatorFinder<'a> {
    param_a: &'a str,
    param_b: &'a str,
    found: bool,
}

impl<'a> Visit<'a> for NaiveComparatorFinder<'_> {
    fn visit_binary_expression(&mut self, expr: &BinaryExpression<'a>) {
        if self.found {
            return;
        }
        if matches!(
            expr.operator,
            BinaryOperator::LessThan
                | BinaryOperator::GreaterThan
                | BinaryOperator::LessEqualThan
                | BinaryOperator::GreaterEqualThan
        ) && let (Some(lhs), Some(rhs)) = (
            matched_param_name(&expr.left, self.param_a, self.param_b),
            matched_param_name(&expr.right, self.param_a, self.param_b),
        ) && lhs != rhs
        {
            self.found = true;
            return;
        }
        walk::walk_binary_expression(self, expr);
    }

    // Do not descend into nested functions or classes where parameter names may be shadowed.
    fn visit_function(&mut self, _func: &Function<'a>, _flags: oxc_syntax::scope::ScopeFlags) {}
    fn visit_arrow_function_expression(&mut self, _expr: &ArrowFunctionExpression<'a>) {}
    fn visit_class(&mut self, _class: &Class<'a>) {}
}

fn is_naive_relational_comparator(expr: &Expression<'_>) -> bool {
    match unwrap_ts_and_parens(expr) {
        Expression::ArrowFunctionExpression(arrow) => {
            if arrow.params.items.len() < 2 {
                return false;
            }
            let (BindingPattern::BindingIdentifier(a), BindingPattern::BindingIdentifier(b)) = (
                &arrow.params.items[0].pattern,
                &arrow.params.items[1].pattern,
            ) else {
                return false;
            };
            let mut finder = NaiveComparatorFinder {
                param_a: a.name.as_str(),
                param_b: b.name.as_str(),
                found: false,
            };
            finder.visit_arrow_function_body(&arrow.body);
            finder.found
        }
        Expression::FunctionExpression(func) => {
            if func.params.items.len() < 2 {
                return false;
            }
            let (BindingPattern::BindingIdentifier(a), BindingPattern::BindingIdentifier(b)) =
                (&func.params.items[0].pattern, &func.params.items[1].pattern)
            else {
                return false;
            };
            let Some(body) = &func.body else {
                return false;
            };
            let mut finder = NaiveComparatorFinder {
                param_a: a.name.as_str(),
                param_b: b.name.as_str(),
                found: false,
            };
            finder.visit_function_body(body);
            finder.found
        }
        _ => false,
    }
}

/// Check `no-unlocalized-sort` on a `CallExpression`.
///
/// Requires a `FileTypeContext` (`tsrs`) to confirm the receiver is an array/readonly-array/tuple
/// of `string` so `number[]`, object arrays, `any[]`/`unknown[]`, and custom classes are never
/// flagged. When `type_ctx` is `None`, this rule is a graceful no-op.
///
/// Code-unit order is the right choice when it only has to be stable, so sorts of object keys and
/// file names, and sorts that are serialized, joined into a key, or compared, are skipped.
pub fn check_no_unlocalized_sort(
    ctx: &mut LintContext<'_>,
    call: &CallExpression<'_>,
    ancestors: &[AstKind<'_>],
) {
    let severity = ctx.config.rules.no_unlocalized_sort.severity;
    if !severity.is_enabled() {
        return;
    }

    let Some((receiver_span, method_name)) = extract_member_call(call) else {
        return;
    };
    if !SORT_METHODS.contains(&method_name) {
        return;
    }

    let is_naive = match call.arguments.first() {
        None => true,
        Some(arg) => match arg.as_expression() {
            Some(expr) => is_undefined_expr(expr) || is_naive_relational_comparator(expr),
            None => false,
        },
    };
    if !is_naive {
        return;
    }

    if is_canonical_order(ancestors, call.span)
        || receiver_expression(call).is_some_and(is_identifier_list)
    {
        return;
    }

    let Some(tc) = ctx.type_ctx.as_mut() else {
        return;
    };
    if !tc.is_string_array_receiver(receiver_span) {
        return;
    }

    let message = format!(
        "Avoid unlocalized {method_name}() on string arrays, which sorts by UTF-16 code units; pass new Intl.Collator(intl.locale).compare or (a, b) => a.localeCompare(b, intl.locale) instead."
    );
    ctx.report(LintDiagnostic::new(RULE, severity, message, call.span));
}

#[cfg(test)]
mod tests {
    use crate::config::{LintConfig, RuleEntry};
    use crate::visitor::lint_source;
    use oxc_span::SourceType;

    #[test]
    fn no_type_checker_is_graceful_noop() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_unlocalized_sort = RuleEntry::error();

        let source = r#"
const names: string[] = ['b', 'a'];
names.sort();
names.toSorted();
names.sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
"#;
        let diags = lint_source(source, SourceType::ts(), &cfg);
        assert!(
            diags.is_empty(),
            "expected no diagnostics without tsrs type context, got: {diags:#?}"
        );
    }
}
