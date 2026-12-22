use crate::diagnostic::LintDiagnostic;
use crate::rules::LintContext;
use crate::type_context::LocaleFormatReceiver;
use oxc_ast::ast::{
    Argument, ArrayExpressionElement, CallExpression, ChainElement, Expression, NewExpression,
    TSType, UnaryOperator,
};
use oxc_span::{GetSpan, Span};

const RULE: &str = "no-hardcoded-locale";

const INTL_LOCALE_CONSTRUCTORS: &[&str] = &[
    "DateTimeFormat",
    "NumberFormat",
    "RelativeTimeFormat",
    "ListFormat",
    "PluralRules",
    "Collator",
    "DisplayNames",
    "Segmenter",
    "DurationFormat",
];

const STRING_LOCALE_METHODS: &[(&str, usize)] = &[
    ("localeCompare", 1),
    ("toLocaleLowerCase", 0),
    ("toLocaleUpperCase", 0),
];

const FORMAT_LOCALE_METHODS: &[&str] =
    &["toLocaleString", "toLocaleDateString", "toLocaleTimeString"];

fn is_intl_namespace(expr: &Expression<'_>) -> bool {
    match expr.without_parentheses() {
        Expression::Identifier(id) => id.name == "Intl",
        Expression::StaticMemberExpression(m) => {
            m.property.name == "Intl"
                && matches!(
                    m.object.without_parentheses(),
                    Expression::Identifier(id)
                        if matches!(id.name.as_str(), "globalThis" | "window" | "self")
                )
        }
        _ => false,
    }
}

