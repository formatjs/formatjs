use crate::config::LintConfig;
use crate::diagnostic::LintDiagnostic;
use crate::directives::DisableDirectives;
use crate::rules::{
    LintContext, descriptor_literal, hardcoded_currency, hardcoded_locale, manual_plural,
    message_concat, message_types, message_types_gen, native_locale_format, plural_placeholder,
    unlocalized_sort,
};
use crate::type_context::FileTypeContext;
use crate::util::{
    extract_message_from_jsx_opening, extract_messages_from_call_with_flag, extract_values_info,
    is_formatted_message_jsx,
};
use oxc::ast_visit::{Visit, walk};
use oxc_allocator::Allocator;
use oxc_ast::AstKind;
use oxc_ast::ast::{
    BinaryExpression, BindingPattern, CallExpression, ConditionalExpression, Expression,
    JSXAttribute, JSXAttributeItem, JSXAttributeName, JSXAttributeValue, JSXChild, JSXElement,
    JSXExpression, JSXFragment, JSXOpeningElement, NewExpression, ObjectExpression, Program,
    TaggedTemplateExpression, TemplateLiteral, VariableDeclarator,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType, Span};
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
    /// Stack of enclosing JSX element opening-tag name spans (`None` for fragments), used by
    /// type-aware `prefer-formatted-message` to inspect the parent's `children` prop type.
    jsx_parent_tag_stack: Vec<Option<Span>>,
    /// TypeScript symbol IDs of local variables initialized directly from `formatMessage` / `$t`
    /// calls with object descriptors, used by type-aware `prefer-formatted-message`.
    format_message_var_symbols: HashSet<usize>,
    /// Object spans already recognized as FormatJS message descriptors so
    /// `no-literal-string-in-object` does not double-flag them.
    message_descriptor_spans: HashSet<Span>,
    /// CallExpression spans already handled by TypeScript `enforce-message-types`
    /// contract verification/generation.
    handled_message_type_calls: HashSet<Span>,
    /// Stack of enclosing `TemplateLiteral` expression spans (used by `no-manual-plural` to
    /// detect when a ternary sits alongside the same count expression in a template literal).
    template_expr_spans_stack: Vec<Vec<Span>>,
    /// True only when visiting the immediate `quasi` of a `TaggedTemplateExpression` so
    /// DSL tagged templates (e.g. `sql`, `gql`) are not flagged by `no-hardcoded-currency`.
    in_tagged_template_quasi: bool,
    /// Spans of JSX `{/* ... */}` empty expression containers, used for safe unused-directive autofix.
    jsx_empty_expr_spans: Vec<Span>,
    /// Enclosing AST nodes, outermost first, so rules can see how a value is consumed.
    ancestors: Vec<AstKind<'a>>,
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
            jsx_parent_tag_stack: Vec::new(),
            format_message_var_symbols: HashSet::new(),
            message_descriptor_spans: HashSet::new(),
            handled_message_type_calls: HashSet::new(),
            template_expr_spans_stack: Vec::new(),
            in_tagged_template_quasi: false,
            jsx_empty_expr_spans: Vec::new(),
            ancestors: Vec::new(),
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

    fn check_jsx_referenced_descriptor(&mut self, opening: &JSXOpeningElement<'a>) {
        let mut spread_spans: Vec<Span> = Vec::new();
        let mut values_info = None;

        for attr_item in &opening.attributes {
            match attr_item {
                JSXAttributeItem::SpreadAttribute(spread) => {
                    spread_spans.push(spread.argument.without_parentheses().span());
                }
                JSXAttributeItem::Attribute(attr) => {
                    if let JSXAttributeName::Identifier(ident) = &attr.name
                        && ident.name.as_str() == "values"
                        && let Some(JSXAttributeValue::ExpressionContainer(ec)) = &attr.value
                        && let Some(expr) = ec.expression.as_expression()
                    {
                        values_info = Some(extract_values_info(expr));
                    }
                }
            }
        }

        if spread_spans.is_empty() {
            return;
        }

        let mut resolved_desc = None;
        for &spread_span in spread_spans.iter().rev() {
            if let Some(resolved) = self
                .ctx
                .type_ctx
                .as_mut()
                .and_then(|tc| tc.resolve_referenced_descriptor(spread_span))
            {
                resolved_desc = Some((resolved, spread_span));
                break;
            }
        }

        let Some((resolved, target_span)) = resolved_desc else {
            return;
        };

        let values_unknown = if values_info.is_some() {
            false
        } else if let Some(tc) = self.ctx.type_ctx.as_mut() {
            spread_spans
                .iter()
                .any(|&s| !tc.object_definitely_lacks_property(s, "values"))
        } else {
            true
        };

        self.ctx.check_referenced_message_descriptor(
            &resolved.default_message,
            target_span,
            values_info.as_ref(),
            values_unknown,
        );
    }
}

