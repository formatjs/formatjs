use crate::config::AllowedAdjacency;
use crate::diagnostic::LintDiagnostic;
use crate::rules::LintContext;
use crate::util::{MessageDescriptorNodeInfo, ValuesInfo, patch_message_fix};
use formatjs_icu_messageformat_parser::types::{PluralType, ValidPluralRule};
use formatjs_icu_messageformat_parser::{
    MessageFormatElement, Parser as IcuParser, ParserOptions, PluralElement,
};
use once_cell::sync::Lazy;
use oxc_ast::ast::{CallExpression, ChainElement, Expression};
use oxc_span::Span;
use regex::Regex;
use std::collections::HashSet;

static WORD_BOUNDARY_ONE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\b1\b").unwrap());
static ENDS_WITH_LETTER: Lazy<Regex> = Lazy::new(|| Regex::new(r"\p{L}$").unwrap());
static STARTS_WITH_LETTER: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\p{L}").unwrap());
static WORD_START: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[\p{L}\p{M}\p{N}\p{Pc}\u{200C}\u{200D}]+").unwrap());
static WORD_END: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[\p{L}\p{M}\p{N}\p{Pc}\u{200C}\u{200D}]+$").unwrap());

pub fn check_plural_placeholder_rules(
    ctx: &mut LintContext<'_>,
    info: &MessageDescriptorNodeInfo,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    if ctx.config.rules.enforce_placeholders.severity.is_enabled() {
        check_enforce_placeholders(ctx, info, ast, target_span);
    }

    if ctx.config.rules.enforce_plural_rules.severity.is_enabled() {
        check_enforce_plural_rules(ctx, ast, target_span);
    }

    if ctx
        .config
        .rules
        .no_missing_icu_plural_one_placeholders
        .severity
        .is_enabled()
    {
        check_no_missing_icu_plural_one_placeholders(ctx, info, target_span);
    }

    if ctx
        .config
        .rules
        .prefer_pound_in_plural
        .severity
        .is_enabled()
    {
        check_prefer_pound_in_plural(ctx, info, target_span);
    }

    if ctx.config.rules.prefer_full_sentence.severity.is_enabled() {
        check_prefer_full_sentence(ctx, ast, target_span);
    }
}

// ============================================================================
// 1. enforce-placeholders
// ============================================================================

fn record_placeholder(name: &str, out: &mut Vec<String>, seen: &mut HashSet<String>) {
    if seen.insert(name.to_string()) {
        out.push(name.to_string());
    }
}

fn collect_placeholder_names(
    elements: &[MessageFormatElement],
    out: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    for el in elements {
        match el {
            MessageFormatElement::Literal(_) | MessageFormatElement::Pound(_) => {}
            MessageFormatElement::Argument(a) => record_placeholder(&a.value, out, seen),
            MessageFormatElement::Number(n) => record_placeholder(&n.value, out, seen),
            MessageFormatElement::Date(d) => record_placeholder(&d.value, out, seen),
            MessageFormatElement::Time(t) => record_placeholder(&t.value, out, seen),
            MessageFormatElement::Select(s) => {
                record_placeholder(&s.value, out, seen);
                for opt in s.options.values() {
                    collect_placeholder_names(&opt.value, out, seen);
                }
            }
            MessageFormatElement::Plural(p) => {
                record_placeholder(&p.value, out, seen);
                for opt in p.options.values() {
                    collect_placeholder_names(&opt.value, out, seen);
                }
            }
            MessageFormatElement::Tag(t) => {
                record_placeholder(&t.value, out, seen);
                collect_placeholder_names(&t.children, out, seen);
            }
        }
    }
}

fn check_enforce_placeholders(
    ctx: &mut LintContext<'_>,
    info: &MessageDescriptorNodeInfo,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    // Matches `excludeMessageDeclCalls: true` in TS `placeholder-checks.ts`.
    if info.is_define_message {
        return;
    }

    let (provided_keys, values_span): (Vec<String>, Span) = match &info.values_info {
        Some(values) => match &values.static_keys {
            Some(keys) => (keys.clone(), values.span),
            // Dynamic values expression or spread element: resolve closed property set via `tsrs`
            // when type-aware checking is active.
            None => {
                let Some(resolved) = ctx
                    .type_ctx
                    .as_mut()
                    .and_then(|tc| tc.resolve_object_properties(values.span))
                else {
                    return;
                };
                (resolved.into_iter().map(|p| p.name).collect(), values.span)
            }
        },
        None => (Vec::new(), target_span),
    };

    check_enforce_placeholders_with_keys(ctx, ast, target_span, &provided_keys, values_span);
}

fn check_enforce_placeholders_with_keys(
    ctx: &mut LintContext<'_>,
    ast: &[MessageFormatElement],
    target_span: Span,
    provided_keys: &[String],
    values_span: Span,
) {
    let mut placeholder_names = Vec::new();
    let mut placeholder_set = HashSet::new();
    collect_placeholder_names(ast, &mut placeholder_names, &mut placeholder_set);

    let provided_set: HashSet<&str> = provided_keys.iter().map(String::as_str).collect();
    let ignore_list: HashSet<&str> = ctx
        .config
        .rules
        .enforce_placeholders
        .options
        .ignore_list
        .iter()
        .map(String::as_str)
        .collect();
    let severity = ctx.config.rules.enforce_placeholders.severity;

    let missing: Vec<&str> = placeholder_names
        .iter()
        .map(String::as_str)
        .filter(|name| !ignore_list.contains(name) && !provided_set.contains(name))
        .collect();

    if !missing.is_empty() {
        ctx.report(LintDiagnostic::new(
            "enforce-placeholders",
            severity,
            format!(
                "Missing value(s) for the following placeholder(s): {}.",
                missing.join(", ")
            ),
            target_span,
        ));
    }

    for key in provided_keys {
        if !ignore_list.contains(key.as_str()) && !placeholder_set.contains(key.as_str()) {
            ctx.report(LintDiagnostic::new(
                "enforce-placeholders",
                severity,
                "Value not used by the message.",
                values_span,
            ));
        }
    }
}

