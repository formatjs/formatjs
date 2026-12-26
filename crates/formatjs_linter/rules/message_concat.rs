use crate::config::Settings;
use crate::diagnostic::{LintDiagnostic, Severity};
use crate::rules::LintContext;
use crate::rules::usage::is_match_text;
use crate::type_context::FormatMessageCallResolution;
use oxc::ast_visit::{Visit, walk};
use oxc_ast::AstKind;
use oxc_ast::ast::{
    ArrowFunctionExpression, AssignmentExpression, AssignmentOperator, AssignmentTarget,
    BinaryExpression, BinaryOperator, BindingPattern, BlockStatement, CallExpression, CatchClause,
    ChainElement, Expression, ForInStatement, ForOfStatement, ForStatement, Function, Program,
    TaggedTemplateExpression, TemplateLiteral, VariableDeclarator,
};
use oxc_span::{GetSpan, Span};
use oxc_syntax::scope::ScopeFlags;
use std::collections::HashMap;

const RULE: &str = "no-message-concat";

const MESSAGE: &str = "Do not concatenate or interpolate the result of formatMessage(). \
Concatenating translated strings breaks word order and grammar across locales; \
use a single ICU message with placeholders instead.";

/// Run the `no-message-concat` rule across an entire `Program`.
pub fn check_program_message_concat<'a>(ctx: &mut LintContext<'a>, program: &Program<'a>) {
    let severity = ctx.config.rules.no_message_concat.severity;
    if !severity.is_enabled() {
        return;
    }

    let mut visitor = MessageConcatVisitor {
        ctx,
        severity,
        scopes: vec![HashMap::new()],
        ancestors: Vec::new(),
    };
    visitor.visit_program(program);
}

struct MessageConcatVisitor<'a, 'b> {
    ctx: &'b mut LintContext<'a>,
    severity: Severity,
    /// Lexical scope stack mapping variable names to whether they are bound to a
    /// `formatMessage(...)` result. Storing `false` for non-message bindings ensures
    /// inner declarations and parameters cleanly shadow outer message variables.
    scopes: Vec<HashMap<String, bool>>,
    /// Enclosing AST nodes, outermost first.
    ancestors: Vec<AstKind<'a>>,
}

/// One part of a concatenation: static text, or an expression and whether it is a message.
enum Piece<'r> {
    Text(&'r str),
    Expression { is_message: bool },
}

