use crate::diagnostic::Severity;
use anyhow::bail;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Config file names checked during automatic config discovery, in priority order.
pub const CONFIG_FILE_NAMES: &[&str] = &[".formatjsrc.json", ".formatjsrc.jsonc"];

/// Walk upward from `start` looking for a `.formatjsrc.json` or `.formatjsrc.jsonc` file.
pub fn find_nearest_config(start: &Path) -> Option<PathBuf> {
    let mut dir = if start.is_file() {
        start.parent()?.to_path_buf()
    } else {
        start.to_path_buf()
    };
    if let Ok(canon) = std::fs::canonicalize(&dir) {
        dir = canon;
    }
    loop {
        for name in CONFIG_FILE_NAMES {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// All 32 lint rule names supported by `formatjs_linter` (26 matching `eslint-plugin-formatjs`
/// plus 6 native type-aware rules: `no-hardcoded-currency`, `no-hardcoded-locale`,
/// `no-manual-plural`, `no-message-concat`, `no-native-locale-format`, and `no-unlocalized-sort`).
pub const ALL_RULE_NAMES: &[&str] = &[
    "blocklist-elements",
    "enforce-default-message",
    "enforce-description",
    "enforce-id",
    "enforce-message-types",
    "enforce-placeholders",
    "enforce-plural-rules",
    "no-camel-case",
    "no-complex-selectors",
    "no-count-without-plural",
    "no-emoji",
    "no-hardcoded-currency",
    "no-hardcoded-locale",
    "no-id",
    "no-invalid-icu",
    "no-literal-number-symbol",
    "no-literal-string-in-jsx",
    "no-literal-string-in-object",
    "no-literal-template-placeholder",
    "no-manual-plural",
    "no-message-concat",
    "no-missing-icu-plural-one-placeholders",
    "no-multiple-plurals",
    "no-multiple-whitespaces",
    "no-native-locale-format",
    "no-offset",
    "no-plural-one-without-count",
    "no-unlocalized-sort",
    "no-useless-message",
    "prefer-formatted-message",
    "prefer-full-sentence",
    "prefer-pound-in-plural",
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default)]
    pub exclude_message_decl_calls: bool,
    #[serde(default)]
    pub additional_function_names: Vec<String>,
    #[serde(default)]
    pub additional_component_names: Vec<String>,
    #[serde(default)]
    pub ignore_tag: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuleEntry<O = ()> {
    pub severity: Severity,
    pub options: O,
}

impl<O: Default> Default for RuleEntry<O> {
    fn default() -> Self {
        Self {
            severity: Severity::Off,
            options: O::default(),
        }
    }
}

impl<O: Default> RuleEntry<O> {
    pub fn off() -> Self {
        Self::default()
    }

    pub fn error() -> Self {
        Self {
            severity: Severity::Error,
            options: O::default(),
        }
    }

    pub fn with(severity: Severity, options: O) -> Self {
        Self { severity, options }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LiteralMode {
    #[default]
    Anything,
    Literal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EnforceIdOptions {
    pub id_interpolation_pattern: Option<String>,
    pub id_whitelist: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EnforcePlaceholdersOptions {
    #[serde(default)]
    pub ignore_list: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct EnforcePluralRulesOptions {
    pub zero: Option<bool>,
    pub one: Option<bool>,
    pub two: Option<bool>,
    pub few: Option<bool>,
    pub many: Option<bool>,
    pub other: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoComplexSelectorsOptions {
    pub limit: usize,
}

impl Default for NoComplexSelectorsOptions {
    fn default() -> Self {
        Self { limit: 20 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NoEmojiOptions {
    pub version_above: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BlocklistElementItem {
    Simple(String),
    SelectAllow {
        #[serde(rename = "type")]
        kind: String,
        allow: BlocklistSelectAllow,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlocklistSelectAllow {
    pub variable: Option<String>,
    pub options: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BlocklistElementsOptions {
    #[serde(default)]
    pub elements: Vec<BlocklistElementItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct IncludeExcludePatterns {
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PropPatterns {
    #[serde(default)]
    pub include: Vec<[String; 2]>,
    #[serde(default)]
    pub exclude: Vec<[String; 2]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ValuePatterns {
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NoLiteralStringInJsxOptions {
    #[serde(default)]
    pub props: PropPatterns,
    #[serde(default)]
    pub children: IncludeExcludePatterns,
    #[serde(default)]
    pub values: ValuePatterns,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NoLiteralStringInObjectOptions {
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    #[serde(default)]
    pub types: IncludeExcludePatterns,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NoCountWithoutPluralOptions {
    pub count_pattern: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EnforceMessageTypesOptions {
    #[serde(default)]
    pub generate_types: bool,
    #[serde(default)]
    pub ignore_list: Vec<String>,
    #[serde(default)]
    pub module_source: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AllowedAdjacency {
    pub argument: String,
    #[serde(default)]
    pub prefix: Option<String>,
    #[serde(default)]
    pub suffix: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PreferFullSentenceOptions {
    #[serde(default)]
    pub allowlist: Vec<AllowedAdjacency>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RuleConfigs {
    pub blocklist_elements: RuleEntry<BlocklistElementsOptions>,
    pub enforce_default_message: RuleEntry<LiteralMode>,
    pub enforce_description: RuleEntry<LiteralMode>,
    pub enforce_id: RuleEntry<EnforceIdOptions>,
    pub enforce_message_types: RuleEntry<EnforceMessageTypesOptions>,
    pub enforce_placeholders: RuleEntry<EnforcePlaceholdersOptions>,
    pub enforce_plural_rules: RuleEntry<EnforcePluralRulesOptions>,
    pub no_camel_case: RuleEntry,
    pub no_complex_selectors: RuleEntry<NoComplexSelectorsOptions>,
    pub no_count_without_plural: RuleEntry<NoCountWithoutPluralOptions>,
    pub no_emoji: RuleEntry<NoEmojiOptions>,
    pub no_hardcoded_currency: RuleEntry,
    pub no_hardcoded_locale: RuleEntry,
    pub no_id: RuleEntry,
    pub no_invalid_icu: RuleEntry,
    pub no_literal_number_symbol: RuleEntry,
    pub no_literal_string_in_jsx: RuleEntry<NoLiteralStringInJsxOptions>,
    pub no_literal_string_in_object: RuleEntry<NoLiteralStringInObjectOptions>,
    pub no_literal_template_placeholder: RuleEntry,
    pub no_manual_plural: RuleEntry,
    pub no_message_concat: RuleEntry,
    pub no_missing_icu_plural_one_placeholders: RuleEntry,
    pub no_multiple_plurals: RuleEntry,
    pub no_multiple_whitespaces: RuleEntry,
    pub no_native_locale_format: RuleEntry,
    pub no_offset: RuleEntry,
    pub no_plural_one_without_count: RuleEntry,
    pub no_unlocalized_sort: RuleEntry,
    pub no_useless_message: RuleEntry,
    pub prefer_formatted_message: RuleEntry,
    pub prefer_full_sentence: RuleEntry<PreferFullSentenceOptions>,
    pub prefer_pound_in_plural: RuleEntry,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ConfigOverride {
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub rules: HashMap<String, Value>,
}

fn default_report_unused_disable_directives() -> Severity {
    Severity::Error
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LintConfig {
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub rules: RuleConfigs,
    #[serde(default, rename = "ignorePatterns")]
    pub ignore_patterns: Vec<String>,
    #[serde(default)]
    pub overrides: Vec<ConfigOverride>,
    #[serde(
        default = "default_report_unused_disable_directives",
        rename = "reportUnusedDisableDirectives"
    )]
    pub report_unused_disable_directives: Severity,
}

impl Default for LintConfig {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            rules: RuleConfigs::default(),
            ignore_patterns: Vec::new(),
            overrides: Vec::new(),
            report_unused_disable_directives: default_report_unused_disable_directives(),
        }
    }
}

impl LintConfig {
    /// Mirrors `plugin.configs.recommended` from `eslint-plugin-formatjs`.
    pub fn recommended() -> Self {
        let mut cfg = Self::default();
        cfg.rules.no_offset = RuleEntry::error();
        cfg.rules.enforce_default_message = RuleEntry::with(Severity::Error, LiteralMode::Literal);
        cfg.rules.enforce_description = RuleEntry::with(Severity::Error, LiteralMode::Literal);
        cfg.rules.enforce_placeholders = RuleEntry::error();
        cfg.rules.no_emoji = RuleEntry::error();
        cfg.rules.no_multiple_whitespaces = RuleEntry::error();
        cfg.rules.no_multiple_plurals = RuleEntry::error();
        cfg.rules.no_complex_selectors =
            RuleEntry::with(Severity::Error, NoComplexSelectorsOptions { limit: 20 });
        cfg.rules.no_useless_message = RuleEntry::error();
        cfg.rules.prefer_pound_in_plural = RuleEntry::error();
        cfg.rules.no_missing_icu_plural_one_placeholders = RuleEntry::error();
        cfg.rules.enforce_plural_rules = RuleEntry::with(
            Severity::Error,
            EnforcePluralRulesOptions {
                one: Some(true),
                other: Some(true),
                ..Default::default()
            },
        );
        cfg.rules.no_literal_string_in_jsx = RuleEntry::with(
            Severity::Warn,
            NoLiteralStringInJsxOptions {
                props: PropPatterns {
                    include: vec![["*".to_string(), "{label,placeholder,title}".to_string()]],
                    exclude: Vec::new(),
                },
                children: IncludeExcludePatterns::default(),
                values: ValuePatterns::default(),
            },
        );
        cfg.rules.blocklist_elements = RuleEntry::with(
            Severity::Error,
            BlocklistElementsOptions {
                elements: vec![
                    BlocklistElementItem::Simple("selectordinal".to_string()),
                    BlocklistElementItem::SelectAllow {
                        kind: "select".to_string(),
                        allow: BlocklistSelectAllow {
                            variable: Some("gender".to_string()),
                            options: Some(vec![
                                "male".to_string(),
                                "female".to_string(),
                                "other".to_string(),
                            ]),
                        },
                    },
                ],
            },
        );
        cfg.rules.prefer_full_sentence = RuleEntry::error();
        cfg
    }

    /// Mirrors `plugin.configs.strict` from `eslint-plugin-formatjs`.
    pub fn strict() -> Self {
        let mut cfg = Self::recommended();
        cfg.rules.enforce_id = RuleEntry::with(
            Severity::Error,
            EnforceIdOptions {
                id_interpolation_pattern: Some("[sha512:contenthash:base64:10]".to_string()),
                id_whitelist: None,
            },
        );
        cfg.rules.no_literal_string_in_jsx = RuleEntry::with(
            Severity::Error,
            NoLiteralStringInJsxOptions {
                props: PropPatterns {
                    include: vec![["*".to_string(), "{label,placeholder,title}".to_string()]],
                    exclude: Vec::new(),
                },
                children: IncludeExcludePatterns::default(),
                values: ValuePatterns::default(),
            },
        );
        cfg.rules.no_literal_number_symbol = RuleEntry::error();
        cfg.rules.no_count_without_plural = RuleEntry::error();
        cfg.rules.no_literal_template_placeholder = RuleEntry::error();
        cfg.rules.no_plural_one_without_count = RuleEntry::error();
        cfg
    }

    /// Parse an ESLint / `.oxlintrc.json`-style JSON or JSONC config containing `rules`
    /// (with `"formatjs/<rule>"` keys), optional `settings.formatjs`,
    /// `ignorePatterns`, and per-path `overrides`.
    ///
    /// Supports JSONC features: `//` line comments, `/* ... */` block comments,
    /// and trailing commas before `}` or `]`.
    pub fn from_oxlintrc_json(raw: &str) -> anyhow::Result<Self> {
        let stripped = strip_jsonc(raw)?;
        let root: Value = serde_json::from_str(&stripped)?;
        let mut cfg = Self::default();

        if let Some(settings_val) = root.get("settings") {
            let target = settings_val.get("formatjs").unwrap_or(settings_val);
            if let Ok(s) = serde_json::from_value::<Settings>(target.clone()) {
                cfg.settings = s;
            }
        }

        if let Some(rules_map) = root.get("rules").and_then(|v| v.as_object()) {
            apply_formatjs_rules_map(&mut cfg.rules, rules_map);
        }

        if let Some(v) = root.get("reportUnusedDisableDirectives") {
            cfg.report_unused_disable_directives = match v {
                Value::Bool(true) => Severity::Error,
                Value::Bool(false) => Severity::Off,
                other => parse_severity(other),
            };
        }

        if let Some(ignores) = root.get("ignorePatterns").and_then(|v| v.as_array()) {
            for item in ignores {
                if let Some(pat) = item.as_str() {
                    cfg.ignore_patterns.push(pat.to_string());
                }
            }
        }

        if let Some(overrides) = root.get("overrides").and_then(|v| v.as_array()) {
            for ov in overrides {
                let Some(obj) = ov.as_object() else {
                    continue;
                };
                let files: Vec<String> = obj
                    .get("files")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                let rules: HashMap<String, Value> = obj
                    .get("rules")
                    .and_then(|v| v.as_object())
                    .map(|m| {
                        m.iter()
                            .filter(|(k, _)| k.starts_with("formatjs/"))
                            .map(|(k, v)| (k.clone(), v.clone()))
                            .collect()
                    })
                    .unwrap_or_default();
                if !files.is_empty() && !rules.is_empty() {
                    cfg.overrides.push(ConfigOverride { files, rules });
                }
            }
        }

        Ok(cfg)
    }

    /// Returns `true` if `rel_path` matches any entry in `ignore_patterns`.
    pub fn is_ignored(&self, rel_path: &str) -> bool {
        if self.ignore_patterns.is_empty() {
            return false;
        }
        let norm = normalize_rel_path(rel_path);
        self.ignore_patterns
            .iter()
            .any(|pat| matches_oxlint_pattern(pat, &norm))
    }

    /// Resolve the effective `LintConfig` for `rel_path` by applying all matching
    /// `overrides` in declaration order.
    pub fn for_file(&self, rel_path: &str) -> Self {
        if self.overrides.is_empty() {
            return self.clone();
        }
        let norm = normalize_rel_path(rel_path);
        let mut resolved = Self {
            settings: self.settings.clone(),
            rules: self.rules.clone(),
            ignore_patterns: Vec::new(),
            overrides: Vec::new(),
            report_unused_disable_directives: self.report_unused_disable_directives,
        };
        for ov in &self.overrides {
            if ov
                .files
                .iter()
                .any(|pat| matches_oxlint_pattern(pat, &norm))
            {
                for (k, v) in &ov.rules {
                    if let Some(rule_name) = k.strip_prefix("formatjs/") {
                        let (sev, opt_val) = parse_rule_value(v);
                        apply_rule_config(&mut resolved.rules, rule_name, sev, opt_val);
                    }
                }
            }
        }
        resolved
    }
}

fn normalize_rel_path(path: &str) -> String {
    let s = path.replace('\\', "/");
    s.trim_start_matches("./").to_string()
}

fn matches_oxlint_pattern(pattern: &str, norm_path: &str) -> bool {
    let pat = pattern.replace('\\', "/");
    let pat = pat.trim_start_matches("./");
    if fast_glob::glob_match(pat, norm_path) {
        return true;
    }
    // Support directory-style ignore patterns like `dist/` or `node_modules`.
    if !pat.contains(['*', '?', '[', '{']) {
        let trimmed = pat.trim_end_matches('/');
        if norm_path == trimmed || norm_path.starts_with(&format!("{trimmed}/")) {
            return true;
        }
    }
    // Support basename-style globs like `*.generated.ts` matching nested paths.
    if !pat.contains('/') && fast_glob::glob_match(&format!("**/{pat}"), norm_path) {
        return true;
    }
    false
}

fn apply_formatjs_rules_map(rules: &mut RuleConfigs, rules_map: &serde_json::Map<String, Value>) {
    for (k, v) in rules_map {
        let Some(rule_name) = k.strip_prefix("formatjs/") else {
            continue;
        };
        let (sev, opt_val) = parse_rule_value(v);
        apply_rule_config(rules, rule_name, sev, opt_val);
    }
}

fn parse_severity(v: &Value) -> Severity {
    match v {
        Value::String(s) => match s.as_str() {
            "error" => Severity::Error,
            "warn" | "warning" => Severity::Warn,
            _ => Severity::Off,
        },
        Value::Number(n) => match n.as_u64() {
            Some(2) => Severity::Error,
            Some(1) => Severity::Warn,
            _ => Severity::Off,
        },
        _ => Severity::Off,
    }
}

fn parse_rule_value(v: &Value) -> (Severity, Option<&Value>) {
    if let Some(arr) = v.as_array() {
        let sev = arr.first().map(parse_severity).unwrap_or(Severity::Off);
        (sev, arr.get(1))
    } else {
        (parse_severity(v), None)
    }
}

fn apply_rule_config(rules: &mut RuleConfigs, name: &str, severity: Severity, opt: Option<&Value>) {
    match name {
        "blocklist-elements" => {
            let elements = opt
                .and_then(|v| serde_json::from_value::<Vec<BlocklistElementItem>>(v.clone()).ok())
                .unwrap_or_default();
            rules.blocklist_elements =
                RuleEntry::with(severity, BlocklistElementsOptions { elements });
        }
        "enforce-default-message" => {
            let mode = opt
                .and_then(|v| serde_json::from_value::<LiteralMode>(v.clone()).ok())
                .unwrap_or_default();
            rules.enforce_default_message = RuleEntry::with(severity, mode);
        }
        "enforce-description" => {
            let mode = opt
                .and_then(|v| serde_json::from_value::<LiteralMode>(v.clone()).ok())
                .unwrap_or_default();
            rules.enforce_description = RuleEntry::with(severity, mode);
        }
        "enforce-id" => {
            let opts = opt
                .and_then(|v| serde_json::from_value::<EnforceIdOptions>(v.clone()).ok())
                .unwrap_or_default();
            rules.enforce_id = RuleEntry::with(severity, opts);
        }
        "enforce-message-types" => {
            let opts = opt
                .and_then(|v| serde_json::from_value::<EnforceMessageTypesOptions>(v.clone()).ok())
                .unwrap_or_default();
            rules.enforce_message_types = RuleEntry::with(severity, opts);
        }
        "enforce-placeholders" => {
            let opts = opt
                .and_then(|v| serde_json::from_value::<EnforcePlaceholdersOptions>(v.clone()).ok())
                .unwrap_or_default();
            rules.enforce_placeholders = RuleEntry::with(severity, opts);
        }
        "enforce-plural-rules" => {
            let opts = opt
                .and_then(|v| serde_json::from_value::<EnforcePluralRulesOptions>(v.clone()).ok())
                .unwrap_or_default();
            rules.enforce_plural_rules = RuleEntry::with(severity, opts);
        }
        "no-camel-case" => rules.no_camel_case = RuleEntry::with(severity, ()),
        "no-complex-selectors" => {
            let opts = opt
                .and_then(|v| serde_json::from_value::<NoComplexSelectorsOptions>(v.clone()).ok())
                .unwrap_or_default();
            rules.no_complex_selectors = RuleEntry::with(severity, opts);
        }
        "no-count-without-plural" => {
            let opts = opt
                .and_then(|v| serde_json::from_value::<NoCountWithoutPluralOptions>(v.clone()).ok())
                .unwrap_or_default();
            rules.no_count_without_plural = RuleEntry::with(severity, opts);
        }
        "no-emoji" => {
            let opts = opt
                .and_then(|v| serde_json::from_value::<NoEmojiOptions>(v.clone()).ok())
                .unwrap_or_default();
            rules.no_emoji = RuleEntry::with(severity, opts);
        }
        "no-hardcoded-currency" => rules.no_hardcoded_currency = RuleEntry::with(severity, ()),
        "no-hardcoded-locale" => rules.no_hardcoded_locale = RuleEntry::with(severity, ()),
        "no-id" => rules.no_id = RuleEntry::with(severity, ()),
        "no-invalid-icu" => rules.no_invalid_icu = RuleEntry::with(severity, ()),
        "no-literal-number-symbol" => {
            rules.no_literal_number_symbol = RuleEntry::with(severity, ())
        }
        "no-literal-string-in-jsx" => {
            let opts = opt
                .and_then(|v| serde_json::from_value::<NoLiteralStringInJsxOptions>(v.clone()).ok())
                .unwrap_or_default();
            rules.no_literal_string_in_jsx = RuleEntry::with(severity, opts);
        }
        "no-literal-string-in-object" => {
            let opts = opt
                .and_then(|v| {
                    serde_json::from_value::<NoLiteralStringInObjectOptions>(v.clone()).ok()
                })
                .unwrap_or_default();
            rules.no_literal_string_in_object = RuleEntry::with(severity, opts);
        }
        "no-literal-template-placeholder" => {
            rules.no_literal_template_placeholder = RuleEntry::with(severity, ())
        }
        "no-manual-plural" => rules.no_manual_plural = RuleEntry::with(severity, ()),
        "no-message-concat" => rules.no_message_concat = RuleEntry::with(severity, ()),
        "no-missing-icu-plural-one-placeholders" => {
            rules.no_missing_icu_plural_one_placeholders = RuleEntry::with(severity, ())
        }
        "no-multiple-plurals" => rules.no_multiple_plurals = RuleEntry::with(severity, ()),
        "no-multiple-whitespaces" => rules.no_multiple_whitespaces = RuleEntry::with(severity, ()),
        "no-native-locale-format" => rules.no_native_locale_format = RuleEntry::with(severity, ()),
        "no-offset" => rules.no_offset = RuleEntry::with(severity, ()),
        "no-plural-one-without-count" => {
            rules.no_plural_one_without_count = RuleEntry::with(severity, ())
        }
        "no-unlocalized-sort" => rules.no_unlocalized_sort = RuleEntry::with(severity, ()),
        "no-useless-message" => rules.no_useless_message = RuleEntry::with(severity, ()),
        "prefer-formatted-message" => {
            rules.prefer_formatted_message = RuleEntry::with(severity, ())
        }
        "prefer-full-sentence" => {
            let options = opt
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            rules.prefer_full_sentence = RuleEntry::with(severity, options);
        }
        "prefer-pound-in-plural" => rules.prefer_pound_in_plural = RuleEntry::with(severity, ()),
        _ => {}
    }
}

/// Preprocess a JSONC document into standard JSON by stripping `//` line comments,
/// `/* ... */` block comments, and trailing commas before `}` or `]` while preserving
/// string literals, escape sequences, and line numbers.
fn strip_jsonc(raw: &str) -> anyhow::Result<String> {
    let input = raw.strip_prefix('\u{FEFF}').unwrap_or(raw);
    let without_comments = strip_jsonc_comments(input)?;
    Ok(strip_trailing_commas(&without_comments))
}

fn strip_jsonc_comments(input: &str) -> anyhow::Result<String> {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    let mut in_string = false;
    let mut escaped = false;

    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }

        if c == '"' {
            in_string = true;
            out.push(c);
            continue;
        }

        if c == '/' {
            match chars.peek() {
                Some('/') => {
                    chars.next();
                    out.push(' ');
                    out.push(' ');
                    while let Some(&next) = chars.peek() {
                        if next == '\n' || next == '\r' {
                            break;
                        }
                        chars.next();
                        out.push(' ');
                    }
                    continue;
                }
                Some('*') => {
                    chars.next();
                    out.push(' ');
                    out.push(' ');
                    let mut closed = false;
                    while let Some(bc) = chars.next() {
                        if bc == '*' && chars.peek() == Some(&'/') {
                            chars.next();
                            out.push(' ');
                            out.push(' ');
                            closed = true;
                            break;
                        }
                        if bc == '\n' || bc == '\r' {
                            out.push(bc);
                        } else {
                            out.push(' ');
                        }
                    }
                    if !closed {
                        bail!("Unterminated block comment in JSONC config");
                    }
                    continue;
                }
                _ => {}
            }
        }

        out.push(c);
    }

    Ok(out)
}

fn strip_trailing_commas(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut in_string = false;
    let mut escaped = false;

    for (idx, c) in input.char_indices() {
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }

        if c == '"' {
            in_string = true;
            out.push(c);
            continue;
        }

        if c == ',' {
            let mut lookahead = idx + 1;
            while lookahead < bytes.len()
                && matches!(bytes[lookahead], b' ' | b'\t' | b'\n' | b'\r')
            {
                lookahead += 1;
            }
            if lookahead < bytes.len() && matches!(bytes[lookahead], b'}' | b']') {
                out.push(' ');
                continue;
            }
        }

        out.push(c);
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn jsonc_line_and_block_comments_and_trailing_commas() {
        let raw = r#"
        // Leading line comment
        {
          /* Block comment before settings */
          "settings": {
            "formatjs": {
              "additionalComponentNames": [
                "CustomMessage", // inline comment after array item
              ],
              /* Multi-line
                 block comment */
              "additionalFunctionNames": ["t", /* trailing comment */],
            },
          },
          "ignorePatterns": [
            "**/__generated__/**", // trailing comma with inline comment
          ],
          "rules": {
            "formatjs/no-offset": "error",
            "formatjs/enforce-id": [
              "error",
              {
                "idInterpolationPattern": "[sha512:contenthash:base64:10]",
              },
            ],
          },
        } // trailing line comment without newline"#;

        let cfg = LintConfig::from_oxlintrc_json(raw).expect("JSONC config should parse");
        assert_eq!(
            cfg.settings.additional_component_names,
            vec!["CustomMessage"]
        );
        assert_eq!(cfg.settings.additional_function_names, vec!["t"]);
        assert_eq!(cfg.ignore_patterns, vec!["**/__generated__/**"]);
        assert_eq!(cfg.rules.no_offset.severity, Severity::Error);
        assert_eq!(cfg.rules.enforce_id.severity, Severity::Error);
        assert_eq!(
            cfg.rules
                .enforce_id
                .options
                .id_interpolation_pattern
                .as_deref(),
            Some("[sha512:contenthash:base64:10]")
        );
    }

    #[test]
    fn jsonc_preserves_comment_like_sequences_and_escapes_in_strings() {
        let raw = r#"{
          // /* block opener inside line comment does not start block comment
          /* // line comment inside block comment does not swallow closer */
          "settings": {
            "formatjs": {
              "additionalComponentNames": [
                "https://example.com",
                "/* not a comment */",
                "escaped \" // still inside string",
                "trailing backslash \\", // real comment after escaped backslash
                "comma before brace , }",
                "comma before bracket , ]",
              ]
            }
          },
          "rules": {
            "formatjs/enforce-id": [
              "error",
              {
                "idWhitelist": ["^https://example\\.com/.*$", "^/\\*.*\\*/$"],
              }
            ]
          }
        }"#;

        let cfg = LintConfig::from_oxlintrc_json(raw).expect("JSONC with strings should parse");
        assert_eq!(
            cfg.settings.additional_component_names,
            vec![
                "https://example.com",
                "/* not a comment */",
                "escaped \" // still inside string",
                "trailing backslash \\",
                "comma before brace , }",
                "comma before bracket , ]",
            ]
        );
        assert_eq!(
            cfg.rules.enforce_id.options.id_whitelist,
            Some(vec![
                "^https://example\\.com/.*$".to_string(),
                "^/\\*.*\\*/$".to_string(),
            ])
        );
    }

    #[test]
    fn jsonc_rejects_unterminated_block_comment_and_invalid_json() {
        assert!(LintConfig::from_oxlintrc_json(r#"{ "rules": {} } /* unterminated"#).is_err());
        assert!(LintConfig::from_oxlintrc_json(r#"{ "ignorePatterns": ["a", ,] }"#).is_err());
    }

    #[test]
    fn jsonc_handles_utf8_bom() {
        let raw = "\u{FEFF}// comment\n{ \"rules\": { \"formatjs/no-offset\": \"error\", } }";
        let cfg = LintConfig::from_oxlintrc_json(raw).expect("BOM JSONC should parse");
        assert_eq!(cfg.rules.no_offset.severity, Severity::Error);
    }

    #[test]
    fn find_nearest_config_discovers_jsonc_and_walks_upward() {
        let dir = tempdir().unwrap();
        let nested = dir.path().join("packages").join("app").join("src");
        fs::create_dir_all(&nested).unwrap();

        let jsonc_path = dir.path().join(".formatjsrc.jsonc");
        fs::write(&jsonc_path, "// config\n{ \"rules\": {} }").unwrap();

        let found = find_nearest_config(&nested).expect("should discover .formatjsrc.jsonc");
        assert_eq!(found, fs::canonicalize(&jsonc_path).unwrap());

        // When a closer directory has .formatjsrc.json, it takes precedence over parent .formatjsrc.jsonc.
        let closer_json = dir
            .path()
            .join("packages")
            .join("app")
            .join(".formatjsrc.json");
        fs::write(&closer_json, "{ \"rules\": {} }").unwrap();
        let found_closer = find_nearest_config(&nested).expect("should discover closer config");
        assert_eq!(found_closer, fs::canonicalize(&closer_json).unwrap());
    }

    #[test]
    fn report_unused_disable_directives_defaults_to_error_and_parses_config() {
        let default_cfg = LintConfig::from_oxlintrc_json(r#"{ "rules": {} }"#).unwrap();
        assert_eq!(
            default_cfg.report_unused_disable_directives,
            Severity::Error
        );

        let off_cfg = LintConfig::from_oxlintrc_json(
            r#"{ "reportUnusedDisableDirectives": "off", "overrides": [{ "files": ["src/**"], "rules": { "formatjs/no-id": "error" } }] }"#,
        )
        .unwrap();
        assert_eq!(off_cfg.report_unused_disable_directives, Severity::Off);
        assert_eq!(
            off_cfg
                .for_file("src/a.tsx")
                .report_unused_disable_directives,
            Severity::Off
        );

        let warn_cfg =
            LintConfig::from_oxlintrc_json(r#"{ "reportUnusedDisableDirectives": "warn" }"#)
                .unwrap();
        assert_eq!(warn_cfg.report_unused_disable_directives, Severity::Warn);

        let bool_false =
            LintConfig::from_oxlintrc_json(r#"{ "reportUnusedDisableDirectives": false }"#)
                .unwrap();
        assert_eq!(bool_false.report_unused_disable_directives, Severity::Off);

        let bool_true =
            LintConfig::from_oxlintrc_json(r#"{ "reportUnusedDisableDirectives": true }"#).unwrap();
        assert_eq!(bool_true.report_unused_disable_directives, Severity::Error);
    }
}
