use crate::diagnostic::{Fix, LintDiagnostic, Severity, line_col};
use oxc_ast::Comment;
use oxc_span::Span;
use std::collections::{HashMap, HashSet};

/// Rule identifier emitted for unused `formatjs-disable*` directives.
pub const UNUSED_DISABLE_DIRECTIVE_RULE: &str = "unused-disable-directive";

/// Parsed inline disable directives (`formatjs-disable*`, `oxlint-disable*`, `eslint-disable*`).
#[derive(Debug, Default)]
pub struct DisableDirectives {
    /// 1-based line -> list of `disable-line` entries on that line.
    line_disables: HashMap<usize, Vec<LineDisableEntry>>,
    /// Block ranges (from `disable-next-line` and `disable`/`enable` blocks).
    block_disables: Vec<BlockDisableEntry>,
    /// Tracked `formatjs-disable*` directives for unused-directive reporting.
    tracked: Vec<TrackedDirective>,
}

#[derive(Debug, Clone)]
struct LineDisableEntry {
    filter: RuleFilter,
    tracked_idx: Option<usize>,
}

#[derive(Debug, Clone)]
struct BlockDisableEntry {
    start: u32,
    end: u32,
    filter: RuleFilter,
    tracked_idx: Option<usize>,
}

#[derive(Debug, Clone)]
struct TrackedDirective {
    span: Span,
    kind: DirectiveKind,
    is_block_comment: bool,
    rules: TrackedRules,
}

#[derive(Debug, Clone)]
enum TrackedRules {
    All { used: bool },
    Rules(Vec<(String, bool)>),
}

#[derive(Debug, Clone)]
enum ParsedRules {
    All,
    Rules(Vec<String>),
}

#[derive(Debug, Clone)]
enum RuleFilter {
    All,
    Rules(HashSet<String>),
}

impl RuleFilter {
    fn from_parsed(parsed: &ParsedRules) -> Self {
        match parsed {
            ParsedRules::All => Self::All,
            ParsedRules::Rules(rules) => Self::Rules(rules.iter().cloned().collect()),
        }
    }

