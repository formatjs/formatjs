use crate::config::{LiteralMode, NoLiteralStringInJsxOptions, NoLiteralStringInObjectOptions};
use crate::diagnostic::{Fix, LintDiagnostic, Severity};
use crate::id_generator::generate_id;
use crate::rules::LintContext;
use crate::util::{MessageDescriptorNodeInfo, jsx_element_name_to_string};
use oxc_ast::ast::{
    BinaryOperator, Expression, JSXAttribute, JSXAttributeItem, JSXAttributeName,
    JSXAttributeValue, JSXChild, JSXElement, ObjectExpression, ObjectPropertyKind, PropertyKey,
};
use oxc_span::{GetSpan, Span};
use regex::{Regex, RegexBuilder};
use serde_json::Value;

const RULE_ENFORCE_DEFAULT_MESSAGE: &str = "enforce-default-message";
const RULE_ENFORCE_DESCRIPTION: &str = "enforce-description";
const RULE_ENFORCE_ID: &str = "enforce-id";
const RULE_NO_ID: &str = "no-id";
const RULE_NO_LITERAL_STRING_IN_JSX: &str = "no-literal-string-in-jsx";
const RULE_NO_LITERAL_STRING_IN_OBJECT: &str = "no-literal-string-in-object";

const DEFAULT_JSX_PROP_INCLUDE: &[(&str, &str)] = &[
    ("*", "aria-{label,description,details,errormessage}"),
    ("[a-z]*([a-z0-9])", "(placeholder|title)"),
    ("img", "alt"),
];

const DEFAULT_OBJECT_INCLUDE: &[&str] = &["label"];

pub fn check_descriptor_rules(ctx: &mut LintContext<'_>, info: &MessageDescriptorNodeInfo) {
    check_enforce_default_message(ctx, info);
    check_enforce_description(ctx, info);
    check_enforce_id(ctx, info);
    check_no_id(ctx, info);
}

fn check_enforce_default_message(ctx: &mut LintContext<'_>, info: &MessageDescriptorNodeInfo) {
    let entry = &ctx.config.rules.enforce_default_message;
    if !entry.severity.is_enabled() {
        return;
    }

    let has_non_empty_static = info
        .message
        .default_message
        .as_deref()
        .is_some_and(|s| !s.is_empty());

    if !has_non_empty_static {
        match &info.default_message_prop {
            Some(prop) if entry.options == LiteralMode::Literal => {
                ctx.report(LintDiagnostic::new(
                    RULE_ENFORCE_DEFAULT_MESSAGE,
                    entry.severity,
                    "\"defaultMessage\" must be:\n- a string literal or\n- template literal without variable",
                    prop.value_span,
                ));
            }
            None => {
                ctx.report(LintDiagnostic::new(
                    RULE_ENFORCE_DEFAULT_MESSAGE,
                    entry.severity,
                    "`defaultMessage` has to be specified in message descriptor",
                    info.message_node_span,
                ));
            }
            Some(_) => {}
        }
    }
}

fn check_enforce_description(ctx: &mut LintContext<'_>, info: &MessageDescriptorNodeInfo) {
    let entry = &ctx.config.rules.enforce_description;
    if !entry.severity.is_enabled() {
        return;
    }

    let has_non_empty_static = info
        .message
        .description
        .as_deref()
        .is_some_and(|s| !s.is_empty());

    if !has_non_empty_static {
        match &info.description_prop {
            Some(prop) if entry.options == LiteralMode::Literal => {
                ctx.report(LintDiagnostic::new(
                    RULE_ENFORCE_DESCRIPTION,
                    entry.severity,
                    "`description` has to be a string literal (not function call or variable)",
                    prop.value_span,
                ));
            }
            None => {
                ctx.report(LintDiagnostic::new(
                    RULE_ENFORCE_DESCRIPTION,
                    entry.severity,
                    "`description` has to be specified in message descriptor",
                    info.message_node_span,
                ));
            }
            Some(_) => {}
        }
    }
}

