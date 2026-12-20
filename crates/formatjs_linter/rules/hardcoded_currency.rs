use crate::diagnostic::LintDiagnostic;
use crate::rules::LintContext;
use crate::rules::currency_data::{CURRENCY_SYMBOLS, DOLLAR_PREFIXES, ISO_CURRENCY_CODES};
use oxc_ast::ast::{BinaryExpression, Expression, JSXChild, JSXExpression, TemplateLiteral};
use oxc_span::GetSpan;
use oxc_syntax::operator::BinaryOperator;

const RULE: &str = "no-hardcoded-currency";

const MESSAGE_JS: &str = "Avoid hardcoded currency formatting; use intl.formatNumber(value, { style: 'currency', currency }) or <FormattedNumber value={...} style=\"currency\" currency=\"...\" /> instead.";

const MESSAGE_JSX: &str = "Avoid hardcoded currency formatting; use <FormattedNumber value={...} style=\"currency\" currency=\"...\" /> or intl.formatNumber(value, { style: 'currency', currency }) instead.";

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

fn is_ident_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn is_iso_currency_code(code: &str) -> bool {
    code.len() == 3
        && code.bytes().all(|b| b.is_ascii_uppercase())
        && ISO_CURRENCY_CODES.binary_search(&code).is_ok()
}

fn is_currency_symbol(ch: char) -> bool {
    CURRENCY_SYMBOLS.binary_search(&ch).is_ok()
}

fn has_currency_prefix(text: &str) -> bool {
    let trimmed = text.trim_end();
    let Some(last) = trimmed.chars().next_back() else {
        return false;
    };

    if is_currency_symbol(last) {
        return true;
    }

    if last == '$' {
        let before = &trimmed[..trimmed.len() - 1];
        let Some(prev) = before.chars().next_back() else {
            return true;
        };
        if !is_ident_char(prev) {
            return true;
        }
        return DOLLAR_PREFIXES.iter().any(|&prefix| {
            before
                .strip_suffix(prefix)
                .is_some_and(|rest| rest.chars().next_back().is_none_or(|ch| !is_ident_char(ch)))
        });
    }

    if trimmed.len() >= 3 && trimmed.is_char_boundary(trimmed.len() - 3) {
        let split = trimmed.len() - 3;
        let code = &trimmed[split..];
        let before = &trimmed[..split];
        if is_iso_currency_code(code)
            && before
                .chars()
                .next_back()
                .is_none_or(|ch| !is_ident_char(ch))
        {
            return true;
        }
    }

    false
}

fn has_currency_suffix(text: &str) -> bool {
    let trimmed = text.trim_start();
    let Some(first) = trimmed.chars().next() else {
        return false;
    };

    if is_currency_symbol(first) {
        return true;
    }

    if first == '$' {
        let after = &trimmed[1..];
        return after.chars().next().is_none_or(|ch| !is_ident_char(ch));
    }

    if trimmed.len() >= 3 && trimmed.is_char_boundary(3) {
        let code = &trimmed[..3];
        let after = &trimmed[3..];
        if is_iso_currency_code(code) && after.chars().next().is_none_or(|ch| !is_ident_char(ch)) {
            return true;
        }
    }

    false
}

fn static_string_value<'a>(expr: &'a Expression<'a>) -> Option<&'a str> {
    match expr.without_parentheses() {
        Expression::StringLiteral(s) => s.value.as_str(),
        Expression::TemplateLiteral(tpl) if tpl.expressions.is_empty() => {
            let quasi = tpl.quasis.first()?;
            if let Some(cooked) = &quasi.value.cooked {
                cooked.as_str()
            } else {
                Some(quasi.value.raw.as_str())
            }
        }
        _ => None,
    }
}

fn rightmost_static_string<'a>(expr: &'a Expression<'a>) -> Option<&'a str> {
    let expr = expr.without_parentheses();
    if let Some(s) = static_string_value(expr) {
        return Some(s);
    }
    if let Expression::BinaryExpression(bin) = expr
        && bin.operator == BinaryOperator::Addition
    {
        return rightmost_static_string(&bin.right);
    }
    None
}

