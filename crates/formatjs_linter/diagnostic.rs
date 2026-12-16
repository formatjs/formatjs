use oxc_data_structures::rope::{Rope, get_line_column};
use oxc_span::Span;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Off,
    Warn,
    Error,
}

impl Severity {
    pub fn is_enabled(self) -> bool {
        !matches!(self, Self::Off)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextEdit {
    pub start: u32,
    pub end: u32,
    pub replacement: String,
}

impl TextEdit {
    pub fn new(span: Span, replacement: impl Into<String>) -> Self {
        Self {
            start: span.start,
            end: span.end,
            replacement: replacement.into(),
        }
    }

    pub fn span(&self) -> Span {
        Span::new(self.start, self.end)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fix {
    pub edits: Vec<TextEdit>,
}

impl Fix {
    pub fn replace(span: Span, replacement: impl Into<String>) -> Self {
        Self {
            edits: vec![TextEdit::new(span, replacement)],
        }
    }

    pub fn delete(span: Span) -> Self {
        Self::replace(span, "")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LintDiagnostic {
    pub rule: &'static str,
    pub severity: Severity,
    pub message: String,
    pub start: u32,
    pub end: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<Fix>,
}

impl LintDiagnostic {
    pub fn new(
        rule: &'static str,
        severity: Severity,
        message: impl Into<String>,
        span: Span,
    ) -> Self {
        Self {
            rule,
            severity,
            message: message.into(),
            start: span.start,
            end: span.end,
            fix: None,
        }
    }

    pub fn with_fix(mut self, fix: Fix) -> Self {
        self.fix = Some(fix);
        self
    }

    pub fn span(&self) -> Span {
        Span::new(self.start, self.end)
    }
}

/// Convert a byte offset in `source` into 1-based `(line, column)`.
pub fn line_col(source: &str, offset: u32) -> (usize, usize) {
    let rope = Rope::from_str(source);
    let mut clamped = (offset as usize).min(source.len());
    while !source.is_char_boundary(clamped) {
        clamped -= 1;
    }
    let (line, col) = get_line_column(&rope, clamped as u32, source);
    (line as usize + 1, col as usize + 1)
}

/// Apply all non-overlapping fixes from `diagnostics` to `source`.
/// Each diagnostic's `Fix` is applied atomically (all edits or none), and
/// zero-width insertions at the same byte offset conflict with one another
/// (so multi-pass fixers handle them cleanly on subsequent passes).
/// Returns `(updated_source, applied_fix_count)`.
pub fn apply_fixes(source: &str, diagnostics: &[LintDiagnostic]) -> (String, usize) {
    let len = source.len() as u32;
    let mut selected: Vec<&TextEdit> = Vec::new();
    let mut applied_fixes = 0usize;

    for diag in diagnostics {
        let Some(fix) = diag.fix.as_ref() else {
            continue;
        };
        if fix.edits.is_empty() {
            continue;
        }
        let mut fix_edits: Vec<&TextEdit> = fix.edits.iter().collect();
        fix_edits.sort_by_key(|e| (e.start, e.end));
        let valid = fix_edits.iter().enumerate().all(|(i, e)| {
            e.start <= e.end
                && e.end <= len
                && source.is_char_boundary(e.start as usize)
                && source.is_char_boundary(e.end as usize)
                && (i == 0 || !edits_conflict(fix_edits[i - 1], e))
        });
        if !valid {
            continue;
        }
        if fix_edits
            .iter()
            .any(|e| selected.iter().any(|s| edits_conflict(s, e)))
        {
            continue;
        }
        selected.extend(fix_edits);
        applied_fixes += 1;
    }

    if selected.is_empty() {
        return (source.to_string(), 0);
    }

    selected.sort_by_key(|e| (e.start, e.end));

    let mut out = String::with_capacity(source.len());
    let mut cursor = 0usize;
    for edit in &selected {
        out.push_str(&source[cursor..edit.start as usize]);
        out.push_str(&edit.replacement);
        cursor = edit.end as usize;
    }
    out.push_str(&source[cursor..]);
    (out, applied_fixes)
}

fn edits_conflict(a: &TextEdit, b: &TextEdit) -> bool {
    if a.start == a.end && b.start == b.end {
        a.start == b.start
    } else if a.start == a.end {
        a.start > b.start && a.start < b.end
    } else if b.start == b.end {
        b.start > a.start && b.start < a.end
    } else {
        a.start < b.end && b.start < a.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_fixes_non_overlapping() {
        let src = "hello  world   foo";
        let d1 = LintDiagnostic::new("r", Severity::Error, "m", Span::new(5, 7))
            .with_fix(Fix::replace(Span::new(5, 7), " "));
        let d2 = LintDiagnostic::new("r", Severity::Error, "m", Span::new(12, 15))
            .with_fix(Fix::replace(Span::new(12, 15), " "));
        let (out, n) = apply_fixes(src, &[d2, d1]);
        assert_eq!(out, "hello world foo");
        assert_eq!(n, 2);
    }

    #[test]
    fn line_col_basic() {
        let src = "abc\ndef\nghi";
        assert_eq!(line_col(src, 0), (1, 1));
        assert_eq!(line_col(src, 4), (2, 1));
        assert_eq!(line_col(src, 6), (2, 3));
    }
}