impl<'a> Visit<'a> for FormatJsVisitor<'a> {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.ancestors.push(kind);
    }

    fn leave_node(&mut self, _kind: AstKind<'a>) {
        self.ancestors.pop();
    }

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
        if self
            .ctx
            .config
            .rules
            .no_message_concat
            .severity
            .is_enabled()
        {
            message_concat::check_program_message_concat(&mut self.ctx, program);
        }
        walk::walk_program(self, program);
    }

    fn visit_variable_declarator(&mut self, decl: &VariableDeclarator<'a>) {
        if self
            .ctx
            .config
            .rules
            .prefer_formatted_message
            .severity
            .is_enabled()
            && self.ctx.type_ctx.is_some()
            && let BindingPattern::BindingIdentifier(id) = &decl.id
            && let Some(init) = &decl.init
            && let Expression::CallExpression(call) = init.without_parentheses()
            && plural_placeholder::is_prefer_formatted_message_source_call(&mut self.ctx, call)
            && let Some(sym_id) = self
                .ctx
                .type_ctx
                .as_mut()
                .and_then(|tc| tc.symbol_id_at_span(id.span))
        {
            self.format_message_var_symbols.insert(sym_id);
        }
        walk::walk_variable_declarator(self, decl);
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        let is_format_message = self.ctx.is_format_message_call(call);
        let messages = extract_messages_from_call_with_flag(
            call,
            &self.ctx.config.settings,
            is_format_message,
        );
        if messages.is_empty()
            && is_format_message
            && self.ctx.type_ctx.is_some()
            && let Some(first_arg) = call.arguments.first().and_then(|a| a.as_expression())
            && !matches!(
                first_arg.without_parentheses(),
                Expression::ObjectExpression(_)
            )
            && let Some(resolved) = self.ctx.type_ctx.as_mut().and_then(|tc| {
                tc.resolve_referenced_descriptor(first_arg.without_parentheses().span())
            })
        {
            let values_info = call
                .arguments
                .get(1)
                .and_then(|a| a.as_expression())
                .map(extract_values_info);
            self.ctx.check_referenced_message_descriptor(
                &resolved.default_message,
                first_arg.without_parentheses().span(),
                values_info.as_ref(),
                false,
            );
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
            let parent_tag = self.jsx_parent_tag_stack.last().copied().flatten();
            plural_placeholder::check_prefer_formatted_message(
                &mut self.ctx,
                call,
                self.jsx_expr_depth > 0,
                parent_tag,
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

        if self
            .ctx
            .config
            .rules
            .no_native_locale_format
            .severity
            .is_enabled()
        {
            native_locale_format::check_no_native_locale_format(
                &mut self.ctx,
                call,
                &self.ancestors,
            );
        }

        if self
            .ctx
            .config
            .rules
            .no_hardcoded_locale
            .severity
            .is_enabled()
        {
            hardcoded_locale::check_no_hardcoded_locale_call(&mut self.ctx, call);
        }

        if self
            .ctx
            .config
            .rules
            .no_unlocalized_sort
            .severity
            .is_enabled()
        {
            unlocalized_sort::check_no_unlocalized_sort(&mut self.ctx, call, &self.ancestors);
        }

        walk::walk_call_expression(self, call);
    }

    fn visit_new_expression(&mut self, new_expr: &NewExpression<'a>) {
        if self
            .ctx
            .config
            .rules
            .no_hardcoded_locale
            .severity
            .is_enabled()
        {
            hardcoded_locale::check_no_hardcoded_locale_new(&mut self.ctx, new_expr);
        }

        walk::walk_new_expression(self, new_expr);
    }

    fn visit_jsx_opening_element(&mut self, opening: &JSXOpeningElement<'a>) {
        let extracted = extract_message_from_jsx_opening(opening, &self.ctx.config.settings);
        let has_inline_default_message = extracted
            .as_ref()
            .is_some_and(|info| info.default_message_prop.is_some());
        if let Some(info) = &extracted {
            self.ctx.check_message_descriptor(info);
        }

        if !has_inline_default_message
            && self.ctx.type_ctx.is_some()
            && is_formatted_message_jsx(opening, &self.ctx.config.settings)
        {
            self.check_jsx_referenced_descriptor(opening);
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
        if self
            .ctx
            .config
            .rules
            .no_hardcoded_currency
            .severity
            .is_enabled()
        {
            hardcoded_currency::check_no_hardcoded_currency_jsx_children(
                &mut self.ctx,
                &el.children,
            );
        }
        self.jsx_parent_tag_stack
            .push(Some(el.opening_element.name.span()));
        walk::walk_jsx_element(self, el);
        self.jsx_parent_tag_stack.pop();
    }

    fn visit_jsx_fragment(&mut self, frag: &JSXFragment<'a>) {
        if self
            .ctx
            .config
            .rules
            .no_hardcoded_currency
            .severity
            .is_enabled()
        {
            hardcoded_currency::check_no_hardcoded_currency_jsx_children(
                &mut self.ctx,
                &frag.children,
            );
        }
        self.jsx_parent_tag_stack.push(None);
        walk::walk_jsx_fragment(self, frag);
        self.jsx_parent_tag_stack.pop();
    }

    fn visit_conditional_expression(&mut self, cond: &ConditionalExpression<'a>) {
        if self.ctx.config.rules.no_manual_plural.severity.is_enabled() {
            let siblings = self.template_expr_spans_stack.last().map(|v| v.as_slice());
            manual_plural::check_no_manual_plural(&mut self.ctx, cond, siblings);
        }
        walk::walk_conditional_expression(self, cond);
    }

    fn visit_binary_expression(&mut self, bin: &BinaryExpression<'a>) {
        if self
            .ctx
            .config
            .rules
            .no_hardcoded_currency
            .severity
            .is_enabled()
        {
            hardcoded_currency::check_no_hardcoded_currency_binary(&mut self.ctx, bin);
        }
        walk::walk_binary_expression(self, bin);
    }

    fn visit_tagged_template_expression(&mut self, tagged: &TaggedTemplateExpression<'a>) {
        self.visit_expression(&tagged.tag);
        if let Some(type_args) = &tagged.type_arguments {
            self.visit_ts_type_parameter_instantiation(type_args);
        }
        let prev = self.in_tagged_template_quasi;
        self.in_tagged_template_quasi = true;
        self.visit_template_literal(&tagged.quasi);
        self.in_tagged_template_quasi = prev;
    }

    fn visit_template_literal(&mut self, tpl: &TemplateLiteral<'a>) {
        let is_tagged = self.in_tagged_template_quasi;
        self.in_tagged_template_quasi = false;

        if !is_tagged
            && self
                .ctx
                .config
                .rules
                .no_hardcoded_currency
                .severity
                .is_enabled()
        {
            hardcoded_currency::check_no_hardcoded_currency_template(&mut self.ctx, tpl);
        }

        let track_siblings = self.ctx.config.rules.no_manual_plural.severity.is_enabled()
            && !tpl.expressions.is_empty();
        if track_siblings {
            let spans = tpl
                .expressions
                .iter()
                .map(|e| e.without_parentheses().span())
                .collect();
            self.template_expr_spans_stack.push(spans);
            walk::walk_template_literal(self, tpl);
            self.template_expr_spans_stack.pop();
        } else {
            walk::walk_template_literal(self, tpl);
        }

        self.in_tagged_template_quasi = is_tagged;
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
        if let JSXChild::ExpressionContainer(ec) = child {
            if matches!(ec.expression, JSXExpression::EmptyExpression(_)) {
                self.jsx_empty_expr_spans.push(ec.span);
            }
            if self
                .ctx
                .config
                .rules
                .prefer_formatted_message
                .severity
                .is_enabled()
                && !self.format_message_var_symbols.is_empty()
                && let Some(expr) = ec.expression.as_expression()
                && let Expression::Identifier(id) = expr.without_parentheses()
                && let Some(sym_id) = self
                    .ctx
                    .type_ctx
                    .as_mut()
                    .and_then(|tc| tc.symbol_id_at_span(id.span))
                && self.format_message_var_symbols.contains(&sym_id)
            {
                let parent_tag = self.jsx_parent_tag_stack.last().copied().flatten();
                plural_placeholder::check_prefer_formatted_message_ident(
                    &mut self.ctx,
                    id.span,
                    parent_tag,
                );
            }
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
    let jsx_empty_expr_spans = std::mem::take(&mut visitor.jsx_empty_expr_spans);
    let mut diagnostics = visitor.into_diagnostics();
    let report_unused = config.report_unused_disable_directives;
    if !program.comments.is_empty() && (!diagnostics.is_empty() || report_unused.is_enabled()) {
        let mut directives = DisableDirectives::from_comments(source, &program.comments);
        diagnostics.retain(|d| !directives.check_and_mark_disabled(source, d.start, d.end, d.rule));
        if report_unused.is_enabled() {
            let unused =
                directives.unused_diagnostics(source, report_unused, &jsx_empty_expr_spans);
            if !unused.is_empty() {
                diagnostics.extend(unused);
                diagnostics.sort_by_key(|d| (d.start, d.end, d.rule));
            }
        }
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