/// Type-aware `enforce-placeholders` check for referenced message descriptors (such as
/// `intl.formatMessage(messages.greeting, values)` or
/// `<FormattedMessage {...messages.greeting} values={...} />`).
pub fn check_referenced_descriptor_placeholders(
    ctx: &mut LintContext<'_>,
    ast: &[MessageFormatElement],
    target_span: Span,
    values_info: Option<&ValuesInfo>,
) {
    let (provided_keys, values_span): (Vec<String>, Span) = match values_info {
        Some(values) => match &values.static_keys {
            Some(keys) => (keys.clone(), values.span),
            None => {
                let Some(resolved) = ctx
                    .type_ctx
                    .as_mut()
                    .and_then(|tc| tc.resolve_object_properties(values.span))
                else {
                    return;
                };
                (resolved.into_iter().map(|p| p.name).collect(), values.span)
            }
        },
        None => (Vec::new(), target_span),
    };

    check_enforce_placeholders_with_keys(ctx, ast, target_span, &provided_keys, values_span);
}

// ============================================================================
// 2. enforce-plural-rules
// ============================================================================

fn check_enforce_plural_rules(
    ctx: &mut LintContext<'_>,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    let opts = &ctx.config.rules.enforce_plural_rules.options;
    let configured_rules = [
        ("zero", ValidPluralRule::Zero, opts.zero),
        ("one", ValidPluralRule::One, opts.one),
        ("two", ValidPluralRule::Two, opts.two),
        ("few", ValidPluralRule::Few, opts.few),
        ("many", ValidPluralRule::Many, opts.many),
        ("other", ValidPluralRule::Other, opts.other),
    ];

    if configured_rules
        .iter()
        .all(|(_, _, setting)| setting.is_none())
    {
        return;
    }

    let severity = ctx.config.rules.enforce_plural_rules.severity;
    let mut messages = Vec::new();
    verify_plural_rules_ast(&configured_rules, ast, &mut messages);

    for msg in messages {
        ctx.report(LintDiagnostic::new(
            "enforce-plural-rules",
            severity,
            msg,
            target_span,
        ));
    }
}

fn verify_plural_rules_ast(
    configured_rules: &[(&str, ValidPluralRule, Option<bool>)],
    ast: &[MessageFormatElement],
    errors: &mut Vec<String>,
) {
    for el in ast {
        match el {
            MessageFormatElement::Plural(p) => {
                for (name, key, setting) in configured_rules {
                    match setting {
                        Some(true) if !p.options.contains_key(key) => {
                            errors.push(format!("Missing plural rule \"{name}\""));
                        }
                        Some(false) if p.options.contains_key(key) => {
                            errors.push(format!("Plural rule \"{name}\" is forbidden"));
                        }
                        _ => {}
                    }
                }
                for opt in p.options.values() {
                    verify_plural_rules_ast(configured_rules, &opt.value, errors);
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    verify_plural_rules_ast(configured_rules, &opt.value, errors);
                }
            }
            MessageFormatElement::Tag(t) => {
                verify_plural_rules_ast(configured_rules, &t.children, errors);
            }
            _ => {}
        }
    }
}

// ============================================================================
// Shared ICU message patching helpers (char-offset based)
// ============================================================================

struct MessagePatch {
    /// Inclusive start offset in Unicode scalar values (matching `LocationDetails.offset`).
    start_char: usize,
    /// Exclusive end offset in Unicode scalar values.
    end_char: usize,
    replacement: String,
}

fn apply_message_patches(message: &str, patches: &[MessagePatch]) -> Option<String> {
    if patches.is_empty() {
        return None;
    }

    let mut char_to_byte: Vec<usize> = message.char_indices().map(|(b, _)| b).collect();
    char_to_byte.push(message.len());

    let mut byte_patches: Vec<(usize, usize, &str)> = Vec::with_capacity(patches.len());
    for p in patches {
        let start_byte = *char_to_byte.get(p.start_char)?;
        let end_byte = *char_to_byte.get(p.end_char)?;
        if start_byte > end_byte {
            return None;
        }
        byte_patches.push((start_byte, end_byte, p.replacement.as_str()));
    }

    // Sort by (start, end) so zero-width insertions at `i` precede replacements starting at `i`.
    byte_patches.sort_by_key(|&(start, end, _)| (start, end));

    let mut out = String::with_capacity(message.len());
    let mut cursor = 0usize;
    for (start, end, replacement) in byte_patches {
        if start < cursor {
            return None;
        }
        out.push_str(&message[cursor..start]);
        out.push_str(replacement);
        cursor = end;
    }
    out.push_str(&message[cursor..]);
    Some(out)
}

fn parse_with_location(default_msg: &str, ignore_tag: bool) -> Option<Vec<MessageFormatElement>> {
    let parse_opts = ParserOptions {
        ignore_tag,
        capture_location: true,
        ..ParserOptions::default()
    };
    IcuParser::new(default_msg, parse_opts).parse().ok()
}

