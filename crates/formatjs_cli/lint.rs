use anyhow::{Context, Result, bail};
pub use formatjs_linter::Severity;
use formatjs_linter::{
    ALL_RULE_NAMES, LintConfig, LintDiagnostic, TypeProject, apply_fixes, find_nearest_config,
    find_nearest_tsconfig, line_col, lint_source_with_types,
};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::extract::extract_base_dir;
use crate::extractor::determine_source_type;

const MAX_FIX_PASSES: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LintPreset {
    #[default]
    Recommended,
    Strict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LintOutputFormat {
    #[default]
    Text,
    Json,
}

#[derive(Debug, Clone, Default)]
pub struct LintOptions {
    pub files: Vec<String>,
    pub preset: LintPreset,
    pub config: Option<PathBuf>,
    pub tsconfig: Option<PathBuf>,
    pub no_type_aware: bool,
    pub fix: bool,
    pub format: LintOutputFormat,
    pub ignore: Vec<String>,
    pub additional_component_names: Vec<String>,
    pub additional_function_names: Vec<String>,
    pub ignore_tag: bool,
    pub list_rules: bool,
    pub report_unused_disable_directives: Option<Severity>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormattedDiagnostic {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub severity: Severity,
    pub rule: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintRunResult {
    pub output: String,
    pub diagnostics: Vec<FormattedDiagnostic>,
    pub error_count: usize,
    pub warning_count: usize,
    pub fixed_files: usize,
}

/// Run the FormatJS linter on the given files/globs/directories, print results to stdout,
/// and return `Err` (exit code 1) if any `Severity::Error` diagnostics remain.
pub fn lint(options: &LintOptions) -> Result<()> {
    let result = lint_to_output(options)?;
    if !result.output.is_empty() {
        let mut stdout = io::stdout();
        stdout
            .write_all(result.output.as_bytes())
            .context("Failed to write lint output to stdout")?;
        if !result.output.ends_with('\n') {
            stdout
                .write_all(b"\n")
                .context("Failed to write trailing newline to stdout")?;
        }
    }

    if result.error_count > 0 {
        bail!(
            "FormatJS lint failed with {} error(s) and {} warning(s)",
            result.error_count,
            result.warning_count
        );
    }

    Ok(())
}

/// Run the FormatJS linter and return formatted output plus structured diagnostics.
pub fn lint_to_output(options: &LintOptions) -> Result<LintRunResult> {
    if options.list_rules {
        let output = match options.format {
            LintOutputFormat::Text => ALL_RULE_NAMES.join("\n"),
            LintOutputFormat::Json => serde_json::to_string_pretty(ALL_RULE_NAMES)
                .context("Failed to serialize rule names JSON")?,
        };
        return Ok(LintRunResult {
            output,
            diagnostics: Vec::new(),
            error_count: 0,
            warning_count: 0,
            fixed_files: 0,
        });
    }

    let files = resolve_lint_files(&options.files, &options.ignore)?;
    let config_path = resolve_config_path(options, &files);
    let config = build_lint_config(options, config_path.as_deref())?;
    let config_root = resolve_config_root(config_path.as_deref());
    let type_project = load_type_project(options, &files, &config_root)?;

    let per_file: Vec<(Vec<FormattedDiagnostic>, bool)> = files
        .par_iter()
        .map(|path| {
            lint_single_file(
                path,
                &config_root,
                &config,
                type_project.as_ref(),
                options.fix,
            )
        })
        .collect::<Result<Vec<_>>>()?;

    let mut diagnostics = Vec::new();
    let mut fixed_files = 0usize;
    for (file_diags, was_fixed) in per_file {
        if was_fixed {
            fixed_files += 1;
        }
        diagnostics.extend(file_diags);
    }

    let error_count = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warning_count = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warn)
        .count();

    let output = format_diagnostics(&diagnostics, options.format)?;

    Ok(LintRunResult {
        output,
        diagnostics,
        error_count,
        warning_count,
        fixed_files,
    })
}

fn resolve_config_path(options: &LintOptions, files: &[PathBuf]) -> Option<PathBuf> {
    if let Some(path) = &options.config {
        return Some(path.clone());
    }
    let start_dir = common_parent_dir(files)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    find_nearest_config(&start_dir)
}

fn build_lint_config(options: &LintOptions, config_path: Option<&Path>) -> Result<LintConfig> {
    let mut config = if let Some(config_path) = config_path {
        let raw = fs::read_to_string(config_path)
            .with_context(|| format!("Failed to read lint config {}", config_path.display()))?;
        LintConfig::from_oxlintrc_json(&raw)
            .with_context(|| format!("Failed to parse lint config {}", config_path.display()))?
    } else {
        match options.preset {
            LintPreset::Recommended => LintConfig::recommended(),
            LintPreset::Strict => LintConfig::strict(),
        }
    };

    for name in &options.additional_component_names {
        if !config
            .settings
            .additional_component_names
            .iter()
            .any(|existing| existing == name)
        {
            config
                .settings
                .additional_component_names
                .push(name.clone());
        }
    }
    for name in &options.additional_function_names {
        if !config
            .settings
            .additional_function_names
            .iter()
            .any(|existing| existing == name)
        {
            config.settings.additional_function_names.push(name.clone());
        }
    }
    if options.ignore_tag {
        config.settings.ignore_tag = true;
    }
    if let Some(sev) = options.report_unused_disable_directives {
        config.report_unused_disable_directives = sev;
    }

    Ok(config)
}

fn is_supported_lint_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext,
                "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "mts" | "cts"
            )
        })
}