fn check_enforce_id(ctx: &mut LintContext<'_>, info: &MessageDescriptorNodeInfo) {
    let entry = &ctx.config.rules.enforce_id;
    if !entry.severity.is_enabled() {
        return;
    }

    let pattern = entry
        .options
        .id_interpolation_pattern
        .as_deref()
        .filter(|p| !p.is_empty());

    let Some(pattern) = pattern else {
        if info.id_prop.is_none() {
            ctx.report(LintDiagnostic::new(
                RULE_ENFORCE_ID,
                entry.severity,
                "id must be specified",
                info.message_node_span,
            ));
        }
        return;
    };

    let Some(default_message) = info
        .message
        .default_message
        .as_deref()
        .filter(|s| !s.is_empty())
    else {
        ctx.report(LintDiagnostic::new(
            RULE_ENFORCE_ID,
            entry.severity,
            "defaultMessage must be a string literal to calculate generated IDs",
            info.message_node_span,
        ));
        return;
    };

    let description = info
        .message
        .description
        .as_deref()
        .filter(|s| !s.is_empty());
    if description.is_none() && info.description_prop.is_some() {
        ctx.report(LintDiagnostic::new(
            RULE_ENFORCE_ID,
            entry.severity,
            "description must be a string literal to calculate generated IDs",
            info.message_node_span,
        ));
        return;
    }

    let whitelist_regexes: Option<Vec<(String, Regex)>> =
        entry.options.id_whitelist.as_ref().map(|patterns| {
            patterns
                .iter()
                .filter_map(|p| {
                    RegexBuilder::new(p)
                        .case_insensitive(true)
                        .build()
                        .ok()
                        .map(|re| (p.clone(), re))
                })
                .collect()
        });

    if let (Some(regexes), Some(actual_id)) = (&whitelist_regexes, info.message.id.as_deref())
        && !actual_id.is_empty()
        && regexes.iter().any(|(_, re)| re.is_match(actual_id))
    {
        return;
    }

    let desc_value = description.map(|d| Value::String(d.to_string()));
    let Ok(correct_id) = generate_id(pattern, Some(default_message), &desc_value, None) else {
        return;
    };

    if info.message.id.as_deref() == Some(correct_id.as_str()) {
        return;
    }

    let actual_display = info.message.id.as_deref().unwrap_or("undefined");
    let message = if let Some(regexes) = &whitelist_regexes {
        let allowlist = regexes
            .iter()
            .map(|(raw, _)| format!("\"/{raw}/i\""))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "\"id\" does not match with hash pattern {pattern} or allowlisted patterns {allowlist}.\nExpected: {correct_id}\nActual: {actual_display}"
        )
    } else {
        format!(
            "\"id\" does not match with hash pattern {pattern}.\nExpected: {correct_id}\nActual: {actual_display}"
        )
    };

    let target_span = info
        .id_prop
        .as_ref()
        .map(|p| p.prop_span)
        .unwrap_or(info.message_node_span);

    let mut diag = LintDiagnostic::new(RULE_ENFORCE_ID, entry.severity, message, target_span);

    if let Some(id_prop) = &info.id_prop {
        let replacement = if id_prop.is_jsx_attr {
            format!("id=\"{}\"", escape_double_quoted(&correct_id))
        } else {
            format!("id: '{}'", escape_single_quoted(&correct_id))
        };
        diag = diag.with_fix(Fix::replace(id_prop.prop_span, replacement));
    } else if let Some(msg_prop) = &info.default_message_prop {
        let insert_pos = msg_prop.prop_span.end;
        let insertion = if msg_prop.is_jsx_attr {
            format!(" id=\"{}\"", escape_double_quoted(&correct_id))
        } else {
            format!(", id: '{}'", escape_single_quoted(&correct_id))
        };
        diag = diag.with_fix(Fix::replace(Span::new(insert_pos, insert_pos), insertion));
    }

    ctx.report(diag);
}

fn check_no_id(ctx: &mut LintContext<'_>, info: &MessageDescriptorNodeInfo) {
    let entry = &ctx.config.rules.no_id;
    if !entry.severity.is_enabled() {
        return;
    }

    let Some(id_prop) = &info.id_prop else {
        return;
    };

    let delete_span = if id_prop.is_jsx_attr {
        compute_jsx_attr_delete_span(ctx.source, id_prop.prop_span)
    } else {
        compute_object_prop_delete_span(ctx.source, id_prop.prop_span)
    };

    let diag = LintDiagnostic::new(
        RULE_NO_ID,
        entry.severity,
        "Manual `id` are not allowed in message descriptor",
        id_prop.prop_span,
    )
    .with_fix(Fix::delete(delete_span));

    ctx.report(diag);
}

fn compute_jsx_attr_delete_span(source: &str, prop_span: Span) -> Span {
    let bytes = source.as_bytes();
    let start = prop_span.start as usize;
    let end = prop_span.end as usize;
    if start >= end || end > bytes.len() {
        return prop_span;
    }

    // Scan backwards over horizontal whitespace on the same line.
    let mut ws_start = start;
    while ws_start > 0 && matches!(bytes[ws_start - 1], b' ' | b'\t') {
        ws_start -= 1;
    }

    // Scan forwards over horizontal whitespace on the same line.
    let mut ws_end = end;
    while ws_end < bytes.len() && matches!(bytes[ws_end], b' ' | b'\t') {
        ws_end += 1;
    }

    // If the attribute occupies its own line, delete the whole line including its newline.
    let preceded_by_newline = ws_start == 0 || bytes[ws_start - 1] == b'\n';
    if preceded_by_newline && ws_end < bytes.len() && matches!(bytes[ws_end], b'\n' | b'\r') {
        let mut line_end = ws_end;
        if bytes[line_end] == b'\r' && line_end + 1 < bytes.len() && bytes[line_end + 1] == b'\n' {
            line_end += 2;
        } else {
            line_end += 1;
        }
        return Span::new(ws_start as u32, line_end as u32);
    }

    // Inline attribute: prefer removing leading horizontal whitespace so surrounding spacing stays clean.
    if ws_start < start {
        return Span::new(ws_start as u32, end as u32);
    }
    if ws_end > end {
        return Span::new(start as u32, ws_end as u32);
    }
    prop_span
}

