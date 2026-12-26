use crate::diagnostic::LintDiagnostic;
use crate::rules::LintContext;
use crate::rules::usage::is_displayed_text;
use crate::type_context::NativeLocaleReceiverKind;
use oxc_ast::AstKind;
use oxc_ast::ast::{ArrayExpressionElement, CallExpression, ChainElement, Expression};
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::UnaryOperator;

const RULE: &str = "no-native-locale-format";

const NATIVE_LOCALE_METHODS: &[&str] = &[
    "toLocaleString",
    "toLocaleDateString",
    "toLocaleTimeString",
    "toFixed",
];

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

/// `true` if `expr` is a locale chosen at runtime (`intl.locale`), as opposed to the runtime
/// default (`undefined`) or a literal, which `no-hardcoded-locale` covers.
fn is_dynamic_locale(expr: &Expression<'_>) -> bool {
    match expr.get_inner_expression() {
        Expression::StringLiteral(_) | Expression::NullLiteral(_) => false,
        Expression::Identifier(id) => id.name != "undefined",
        Expression::UnaryExpression(unary) => unary.operator != UnaryOperator::Void,
        Expression::TemplateLiteral(template) => !template.expressions.is_empty(),
        Expression::ArrayExpression(array) => array.elements.iter().any(|element| {
            matches!(element, ArrayExpressionElement::SpreadElement(_))
                || element.as_expression().is_some_and(is_dynamic_locale)
        }),
        _ => true,
    }
}

/// Check `no-native-locale-format` on a `CallExpression`.
///
/// Requires a `FileTypeContext` (`tsrs`) so custom classes or unrelated objects with
/// similarly named methods never trigger false positives. When `type_ctx` is `None`,
/// this rule is a graceful no-op.
///
/// Skips `toLocale*String(locale)` calls with a runtime locale, which are already localized, and
/// `toFixed()` calls whose result is not visibly displayed (see [`is_displayed_text`]).
pub fn check_no_native_locale_format(
    ctx: &mut LintContext<'_>,
    call: &CallExpression<'_>,
    ancestors: &[AstKind<'_>],
) {
    let severity = ctx.config.rules.no_native_locale_format.severity;
    if !severity.is_enabled() {
        return;
    }

    let Some((receiver_span, method_name)) = extract_member_call(call) else {
        return;
    };
    if !NATIVE_LOCALE_METHODS.contains(&method_name) {
        return;
    }

    let is_allowed = if method_name == "toFixed" {
        !is_displayed_text(ancestors, call.span, &ctx.config.settings)
    } else {
        call.arguments
            .first()
            .and_then(|arg| arg.as_expression())
            .is_some_and(is_dynamic_locale)
    };
    if is_allowed {
        return;
    }

    let Some(tc) = ctx.type_ctx.as_mut() else {
        return;
    };
    let Some(kind) = tc.classify_native_locale_receiver(receiver_span) else {
        return;
    };

    let message = match (kind, method_name) {
        (NativeLocaleReceiverKind::Date, "toLocaleString") => {
            "Avoid calling Date.prototype.toLocaleString(); use FormatJS (intl.formatDate, intl.formatTime, <FormattedDate>, or <FormattedTime>) for consistent locale-aware formatting."
        }
        (NativeLocaleReceiverKind::Date, "toLocaleDateString") => {
            "Avoid calling Date.prototype.toLocaleDateString(); use FormatJS (intl.formatDate or <FormattedDate>) for consistent locale-aware formatting."
        }
        (NativeLocaleReceiverKind::Date, "toLocaleTimeString") => {
            "Avoid calling Date.prototype.toLocaleTimeString(); use FormatJS (intl.formatTime or <FormattedTime>) for consistent locale-aware formatting."
        }
        (NativeLocaleReceiverKind::Number, "toLocaleString") => {
            "Avoid calling Number.prototype.toLocaleString(); use FormatJS (intl.formatNumber or <FormattedNumber>) for consistent locale-aware formatting."
        }
        (NativeLocaleReceiverKind::Number, "toFixed") => {
            "Avoid calling Number.prototype.toFixed(); use FormatJS (intl.formatNumber or <FormattedNumber>) for locale-aware number formatting."
        }
        (NativeLocaleReceiverKind::DateOrNumber, "toLocaleString") => {
            "Avoid calling toLocaleString() on Date or number values; use FormatJS (intl.formatDate, intl.formatNumber, <FormattedDate>, or <FormattedNumber>) for consistent locale-aware formatting."
        }
        _ => return,
    };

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
        cfg.rules.no_native_locale_format = RuleEntry::error();

        let source = r#"
const d = new Date();
d.toLocaleString();
d.toLocaleDateString();
d.toLocaleTimeString();
const n = 42;
n.toLocaleString();
n.toFixed(2);
"#;
        let diags = lint_source(source, SourceType::ts(), &cfg);
        assert!(
            diags.is_empty(),
            "expected no diagnostics without tsrs type context, got: {diags:#?}"
        );
    }
}