fn should_ignore(path: &Path, patterns: &[String]) -> bool {
    if patterns.is_empty() {
        return false;
    }
    let path_str = path.to_string_lossy();
    patterns
        .iter()
        .any(|pattern| fast_glob::glob_match(pattern, path_str.as_ref()))
}

fn is_skipped_dir(entry: &walkdir::DirEntry) -> bool {
    entry.depth() > 0
        && entry.file_type().is_dir()
        && entry
            .file_name()
            .to_str()
            .is_some_and(|name| matches!(name, "node_modules" | ".git"))
}

fn resolve_lint_files(patterns: &[String], ignore: &[String]) -> Result<Vec<PathBuf>> {
    let mut matched = BTreeSet::new();

    for pattern in patterns {
        let is_glob = pattern.contains(|c| matches!(c, '*' | '?' | '[' | '{'));
        let path = Path::new(pattern);

        if !is_glob {
            let meta = fs::metadata(path)
                .with_context(|| format!("Failed to access input path {}", path.display()))?;
            if meta.is_file() {
                if !should_ignore(path, ignore) && is_supported_lint_file(path) {
                    matched.insert(path.to_path_buf());
                }
                continue;
            }
            if meta.is_dir() {
                for entry in WalkDir::new(path)
                    .follow_links(true)
                    .into_iter()
                    .filter_entry(|e| !is_skipped_dir(e))
                {
                    let entry = entry.with_context(|| {
                        format!("Failed to traverse directory {}", path.display())
                    })?;
                    let entry_path = entry.path();
                    if entry_path.is_file()
                        && !should_ignore(entry_path, ignore)
                        && is_supported_lint_file(entry_path)
                    {
                        matched.insert(entry_path.to_path_buf());
                    }
                }
                continue;
            }
        }

        let base_dir = extract_base_dir(pattern);
        if !base_dir.try_exists().with_context(|| {
            format!(
                "Failed to access base directory {} for glob pattern {pattern}",
                base_dir.display()
            )
        })? {
            continue;
        }

        for entry in WalkDir::new(&base_dir)
            .follow_links(true)
            .into_iter()
            .filter_entry(|e| !is_skipped_dir(e))
        {
            let entry = entry
                .with_context(|| format!("Failed to traverse files for glob pattern {pattern}"))?;
            let entry_path = entry.path();
            if !entry_path.is_file() {
                continue;
            }
            let path_str = entry_path.to_string_lossy();
            if !fast_glob::glob_match(pattern, path_str.as_ref()) {
                continue;
            }
            if should_ignore(entry_path, ignore) {
                continue;
            }
            if is_supported_lint_file(entry_path) {
                matched.insert(entry_path.to_path_buf());
            }
        }
    }

    Ok(matched.into_iter().collect())
}