impl<'a, 'b> MessageConcatVisitor<'a, 'b> {
    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    fn bind_in_current_scope(&mut self, name: &str, is_message: bool) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), is_message);
        }
    }

    fn update_binding(&mut self, name: &str, is_message: bool) {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(entry) = scope.get_mut(name) {
                *entry = is_message;
                return;
            }
        }
        self.bind_in_current_scope(name, is_message);
    }

    fn is_bound_message_var(&self, name: &str) -> bool {
        for scope in self.scopes.iter().rev() {
            if let Some(&is_msg) = scope.get(name) {
                return is_msg;
            }
        }
        false
    }

    fn bind_pattern_non_message(&mut self, pat: &BindingPattern<'_>) {
        match pat {
            BindingPattern::BindingIdentifier(id) => {
                self.bind_in_current_scope(id.name.as_str(), false);
            }
            BindingPattern::ObjectPattern(obj) => {
                for prop in &obj.properties {
                    self.bind_pattern_non_message(&prop.value);
                }
                if let Some(rest) = &obj.rest {
                    self.bind_pattern_non_message(&rest.argument);
                }
            }
            BindingPattern::ArrayPattern(arr) => {
                for elem in &arr.elements {
                    if let Some(pat) = elem.as_binding_pattern() {
                        self.bind_pattern_non_message(pat);
                    }
                }
                if let Some(rest) = &arr.rest {
                    self.bind_pattern_non_message(&rest.argument);
                }
            }
            BindingPattern::AssignmentPattern(assign) => {
                self.bind_pattern_non_message(&assign.left);
            }
        }
    }

    fn is_format_message_call(&mut self, call: &CallExpression<'_>) -> bool {
        let Some((receiver_span, method_name, callee_span)) = extract_call_info(call) else {
            return false;
        };

        let settings = &self.ctx.config.settings;
        let syntactic_match =
            method_name.is_some_and(|name| is_syntactic_format_message_name(name, settings));

        if let Some(tc) = self.ctx.type_ctx.as_mut() {
            if receiver_span.is_some() {
                if !syntactic_match {
                    return false;
                }
                // Only reject via receiver type for `formatMessage`, where unrelated
                // classes (e.g. `Logger.formatMessage`) can share the same method name.
                // `$t`, `$formatMessage`, and `additionalFunctionNames` commonly live on
                // framework component instances rather than `IntlShape`.
                if method_name == Some("formatMessage") {
                    return match tc.classify_format_message_call(receiver_span, callee_span) {
                        FormatMessageCallResolution::Confirmed
                        | FormatMessageCallResolution::Indeterminate => true,
                        FormatMessageCallResolution::NotFormatMessage => false,
                    };
                }
                return true;
            }

            // Bare call (e.g. `formatMessage(...)`, `$t(...)`, or an alias like
            // `const fm = intl.formatMessage; fm(...)`).
            return match tc.classify_format_message_call(None, callee_span) {
                FormatMessageCallResolution::Confirmed => true,
                FormatMessageCallResolution::NotFormatMessage => false,
                FormatMessageCallResolution::Indeterminate => syntactic_match,
            };
        }

        syntactic_match
    }

    fn is_message_expr(&mut self, expr: &Expression<'_>) -> bool {
        match unwrap_expr(expr) {
            Expression::CallExpression(call) => self.is_format_message_call(call),
            Expression::ChainExpression(chain) => match &chain.expression {
                ChainElement::CallExpression(call) => self.is_format_message_call(call),
                _ => false,
            },
            Expression::Identifier(id) => self.is_bound_message_var(id.name.as_str()),
            Expression::ConditionalExpression(cond) => {
                self.is_message_expr(&cond.consequent) || self.is_message_expr(&cond.alternate)
            }
            Expression::LogicalExpression(log) => {
                self.is_message_expr(&log.left) || self.is_message_expr(&log.right)
            }
            _ => false,
        }
    }

    /// Reports a `+` expression or template literal unless its parts are independent of each
    /// other's grammar or its text is never displayed.
    fn check_pieces(&mut self, pieces: &[Piece<'_>], span: Span) {
        let has_message = pieces
            .iter()
            .any(|piece| matches!(piece, Piece::Expression { is_message: true }));
        if has_message
            && !is_separated_list(pieces)
            && !is_url_query(pieces)
            && !is_match_text(&self.ancestors, span)
        {
            self.report(span);
        }
    }

    fn report(&mut self, span: Span) {
        self.ctx
            .report(LintDiagnostic::new(RULE, self.severity, MESSAGE, span));
    }
}

