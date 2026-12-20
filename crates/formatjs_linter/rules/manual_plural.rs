use crate::diagnostic::LintDiagnostic;
use crate::rules::LintContext;
use oxc_ast::ast::{ConditionalExpression, Expression};
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::BinaryOperator;

const RULE: &str = "no-manual-plural";

const MESSAGE: &str = "Avoid manual conditional pluralization; use ICU MessageFormat plural syntax (e.g. {count, plural, one {...} other {...}}) instead.";

const EXPR_PLACEHOLDER: char = '\0';

const PLURAL_SUFFIXES: &[&str] = &["s", "es", "ies", "ves", "en", "ren"];

const STEM_SUFFIX_PAIRS: &[(&str, &str)] = &[
    ("y", "ies"),
    ("f", "ves"),
    ("fe", "ves"),
    ("us", "i"),
    ("is", "es"),
    ("um", "a"),
    ("on", "a"),
    ("ex", "ices"),
    ("ix", "ices"),
];

const IRREGULAR_PLURALS: &[(&str, &str)] = &[
    ("person", "people"),
    ("child", "children"),
    ("man", "men"),
    ("woman", "women"),
    ("foot", "feet"),
    ("tooth", "teeth"),
    ("goose", "geese"),
    ("mouse", "mice"),
    ("ox", "oxen"),
    ("die", "dice"),
    ("penny", "pence"),
    ("louse", "lice"),
];