// ============================================================================
// 3. no-missing-icu-plural-one-placeholders
// ============================================================================

fn check_no_missing_icu_plural_one_placeholders(
    ctx: &mut LintContext<'_>,
    info: &MessageDescriptorNodeInfo,
    target_span: Span,
) {
    let Some(default_msg) = info.message.default_message.as_deref() else {
        return;
    };
    let Some(ast) = parse_with_location(default_msg, ctx.config.settings.ignore_tag) else {
        return;
    };

    let mut patches = Vec::new();
    let has_one_in_select = collect_plural_one_patches(&ast, true, false, &mut patches);

    if patches.is_empty() && !has_one_in_select {
        return;
    }

    let severity = ctx
        .config
        .rules
        .no_missing_icu_plural_one_placeholders
        .severity;
    let mut diag = LintDiagnostic::new(
        "no-missing-icu-plural-one-placeholders",
        severity,
        "Use `one {# item}` instead of `one {1 item}` in ICU messages.",
        target_span,
    );

    if let Some(prop) = &info.default_message_prop
        && let Some(patched) = apply_message_patches(default_msg, &patches)
        && let Some(fix) = patch_message_fix(ctx.source, prop, &patched)
    {
        diag = diag.with_fix(fix);
    }

    ctx.report(diag);
}

/// Returns whether a nested select has a `1`. `#` is plain text there, so it gets no patch.
fn collect_plural_one_patches(
    ast: &[MessageFormatElement],
    root: bool,
    in_select: bool,
    patches: &mut Vec<MessagePatch>,
) -> bool {
    let mut has_one_in_select = false;
    for el in ast {
        match el {
            MessageFormatElement::Plural(p) => {
                if let Some(one_opt) = p.options.get(&ValidPluralRule::One) {
                    has_one_in_select |=
                        collect_plural_one_patches(&one_opt.value, false, false, patches);
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    has_one_in_select |=
                        collect_plural_one_patches(&opt.value, root, true, patches);
                }
            }
            MessageFormatElement::Tag(t) => {
                has_one_in_select |=
                    collect_plural_one_patches(&t.children, root, in_select, patches);
            }
            MessageFormatElement::Literal(lit) if !root && in_select => {
                has_one_in_select |= WORD_BOUNDARY_ONE.is_match(&lit.value);
            }
            MessageFormatElement::Literal(lit) if !root => {
                if let Some(m) = WORD_BOUNDARY_ONE.find(&lit.value)
                    && let Some(loc) = lit.location
                {
                    let mut updated = String::with_capacity(lit.value.len());
                    updated.push_str(&lit.value[..m.start()]);
                    updated.push('#');
                    updated.push_str(&lit.value[m.end()..]);
                    patches.push(MessagePatch {
                        start_char: loc.start.offset,
                        end_char: loc.end.offset,
                        replacement: updated,
                    });
                }
            }
            _ => {}
        }
    }
    has_one_in_select
}

// ============================================================================
// 4. prefer-pound-in-plural
// ============================================================================

fn check_prefer_pound_in_plural(
    ctx: &mut LintContext<'_>,
    info: &MessageDescriptorNodeInfo,
    target_span: Span,
) {
    let Some(default_msg) = info.message.default_message.as_deref() else {
        return;
    };
    let Some(ast) = parse_with_location(default_msg, ctx.config.settings.ignore_tag) else {
        return;
    };

    let mut patches = Vec::new();
    collect_prefer_pound_patches(&ast, &mut patches);

    if patches.is_empty() {
        return;
    }

    let severity = ctx.config.rules.prefer_pound_in_plural.severity;
    let mut diag = LintDiagnostic::new(
        "prefer-pound-in-plural",
        severity,
        "Prefer using # to reference the count in the plural argument instead of repeating the argument.",
        target_span,
    );

    if let Some(prop) = &info.default_message_prop
        && let Some(patched) = apply_message_patches(default_msg, &patches)
        && let Some(fix) = patch_message_fix(ctx.source, prop, &patched)
    {
        diag = diag.with_fix(fix);
    }

    ctx.report(diag);
}

fn collect_prefer_pound_patches(ast: &[MessageFormatElement], patches: &mut Vec<MessagePatch>) {
    for (i, current) in ast.iter().enumerate() {
        match current {
            MessageFormatElement::Argument(arg) => {
                check_preceding_arg_for_plural(
                    &arg.value,
                    arg.location,
                    ast.get(i + 1),
                    ast.get(i + 2),
                    patches,
                );
            }
            MessageFormatElement::Number(num) if num.style.is_none() => {
                check_preceding_arg_for_plural(
                    &num.value,
                    num.location,
                    ast.get(i + 1),
                    ast.get(i + 2),
                    patches,
                );
            }
            // With an offset, `#` is the count minus the offset, not the argument.
            MessageFormatElement::Plural(pl) if pl.offset == 0 => {
                for opt in pl.options.values() {
                    replace_argument_with_pound(&pl.value, &opt.value, patches);
                }
            }
            MessageFormatElement::Select(sel) => {
                for opt in sel.options.values() {
                    collect_prefer_pound_patches(&opt.value, patches);
                }
            }
            MessageFormatElement::Tag(tag) => {
                collect_prefer_pound_patches(&tag.children, patches);
            }
            _ => {}
        }
    }
}