impl<'a, 'b> Visit<'a> for MessageConcatVisitor<'a, 'b> {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.ancestors.push(kind);
    }

    fn leave_node(&mut self, _kind: AstKind<'a>) {
        self.ancestors.pop();
    }

    fn visit_block_statement(&mut self, block: &BlockStatement<'a>) {
        self.push_scope();
        walk::walk_block_statement(self, block);
        self.pop_scope();
    }

    fn visit_function(&mut self, func: &Function<'a>, flags: ScopeFlags) {
        self.push_scope();
        for param in &func.params.items {
            self.bind_pattern_non_message(&param.pattern);
        }
        if let Some(rest) = &func.params.rest {
            self.bind_pattern_non_message(&rest.rest.argument);
        }
        walk::walk_function(self, func, flags);
        self.pop_scope();
    }

    fn visit_arrow_function_expression(&mut self, arrow: &ArrowFunctionExpression<'a>) {
        self.push_scope();
        for param in &arrow.params.items {
            self.bind_pattern_non_message(&param.pattern);
        }
        if let Some(rest) = &arrow.params.rest {
            self.bind_pattern_non_message(&rest.rest.argument);
        }
        walk::walk_arrow_function_expression(self, arrow);
        self.pop_scope();
    }

    fn visit_catch_clause(&mut self, clause: &CatchClause<'a>) {
        self.push_scope();
        if let Some(param) = &clause.param {
            self.bind_pattern_non_message(&param.pattern);
        }
        walk::walk_catch_clause(self, clause);
        self.pop_scope();
    }

    fn visit_for_statement(&mut self, stmt: &ForStatement<'a>) {
        self.push_scope();
        walk::walk_for_statement(self, stmt);
        self.pop_scope();
    }

    fn visit_for_in_statement(&mut self, stmt: &ForInStatement<'a>) {
        self.push_scope();
        walk::walk_for_in_statement(self, stmt);
        self.pop_scope();
    }

    fn visit_for_of_statement(&mut self, stmt: &ForOfStatement<'a>) {
        self.push_scope();
        walk::walk_for_of_statement(self, stmt);
        self.pop_scope();
    }

    fn visit_variable_declarator(&mut self, decl: &VariableDeclarator<'a>) {
        if let Some(init) = &decl.init {
            self.visit_expression(init);
        }
        self.visit_binding_pattern(&decl.id);

        if let BindingPattern::BindingIdentifier(id) = &decl.id {
            let is_msg = decl
                .init
                .as_ref()
                .is_some_and(|init| self.is_message_expr(init));
            self.bind_in_current_scope(id.name.as_str(), is_msg);
        } else {
            self.bind_pattern_non_message(&decl.id);
        }
    }

    fn visit_assignment_expression(&mut self, assign: &AssignmentExpression<'a>) {
        match assign.operator {
            AssignmentOperator::Assign => {
                walk::walk_assignment_expression(self, assign);
                if let AssignmentTarget::AssignmentTargetIdentifier(id) = &assign.left {
                    let is_msg = self.is_message_expr(&assign.right);
                    self.update_binding(id.name.as_str(), is_msg);
                }
            }
            AssignmentOperator::Addition => {
                let left_is_msg = matches!(
                    &assign.left,
                    AssignmentTarget::AssignmentTargetIdentifier(id)
                        if self.is_bound_message_var(id.name.as_str())
                );
                let mut right_operands = Vec::new();
                collect_add_operands(&assign.right, &mut right_operands);
                let right_is_msg = right_operands.iter().any(|op| self.is_message_expr(op));

                if left_is_msg || right_is_msg {
                    self.report(assign.span);
                    self.visit_assignment_target(&assign.left);
                    for op in right_operands {
                        self.visit_expression(op);
                    }
                } else {
                    walk::walk_assignment_expression(self, assign);
                }
            }
            _ => {
                walk::walk_assignment_expression(self, assign);
            }
        }
    }

    fn visit_binary_expression(&mut self, bin: &BinaryExpression<'a>) {
        if bin.operator == BinaryOperator::Addition {
            let mut operands = Vec::new();
            collect_add_operands(&bin.left, &mut operands);
            collect_add_operands(&bin.right, &mut operands);

            let pieces: Vec<Piece<'_>> = operands
                .iter()
                .map(|op| match op {
                    Expression::StringLiteral(text) => {
                        Piece::Text(text.value.as_str().unwrap_or_default())
                    }
                    _ => Piece::Expression {
                        is_message: self.is_message_expr(op),
                    },
                })
                .collect();
            self.check_pieces(&pieces, bin.span);

            let kind = AstKind::BinaryExpression(self.alloc(bin));
            self.enter_node(kind);
            for op in operands {
                self.visit_expression(op);
            }
            self.leave_node(kind);
            return;
        }
        walk::walk_binary_expression(self, bin);
    }

    fn visit_tagged_template_expression(&mut self, tagged: &TaggedTemplateExpression<'a>) {
        self.visit_expression(&tagged.tag);
        for expr in &tagged.quasi.expressions {
            self.visit_expression(expr);
        }
    }

    fn visit_template_literal(&mut self, tpl: &TemplateLiteral<'a>) {
        let mut pieces = Vec::with_capacity(tpl.quasis.len() + tpl.expressions.len());
        for (index, quasi) in tpl.quasis.iter().enumerate() {
            let cooked = quasi.value.cooked.as_ref().and_then(|text| text.as_str());
            pieces.push(Piece::Text(cooked.unwrap_or(quasi.value.raw.as_str())));
            if let Some(expr) = tpl.expressions.get(index) {
                pieces.push(Piece::Expression {
                    is_message: self.is_message_expr(expr),
                });
            }
        }
        self.check_pieces(&pieces, tpl.span);

        walk::walk_template_literal(self, tpl);
    }
}

