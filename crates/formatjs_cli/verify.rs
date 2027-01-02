use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IcuStructuralError {
    pub key: String,
    pub error: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IcuVerificationReport {
    pub missing_keys: BTreeMap<String, Vec<String>>,
    pub extra_keys: BTreeMap<String, Vec<String>>,
    pub structural_errors: BTreeMap<String, Vec<IcuStructuralError>>,
}

impl IcuVerificationReport {
    pub fn is_empty(&self) -> bool {
        self.missing_keys.is_empty()
            && self.extra_keys.is_empty()
            && self.structural_errors.is_empty()
    }
}

pub fn verify_icu_catalogs(
    locales: &HashMap<String, Value>,
    source_locale: &str,
    missing_keys: bool,
    extra_keys: bool,
    structural_equality: bool,
) -> Result<IcuVerificationReport> {
    if !locales.contains_key(source_locale) {
        anyhow::bail!(" Missing source {}.json file", source_locale);
    }

    let mut report = IcuVerificationReport::default();

    if missing_keys {
        report.missing_keys = collect_missing_keys(locales, source_locale);
    }

    if extra_keys {
        report.extra_keys = collect_extra_keys(locales, source_locale);
    }

    if structural_equality {
        report.structural_errors = collect_structural_errors(locales, source_locale);
    }

    Ok(report)
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyReport {
    pub missing_keys: BTreeMap<String, Vec<String>>,
    pub extra_keys: BTreeMap<String, Vec<String>>,
    pub structural_errors: BTreeMap<String, Vec<IcuStructuralError>>,
    pub issues: Vec<crate::printf_validation::VerificationIssue>,
}

impl VerifyReport {
    pub fn is_empty(&self) -> bool {
        self.missing_keys.is_empty()
            && self.extra_keys.is_empty()
            && self.structural_errors.is_empty()
            && self.issues.is_empty()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub enum MessageSyntax {
    #[default]
    Icu,
    JavaPrintf,
    ApplePrintf,
    Android,
}

fn expand_translation_files(
    translation_files: &[PathBuf],
    ignore: &[String],
    follow_links: bool,
) -> Result<Vec<PathBuf>> {
    let mut expanded_files = Vec::new();
    for pattern in translation_files {
        if pattern.is_file() {
            if !should_ignore(pattern, ignore) {
                expanded_files.push(pattern.clone());
            }
            continue;
        }

        let pattern_str = pattern
            .to_str()
            .context("Pattern path contains invalid UTF-8")?;

        let base_dir = crate::extract::extract_base_dir(pattern_str);
        if base_dir.exists() {
            for entry in crate::walk_dir(&base_dir, follow_links)
                .into_iter()
                .filter_entry(|entry| !crate::extract::is_ignored_dir(entry, ignore))
                .filter_map(|e| e.ok())
            {
                if entry.path().is_file()
                    && crate::extract::glob_match_path(pattern_str, entry.path())
                    && !should_ignore(entry.path(), ignore)
                {
                    expanded_files.push(entry.path().to_path_buf());
                }
            }
        }
    }
    Ok(expanded_files)
}

fn load_json_locales(expanded_files: &[PathBuf]) -> Result<HashMap<String, Value>> {
    let files_to_load: Vec<_> = expanded_files
        .iter()
        .enumerate()
        .map(|(index, file)| Ok((index, file.clone(), extract_locale_from_path(file)?)))
        .collect::<Result<_>>()?;

    let mut loaded_files: Vec<_> = files_to_load
        .par_iter()
        .map(|(index, file, locale)| {
            let result = (|| -> Result<_> {
                let content = std::fs::read_to_string(file)
                    .with_context(|| format!("Failed to read file: {}", file.display()))?;

                serde_json::from_str(&content)
                    .with_context(|| format!("Failed to parse JSON in file: {}", file.display()))
            })();

            (*index, locale.clone(), result)
        })
        .collect();
    loaded_files.sort_by_key(|(index, _, _)| *index);

    let mut locales: HashMap<String, Value> = HashMap::new();
    for (_, locale, result) in loaded_files {
        locales.insert(locale, result?);
    }
    Ok(locales)
}

/// Library-friendly entry point for `verify` that expands globs, reads files,
/// and returns a structured [`VerifyReport`] without printing or calling
/// `std::process::exit`.
#[allow(clippy::too_many_arguments)]
pub fn verify_files_with_syntax(
    translation_files: &[PathBuf],
    source_locale: Option<&str>,
    ignore: &[String],
    missing_keys: bool,
    extra_keys: bool,
    structural_equality: bool,
    follow_links: bool,
    message_syntax: MessageSyntax,
) -> Result<VerifyReport> {
    let expanded_files = expand_translation_files(translation_files, ignore, follow_links)?;

    if matches!(
        message_syntax,
        MessageSyntax::ApplePrintf | MessageSyntax::Android
    ) {
        let mut catalogs = BTreeMap::new();
        for file in &expanded_files {
            catalogs.insert(
                file.clone(),
                std::fs::read(file)
                    .with_context(|| format!("Failed to read file: {}", file.display()))?,
            );
        }
        let issues = if matches!(message_syntax, MessageSyntax::Android) {
            crate::android_resources::verify_resources(
                &catalogs,
                source_locale.context("--source-locale is required for Android verification")?,
                crate::android_resources::VerificationOptions {
                    missing_keys,
                    extra_keys,
                    structural_equality,
                },
            )?
        } else {
            crate::apple_resources::verify_resources(
                &catalogs,
                source_locale,
                crate::apple_resources::VerificationOptions {
                    missing_keys,
                    extra_keys,
                    structural_equality,
                },
            )?
        };
        return Ok(VerifyReport {
            issues,
            ..Default::default()
        });
    }

    if expanded_files.is_empty() {
        let patterns: Vec<_> = translation_files
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        anyhow::bail!("No input file found with pattern {}", patterns.join(","));
    }

    let source_locale = source_locale.context("--source-locale is required for verify command")?;
    let locales = load_json_locales(&expanded_files)?;

    let check_icu_structural = structural_equality && matches!(message_syntax, MessageSyntax::Icu);
    let icu_report = verify_icu_catalogs(
        &locales,
        source_locale,
        missing_keys,
        extra_keys,
        check_icu_structural,
    )?;

    let issues = if structural_equality && matches!(message_syntax, MessageSyntax::JavaPrintf) {
        crate::java_printf::verify_catalogs(&locales, source_locale)?
    } else {
        Vec::new()
    };

    Ok(VerifyReport {
        missing_keys: icu_report.missing_keys,
        extra_keys: icu_report.extra_keys,
        structural_errors: icu_report.structural_errors,
        issues,
    })
}

/// Run a series of checks on translation files to validate correctness and consistency.
///
/// This command loads translation files and runs various validation checks comparing
/// target locales against a source locale to ensure translations are complete,
/// don't have extra keys, and maintain structural equivalence with the source.
///
/// # Arguments
///
/// * `translation_files` - Glob patterns for translation files (e.g., `foo/**/en.json`)
/// * `source_locale` - Source locale identifier (e.g., `en`). **Required** for checks to work.
/// * `ignore` - Glob patterns to exclude from verification
/// * `missing_keys` - Whether to check for missing keys in target locales compared to source
/// * `extra_keys` - Whether to check that target locales don't have extra keys not in source
/// * `structural_equality` - Whether to check for structural equality of messages between source and targets
///
/// # Checks
///
/// ## Missing Keys Check
/// Flattens nested objects in both source and target locales, then verifies that all keys
/// present in the source locale exist in each target locale. This guarantees no untranslated messages.
///
/// ## Extra Keys Check
/// Flattens nested objects and checks if target locales have keys that don't exist in the
/// source locale. Helps identify obsolete or mistakenly added translations.
///
/// ## Structural Equality Check
/// Parses both source and target messages as ICU MessageFormat and compares the AST structure.
/// This ensures that translations maintain the same structure (placeholders, plurals, selects)
/// as the source, guaranteeing they can be properly formatted at runtime.
///
/// # Exit Codes
///
/// * `0` - All checks passed
/// * `1` - At least one check failed
///
/// # Example
///
/// ```no_run
/// # use std::path::PathBuf;
/// # use formatjs_cli::verify::verify;
/// let files = vec![PathBuf::from("lang/*.json")];
/// verify(
///     &files,
///     Some("en"),
///     &[],
///     true,  // Check missing keys
///     true,  // Check extra keys
///     true,  // Check structural equality
/// ).unwrap();
/// ```
pub fn verify(
    translation_files: &[PathBuf],
    source_locale: Option<&str>,
    ignore: &[String],
    missing_keys: bool,
    extra_keys: bool,
    structural_equality: bool,
    follow_links: bool,
) -> Result<()> {
    verify_with_syntax(
        translation_files,
        source_locale,
        ignore,
        missing_keys,
        extra_keys,
        structural_equality,
        follow_links,
        MessageSyntax::Icu,
    )
}

pub fn verify_with_syntax(
    translation_files: &[PathBuf],
    source_locale: Option<&str>,
    ignore: &[String],
    missing_keys: bool,
    extra_keys: bool,
    structural_equality: bool,
    follow_links: bool,
    message_syntax: MessageSyntax,
) -> Result<()> {
    if matches!(
        message_syntax,
        MessageSyntax::ApplePrintf | MessageSyntax::Android
    ) {
        let report = verify_files_with_syntax(
            translation_files,
            source_locale,
            ignore,
            missing_keys,
            extra_keys,
            structural_equality,
            follow_links,
            message_syntax,
        )?;
        for issue in &report.issues {
            eprintln!("{}: {}: {}", issue.locale, issue.message_id, issue.error);
        }
        anyhow::ensure!(
            report.issues.is_empty(),
            "{} resource verification failed",
            if matches!(message_syntax, MessageSyntax::Android) {
                "Android"
            } else {
                "Apple"
            }
        );
        return Ok(());
    }
    let source_locale = source_locale.context("--source-locale is required for verify command")?;

    // Load all translation files
    let expanded_files = expand_translation_files(translation_files, ignore, follow_links)?;
    let locales = load_json_locales(&expanded_files)?;

    // Verify source locale exists
    if !locales.contains_key(source_locale) {
        anyhow::bail!(" Missing source {}.json file", source_locale);
    }

    eprintln!("Loaded {} locales", locales.len());
    eprintln!("Source locale: {}", source_locale);
    eprintln!();

    let mut exit_code = 0;

    // Run checks
    if missing_keys {
        if !check_missing_keys(&locales, source_locale) {
            exit_code = 1;
        }
    }

    if extra_keys {
        if !check_extra_keys(&locales, source_locale) {
            exit_code = 1;
        }
    }

    if structural_equality {
        let passed = match message_syntax {
            MessageSyntax::Icu => check_structural_equality(&locales, source_locale),
            MessageSyntax::ApplePrintf | MessageSyntax::Android => unreachable!(),
            MessageSyntax::JavaPrintf => {
                let issues = crate::java_printf::verify_catalogs(&locales, source_locale)?;
                for issue in &issues {
                    eprintln!("{}: {}: {}", issue.locale, issue.message_id, issue.error);
                }
                issues.is_empty()
            }
        };
        if !passed {
            exit_code = 1;
        }
    }

    if exit_code == 0 {
        eprintln!("✓ All checks passed!");
    } else {
        eprintln!("✗ Some checks failed");
        std::process::exit(exit_code);
    }

    Ok(())
}

/// Extract locale identifier from file path
/// e.g., "/path/to/en.json" -> "en"
fn extract_locale_from_path(path: &Path) -> Result<String> {
    let filename = path
        .file_stem()
        .context("Failed to get filename")?
        .to_str()
        .context("Filename is not valid UTF-8")?;

    Ok(filename.to_string())
}

/// Check if a file should be ignored based on ignore patterns
fn should_ignore(file: &Path, ignore_patterns: &[String]) -> bool {
    ignore_patterns
        .iter()
        .any(|pattern| crate::extract::glob_match_path(pattern, file))
}

/// Extract all keys from a JSON value recursively with dot notation
/// Returns nested keys like: ["a", "a.b", "a.b.c"]
fn extract_keys(value: &Value, parent_key: &str) -> Vec<String> {
    let mut keys = Vec::new();

    match value {
        Value::Object(map) => {
            for (key, val) in map {
                let full_key = if parent_key.is_empty() {
                    key.clone()
                } else {
                    format!("{}.{}", parent_key, key)
                };

                keys.push(full_key.clone());

                // Recursively extract nested keys
                if val.is_object() {
                    keys.extend(extract_keys(val, &full_key));
                }
            }
        }
        _ => {}
    }

    keys
}

/// Flatten a JSON value to leaf key-value pairs
/// Only includes string values at leaf nodes
fn flatten(value: &Value, parent_key: &str) -> HashMap<String, String> {
    let mut result = HashMap::new();

    match value {
        Value::Object(map) => {
            for (key, val) in map {
                let full_key = if parent_key.is_empty() {
                    key.clone()
                } else {
                    format!("{}.{}", parent_key, key)
                };

                match val {
                    Value::String(s) => {
                        result.insert(full_key, s.clone());
                    }
                    Value::Object(_) => {
                        result.extend(flatten(val, &full_key));
                    }
                    _ => {
                        // Ignore arrays and other types
                    }
                }
            }
        }
        _ => {}
    }

    result
}

/// Collect missing keys per target locale compared to source
fn collect_missing_keys(
    locales: &HashMap<String, Value>,
    source_locale: &str,
) -> BTreeMap<String, Vec<String>> {
    let source = locales.get(source_locale).unwrap();
    let source_keys = extract_keys(source, "");
    let source_key_set: HashSet<_> = source_keys.iter().collect();

    let mut result = BTreeMap::new();

    for (locale, content) in locales {
        if locale == source_locale {
            continue;
        }

        let target_keys = extract_keys(content, "");
        let target_key_set: HashSet<_> = target_keys.iter().collect();

        // Find keys in source that are missing in target
        let mut missing: Vec<String> = source_key_set
            .difference(&target_key_set)
            .map(|key| (*key).clone())
            .collect();

        // Sort missing keys: parent keys before nested keys (shorter keys first, then alphabetically)
        missing.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));

        if !missing.is_empty() {
            result.insert(locale.clone(), missing);
        }
    }

    result
}

/// Check for missing keys in target locales compared to source
fn check_missing_keys(locales: &HashMap<String, Value>, source_locale: &str) -> bool {
    let missing_by_locale = collect_missing_keys(locales, source_locale);
    for (locale, missing) in &missing_by_locale {
        eprintln!("---------------------------------");
        eprintln!("Missing translation keys for locale {}:", locale);
        for key in missing {
            eprintln!("{}", key);
        }
        eprintln!();
    }

    missing_by_locale.is_empty()
}

/// Collect extra keys per target locale not present in source
fn collect_extra_keys(
    locales: &HashMap<String, Value>,
    source_locale: &str,
) -> BTreeMap<String, Vec<String>> {
    let source = locales.get(source_locale).unwrap();
    let source_keys = extract_keys(source, "");
    let source_key_set: HashSet<_> = source_keys.iter().collect();

    let mut result = BTreeMap::new();

    for (locale, content) in locales {
        if locale == source_locale {
            continue;
        }

        let target_keys = extract_keys(content, "");
        let target_key_set: HashSet<_> = target_keys.iter().collect();

        // Find keys in target that are not in source
        let mut extra: Vec<String> = target_key_set
            .difference(&source_key_set)
            .map(|key| (*key).clone())
            .collect();
        extra.sort();

        if !extra.is_empty() {
            result.insert(locale.clone(), extra);
        }
    }

    result
}

/// Check for extra keys in target locales not present in source
fn check_extra_keys(locales: &HashMap<String, Value>, source_locale: &str) -> bool {
    let extra_by_locale = collect_extra_keys(locales, source_locale);
    for (locale, extra) in &extra_by_locale {
        eprintln!("---------------------------------");
        eprintln!("Extra translation keys for locale {}:", locale);
        for key in extra {
            eprintln!("{}", key);
        }
        eprintln!();
    }

    extra_by_locale.is_empty()
}

/// Collect structural equality errors per target locale compared to source
fn collect_structural_errors(
    locales: &HashMap<String, Value>,
    source_locale: &str,
) -> BTreeMap<String, Vec<IcuStructuralError>> {
    let source = locales.get(source_locale).unwrap();
    let source_messages = flatten(source, "");

    let mut result = BTreeMap::new();

    for (locale, content) in locales {
        if locale == source_locale {
            continue;
        }

        let target_messages = flatten(content, "");
        let mut errors: Vec<IcuStructuralError> = source_messages
            .par_iter()
            .filter_map(|(key, source_msg)| {
                // Skip if key doesn't exist in target (that's covered by missing keys check)
                let target_msg = target_messages.get(key)?;

                // Parse both messages and compare structure with message ID as context
                let error = match compare_message_structure(source_msg, target_msg, Some(key)) {
                    Ok((true, _)) => return None,
                    Ok((false, Some(detail))) => format_error_message(&detail),
                    Ok((false, None)) => "Messages are structurally different".to_string(),
                    Err(e) => {
                        // Extract parse error code from error message
                        let error_msg = format!("{:#}", e); // Use alternate display to get root cause
                        if error_msg.contains("EXPECT_ARGUMENT_CLOSING_BRACE") {
                            "EXPECT_ARGUMENT_CLOSING_BRACE".to_string()
                        } else if let Some(code) = extract_parse_error_code(&error_msg) {
                            code
                        } else {
                            format_error_message(&error_msg)
                        }
                    }
                };
                Some(IcuStructuralError {
                    key: key.clone(),
                    error,
                })
            })
            .collect();

        if !errors.is_empty() {
            // Sort errors by key (numeric if possible, otherwise lexicographic)
            errors.sort_by(|a, b| match (a.key.parse::<i32>(), b.key.parse::<i32>()) {
                (Ok(a_num), Ok(b_num)) => a_num.cmp(&b_num),
                _ => a.key.cmp(&b.key),
            });
            result.insert(locale.clone(), errors);
        }
    }

    result
}

/// Check for structural equality between source and target messages
fn check_structural_equality(locales: &HashMap<String, Value>, source_locale: &str) -> bool {
    let errors_by_locale = collect_structural_errors(locales, source_locale);
    for (locale, errors) in &errors_by_locale {
        eprintln!("---------------------------------");
        eprintln!(
            "These translation keys for locale {} are structurally different from {}:",
            locale, source_locale
        );
        for err in errors {
            eprintln!("{}: {}", err.key, err.error);
        }
        eprintln!();
    }

    errors_by_locale.is_empty()
}

/// Extract parse error code from error message
/// Returns the error code if found (e.g., "EXPECT_ARGUMENT_CLOSING_BRACE")
fn extract_parse_error_code(msg: &str) -> Option<String> {
    // List of known parse error codes
    let error_codes = [
        "EXPECT_ARGUMENT_CLOSING_BRACE",
        "EMPTY_ARGUMENT",
        "MALFORMED_ARGUMENT",
        "EXPECT_ARGUMENT_TYPE",
        "INVALID_ARGUMENT_TYPE",
        "EXPECT_SELECT_ARGUMENT_OPTIONS",
        "EXPECT_PLURAL_ARGUMENT_OFFSET_VALUE",
        "INVALID_PLURAL_ARGUMENT_OFFSET_VALUE",
        "EXPECT_SELECT_ARGUMENT_SELECTOR",
        "EXPECT_PLURAL_ARGUMENT_SELECTOR_FRAGMENT",
        "UNMATCHED_CLOSING_BRACE",
        "UNCLOSED_QUOTE_IN_ARGUMENT_STYLE",
    ];

    for code in &error_codes {
        if msg.contains(code) {
            return Some(code.to_string());
        }
    }

    None
}

/// Format error message to match TypeScript CLI output
fn format_error_message(msg: &str) -> String {
    // Remove quotes around variable names
    let mut msg = msg.replace("'", "");

    // Normalize type names to lowercase (Number -> number, Date -> date, Time -> time), only where a
    // type stands: a variable or a message ID may hold the same letters (orderDate)
    for (name, lower) in [("Number", "number"), ("Date", "date"), ("Time", "time")] {
        msg = msg
            .replace(
                &format!(" of type {name} in message"),
                &format!(" of type {lower} in message"),
            )
            .replace(
                &format!(" has conflicting types: {name} vs "),
                &format!(" has conflicting types: {lower} vs "),
            );
        if msg.contains(" has conflicting types: ")
            && let Some(head) = msg.strip_suffix(&format!(" vs {name}"))
        {
            msg = format!("{head} vs {lower}");
        }
    }

    // Handle "Different number of variables" messages
    // The Rust ICU parser doesn't preserve variable order, so we need to extract and sort them
    if msg.contains("Different number of variables:") {
        if let Some((_prefix, lists)) = msg.split_once("Different number of variables:") {
            if let Some((list1, rest)) = lists.split_once("] vs [") {
                let list1_str = list1.trim_start_matches(&[' ', '['][..]);
                let list2_str = rest.trim_end_matches(&[']'][..]);

                // Parse variables
                let mut vars1: Vec<&str> = list1_str.split(", ").collect();
                let mut vars2: Vec<&str> = list2_str.split(", ").collect();

                // Sort alphabetically, but move single-letter variables to the end
                // This matches the TypeScript CLI behavior where tag variables appear last
                vars1.sort_by(|a, b| {
                    let a_single = a.len() == 1;
                    let b_single = b.len() == 1;
                    match (a_single, b_single) {
                        (true, false) => std::cmp::Ordering::Greater, // a is single, move to end
                        (false, true) => std::cmp::Ordering::Less,    // b is single, move to end
                        _ => a.cmp(b), // both single or both not, sort normally
                    }
                });
                vars2.sort();

                return format!(
                    "Different number of variables: [{}] vs [{}]",
                    vars1.join(", "),
                    vars2.join(", ")
                );
            }
        }
    }

    msg
}

/// Compare the structure of two ICU MessageFormat messages
/// Returns Ok((true, None)) if structures match, Ok((false, Some(detail))) if they don't, Err if parsing fails
fn compare_message_structure(
    source: &str,
    target: &str,
    message_id: Option<&str>,
) -> Result<(bool, Option<String>)> {
    use formatjs_icu_messageformat_parser::{Parser, ParserOptions, try_is_structurally_same};

    // Parse source message
    let parser_options = ParserOptions::default();
    let source_parser = Parser::new(source, parser_options.clone());
    let source_ast = source_parser
        .parse()
        .with_context(|| format!("Failed to parse source message: {}", source))?;

    // Parse target message
    let target_parser = Parser::new(target, parser_options);
    let target_ast = target_parser
        .parse()
        .with_context(|| format!("Failed to parse target message: {}", target))?;

    // Compare AST structures with message ID as context
    let context = message_id.unwrap_or("unknown");
    match try_is_structurally_same(&source_ast, &target_ast, context.to_string()) {
        Ok(Ok(())) => Ok((true, None)),
        Ok(Err(e)) => Ok((false, Some(e.to_string()))),
        // One of the messages uses a variable with conflicting types
        Err(e) => Ok((false, Some(format!("[{}] {}", context, e)))),
    }
}
