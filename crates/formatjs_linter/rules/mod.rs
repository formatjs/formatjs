pub mod descriptor_literal;
pub mod icu;
pub mod message_concat;
pub mod message_types;
pub mod message_types_gen;
pub mod native_locale_format;
pub mod plural_placeholder;

use crate::config::LintConfig;
use crate::diagnostic::LintDiagnostic;
use crate::type_context::FileTypeContext;
use crate::util::{MessageDescriptorNodeInfo, is_intl_format_message_call};
use formatjs_icu_messageformat_parser::{MessageFormatElement, Parser as IcuParser, ParserOptions};
use oxc_ast::ast::CallExpression;

/// Context passed into rule checks for a single source file.
pub struct LintContext<'a> {
    pub source: &'a str,
    pub config: &'a LintConfig,
    pub diagnostics: Vec<LintDiagnostic>,
    pub type_ctx: Option<FileTypeContext<'a>>,
}

impl<'a> LintContext<'a> {
    pub fn new(source: &'a str, config: &'a LintConfig) -> Self {
        Self::new_with_types(source, config, None)
    }

    pub fn new_with_types(
        source: &'a str,
        config: &'a LintConfig,
        type_ctx: Option<FileTypeContext<'a>>,
    ) -> Self {
        Self {
            source,
            config,
            diagnostics: Vec::new(),
            type_ctx,
        }
    }

    pub fn report(&mut self, diagnostic: LintDiagnostic) {
        self.diagnostics.push(diagnostic);
    }

    /// Returns `true` if `call` invokes `formatMessage` / `$formatMessage` / configured
    /// `additionalFunctionNames` syntactically, OR resolves via `tsrs` to `IntlShape.formatMessage`
    /// / `IntlFormatters.formatMessage` (including aliased/destructured helpers).
    pub fn is_format_message_call(&mut self, call: &CallExpression<'_>) -> bool {
        if is_intl_format_message_call(call, &self.config.settings) {
            return true;
        }
        self.type_ctx
            .as_mut()
            .is_some_and(|tc| tc.is_intl_format_message_callee(call))
    }

    /// Run all message-descriptor-based rules (both descriptor rules and ICU AST rules)
    /// against an extracted `MessageDescriptorNodeInfo`.
    pub fn check_message_descriptor(&mut self, info: &MessageDescriptorNodeInfo) {
        // 1. Descriptor-level rules (id, defaultMessage, description presence & format)
        descriptor_literal::check_descriptor_rules(self, info);

        // 2. If there is a static `defaultMessage`, parse ICU once and run ICU-based rules
        let Some(default_msg) = info.message.default_message.as_deref() else {
            return;
        };

        let target_span = info
            .default_message_prop
            .as_ref()
            .map(|p| p.prop_span)
            .unwrap_or(info.message_node_span);

        let parse_opts = ParserOptions {
            ignore_tag: self.config.settings.ignore_tag,
            ..ParserOptions::default()
        };

        let parsed = IcuParser::new(default_msg, parse_opts).parse();
        match parsed {
            Ok(ast) => {
                icu::check_icu_rules(self, info, &ast, target_span);
                plural_placeholder::check_plural_placeholder_rules(self, info, &ast, target_span);
            }
            Err(err) => {
                icu::report_invalid_icu(self, target_span, &err.to_string());
            }
        }
    }
}

/// Helper to iterate over all ICU elements recursively, calling `f` on every element.
pub fn walk_icu_elements(
    elements: &[MessageFormatElement],
    f: &mut impl FnMut(&MessageFormatElement),
) {
    for el in elements {
        f(el);
        match el {
            MessageFormatElement::Plural(p) => {
                for opt in p.options.values() {
                    walk_icu_elements(&opt.value, f);
                }
            }
            MessageFormatElement::Select(s) => {
                for opt in s.options.values() {
                    walk_icu_elements(&opt.value, f);
                }
            }
            MessageFormatElement::Tag(t) => {
                walk_icu_elements(&t.children, f);
            }
            _ => {}
        }
    }
}
