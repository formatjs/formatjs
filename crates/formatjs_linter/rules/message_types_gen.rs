use crate::diagnostic::{Fix, LintDiagnostic, TextEdit};
use crate::rules::LintContext;
use crate::util::{get_property_key_name, get_static_string, is_intl_format_message_call};
use formatjs_icu_messageformat_parser::{MessageFormatElement, Parser as IcuParser, ParserOptions};
use once_cell::sync::Lazy;
use oxc::ast_visit::{Visit, walk};
use oxc_ast::ast::{
    ArrowFunctionExpression, BindingPattern, BlockStatement, CallExpression, CatchClause, Class,
    Declaration, Expression, Function, FunctionBody, ImportDeclarationSpecifier, NewExpression,
    ObjectExpression, ObjectPropertyKind, Program, PropertyKey, Statement, TSImportTypeQualifier,
    TSSignature, TSType, TSTypeName, TSTypeQueryExprName, VariableDeclarationKind,
    VariableDeclarator,
};
use oxc_span::{GetSpan, Span};
use regex::Regex;
use std::collections::{BTreeMap, HashMap, HashSet};

const RULE: &str = "enforce-message-types";

const MODULES: &[&str] = &[
    "@formatjs/intl",
    "react-intl",
    "react-intl/server",
    "@formatjs/svelte-intl",
    "vue-intl",
    "intl-messageformat",
];

const DESCRIPTOR_MODULES: &[&str] = &[
    "@formatjs/intl",
    "react-intl",
    "react-intl/server",
    "@formatjs/svelte-intl",
    "vue-intl",
];

static GENERATED_PREFIX_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^<\s*/\* @formatjs-generated \*/").unwrap());

static IMPORT_TYPE_REF_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r#"import\(("(?:[^"\\]|\\.)*")\)\.(MessageTag|MessageValuesOf|MessageValue|NoMessageValues|TypedMessageDescriptor)"#,
    )
    .unwrap()
});

static IDENT_TOKEN_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[$_\p{ID_Start}][$\p{ID_Continue}]*").unwrap());

fn is_supported_module(m: &str) -> bool {
    MODULES.contains(&m)
}

fn is_descriptor_module(m: &str) -> bool {
    DESCRIPTOR_MODULES.contains(&m)
}

fn json_quote(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| format!("\"{s}\""))
}

// ---------------------------------------------------------------------------
// ICU messageTypes contract generation (mirrors packages/eslint-plugin-formatjs/message-types.ts)
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct ArgKinds {
    number: bool,
    date: bool,
    select: bool,
    tag: bool,
}

impl ArgKinds {
    fn count(self) -> usize {
        usize::from(self.number)
            + usize::from(self.date)
            + usize::from(self.select)
            + usize::from(self.tag)
    }
}

fn collect_arg_kinds(elements: &[MessageFormatElement], out: &mut BTreeMap<String, ArgKinds>) {
    for el in elements {
        match el {
            MessageFormatElement::Literal(_) | MessageFormatElement::Pound(_) => {}
            MessageFormatElement::Argument(a) => {
                out.entry(a.value.clone()).or_default();
            }
            MessageFormatElement::Number(n) => {
                out.entry(n.value.clone()).or_default().number = true;
            }
            MessageFormatElement::Plural(p) => {
                out.entry(p.value.clone()).or_default().number = true;
                for opt in p.options.values() {
                    collect_arg_kinds(&opt.value, out);
                }
            }
            MessageFormatElement::Date(d) => {
                out.entry(d.value.clone()).or_default().date = true;
            }
            MessageFormatElement::Time(t) => {
                out.entry(t.value.clone()).or_default().date = true;
            }
            MessageFormatElement::Select(s) => {
                out.entry(s.value.clone()).or_default().select = true;
                for opt in s.options.values() {
                    collect_arg_kinds(&opt.value, out);
                }
            }
            MessageFormatElement::Tag(t) => {
                out.entry(t.value.clone()).or_default().tag = true;
                collect_arg_kinds(&t.children, out);
            }
        }
    }
}

pub(crate) fn message_types_contract(
    ast: &[MessageFormatElement],
    module: &str,
    ignore_list: &[String],
) -> Result<String, String> {
    let mut args = BTreeMap::new();
    collect_arg_kinds(ast, &mut args);
    let ignored: HashSet<&str> = ignore_list.iter().map(String::as_str).collect();
    for &name in &ignored {
        args.entry(name.to_string()).or_default();
    }

    let quoted_module = json_quote(module);
    let mut fields = Vec::with_capacity(args.len());
    for (name, kinds) in args {
        let count = kinds.count();
        let ty = if count == 0 {
            format!("import({quoted_module}).MessageValue")
        } else if count == 2 && kinds.number && kinds.date {
            "number".to_string()
        } else if count > 1 {
            return Err(format!(
                "Incompatible uses of argument {}",
                json_quote(&name)
            ));
        } else if kinds.number {
            "number | bigint".to_string()
        } else if kinds.date {
            "number | Date".to_string()
        } else if kinds.select {
            "string".to_string()
        } else {
            format!("import({quoted_module}).MessageTag")
        };
        let opt = if ignored.contains(name.as_str()) {
            "?"
        } else {
            ""
        };
        fields.push(format!("readonly {}{}: {}", json_quote(&name), opt, ty));
    }

    if fields.is_empty() {
        Ok(format!("import({quoted_module}).NoMessageValues"))
    } else {
        Ok(format!("{{ {} }}", fields.join("; ")))
    }
}

// ---------------------------------------------------------------------------
// AST helpers matching eslint-plugin-formatjs/rules/enforce-message-types.ts
// ---------------------------------------------------------------------------

fn is_static_property_key(key: &PropertyKey<'_>) -> bool {
    matches!(
        key,
        PropertyKey::StaticIdentifier(_)
            | PropertyKey::StaticStringLiteral(_)
            | PropertyKey::StaticNumericLiteral(_)
            | PropertyKey::StaticBigIntLiteral(_)
    )
}

fn static_property_key_name(key: &PropertyKey<'_>) -> Option<String> {
    match key {
        PropertyKey::StaticIdentifier(id) => Some(id.name.to_string()),
        PropertyKey::StaticStringLiteral(s) | PropertyKey::StringLiteral(s) => {
            s.value.as_str().map(String::from)
        }
        PropertyKey::StaticNumericLiteral(n) | PropertyKey::NumericLiteral(n) => Some(
            n.raw
                .as_ref()
                .map(|r| r.to_string())
                .unwrap_or_else(|| n.value.to_string()),
        ),
        _ => None,
    }
}

fn static_object<'a>(expr: &'a Expression<'a>) -> Option<&'a ObjectExpression<'a>> {
    let Expression::ObjectExpression(obj) = expr else {
        return None;
    };
    let all_static = obj.properties.iter().all(|prop| {
        matches!(
            prop,
            ObjectPropertyKind::ObjectProperty(p) if is_static_property_key(&p.key)
        )
    });
    if all_static { Some(obj.as_ref()) } else { None }
}

fn type_query_expr(expr: &Expression<'_>) -> Option<String> {
    match expr {
        Expression::Identifier(id) => Some(id.name.to_string()),
        Expression::StaticMemberExpression(m) => {
            let obj = type_query_expr(&m.object)?;
            Some(format!("{obj}.{}", m.property.name))
        }
        _ => None,
    }
}

fn static_message_expr(expr: &Expression<'_>) -> bool {
    match expr {
        Expression::StringLiteral(_) => true,
        Expression::TemplateLiteral(t) => t.expressions.is_empty(),
        Expression::BinaryExpression(b) => {
            b.operator == oxc_ast::ast::BinaryOperator::Addition
                && static_message_expr(&b.left)
                && static_message_expr(&b.right)
        }
        Expression::TSAsExpression(e) => static_message_expr(&e.expression),
        Expression::TSSatisfiesExpression(e) => static_message_expr(&e.expression),
        Expression::TSNonNullExpression(e) => static_message_expr(&e.expression),
        Expression::TSTypeAssertion(e) => static_message_expr(&e.expression),
        _ => false,
    }
}

fn static_string_expr(expr: &Expression<'_>) -> Option<String> {
    if !static_message_expr(expr) {
        return None;
    }
    match expr {
        Expression::TSAsExpression(e) => static_string_expr(&e.expression),
        Expression::TSSatisfiesExpression(e) => static_string_expr(&e.expression),
        Expression::TSNonNullExpression(e) => static_string_expr(&e.expression),
        Expression::TSTypeAssertion(e) => static_string_expr(&e.expression),
        _ => get_static_string(expr),
    }
}

fn render_ts_type_name(name: &TSTypeName<'_>) -> Option<String> {
    match name {
        TSTypeName::IdentifierReference(id) => Some(id.name.to_string()),
        TSTypeName::QualifiedName(q) => {
            let left = render_ts_type_name(&q.left)?;
            Some(format!("{left}.{}", q.right.name))
        }
        TSTypeName::ThisExpression(_) => None,
    }
}

fn render_ts_type_query_name(name: &TSTypeQueryExprName<'_>) -> Option<String> {
    match name {
        TSTypeQueryExprName::IdentifierReference(id) => Some(id.name.to_string()),
        TSTypeQueryExprName::QualifiedName(q) => {
            let left = render_ts_type_name(&q.left)?;
            Some(format!("{left}.{}", q.right.name))
        }
        _ => None,
    }
}