fn compute_object_prop_delete_span(source: &str, prop_span: Span) -> Span {
    let bytes = source.as_bytes();
    let start = prop_span.start as usize;
    let end = prop_span.end as usize;
    if start >= end || end > bytes.len() {
        return prop_span;
    }

    // Look ahead past whitespace for a trailing comma.
    let mut after = end;
    while after < bytes.len() && bytes[after].is_ascii_whitespace() {
        after += 1;
    }

    if after < bytes.len() && bytes[after] == b',' {
        let comma_end = after + 1;

        // Check if this property + trailing comma occupies its own line.
        let mut ws_start = start;
        while ws_start > 0 && matches!(bytes[ws_start - 1], b' ' | b'\t') {
            ws_start -= 1;
        }
        let mut ws_after_comma = comma_end;
        while ws_after_comma < bytes.len() && matches!(bytes[ws_after_comma], b' ' | b'\t') {
            ws_after_comma += 1;
        }
        let preceded_by_newline = ws_start == 0 || bytes[ws_start - 1] == b'\n';
        if preceded_by_newline
            && ws_after_comma < bytes.len()
            && matches!(bytes[ws_after_comma], b'\n' | b'\r')
        {
            let mut line_end = ws_after_comma;
            if bytes[line_end] == b'\r'
                && line_end + 1 < bytes.len()
                && bytes[line_end + 1] == b'\n'
            {
                line_end += 2;
            } else {
                line_end += 1;
            }
            return Span::new(ws_start as u32, line_end as u32);
        }

        // Inline property with trailing comma: also consume horizontal whitespace after the comma.
        return Span::new(start as u32, ws_after_comma as u32);
    }

    // No trailing comma: look backwards past whitespace for a leading comma.
    let mut before = start;
    while before > 0 && bytes[before - 1].is_ascii_whitespace() {
        before -= 1;
    }
    if before > 0 && bytes[before - 1] == b',' {
        return Span::new((before - 1) as u32, end as u32);
    }

    prop_span
}

pub fn check_no_literal_string_in_jsx(ctx: &mut LintContext<'_>, el: &JSXElement<'_>) {
    let entry = &ctx.config.rules.no_literal_string_in_jsx;
    if !entry.severity.is_enabled() {
        return;
    }
    let severity = entry.severity;
    let opts = &entry.options;

    let tag_name = jsx_element_name_to_string(&el.opening_element.name);

    // 1. Check attributes on this JSX element.
    for attr_item in &el.opening_element.attributes {
        let JSXAttributeItem::Attribute(attr) = attr_item else {
            continue;
        };
        let attr_name = jsx_attribute_name_to_string(&attr.name);
        if should_skip_jsx_attribute(&tag_name, &attr_name, opts) {
            continue;
        }
        check_jsx_attribute_value(ctx, attr, severity);
    }

    // 2. Check direct children of this JSX element (unless children are skipped for this tag).
    if !should_skip_jsx_children(&tag_name, opts) {
        check_jsx_children(ctx, &el.children, severity);
    }
}

fn check_jsx_attribute_value(
    ctx: &mut LintContext<'_>,
    attr: &JSXAttribute<'_>,
    severity: Severity,
) {
    let Some(val) = &attr.value else {
        return;
    };
    match val {
        JSXAttributeValue::StringLiteral(s) => {
            if s.value.as_str().is_some_and(|v| !v.is_empty()) {
                ctx.report(LintDiagnostic::new(
                    RULE_NO_LITERAL_STRING_IN_JSX,
                    severity,
                    "Cannot have untranslated text in JSX",
                    attr.span,
                ));
            }
        }
        JSXAttributeValue::ExpressionContainer(ec) => {
            if let Some(expr) = ec.expression.as_expression() {
                check_literal_expression(
                    ctx,
                    expr,
                    severity,
                    RULE_NO_LITERAL_STRING_IN_JSX,
                    "Cannot have untranslated text in JSX",
                );
            }
        }
        _ => {}
    }
}

fn check_jsx_children(ctx: &mut LintContext<'_>, children: &[JSXChild<'_>], severity: Severity) {
    for child in children {
        match child {
            JSXChild::Text(text) => {
                if !text.value.as_str().chars().all(char::is_whitespace) {
                    ctx.report(LintDiagnostic::new(
                        RULE_NO_LITERAL_STRING_IN_JSX,
                        severity,
                        "Cannot have untranslated text in JSX",
                        text.span,
                    ));
                }
            }
            JSXChild::ExpressionContainer(ec) => {
                if let Some(expr) = ec.expression.as_expression() {
                    check_literal_expression(
                        ctx,
                        expr,
                        severity,
                        RULE_NO_LITERAL_STRING_IN_JSX,
                        "Cannot have untranslated text in JSX",
                    );
                }
            }
            JSXChild::Fragment(frag) => {
                check_jsx_children(ctx, &frag.children, severity);
            }
            JSXChild::Element(_) | JSXChild::Spread(_) => {}
        }
    }
}

