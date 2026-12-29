//! Native Rust linter for FormatJS message descriptors.
//!
//! # Migrating from 0.8 to 1.0
//!
//! `enforce-id` now decodes HTML entities in JSX attributes before it computes an ID, as JSX
//! compilers do. The expected ID of a message such as `defaultMessage="Fish &amp; chips"`
//! changes. Run the autofix, then extract your messages again.

pub mod config;
pub mod diagnostic;
pub mod directives;
pub mod id_generator;
pub mod rules;
pub mod type_context;
pub mod util;
pub mod visitor;

pub use config::{
    ALL_RULE_NAMES, CONFIG_FILE_NAMES, ConfigOverride, LintConfig, RuleConfigs, RuleEntry,
    Settings, find_nearest_config,
};
pub use diagnostic::{Fix, LintDiagnostic, Severity, TextEdit, apply_fixes, line_col};
pub use directives::UNUSED_DISABLE_DIRECTIVE_RULE;
pub use type_context::{
    CountPlaceholderTypeKind, FileTypeContext, FormatMessageCallResolution,
    NativeLocaleReceiverKind, PlaceholderExpectedType, ResolvedMessageDescriptor, ResolvedProperty,
    TypeCheckOutcome, TypeProject, find_nearest_tsconfig,
};
pub use visitor::{
    FormatJsVisitor, lint_program, lint_program_with_types, lint_source, lint_source_with_types,
};