fn leftmost_static_string<'a>(expr: &'a Expression<'a>) -> Option<&'a str> {
    let expr = expr.without_parentheses();
    if let Some(s) = static_string_value(expr) {
        return Some(s);
    }
    if let Expression::BinaryExpression(bin) = expr
        && bin.operator == BinaryOperator::Addition
    {
        return leftmost_static_string(&bin.left);
    }
    None
}

/// Check `no-hardcoded-currency` on a `TemplateLiteral` (e.g. `` `$${price}` ``, `` `${amount}€` ``,
/// `` `USD ${price}` ``, `` `${price} USD` ``).
///
/// Requires a `FileTypeContext` (`tsrs`) to confirm the interpolated expression has numeric type
/// (`number`, `bigint`, or numeric union). Graceful no-op when `type_ctx` is `None`.
pub fn check_no_hardcoded_currency_template(ctx: &mut LintContext<'_>, tpl: &TemplateLiteral<'_>) {
    let severity = ctx.config.rules.no_hardcoded_currency.severity;
    if !severity.is_enabled() || tpl.expressions.is_empty() || ctx.type_ctx.is_none() {
        return;
    }

    for (idx, expr) in tpl.expressions.iter().enumerate() {
        let left_text = tpl.quasis.get(idx).and_then(|q| {
            q.value
                .cooked
                .as_ref()
                .map(|c| c.as_str())
                .unwrap_or_else(|| Some(q.value.raw.as_str()))
        });
        let right_text = tpl.quasis.get(idx + 1).and_then(|q| {
            q.value
                .cooked
                .as_ref()
                .map(|c| c.as_str())
                .unwrap_or_else(|| Some(q.value.raw.as_str()))
        });

        let adjacent_currency = left_text.is_some_and(has_currency_prefix)
            || right_text.is_some_and(has_currency_suffix);
        if !adjacent_currency {
            continue;
        }

        let expr_span = unwrap_ts_and_parens(expr).span();
        if ctx
            .type_ctx
            .as_mut()
            .is_some_and(|tc| tc.is_numeric_type(expr_span))
        {
            ctx.report(LintDiagnostic::new(RULE, severity, MESSAGE_JS, tpl.span));
            return;
        }
    }
}

/// Check `no-hardcoded-currency` on a `BinaryExpression` with `+` (e.g. `'$' + price`,
/// `price + '€'`, `'USD ' + amount`, `amount + ' USD'`).
///
/// Requires a `FileTypeContext` (`tsrs`) to confirm the concatenated operand has numeric type.
/// Graceful no-op when `type_ctx` is `None`.
pub fn check_no_hardcoded_currency_binary(ctx: &mut LintContext<'_>, bin: &BinaryExpression<'_>) {
    let severity = ctx.config.rules.no_hardcoded_currency.severity;
    if !severity.is_enabled() || bin.operator != BinaryOperator::Addition || ctx.type_ctx.is_none()
    {
        return;
    }

    if let Some(left_str) = rightmost_static_string(&bin.left)
        && has_currency_prefix(left_str)
    {
        let right_span = unwrap_ts_and_parens(&bin.right).span();
        if ctx
            .type_ctx
            .as_mut()
            .is_some_and(|tc| tc.is_numeric_type(right_span))
        {
            ctx.report(LintDiagnostic::new(RULE, severity, MESSAGE_JS, bin.span));
            return;
        }
    }

    if let Some(right_str) = leftmost_static_string(&bin.right)
        && has_currency_suffix(right_str)
    {
        let left_span = unwrap_ts_and_parens(&bin.left).span();
        if ctx
            .type_ctx
            .as_mut()
            .is_some_and(|tc| tc.is_numeric_type(left_span))
        {
            ctx.report(LintDiagnostic::new(RULE, severity, MESSAGE_JS, bin.span));
        }
    }
}