fn extract_intl_member_name<'a>(callee: &'a Expression<'a>) -> Option<&'a str> {
    match callee.without_parentheses() {
        Expression::StaticMemberExpression(m) if is_intl_namespace(&m.object) => {
            Some(m.property.name.as_str())
        }
        Expression::ComputedMemberExpression(m) if is_intl_namespace(&m.object) => {
            if let Expression::StringLiteral(s) = m.expression.without_parentheses() {
                s.value.as_str()
            } else {
                None
            }
        }
        Expression::ChainExpression(chain) => match &chain.expression {
            ChainElement::StaticMemberExpression(m) if is_intl_namespace(&m.object) => {
                Some(m.property.name.as_str())
            }
            ChainElement::ComputedMemberExpression(m) if is_intl_namespace(&m.object) => {
                if let Expression::StringLiteral(s) = m.expression.without_parentheses() {
                    s.value.as_str()
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => None,
    }
}

fn extract_member_call<'a>(call: &'a CallExpression<'a>) -> Option<(&'a Expression<'a>, &'a str)> {
    match call.callee.without_parentheses() {
        Expression::StaticMemberExpression(m) => {
            Some((m.object.without_parentheses(), m.property.name.as_str()))
        }
        Expression::ComputedMemberExpression(m) => {
            if let Expression::StringLiteral(s) = m.expression.without_parentheses() {
                Some((m.object.without_parentheses(), s.value.as_str()?))
            } else {
                None
            }
        }
        Expression::ChainExpression(chain) => match &chain.expression {
            ChainElement::StaticMemberExpression(m) => {
                Some((m.object.without_parentheses(), m.property.name.as_str()))
            }
            ChainElement::ComputedMemberExpression(m) => {
                if let Expression::StringLiteral(s) = m.expression.without_parentheses() {
                    Some((m.object.without_parentheses(), s.value.as_str()?))
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => None,
    }
}

/// Classify receivers whose built-in type is evident from syntax alone.
fn literal_format_receiver(expr: &Expression<'_>) -> Option<LocaleFormatReceiver> {
    match expr.without_parentheses() {
        Expression::NumericLiteral(_) => Some(LocaleFormatReceiver {
            number: true,
            ..Default::default()
        }),
        Expression::BigIntLiteral(_) => Some(LocaleFormatReceiver {
            bigint: true,
            ..Default::default()
        }),
        Expression::UnaryExpression(u) if u.operator == UnaryOperator::UnaryNegation => {
            literal_format_receiver(&u.argument).filter(|receiver| !receiver.date)
        }
        Expression::NewExpression(new_expr) => match new_expr.callee.without_parentheses() {
            Expression::Identifier(id) if id.name == "Date" => Some(LocaleFormatReceiver {
                date: true,
                ..Default::default()
            }),
            _ => None,
        },
        _ => None,
    }
}

/// Describe the built-in method called on `receiver`, or `None` when the method only exists on
/// a prototype the receiver does not have (e.g. `toLocaleDateString` on a number).
fn format_method_api_name(receiver: LocaleFormatReceiver, method_name: &str) -> Option<String> {
    let prototype = match receiver {
        LocaleFormatReceiver {
            date: true,
            number: false,
            bigint: false,
        } => "Date",
        _ if method_name != "toLocaleString" => return None,
        LocaleFormatReceiver {
            date: false,
            number: true,
            bigint: false,
        } => "Number",
        LocaleFormatReceiver {
            date: false,
            number: false,
            bigint: true,
        } => "BigInt",
        _ => return Some(format!("{method_name}()")),
    };
    Some(format!("{prototype}.prototype.{method_name}()"))
}

fn is_undefined_expr(expr: &Expression<'_>) -> bool {
    match expr.without_parentheses() {
        Expression::Identifier(id) => id.name == "undefined",
        Expression::UnaryExpression(u) => u.operator == UnaryOperator::Void,
        _ => false,
    }
}

fn is_const_type_assertion(ts_type: &TSType<'_>) -> bool {
    matches!(
        ts_type,
        TSType::TSTypeReference(r)
            if matches!(
                &r.type_name,
                oxc_ast::ast::TSTypeName::IdentifierReference(id) if id.name == "const"
            )
    )
}

fn is_hardcoded_locale_expr(ctx: &mut LintContext<'_>, expr: &Expression<'_>) -> bool {
    let expr = expr.without_parentheses();

    if is_undefined_expr(expr) {
        return false;
    }

    match expr {
        Expression::StringLiteral(_) => return true,
        Expression::TemplateLiteral(tpl) if tpl.expressions.is_empty() => return true,
        Expression::ArrayExpression(arr) => {
            if arr.elements.is_empty() {
                return false;
            }
            return arr.elements.iter().all(|el| match el {
                ArrayExpressionElement::Elision(_) => false,
                ArrayExpressionElement::SpreadElement(spread) => {
                    is_hardcoded_locale_expr(ctx, &spread.argument)
                }
                _ => el
                    .as_expression()
                    .is_some_and(|e| is_hardcoded_locale_expr(ctx, e)),
            });
        }
        Expression::TSAsExpression(as_expr) => {
            if let Some(tc) = ctx.type_ctx.as_mut() {
                return tc.is_hardcoded_locale_type(as_expr.span);
            }
            if is_const_type_assertion(&as_expr.type_annotation) {
                return is_hardcoded_locale_expr(ctx, &as_expr.expression);
            }
            return false;
        }
        Expression::TSSatisfiesExpression(sat) => {
            if let Some(tc) = ctx.type_ctx.as_mut() {
                return tc.is_hardcoded_locale_type(sat.span);
            }
            return is_hardcoded_locale_expr(ctx, &sat.expression);
        }
        Expression::TSNonNullExpression(nn) => {
            if let Some(tc) = ctx.type_ctx.as_mut() {
                return tc.is_hardcoded_locale_type(nn.span);
            }
            return is_hardcoded_locale_expr(ctx, &nn.expression);
        }
        _ => {}
    }

    if let Some(tc) = ctx.type_ctx.as_mut()
        && tc.is_hardcoded_locale_type(expr.span())
    {
        return true;
    }

    false
}

fn check_locale_argument(
    ctx: &mut LintContext<'_>,
    arg: Option<&Argument<'_>>,
    api_name: &str,
    report_span: Span,
) {
    let Some(arg) = arg else {
        return;
    };
    let Some(expr) = arg.as_expression() else {
        return;
    };
    if !is_hardcoded_locale_expr(ctx, expr) {
        return;
    }

    let severity = ctx.config.rules.no_hardcoded_locale.severity;
    let message = format!(
        "Avoid hardcoding a locale in {api_name}; pass the active locale from FormatJS (e.g. intl.locale or useIntl().locale) instead."
    );
    ctx.report(LintDiagnostic::new(RULE, severity, message, report_span));
}

/// Check `no-hardcoded-locale` on a `NewExpression` (`new Intl.<Constructor>(locale, ...)`).
pub fn check_no_hardcoded_locale_new(ctx: &mut LintContext<'_>, new_expr: &NewExpression<'_>) {
    if !ctx.config.rules.no_hardcoded_locale.severity.is_enabled() {
        return;
    }

    let Some(member_name) = extract_intl_member_name(&new_expr.callee) else {
        return;
    };
    if !INTL_LOCALE_CONSTRUCTORS.contains(&member_name) {
        return;
    }

    let api_name = format!("Intl.{member_name}()");
    check_locale_argument(ctx, new_expr.arguments.first(), &api_name, new_expr.span);
}

/// Check `no-hardcoded-locale` on a `CallExpression`:
/// - `Intl.<Constructor>(locale, ...)` and `Intl.getCanonicalLocales(locale)`
/// - `String.prototype.localeCompare(compareString, locales, ...)`,
///   `String.prototype.toLocaleLowerCase(locales)`, and
///   `String.prototype.toLocaleUpperCase(locales)` (when `tsrs` confirms the receiver is `string`).
/// - `toLocaleString(locales)`, `toLocaleDateString(locales)`, and `toLocaleTimeString(locales)`
///   on `Date`, `number`, or `bigint` receivers (literal receivers, or confirmed by `tsrs`).
pub fn check_no_hardcoded_locale_call(ctx: &mut LintContext<'_>, call: &CallExpression<'_>) {
    if !ctx.config.rules.no_hardcoded_locale.severity.is_enabled() {
        return;
    }

    if let Some(member_name) = extract_intl_member_name(&call.callee)
        && (INTL_LOCALE_CONSTRUCTORS.contains(&member_name) || member_name == "getCanonicalLocales")
    {
        let api_name = format!("Intl.{member_name}()");
        check_locale_argument(ctx, call.arguments.first(), &api_name, call.span);
        return;
    }

    let Some((receiver, method_name)) = extract_member_call(call) else {
        return;
    };

    if FORMAT_LOCALE_METHODS.contains(&method_name) {
        let kind = match ctx.type_ctx.as_mut() {
            Some(tc) => tc.locale_format_receiver(receiver.span()),
            None => literal_format_receiver(receiver),
        };
        if let Some(api_name) = kind.and_then(|kind| format_method_api_name(kind, method_name)) {
            check_locale_argument(ctx, call.arguments.first(), &api_name, call.span);
        }
        return;
    }

    let Some(&(_, locale_arg_idx)) = STRING_LOCALE_METHODS
        .iter()
        .find(|&&(name, _)| name == method_name)
    else {
        return;
    };

    let is_string = ctx
        .type_ctx
        .as_mut()
        .is_some_and(|tc| tc.is_string_receiver(receiver.span()));
    if !is_string {
        return;
    }

    let api_name = format!("String.prototype.{method_name}()");
    check_locale_argument(
        ctx,
        call.arguments.get(locale_arg_idx),
        &api_name,
        call.span,
    );
}

#[cfg(test)]
mod tests {
    use crate::config::{LintConfig, RuleEntry};
    use crate::visitor::lint_source;
    use oxc_span::SourceType;

    #[test]
    fn no_type_checker_flags_inline_intl_literals_and_skips_string_methods() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_hardcoded_locale = RuleEntry::error();

        let source = r#"
// Should flag syntactically (9):
new Intl.DateTimeFormat('en-US');
Intl.NumberFormat(['en-US', 'en']);
new Intl.Collator(`fr-FR` as const);
Intl.getCanonicalLocales('de-DE');
(123).toLocaleString('en-US');
(-1.5).toLocaleString(['en-US']);
10n.toLocaleString('de-DE');
new Date().toLocaleDateString('ja-JP');
new Date(0)?.toLocaleTimeString('fr-FR');

// Should NOT flag without type checker:
new Intl.DateTimeFormat(undefined);
new Intl.DateTimeFormat();
new Intl.DateTimeFormat(intl.locale);
new Intl.DateTimeFormat([intl.locale, 'en-US']);
new Intl.DateTimeFormat([]);
'hello'.toLocaleUpperCase('tr-TR');
'a'.localeCompare('b', 'en-US');
(123).toLocaleString();
(123).toLocaleString(intl.locale);
(123).toLocaleDateString('en-US');
new Date().toLocaleDateString(undefined);
new Money().toLocaleString('en-US');
value.toLocaleString('en-US');
"#;
        let diags = lint_source(source, SourceType::ts(), &cfg);
        assert_eq!(diags.len(), 9, "diagnostics: {diags:#?}");
        assert!(diags.iter().all(|d| d.rule == "no-hardcoded-locale"));
        assert!(diags.iter().all(|d| d.message.contains("intl.locale")));
    }
}