fn render_type(ty: &TSType<'_>) -> Option<String> {
    match ty {
        TSType::TSNumberKeyword(_) => Some("number".to_string()),
        TSType::TSBigIntKeyword(_) => Some("bigint".to_string()),
        TSType::TSStringKeyword(_) => Some("string".to_string()),
        TSType::TSTypeReference(r) => {
            let TSTypeName::IdentifierReference(id) = &r.type_name else {
                return None;
            };
            let Some(type_args) = &r.type_arguments else {
                return Some(id.name.to_string());
            };
            let rendered: Option<Vec<String>> = type_args.params.iter().map(render_type).collect();
            Some(format!("{}<{}>", id.name, rendered?.join(", ")))
        }
        TSType::TSTypeQuery(q) => {
            let name = render_ts_type_query_name(&q.expr_name)?;
            Some(format!("typeof {name}"))
        }
        TSType::TSUnionType(u) => {
            let rendered: Option<Vec<String>> = u.types.iter().map(render_type).collect();
            Some(rendered?.join(" | "))
        }
        TSType::TSImportType(imp) => {
            let qualifier = match imp.qualifier.as_ref()? {
                TSImportTypeQualifier::Identifier(id) => id.name.as_str(),
                TSImportTypeQualifier::QualifiedName(_) => return None,
            };
            let module = imp.source.value.as_str()?;
            Some(format!("import({}).{qualifier}", json_quote(module)))
        }
        TSType::TSTypeLiteral(lit) => {
            let mut fields = Vec::with_capacity(lit.members.len());
            for member in &lit.members {
                let TSSignature::TSPropertySignature(prop) = member else {
                    return None;
                };
                let ty_ann = prop.type_annotation.as_ref()?;
                let rendered_ty = render_type(&ty_ann.type_annotation)?;
                let key_str = if !is_static_property_key(&prop.key) {
                    let key_expr = prop.key.as_expression()?;
                    let q = type_query_expr(key_expr)?;
                    format!("[{q}]")
                } else {
                    let key_name = static_property_key_name(&prop.key)?;
                    json_quote(&key_name)
                };
                let ro = if prop.readonly { "readonly " } else { "" };
                let opt = if prop.optional { "?" } else { "" };
                fields.push(format!("{ro}{key_str}{opt}: {rendered_ty}"));
            }
            if fields.is_empty() {
                Some("{}".to_string())
            } else {
                Some(format!("{{ {} }}", fields.join("; ")))
            }
        }
        _ => None,
    }
}

fn extract_default_message_from_object<'a>(
    obj: &'a ObjectExpression<'a>,
) -> Option<(String, &'a Expression<'a>)> {
    for prop in &obj.properties {
        let ObjectPropertyKind::ObjectProperty(p) = prop else {
            continue;
        };
        let Some(key) = get_property_key_name(&p.key, false) else {
            continue;
        };
        if key == "defaultMessage" {
            let s = static_string_expr(&p.value)?;
            return Some((s, &p.value));
        }
    }
    None
}

// ---------------------------------------------------------------------------
// File-level symbol / import / const / type-alias index
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ImportSpecKind {
    Named,
    Default,
    Namespace,
}

#[derive(Debug, Clone)]
struct ImportSpecInfo<'a> {
    span: Span,
    local_name: &'a str,
    local_span: Span,
    imported_name: &'a str,
    kind: ImportSpecKind,
    is_type_only: bool,
}

#[derive(Debug, Clone)]
struct ImportDeclInfo<'a> {
    span: Span,
    source: &'a str,
    specifiers: Vec<ImportSpecInfo<'a>>,
}

#[derive(Debug, Clone)]
struct TypeAliasInfo<'p, 'a> {
    span: Span,
    id_span: Span,
    is_exported: bool,
    has_type_params: bool,
    type_annotation: &'p TSType<'a>,
}

#[derive(Debug, Clone)]
struct ConstDeclInfo<'p, 'a> {
    id_span: Span,
    init: &'p Expression<'a>,
}

#[derive(Debug, Clone)]
struct AnalyzedAnnotation {
    annotation_span: Span,
    generated_span: Option<Span>,
    generated_rendered: Option<String>,
    supported: bool,
}

struct ProgramIndex<'p, 'a> {
    imports: Vec<ImportDeclInfo<'a>>,
    import_by_local: HashMap<&'a str, (usize, usize)>,
    type_aliases: HashMap<&'a str, TypeAliasInfo<'p, 'a>>,
    top_level_consts: HashMap<&'a str, ConstDeclInfo<'p, 'a>>,
    /// All declared identifier names in the file (for collision avoidance in `hoist_types`).
    occupied_names: HashSet<String>,
    /// All identifier reference spans (both value and type positions) by name.
    all_ref_spans: HashMap<String, Vec<Span>>,
    /// Spans of references to local consts that are safe descriptor uses
    /// (first arg of `defineMessage`/`defineMessages`/`formatMessage`, or value of a `defineMessages` property).
    safe_descriptor_ref_spans: HashSet<Span>,
    /// Import anchor: `Some((span, true))` = insert `\n...` after `span`;
    /// `Some((span, false))` = insert `...\n` before `span`.
    import_anchor: Option<(Span, bool)>,
    existing_descriptor_module: Option<&'a str>,
}

impl<'p, 'a> ProgramIndex<'p, 'a> {
    fn build(program: &'p Program<'a>, settings: &crate::config::Settings) -> Self {
        let mut imports = Vec::new();
        let mut import_by_local = HashMap::new();
        let mut type_aliases = HashMap::new();
        let mut top_level_consts = HashMap::new();
        let mut occupied_names = HashSet::new();
        let mut existing_descriptor_module = None;
        let mut last_import_span: Option<Span> = None;

        for stmt in &program.body {
            match stmt {
                Statement::ImportDeclaration(decl) => {
                    let decl_index = imports.len();
                    let Some(source) = decl.source.value.as_str() else {
                        continue;
                    };
                    let is_type_only = decl.import_kind.is_type();
                    if existing_descriptor_module.is_none() && is_descriptor_module(source) {
                        existing_descriptor_module = Some(source);
                    }
                    last_import_span = Some(decl.span);
                    let mut specs = Vec::new();
                    if let Some(specifiers) = &decl.specifiers {
                        for spec in specifiers {
                            let info = match spec {
                                ImportDeclarationSpecifier::ImportSpecifier(s) => ImportSpecInfo {
                                    span: s.span,
                                    local_name: s.local.name.as_str(),
                                    local_span: s.local.span,
                                    imported_name: s.imported.name().as_str(),
                                    kind: ImportSpecKind::Named,
                                    is_type_only: is_type_only || s.import_kind.is_type(),
                                },
                                ImportDeclarationSpecifier::ImportDefaultSpecifier(s) => {
                                    ImportSpecInfo {
                                        span: s.span,
                                        local_name: s.local.name.as_str(),
                                        local_span: s.local.span,
                                        imported_name: "default",
                                        kind: ImportSpecKind::Default,
                                        is_type_only,
                                    }
                                }
                                ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => {
                                    ImportSpecInfo {
                                        span: s.span,
                                        local_name: s.local.name.as_str(),
                                        local_span: s.local.span,
                                        imported_name: "*",
                                        kind: ImportSpecKind::Namespace,
                                        is_type_only,
                                    }
                                }
                            };
                            occupied_names.insert(info.local_name.to_string());
                            let spec_idx = specs.len();
                            import_by_local.insert(info.local_name, (decl_index, spec_idx));
                            specs.push(info);
                        }
                    }
                    imports.push(ImportDeclInfo {
                        span: decl.span,
                        source,
                        specifiers: specs,
                    });
                }
                Statement::TSTypeAliasDeclaration(ta) => {
                    occupied_names.insert(ta.id.name.to_string());
                    type_aliases.insert(
                        ta.id.name.as_str(),
                        TypeAliasInfo {
                            span: ta.span,
                            id_span: ta.id.span,
                            is_exported: false,
                            has_type_params: ta.type_parameters.is_some(),
                            type_annotation: &ta.type_annotation,
                        },
                    );
                }
                Statement::ExportDeclaration(exp) => {
                    if let Declaration::TSTypeAliasDeclaration(ta) = &exp.declaration {
                        occupied_names.insert(ta.id.name.to_string());
                        type_aliases.insert(
                            ta.id.name.as_str(),
                            TypeAliasInfo {
                                span: ta.span,
                                id_span: ta.id.span,
                                is_exported: true,
                                has_type_params: ta.type_parameters.is_some(),
                                type_annotation: &ta.type_annotation,
                            },
                        );
                    }
                }
                Statement::VariableDeclaration(vd) if vd.kind == VariableDeclarationKind::Const => {
                    for d in &vd.declarations {
                        if let BindingPattern::BindingIdentifier(id) = &d.id
                            && let Some(init) = &d.init
                        {
                            top_level_consts.insert(
                                id.name.as_str(),
                                ConstDeclInfo {
                                    id_span: id.span,
                                    init,
                                },
                            );
                        }
                    }
                }
                _ => {}
            }
        }

        let import_anchor = if let Some(span) = last_import_span {
            Some((span, true))
        } else {
            let mut directive_span: Option<Span> = None;
            for stmt in &program.body {
                if let Statement::ExpressionStatement(es) = stmt
                    && matches!(es.expression, Expression::StringLiteral(_))
                {
                    directive_span = Some(stmt.span());
                } else {
                    break;
                }
            }
            if let Some(span) = directive_span {
                Some((span, true))
            } else {
                program.body.first().map(|s| (s.span(), false))
            }
        };

        let mut index = Self {
            imports,
            import_by_local,
            type_aliases,
            top_level_consts,
            occupied_names,
            all_ref_spans: HashMap::new(),
            safe_descriptor_ref_spans: HashSet::new(),
            import_anchor,
            existing_descriptor_module,
        };

        let mut collector = RefCollector {
            index: &mut index,
            settings,
        };
        collector.visit_program(program);
        index
    }