/// `true` if every expression is set apart by a line break or a neutral mark (`·`, `•`, `|`), so
/// the parts never form one sentence. Also true for a lone expression without any text.
fn is_separated_list(pieces: &[Piece<'_>]) -> bool {
    let mut separated = true;
    for piece in pieces {
        match piece {
            Piece::Text(text) => {
                if text.is_empty() {
                    continue;
                }
                if !text.contains(['\n', '·', '•', '|'])
                    || !text
                        .chars()
                        .all(|c| c.is_whitespace() || matches!(c, '·' | '•' | '|'))
                {
                    return false;
                }
                separated = true;
            }
            Piece::Expression { .. } => {
                if !separated {
                    return false;
                }
                separated = false;
            }
        }
    }
    true
}

/// `true` if every message is a URL query parameter value (`?q=${message}`).
fn is_url_query(pieces: &[Piece<'_>]) -> bool {
    let mut preceding = "";
    for piece in pieces {
        match piece {
            Piece::Text(text) => preceding = text,
            Piece::Expression { is_message } => {
                if *is_message && !ends_with_query_parameter(preceding) {
                    return false;
                }
                preceding = "";
            }
        }
    }
    true
}

fn ends_with_query_parameter(text: &str) -> bool {
    let Some(head) = text.strip_suffix('=') else {
        return false;
    };
    let name = head.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || "_-.[]".contains(c));
    name.len() < head.len() && name.ends_with(['?', '&'])
}

fn unwrap_expr<'r, 'a>(mut expr: &'r Expression<'a>) -> &'r Expression<'a> {
    loop {
        match expr {
            Expression::ParenthesizedExpression(p) => expr = &p.expression,
            Expression::TSAsExpression(a) => expr = &a.expression,
            Expression::TSSatisfiesExpression(s) => expr = &s.expression,
            Expression::TSNonNullExpression(n) => expr = &n.expression,
            Expression::TSTypeAssertion(t) => expr = &t.expression,
            _ => return expr,
        }
    }
}

fn collect_add_operands<'r, 'a>(expr: &'r Expression<'a>, out: &mut Vec<&'r Expression<'a>>) {
    let inner = unwrap_expr(expr);
    if let Expression::BinaryExpression(bin) = inner
        && bin.operator == BinaryOperator::Addition
    {
        collect_add_operands(&bin.left, out);
        collect_add_operands(&bin.right, out);
        return;
    }
    out.push(inner);
}

fn extract_call_info<'a>(
    call: &'a CallExpression<'a>,
) -> Option<(Option<Span>, Option<&'a str>, Span)> {
    let callee = unwrap_expr(&call.callee);
    match callee {
        Expression::Identifier(id) => Some((None, Some(id.name.as_str()), id.span)),
        Expression::StaticMemberExpression(m) => Some((
            Some(unwrap_expr(&m.object).span()),
            Some(m.property.name.as_str()),
            callee.span(),
        )),
        Expression::ComputedMemberExpression(m) => {
            if let Expression::StringLiteral(s) = unwrap_expr(&m.expression) {
                Some((
                    Some(unwrap_expr(&m.object).span()),
                    s.value.as_str(),
                    callee.span(),
                ))
            } else {
                None
            }
        }
        Expression::ChainExpression(chain) => match &chain.expression {
            ChainElement::StaticMemberExpression(m) => Some((
                Some(unwrap_expr(&m.object).span()),
                Some(m.property.name.as_str()),
                callee.span(),
            )),
            ChainElement::ComputedMemberExpression(m) => {
                if let Expression::StringLiteral(s) = unwrap_expr(&m.expression) {
                    Some((
                        Some(unwrap_expr(&m.object).span()),
                        s.value.as_str(),
                        callee.span(),
                    ))
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => None,
    }
}

fn is_syntactic_format_message_name(name: &str, settings: &Settings) -> bool {
    if matches!(name, "formatMessage" | "$formatMessage" | "$t") {
        return true;
    }
    settings.additional_function_names.iter().any(|f| f == name)
}

#[cfg(test)]
mod tests {
    use crate::config::{LintConfig, RuleEntry};
    use crate::visitor::lint_source;
    use oxc_span::SourceType;

    fn concat_config() -> LintConfig {
        let mut cfg = LintConfig::default();
        cfg.rules.no_message_concat = RuleEntry::error();
        cfg
    }

    #[test]
    fn flags_direct_concatenation_and_template_literals() {
        let source = r#"
const a = intl.formatMessage({ defaultMessage: 'Hello' }) + ' world';
const b = 'Prefix: ' + intl.formatMessage({ defaultMessage: 'Done' });
const c = `${intl.formatMessage({ defaultMessage: 'Hello' })} ${name}`;
const d = $t('greeting') + '!';
const e = `Status: ${$t('status.ok')}`;
const f = intl.formatMessage({ defaultMessage: 'A' }) + ' ' + intl.formatMessage({ defaultMessage: 'B' });
"#;
        let diags = lint_source(source, SourceType::tsx(), &concat_config());
        assert_eq!(diags.len(), 6, "diagnostics: {diags:#?}");
        for d in &diags {
            assert_eq!(d.rule, "no-message-concat");
            assert!(d.message.contains("word order and grammar"));
        }
    }

    #[test]
    fn flags_local_variable_and_plus_equals() {
        let source = r#"
const greeting = intl.formatMessage({ defaultMessage: 'Hello' });
const full = greeting + ' ' + userName;
const templated = `${greeting}!`;

let acc = '';
acc += intl.formatMessage({ defaultMessage: 'Part' });

let msg = intl.formatMessage({ defaultMessage: 'Start' });
msg += ' end';
"#;
        let diags = lint_source(source, SourceType::ts(), &concat_config());
        assert_eq!(diags.len(), 4, "diagnostics: {diags:#?}");
    }

    #[test]
    fn allows_non_concatenated_and_shadowed_or_reassigned_variables() {
        let source = r#"
const single = intl.formatMessage({ defaultMessage: 'Hello {name}' }, { name });
const plain = 'Hello' + ' ' + 'world';
const plainTpl = `Hello ${name}`;
const formattedDate = intl.formatDate(new Date()) + ' UTC';

const msg = intl.formatMessage({ defaultMessage: 'Outer' });
function shadowedFn(msg: string) {
  return msg + '!';
}
function innerBlock() {
  const msg = 'plain';
  return `${msg}!`;
}

let reassigned = intl.formatMessage({ defaultMessage: 'Temp' });
reassigned = 'now plain';
const ok = reassigned + '!';
"#;
        let diags = lint_source(source, SourceType::ts(), &concat_config());
        assert!(diags.is_empty(), "expected no diagnostics, got: {diags:#?}");
    }

    #[test]
    fn allows_separated_query_and_match_text_but_not_sentences() {
        let source = r#"
const msg = intl.formatMessage({ defaultMessage: 'Draft' });

// Independent parts, URL values, and text that is never displayed.
const lines = `${msg}\n${name}`;
const dotted = `${msg} · ${name}`;
const piped = msg + ' | ' + name;
const url = `/search?sort=new&q=${msg}`;
const found = `${msg} ${name}`.toLowerCase().includes(query);
const same = `${msg} ${name}` === previous;
console.log(`status: ${msg}`);
"#;
        let diags = lint_source(source, SourceType::ts(), &concat_config());
        assert!(diags.is_empty(), "expected no diagnostics, got: {diags:#?}");

        for expression in [
            "`${msg} ${name}`",
            "`${msg}, ${name}`",
            "`${msg} (${count})`",
            "`${msg}: ${name}`",
            "`${msg} `",
            "`${msg}${name}`",
            "`${msg} · ${name} ${count}`",
            "`${msg} · by ${name}`",
            "`Search?q=${name} ${msg}`",
            "`${msg} ${name}`.toUpperCase()",
        ] {
            let source = format!(
                "const msg = intl.formatMessage({{ defaultMessage: 'Draft' }});\nconst out = {expression};\n"
            );
            let diags = lint_source(&source, SourceType::ts(), &concat_config());
            assert_eq!(diags.len(), 1, "{expression}: {diags:#?}");
        }
    }

    #[test]
    fn respects_additional_function_names_setting() {
        let mut cfg = concat_config();
        cfg.settings.additional_function_names = vec!["translate".to_string()];

        let source = r#"
const label = translate({ defaultMessage: 'Save' }) + '...';
"#;
        let diags = lint_source(source, SourceType::ts(), &cfg);
        assert_eq!(diags.len(), 1, "diagnostics: {diags:#?}");
    }

    #[test]
    fn off_by_default_in_recommended_and_strict() {
        let source = r#"
const x = intl.formatMessage({ id: 'a', defaultMessage: 'Hello', description: 'Greeting' }) + '!';
"#;
        let rec = lint_source(source, SourceType::ts(), &LintConfig::recommended());
        assert!(
            !rec.iter().any(|d| d.rule == "no-message-concat"),
            "recommended should not enable no-message-concat"
        );
        let strict = lint_source(source, SourceType::ts(), &LintConfig::strict());
        assert!(
            !strict.iter().any(|d| d.rule == "no-message-concat"),
            "strict should not enable no-message-concat"
        );
    }
}
