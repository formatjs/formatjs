use crate::diagnostic::Severity;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// All 26 lint rule names supported by `formatjs_linter` (matching `eslint-plugin-formatjs`).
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
    "no-id",
    "no-invalid-icu",
    "no-literal-number-symbol",
    "no-literal-string-in-jsx",
    "no-literal-string-in-object",
    "no-literal-template-placeholder",
    "no-missing-icu-plural-one-placeholders",
    "no-multiple-plurals",
    "no-multiple-whitespaces",
    "no-offset",
    "no-plural-one-without-count",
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
#[serde(rename_all = "camelCase")]
pub struct NoLiteralStringInJsxOptions {
    #[serde(default)]
    pub props: PropPatterns,
    #[serde(default)]
    pub children: IncludeExcludePatterns,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NoLiteralStringInObjectOptions {
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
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
    pub no_id: RuleEntry,
    pub no_invalid_icu: RuleEntry,
    pub no_literal_number_symbol: RuleEntry,
    pub no_literal_string_in_jsx: RuleEntry<NoLiteralStringInJsxOptions>,
    pub no_literal_string_in_object: RuleEntry<NoLiteralStringInObjectOptions>,
    pub no_literal_template_placeholder: RuleEntry,
    pub no_missing_icu_plural_one_placeholders: RuleEntry,
    pub no_multiple_plurals: RuleEntry,
    pub no_multiple_whitespaces: RuleEntry,
    pub no_offset: RuleEntry,
    pub no_plural_one_without_count: RuleEntry,
    pub no_useless_message: RuleEntry,
    pub prefer_formatted_message: RuleEntry,
    pub prefer_full_sentence: RuleEntry,
    pub prefer_pound_in_plural: RuleEntry,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LintConfig {
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub rules: RuleConfigs,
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
            },
        );
        cfg.rules.no_literal_number_symbol = RuleEntry::error();
        cfg.rules.no_count_without_plural = RuleEntry::error();
        cfg.rules.no_literal_template_placeholder = RuleEntry::error();
        cfg.rules.no_plural_one_without_count = RuleEntry::error();
        cfg
    }

    /// Parse an ESLint / `.oxlintrc.json`-style JSON config containing `rules`
    /// (with `"formatjs/<rule>"` keys) and optional `settings.formatjs`.
    pub fn from_oxlintrc_json(raw: &str) -> anyhow::Result<Self> {
        let root: Value = serde_json::from_str(raw)?;
        let mut cfg = Self::default();

        if let Some(settings_val) = root.get("settings") {
            let target = settings_val.get("formatjs").unwrap_or(settings_val);
            if let Ok(s) = serde_json::from_value::<Settings>(target.clone()) {
                cfg.settings = s;
            }
        }

        if let Some(rules_map) = root
            .get("rules")
            .and_then(|v| v.as_object())
            .cloned()
            .map(|m| m.into_iter().collect::<HashMap<String, Value>>())
        {
            for (k, v) in rules_map {
                let Some(rule_name) = k.strip_prefix("formatjs/") else {
                    continue;
                };
                let (sev, opt_val) = parse_rule_value(&v);
                apply_rule_config(&mut cfg.rules, rule_name, sev, opt_val);
            }
        }

        Ok(cfg)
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
        "no-missing-icu-plural-one-placeholders" => {
            rules.no_missing_icu_plural_one_placeholders = RuleEntry::with(severity, ())
        }
        "no-multiple-plurals" => rules.no_multiple_plurals = RuleEntry::with(severity, ()),
        "no-multiple-whitespaces" => rules.no_multiple_whitespaces = RuleEntry::with(severity, ()),
        "no-offset" => rules.no_offset = RuleEntry::with(severity, ()),
        "no-plural-one-without-count" => {
            rules.no_plural_one_without_count = RuleEntry::with(severity, ())
        }
        "no-useless-message" => rules.no_useless_message = RuleEntry::with(severity, ()),
        "prefer-formatted-message" => {
            rules.prefer_formatted_message = RuleEntry::with(severity, ())
        }
        "prefer-full-sentence" => rules.prefer_full_sentence = RuleEntry::with(severity, ()),
        "prefer-pound-in-plural" => rules.prefer_pound_in_plural = RuleEntry::with(severity, ()),
        _ => {}
    }
}