    fn imported_helper_for_call(
        &self,
        callee: &Expression<'_>,
        is_new: bool,
        shadowed: &[HashSet<String>],
    ) -> Option<(&'a str, &'static str)> {
        let (ident_name, member_prop) = match callee {
            Expression::Identifier(id) => (id.name.as_str(), None),
            Expression::StaticMemberExpression(m) => {
                let Expression::Identifier(obj) = &m.object else {
                    return None;
                };
                (obj.name.as_str(), Some(m.property.name.as_str()))
            }
            _ => return None,
        };
        if is_shadowed(ident_name, shadowed) {
            return None;
        }
        let &(decl_idx, spec_idx) = self.import_by_local.get(ident_name)?;
        let decl = &self.imports[decl_idx];
        if !is_supported_module(decl.source) {
            return None;
        }
        let spec = &decl.specifiers[spec_idx];
        let helper = match (member_prop, spec.kind) {
            (None, ImportSpecKind::Named) => Some(spec.imported_name),
            (Some(prop), ImportSpecKind::Namespace) => Some(prop),
            _ => None,
        };

        if is_new && decl.source == "intl-messageformat" {
            if (member_prop.is_none() && spec.kind == ImportSpecKind::Default)
                || matches!(helper, Some("IntlMessageFormat" | "default"))
            {
                return Some((decl.source, "IntlMessageFormat"));
            }
            return None;
        }
        if decl.source == "intl-messageformat" {
            return None;
        }
        match helper {
            Some("defineMessage") => Some((decl.source, "defineMessage")),
            Some("defineMessages") => Some((decl.source, "defineMessages")),
            _ => None,
        }
    }

    fn is_imported_descriptor_type(
        &self,
        ty: &TSType<'_>,
        expected_name: &str,
        shadowed: &[HashSet<String>],
    ) -> bool {
        let TSType::TSTypeReference(r) = ty else {
            return false;
        };
        let TSTypeName::IdentifierReference(id) = &r.type_name else {
            return false;
        };
        let name = id.name.as_str();
        if is_shadowed(name, shadowed) {
            return false;
        }
        let Some(&(decl_idx, spec_idx)) = self.import_by_local.get(name) else {
            return false;
        };
        let decl = &self.imports[decl_idx];
        let spec = &decl.specifiers[spec_idx];
        is_descriptor_module(decl.source)
            && spec.kind == ImportSpecKind::Named
            && spec.imported_name == expected_name
    }

    fn resolve_descriptor<'b>(
        &self,
        expr: &'b Expression<'a>,
        shadowed: &[HashSet<String>],
        seen: &mut HashSet<Span>,
    ) -> Option<&'b Expression<'a>>
    where
        'p: 'b,
    {
        if !seen.insert(expr.span()) {
            return None;
        }
        let Expression::Identifier(id) = expr else {
            return Some(expr);
        };
        let name = id.name.as_str();
        if is_shadowed(name, shadowed) {
            return None;
        }
        let decl = self.top_level_consts.get(name)?;
        // Every reference to this const (other than its own declaration) must be a safe descriptor use.
        let refs = self.all_ref_spans.get(name)?;
        if refs
            .iter()
            .any(|s| *s != decl.id_span && !self.safe_descriptor_ref_spans.contains(s))
        {
            return None;
        }
        self.resolve_descriptor(decl.init, shadowed, seen)
    }
}

fn is_shadowed(name: &str, shadowed: &[HashSet<String>]) -> bool {
    shadowed.iter().any(|scope| scope.contains(name))
}

fn collect_binding_names(pat: &BindingPattern<'_>, out: &mut HashSet<String>) {
    match pat {
        BindingPattern::BindingIdentifier(id) => {
            out.insert(id.name.to_string());
        }
        BindingPattern::ObjectPattern(obj) => {
            for prop in &obj.properties {
                collect_binding_names(&prop.value, out);
            }
            if let Some(rest) = &obj.rest {
                collect_binding_names(&rest.argument, out);
            }
        }
        BindingPattern::ArrayPattern(arr) => {
            for el in &arr.elements {
                if let Some(pat) = el.as_binding_pattern() {
                    collect_binding_names(pat, out);
                }
            }
            if let Some(rest) = &arr.rest {
                collect_binding_names(&rest.argument, out);
            }
        }
        BindingPattern::AssignmentPattern(assign) => {
            collect_binding_names(&assign.left, out);
        }
    }
}

struct RefCollector<'p, 'a, 'b> {
    index: &'b mut ProgramIndex<'p, 'a>,
    settings: &'b crate::config::Settings,
}

impl<'a> Visit<'a> for RefCollector<'_, 'a, '_> {
    fn visit_binding_identifier(&mut self, id: &oxc_ast::ast::BindingIdentifier<'a>) {
        self.index.occupied_names.insert(id.name.to_string());
    }

    fn visit_identifier_reference(&mut self, id: &oxc_ast::ast::IdentifierReference<'a>) {
        self.index
            .all_ref_spans
            .entry(id.name.to_string())
            .or_default()
            .push(id.span);
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        let imported = self
            .index
            .imported_helper_for_call(&call.callee, false, &[]);
        let is_fmt = is_intl_format_message_call(call, self.settings);
        if imported.is_some() || is_fmt {
            if let Some(first_expr) = call.arguments.first().and_then(|a| a.as_expression())
                && let Expression::Identifier(id) = first_expr
            {
                self.index.safe_descriptor_ref_spans.insert(id.span);
            }
        }
        if matches!(imported, Some((_, "defineMessages"))) {
            if let Some(first_expr) = call.arguments.first().and_then(|a| a.as_expression())
                && let Expression::ObjectExpression(obj) = first_expr
            {
                for prop in &obj.properties {
                    if let ObjectPropertyKind::ObjectProperty(p) = prop
                        && let Expression::Identifier(id) = &p.value
                    {
                        self.index.safe_descriptor_ref_spans.insert(id.span);
                    }
                }
            }
        }
        walk::walk_call_expression(self, call);
    }
}

// ---------------------------------------------------------------------------
// Hoist types & obsolete type cleanup
// ---------------------------------------------------------------------------

struct HoistedContract {
    text: String,
    edits: Vec<TextEdit>,
}

fn hoist_types(
    index: &ProgramIndex<'_, '_>,
    shadowed: &[HashSet<String>],
    contract: &str,
) -> HoistedContract {
    let mut occupied = index.occupied_names.clone();
    let mut resolved: HashMap<String, String> = HashMap::new();
    let mut new_imports: BTreeMap<String, Vec<String>> = BTreeMap::new();

    let text = IMPORT_TYPE_REF_RE
        .replace_all(contract, |caps: &regex::Captures<'_>| {
            let full = caps.get(0).unwrap().as_str();
            if let Some(existing) = resolved.get(full) {
                return existing.clone();
            }
            let quoted_module = caps.get(1).unwrap().as_str();
            let imported = caps.get(2).unwrap().as_str();
            let module: String =
                serde_json::from_str(quoted_module).unwrap_or_else(|_| quoted_module.to_string());

            // Check if already imported from this module and not shadowed.
            for decl in &index.imports {
                if decl.source != module {
                    continue;
                }
                for spec in &decl.specifiers {
                    if spec.kind == ImportSpecKind::Named
                        && spec.imported_name == imported
                        && !is_shadowed(spec.local_name, shadowed)
                    {
                        resolved.insert(full.to_string(), spec.local_name.to_string());
                        return spec.local_name.to_string();
                    }
                }
            }

            let mut local = imported.to_string();
            let mut suffix = 1usize;
            while occupied.contains(&local) {
                local = format!("{imported}{suffix}");
                suffix += 1;
            }
            occupied.insert(local.clone());
            let spec_str = if local == imported {
                imported.to_string()
            } else {
                format!("{imported} as {local}")
            };
            new_imports
                .entry(quoted_module.to_string())
                .or_default()
                .push(spec_str);
            resolved.insert(full.to_string(), local.clone());
            local
        })
        .into_owned();

    let mut edits = Vec::new();
    if !new_imports.is_empty()
        && let Some((anchor_span, after)) = index.import_anchor
    {
        let block = new_imports
            .iter()
            .map(|(m, specs)| format!("import type {{{}}} from {m};", specs.join(", ")))
            .collect::<Vec<_>>()
            .join("\n");
        if after {
            edits.push(TextEdit::new(
                Span::new(anchor_span.end, anchor_span.end),
                format!("\n{block}"),
            ));
        } else {
            edits.push(TextEdit::new(
                Span::new(anchor_span.start, anchor_span.start),
                format!("{block}\n"),
            ));
        }
    }

    HoistedContract { text, edits }
}