const VERB_AGREEMENT_PAIRS: &[(&str, &str)] = &[
    ("is", "are"),
    ("was", "were"),
    ("has", "have"),
    ("does", "do"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PluralComparisonKind {
    OneOrTwo,
    Zero,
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

fn numeric_literal_value(expr: &Expression<'_>) -> Option<f64> {
    match expr.without_parentheses() {
        Expression::NumericLiteral(n) => Some(n.value),
        _ => None,
    }
}

fn extract_plural_test_target(test: &Expression<'_>) -> Option<(Span, PluralComparisonKind)> {
    let Expression::BinaryExpression(bin) = test.without_parentheses() else {
        return None;
    };

    let left = bin.left.without_parentheses();
    let right = bin.right.without_parentheses();

    if let Some(val) = numeric_literal_value(right)
        && numeric_literal_value(left).is_none()
    {
        let kind = match (bin.operator, val) {
            (
                BinaryOperator::StrictEquality
                | BinaryOperator::Equality
                | BinaryOperator::StrictInequality
                | BinaryOperator::Inequality
                | BinaryOperator::GreaterThan
                | BinaryOperator::LessEqualThan,
                v,
            ) if v == 1.0 => Some(PluralComparisonKind::OneOrTwo),
            (BinaryOperator::LessThan | BinaryOperator::GreaterEqualThan, v) if v == 2.0 => {
                Some(PluralComparisonKind::OneOrTwo)
            }
            (
                BinaryOperator::StrictEquality
                | BinaryOperator::Equality
                | BinaryOperator::StrictInequality
                | BinaryOperator::Inequality
                | BinaryOperator::GreaterThan
                | BinaryOperator::LessEqualThan,
                v,
            ) if v == 0.0 => Some(PluralComparisonKind::Zero),
            _ => None,
        }?;
        return Some((unwrap_ts_and_parens(left).span(), kind));
    }

    if let Some(val) = numeric_literal_value(left)
        && numeric_literal_value(right).is_none()
    {
        let kind = match (bin.operator, val) {
            (
                BinaryOperator::StrictEquality
                | BinaryOperator::Equality
                | BinaryOperator::StrictInequality
                | BinaryOperator::Inequality
                | BinaryOperator::LessThan
                | BinaryOperator::GreaterEqualThan,
                v,
            ) if v == 1.0 => Some(PluralComparisonKind::OneOrTwo),
            (BinaryOperator::GreaterThan | BinaryOperator::LessEqualThan, v) if v == 2.0 => {
                Some(PluralComparisonKind::OneOrTwo)
            }
            (
                BinaryOperator::StrictEquality
                | BinaryOperator::Equality
                | BinaryOperator::StrictInequality
                | BinaryOperator::Inequality
                | BinaryOperator::LessThan
                | BinaryOperator::GreaterEqualThan,
                v,
            ) if v == 0.0 => Some(PluralComparisonKind::Zero),
            _ => None,
        }?;
        return Some((unwrap_ts_and_parens(right).span(), kind));
    }

    None
}

struct StringBranch {
    normalized: String,
    is_static: bool,
}

fn extract_string_branch(expr: &Expression<'_>) -> Option<StringBranch> {
    match expr.without_parentheses() {
        Expression::StringLiteral(s) => Some(StringBranch {
            normalized: s.value.as_str()?.to_string(),
            is_static: true,
        }),
        Expression::TemplateLiteral(tpl) => {
            let mut normalized = String::new();
            for (idx, quasi) in tpl.quasis.iter().enumerate() {
                if let Some(cooked) = &quasi.value.cooked {
                    normalized.push_str(cooked.as_str()?);
                } else {
                    normalized.push_str(quasi.value.raw.as_str());
                }
                if idx < tpl.expressions.len() {
                    normalized.push(EXPR_PLACEHOLDER);
                }
            }
            Some(StringBranch {
                normalized,
                is_static: tpl.expressions.is_empty(),
            })
        }
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Word(String),
    Number(String),
    Expr,
}

fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(&ch) = chars.peek() {
        if ch == EXPR_PLACEHOLDER {
            chars.next();
            tokens.push(Token::Expr);
        } else if ch.is_ascii_alphabetic() {
            let mut word = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_ascii_alphabetic() {
                    word.push(c.to_ascii_lowercase());
                    chars.next();
                } else {
                    break;
                }
            }
            tokens.push(Token::Word(word));
        } else if ch.is_ascii_digit() {
            let mut num = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_ascii_digit() {
                    num.push(c);
                    chars.next();
                } else {
                    break;
                }
            }
            tokens.push(Token::Number(num));
        } else {
            chars.next();
        }
    }
    tokens
}

fn is_count_or_article_token(tok: &Token) -> bool {
    match tok {
        Token::Expr => true,
        Token::Number(n) => matches!(n.as_str(), "0" | "1"),
        Token::Word(w) => matches!(w.as_str(), "a" | "an" | "one" | "no" | "zero"),
    }
}

fn is_zero_word_or_digit(tok: &Token) -> bool {
    match tok {
        Token::Number(n) => n == "0",
        Token::Word(w) => matches!(w.as_str(), "no" | "zero"),
        Token::Expr => false,
    }
}

fn is_directed_singular_plural(singular: &str, plural: &str) -> bool {
    if singular == plural {
        return false;
    }
    // Regular -s / -es pluralization (e.g. item/items, box/boxes, file/files).
    if singular.len() >= 2 {
        if plural.len() == singular.len() + 1
            && plural.starts_with(singular)
            && plural.ends_with('s')
        {
            return true;
        }
        if plural.len() == singular.len() + 2
            && plural.starts_with(singular)
            && plural.ends_with("es")
        {
            return true;
        }
    }
    // -y -> -ies (e.g. category/categories, reply/replies).
    if singular.len() >= 3
        && let Some(stem) = singular.strip_suffix('y')
        && plural.len() == stem.len() + 3
        && plural.starts_with(stem)
        && plural.ends_with("ies")
    {
        return true;
    }
    // -f / -fe -> -ves (e.g. leaf/leaves, knife/knives).
    if singular.len() >= 3
        && let Some(stem) = singular.strip_suffix('f')
        && plural.len() == stem.len() + 3
        && plural.starts_with(stem)
        && plural.ends_with("ves")
    {
        return true;
    }
    if singular.len() >= 4
        && let Some(stem) = singular.strip_suffix("fe")
        && plural.len() == stem.len() + 3
        && plural.starts_with(stem)
        && plural.ends_with("ves")
    {
        return true;
    }
    // -is -> -es (e.g. analysis/analyses, axis/axes).
    if singular.len() >= 4
        && let Some(stem) = singular.strip_suffix("is")
        && plural.len() == stem.len() + 2
        && plural.starts_with(stem)
        && plural.ends_with("es")
    {
        return true;
    }
    // -us -> -i (e.g. cactus/cacti, focus/foci).
    if singular.len() >= 4
        && let Some(stem) = singular.strip_suffix("us")
        && plural.len() == stem.len() + 1
        && plural.starts_with(stem)
        && plural.ends_with('i')
    {
        return true;
    }
    // -um / -on -> -a (e.g. datum/data, criterion/criteria).
    if singular.len() >= 4
        && let Some(stem) = singular
            .strip_suffix("um")
            .or_else(|| singular.strip_suffix("on"))
        && plural.len() == stem.len() + 1
        && plural.starts_with(stem)
        && plural.ends_with('a')
    {
        return true;
    }
    // -ex / -ix -> -ices (e.g. index/indices, matrix/matrices).
    if singular.len() >= 4
        && let Some(stem) = singular
            .strip_suffix("ex")
            .or_else(|| singular.strip_suffix("ix"))
        && plural.len() == stem.len() + 4
        && plural.starts_with(stem)
        && plural.ends_with("ices")
    {
        return true;
    }
    // Curated irregular English plurals (e.g. person/people, child/children).
    IRREGULAR_PLURALS
        .iter()
        .any(|&(s, p)| singular == s && plural == p)
}

fn is_singular_plural_word_pair(a: &str, b: &str) -> bool {
    is_directed_singular_plural(a, b) || is_directed_singular_plural(b, a)
}

fn is_verb_agreement_pair(a: &str, b: &str) -> bool {
    VERB_AGREEMENT_PAIRS
        .iter()
        .any(|&(s, p)| (a == s && b == p) || (a == p && b == s))
}

fn branches_look_like_pluralization(
    consequent: &StringBranch,
    alternate: &StringBranch,
    kind: PluralComparisonKind,
    has_sibling_count: bool,
) -> bool {
    let a_trimmed = consequent.normalized.trim();
    let b_trimmed = alternate.normalized.trim();
    if a_trimmed.eq_ignore_ascii_case(b_trimmed) {
        return false;
    }

    // 1. Suffix pluralization: `''` vs `'s'`/`'es'`/`'ies'`/... or stem-suffix pair `'y'`/`'ies'`.
    if kind == PluralComparisonKind::OneOrTwo && consequent.is_static && alternate.is_static {
        let a_low = a_trimmed.to_ascii_lowercase();
        let b_low = b_trimmed.to_ascii_lowercase();
        if (a_low.is_empty() && PLURAL_SUFFIXES.contains(&b_low.as_str()))
            || (b_low.is_empty() && PLURAL_SUFFIXES.contains(&a_low.as_str()))
        {
            return true;
        }
        if STEM_SUFFIX_PAIRS
            .iter()
            .any(|&(s, p)| (a_low == s && b_low == p) || (a_low == p && b_low == s))
        {
            return true;
        }
    }

    // 2. Word-level singular/plural inflection between the two branches.
    let toks_a = tokenize(&consequent.normalized);
    let toks_b = tokenize(&alternate.normalized);
    if toks_a.is_empty() || toks_b.is_empty() {
        return false;
    }

    // Trim shared prefix and suffix tokens.
    let mut prefix = 0;
    while prefix < toks_a.len() && prefix < toks_b.len() && toks_a[prefix] == toks_b[prefix] {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < toks_a.len() - prefix
        && suffix < toks_b.len() - prefix
        && toks_a[toks_a.len() - 1 - suffix] == toks_b[toks_b.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let rem_a = &toks_a[prefix..toks_a.len() - suffix];
    let rem_b = &toks_b[prefix..toks_b.len() - suffix];

    // 2a. Zero-count phrasing: e.g. `count === 0 ? 'No items' : `${count} items``.
    if suffix > 0
        && toks_a[toks_a.len() - suffix..]
            .iter()
            .any(|t| matches!(t, Token::Word(_)))
        && rem_a.len() == 1
        && rem_b.len() == 1
        && ((is_zero_word_or_digit(&rem_a[0]) && matches!(rem_b[0], Token::Expr))
            || (is_zero_word_or_digit(&rem_b[0]) && matches!(rem_a[0], Token::Expr)))
    {
        return true;
    }

    // Filter out count/article tokens (`1`, `0`, `a`, `an`, `one`, `no`, `zero`, `${...}`)
    // so patterns like `'1 item'` vs `` `${count} items` `` align cleanly on `item` vs `items`.
    let words_a: Vec<&str> = rem_a
        .iter()
        .filter(|t| !is_count_or_article_token(t))
        .filter_map(|t| match t {
            Token::Word(w) => Some(w.as_str()),
            _ => None,
        })
        .collect();
    let words_b: Vec<&str> = rem_b
        .iter()
        .filter(|t| !is_count_or_article_token(t))
        .filter_map(|t| match t {
            Token::Word(w) => Some(w.as_str()),
            _ => None,
        })
        .collect();

    if words_a.is_empty() || words_a.len() != words_b.len() {
        return false;
    }

    let mut has_noun_plural = false;
    let mut has_verb_plural = false;
    for (&wa, &wb) in words_a.iter().zip(words_b.iter()) {
        if wa == wb {
            continue;
        }
        if is_singular_plural_word_pair(wa, wb) {
            has_noun_plural = true;
        } else if is_verb_agreement_pair(wa, wb) {
            has_verb_plural = true;
        } else {
            return false;
        }
    }

    has_noun_plural || (has_verb_plural && has_sibling_count)
}

fn normalized_expr_text(source: &str, span: Span) -> Option<String> {
    let slice = source.get(span.start as usize..span.end as usize)?;
    let normalized: String = slice.chars().filter(|c| !c.is_whitespace()).collect();
    if normalized.is_empty() {
        None
    } else {
        Some(normalized)
    }
}

/// Check `no-manual-plural` on a `ConditionalExpression`.
///
/// Requires a `FileTypeContext` (`tsrs`) to confirm the compared expression has `number` type
/// (excluding `boolean`, `string`, `enum`, `any`, and `unknown`), and guards against unrelated
/// string pairs (such as `status === 1 ? 'active' : 'inactive'`) by requiring suffix/inflection
/// pluralization between the two string/template branches. When `type_ctx` is `None`, this rule
/// is a graceful no-op.
pub fn check_no_manual_plural(
    ctx: &mut LintContext<'_>,
    cond: &ConditionalExpression<'_>,
    enclosing_template_siblings: Option<&[Span]>,
) {
    let severity = ctx.config.rules.no_manual_plural.severity;
    if !severity.is_enabled() {
        return;
    }

    let Some((target_span, kind)) = extract_plural_test_target(&cond.test) else {
        return;
    };

    let (Some(consequent), Some(alternate)) = (
        extract_string_branch(&cond.consequent),
        extract_string_branch(&cond.alternate),
    ) else {
        return;
    };

    let has_sibling_count = enclosing_template_siblings.is_some_and(|siblings| {
        let Some(target_text) = normalized_expr_text(ctx.source, target_span) else {
            return false;
        };
        siblings
            .iter()
            .any(|&sib| normalized_expr_text(ctx.source, sib).is_some_and(|s| s == target_text))
    });

    if !branches_look_like_pluralization(&consequent, &alternate, kind, has_sibling_count) {
        return;
    }

    let Some(tc) = ctx.type_ctx.as_mut() else {
        return;
    };
    if !tc.is_number_type(target_span) {
        return;
    }

    ctx.report(LintDiagnostic::new(RULE, severity, MESSAGE, cond.span));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{LintConfig, RuleEntry};
    use crate::visitor::lint_source;
    use oxc_span::SourceType;

    #[test]
    fn no_type_checker_is_graceful_noop() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_manual_plural = RuleEntry::error();

        let source = r#"
const count: number = 2;
const a = count === 1 ? 'item' : 'items';
const b = count !== 1 ? 'files' : 'file';
const c = count > 1 ? `${count} items` : `${count} item`;
const d = `${count} item${count === 1 ? '' : 's'}`;
const e = `Found ${count} ${count === 1 ? 'result' : 'results'}`;
"#;
        let diags = lint_source(source, SourceType::ts(), &cfg);
        assert!(
            diags.is_empty(),
            "expected no diagnostics without tsrs type context, got: {diags:#?}"
        );
    }

    #[test]
    fn heuristic_precision_guards() {
        let static_branch = |s: &str| StringBranch {
            normalized: s.to_string(),
            is_static: true,
        };
        let tpl_branch = |s: &str| StringBranch {
            normalized: s.to_string(),
            is_static: false,
        };

        // Positive plural patterns
        assert!(branches_look_like_pluralization(
            &static_branch("item"),
            &static_branch("items"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
        assert!(branches_look_like_pluralization(
            &static_branch(""),
            &static_branch("s"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
        assert!(branches_look_like_pluralization(
            &static_branch("y"),
            &static_branch("ies"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
        assert!(branches_look_like_pluralization(
            &static_branch("category"),
            &static_branch("categories"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
        assert!(branches_look_like_pluralization(
            &static_branch("person"),
            &static_branch("people"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
        assert!(branches_look_like_pluralization(
            &tpl_branch("\0 items"),
            &tpl_branch("\0 item"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
        assert!(branches_look_like_pluralization(
            &static_branch("No items"),
            &tpl_branch("\0 items"),
            PluralComparisonKind::Zero,
            false,
        ));
        assert!(branches_look_like_pluralization(
            &static_branch("is"),
            &static_branch("are"),
            PluralComparisonKind::OneOrTwo,
            true,
        ));

        // Negative non-plural patterns
        assert!(!branches_look_like_pluralization(
            &static_branch("active"),
            &static_branch("inactive"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
        assert!(!branches_look_like_pluralization(
            &static_branch("enabled"),
            &static_branch("disabled"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
        assert!(!branches_look_like_pluralization(
            &static_branch("ok"),
            &static_branch("error"),
            PluralComparisonKind::Zero,
            false,
        ));
        assert!(!branches_look_like_pluralization(
            &static_branch("first"),
            &static_branch("other"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
        assert!(!branches_look_like_pluralization(
            &static_branch(""),
            &static_branch("extra"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
        assert!(!branches_look_like_pluralization(
            &static_branch("is"),
            &static_branch("are"),
            PluralComparisonKind::OneOrTwo,
            false,
        ));
    }
}