fn is_empty_jsx_child(child: &JSXChild<'_>) -> bool {
    matches!(
        child,
        JSXChild::ExpressionContainer(ec) if matches!(ec.expression, JSXExpression::EmptyExpression(_))
    )
}

/// Check `no-hardcoded-currency` on JSX element/fragment children
/// (e.g. `<span>${price}</span>`, `<span>{price}€</span>`, `<span>{price} USD</span>`).
///
/// Requires a `FileTypeContext` (`tsrs`) to confirm the JSX expression has numeric type.
/// Graceful no-op when `type_ctx` is `None`.
pub fn check_no_hardcoded_currency_jsx_children(
    ctx: &mut LintContext<'_>,
    children: &[JSXChild<'_>],
) {
    let severity = ctx.config.rules.no_hardcoded_currency.severity;
    if !severity.is_enabled() || children.is_empty() || ctx.type_ctx.is_none() {
        return;
    }

    for (idx, child) in children.iter().enumerate() {
        let JSXChild::ExpressionContainer(ec) = child else {
            continue;
        };
        let Some(expr) = ec.expression.as_expression() else {
            continue;
        };

        let prev_has_currency = children[..idx]
            .iter()
            .rev()
            .find(|c| !is_empty_jsx_child(c))
            .is_some_and(
                |c| matches!(c, JSXChild::Text(t) if has_currency_prefix(t.value.as_str())),
            );

        let next_has_currency = children[idx + 1..]
            .iter()
            .find(|c| !is_empty_jsx_child(c))
            .is_some_and(
                |c| matches!(c, JSXChild::Text(t) if has_currency_suffix(t.value.as_str())),
            );

        if !prev_has_currency && !next_has_currency {
            continue;
        }

        let expr_span = unwrap_ts_and_parens(expr).span();
        if ctx
            .type_ctx
            .as_mut()
            .is_some_and(|tc| tc.is_numeric_type(expr_span))
        {
            ctx.report(LintDiagnostic::new(RULE, severity, MESSAGE_JSX, ec.span));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{LintConfig, RuleEntry};
    use crate::visitor::lint_source;
    use oxc_span::SourceType;

    #[test]
    fn generated_currency_data_is_sorted_and_well_formed() {
        assert!(!ISO_CURRENCY_CODES.is_empty());
        assert!(ISO_CURRENCY_CODES.windows(2).all(|w| w[0] < w[1]));
        assert!(ISO_CURRENCY_CODES.contains(&"USD"));
        assert!(ISO_CURRENCY_CODES.contains(&"EUR"));
        assert!(ISO_CURRENCY_CODES.contains(&"VND"));
        assert!(ISO_CURRENCY_CODES.contains(&"NGN"));
        assert!(ISO_CURRENCY_CODES.contains(&"PKR"));
        assert!(ISO_CURRENCY_CODES.contains(&"QAR"));
        assert!(!ISO_CURRENCY_CODES.contains(&"ALL"));
        assert!(!ISO_CURRENCY_CODES.contains(&"TOP"));
        assert!(!ISO_CURRENCY_CODES.contains(&"TRY"));
        assert!(!ISO_CURRENCY_CODES.contains(&"BTN"));
        assert!(!ISO_CURRENCY_CODES.contains(&"CVE"));

        assert!(!CURRENCY_SYMBOLS.is_empty());
        assert!(CURRENCY_SYMBOLS.windows(2).all(|w| w[0] < w[1]));
        assert!(CURRENCY_SYMBOLS.contains(&'€'));
        assert!(CURRENCY_SYMBOLS.contains(&'₽'));
        assert!(CURRENCY_SYMBOLS.contains(&'₺'));
        assert!(CURRENCY_SYMBOLS.contains(&'₫'));
        assert!(CURRENCY_SYMBOLS.contains(&'₪'));
        assert!(CURRENCY_SYMBOLS.contains(&'₱'));
        assert!(CURRENCY_SYMBOLS.contains(&'฿'));
        assert!(CURRENCY_SYMBOLS.contains(&'₴'));
        assert!(CURRENCY_SYMBOLS.contains(&'₦'));
        assert!(CURRENCY_SYMBOLS.contains(&'₵'));
        assert!(!CURRENCY_SYMBOLS.contains(&'$'));
        assert!(CURRENCY_SYMBOLS.iter().all(|c| !c.is_ascii_alphabetic()));

        assert!(!DOLLAR_PREFIXES.is_empty());
        assert!(DOLLAR_PREFIXES.windows(2).all(|w| w[0] < w[1]));
        assert!(DOLLAR_PREFIXES.contains(&"US"));
        assert!(DOLLAR_PREFIXES.contains(&"CA"));
        assert!(DOLLAR_PREFIXES.contains(&"EC"));
    }

    #[test]
    fn currency_prefix_and_suffix_matching() {
        assert!(has_currency_prefix("$"));
        assert!(has_currency_prefix("Total: $"));
        assert!(has_currency_prefix("US$"));
        assert!(has_currency_prefix("CA$ "));
        assert!(has_currency_prefix("EC$"));
        assert!(has_currency_prefix("€"));
        assert!(has_currency_prefix("£"));
        assert!(has_currency_prefix("¥"));
        assert!(has_currency_prefix("₹"));
        assert!(has_currency_prefix("₩"));
        assert!(has_currency_prefix("₽"));
        assert!(has_currency_prefix("₺"));
        assert!(has_currency_prefix("₫"));
        assert!(has_currency_prefix("₪"));
        assert!(has_currency_prefix("₱"));
        assert!(has_currency_prefix("฿"));
        assert!(has_currency_prefix("₦"));
        assert!(has_currency_prefix("₵"));
        assert!(has_currency_prefix("USD "));
        assert!(has_currency_prefix("Price: EUR "));
        assert!(has_currency_prefix("VND "));
        assert!(has_currency_prefix("NGN "));

        assert!(!has_currency_prefix("foo$"));
        assert!(!has_currency_prefix("MYUSD "));
        assert!(!has_currency_prefix("usd "));
        assert!(!has_currency_prefix("Total: "));
        assert!(!has_currency_prefix("ALL "));
        assert!(!has_currency_prefix("TOP "));
        assert!(!has_currency_prefix("TRY "));
        assert!(!has_currency_prefix("BTN "));
        assert!(!has_currency_prefix("CVE "));

        assert!(has_currency_suffix("€"));
        assert!(has_currency_suffix(" €"));
        assert!(has_currency_suffix(" ₽"));
        assert!(has_currency_suffix(" ₫"));
        assert!(has_currency_suffix(" USD"));
        assert!(has_currency_suffix(" USD/mo"));
        assert!(has_currency_suffix(" GBP."));
        assert!(has_currency_suffix(" PKR"));
        assert!(has_currency_suffix("$"));
        assert!(has_currency_suffix("¥"));
        assert!(has_currency_suffix("₹"));
        assert!(has_currency_suffix("₩"));

        assert!(!has_currency_suffix("$foo"));
        assert!(!has_currency_suffix(" USDX"));
        assert!(!has_currency_suffix(" usd"));
        assert!(!has_currency_suffix(" items"));
    }

    #[test]
    fn no_type_checker_is_graceful_noop() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_hardcoded_currency = RuleEntry::error();

        let source = r#"
const price: number = 9.99;
const a = `$${price}`;
const b = `${price}€`;
const c = '$' + price;
const d = price + ' USD';
const e = <span>${price}</span>;
const f = <span>{price}€</span>;
"#;
        let diags = lint_source(source, SourceType::tsx(), &cfg);
        assert!(
            diags.is_empty(),
            "expected no diagnostics without tsrs type context, got: {diags:#?}"
        );
    }
}