fn should_skip_jsx_children(tag_name: &str, opts: &NoLiteralStringInJsxOptions) -> bool {
    // Check props.exclude for `[tagPattern, "children"]` (TS eslint-plugin-formatjs convention).
    for [tag_pat, prop_pat] in &opts.props.exclude {
        if glob_matches(tag_pat, tag_name) && glob_matches(prop_pat, "children") {
            return true;
        }
    }

    // Check explicit children.exclude patterns.
    if opts
        .children
        .exclude
        .iter()
        .any(|pat| glob_matches(pat, tag_name))
    {
        return true;
    }

    // If children.include is specified, only check tags matching at least one include pattern.
    if !opts.children.include.is_empty()
        && !opts
            .children
            .include
            .iter()
            .any(|pat| glob_matches(pat, tag_name))
    {
        return true;
    }

    false
}

fn should_skip_jsx_attribute(
    tag_name: &str,
    attr_name: &str,
    opts: &NoLiteralStringInJsxOptions,
) -> bool {
    // Exclusion always overrides inclusion.
    for [tag_pat, prop_pat] in &opts.props.exclude {
        if glob_matches(tag_pat, tag_name) && glob_matches(prop_pat, attr_name) {
            return true;
        }
    }

    // Check default accessibility/HTML prop includes.
    for &(tag_pat, prop_pat) in DEFAULT_JSX_PROP_INCLUDE {
        if glob_matches(tag_pat, tag_name) && glob_matches(prop_pat, attr_name) {
            return false;
        }
    }

    // Check user-configured prop includes.
    for [tag_pat, prop_pat] in &opts.props.include {
        if glob_matches(tag_pat, tag_name) && glob_matches(prop_pat, attr_name) {
            return false;
        }
    }

    true
}

fn jsx_attribute_name_to_string(name: &JSXAttributeName<'_>) -> String {
    match name {
        JSXAttributeName::Identifier(id) => id.name.as_str().to_string(),
        JSXAttributeName::NamespacedName(ns) => {
            format!("{}:{}", ns.namespace.name, ns.name.name)
        }
    }
}

pub fn check_no_literal_string_in_object(
    ctx: &mut LintContext<'_>,
    obj: &ObjectExpression<'_>,
    is_message_descriptor: bool,
) {
    if is_message_descriptor {
        return;
    }

    let entry = &ctx.config.rules.no_literal_string_in_object;
    if !entry.severity.is_enabled() {
        return;
    }
    let severity = entry.severity;
    let opts = &entry.options;

    for prop in &obj.properties {
        let ObjectPropertyKind::ObjectProperty(p) = prop else {
            continue;
        };
        let Some(property_key) = extract_object_property_key(&p.key) else {
            continue;
        };
        if !should_check_object_property(&property_key, opts) {
            continue;
        }

        let msg = format!(
            "Object property: `{property_key}` might contain an untranslated literal string"
        );
        check_literal_expression(
            ctx,
            &p.value,
            severity,
            RULE_NO_LITERAL_STRING_IN_OBJECT,
            &msg,
        );
    }
}

fn extract_object_property_key(key: &PropertyKey<'_>) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(id) => Some(id.name.as_str().to_string()),
        PropertyKey::StaticStringLiteral(s) | PropertyKey::StringLiteral(s) => {
            Some(s.value.as_str()?.to_string())
        }
        _ => None,
    }
}

fn should_check_object_property(key: &str, opts: &NoLiteralStringInObjectOptions) -> bool {
    if opts.exclude.iter().any(|pat| glob_matches(pat, key)) {
        return false;
    }
    if opts.include.is_empty() {
        DEFAULT_OBJECT_INCLUDE
            .iter()
            .any(|pat| glob_matches(pat, key))
    } else {
        opts.include.iter().any(|pat| glob_matches(pat, key))
    }
}

fn check_literal_expression(
    ctx: &mut LintContext<'_>,
    expr: &Expression<'_>,
    severity: Severity,
    rule: &'static str,
    message: &str,
) {
    match expr.without_parentheses() {
        Expression::StringLiteral(s) => {
            if s.value.as_str().is_some_and(|v| !v.is_empty()) {
                ctx.report(LintDiagnostic::new(rule, severity, message, s.span()));
            }
        }
        Expression::TemplateLiteral(t) => {
            let is_non_empty = t.quasis.len() > 1
                || t.quasis
                    .first()
                    .is_some_and(|q| !q.value.raw.as_str().is_empty());
            if is_non_empty {
                ctx.report(LintDiagnostic::new(rule, severity, message, t.span()));
            }
        }
        Expression::BinaryExpression(b) if b.operator == BinaryOperator::Addition => {
            check_literal_expression(ctx, &b.left, severity, rule, message);
            check_literal_expression(ctx, &b.right, severity, rule, message);
        }
        Expression::ConditionalExpression(c) => {
            check_literal_expression(ctx, &c.consequent, severity, rule, message);
            check_literal_expression(ctx, &c.alternate, severity, rule, message);
        }
        Expression::LogicalExpression(l) => {
            check_literal_expression(ctx, &l.left, severity, rule, message);
            check_literal_expression(ctx, &l.right, severity, rule, message);
        }
        _ => {}
    }
}