fn obsolete_types(
    source: &str,
    index: &ProgramIndex<'_, '_>,
    replaced_spans: &[Span],
    replacement: &str,
) -> Vec<TextEdit> {
    if replaced_spans.is_empty() {
        return Vec::new();
    }
    let mut removed_spans: Vec<Span> = replaced_spans.to_vec();
    let retained_names: HashSet<&str> = IDENT_TOKEN_RE
        .find_iter(replacement)
        .map(|m| m.as_str())
        .collect();

    let mut removed_aliases: HashSet<&str> = HashSet::new();
    let mut removed_import_specs: HashMap<usize, HashSet<usize>> = HashMap::new();

    let contains = |spans: &[Span], s: Span| -> bool {
        spans.iter().any(|r| r.start <= s.start && r.end >= s.end)
    };

    let mut changed = true;
    while changed {
        changed = false;
        // Check non-exported type aliases.
        for (&name, alias) in &index.type_aliases {
            if alias.is_exported || retained_names.contains(name) || removed_aliases.contains(name)
            {
                continue;
            }
            let Some(refs) = index.all_ref_spans.get(name) else {
                continue;
            };
            if !refs.is_empty() && refs.iter().all(|&r| contains(&removed_spans, r)) {
                removed_aliases.insert(name);
                removed_spans.push(alias.span);
                changed = true;
            }
        }
        // Check removable import specifiers.
        for (decl_idx, decl) in index.imports.iter().enumerate() {
            for (spec_idx, spec) in decl.specifiers.iter().enumerate() {
                if spec.kind != ImportSpecKind::Named
                    || retained_names.contains(spec.local_name)
                    || removed_import_specs
                        .get(&decl_idx)
                        .is_some_and(|s| s.contains(&spec_idx))
                {
                    continue;
                }
                let removable_kind = spec.is_type_only
                    || (is_descriptor_module(decl.source)
                        && matches!(
                            spec.imported_name,
                            "MessageDescriptor" | "TypedMessageDescriptor"
                        ));
                if !removable_kind {
                    continue;
                }
                let Some(refs) = index.all_ref_spans.get(spec.local_name) else {
                    continue;
                };
                if !refs.is_empty() && refs.iter().all(|&r| contains(&removed_spans, r)) {
                    removed_import_specs
                        .entry(decl_idx)
                        .or_default()
                        .insert(spec_idx);
                    removed_spans.push(spec.span);
                    changed = true;
                }
            }
        }
    }

    let mut edits = Vec::new();
    // Reserve shared type bindings so separate fixes in the same pass do not both
    // remove the last two references without cleaning up the declaration.
    for (&name, alias) in &index.type_aliases {
        if retained_names.contains(name) || removed_aliases.contains(name) {
            continue;
        }
        if let Some(refs) = index.all_ref_spans.get(name)
            && refs.iter().any(|&r| contains(&removed_spans, r))
            && !contains(&removed_spans, alias.id_span)
        {
            let text = &source[alias.id_span.start as usize..alias.id_span.end as usize];
            edits.push(TextEdit::new(alias.id_span, text));
        }
    }
    for (decl_idx, decl) in index.imports.iter().enumerate() {
        for (spec_idx, spec) in decl.specifiers.iter().enumerate() {
            if retained_names.contains(spec.local_name)
                || removed_import_specs
                    .get(&decl_idx)
                    .is_some_and(|s| s.contains(&spec_idx))
            {
                continue;
            }
            if let Some(refs) = index.all_ref_spans.get(spec.local_name)
                && refs.iter().any(|&r| contains(&removed_spans, r))
                && !contains(&removed_spans, spec.local_span)
            {
                let text = &source[spec.local_span.start as usize..spec.local_span.end as usize];
                edits.push(TextEdit::new(spec.local_span, text));
            }
        }
    }

    for name in removed_aliases {
        edits.push(TextEdit::new(index.type_aliases[name].span, ""));
    }

    for (decl_idx, removed_set) in removed_import_specs {
        let decl = &index.imports[decl_idx];
        if removed_set.len() == decl.specifiers.len() {
            edits.push(TextEdit::new(decl.span, ""));
            continue;
        }
        let mut i = 0;
        while i < decl.specifiers.len() {
            if !removed_set.contains(&i) {
                i += 1;
                continue;
            }
            let first = &decl.specifiers[i];
            let mut last = first;
            while i + 1 < decl.specifiers.len() && removed_set.contains(&(i + 1)) {
                i += 1;
                last = &decl.specifiers[i];
            }
            // Check for trailing comma after `last`.
            let after_slice = &source[last.span.end as usize..];
            let ws_before_comma = after_slice.len() - after_slice.trim_start().len();
            if after_slice[ws_before_comma..].starts_with(',') {
                let after_comma = last.span.end as usize + ws_before_comma + 1;
                let ws_after_comma =
                    source[after_comma..].len() - source[after_comma..].trim_start().len();
                edits.push(TextEdit::new(
                    Span::new(first.span.start, (after_comma + ws_after_comma) as u32),
                    "",
                ));
            } else {
                // Check for leading comma before `first`.
                let before_slice = &source[..first.span.start as usize];
                let trimmed_before = before_slice.trim_end();
                let start = if let Some(comma_stripped) = trimmed_before.strip_suffix(',') {
                    comma_stripped.len() as u32
                } else {
                    first.span.start
                };
                edits.push(TextEdit::new(Span::new(start, last.span.end), ""));
            }
            i += 1;
        }
    }

    edits
}

// ---------------------------------------------------------------------------
// Variable annotation analysis (mirrors messageAnnotation)
// ---------------------------------------------------------------------------

fn is_descriptor_type(
    index: &ProgramIndex<'_, '_>,
    ty: &TSType<'_>,
    shadowed: &[HashSet<String>],
) -> bool {
    if index.is_imported_descriptor_type(ty, "MessageDescriptor", shadowed) {
        return true;
    }
    if let TSType::TSUnionType(u) = ty {
        return !u.types.is_empty()
            && u.types.iter().all(|part| {
                matches!(part, TSType::TSUndefinedKeyword(_))
                    || index.is_imported_descriptor_type(part, "MessageDescriptor", shadowed)
            });
    }
    false
}

fn is_broad_annotation(
    index: &ProgramIndex<'_, '_>,
    ty: &TSType<'_>,
    catalog: bool,
    shadowed: &[HashSet<String>],
    seen: &mut HashSet<Span>,
) -> bool {
    if !seen.insert(ty.span()) {
        return false;
    }
    if !catalog && index.is_imported_descriptor_type(ty, "MessageDescriptor", shadowed) {
        return true;
    }
    if let TSType::TSTypeLiteral(lit) = ty {
        return catalog
            && lit.members.iter().all(|member| {
                matches!(
                    member,
                    TSSignature::TSPropertySignature(prop)
                        if prop.type_annotation.as_ref().is_some_and(|ann| {
                            is_descriptor_type(index, &ann.type_annotation, shadowed)
                        })
                )
            });
    }
    if let TSType::TSTypeReference(r) = ty
        && let TSTypeName::IdentifierReference(id) = &r.type_name
    {
        let name = id.name.as_str();
        if !is_shadowed(name, shadowed)
            && let Some(alias) = index.type_aliases.get(name)
        {
            return !alias.has_type_params
                && is_broad_annotation(index, alias.type_annotation, catalog, shadowed, seen);
        }
        if let Some(type_args) = &r.type_arguments {
            if name == "Readonly" && type_args.params.len() == 1 {
                return is_broad_annotation(index, &type_args.params[0], catalog, shadowed, seen);
            }
            if catalog && name == "Record" && type_args.params.len() == 2 {
                return is_descriptor_type(index, &type_args.params[1], shadowed);
            }
        }
    }
    false
}

fn is_typed_map(
    index: &ProgramIndex<'_, '_>,
    ty: &TSType<'_>,
    catalog: bool,
    shadowed: &[HashSet<String>],
) -> bool {
    if !catalog {
        return index.is_imported_descriptor_type(ty, "TypedMessageDescriptor", shadowed);
    }
    let TSType::TSTypeLiteral(lit) = ty else {
        return false;
    };
    lit.members.iter().all(|member| {
        matches!(
            member,
            TSSignature::TSPropertySignature(prop)
                if prop.type_annotation.as_ref().is_some_and(|ann| {
                    index.is_imported_descriptor_type(
                        &ann.type_annotation,
                        "TypedMessageDescriptor",
                        shadowed,
                    )
                })
        )
    })
}

fn analyze_message_annotation<'p, 'a>(
    index: &ProgramIndex<'p, 'a>,
    annotation: &TSType<'a>,
    catalog: bool,
    shadowed: &[HashSet<String>],
) -> AnalyzedAnnotation {
    let mut base = annotation;
    let mut generated = if is_typed_map(index, annotation, catalog, shadowed) {
        Some(annotation)
    } else {
        None
    };

    if catalog
        && let TSType::TSIntersectionType(inter) = annotation
        && inter.types.len() == 2
    {
        let left = &inter.types[0];
        let right = &inter.types[1];
        if is_typed_map(index, right, true, shadowed) {
            base = left;
            generated = Some(right);
        }
    }

    let mut seen = HashSet::new();
    let supported = is_broad_annotation(index, base, catalog, shadowed, &mut seen)
        || is_typed_map(index, base, catalog, shadowed);
    AnalyzedAnnotation {
        annotation_span: annotation.span(),
        generated_span: generated.map(|g| g.span()),
        generated_rendered: generated.and_then(render_type),
        supported,
    }
}

// ---------------------------------------------------------------------------
// Visitor that checks NewExpression + CallExpression in TS programs
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct LocalConstDescriptor {
    block_span: Span,
    id_span: Span,
    is_static_object: bool,
    default_message: Option<String>,
    alias: Option<String>,
}