fn check_preceding_arg_for_plural(
    arg_name: &str,
    arg_loc: Option<formatjs_icu_messageformat_parser::Location>,
    next: Option<&MessageFormatElement>,
    next_next: Option<&MessageFormatElement>,
    patches: &mut Vec<MessagePatch>,
) {
    let Some(arg_loc) = arg_loc else {
        return;
    };

    if let (Some(MessageFormatElement::Literal(lit)), Some(MessageFormatElement::Plural(pl))) =
        (next, next_next)
        && lit.value == " "
        && pl.value == arg_name
        && pl.offset == 0
        && let Some(lit_loc) = lit.location
    {
        // `{A} {A, plural, one {B} other {Bs}}` => `{A, plural, one {# B} other {# Bs}}`
        remove_range_and_prepend_plural_clauses(
            arg_loc.start.offset,
            lit_loc.end.offset,
            pl,
            "# ",
            patches,
        );
    } else if let Some(MessageFormatElement::Plural(pl)) = next
        && pl.value == arg_name
        && pl.offset == 0
    {
        // `{A}{A, plural, one {B} other {Bs}}` => `{A, plural, one {#B} other {#Bs}}`
        remove_range_and_prepend_plural_clauses(
            arg_loc.start.offset,
            arg_loc.end.offset,
            pl,
            "#",
            patches,
        );
    }
}

fn remove_range_and_prepend_plural_clauses(
    range_start: usize,
    range_end: usize,
    plural: &PluralElement,
    prepend_text: &str,
    patches: &mut Vec<MessagePatch>,
) {
    patches.push(MessagePatch {
        start_char: range_start,
        end_char: range_end,
        replacement: String::new(),
    });
    for opt in plural.options.values() {
        if let Some(loc) = opt.location {
            // `loc.start.offset` points at `{`, so `+ 1` inserts right after `{`.
            patches.push(MessagePatch {
                start_char: loc.start.offset + 1,
                end_char: loc.start.offset + 1,
                replacement: prepend_text.to_string(),
            });
        }
    }
}

fn replace_argument_with_pound(
    name: &str,
    ast: &[MessageFormatElement],
    patches: &mut Vec<MessagePatch>,
) {
    for el in ast {
        match el {
            MessageFormatElement::Argument(arg) if arg.value == name => {
                if let Some(loc) = arg.location {
                    patches.push(MessagePatch {
                        start_char: loc.start.offset,
                        end_char: loc.end.offset,
                        replacement: "#".to_string(),
                    });
                }
            }
            MessageFormatElement::Number(num) if num.value == name && num.style.is_none() => {
                if let Some(loc) = num.location {
                    patches.push(MessagePatch {
                        start_char: loc.start.offset,
                        end_char: loc.end.offset,
                        replacement: "#".to_string(),
                    });
                }
            }
            MessageFormatElement::Tag(tag) => {
                replace_argument_with_pound(name, &tag.children, patches);
            }
            // Intentionally do not descend into nested PluralElement (`#` would bind to inner plural)
            // or SelectElement (`#` is plain text there).
            _ => {}
        }
    }
}

// ============================================================================
// 5. prefer-full-sentence
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum SentenceIssue {
    LeadingWhitespace,
    TrailingWhitespace,
    PlaceholderAdjacentToWord,
}

impl SentenceIssue {
    fn message(self) -> &'static str {
        match self {
            Self::LeadingWhitespace => {
                "Messages should be full sentences — leading whitespace suggests string concatenation"
            }
            Self::TrailingWhitespace => {
                "Messages should be full sentences — trailing whitespace suggests string concatenation"
            }
            Self::PlaceholderAdjacentToWord => {
                "Unexpected word next to a placeholder — use ICU/Intl formatting, or allowlist intentional notation"
            }
        }
    }
}

fn get_first_boundary_element(ast: &[MessageFormatElement]) -> Option<&MessageFormatElement> {
    let first = ast.first()?;
    if let MessageFormatElement::Tag(t) = first {
        get_first_boundary_element(&t.children)
    } else {
        Some(first)
    }
}

fn get_last_boundary_element(ast: &[MessageFormatElement]) -> Option<&MessageFormatElement> {
    let last = ast.last()?;
    if let MessageFormatElement::Tag(t) = last {
        get_last_boundary_element(&t.children)
    } else {
        Some(last)
    }
}

fn is_placeholder_for_sentence(el: &MessageFormatElement, ordinal: bool) -> bool {
    // Ordinal affixes belong to the translated branch, e.g. `#st` or `#日`.
    !matches!(
        el,
        MessageFormatElement::Literal(_) | MessageFormatElement::Tag(_)
    ) && !(ordinal && matches!(el, MessageFormatElement::Pound(_)))
}

fn is_allowed_adjacency(
    el: &MessageFormatElement,
    literal: &str,
    is_prefix: bool,
    allowlist: &[AllowedAdjacency],
) -> bool {
    if allowlist.is_empty() {
        return false;
    }
    let arg_name = match el {
        MessageFormatElement::Argument(a) => a.value.as_str(),
        MessageFormatElement::Number(n) => n.value.as_str(),
        _ => return false,
    };
    let word = if is_prefix {
        WORD_END.find(literal).map(|m| m.as_str())
    } else {
        WORD_START.find(literal).map(|m| m.as_str())
    };
    let Some(word) = word else {
        return false;
    };
    allowlist.iter().any(|allowed| {
        allowed.argument == arg_name
            && if is_prefix {
                allowed.prefix.as_deref() == Some(word)
            } else {
                allowed.suffix.as_deref() == Some(word)
            }
    })
}

