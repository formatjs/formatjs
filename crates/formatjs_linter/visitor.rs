use crate::config::LintConfig;
use crate::diagnostic::LintDiagnostic;
use crate::directives::DisableDirectives;
use crate::rules::{
    LintContext, descriptor_literal, message_types, message_types_gen, plural_placeholder,
};
use crate::type_context::FileTypeContext;
use crate::util::{extract_message_from_jsx_opening, extract_messages_from_call};
use oxc::ast_visit::{Visit, walk};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    CallExpression, JSXAttribute, JSXChild, JSXElement, JSXOpeningElement, ObjectExpression,
    Program,
};
use oxc_parser::Parser;
use oxc_span::{SourceType, Span};
use std::collections::HashSet;

/// Pure `oxc_ast` visitor implementing all FormatJS lint rules.
///
/// Designed to be reused directly inside:
/// - `formatjs lint` CLI (`crates/formatjs_cli`)
/// - custom `oxlint` binaries or any `oxc`-based linter via `Visit<'a>`
pub struct FormatJsVisitor<'a> {
    ctx: LintContext<'a>,
    /// Depth inside JSX expression containers (used by `prefer-formatted-message`).
    jsx_expr_depth: usize,
    /// Object spans already recognized as FormatJS message descriptors so
    /// `no-literal-string-in-object` does not double-flag them.
    message_descriptor_spans: HashSet<Span>,
    /// CallExpression spans already handled by TypeScript `enforce-message-types`
    /// contract verification/generation.
    handled_message_type_calls: HashSet<Span>,
}

impl<'a> FormatJsVisitor<'a> {
    pub fn new(source: &'a str, config: &'a LintConfig) -> Self {
        Self::new_with_types(source, config, None)
    }

    pub fn new_with_types(
        source: &'a str,
        config: &'a LintConfig,
        type_ctx: Option<FileTypeContext<'a>>,
    ) -> Self {
        Self {
            ctx: LintContext::new_with_types(source, config, type_ctx),
            jsx_expr_depth: 0,
            message_descriptor_spans: HashSet::new(),
            handled_message_type_calls: HashSet::new(),
        }
    }

    /// Consume the visitor and return all collected diagnostics sorted by source span.
    pub fn into_diagnostics(mut self) -> Vec<LintDiagnostic> {
        self.ctx
            .diagnostics
            .sort_by_key(|d| (d.start, d.end, d.rule));
        self.ctx.diagnostics
    }

    /// Borrow collected diagnostics so far (useful when embedding inside another visitor).
    pub fn diagnostics(&self) -> &[LintDiagnostic] {
        &self.ctx.diagnostics
    }

    /// Mutable access to diagnostics.
    pub fn diagnostics_mut(&mut self) -> &mut Vec<LintDiagnostic> {
        &mut self.ctx.diagnostics
    }
}