pub(crate) fn check_program_message_types<'p, 'a, 'ctx>(
    ctx: &mut LintContext<'ctx>,
    program: &'p Program<'a>,
) -> HashSet<Span> {
    let has_supported_import = program.body.iter().any(|stmt| {
        matches!(
            stmt,
            Statement::ImportDeclaration(decl)
                if decl.source.value.as_str().is_some_and(is_supported_module)
        )
    });
    if !has_supported_import
        && !ctx.source.contains("formatMessage")
        && !ctx
            .config
            .settings
            .additional_function_names
            .iter()
            .any(|f| !f.is_empty() && ctx.source.contains(f.as_str()))
    {
        return HashSet::new();
    }
    let index = ProgramIndex::build(program, &ctx.config.settings);
    let mut walker = MessageTypesGenVisitor {
        ctx,
        index,
        shadowed: Vec::new(),
        local_consts: Vec::new(),
        var_annotations: HashMap::new(),
        handled_calls: HashSet::new(),
    };
    walker.visit_program(program);
    walker.handled_calls
}

struct MessageTypesGenVisitor<'p, 'a, 'ctx, 'b> {
    ctx: &'b mut LintContext<'ctx>,
    index: ProgramIndex<'p, 'a>,
    shadowed: Vec<HashSet<String>>,
    local_consts: Vec<HashMap<String, LocalConstDescriptor>>,
    /// Maps a `CallExpression`'s span to the analyzed `TSType` of its enclosing `VariableDeclarator`.
    var_annotations: HashMap<Span, (AnalyzedAnnotation, AnalyzedAnnotation)>,
    /// Spans of `CallExpression`s handled by TS contract verification/generation
    /// (so `message_types::check_call_message_types` skips placeholder checking on them,
    /// matching `eslint-plugin-formatjs`).
    handled_calls: HashSet<Span>,
}