/// Match `text` against a picomatch-style glob pattern supporting:
/// `*`, `?`, `{a,b,c}`, `(a|b)`, extglobs `*(...)`, `+(...)`, `?(...)`, `@(...)`,
/// and character classes `[a-z]`.
fn glob_matches(pattern: &str, text: &str) -> bool {
    let Some(re) = compile_glob(pattern) else {
        return pattern == text;
    };
    re.is_match(text)
}

fn compile_glob(pattern: &str) -> Option<Regex> {
    let mut out = String::with_capacity(pattern.len() * 2 + 2);
    out.push('^');
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    translate_glob(&chars, &mut i, &mut out, None);
    out.push('$');
    Regex::new(&out).ok()
}

fn translate_glob(chars: &[char], i: &mut usize, out: &mut String, stop: Option<char>) {
    while *i < chars.len() {
        let ch = chars[*i];
        if Some(ch) == stop {
            return;
        }
        match ch {
            '\\' => {
                *i += 1;
                if *i < chars.len() {
                    push_regex_escaped(out, chars[*i]);
                    *i += 1;
                }
            }
            '*' | '+' | '?' | '@' if *i + 1 < chars.len() && chars[*i + 1] == '(' => {
                let kind = ch;
                *i += 2; // skip `<kind>(`
                out.push_str("(?:");
                translate_glob(chars, i, out, Some(')'));
                if *i < chars.len() && chars[*i] == ')' {
                    *i += 1;
                }
                out.push(')');
                match kind {
                    '*' => out.push('*'),
                    '+' => out.push('+'),
                    '?' => out.push('?'),
                    '@' => {}
                    _ => {}
                }
            }
            '*' => {
                out.push_str(".*");
                *i += 1;
            }
            '?' => {
                out.push('.');
                *i += 1;
            }
            '{' => {
                *i += 1;
                out.push_str("(?:");
                translate_glob(chars, i, out, Some('}'));
                if *i < chars.len() && chars[*i] == '}' {
                    *i += 1;
                }
                out.push(')');
            }
            ',' if stop == Some('}') => {
                out.push('|');
                *i += 1;
            }
            '(' => {
                *i += 1;
                out.push_str("(?:");
                translate_glob(chars, i, out, Some(')'));
                if *i < chars.len() && chars[*i] == ')' {
                    *i += 1;
                }
                out.push(')');
            }
            '|' if stop == Some(')') => {
                out.push('|');
                *i += 1;
            }
            '[' => {
                out.push('[');
                *i += 1;
                if *i < chars.len() && (chars[*i] == '!' || chars[*i] == '^') {
                    out.push('^');
                    *i += 1;
                }
                while *i < chars.len() && chars[*i] != ']' {
                    if chars[*i] == '\\' && *i + 1 < chars.len() {
                        out.push('\\');
                        out.push(chars[*i + 1]);
                        *i += 2;
                    } else {
                        out.push(chars[*i]);
                        *i += 1;
                    }
                }
                if *i < chars.len() && chars[*i] == ']' {
                    out.push(']');
                    *i += 1;
                }
            }
            other => {
                push_regex_escaped(out, other);
                *i += 1;
            }
        }
    }
}

fn push_regex_escaped(out: &mut String, ch: char) {
    if matches!(
        ch,
        '.' | '+' | '*' | '?' | '^' | '$' | '(' | ')' | '[' | ']' | '{' | '}' | '|' | '\\'
    ) {
        out.push('\\');
    }
    out.push(ch);
}