fn find_sentence_issues(
    ast: &[MessageFormatElement],
    allowlist: &[AllowedAdjacency],
    ordinal: bool,
    issues: &mut Vec<SentenceIssue>,
) {
    let first = get_first_boundary_element(ast);
    let last = get_last_boundary_element(ast);

    // Ignore messages that are only whitespace.
    if ast.len() == 1
        && let (Some(f), Some(l)) = (first, last)
        && std::ptr::eq(f, l)
        && let MessageFormatElement::Literal(lit) = f
        && lit.value.trim().is_empty()
    {
        return;
    }

    if let Some(MessageFormatElement::Literal(lit)) = first
        && lit.value.chars().next().is_some_and(char::is_whitespace)
    {
        issues.push(SentenceIssue::LeadingWhitespace);
    }

    if let Some(MessageFormatElement::Literal(lit)) = last
        && lit
            .value
            .chars()
            .next_back()
            .is_some_and(char::is_whitespace)
    {
        issues.push(SentenceIssue::TrailingWhitespace);
    }

    for pair in ast.windows(2) {
        let current = &pair[0];
        let next = &pair[1];
        if let MessageFormatElement::Literal(lit) = current
            && ENDS_WITH_LETTER.is_match(&lit.value)
            && is_placeholder_for_sentence(next, ordinal)
            && !is_allowed_adjacency(next, &lit.value, true, allowlist)
        {
            issues.push(SentenceIssue::PlaceholderAdjacentToWord);
        }
        if is_placeholder_for_sentence(current, ordinal)
            && let MessageFormatElement::Literal(lit) = next
            && STARTS_WITH_LETTER.is_match(&lit.value)
            && !is_allowed_adjacency(current, &lit.value, false, allowlist)
        {
            issues.push(SentenceIssue::PlaceholderAdjacentToWord);
        }
    }

    for el in ast {
        match el {
            MessageFormatElement::Plural(p) => {
                let is_ordinal = p.plural_type == PluralType::Ordinal;
                for opt in p.options.values() {
                    find_sentence_issues(&opt.value, allowlist, is_ordinal, issues);
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    find_sentence_issues(&opt.value, allowlist, ordinal, issues);
                }
            }
            MessageFormatElement::Tag(t) => {
                find_sentence_issues(&t.children, allowlist, ordinal, issues);
            }
            _ => {}
        }
    }
}

fn check_prefer_full_sentence(
    ctx: &mut LintContext<'_>,
    ast: &[MessageFormatElement],
    target_span: Span,
) {
    let mut issues = Vec::new();
    let allowlist = &ctx.config.rules.prefer_full_sentence.options.allowlist;
    find_sentence_issues(ast, allowlist, false, &mut issues);

    let severity = ctx.config.rules.prefer_full_sentence.severity;
    let mut seen = HashSet::new();
    for issue in issues {
        if seen.insert(issue) {
            ctx.report(LintDiagnostic::new(
                "prefer-full-sentence",
                severity,
                issue.message(),
                target_span,
            ));
        }
    }
}

// ============================================================================
// 6. prefer-formatted-message
// ============================================================================

fn is_dollar_t_call(call: &CallExpression<'_>) -> bool {
    let name = match call.callee.without_parentheses() {
        Expression::Identifier(id) => Some(id.name.as_str()),
        Expression::StaticMemberExpression(m) => Some(m.property.name.as_str()),
        Expression::ComputedMemberExpression(m) => {
            if let Expression::StringLiteral(s) = &m.expression {
                s.value.as_str()
            } else {
                None
            }
        }
        Expression::ChainExpression(c) => match &c.expression {
            ChainElement::StaticMemberExpression(m) => Some(m.property.name.as_str()),
            _ => None,
        },
        _ => None,
    };
    name == Some("$t")
}

fn has_object_descriptor_arg(call: &CallExpression<'_>) -> bool {
    let Some(first_arg) = call.arguments.first().and_then(|a| a.as_expression()) else {
        return false;
    };
    matches!(
        first_arg.without_parentheses(),
        Expression::ObjectExpression(_)
    )
}

/// Returns true if `call_span` is the direct expression of a JSX children expression container
/// (`<div>{intl.formatMessage(...)}</div>`), and NOT inside a JSX attribute (`alt={...}`) or
/// nested inside another expression (`<div>{foo(intl.formatMessage(...))}</div>`).
fn is_direct_jsx_children_expr(source: &str, call_span: Span) -> bool {
    let start = call_span.start as usize;
    let end = call_span.end as usize;
    if start > end
        || end > source.len()
        || !source.is_char_boundary(start)
        || !source.is_char_boundary(end)
    {
        return false;
    }

    // Look backward past whitespace and opening parens; must find `{`.
    let before = &source[..start];
    let mut brace_idx = None;
    for (idx, ch) in before.char_indices().rev() {
        if ch.is_whitespace() || ch == '(' {
            continue;
        }
        if ch == '{' {
            brace_idx = Some(idx);
        }
        break;
    }
    let Some(brace_idx) = brace_idx else {
        return false;
    };

    // Look forward past whitespace and closing parens; must find `}`.
    let after = &source[end..];
    let mut found_close_brace = false;
    for ch in after.chars() {
        if ch.is_whitespace() || ch == ')' {
            continue;
        }
        if ch == '}' {
            found_close_brace = true;
        }
        break;
    }
    if !found_close_brace {
        return false;
    }

    // Exclude JSX attribute expression containers like `<img alt={intl.formatMessage(...)} />`.
    let before_brace = source[..brace_idx].trim_end();
    if let Some(before_eq) = before_brace.strip_suffix('=') {
        let before_eq = before_eq.trim_end();
        // Check if we're inside a JSX opening tag (`<Tag ... attr=`) rather than JSX text (`<div>x =`).
        // Scan backwards from `before_eq` for the nearest `<` or `>` outside string literals.
        let mut in_single = false;
        let mut in_double = false;
        for ch in before_eq.chars().rev() {
            if in_single {
                if ch == '\'' {
                    in_single = false;
                }
                continue;
            }
            if in_double {
                if ch == '"' {
                    in_double = false;
                }
                continue;
            }
            match ch {
                '\'' => in_single = true,
                '"' => in_double = true,
                '<' => return false, // Inside opening tag => JSX attribute
                '>' => break,        // After closing `>` of opening tag => JSX children text
                _ => {}
            }
        }
    }

    true
}