impl<'p, 'a> MessageTypesGenVisitor<'p, 'a, '_, '_> {
    /// Resolve an expression to `(is_static_object, Option<default_message>)` across both
    /// local block `const` bindings and top-level `const` bindings.
    fn resolve_single_descriptor(&self, expr: &Expression<'a>) -> Option<Option<String>> {
        if let Some(obj) = static_object(expr) {
            return Some(extract_default_message_from_object(obj).map(|(m, _)| m));
        }
        let Expression::Identifier(id) = expr else {
            return None;
        };
        // First check local block `const` scopes (innermost to outermost).
        let mut cur_name = id.name.as_str().to_string();
        let mut visited_names = HashSet::new();
        'outer: while visited_names.insert(cur_name.clone()) {
            for scope in self.local_consts.iter().rev() {
                if let Some(local) = scope.get(&cur_name) {
                    // Every reference within this block (except the decl id) must be safe.
                    if let Some(refs) = self.index.all_ref_spans.get(&cur_name) {
                        let unsafe_ref = refs.iter().any(|s| {
                            s.start >= local.block_span.start
                                && s.end <= local.block_span.end
                                && *s != local.id_span
                                && !self.index.safe_descriptor_ref_spans.contains(s)
                        });
                        if unsafe_ref {
                            return None;
                        }
                    }
                    if let Some(alias) = &local.alias {
                        cur_name = alias.clone();
                        continue 'outer;
                    }
                    return if local.is_static_object {
                        Some(local.default_message.clone())
                    } else {
                        None
                    };
                }
            }
            break;
        }
        // Fall back to top-level const resolution.
        let mut seen = HashSet::new();
        let resolved = self
            .index
            .resolve_descriptor(expr, &self.shadowed, &mut seen)?;
        let obj = static_object(resolved)?;
        Some(extract_default_message_from_object(obj).map(|(m, _)| m))
    }
    fn check_new_intl_message_format(&mut self, node: &NewExpression<'a>) {
        let Some((module, "IntlMessageFormat")) =
            self.index
                .imported_helper_for_call(&node.callee, true, &self.shadowed)
        else {
            return;
        };

        let opts = &self.ctx.config.rules.enforce_message_types.options;
        let severity = self.ctx.config.rules.enforce_message_types.severity;
        let generic = node.type_arguments.as_deref();
        if generic.is_none() && !opts.generate_types {
            return;
        }
        let generated = generic.is_some_and(|g| {
            let txt = &self.ctx.source[g.span.start as usize..g.span.end as usize];
            GENERATED_PREFIX_RE.is_match(txt)
        });

        let has_spread = node
            .arguments
            .iter()
            .any(|a| matches!(a, oxc_ast::ast::Argument::SpreadElement(_)));
        let message = node
            .arguments
            .first()
            .and_then(|a| a.as_expression())
            .and_then(static_string_expr);
        let options_arg = node.arguments.get(3).and_then(|a| a.as_expression());
        let options_obj = options_arg.and_then(static_object);

        if message.is_none() || has_spread || (options_arg.is_some() && options_obj.is_none()) {
            if generic.is_some() {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    "Typed messages require static message strings and parser options for contract verification.",
                    node.span,
                ));
            }
            return;
        }
        let message = message.unwrap();

        let mut ignore_tag = false;
        if let Some(obj) = options_obj {
            for prop in &obj.properties {
                let ObjectPropertyKind::ObjectProperty(p) = prop else {
                    continue;
                };
                if get_property_key_name(&p.key, false).as_deref() != Some("ignoreTag") {
                    continue;
                }
                let Expression::BooleanLiteral(b) = &p.value else {
                    if generic.is_some() {
                        self.ctx.report(LintDiagnostic::new(
                            RULE,
                            severity,
                            "Typed messages require static message strings and parser options for contract verification.",
                            node.span,
                        ));
                    }
                    return;
                };
                ignore_tag = b.value;
            }
        }

        let parse_opts = ParserOptions {
            ignore_tag,
            ..ParserOptions::default()
        };
        let ast = match IcuParser::new(&message, parse_opts).parse() {
            Ok(ast) => ast,
            Err(err) => {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    format!("Cannot generate message types: {err}."),
                    node.span,
                ));
                return;
            }
        };

        let raw_contract = match message_types_contract(&ast, module, &opts.ignore_list) {
            Ok(c) => c,
            Err(err) => {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    format!("Cannot generate message types: {err}."),
                    node.span,
                ));
                return;
            }
        };

        let hoisted = hoist_types(&self.index, &self.shadowed, &raw_contract);
        let contract = hoisted.text;

        if let Some(g) = generic {
            if g.params.len() == 1
                && render_type(&g.params[0]).as_deref() == Some(contract.as_str())
                && !generated
            {
                return;
            }
            if g.params.len() != 1 {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    "Unsupported number of generic arguments; update the call manually.",
                    g.span,
                ));
                return;
            }
        }

        let expected = format!("<{contract}>");
        let mut edits = hoisted.edits;
        if let Some(g) = generic {
            edits.push(TextEdit::new(g.span, expected));
        } else {
            let pos = node.callee.span().end;
            edits.push(TextEdit::new(Span::new(pos, pos), expected));
        }
        self.ctx.report(
            LintDiagnostic::new(
                RULE,
                severity,
                "Generate or refresh the ICU argument contract.",
                node.span,
            )
            .with_fix(Fix { edits }),
        );
    }

    fn check_inline_call(&mut self, call: &CallExpression<'a>) -> bool {
        if matches!(call.callee, Expression::ComputedMemberExpression(_)) {
            return false;
        }
        if !is_intl_format_message_call(call, &self.ctx.config.settings) {
            return false;
        }

        let opts = &self.ctx.config.rules.enforce_message_types.options;
        let severity = self.ctx.config.rules.enforce_message_types.severity;
        let generic = call.type_arguments.as_deref();
        if generic.is_none() && !opts.generate_types {
            return false;
        }

        let generated = generic.is_some_and(|g| {
            let txt = &self.ctx.source[g.span.start as usize..g.span.end as usize];
            GENERATED_PREFIX_RE.is_match(txt)
        });

        let Some(first_expr) = call.arguments.first().and_then(|a| a.as_expression()) else {
            if generic.is_some() {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    "Typed messages require static message strings and parser options for contract verification.",
                    call.span,
                ));
            }
            return false;
        };

        let Some(maybe_default_msg) = self.resolve_single_descriptor(first_expr) else {
            if generic.is_some() {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    "Typed messages require static message strings and parser options for contract verification.",
                    call.span,
                ));
            }
            return false;
        };

        // Determine ignoreTag from 3rd arg or settings.
        let ignore_tag = match call.arguments.get(2) {
            None => Some(self.ctx.config.settings.ignore_tag),
            Some(arg) => match arg.as_expression().and_then(static_object) {
                None => None,
                Some(obj) => {
                    let mut found = Some(self.ctx.config.settings.ignore_tag);
                    for prop in &obj.properties {
                        let ObjectPropertyKind::ObjectProperty(p) = prop else {
                            continue;
                        };
                        if get_property_key_name(&p.key, false).as_deref() == Some("ignoreTag") {
                            if let Expression::BooleanLiteral(b) = &p.value {
                                found = Some(b.value);
                            } else {
                                found = None;
                            }
                        }
                    }
                    found
                }
            },
        };
        let Some(ignore_tag) = ignore_tag else {
            if generic.is_some() {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    "Typed messages require static message strings and parser options for contract verification.",
                    call.span,
                ));
            }
            return generic.is_some();
        };

        let Some(default_msg) = maybe_default_msg else {
            if generic.is_some() {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    "Typed messages require static message strings and parser options for contract verification.",
                    call.span,
                ));
            }
            return false;
        };

        let module = opts
            .module_source
            .as_deref()
            .or(self.index.existing_descriptor_module)
            .unwrap_or("@formatjs/intl");

        let parse_opts = ParserOptions {
            ignore_tag,
            ..ParserOptions::default()
        };
        let ast = match IcuParser::new(&default_msg, parse_opts).parse() {
            Ok(ast) => ast,
            Err(err) => {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    format!("Cannot generate message types: {err}."),
                    call.span,
                ));
                return true;
            }
        };

        let raw_contract = match message_types_contract(&ast, module, &opts.ignore_list) {
            Ok(c) => c,
            Err(err) => {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    format!("Cannot generate message types: {err}."),
                    call.span,
                ));
                return true;
            }
        };

        let empty_contract = format!("import({}).NoMessageValues", json_quote(module));
        let is_empty_contract = raw_contract == empty_contract;

        let hoisted = hoist_types(&self.index, &self.shadowed, &raw_contract);
        let contract = hoisted.text;

        if is_empty_contract && call.arguments.len() == 1 {
            let Some(g) = generic else {
                return true;
            };
            if g.params.len() == 1 {
                self.ctx.report(
                    LintDiagnostic::new(
                        RULE,
                        severity,
                        "Generate or refresh the ICU argument contract.",
                        g.span,
                    )
                    .with_fix(Fix::delete(g.span)),
                );
                return true;
            }
        }

        if let Some(g) = generic {
            if (1..=2).contains(&g.params.len())
                && render_type(&g.params[0]).as_deref() == Some(contract.as_str())
                && !generated
            {
                return true;
            }
            if g.params.is_empty() || g.params.len() > 2 {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    "Unsupported number of generic arguments; update the call manually.",
                    g.span,
                ));
                return true;
            }
        }

        let mut edits = hoisted.edits;
        if let Some(g) = generic
            && let Some(first_param) = g.params.first()
        {
            edits.push(TextEdit::new(
                Span::new(g.span.start + 1, first_param.span().end),
                contract,
            ));
        } else {
            let insert_pos = optional_callee_insert_pos(self.ctx.source, call);
            edits.push(TextEdit::new(
                Span::new(insert_pos, insert_pos),
                format!("<{contract}>"),
            ));
        }

        self.ctx.report(
            LintDiagnostic::new(
                RULE,
                severity,
                "Generate or refresh the ICU argument contract.",
                call.span,
            )
            .with_fix(Fix { edits }),
        );
        true
    }

    fn check_define_call(
        &mut self,
        call: &CallExpression<'a>,
        module: &'a str,
        helper: &'static str,
    ) {
        let opts = &self.ctx.config.rules.enforce_message_types.options;
        let severity = self.ctx.config.rules.enforce_message_types.severity;
        let generic = call.type_arguments.as_deref();
        let generated = generic.is_some_and(|g| {
            let txt = &self.ctx.source[g.span.start as usize..g.span.end as usize];
            GENERATED_PREFIX_RE.is_match(txt)
        });

        let options_arg = call.arguments.get(1).and_then(|a| a.as_expression());
        let typed = options_arg.and_then(static_object).is_some_and(|obj| {
            obj.properties.len() == 1
                && obj.properties.iter().any(|p| {
                    matches!(
                        p,
                        ObjectPropertyKind::ObjectProperty(prop)
                            if get_property_key_name(&prop.key, false).as_deref() == Some("typed")
                                && matches!(&prop.value, Expression::BooleanLiteral(b) if b.value)
                    )
                })
        });

        if generic.is_none() && !typed && !opts.generate_types {
            return;
        }
        if call.arguments.len() > 2 || (options_arg.is_some() && !typed) {
            return;
        }

        let Some(first_expr) = call.arguments.first().and_then(|a| a.as_expression()) else {
            if generic.is_some() || typed {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    "Typed messages require static message strings and parser options for contract verification.",
                    call.span,
                ));
            }
            return;
        };

        struct CatalogEntry {
            /// `Some(Some(msg))` = static object with static `defaultMessage`;
            /// `Some(None)` = static object without valid `defaultMessage`;
            /// `None` = not a static object.
            resolved_msg: Option<Option<String>>,
            reference: Option<String>,
            key: String,
        }

        let catalog = helper == "defineMessages";

        let entries: Vec<CatalogEntry> = if catalog {
            let mut seen = HashSet::new();
            let resolved = self
                .index
                .resolve_descriptor(first_expr, &self.shadowed, &mut seen);
            let Some(Expression::ObjectExpression(desc_obj)) = resolved else {
                if generic.is_some() || typed {
                    self.ctx.report(LintDiagnostic::new(
                        RULE,
                        severity,
                        "Typed messages require static message strings and parser options for contract verification.",
                        call.span,
                    ));
                }
                return;
            };
            let all_valid_props = desc_obj.properties.iter().all(|p| {
                matches!(
                    p,
                    ObjectPropertyKind::ObjectProperty(prop)
                        if is_static_property_key(&prop.key)
                            || prop
                                .key
                                .as_expression()
                                .and_then(type_query_expr)
                                .is_some()
                )
            });
            if !all_valid_props {
                if generic.is_some() || typed {
                    self.ctx.report(LintDiagnostic::new(
                        RULE,
                        severity,
                        "Typed messages require static message strings and parser options for contract verification.",
                        call.span,
                    ));
                }
                return;
            }
            desc_obj
                .properties
                .iter()
                .filter_map(|p| {
                    let ObjectPropertyKind::ObjectProperty(prop) = p else {
                        return None;
                    };
                    let resolved_msg = self.resolve_single_descriptor(&prop.value);
                    let reference = type_query_expr(&prop.value);
                    let key = if !is_static_property_key(&prop.key) {
                        let q = prop.key.as_expression().and_then(type_query_expr)?;
                        format!("[{q}]")
                    } else {
                        let k = static_property_key_name(&prop.key)?;
                        json_quote(&k)
                    };
                    Some(CatalogEntry {
                        resolved_msg,
                        reference,
                        key,
                    })
                })
                .collect()
        } else {
            let resolved_msg = self.resolve_single_descriptor(first_expr);
            if resolved_msg.is_none() {
                if generic.is_some() || typed {
                    self.ctx.report(LintDiagnostic::new(
                        RULE,
                        severity,
                        "Typed messages require static message strings and parser options for contract verification.",
                        call.span,
                    ));
                }
                return;
            }
            vec![CatalogEntry {
                resolved_msg,
                reference: None,
                key: String::new(),
            }]
        };

        let mut types = Vec::with_capacity(entries.len());
        let parse_opts = ParserOptions {
            ignore_tag: self.ctx.config.settings.ignore_tag,
            ..ParserOptions::default()
        };
        for entry in &entries {
            if let Some(maybe_msg) = &entry.resolved_msg {
                if let Some(default_msg) = maybe_msg {
                    let ast = match IcuParser::new(default_msg, parse_opts.clone()).parse() {
                        Ok(ast) => ast,
                        Err(err) => {
                            self.ctx.report(LintDiagnostic::new(
                                RULE,
                                severity,
                                format!("Cannot generate message types: {err}."),
                                call.span,
                            ));
                            return;
                        }
                    };
                    match message_types_contract(&ast, module, &opts.ignore_list) {
                        Ok(c) => {
                            types.push(c);
                            continue;
                        }
                        Err(err) => {
                            self.ctx.report(LintDiagnostic::new(
                                RULE,
                                severity,
                                format!("Cannot generate message types: {err}."),
                                call.span,
                            ));
                            return;
                        }
                    }
                }
            } else if catalog && let Some(ref_name) = &entry.reference {
                types.push(format!(
                    "import({}).MessageValuesOf<typeof {ref_name}>",
                    json_quote(module)
                ));
                continue;
            }
            if generic.is_some() || typed {
                self.ctx.report(LintDiagnostic::new(
                    RULE,
                    severity,
                    "Typed messages require static message strings and parser options for contract verification.",
                    call.span,
                ));
            }
            return;
        }

        let annotation = self.var_annotations.get(&call.span).map(|(single, cat)| {
            if catalog { cat.clone() } else { single.clone() }
        });
        if let Some(ann) = &annotation
            && !ann.supported
        {
            self.ctx.report(LintDiagnostic::new(
                RULE,
                severity,
                "Message annotation may erase ICU contracts; use TypedMessageDescriptor types.",
                ann.annotation_span,
            ));
            return;
        }

        let quoted_module = json_quote(module);
        let empty_contract = format!("import({quoted_module}).NoMessageValues");

        let raw_catalog_type = annotation.as_ref().map(|_| {
            if !catalog {
                if types[0] == empty_contract {
                    format!("import({quoted_module}).TypedMessageDescriptor")
                } else {
                    format!(
                        "import({quoted_module}).TypedMessageDescriptor<{}>",
                        types[0]
                    )
                }
            } else if entries.is_empty() {
                "{}".to_string()
            } else {
                let parts: Vec<String> = entries
                    .iter()
                    .enumerate()
                    .map(|(i, e)| {
                        if types[i] == empty_contract {
                            format!(
                                "readonly {}: import({quoted_module}).TypedMessageDescriptor",
                                e.key
                            )
                        } else {
                            format!(
                                "readonly {}: import({quoted_module}).TypedMessageDescriptor<{}>",
                                e.key, types[i]
                            )
                        }
                    })
                    .collect();
                format!("{{ {} }}", parts.join("; "))
            }
        });

        let raw_contract = if !catalog {
            types[0].clone()
        } else if entries.is_empty() {
            "{}".to_string()
        } else {
            let parts: Vec<String> = entries
                .iter()
                .enumerate()
                .map(|(i, e)| format!("readonly {}: {}", e.key, types[i]))
                .collect();
            format!("{{ {} }}", parts.join("; "))
        };

        let omit_contract = types.iter().all(|t| t == &empty_contract)
            && generic.is_none_or(|g| g.params.len() == 1);

        let combined = format!(
            "{}{}",
            if omit_contract { "" } else { &raw_contract },
            raw_catalog_type
                .as_deref()
                .map(|ct| format!("\n{ct}"))
                .unwrap_or_default()
        );
        let hoisted = hoist_types(&self.index, &self.shadowed, &combined);
        let mut split = hoisted.text.splitn(2, '\n');
        let contract = split.next().unwrap_or("").to_string();
        let catalog_type = split.next().map(String::from);

        let annotation_matches = match (&annotation, &catalog_type) {
            (None, _) => true,
            (Some(ann), Some(ct)) => {
                ann.generated_span == Some(ann.annotation_span)
                    && ann.generated_rendered.as_deref() == Some(ct.as_str())
            }
            _ => false,
        };

        if omit_contract && generic.is_none() && annotation_matches {
            return;
        }
        if !omit_contract
            && let Some(g) = generic
            && (1..=2).contains(&g.params.len())
            && render_type(&g.params[0]).as_deref() == Some(contract.as_str())
            && !generated
            && annotation_matches
        {
            return;
        }
        if let Some(g) = generic
            && (g.params.is_empty() || g.params.len() > 2)
        {
            self.ctx.report(LintDiagnostic::new(
                RULE,
                severity,
                "Unsupported number of generic arguments; update the call manually.",
                g.span,
            ));
            return;
        }

        let mut replaced_spans = Vec::new();
        if let Some(g) = generic
            && let Some(first_param) = g.params.first()
        {
            replaced_spans.push(first_param.span());
        }
        if let Some(ann) = &annotation
            && !annotation_matches
        {
            replaced_spans.push(ann.annotation_span);
        }

        let mut replacement_concat = contract.clone();
        if let Some(ct) = &catalog_type {
            replacement_concat.push_str(ct);
        }

        let mut edits = hoisted.edits;
        edits.extend(obsolete_types(
            self.ctx.source,
            &self.index,
            &replaced_spans,
            &replacement_concat,
        ));

        if omit_contract {
            if let Some(g) = generic {
                edits.push(TextEdit::new(g.span, ""));
            }
        } else if let Some(g) = generic
            && let Some(first_param) = g.params.first()
        {
            edits.push(TextEdit::new(
                Span::new(g.span.start + 1, first_param.span().end),
                contract,
            ));
        } else {
            let insert_pos = optional_callee_insert_pos(self.ctx.source, call);
            edits.push(TextEdit::new(
                Span::new(insert_pos, insert_pos),
                format!("<{contract}>"),
            ));
        }

        if let Some(ann) = &annotation
            && !annotation_matches
            && let Some(ct) = catalog_type
        {
            edits.push(TextEdit::new(ann.annotation_span, ct));
        }

        self.ctx.report(
            LintDiagnostic::new(
                RULE,
                severity,
                "Generate or refresh the ICU argument contract.",
                call.span,
            )
            .with_fix(Fix { edits }),
        );
    }
}