    fn matches(&self, rule: &str) -> bool {
        match self {
            Self::All => true,
            Self::Rules(set) => set.contains(rule),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DirectiveOrigin {
    FormatJs,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DirectiveKind {
    DisableNextLine,
    DisableLine,
    DisableBlock,
    EnableBlock,
}

impl DirectiveKind {
    fn formatjs_name(self) -> &'static str {
        match self {
            Self::DisableNextLine => "formatjs-disable-next-line",
            Self::DisableLine => "formatjs-disable-line",
            Self::DisableBlock => "formatjs-disable",
            Self::EnableBlock => "formatjs-enable",
        }
    }
}

impl DisableDirectives {
    pub fn from_comments(source: &str, comments: &[Comment]) -> Self {
        let mut directives = Self::default();
        let mut open_all: Option<(u32, Option<usize>)> = None;
        let mut open_rules: HashMap<String, (u32, Option<usize>)> = HashMap::new();

        for comment in comments {
            let start = comment.content_span().start as usize;
            let end = comment.content_span().end as usize;
            let Some(raw_text) = source.get(start..end) else {
                continue;
            };
            let Some((origin, kind, parsed_rules)) = parse_directive(raw_text) else {
                continue;
            };

            let tracked_idx =
                if origin == DirectiveOrigin::FormatJs && kind != DirectiveKind::EnableBlock {
                    let tracked_rules = match &parsed_rules {
                        ParsedRules::All => TrackedRules::All { used: false },
                        ParsedRules::Rules(rules) => {
                            TrackedRules::Rules(rules.iter().map(|r| (r.clone(), false)).collect())
                        }
                    };
                    let idx = directives.tracked.len();
                    directives.tracked.push(TrackedDirective {
                        span: comment.span,
                        kind,
                        is_block_comment: comment.is_block(),
                        rules: tracked_rules,
                    });
                    Some(idx)
                } else {
                    None
                };

            let filter = RuleFilter::from_parsed(&parsed_rules);

            match kind {
                DirectiveKind::DisableNextLine => {
                    // Match `oxc_linter` semantics: suppress diagnostics starting after the
                    // comment through the end of the next line. This also handles Prettier-
                    // formatted JSX comments like `{/* formatjs-disable-next-line ... */}#`.
                    let range_end = next_line_end_offset(source, comment.span.end);
                    directives.block_disables.push(BlockDisableEntry {
                        start: comment.span.end,
                        end: range_end,
                        filter,
                        tracked_idx,
                    });
                }
                DirectiveKind::DisableLine => {
                    let (start_line, _) = line_col(source, comment.span.start);
                    directives
                        .line_disables
                        .entry(start_line)
                        .or_default()
                        .push(LineDisableEntry {
                            filter,
                            tracked_idx,
                        });
                }
                DirectiveKind::DisableBlock => {
                    let pos = comment.span.end;
                    match parsed_rules {
                        ParsedRules::All => {
                            if open_all.is_none() {
                                open_all = Some((pos, tracked_idx));
                            }
                        }
                        ParsedRules::Rules(rules) => {
                            for rule in rules {
                                open_rules.entry(rule).or_insert((pos, tracked_idx));
                            }
                        }
                    }
                }
                DirectiveKind::EnableBlock => {
                    let pos = comment.span.start;
                    match parsed_rules {
                        ParsedRules::All => {
                            if let Some((s, tidx)) = open_all.take() {
                                directives.block_disables.push(BlockDisableEntry {
                                    start: s,
                                    end: pos,
                                    filter: RuleFilter::All,
                                    tracked_idx: tidx,
                                });
                            }
                            for (rule, (s, tidx)) in open_rules.drain() {
                                let mut set = HashSet::new();
                                set.insert(rule);
                                directives.block_disables.push(BlockDisableEntry {
                                    start: s,
                                    end: pos,
                                    filter: RuleFilter::Rules(set),
                                    tracked_idx: tidx,
                                });
                            }
                        }
                        ParsedRules::Rules(rules) => {
                            for rule in rules {
                                if let Some((s, tidx)) = open_rules.remove(&rule) {
                                    let mut set = HashSet::new();
                                    set.insert(rule);
                                    directives.block_disables.push(BlockDisableEntry {
                                        start: s,
                                        end: pos,
                                        filter: RuleFilter::Rules(set),
                                        tracked_idx: tidx,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        let eof = source.len() as u32;
        if let Some((s, tidx)) = open_all {
            directives.block_disables.push(BlockDisableEntry {
                start: s,
                end: eof,
                filter: RuleFilter::All,
                tracked_idx: tidx,
            });
        }
        for (rule, (s, tidx)) in open_rules {
            let mut set = HashSet::new();
            set.insert(rule);
            directives.block_disables.push(BlockDisableEntry {
                start: s,
                end: eof,
                filter: RuleFilter::Rules(set),
                tracked_idx: tidx,
            });
        }

        directives
    }

    pub fn is_disabled(&self, source: &str, start: u32, end: u32, rule: &str) -> bool {
        if !self.line_disables.is_empty() {
            let (start_line, _) = line_col(source, start);
            let (end_line, _) = line_col(source, end.max(start));
            for line in start_line..=end_line {
                if let Some(entries) = self.line_disables.get(&line)
                    && entries.iter().any(|e| e.filter.matches(rule))
                {
                    return true;
                }
            }
        }
        for entry in &self.block_disables {
            if start >= entry.start && start <= entry.end && entry.filter.matches(rule) {
                return true;
            }
        }
        false
    }

    /// Check whether a diagnostic is suppressed by an active directive, and if so,
    /// mark the matching `formatjs-disable*` directive (or specific rule) as used.
    pub fn check_and_mark_disabled(
        &mut self,
        source: &str,
        start: u32,
        end: u32,
        rule: &str,
    ) -> bool {
        if !self.line_disables.is_empty() {
            let (start_line, _) = line_col(source, start);
            let (end_line, _) = line_col(source, end.max(start));
            for line in start_line..=end_line {
                if let Some(entries) = self.line_disables.get(&line)
                    && let Some(entry) = entries.iter().find(|e| e.filter.matches(rule))
                {
                    let tracked_idx = entry.tracked_idx;
                    if let Some(idx) = tracked_idx {
                        self.mark_used(idx, rule);
                    }
                    return true;
                }
            }
        }
        if let Some(entry) = self
            .block_disables
            .iter()
            .find(|e| start >= e.start && start <= e.end && e.filter.matches(rule))
        {
            let tracked_idx = entry.tracked_idx;
            if let Some(idx) = tracked_idx {
                self.mark_used(idx, rule);
            }
            return true;
        }
        false
    }

    fn mark_used(&mut self, tracked_idx: usize, rule: &str) {
        if let Some(td) = self.tracked.get_mut(tracked_idx) {
            match &mut td.rules {
                TrackedRules::All { used } => *used = true,
                TrackedRules::Rules(rules) => {
                    for (name, used) in rules {
                        if name == rule {
                            *used = true;
                        }
                    }
                }
            }
        }
    }

    /// Produce diagnostics for any `formatjs-disable*` directives (or individual rules
    /// inside multi-rule directives) that did not suppress any diagnostic.
    pub fn unused_diagnostics(
        &self,
        source: &str,
        severity: Severity,
        jsx_empty_expr_spans: &[Span],
    ) -> Vec<LintDiagnostic> {
        if !severity.is_enabled() || self.tracked.is_empty() {
            return Vec::new();
        }

        let mut out = Vec::new();
        for td in &self.tracked {
            match &td.rules {
                TrackedRules::All { used } => {
                    if !*used {
                        let msg = format!(
                            "Unused {} directive (no problems were reported).",
                            td.kind.formatjs_name()
                        );
                        let mut diag = LintDiagnostic::new(
                            UNUSED_DISABLE_DIRECTIVE_RULE,
                            severity,
                            msg,
                            td.span,
                        );
                        if let Some(fix) = compute_removal_fix(
                            source,
                            td.span,
                            td.is_block_comment,
                            jsx_empty_expr_spans,
                        ) {
                            diag = diag.with_fix(fix);
                        }
                        out.push(diag);
                    }
                }
                TrackedRules::Rules(rules) => {
                    let unused_rules: Vec<&str> = rules
                        .iter()
                        .filter(|(_, used)| !*used)
                        .map(|(r, _)| r.as_str())
                        .collect();
                    if unused_rules.is_empty() {
                        continue;
                    }
                    if unused_rules.len() == rules.len() {
                        let rule_list = unused_rules
                            .iter()
                            .map(|r| format!("'formatjs/{r}'"))
                            .collect::<Vec<_>>()
                            .join(", ");
                        let msg = format!(
                            "Unused {} directive (no problems were reported from {rule_list}).",
                            td.kind.formatjs_name()
                        );
                        let mut diag = LintDiagnostic::new(
                            UNUSED_DISABLE_DIRECTIVE_RULE,
                            severity,
                            msg,
                            td.span,
                        );
                        if let Some(fix) = compute_removal_fix(
                            source,
                            td.span,
                            td.is_block_comment,
                            jsx_empty_expr_spans,
                        ) {
                            diag = diag.with_fix(fix);
                        }
                        out.push(diag);
                    } else {
                        for unused_rule in unused_rules {
                            let msg = format!(
                                "Unused {} directive (no problems were reported from 'formatjs/{unused_rule}').",
                                td.kind.formatjs_name()
                            );
                            out.push(LintDiagnostic::new(
                                UNUSED_DISABLE_DIRECTIVE_RULE,
                                severity,
                                msg,
                                td.span,
                            ));
                        }
                    }
                }
            }
        }
        out
    }
}

/// Compute a syntax-preserving `Fix` that removes an unused disable directive comment.
/// Returns `None` if removing the comment could break syntax (e.g., an inline block
/// comment surrounded by non-whitespace code on both sides).
fn compute_removal_fix(
    source: &str,
    comment_span: Span,
    is_block_comment: bool,
    jsx_empty_expr_spans: &[Span],
) -> Option<Fix> {
    let c_start = comment_span.start as usize;
    let c_end = comment_span.end as usize;
    if c_start > c_end
        || c_end > source.len()
        || !source.is_char_boundary(c_start)
        || !source.is_char_boundary(c_end)
    {
        return None;
    }

    // If this block comment is the sole content inside a JSX `{/* ... */}` expression
    // container, remove the entire `{ ... }` container rather than leaving invalid `{}`.
    let jsx_container = if is_block_comment {
        jsx_empty_expr_spans.iter().copied().find(|ec| {
            let ec_start = ec.start as usize;
            let ec_end = ec.end as usize;
            ec_start < c_start
                && c_end < ec_end
                && ec_end <= source.len()
                && source
                    .get(ec_start..ec_end)
                    .is_some_and(|s| s.starts_with('{') && s.ends_with('}'))
                && source
                    .get((ec_start + 1)..c_start)
                    .is_some_and(|s| s.chars().all(char::is_whitespace))
                && source
                    .get(c_end..(ec_end - 1))
                    .is_some_and(|s| s.chars().all(char::is_whitespace))
        })
    } else {
        None
    };

    let target = jsx_container.unwrap_or(comment_span);
    let t_start = target.start as usize;
    let t_end = target.end as usize;
    let bytes = source.as_bytes();

    let mut line_start = t_start;
    while line_start > 0 && bytes[line_start - 1] != b'\n' {
        line_start -= 1;
    }

    let mut line_end = t_end;
    while line_end < bytes.len() && bytes[line_end] != b'\n' {
        line_end += 1;
    }
    let line_end_with_newline = if line_end < bytes.len() {
        line_end + 1
    } else {
        line_end
    };

    let before = &source[line_start..t_start];
    let after = &source[t_end..line_end];
    let before_only_ws = before.bytes().all(|b| matches!(b, b' ' | b'\t'));
    let after_only_ws = after.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\r'));

    if before_only_ws && after_only_ws {
        return Some(Fix::delete(Span::new(
            line_start as u32,
            line_end_with_newline as u32,
        )));
    }

    if jsx_container.is_some() {
        return Some(Fix::delete(target));
    }

    if after_only_ws {
        let trim_start = line_start + before.trim_end_matches([' ', '\t']).len();
        return Some(Fix::delete(Span::new(trim_start as u32, target.end)));
    }

    None
}

fn next_line_end_offset(source: &str, from: u32) -> u32 {
    let bytes = source.as_bytes();
    let mut i = (from as usize).min(bytes.len());
    // Skip to end of the current line (past the first '\n').
    while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
    }
    if i < bytes.len() {
        i += 1; // consume '\n'
    }
    // Skip to end of the next line.
    while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
    }
    i as u32
}

fn parse_directive(raw: &str) -> Option<(DirectiveOrigin, DirectiveKind, ParsedRules)> {
    let trimmed = raw.trim();
    const PREFIXES: &[(&str, DirectiveOrigin, DirectiveKind)] = &[
        (
            "formatjs-disable-next-line",
            DirectiveOrigin::FormatJs,
            DirectiveKind::DisableNextLine,
        ),
        (
            "oxlint-disable-next-line",
            DirectiveOrigin::Other,
            DirectiveKind::DisableNextLine,
        ),
        (
            "eslint-disable-next-line",
            DirectiveOrigin::Other,
            DirectiveKind::DisableNextLine,
        ),
        (
            "formatjs-disable-line",
            DirectiveOrigin::FormatJs,
            DirectiveKind::DisableLine,
        ),
        (
            "oxlint-disable-line",
            DirectiveOrigin::Other,
            DirectiveKind::DisableLine,
        ),
        (
            "eslint-disable-line",
            DirectiveOrigin::Other,
            DirectiveKind::DisableLine,
        ),
        (
            "formatjs-disable",
            DirectiveOrigin::FormatJs,
            DirectiveKind::DisableBlock,
        ),
        (
            "oxlint-disable",
            DirectiveOrigin::Other,
            DirectiveKind::DisableBlock,
        ),
        (
            "eslint-disable",
            DirectiveOrigin::Other,
            DirectiveKind::DisableBlock,
        ),
        (
            "formatjs-enable",
            DirectiveOrigin::FormatJs,
            DirectiveKind::EnableBlock,
        ),
        (
            "oxlint-enable",
            DirectiveOrigin::Other,
            DirectiveKind::EnableBlock,
        ),
        (
            "eslint-enable",
            DirectiveOrigin::Other,
            DirectiveKind::EnableBlock,
        ),
    ];

    let (origin, kind, rest) = PREFIXES.iter().find_map(|&(prefix, origin, kind)| {
        let rest = trimmed.strip_prefix(prefix)?;
        if rest.is_empty() || rest.starts_with(char::is_whitespace) {
            Some((origin, kind, rest))
        } else {
            None
        }
    })?;

    // Strip optional `-- description` suffix (ESLint/oxlint convention).
    let rules_part = match rest.find(" --") {
        Some(idx) => &rest[..idx],
        None => rest.strip_prefix("--").map(|_| "").unwrap_or(rest),
    }
    .trim();

    if rules_part.is_empty() {
        return Some((origin, kind, ParsedRules::All));
    }

    let mut rules = Vec::new();
    for token in rules_part.split(|c: char| c == ',' || c.is_whitespace()) {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        let rule_name = if let Some(stripped) = token.strip_prefix("formatjs/") {
            stripped
        } else if !token.contains('/') {
            // Bare rule name (e.g. `formatjs-disable-next-line enforce-id`).
            token
        } else {
            continue;
        };
        if !rules.iter().any(|r: &String| r == rule_name) {
            rules.push(rule_name.to_string());
        }
    }

    if rules.is_empty() {
        // Directive explicitly targeted other plugins' rules (e.g. `react/hooks`).
        return None;
    }

    Some((origin, kind, ParsedRules::Rules(rules)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::LintConfig;
    use crate::diagnostic::apply_fixes;
    use crate::visitor::lint_source;
    use oxc_span::SourceType;

    #[test]
    fn honors_oxlint_eslint_and_formatjs_disable_next_line() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_description.severity = crate::diagnostic::Severity::Error;
        let src = r#"
// oxlint-disable-next-line formatjs/enforce-description -- intentional
intl.formatMessage({ defaultMessage: 'One' });
// eslint-disable-next-line formatjs/enforce-description
intl.formatMessage({ defaultMessage: 'Two' });
// formatjs-disable-next-line formatjs/enforce-description
intl.formatMessage({ defaultMessage: 'Three' });
// formatjs-disable-next-line enforce-description
intl.formatMessage({ defaultMessage: 'Four' });
// oxlint-disable-next-line react/hooks
intl.formatMessage({ defaultMessage: 'Five' });
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert_eq!(diags.len(), 1);
        let (line, _) = line_col(src, diags[0].start);
        assert_eq!(line, 11);
    }

    #[test]
    fn honors_block_disable_and_enable() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_description.severity = crate::diagnostic::Severity::Error;
        let src = r#"
/* oxlint-disable formatjs/enforce-description */
intl.formatMessage({ defaultMessage: 'Muted' });
/* oxlint-enable formatjs/enforce-description */
intl.formatMessage({ defaultMessage: 'Active' });
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert_eq!(diags.len(), 1);
        let (line, _) = line_col(src, diags[0].start);
        assert_eq!(line, 5);
    }

    #[test]
    fn honors_jsx_disable_next_line() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_description.severity = crate::diagnostic::Severity::Error;
        let src = r#"
const x = (
  <div>
    {/* formatjs-disable-next-line formatjs/enforce-description */}
    <FormattedMessage defaultMessage="Hello" />
  </div>
);
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert!(diags.is_empty(), "expected 0 diagnostics, got {diags:?}");
    }

    #[test]
    fn honors_jsx_text_disable_next_line_and_same_line_prettier_style() {
        let mut cfg = LintConfig::default();
        cfg.rules.no_literal_string_in_jsx.severity = crate::diagnostic::Severity::Error;
        let src = r#"
const a = (
  <div>
    {/* oxlint-disable-next-line formatjs/no-literal-string-in-jsx */}
    Literal on next line
  </div>
);
const b = (
  <div>
    {/* formatjs-disable-next-line formatjs/no-literal-string-in-jsx */}#123
  </div>
);
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert!(diags.is_empty(), "expected 0 diagnostics, got {diags:?}");
    }

    #[test]
    fn define_message_with_ts_generic_skips_enforce_placeholders() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_placeholders.severity = crate::diagnostic::Severity::Error;
        let src = r#"
const msg = defineMessage<{ readonly count: number | bigint }>({
  defaultMessage: '{count, plural, one {# item} other {# items}}',
});
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert!(diags.is_empty(), "expected 0 diagnostics, got {diags:?}");
    }

    #[test]
    fn prefer_formatted_message_ignores_jsx_attributes() {
        let mut cfg = LintConfig::default();
        cfg.rules.prefer_formatted_message.severity = crate::diagnostic::Severity::Error;
        let src = r#"
const a = <button aria-label={intl.formatMessage({ defaultMessage: 'Save' })} />;
const b = <div>{intl.formatMessage({ defaultMessage: 'Child' })}</div>;
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert_eq!(diags.len(), 1, "expected 1 diagnostic, got {diags:?}");
        let (line, _) = line_col(src, diags[0].start);
        assert_eq!(line, 3);
    }

    #[test]
    fn enforce_message_types_skips_missing_check_for_dynamic_values() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_message_types.severity = crate::diagnostic::Severity::Error;
        let src = r#"
declare const params: { readonly name: string };
intl.formatMessage({ defaultMessage: 'Hello {name}' }, params);
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert!(diags.is_empty(), "expected 0 diagnostics, got {diags:?}");
    }

    #[test]
    fn reports_unused_formatjs_disable_next_line_and_jsx_comment() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_description.severity = Severity::Error;
        let src = r#"
// formatjs-disable-next-line formatjs/enforce-description
intl.formatMessage({ defaultMessage: 'Has desc', description: 'ok' });
const x = (
  <div>
    {/* formatjs-disable-next-line formatjs/enforce-description */}
    <FormattedMessage defaultMessage="Has desc" description="ok" />
  </div>
);
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert_eq!(diags.len(), 2, "got {diags:?}");
        assert!(diags.iter().all(|d| {
            d.rule == UNUSED_DISABLE_DIRECTIVE_RULE
                && d.severity == Severity::Error
                && d.message.contains("formatjs-disable-next-line")
                && d.message.contains("formatjs/enforce-description")
        }));
        assert_eq!(line_col(src, diags[0].start).0, 2);
        assert_eq!(line_col(src, diags[1].start).0, 6);
    }

    #[test]
    fn reports_unused_formatjs_disable_line_used_vs_unused() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_description.severity = Severity::Error;
        let src = r#"
intl.formatMessage({ defaultMessage: 'Missing desc' }); // formatjs-disable-line formatjs/enforce-description
intl.formatMessage({ defaultMessage: 'Has desc', description: 'ok' }); // formatjs-disable-line formatjs/enforce-description
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert_eq!(diags.len(), 1, "got {diags:?}");
        assert_eq!(diags[0].rule, UNUSED_DISABLE_DIRECTIVE_RULE);
        assert_eq!(line_col(src, diags[0].start).0, 3);
        assert!(diags[0].message.contains("formatjs-disable-line"));
    }

    #[test]
    fn reports_unused_formatjs_disable_block_used_vs_unused() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_description.severity = Severity::Error;
        let src = r#"
/* formatjs-disable formatjs/enforce-description */
intl.formatMessage({ defaultMessage: 'Muted' });
/* formatjs-enable formatjs/enforce-description */

/* formatjs-disable formatjs/enforce-description */
intl.formatMessage({ defaultMessage: 'Clean', description: 'ok' });
/* formatjs-enable formatjs/enforce-description */

/* formatjs-disable */
intl.formatMessage({ defaultMessage: 'Also clean', description: 'ok' });
/* formatjs-enable */
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert_eq!(diags.len(), 2, "got {diags:?}");
        assert_eq!(line_col(src, diags[0].start).0, 6);
        assert!(diags[0].message.contains("formatjs-disable"));
        assert!(diags[0].message.contains("formatjs/enforce-description"));
        assert_eq!(line_col(src, diags[1].start).0, 10);
        assert!(diags[1].message.contains("no problems were reported)."));
    }

    #[test]
    fn reports_only_unused_rule_in_multi_rule_directive() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_description.severity = Severity::Error;
        cfg.rules.no_id.severity = Severity::Error;
        let src = r#"
// formatjs-disable-next-line formatjs/enforce-description, formatjs/no-id
intl.formatMessage({ defaultMessage: 'Missing desc only' });
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert_eq!(diags.len(), 1, "got {diags:?}");
        assert_eq!(diags[0].rule, UNUSED_DISABLE_DIRECTIVE_RULE);
        assert!(diags[0].message.contains("formatjs/no-id"));
        assert!(!diags[0].message.contains("formatjs/enforce-description"));
        assert!(diags[0].fix.is_none());
    }

    #[test]
    fn reports_unused_directive_for_rule_disabled_in_config() {
        let cfg = LintConfig::default(); // all rules off, report_unused_disable_directives = Error
        let src = r#"
// formatjs-disable-next-line formatjs/enforce-description
intl.formatMessage({ defaultMessage: 'No rules enabled' });
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert_eq!(diags.len(), 1, "got {diags:?}");
        assert_eq!(diags[0].rule, UNUSED_DISABLE_DIRECTIVE_RULE);
        assert_eq!(diags[0].severity, Severity::Error);
    }

    #[test]
    fn never_reports_unused_eslint_or_oxlint_disable_directives() {
        let cfg = LintConfig::default();
        let src = r#"
// eslint-disable-next-line formatjs/enforce-description
// oxlint-disable-next-line formatjs/enforce-description
// eslint-disable-next-line
// oxlint-disable-next-line
intl.formatMessage({ defaultMessage: 'Clean', description: 'ok' }); // eslint-disable-line
intl.formatMessage({ defaultMessage: 'Clean', description: 'ok' }); // oxlint-disable-line
/* eslint-disable formatjs/enforce-description */
/* oxlint-disable formatjs/enforce-description */
intl.formatMessage({ defaultMessage: 'Clean', description: 'ok' });
/* eslint-enable formatjs/enforce-description */
/* oxlint-enable formatjs/enforce-description */
"#;
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert!(diags.is_empty(), "expected 0 diagnostics, got {diags:?}");
    }

    #[test]
    fn respects_report_unused_disable_directives_severity() {
        let src = r#"
// formatjs-disable-next-line formatjs/enforce-description
intl.formatMessage({ defaultMessage: 'Clean', description: 'ok' });
"#;
        let mut off_cfg = LintConfig::default();
        off_cfg.report_unused_disable_directives = Severity::Off;
        assert!(lint_source(src, SourceType::tsx(), &off_cfg).is_empty());

        let mut warn_cfg = LintConfig::default();
        warn_cfg.report_unused_disable_directives = Severity::Warn;
        let warn_diags = lint_source(src, SourceType::tsx(), &warn_cfg);
        assert_eq!(warn_diags.len(), 1);
        assert_eq!(warn_diags[0].severity, Severity::Warn);

        let err_cfg = LintConfig::default();
        let err_diags = lint_source(src, SourceType::tsx(), &err_cfg);
        assert_eq!(err_diags.len(), 1);
        assert_eq!(err_diags[0].severity, Severity::Error);
    }

    #[test]
    fn autofix_removes_standalone_trailing_and_jsx_unused_directives_safely() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_description.severity = Severity::Error;
        let src = "\
// formatjs-disable-next-line formatjs/enforce-description
intl.formatMessage({ defaultMessage: 'One', description: 'ok' });
intl.formatMessage({ defaultMessage: 'Two', description: 'ok' }); // formatjs-disable-line formatjs/enforce-description
const a = (
  <div>
    {/* formatjs-disable-next-line formatjs/enforce-description */}
    <FormattedMessage defaultMessage=\"Three\" description=\"ok\" />
    {/* formatjs-disable-next-line formatjs/enforce-description */}<span>Four</span>
  </div>
);
const jsObj = {/* formatjs-disable-next-line formatjs/enforce-description */};
";
        let diags = lint_source(src, SourceType::tsx(), &cfg);
        assert_eq!(diags.len(), 5, "got {diags:?}");
        // The JS object literal `{/* ... */};` must NOT get an unsafe fix.
        assert!(diags[4].fix.is_none());

        let (fixed, count) = apply_fixes(src, &diags);
        assert_eq!(count, 4);
        assert_eq!(
            fixed,
            "\
intl.formatMessage({ defaultMessage: 'One', description: 'ok' });
intl.formatMessage({ defaultMessage: 'Two', description: 'ok' });
const a = (
  <div>
    <FormattedMessage defaultMessage=\"Three\" description=\"ok\" />
    <span>Four</span>
  </div>
);
const jsObj = {/* formatjs-disable-next-line formatjs/enforce-description */};
"
        );
    }
}