/// Returns `true` if `call` is a `formatMessage` / `$t` call with an object descriptor argument
/// (used both for direct JSX children checks and tracking local variables flowing into JSX).
pub fn is_prefer_formatted_message_source_call(
    ctx: &mut LintContext<'_>,
    call: &CallExpression<'_>,
) -> bool {
    (ctx.is_format_message_call(call) || is_dollar_t_call(call)) && has_object_descriptor_arg(call)
}

pub fn check_prefer_formatted_message(
    ctx: &mut LintContext<'_>,
    call: &CallExpression<'_>,
    in_jsx_expr: bool,
    parent_jsx_tag_span: Option<Span>,
) {
    if !in_jsx_expr {
        return;
    }

    if !is_prefer_formatted_message_source_call(ctx, call) {
        return;
    }

    if !is_direct_jsx_children_expr(ctx.source, call.span) {
        return;
    }

    if let (Some(tag_span), Some(tc)) = (parent_jsx_tag_span, ctx.type_ctx.as_mut())
        && tc.is_jsx_element_children_string_only(tag_span)
    {
        return;
    }

    ctx.report(LintDiagnostic::new(
        "prefer-formatted-message",
        ctx.config.rules.prefer_formatted_message.severity,
        "Prefer `FormattedMessage` over `intl.formatMessage` in the JSX children expression.",
        call.span,
    ));
}