fn escape_single_quoted(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

fn escape_double_quoted(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        EnforceIdOptions, IncludeExcludePatterns, LintConfig, LiteralMode,
        NoLiteralStringInJsxOptions, NoLiteralStringInObjectOptions, PropPatterns, RuleEntry,
    };
    use crate::diagnostic::{Severity, apply_fixes};
    use crate::lint_source;
    use oxc_span::SourceType;
    use pretty_assertions::assert_eq;

    fn lint_tsx(src: &str, cfg: &LintConfig) -> Vec<LintDiagnostic> {
        lint_source(src, SourceType::tsx(), cfg)
    }

    // -------------------------------------------------------------------------
    // enforce-default-message
    // -------------------------------------------------------------------------

    #[test]
    fn enforce_default_message_anything_and_literal() {
        let mut cfg_anything = LintConfig::default();
        cfg_anything.rules.enforce_default_message =
            RuleEntry::with(Severity::Error, LiteralMode::Anything);

        // Missing defaultMessage -> error
        let diags = lint_tsx("intl.formatMessage({ description: 'desc' })", &cfg_anything);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, RULE_ENFORCE_DEFAULT_MESSAGE);
        assert!(diags[0].message.contains("has to be specified"));

        // Dynamic defaultMessage allowed in Anything mode
        let diags = lint_tsx(
            "intl.formatMessage({ defaultMessage: msg, description: 'desc' })",
            &cfg_anything,
        );
        assert!(diags.is_empty());

        // Dynamic defaultMessage rejected in Literal mode
        let mut cfg_literal = LintConfig::default();
        cfg_literal.rules.enforce_default_message =
            RuleEntry::with(Severity::Error, LiteralMode::Literal);

        let diags = lint_tsx(
            "intl.formatMessage({ defaultMessage: msg, description: 'desc' })",
            &cfg_literal,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, RULE_ENFORCE_DEFAULT_MESSAGE);
        assert!(diags[0].message.contains("string literal"));

        // Static string + template literal + concatenation valid in Literal mode
        let diags = lint_tsx(
            r#"
            intl.formatMessage({ defaultMessage: 'hello' });
            defineMessage({ defaultMessage: `hello` });
            const x = <FormattedMessage defaultMessage={'a' + 'b'} />;
            "#,
            &cfg_literal,
        );
        assert!(diags.is_empty());

        // Missing in JSX
        let diags = lint_tsx(
            "const x = <FormattedMessage description=\"d\" />;",
            &cfg_literal,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, RULE_ENFORCE_DEFAULT_MESSAGE);

        // Template literal with substitution rejected in Literal mode
        let diags = lint_tsx(
            "const x = <FormattedMessage defaultMessage={`hi ${name}`} />;",
            &cfg_literal,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, RULE_ENFORCE_DEFAULT_MESSAGE);
    }

    // -------------------------------------------------------------------------
    // enforce-description
    // -------------------------------------------------------------------------

    #[test]
    fn enforce_description_anything_and_literal() {
        let mut cfg_anything = LintConfig::default();
        cfg_anything.rules.enforce_description =
            RuleEntry::with(Severity::Error, LiteralMode::Anything);

        // Missing description -> error
        let diags = lint_tsx(
            "intl.formatMessage({ defaultMessage: 'hello' })",
            &cfg_anything,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, RULE_ENFORCE_DESCRIPTION);
        assert!(diags[0].message.contains("has to be specified"));

        // Dynamic / object description allowed in Anything mode
        let diags = lint_tsx(
            r#"
            intl.formatMessage({ defaultMessage: 'hello', description: desc });
            intl.formatMessage({ defaultMessage: 'hello', description: { text: 'ctx' } });
            "#,
            &cfg_anything,
        );
        assert!(diags.is_empty());

        // Dynamic description rejected in Literal mode
        let mut cfg_literal = LintConfig::default();
        cfg_literal.rules.enforce_description =
            RuleEntry::with(Severity::Error, LiteralMode::Literal);

        let diags = lint_tsx(
            "intl.formatMessage({ defaultMessage: 'hello', description: desc })",
            &cfg_literal,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, RULE_ENFORCE_DESCRIPTION);
        assert!(diags[0].message.contains("string literal"));

        // Static description valid in Literal mode
        let diags = lint_tsx(
            r#"
            defineMessages({ a: { defaultMessage: 'hi', description: 'greeting' } });
            const x = <FormattedMessage defaultMessage="hi" description={'a' + 'b'} />;
            "#,
            &cfg_literal,
        );
        assert!(diags.is_empty());
    }

    // -------------------------------------------------------------------------
    // enforce-id
    // -------------------------------------------------------------------------

    #[test]
    fn enforce_id_without_pattern_requires_id() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_id = RuleEntry::with(Severity::Error, EnforceIdOptions::default());

        let diags = lint_tsx("intl.formatMessage({ defaultMessage: 'hello' })", &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, RULE_ENFORCE_ID);
        assert_eq!(diags[0].message, "id must be specified");
        assert!(diags[0].fix.is_none());

        let diags = lint_tsx(
            "intl.formatMessage({ id: 'manual', defaultMessage: 'hello' })",
            &cfg,
        );
        assert!(diags.is_empty());
    }

    #[test]
    fn enforce_id_with_pattern_and_autofix() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_id = RuleEntry::with(
            Severity::Error,
            EnforceIdOptions {
                id_interpolation_pattern: Some("[sha512:contenthash:base64:6]".to_string()),
                id_whitelist: None,
            },
        );

        // Matching ID -> valid (j9qhn+ matches TS test suite!)
        let valid_src = "intl.formatMessage({ id: 'j9qhn+', defaultMessage: '{count, plural, one {#} other {# more}}', description: 'asd'})";
        assert!(lint_tsx(valid_src, &cfg).is_empty());

        // Mismatched ID in object -> replaces id property
        let src = "intl.formatMessage({ id: 'foo', defaultMessage: '{count, plural, one {#} other {# more}}', description: 'asd'})";
        let diags = lint_tsx(src, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, RULE_ENFORCE_ID);
        assert!(diags[0].message.contains("Expected: j9qhn+"));
        assert!(diags[0].message.contains("Actual: foo"));
        let (fixed, count) = apply_fixes(src, &diags);
        assert_eq!(count, 1);
        assert_eq!(
            fixed,
            "intl.formatMessage({ id: 'j9qhn+', defaultMessage: '{count, plural, one {#} other {# more}}', description: 'asd'})"
        );

        // Missing ID in object -> inserts after defaultMessage
        let src = "intl.formatMessage({defaultMessage: '{count, plural, one {#} other {# more}}', description: 'asd'})";
        let diags = lint_tsx(src, &cfg);
        assert_eq!(diags.len(), 1);
        let (fixed, count) = apply_fixes(src, &diags);
        assert_eq!(count, 1);
        assert_eq!(
            fixed,
            "intl.formatMessage({defaultMessage: '{count, plural, one {#} other {# more}}', id: 'j9qhn+', description: 'asd'})"
        );

        // Mismatched ID in JSX -> replaces with double-quoted JSX attribute
        let src = r#"<FormattedMessage id="bas" defaultMessage="{count, plural, one {#} other {# more}}" values={{foo: 1}} />"#;
        let diags = lint_tsx(src, &cfg);
        assert_eq!(diags.len(), 1);
        let (fixed, count) = apply_fixes(src, &diags);
        assert_eq!(count, 1);
        assert_eq!(
            fixed,
            r#"<FormattedMessage id="/e77jM" defaultMessage="{count, plural, one {#} other {# more}}" values={{foo: 1}} />"#
        );

        // Missing ID in JSX -> inserts after defaultMessage
        let src = r#"<FormattedMessage defaultMessage="{count, plural, one {#} other {# more}}" values={{foo: 1}} />"#;
        let diags = lint_tsx(src, &cfg);
        assert_eq!(diags.len(), 1);
        let (fixed, count) = apply_fixes(src, &diags);
        assert_eq!(count, 1);
        assert_eq!(
            fixed,
            r#"<FormattedMessage defaultMessage="{count, plural, one {#} other {# more}}" id="/e77jM" values={{foo: 1}} />"#
        );

        // Dynamic defaultMessage / dynamic description errors
        let diags = lint_tsx("intl.formatMessage({ defaultMessage: msg })", &cfg);
        assert_eq!(diags.len(), 1);
        assert!(
            diags[0]
                .message
                .contains("defaultMessage must be a string literal")
        );

        let diags = lint_tsx(
            "intl.formatMessage({ defaultMessage: 'hi', description: desc })",
            &cfg,
        );
        assert_eq!(diags.len(), 1);
        assert!(
            diags[0]
                .message
                .contains("description must be a string literal")
        );
    }

    #[test]
    fn enforce_id_whitelist() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_id = RuleEntry::with(
            Severity::Error,
            EnforceIdOptions {
                id_interpolation_pattern: Some("[sha512:contenthash:base64:6]".to_string()),
                id_whitelist: Some(vec!["^payment_.*".to_string(), r"\.".to_string()]),
            },
        );

        // Matches whitelist (case-insensitive)
        let diags = lint_tsx(
            r#"
            intl.formatMessage({ id: 'PAYMENT_123', defaultMessage: 'Pay now' });
            intl.formatMessage({ id: 'app.header.title', defaultMessage: 'Title' });
            "#,
            &cfg,
        );
        assert!(diags.is_empty());

        // Does not match whitelist or pattern
        let diags = lint_tsx(
            "intl.formatMessage({ id: 'custom', defaultMessage: 'Pay now' })",
            &cfg,
        );
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("allowlisted patterns"));
    }

    // -------------------------------------------------------------------------
    // no-id
    // -------------------------------------------------------------------------

    #[test]
    fn no_id_valid_and_autofixes() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_id = RuleEntry::error();

        // Valid without id
        let diags = lint_tsx(
            r#"
            intl.formatMessage({ defaultMessage: 'hello', description: 'd' });
            const x = <FormattedMessage defaultMessage="hello" />;
            "#,
            &cfg,
        );
        assert!(diags.is_empty());

        // Object: leading id with trailing comma (inline)
        let src = "intl.formatMessage({ id: 'foo', defaultMessage: 'hello' })";
        let diags = lint_tsx(src, &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, RULE_NO_ID);
        let (fixed, _) = apply_fixes(src, &diags);
        assert_eq!(fixed, "intl.formatMessage({ defaultMessage: 'hello' })");

        // Object: trailing id with leading comma (no trailing comma)
        let src = "intl.formatMessage({ defaultMessage: 'hello', id: 'foo' })";
        let diags = lint_tsx(src, &cfg);
        let (fixed, _) = apply_fixes(src, &diags);
        assert_eq!(fixed, "intl.formatMessage({ defaultMessage: 'hello' })");

        // Object: multiline id on its own line
        let src = "intl.formatMessage({\n  id: 'foo',\n  defaultMessage: 'hello',\n})";
        let diags = lint_tsx(src, &cfg);
        let (fixed, _) = apply_fixes(src, &diags);
        assert_eq!(
            fixed,
            "intl.formatMessage({\n  defaultMessage: 'hello',\n})"
        );

        // JSX: inline attribute
        let src = r#"const x = <FormattedMessage id="foo" defaultMessage="hello" />;"#;
        let diags = lint_tsx(src, &cfg);
        assert_eq!(diags.len(), 1);
        let (fixed, _) = apply_fixes(src, &diags);
        assert_eq!(
            fixed,
            r#"const x = <FormattedMessage defaultMessage="hello" />;"#
        );

        // JSX: multiline attribute on its own line
        let src = "const x = <FormattedMessage\n  id={id}\n  defaultMessage=\"hello\"\n/>;";
        let diags = lint_tsx(src, &cfg);
        let (fixed, _) = apply_fixes(src, &diags);
        assert_eq!(
            fixed,
            "const x = <FormattedMessage\n  defaultMessage=\"hello\"\n/>;"
        );
    }

    // -------------------------------------------------------------------------
    // no-literal-string-in-jsx
    // -------------------------------------------------------------------------

    #[test]
    fn no_literal_string_in_jsx_defaults_and_expressions() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_literal_string_in_jsx = RuleEntry::error();

        // Valid cases
        let valid = r#"
            const a = <FormattedMessage defaultMessage="Test" />;
            const b = <div aria-label={f("label")} />;
            const c = <img alt="" role="presentational" />;
            const d = <img alt={""} />;
            const e = <img alt={``} />;
            const g = <div>{a ? b : c}</div>;
            const h = <div>{"a" ? b : c}</div>;
            const i = <div>   </div>;
            const j = <MyComponent title="not html lowercase tag" />;
        "#;
        assert!(lint_tsx(valid, &cfg).is_empty());

        // Invalid JSX text
        let diags = lint_tsx("const x = <h1>Test</h1>;", &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, RULE_NO_LITERAL_STRING_IN_JSX);

        // Invalid default accessibility/HTML props
        let diags = lint_tsx(
            r#"
            const a = <img src="/a.png" alt="Example" />;
            const b = <div title="title" aria-label="test" aria-description="desc" />;
            const c = <input placeholder="Enter name" />;
            "#,
            &cfg,
        );
        assert_eq!(diags.len(), 5);

        // Invalid expressions: concat, template, conditional, logical
        let diags = lint_tsx(
            r#"
            const a = <img alt={"Exa" + `mple`} />;
            const b = <div>{cond ? "yes" : "no"}</div>;
            const c = <div>{x || "fallback"}</div>;
            "#,
            &cfg,
        );
        assert_eq!(diags.len(), 5);
    }

    #[test]
    fn no_literal_string_in_jsx_include_exclude_globs() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_literal_string_in_jsx = RuleEntry::with(
            Severity::Error,
            NoLiteralStringInJsxOptions {
                props: PropPatterns {
                    include: vec![["*".to_string(), "{label,name}".to_string()]],
                    exclude: vec![
                        ["img".to_string(), "alt".to_string()],
                        ["UI.Button".to_string(), "name".to_string()],
                        ["MenubarShortcut".to_string(), "children".to_string()],
                    ],
                },
                children: IncludeExcludePatterns {
                    include: vec![],
                    exclude: vec!["Code*".to_string()],
                },
            },
        );

        // Excluded props and children should pass
        let valid = r#"
            const a = <img alt="allowed" />;
            const b = <UI.Button name="allowed" />;
            const c = <MenubarShortcut>Ctrl+C</MenubarShortcut>;
            const d = <CodeBlock>const x = 1</CodeBlock>;
        "#;
        assert!(lint_tsx(valid, &cfg).is_empty());

        // Included custom props should fail
        let diags = lint_tsx(
            r#"
            const a = <UI.Button label="Click" />;
            const b = <Other name="Click" />;
            "#,
            &cfg,
        );
        assert_eq!(diags.len(), 2);
    }

    // -------------------------------------------------------------------------
    // no-literal-string-in-object
    // -------------------------------------------------------------------------

    #[test]
    fn no_literal_string_in_object_default_and_patterns() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_literal_string_in_object = RuleEntry::error();

        // Valid: translated, non-label, non-string, empty string, message descriptor
        let valid = r#"
            const a = { label: intl.formatMessage({ defaultMessage: 'Translated' }) };
            const b = { tag: 'Untranslated tag', label: 42, count: 1 };
            const c = { label: '' };
        "#;
        assert!(lint_tsx(valid, &cfg).is_empty());

        // Invalid: string, template, concat, conditional, logical
        let invalid = r#"
            const a = { label: 'Untranslated' };
            const b = { label: `Template ${x}` };
            const c = { label: 'A' + 'B' };
            const d = { label: err ? 'Bad' : ok };
            const e = { 'label': x || 'Fallback' };
        "#;
        let diags = lint_tsx(invalid, &cfg);
        assert_eq!(diags.len(), 6);
        assert!(
            diags
                .iter()
                .all(|d| d.rule == RULE_NO_LITERAL_STRING_IN_OBJECT)
        );
        assert!(diags[0].message.contains("`label`"));

        // Custom include/exclude with globs
        let mut cfg_custom = LintConfig::default();
        cfg_custom.rules.no_literal_string_in_object = RuleEntry::with(
            Severity::Error,
            NoLiteralStringInObjectOptions {
                include: vec!["{title,subtitle}".to_string(), "*Label".to_string()],
                exclude: vec!["debugLabel".to_string()],
            },
        );

        let src = r#"
            const obj = {
                title: 'Hello',
                subtitle: 'World',
                buttonLabel: 'Click',
                debugLabel: 'Internal',
                label: 'Not included now',
            };
        "#;
        let diags = lint_tsx(src, &cfg_custom);
        assert_eq!(diags.len(), 3);
    }
}
