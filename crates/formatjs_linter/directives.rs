use crate::diagnostic::line_col;
use oxc_ast::Comment;
use std::collections::{HashMap, HashSet};

/// Parsed inline disable directives (`formatjs-disable*`, `oxlint-disable*`, `eslint-disable*`).
#[derive(Debug, Default)]
pub struct DisableDirectives {
    /// 1-based line -> `None` (all rules disabled) or `Some(set of formatjs rule names)`.
    line_disables: HashMap<usize, RuleFilter>,
    /// Block ranges `(start_offset, end_offset, filter)`.
    block_disables: Vec<(u32, u32, RuleFilter)>,
}

#[derive(Debug, Clone)]
enum RuleFilter {
    All,
    Rules(HashSet<String>),
}

impl RuleFilter {
    fn matches(&self, rule: &str) -> bool {
        match self {
            Self::All => true,
            Self::Rules(set) => set.contains(rule),
        }
    }

    fn merge(&mut self, other: Self) {
        match (&mut *self, other) {
            (Self::All, _) => {}
            (_, Self::All) => *self = Self::All,
            (Self::Rules(existing), Self::Rules(more)) => existing.extend(more),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DirectiveKind {
    DisableNextLine,
    DisableLine,
    DisableBlock,
    EnableBlock,
}

impl DisableDirectives {
    pub fn from_comments(source: &str, comments: &[Comment]) -> Self {
        let mut directives = Self::default();
        let mut open_all: Option<u32> = None;
        let mut open_rules: HashMap<String, u32> = HashMap::new();

        for comment in comments {
            let start = comment.content_span().start as usize;
            let end = comment.content_span().end as usize;
            let Some(raw_text) = source.get(start..end) else {
                continue;
            };
            let Some((kind, filter)) = parse_directive(raw_text) else {
                continue;
            };

            match kind {
                DirectiveKind::DisableNextLine => {
                    // Match `oxc_linter` semantics: suppress diagnostics starting after the
                    // comment through the end of the next line. This also handles Prettier-
                    // formatted JSX comments like `{/* formatjs-disable-next-line ... */}#`.
                    let range_end = next_line_end_offset(source, comment.span.end);
                    directives
                        .block_disables
                        .push((comment.span.end, range_end, filter));
                }
                DirectiveKind::DisableLine => {
                    let (start_line, _) = line_col(source, comment.span.start);
                    directives.add_line(start_line, filter);
                }
                DirectiveKind::DisableBlock => {
                    let pos = comment.span.end;
                    match filter {
                        RuleFilter::All => {
                            if open_all.is_none() {
                                open_all = Some(pos);
                            }
                        }
                        RuleFilter::Rules(rules) => {
                            for rule in rules {
                                open_rules.entry(rule).or_insert(pos);
                            }
                        }
                    }
                }
                DirectiveKind::EnableBlock => {
                    let pos = comment.span.start;
                    match filter {
                        RuleFilter::All => {
                            if let Some(s) = open_all.take() {
                                directives.block_disables.push((s, pos, RuleFilter::All));
                            }
                            for (rule, s) in open_rules.drain() {
                                let mut set = HashSet::new();
                                set.insert(rule);
                                directives
                                    .block_disables
                                    .push((s, pos, RuleFilter::Rules(set)));
                            }
                        }
                        RuleFilter::Rules(rules) => {
                            for rule in rules {
                                if let Some(s) = open_rules.remove(&rule) {
                                    let mut set = HashSet::new();
                                    set.insert(rule);
                                    directives.block_disables.push((
                                        s,
                                        pos,
                                        RuleFilter::Rules(set),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }

        let eof = source.len() as u32;
        if let Some(s) = open_all {
            directives.block_disables.push((s, eof, RuleFilter::All));
        }
        for (rule, s) in open_rules {
            let mut set = HashSet::new();
            set.insert(rule);
            directives
                .block_disables
                .push((s, eof, RuleFilter::Rules(set)));
        }

        directives
    }

    fn add_line(&mut self, line: usize, filter: RuleFilter) {
        self.line_disables
            .entry(line)
            .and_modify(|existing| existing.merge(filter.clone()))
            .or_insert(filter);
    }

    pub fn is_disabled(&self, source: &str, start: u32, end: u32, rule: &str) -> bool {
        if !self.line_disables.is_empty() {
            let (start_line, _) = line_col(source, start);
            let (end_line, _) = line_col(source, end.max(start));
            for line in start_line..=end_line {
                if let Some(filter) = self.line_disables.get(&line)
                    && filter.matches(rule)
                {
                    return true;
                }
            }
        }
        for (block_start, block_end, filter) in &self.block_disables {
            if start >= *block_start && start <= *block_end && filter.matches(rule) {
                return true;
            }
        }
        false
    }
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

fn parse_directive(raw: &str) -> Option<(DirectiveKind, RuleFilter)> {
    let trimmed = raw.trim();
    const PREFIXES: &[(&str, DirectiveKind)] = &[
        ("formatjs-disable-next-line", DirectiveKind::DisableNextLine),
        ("oxlint-disable-next-line", DirectiveKind::DisableNextLine),
        ("eslint-disable-next-line", DirectiveKind::DisableNextLine),
        ("formatjs-disable-line", DirectiveKind::DisableLine),
        ("oxlint-disable-line", DirectiveKind::DisableLine),
        ("eslint-disable-line", DirectiveKind::DisableLine),
        ("formatjs-disable", DirectiveKind::DisableBlock),
        ("oxlint-disable", DirectiveKind::DisableBlock),
        ("eslint-disable", DirectiveKind::DisableBlock),
        ("formatjs-enable", DirectiveKind::EnableBlock),
        ("oxlint-enable", DirectiveKind::EnableBlock),
        ("eslint-enable", DirectiveKind::EnableBlock),
    ];

    let (kind, rest) = PREFIXES.iter().find_map(|&(prefix, kind)| {
        let rest = trimmed.strip_prefix(prefix)?;
        if rest.is_empty() || rest.starts_with(char::is_whitespace) {
            Some((kind, rest))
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
        return Some((kind, RuleFilter::All));
    }

    let mut rules = HashSet::new();
    for token in rules_part.split(|c: char| c == ',' || c.is_whitespace()) {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        if let Some(stripped) = token.strip_prefix("formatjs/") {
            rules.insert(stripped.to_string());
        } else if !token.contains('/') {
            // Bare rule name (e.g. `formatjs-disable-next-line enforce-id`).
            rules.insert(token.to_string());
        }
    }

    if rules.is_empty() {
        // Directive explicitly targeted other plugins' rules (e.g. `react/hooks`).
        return None;
    }

    Some((kind, RuleFilter::Rules(rules)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::LintConfig;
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
}