/// Report `prefer-formatted-message` when a local variable initialized from `intl.formatMessage(...)`
/// flows directly into JSX children (`const msg = intl.formatMessage(...); return <div>{msg}</div>`),
/// unless the enclosing JSX element's `children` prop is declared as `string` (not `ReactNode`).
pub fn check_prefer_formatted_message_ident(
    ctx: &mut LintContext<'_>,
    ident_span: Span,
    parent_jsx_tag_span: Option<Span>,
) {
    if let (Some(tag_span), Some(tc)) = (parent_jsx_tag_span, ctx.type_ctx.as_mut())
        && tc.is_jsx_element_children_string_only(tag_span)
    {
        return;
    }

    ctx.report(LintDiagnostic::new(
        "prefer-formatted-message",
        ctx.config.rules.prefer_formatted_message.severity,
        "Prefer `FormattedMessage` over `intl.formatMessage` in the JSX children expression.",
        ident_span,
    ));
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use crate::config::{
        EnforcePlaceholdersOptions, EnforcePluralRulesOptions, LintConfig, RuleEntry,
    };
    use crate::diagnostic::{Severity, apply_fixes};
    use crate::lint_source;
    use oxc_span::SourceType;

    fn tsx() -> SourceType {
        SourceType::tsx()
    }

    // ---- enforce-placeholders ----

    #[test]
    fn enforce_placeholders_valid_and_missing_and_unused() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_placeholders = RuleEntry::error();

        // Valid: all placeholders provided
        let diags = lint_source(
            r#"intl.formatMessage({ defaultMessage: 'Hello {name}' }, { name: 'World' })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty(), "expected no diags, got {diags:?}");

        // Valid: defineMessage is excluded (no values passed)
        let diags = lint_source(
            r#"defineMessage({ defaultMessage: 'Hello {name}' })"#,
            tsx(),
            &cfg,
        );
        assert!(
            diags.is_empty(),
            "expected no diags for defineMessage, got {diags:?}"
        );

        // Valid: defineMessages is excluded
        let diags = lint_source(
            r#"defineMessages({ greeting: { defaultMessage: 'Hello {name}' } })"#,
            tsx(),
            &cfg,
        );
        assert!(
            diags.is_empty(),
            "expected no diags for defineMessages, got {diags:?}"
        );

        // Valid: dynamic values or spread cannot be statically evaluated
        let diags = lint_source(
            r#"intl.formatMessage({ defaultMessage: 'Hello {name}' }, dynamicValues)"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());

        let diags = lint_source(
            r#"intl.formatMessage({ defaultMessage: 'Hello {name}' }, { ...rest })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());

        // Invalid: missing placeholder (no values arg)
        let diags = lint_source(
            r#"intl.formatMessage({ defaultMessage: 'Hello {name}, {count, plural, one {# item} other {# items}}' })"#,
            tsx(),
            &cfg,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "enforce-placeholders");
        assert!(
            diags[0].message.contains("name, count"),
            "got: {}",
            diags[0].message
        );

        // Invalid: unused value in JSX FormattedMessage
        let diags = lint_source(
            r#"<FormattedMessage defaultMessage="Hello {name}" values={{ name: 'A', extra: 'B' }} />"#,
            tsx(),
            &cfg,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "enforce-placeholders");
        assert_eq!(diags[0].message, "Value not used by the message.");
    }

    #[test]
    fn enforce_placeholders_ignore_list() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_placeholders = RuleEntry::with(
            Severity::Error,
            EnforcePlaceholdersOptions {
                ignore_list: vec!["b".to_string(), "extra".to_string()],
            },
        );

        let diags = lint_source(
            r#"intl.formatMessage({ defaultMessage: '<b>Hello {name}</b>' }, { name: 'World', extra: 1 })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty(), "expected no diags, got {diags:?}");
    }

    // ---- enforce-plural-rules ----

    #[test]
    fn enforce_plural_rules_missing_and_forbidden() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_plural_rules = RuleEntry::with(
            Severity::Error,
            EnforcePluralRulesOptions {
                one: Some(true),
                other: Some(true),
                zero: Some(false),
                ..Default::default()
            },
        );

        // Valid
        let diags = lint_source(
            r#"intl.formatMessage({ defaultMessage: '{count, plural, one {# item} other {# items}}' })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty(), "got {diags:?}");

        // Invalid: missing `one` and forbidden `zero`
        let diags = lint_source(
            r#"intl.formatMessage({ defaultMessage: '{count, plural, zero {none} other {# items}}' })"#,
            tsx(),
            &cfg,
        );
        assert_eq!(diags.len(), 2);
        assert!(diags.iter().all(|d| d.rule == "enforce-plural-rules"));
        assert!(
            diags
                .iter()
                .any(|d| d.message == r#"Plural rule "zero" is forbidden"#)
        );
        assert!(
            diags
                .iter()
                .any(|d| d.message == r#"Missing plural rule "one""#)
        );
    }

    // ---- no-missing-icu-plural-one-placeholders ----

    #[test]
    fn no_missing_icu_plural_one_placeholders_valid_invalid_and_fix() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_missing_icu_plural_one_placeholders = RuleEntry::error();

        // Valid: uses `#`
        let diags = lint_source(
            r#"intl.formatMessage({ defaultMessage: '{count, plural, one {# item} other {# items}}' })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());

        // Valid: `=1` exact match is allowed
        let diags = lint_source(
            r#"intl.formatMessage({ defaultMessage: '{count, plural, =1 {1 item} other {# items}}' })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());

        // Invalid: `one {1 item}` with autofix
        let src = r#"intl.formatMessage({ defaultMessage: '{count, plural, one {1 item} other {# items}}' })"#;
        let diags = lint_source(src, tsx(), &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "no-missing-icu-plural-one-placeholders");
        let (fixed, count) = apply_fixes(src, &diags);
        assert_eq!(count, 1);
        assert_eq!(
            fixed,
            r#"intl.formatMessage({ defaultMessage: "{count, plural, one {# item} other {# items}}" })"#
        );

        // Invalid without an autofix: `#` is plain text inside a nested select
        let src = r#"intl.formatMessage({ defaultMessage: '{count, plural, one {{gender, select, male {1 man} other {<b>1</b> person}}} other {# people}}' })"#;
        let diags = lint_source(src, tsx(), &cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(apply_fixes(src, &diags).1, 0);

        // Only the `1` outside of the nested select is fixed
        let src = r#"intl.formatMessage({ defaultMessage: '{count, plural, one {1 item {more, select, yes {and 1 box} other {}}} other {# items}}' })"#;
        let (fixed, count) = apply_fixes(src, &lint_source(src, tsx(), &cfg));
        assert_eq!(count, 1);
        assert_eq!(
            fixed,
            r#"intl.formatMessage({ defaultMessage: "{count, plural, one {# item {more, select, yes {and 1 box} other {}}} other {# items}}" })"#
        );
    }

    // ---- prefer-pound-in-plural ----

    #[test]
    fn prefer_pound_in_plural_valid_cases() {
        let mut cfg = LintConfig::default();
        cfg.rules.prefer_pound_in_plural = RuleEntry::error();

        // Already uses `#`
        let diags = lint_source(
            r#"defineMessage({ defaultMessage: 'I have {count, plural, one {an apple} other {# apples}}.' })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());

        // Number with style option should be ignored
        let diags = lint_source(
            r#"defineMessage({ defaultMessage: 'I have {count, number, integer} {count, plural, one {apple} other {apples}}.' })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());

        // Nested plural should not replace outer arg inside inner plural
        let diags = lint_source(
            r#"defineMessage({ defaultMessage: '{a, plural, one {{b, plural, one {1} other {#}}} other {{b, plural, one {{a} and 1} other {{a} and #}}}}' })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());

        // With an offset, `#` is not the argument value
        for message in [
            "{count, plural, offset:1 one {{count} guests} other {{count} guests}}",
            "{count} {count, plural, offset:1 one {guest} other {guests}}",
            "{count}{count, plural, offset:1 one {st} other {th}}",
        ] {
            let src = format!("defineMessage({{ defaultMessage: '{message}' }})");
            assert!(lint_source(&src, tsx(), &cfg).is_empty(), "{message}");
        }

        // Inside a nested select, `#` is plain text
        let diags = lint_source(
            r#"defineMessage({ defaultMessage: '{count, plural, one {# man} other {{gender, select, male {{count} men} other {<b>{count}</b> people}}}}' })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());
    }

    #[test]
    fn prefer_pound_in_plural_invalid_and_autofix() {
        let mut cfg = LintConfig::default();
        cfg.rules.prefer_pound_in_plural = RuleEntry::error();

        // Case 1: `{count} {count, plural, ...}` -> `{count, plural, one {# apple} other {# apples}}`
        let src1 = r#"defineMessage({ defaultMessage: 'I have {count} {count, plural, one {apple} other {apples}}.' })"#;
        let diags1 = lint_source(src1, tsx(), &cfg);
        assert_eq!(diags1.len(), 1);
        assert_eq!(diags1[0].rule, "prefer-pound-in-plural");
        let (fixed1, n1) = apply_fixes(src1, &diags1);
        assert_eq!(n1, 1);
        assert_eq!(
            fixed1,
            r#"defineMessage({ defaultMessage: "I have {count, plural, one {# apple} other {# apples}}." })"#
        );

        // Case 2: `{count}{count, plural, ...}` (no space)
        let src2 =
            r#"defineMessage({ defaultMessage: '{count}{count, plural, one {st} other {th}}' })"#;
        let diags2 = lint_source(src2, tsx(), &cfg);
        assert_eq!(diags2.len(), 1);
        let (fixed2, n2) = apply_fixes(src2, &diags2);
        assert_eq!(n2, 1);
        assert_eq!(
            fixed2,
            r#"defineMessage({ defaultMessage: "{count, plural, one {#st} other {#th}}" })"#
        );

        // Case 3: `{count, plural, one {{count} apple} other {{count, number} apples}}`
        let src3 = r#"defineMessage({ defaultMessage: 'I have {count, plural, one {{count} apple} other {{count, number} apples}}.' })"#;
        let diags3 = lint_source(src3, tsx(), &cfg);
        assert_eq!(diags3.len(), 1);
        let (fixed3, n3) = apply_fixes(src3, &diags3);
        assert_eq!(n3, 1);
        assert_eq!(
            fixed3,
            r#"defineMessage({ defaultMessage: "I have {count, plural, one {# apple} other {# apples}}." })"#
        );

        // Case 4: Unicode characters before plural (verify char-offset to byte-offset mapping)
        let src4 = r#"defineMessage({ defaultMessage: 'Café {count} {count, plural, one {tasse} other {tasses}}' })"#;
        let diags4 = lint_source(src4, tsx(), &cfg);
        assert_eq!(diags4.len(), 1);
        let (fixed4, n4) = apply_fixes(src4, &diags4);
        assert_eq!(n4, 1);
        assert_eq!(
            fixed4,
            r#"defineMessage({ defaultMessage: "Café {count, plural, one {# tasse} other {# tasses}}" })"#
        );
    }

    // ---- prefer-full-sentence ----

    #[test]
    fn prefer_full_sentence_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.prefer_full_sentence = RuleEntry::error();

        // Valid full sentence
        let diags = lint_source(
            r#"defineMessage({ defaultMessage: 'Hello {name}!' })"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());

        // Valid whitespace-only edge case
        let diags = lint_source(r#"defineMessage({ defaultMessage: '   ' })"#, tsx(), &cfg);
        assert!(diags.is_empty());

        // Valid ordinal pound affix (`#st`)
        let diags = lint_source(
            r#"defineMessage({ defaultMessage: '{n, selectordinal, one {#st} other {#th}}' })"#,
            tsx(),
            &cfg,
        );
        assert!(
            diags.is_empty(),
            "expected ordinal #st valid, got {diags:?}"
        );

        // Invalid: leading + trailing whitespace
        let diags = lint_source(
            r#"defineMessage({ defaultMessage: ' Hello world ' })"#,
            tsx(),
            &cfg,
        );
        assert_eq!(diags.len(), 2);
        assert!(diags.iter().all(|d| d.rule == "prefer-full-sentence"));
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("leading whitespace"))
        );
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("trailing whitespace"))
        );

        // Invalid: placeholder adjacent to word
        let diags = lint_source(
            r#"defineMessage({ defaultMessage: 'Hello{name}' })"#,
            tsx(),
            &cfg,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "prefer-full-sentence");
        assert!(
            diags[0]
                .message
                .contains("Unexpected word next to a placeholder")
        );
    }

    // ---- prefer-formatted-message ----

    #[test]
    fn prefer_formatted_message_valid_and_invalid() {
        let mut cfg = LintConfig::default();
        cfg.rules.prefer_formatted_message = RuleEntry::error();

        // Valid: FormattedMessage component
        let diags = lint_source(
            r#"<div><FormattedMessage defaultMessage="test" /></div>"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());

        // Valid: inside JSX attribute (not JSX children)
        let diags = lint_source(
            r#"<img src="/a.png" alt={intl.formatMessage({ defaultMessage: 'test' })} />"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty(), "expected attr valid, got {diags:?}");

        // Valid: non-object descriptor argument
        let diags = lint_source(r#"<div>{formatMessage(someVariable)}</div>"#, tsx(), &cfg);
        assert!(diags.is_empty());

        // Valid: outside JSX
        let diags = lint_source(
            r#"const s = intl.formatMessage({ defaultMessage: 'test' });"#,
            tsx(),
            &cfg,
        );
        assert!(diags.is_empty());

        // Invalid: intl.formatMessage in JSX children
        let diags = lint_source(
            r#"<div>{intl.formatMessage({ defaultMessage: 'test' })}</div>"#,
            tsx(),
            &cfg,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "prefer-formatted-message");

        // Invalid: destructured formatMessage and $t in JSX children
        let diags = lint_source(
            r#"<div>{formatMessage({ defaultMessage: 'a' })}{$t({ defaultMessage: 'b' })}</div>"#,
            tsx(),
            &cfg,
        );
        assert_eq!(diags.len(), 2);
        assert!(diags.iter().all(|d| d.rule == "prefer-formatted-message"));
    }
}