fn collect_statement_scope(
    stmts: &[Statement<'_>],
    block_span: Span,
) -> (HashSet<String>, HashMap<String, LocalConstDescriptor>) {
    let mut scope = HashSet::new();
    let mut consts = HashMap::new();
    for stmt in stmts {
        match stmt {
            Statement::VariableDeclaration(vd) => {
                for d in &vd.declarations {
                    collect_binding_names(&d.id, &mut scope);
                    if vd.kind == VariableDeclarationKind::Const
                        && let BindingPattern::BindingIdentifier(id) = &d.id
                        && let Some(init) = &d.init
                    {
                        let entry = if let Some(obj) = static_object(init) {
                            LocalConstDescriptor {
                                block_span,
                                id_span: id.span,
                                is_static_object: true,
                                default_message: extract_default_message_from_object(obj)
                                    .map(|(m, _)| m),
                                alias: None,
                            }
                        } else if let Expression::Identifier(alias_id) = init {
                            LocalConstDescriptor {
                                block_span,
                                id_span: id.span,
                                is_static_object: false,
                                default_message: None,
                                alias: Some(alias_id.name.to_string()),
                            }
                        } else {
                            LocalConstDescriptor {
                                block_span,
                                id_span: id.span,
                                is_static_object: false,
                                default_message: None,
                                alias: None,
                            }
                        };
                        consts.insert(id.name.to_string(), entry);
                    }
                }
            }
            Statement::FunctionDeclaration(f) => {
                if let Some(id) = &f.id {
                    scope.insert(id.name.to_string());
                }
            }
            Statement::ClassDeclaration(c) => {
                if let Some(id) = &c.id {
                    scope.insert(id.name.to_string());
                }
            }
            Statement::TSTypeAliasDeclaration(ta) => {
                scope.insert(ta.id.name.to_string());
            }
            _ => {}
        }
    }
    (scope, consts)
}

fn optional_callee_insert_pos(source: &str, call: &CallExpression<'_>) -> u32 {
    let callee_end = call.callee.span().end;
    if !call.optional {
        return callee_end;
    }
    let rest = &source[callee_end as usize..];
    if let Some(idx) = rest.find("?.") {
        callee_end + (idx + 2) as u32
    } else {
        callee_end
    }
}

impl<'a> Visit<'a> for MessageTypesGenVisitor<'_, 'a, '_, '_> {
    fn visit_variable_declarator(&mut self, decl: &VariableDeclarator<'a>) {
        if let Some(init) = &decl.init
            && let Some(ty_ann) = &decl.type_annotation
        {
            let single = analyze_message_annotation(
                &self.index,
                &ty_ann.type_annotation,
                false,
                &self.shadowed,
            );
            let catalog = analyze_message_annotation(
                &self.index,
                &ty_ann.type_annotation,
                true,
                &self.shadowed,
            );
            self.var_annotations.insert(init.span(), (single, catalog));
        }
        walk::walk_variable_declarator(self, decl);
    }

    fn visit_new_expression(&mut self, node: &NewExpression<'a>) {
        self.check_new_intl_message_format(node);
        walk::walk_new_expression(self, node);
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if let Some((module, helper)) =
            self.index
                .imported_helper_for_call(&call.callee, false, &self.shadowed)
        {
            self.handled_calls.insert(call.span);
            self.check_define_call(call, module, helper);
        } else if self.check_inline_call(call) {
            self.handled_calls.insert(call.span);
        }
        walk::walk_call_expression(self, call);
    }

    fn visit_function(&mut self, func: &Function<'a>, flags: oxc::syntax::scope::ScopeFlags) {
        let mut scope = HashSet::new();
        if let Some(id) = &func.id {
            scope.insert(id.name.to_string());
        }
        for param in &func.params.items {
            collect_binding_names(&param.pattern, &mut scope);
        }
        if let Some(rest) = &func.params.rest {
            collect_binding_names(&rest.rest.argument, &mut scope);
        }
        self.shadowed.push(scope);
        walk::walk_function(self, func, flags);
        self.shadowed.pop();
    }

    fn visit_arrow_function_expression(&mut self, func: &ArrowFunctionExpression<'a>) {
        let mut scope = HashSet::new();
        for param in &func.params.items {
            collect_binding_names(&param.pattern, &mut scope);
        }
        if let Some(rest) = &func.params.rest {
            collect_binding_names(&rest.rest.argument, &mut scope);
        }
        self.shadowed.push(scope);
        walk::walk_arrow_function_expression(self, func);
        self.shadowed.pop();
    }

    fn visit_function_body(&mut self, body: &FunctionBody<'a>) {
        let (scope, consts) = collect_statement_scope(&body.statements, body.span);
        self.shadowed.push(scope);
        self.local_consts.push(consts);
        walk::walk_function_body(self, body);
        self.local_consts.pop();
        self.shadowed.pop();
    }

    fn visit_block_statement(&mut self, block: &BlockStatement<'a>) {
        let (scope, consts) = collect_statement_scope(&block.body, block.span);
        self.shadowed.push(scope);
        self.local_consts.push(consts);
        walk::walk_block_statement(self, block);
        self.local_consts.pop();
        self.shadowed.pop();
    }

    fn visit_catch_clause(&mut self, clause: &CatchClause<'a>) {
        let mut scope = HashSet::new();
        if let Some(param) = &clause.param {
            collect_binding_names(&param.pattern, &mut scope);
        }
        self.shadowed.push(scope);
        walk::walk_catch_clause(self, clause);
        self.shadowed.pop();
    }

    fn visit_class(&mut self, class: &Class<'a>) {
        let mut scope = HashSet::new();
        if let Some(id) = &class.id {
            scope.insert(id.name.to_string());
        }
        self.shadowed.push(scope);
        walk::walk_class(self, class);
        self.shadowed.pop();
    }
}

#[cfg(test)]
mod tests {
    use crate::config::{EnforceMessageTypesOptions, LintConfig, RuleEntry};
    use crate::{LintDiagnostic, Severity, apply_fixes, lint_source};
    use oxc_span::SourceType;

    fn lint_source_and_fix(
        src: &str,
        source_type: SourceType,
        cfg: &LintConfig,
    ) -> (String, Vec<LintDiagnostic>) {
        let mut current = src.to_string();
        for _ in 0..10 {
            let diags = lint_source(&current, source_type, cfg);
            let (next, applied) = apply_fixes(&current, &diags);
            if applied == 0 || next == current {
                return (current, diags);
            }
            current = next;
        }
        let diags = lint_source(&current, source_type, cfg);
        (current, diags)
    }

    fn cfg_generate_types() -> LintConfig {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_message_types = RuleEntry::with(
            Severity::Error,
            EnforceMessageTypesOptions {
                generate_types: true,
                ignore_list: Vec::new(),
                module_source: None,
            },
        );
        cfg
    }

    #[test]
    fn generates_and_hoists_define_message_contract() {
        let cfg = cfg_generate_types();
        let src = r#"import { defineMessage } from 'react-intl';
const m = defineMessage({ defaultMessage: 'Hello {name}' });
"#;
        let (fixed, diags) = lint_source_and_fix(src, SourceType::ts(), &cfg);
        assert!(diags.is_empty(), "remaining diagnostics: {diags:?}");
        assert!(
            fixed.contains(r#"import type {MessageValue} from "react-intl";"#),
            "fixed:\n{fixed}"
        );
        assert!(
            fixed.contains(r#"defineMessage<{ readonly "name": MessageValue }>({"#),
            "fixed:\n{fixed}"
        );
        // Re-linting the fixed output must be clean.
        assert!(lint_source(&fixed, SourceType::ts(), &cfg).is_empty());
    }

    #[test]
    fn omits_contract_for_plain_define_message_unless_typed() {
        let cfg = cfg_generate_types();
        let plain = r#"import { defineMessage } from 'react-intl';
const m = defineMessage({ defaultMessage: 'Plain text' });
"#;
        assert!(lint_source(plain, SourceType::ts(), &cfg).is_empty());

        let annotated = r#"import { defineMessage, type MessageDescriptor } from 'react-intl';
const m: MessageDescriptor = defineMessage({ defaultMessage: 'Plain text' });
"#;
        let (fixed, diags) = lint_source_and_fix(annotated, SourceType::ts(), &cfg);
        assert!(diags.is_empty(), "remaining diagnostics: {diags:?}");
        assert!(
            fixed.contains(r#"import type {TypedMessageDescriptor} from "react-intl";"#),
            "fixed:\n{fixed}"
        );
        assert!(
            fixed.contains(
                "const m: TypedMessageDescriptor = defineMessage({ defaultMessage: 'Plain text' });"
            ),
            "fixed:\n{fixed}"
        );
    }

    #[test]
    fn generates_define_messages_catalog_with_mixed_types() {
        let cfg = cfg_generate_types();
        let src = r#"import { defineMessages } from 'react-intl';
const messages = defineMessages({
  greeting: { defaultMessage: 'Hi <b>{name}</b>' },
  items: { defaultMessage: '{count, plural, one {# item} other {# items}}' },
  plain: { defaultMessage: 'Done' },
});
"#;
        let (fixed, diags) = lint_source_and_fix(src, SourceType::ts(), &cfg);
        assert!(diags.is_empty(), "remaining diagnostics: {diags:?}");
        assert!(fixed.contains("MessageTag"), "fixed:\n{fixed}");
        assert!(fixed.contains("MessageValue"), "fixed:\n{fixed}");
        assert!(fixed.contains("NoMessageValues"), "fixed:\n{fixed}");
        assert!(fixed.contains("number | bigint"), "fixed:\n{fixed}");
        assert!(lint_source(&fixed, SourceType::ts(), &cfg).is_empty());
    }

    #[test]
    fn rewrites_broad_variable_annotation_on_define_messages() {
        let cfg = cfg_generate_types();
        let src = r#"import { defineMessages, type MessageDescriptor } from 'react-intl';
const messages: Record<string, MessageDescriptor> = defineMessages({
  hello: { defaultMessage: 'Hello {name}' },
});
"#;
        let (fixed, diags) = lint_source_and_fix(src, SourceType::ts(), &cfg);
        assert!(diags.is_empty(), "remaining diagnostics: {diags:?}");
        assert!(
            fixed.contains("TypedMessageDescriptor"),
            "expected TypedMessageDescriptor in:\n{fixed}"
        );
        assert!(lint_source(&fixed, SourceType::ts(), &cfg).is_empty());
    }

    #[test]
    fn generates_new_intl_message_format_contract() {
        let cfg = cfg_generate_types();
        let src = r#"import { IntlMessageFormat } from 'intl-messageformat';
const mf = new IntlMessageFormat('{count, number} items', 'en');
"#;
        let (fixed, diags) = lint_source_and_fix(src, SourceType::ts(), &cfg);
        assert!(diags.is_empty(), "remaining diagnostics: {diags:?}");
        assert!(
            fixed.contains(r#"new IntlMessageFormat<{ readonly "count": number | bigint }>("#),
            "fixed:\n{fixed}"
        );
    }

    #[test]
    fn inline_format_message_respects_module_source_and_ignore_list() {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_message_types = RuleEntry::with(
            Severity::Error,
            EnforceMessageTypesOptions {
                generate_types: true,
                ignore_list: vec!["b".to_string()],
                module_source: Some("react-intl".to_string()),
            },
        );
        let src = r#"intl.formatMessage({ defaultMessage: '<b>{name}</b>' }, { name: 'World' });
"#;
        let (fixed, diags) = lint_source_and_fix(src, SourceType::ts(), &cfg);
        assert!(diags.is_empty(), "remaining diagnostics: {diags:?}");
        assert!(
            fixed.contains(r#"import type {MessageTag, MessageValue} from "react-intl";"#),
            "fixed:\n{fixed}"
        );
        assert!(
            fixed.contains(
                r#"intl.formatMessage<{ readonly "b"?: MessageTag; readonly "name": MessageValue }>("#
            ),
            "b in ignoreList should be optional:\n{fixed}"
        );
    }

    #[test]
    fn resolves_local_const_descriptor_inside_arrow_function() {
        let cfg = cfg_generate_types();
        let src = r#"import { defineMessage, defineMessages } from '@formatjs/intl';
const run = () => {
  const descriptor = { id: 'k', defaultMessage: '{count, number}' };
  const single = defineMessage<{ readonly count: number | bigint }>(descriptor, { typed: true });
  const catalog = defineMessages<{ readonly count: { readonly count: number | bigint } }>(
    { count: descriptor },
    { typed: true },
  );
  return [single, catalog];
};
"#;
        let diags = lint_source(src, SourceType::ts(), &cfg);
        assert!(diags.is_empty(), "unexpected diagnostics: {diags:?}");
    }

    #[test]
    fn refreshes_stale_contract_and_cleans_obsolete_import() {
        let cfg = cfg_generate_types();
        let src = r#"import { defineMessage } from 'react-intl';
import type { MessageValue } from 'react-intl';
const m = defineMessage<{ readonly name: MessageValue }>({ defaultMessage: 'Plain' });
"#;
        let (fixed, diags) = lint_source_and_fix(src, SourceType::ts(), &cfg);
        assert!(diags.is_empty(), "remaining diagnostics: {diags:?}");
        assert!(
            fixed.contains("const m = defineMessage({ defaultMessage: 'Plain' });"),
            "stale contract on plain defineMessage should be removed:\n{fixed}"
        );
        assert!(
            !fixed.contains("MessageValue"),
            "obsolete MessageValue import should be removed:\n{fixed}"
        );
    }

    #[test]
    fn respects_lexical_shadowing_for_helper_and_hoisted_type() {
        let cfg = cfg_generate_types();
        let src = r#"import { defineMessage } from 'react-intl';
function demo(defineMessage: (x: unknown) => void) {
  defineMessage({ defaultMessage: 'Hello {name}' });
}
type MessageValue = string;
const m = defineMessage({ defaultMessage: 'Hello {name}' });
"#;
        let (fixed, diags) = lint_source_and_fix(src, SourceType::ts(), &cfg);
        assert!(diags.is_empty(), "remaining diagnostics: {diags:?}");
        assert!(
            fixed.contains(r#"import type {MessageValue as MessageValue1} from "react-intl";"#),
            "expected collision-safe alias in:\n{fixed}"
        );
        assert!(
            fixed.contains(r#"defineMessage<{ readonly "name": MessageValue1 }>({"#),
            "fixed:\n{fixed}"
        );
    }

    #[test]
    fn multiple_calls_in_same_file_do_not_duplicate_hoisted_import() {
        let cfg = cfg_generate_types();
        let src = r#"import { defineMessage } from 'react-intl';
const a = defineMessage({ defaultMessage: 'Hi {x}' });
const b = defineMessage({ defaultMessage: 'Bye {y}' });
"#;
        let (fixed, diags) = lint_source_and_fix(src, SourceType::ts(), &cfg);
        assert!(diags.is_empty(), "remaining diagnostics: {diags:?}");
        assert_eq!(
            fixed
                .matches(r#"import type {MessageValue} from "react-intl";"#)
                .count(),
            1,
            "hoisted import should appear once:\n{fixed}"
        );
        assert!(fixed.contains(r#"defineMessage<{ readonly "x": MessageValue }>({"#));
        assert!(fixed.contains(r#"defineMessage<{ readonly "y": MessageValue }>({"#));
    }
}