impl<'a> Visit<'a> for FormatJsVisitor<'a> {
    fn visit_program(&mut self, program: &Program<'a>) {
        if self
            .ctx
            .config
            .rules
            .enforce_message_types
            .severity
            .is_enabled()
            && program.source_type.is_typescript()
        {
            self.handled_message_type_calls =
                message_types_gen::check_program_message_types(&mut self.ctx, program);
        }
        walk::walk_program(self, program);
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        let messages = extract_messages_from_call(call, &self.ctx.config.settings);
        if messages.is_empty()
            && self
                .ctx
                .config
                .rules
                .enforce_placeholders
                .severity
                .is_enabled()
        {
            plural_placeholder::check_typed_descriptor_placeholders(&mut self.ctx, call);
        }
        for info in &messages {
            self.message_descriptor_spans.insert(info.message_node_span);
            self.ctx.check_message_descriptor(info);
        }

        if self
            .ctx
            .config
            .rules
            .prefer_formatted_message
            .severity
            .is_enabled()
        {
            plural_placeholder::check_prefer_formatted_message(
                &mut self.ctx,
                call,
                self.jsx_expr_depth > 0,
            );
        }

        if self
            .ctx
            .config
            .rules
            .enforce_message_types
            .severity
            .is_enabled()
            && !self.handled_message_type_calls.contains(&call.span)
        {
            message_types::check_call_message_types(&mut self.ctx, call);
        }

        walk::walk_call_expression(self, call);
    }

    fn visit_jsx_opening_element(&mut self, opening: &JSXOpeningElement<'a>) {
        if let Some(info) = extract_message_from_jsx_opening(opening, &self.ctx.config.settings) {
            self.ctx.check_message_descriptor(&info);
        }

        if self
            .ctx
            .config
            .rules
            .enforce_message_types
            .severity
            .is_enabled()
        {
            message_types::check_jsx_message_types(&mut self.ctx, opening);
        }

        walk::walk_jsx_opening_element(self, opening);
    }

    fn visit_jsx_element(&mut self, el: &JSXElement<'a>) {
        if self
            .ctx
            .config
            .rules
            .no_literal_string_in_jsx
            .severity
            .is_enabled()
        {
            descriptor_literal::check_no_literal_string_in_jsx(&mut self.ctx, el);
        }
        walk::walk_jsx_element(self, el);
    }

    fn visit_jsx_attribute(&mut self, attr: &JSXAttribute<'a>) {
        // Expressions inside JSX attributes (e.g. `aria-label={intl.formatMessage(...)}`)
        // are NOT JSX children; reset depth while walking the attribute value.
        let prev = self.jsx_expr_depth;
        self.jsx_expr_depth = 0;
        walk::walk_jsx_attribute(self, attr);
        self.jsx_expr_depth = prev;
    }

    fn visit_jsx_child(&mut self, child: &JSXChild<'a>) {
        if matches!(child, JSXChild::ExpressionContainer(_)) {
            self.jsx_expr_depth += 1;
            walk::walk_jsx_child(self, child);
            self.jsx_expr_depth -= 1;
        } else {
            walk::walk_jsx_child(self, child);
        }
    }

    fn visit_object_expression(&mut self, obj: &ObjectExpression<'a>) {
        if self
            .ctx
            .config
            .rules
            .no_literal_string_in_object
            .severity
            .is_enabled()
        {
            let is_desc = self.message_descriptor_spans.contains(&obj.span);
            descriptor_literal::check_no_literal_string_in_object(&mut self.ctx, obj, is_desc);
        }
        walk::walk_object_expression(self, obj);
    }
}

/// Lint an already-parsed `oxc_ast::ast::Program` using `FormatJsVisitor`.
pub fn lint_program<'a>(
    program: &Program<'a>,
    source: &'a str,
    config: &'a LintConfig,
) -> Vec<LintDiagnostic> {
    lint_program_with_types(program, source, config, None)
}

/// Lint an already-parsed `oxc_ast::ast::Program` with optional `tsrs` type-checking context.
pub fn lint_program_with_types<'a>(
    program: &Program<'a>,
    source: &'a str,
    config: &'a LintConfig,
    type_ctx: Option<FileTypeContext<'a>>,
) -> Vec<LintDiagnostic> {
    let mut visitor = FormatJsVisitor::new_with_types(source, config, type_ctx);
    visitor.visit_program(program);
    let mut diagnostics = visitor.into_diagnostics();
    if !diagnostics.is_empty() && !program.comments.is_empty() {
        let directives = DisableDirectives::from_comments(source, &program.comments);
        diagnostics.retain(|d| !directives.is_disabled(source, d.start, d.end, d.rule));
    }
    diagnostics
}

/// Parse `source` with `oxc_parser` and run all enabled FormatJS lint rules.
pub fn lint_source(
    source: &str,
    source_type: SourceType,
    config: &LintConfig,
) -> Vec<LintDiagnostic> {
    lint_source_with_types(source, source_type, config, None)
}

/// Parse `source` with `oxc_parser` and run all enabled FormatJS lint rules with optional
/// `tsrs` type-checking context.
pub fn lint_source_with_types(
    source: &str,
    source_type: SourceType,
    config: &LintConfig,
    type_ctx: Option<FileTypeContext<'_>>,
) -> Vec<LintDiagnostic> {
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, source_type).parse();
    lint_program_with_types(&ret.program, source, config, type_ctx)
}