fn resolve_config_root(config_path: Option<&Path>) -> PathBuf {
    if let Some(p) = config_path {
        let abs = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        if let Some(parent) = abs.parent() {
            return parent.to_path_buf();
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn relative_to_root(path: &Path, root: &Path) -> String {
    let candidate = if path.is_absolute() {
        path.to_path_buf()
    } else {
        fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    };
    let rel = candidate.strip_prefix(root).unwrap_or(path);
    rel.to_string_lossy().replace('\\', "/")
}

fn load_type_project(
    options: &LintOptions,
    files: &[PathBuf],
    config_root: &Path,
) -> Result<Option<TypeProject>> {
    if options.no_type_aware {
        return Ok(None);
    }
    if let Some(tsconfig) = &options.tsconfig {
        return Ok(Some(TypeProject::from_tsconfig(tsconfig)?));
    }
    if files.is_empty() {
        return Ok(None);
    }
    let start_dir = common_parent_dir(files).unwrap_or_else(|| config_root.to_path_buf());
    let tsconfig = find_nearest_tsconfig(&start_dir).or_else(|| find_nearest_tsconfig(config_root));
    Ok(tsconfig.and_then(|p| TypeProject::from_tsconfig(&p).ok()))
}

fn common_parent_dir(files: &[PathBuf]) -> Option<PathBuf> {
    let first = files.first()?;
    let mut common = first.parent().unwrap_or(first).to_path_buf();
    for path in &files[1..] {
        let dir = path.parent().unwrap_or(path);
        while !dir.starts_with(&common) {
            if !common.pop() {
                return None;
            }
        }
    }
    Some(common)
}

fn lint_single_file(
    path: &Path,
    config_root: &Path,
    config: &LintConfig,
    type_project: Option<&TypeProject>,
    fix: bool,
) -> Result<(Vec<FormattedDiagnostic>, bool)> {
    let rel_path = relative_to_root(path, config_root);
    if config.is_ignored(&rel_path) {
        return Ok((Vec::new(), false));
    }
    let file_config = config.for_file(&rel_path);

    let mut source = fs::read_to_string(path)
        .with_context(|| format!("Failed to read file {}", path.display()))?;
    let source_type = determine_source_type(path)?;

    let type_ctx = type_project.and_then(|proj| proj.for_file(path, &source));
    let type_aware = type_ctx.is_some();
    let mut diagnostics = lint_source_with_types(&source, source_type, &file_config, type_ctx);
    let mut was_fixed = false;

    if fix {
        // Syntactic re-lints cannot see type-aware diagnostics, so directives suppressing
        // them would look unused and be deleted. The first pass already reported (and
        // queued fixes for) the directives that are unused with type information.
        let mut relint_config = file_config.clone();
        if type_aware {
            relint_config.report_unused_disable_directives = Severity::Off;
        }
        for _ in 0..MAX_FIX_PASSES {
            let (updated, applied) = apply_fixes(&source, &diagnostics);
            if applied == 0 || updated == source {
                break;
            }
            source = updated;
            was_fixed = true;
            // After an in-place autofix modifies source text, byte spans no longer match
            // the pre-fix tsrs Program snapshot, so re-lint syntactically.
            diagnostics = lint_source_with_types(&source, source_type, &relint_config, None);
        }
        if was_fixed {
            fs::write(path, &source)
                .with_context(|| format!("Failed to write fixed file {}", path.display()))?;
        }
    }

    let file_display = path.to_string_lossy().into_owned();
    let formatted = format_file_diagnostics(&file_display, &source, &diagnostics);
    Ok((formatted, was_fixed))
}

fn format_file_diagnostics(
    file: &str,
    source: &str,
    diagnostics: &[LintDiagnostic],
) -> Vec<FormattedDiagnostic> {
    diagnostics
        .iter()
        .filter(|d| d.severity.is_enabled())
        .map(|d| {
            let (line, column) = line_col(source, d.start);
            FormattedDiagnostic {
                file: file.to_string(),
                line,
                column,
                severity: d.severity,
                rule: format!("formatjs/{}", d.rule),
                message: d.message.clone(),
            }
        })
        .collect()
}

fn format_diagnostics(
    diagnostics: &[FormattedDiagnostic],
    format: LintOutputFormat,
) -> Result<String> {
    match format {
        LintOutputFormat::Text => {
            let lines: Vec<String> = diagnostics
                .iter()
                .map(|d| {
                    let sev = match d.severity {
                        Severity::Error => "error",
                        Severity::Warn => "warn",
                        Severity::Off => "off",
                    };
                    format!(
                        "{}:{}:{} {} [{}] {}",
                        d.file, d.line, d.column, sev, d.rule, d.message
                    )
                })
                .collect();
            Ok(lines.join("\n"))
        }
        LintOutputFormat::Json => {
            serde_json::to_string_pretty(diagnostics).context("Failed to serialize lint JSON")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn lint_clean_file_succeeds() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("clean.tsx");
        fs::write(
            &file,
            r#"
            intl.formatMessage(
                { id: "hello", defaultMessage: "Hello {count, number}", description: "greeting" },
                { count: 42 }
            );
            "#,
        )
        .unwrap();

        let opts = LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            ..Default::default()
        };
        let res = lint_to_output(&opts).unwrap();
        assert_eq!(res.error_count, 0);
        assert!(res.diagnostics.is_empty());
        assert!(lint(&opts).is_ok());
    }

    #[test]
    fn lint_reports_errors_and_fails() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("bad.tsx");
        fs::write(
            &file,
            r#"
            intl.formatMessage(
                { defaultMessage: "Count: {n, number}" },
                { n: "not-a-number" }
            );
            "#,
        )
        .unwrap();

        let config_path = dir.path().join(".oxlintrc.json");
        fs::write(
            &config_path,
            r#"{ "rules": { "formatjs/enforce-message-types": "error" } }"#,
        )
        .unwrap();

        let opts = LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            config: Some(config_path),
            format: LintOutputFormat::Text,
            ..Default::default()
        };
        let res = lint_to_output(&opts).unwrap();
        assert_eq!(res.error_count, 1);
        assert!(
            res.output
                .contains("error [formatjs/enforce-message-types]")
        );
        assert!(lint(&opts).is_err());
    }

    #[test]
    fn lint_json_format_outputs_valid_json_array() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("bad.ts");
        fs::write(
            &file,
            r#"
            intl.formatMessage(
                { defaultMessage: "{gender, select, male {He} female {She} other {They}}" },
                { gender: 123 }
            );
            "#,
        )
        .unwrap();

        let config_path = dir.path().join("config.json");
        fs::write(
            &config_path,
            r#"{ "rules": { "formatjs/enforce-message-types": "warn" } }"#,
        )
        .unwrap();

        let opts = LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            config: Some(config_path),
            format: LintOutputFormat::Json,
            ..Default::default()
        };
        let res = lint_to_output(&opts).unwrap();
        assert_eq!(res.error_count, 0);
        assert_eq!(res.warning_count, 1);

        let parsed: Vec<FormattedDiagnostic> = serde_json::from_str(&res.output).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].severity, Severity::Warn);
        assert_eq!(parsed[0].rule, "formatjs/enforce-message-types");
        assert!(parsed[0].line >= 1);
        assert!(parsed[0].column >= 1);
        // Warnings alone should not cause lint() to return Err.
        assert!(lint(&opts).is_ok());
    }

    #[test]
    fn lint_config_and_ignore_and_directory_walk() {
        let dir = tempdir().unwrap();
        let sub = dir.path().join("src");
        fs::create_dir_all(&sub).unwrap();

        let kept = sub.join("kept.tsx");
        let ignored = sub.join("ignored.tsx");
        let non_js = sub.join("notes.txt");

        let bad_src = r#"
            intl.formatMessage(
                { defaultMessage: "Hello <b>world</b>" },
                { b: "not-a-fn" }
            );
        "#;
        fs::write(&kept, bad_src).unwrap();
        fs::write(&ignored, bad_src).unwrap();
        fs::write(&non_js, bad_src).unwrap();

        let config_path = dir.path().join("lint.json");
        fs::write(
            &config_path,
            r#"{ "rules": { "formatjs/enforce-message-types": "error" } }"#,
        )
        .unwrap();

        let opts = LintOptions {
            files: vec![sub.to_string_lossy().into_owned()],
            config: Some(config_path),
            ignore: vec!["**/ignored.tsx".to_string()],
            ..Default::default()
        };
        let res = lint_to_output(&opts).unwrap();
        assert_eq!(res.error_count, 1);
        assert_eq!(res.diagnostics.len(), 1);
        assert!(res.diagnostics[0].file.ends_with("kept.tsx"));
    }

    #[test]
    fn lint_fix_applies_autofixes_in_place() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("fixable.tsx");
        let initial = r#"intl.formatMessage({ id: "a", defaultMessage: "Hello   world", description: "desc" });"#;
        fs::write(&file, initial).unwrap();

        let opts = LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            preset: LintPreset::Recommended,
            fix: true,
            ..Default::default()
        };
        let res = lint_to_output(&opts).unwrap();
        assert_eq!(res.fixed_files, 1);
        assert_eq!(res.error_count, 0);
        let after = fs::read_to_string(&file).unwrap();
        assert!(
            after.contains("Hello world"),
            "expected fixed whitespace, got: {after}"
        );
    }

    #[test]
    fn lint_list_rules_outputs_all_26_rules_in_text_and_json() {
        let text_opts = LintOptions {
            list_rules: true,
            format: LintOutputFormat::Text,
            ..Default::default()
        };
        let text_res = lint_to_output(&text_opts).unwrap();
        assert_eq!(text_res.error_count, 0);
        let lines: Vec<&str> = text_res.output.lines().collect();
        assert_eq!(lines.len(), 32);
        assert!(lines.contains(&"no-hardcoded-currency"));
        assert!(lines.contains(&"no-hardcoded-locale"));
        assert!(lines.contains(&"no-literal-number-symbol"));
        assert!(lines.contains(&"no-count-without-plural"));
        assert!(lines.contains(&"no-literal-template-placeholder"));
        assert!(lines.contains(&"no-manual-plural"));
        assert!(lines.contains(&"no-message-concat"));
        assert!(lines.contains(&"no-native-locale-format"));
        assert!(lines.contains(&"no-plural-one-without-count"));
        assert!(lines.contains(&"no-unlocalized-sort"));
        assert!(lint(&text_opts).is_ok());

        let json_opts = LintOptions {
            list_rules: true,
            format: LintOutputFormat::Json,
            ..Default::default()
        };
        let json_res = lint_to_output(&json_opts).unwrap();
        assert_eq!(json_res.error_count, 0);
        let parsed: Vec<String> = serde_json::from_str(&json_res.output).unwrap();
        assert_eq!(parsed.len(), 32);
        assert_eq!(
            parsed,
            ALL_RULE_NAMES
                .iter()
                .map(|s| (*s).to_string())
                .collect::<Vec<_>>()
        );
        assert!(lint(&json_opts).is_ok());
    }

    #[test]
    fn lint_fix_generate_types_contract() {
        let dir = tempdir().unwrap();
        let config_path = dir.path().join(".formatjsrc.json");
        fs::write(
            &config_path,
            r#"{
              "rules": {
                "formatjs/enforce-message-types": ["error", { "generateTypes": true }]
              }
            }"#,
        )
        .unwrap();
        let file = dir.path().join("messages.ts");
        fs::write(
            &file,
            "import { defineMessage } from 'react-intl';\nconst m = defineMessage({ defaultMessage: 'Hello {name}' });\n",
        )
        .unwrap();

        let opts = LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            config: Some(config_path),
            fix: true,
            ..Default::default()
        };
        let res = lint_to_output(&opts).unwrap();
        assert_eq!(res.error_count, 0, "unexpected errors: {}", res.output);
        let updated = fs::read_to_string(&file).unwrap();
        assert!(updated.contains("MessageValue"), "updated:\n{updated}");
        assert!(
            updated.contains(r#"defineMessage<{ readonly "name": MessageValue }>("#),
            "updated:\n{updated}"
        );
    }

    #[test]
    fn lint_type_aware_enabled_by_default_and_respects_no_type_aware_and_tsconfig() {
        let dir = tempdir().unwrap();
        let tsconfig_path = dir.path().join("tsconfig.json");
        fs::write(
            &tsconfig_path,
            r#"{
              "compilerOptions": {
                "target": "ES2022",
                "module": "ESNext",
                "moduleResolution": "bundler",
                "strict": true,
                "noEmit": true
              },
              "include": ["**/*.ts"]
            }"#,
        )
        .unwrap();
        let config_path = dir.path().join(".formatjsrc.json");
        fs::write(
            &config_path,
            r#"{
              "rules": {
                "formatjs/enforce-message-types": "error",
                "formatjs/enforce-placeholders": "error"
              }
            }"#,
        )
        .unwrap();
        let types_file = dir.path().join("types.ts");
        fs::write(&types_file, "export const badCount: string = '42';\n").unwrap();
        let app_file = dir.path().join("app.ts");
        fs::write(
            &app_file,
            r#"import { badCount } from "./types";
declare const intl: { formatMessage: (d: any, v?: any) => string };
declare const vals: { extra: string };
intl.formatMessage({ defaultMessage: "{count, number}" }, { count: badCount });
intl.formatMessage({ defaultMessage: "Hello {name}" }, vals);
"#,
        )
        .unwrap();

        // 1. Default: type-aware ON via auto-discovered tsconfig.json
        let default_res = lint_to_output(&LintOptions {
            files: vec![app_file.to_string_lossy().into_owned()],
            config: Some(config_path.clone()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            default_res.error_count, 4,
            "output:\n{}",
            default_res.output
        );
        assert!(default_res.diagnostics.iter().any(
            |d| d.rule == "formatjs/enforce-message-types" && d.message.contains("got string")
        ));
        assert!(
            default_res
                .diagnostics
                .iter()
                .any(|d| d.rule == "formatjs/enforce-placeholders" && d.message.contains("name"))
        );

        // 2. Explicit --tsconfig
        let explicit_res = lint_to_output(&LintOptions {
            files: vec![app_file.to_string_lossy().into_owned()],
            config: Some(config_path.clone()),
            tsconfig: Some(tsconfig_path),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            explicit_res.error_count, 4,
            "output:\n{}",
            explicit_res.output
        );

        // 3. Opt-out via --no-type-aware
        let opt_out_res = lint_to_output(&LintOptions {
            files: vec![app_file.to_string_lossy().into_owned()],
            config: Some(config_path.clone()),
            no_type_aware: true,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            opt_out_res.error_count, 0,
            "output:\n{}",
            opt_out_res.output
        );

        // 4. Explicit nonexistent --tsconfig returns an error
        let missing_res = lint_to_output(&LintOptions {
            files: vec![app_file.to_string_lossy().into_owned()],
            config: Some(config_path),
            tsconfig: Some(dir.path().join("does-not-exist.json")),
            ..Default::default()
        });
        assert!(missing_res.is_err());
    }

    #[test]
    fn lint_falls_back_gracefully_without_tsconfig() {
        let dir = tempdir().unwrap();
        let config_path = dir.path().join(".formatjsrc.json");
        fs::write(
            &config_path,
            r#"{
              "rules": {
                "formatjs/enforce-message-types": "error"
              }
            }"#,
        )
        .unwrap();
        let file = dir.path().join("standalone.ts");
        fs::write(
            &file,
            r#"declare const intl: { formatMessage: (d: any, v?: any) => string };
intl.formatMessage({ defaultMessage: "{count, number}" }, { count: "literal" });
"#,
        )
        .unwrap();

        let res = lint_to_output(&LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            config: Some(config_path),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(res.error_count, 1, "output:\n{}", res.output);
        assert!(res.diagnostics[0].message.contains("got string"));
    }

    #[test]
    fn lint_type_aware_many_files_in_parallel_does_not_deadlock() {
        let dir = tempdir().unwrap();
        let tsconfig_path = dir.path().join("tsconfig.json");
        fs::write(
            &tsconfig_path,
            r#"{
              "compilerOptions": {
                "target": "ES2022",
                "module": "ESNext",
                "moduleResolution": "bundler",
                "strict": true,
                "noEmit": true
              },
              "include": ["**/*.ts"]
            }"#,
        )
        .unwrap();
        let config_path = dir.path().join(".formatjsrc.json");
        fs::write(
            &config_path,
            r#"{
              "rules": {
                "formatjs/enforce-message-types": "error"
              }
            }"#,
        )
        .unwrap();
        let types_file = dir.path().join("shared_types.ts");
        fs::write(
            &types_file,
            "export const badCount: string = '42';\nexport const goodCount: number = 42;\n",
        )
        .unwrap();

        let mut files = Vec::new();
        for i in 0..32 {
            let file = dir.path().join(format!("file_{i:02}.ts"));
            let val = if i % 2 == 0 { "badCount" } else { "goodCount" };
            fs::write(
                &file,
                format!(
                    r#"import {{ badCount, goodCount }} from "./shared_types";
declare const intl: {{ formatMessage: (d: any, v?: any) => string }};
intl.formatMessage({{ defaultMessage: "Count: {{count, number}}" }}, {{ count: {val} }});
"#
                ),
            )
            .unwrap();
            files.push(file.to_string_lossy().into_owned());
        }

        let opts = LintOptions {
            files,
            config: Some(config_path),
            tsconfig: Some(tsconfig_path),
            ..Default::default()
        };

        // Run on the global Rayon pool (default parallelism).
        let res = lint_to_output(&opts).unwrap();
        assert_eq!(res.error_count, 16, "output:\n{}", res.output);
        assert!(res.diagnostics.iter().all(|d| {
            d.rule == "formatjs/enforce-message-types" && d.message.contains("got string")
        }));

        // Also verify under a single-threaded Rayon pool (equivalent to RAYON_NUM_THREADS=1).
        let single_thread_pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .unwrap();
        let single_res = single_thread_pool
            .install(|| lint_to_output(&opts))
            .unwrap();
        assert_eq!(single_res.error_count, 16, "output:\n{}", single_res.output);
    }

    #[test]
    fn lint_discovers_formatjsrc_jsonc_automatically() {
        let dir = tempdir().unwrap();
        let src_dir = dir.path().join("src");
        fs::create_dir_all(&src_dir).unwrap();

        let config_path = dir.path().join(".formatjsrc.jsonc");
        fs::write(
            &config_path,
            r#"{
              // Auto-discovered JSONC config
              "settings": {
                "formatjs": {
                  /* Ensure URL-like and comment-like strings survive */
                  "additionalFunctionNames": ["t", "https://example.com", "/* not a comment */"],
                },
              },
              "ignorePatterns": [
                "src/ignored.tsx", // trailing comma
              ],
              "rules": {
                "formatjs/no-offset": "error",
              },
            }"#,
        )
        .unwrap();

        let app_file = src_dir.join("app.tsx");
        fs::write(
            &app_file,
            r#"t({ defaultMessage: "{count, plural, offset:1 one {#} other {#}}" });"#,
        )
        .unwrap();

        let ignored_file = src_dir.join("ignored.tsx");
        fs::write(
            &ignored_file,
            r#"t({ defaultMessage: "{count, plural, offset:1 one {#} other {#}}" });"#,
        )
        .unwrap();

        let res = lint_to_output(&LintOptions {
            files: vec![src_dir.to_string_lossy().into_owned()],
            ..Default::default()
        })
        .unwrap();

        assert_eq!(res.error_count, 1, "output:\n{}", res.output);
        assert_eq!(res.diagnostics.len(), 1);
        assert_eq!(res.diagnostics[0].rule, "formatjs/no-offset");
        assert!(res.diagnostics[0].file.ends_with("app.tsx"));
    }

    #[test]
    fn lint_explicit_config_supports_jsonc() {
        let dir = tempdir().unwrap();
        let config_path = dir.path().join(".oxlintrc.jsonc");
        fs::write(
            &config_path,
            r#"{
              // Explicit JSONC config
              "rules": {
                /* Block comment */
                "formatjs/no-id": "error",
              },
            }"#,
        )
        .unwrap();

        let file = dir.path().join("msg.tsx");
        fs::write(
            &file,
            r#"intl.formatMessage({ id: "explicit", defaultMessage: "Hello" });"#,
        )
        .unwrap();

        let res = lint_to_output(&LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            config: Some(config_path),
            ..Default::default()
        })
        .unwrap();

        assert_eq!(res.error_count, 1, "output:\n{}", res.output);
        assert_eq!(res.diagnostics[0].rule, "formatjs/no-id");
    }

    #[test]
    fn lint_reports_and_fixes_unused_disable_directives_with_config_and_cli_override() {
        let dir = tempdir().unwrap();
        let config_path = dir.path().join(".formatjsrc.jsonc");
        fs::write(
            &config_path,
            r#"{
              "rules": {
                "formatjs/enforce-description": "error",
              },
            }"#,
        )
        .unwrap();

        let file = dir.path().join("app.tsx");
        let initial = "\
// formatjs-disable-next-line formatjs/enforce-description
intl.formatMessage({ defaultMessage: 'Hello', description: 'greeting' });
";
        fs::write(&file, initial).unwrap();

        // 1. Default: fails with error
        let default_opts = LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            config: Some(config_path.clone()),
            ..Default::default()
        };
        let default_res = lint_to_output(&default_opts).unwrap();
        assert_eq!(
            default_res.error_count, 1,
            "output:\n{}",
            default_res.output
        );
        assert_eq!(
            default_res.diagnostics[0].rule,
            "formatjs/unused-disable-directive"
        );
        assert!(lint(&default_opts).is_err());

        // 2. CLI override: warn (does not fail lint())
        let warn_opts = LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            config: Some(config_path.clone()),
            report_unused_disable_directives: Some(Severity::Warn),
            ..Default::default()
        };
        let warn_res = lint_to_output(&warn_opts).unwrap();
        assert_eq!(warn_res.error_count, 0);
        assert_eq!(warn_res.warning_count, 1);
        assert!(lint(&warn_opts).is_ok());

        // 3. CLI override: off
        let off_opts = LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            config: Some(config_path.clone()),
            report_unused_disable_directives: Some(Severity::Off),
            ..Default::default()
        };
        let off_res = lint_to_output(&off_opts).unwrap();
        assert_eq!(off_res.error_count, 0);
        assert_eq!(off_res.warning_count, 0);
        assert!(off_res.diagnostics.is_empty());

        // 4. --fix removes the unused directive cleanly
        let fix_opts = LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            config: Some(config_path),
            fix: true,
            ..Default::default()
        };
        let fix_res = lint_to_output(&fix_opts).unwrap();
        assert_eq!(fix_res.fixed_files, 1);
        assert_eq!(fix_res.error_count, 0);
        let after = fs::read_to_string(&file).unwrap();
        assert_eq!(
            after,
            "intl.formatMessage({ defaultMessage: 'Hello', description: 'greeting' });\n"
        );
    }

    #[test]
    fn lint_fix_preserves_type_aware_disable_directives() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("tsconfig.json"),
            r#"{
              "compilerOptions": {
                "target": "ES2022",
                "module": "ESNext",
                "moduleResolution": "bundler",
                "strict": true,
                "noEmit": true
              },
              "include": ["**/*.ts"]
            }"#,
        )
        .unwrap();
        let config_path = dir.path().join(".formatjsrc.json");
        fs::write(
            &config_path,
            r#"{
              "rules": {
                "formatjs/enforce-message-types": "error",
                "formatjs/enforce-description": "error"
              }
            }"#,
        )
        .unwrap();
        fs::write(
            dir.path().join("types.ts"),
            "export const badCount: string = '42';\n",
        )
        .unwrap();

        let needed = "// formatjs-disable-next-line formatjs/enforce-message-types\n";
        let unused = "// formatjs-disable-next-line formatjs/enforce-description\n";
        let prelude = "import { badCount } from './types';\n\
            declare const intl: { formatMessage: (d: any, v?: any) => string };\n";
        let typed_call = "intl.formatMessage({ defaultMessage: '{count, number}', description: 'count' }, { count: badCount });\n";
        let plain_call =
            "intl.formatMessage({ defaultMessage: 'Hello', description: 'greeting' });\n";
        let file = dir.path().join("app.ts");
        fs::write(
            &file,
            format!("{prelude}{needed}{typed_call}{unused}{plain_call}"),
        )
        .unwrap();

        let opts = LintOptions {
            files: vec![file.to_string_lossy().into_owned()],
            config: Some(config_path),
            ..Default::default()
        };
        // Only the second directive is unused once type information is available.
        let before = lint_to_output(&opts).unwrap();
        assert_eq!(before.error_count, 1, "output:\n{}", before.output);
        assert_eq!(
            before.diagnostics[0].rule,
            "formatjs/unused-disable-directive"
        );

        let fixed = lint_to_output(&LintOptions {
            fix: true,
            ..opts.clone()
        })
        .unwrap();
        assert_eq!(fixed.fixed_files, 1);
        assert_eq!(fixed.error_count, 0, "output:\n{}", fixed.output);
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            format!("{prelude}{needed}{typed_call}{plain_call}")
        );

        let after = lint_to_output(&opts).unwrap();
        assert_eq!(after.error_count, 0, "output:\n{}", after.output);
    }
}
