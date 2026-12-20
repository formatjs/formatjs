use anyhow::{Result, bail};
use oxc_ast::ast::{CallExpression, ChainElement, Expression};
use oxc_span::{GetSpan, Span};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tsrs_ast::{Kind, Node, SourceFile, Symbol, SymbolFlags};
use tsrs_astnav::{get_start_of_node, get_token_at_position};
use tsrs_checker::{Checker, ContextFlags, LiteralValue, SignatureKind, Type, TypeFlags};
use tsrs_compiler::{
    CheckerHandle, Context as TsrsContext, Program, ProgramOptions, ProgramRegions,
    free_unshared_program, new_cached_fs_compiler_host, new_program,
};
use tsrs_core::{CompilerOptions, P, Tristate, tspath};
use tsrs_tsoptions::{ParseConfigHost, get_parsed_command_line_of_config_file};
use tsrs_vfs::{FS, bundled, osvfs};

/// Type classification of a placeholder value for `no-count-without-plural`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CountPlaceholderTypeKind {
    /// Resolved type is numeric (`number`, `bigint`, numeric literal, numeric enum, or numeric union).
    Numeric,
    /// Resolved type is definitely non-numeric (e.g. `string`, `boolean`, `Date`, object).
    NonNumeric,
    /// Could not resolve a concrete classification (`any`, `unknown`, `never`, mixed union, missing).
    Indeterminate,
}

/// Expected ICU placeholder value kind used for type-aware checking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceholderExpectedType {
    Any,
    NumberOrBigInt,
    NumberOnly,
    DateOrNumber,
    String,
    TagFunction,
}

/// Receiver kind confirmed by TypeScript for `no-native-locale-format`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeLocaleReceiverKind {
    Date,
    Number,
    DateOrNumber,
}

/// Resolution result for identifying `IntlShape.formatMessage` calls via TypeScript types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatMessageCallResolution {
    /// Confirmed by TypeScript to be a FormatJS `IntlShape` / `IntlFormatters` `formatMessage` call.
    Confirmed,
    /// Confirmed by TypeScript to be a method on an unrelated named class/interface.
    NotFormatMessage,
    /// TypeScript could not determine (e.g. `any`, `unknown`, anonymous object literal, unresolved).
    Indeterminate,
}

/// Outcome of a type-aware compatibility check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeCheckOutcome {
    /// TypeScript resolved a concrete type that is compatible with the expected placeholder kind.
    Compatible,
    /// TypeScript resolved a concrete type that is definitely incompatible.
    Incompatible(String),
    /// Could not resolve a concrete type (`any`, `unknown`, `never`, unresolved span, etc.).
    Indeterminate,
}

/// A single property resolved from a TypeScript object type (e.g. the `values` argument
/// of `intl.formatMessage(desc, values)` or `<FormattedMessage values={vals} />`).
#[derive(Debug, Clone)]
pub struct ResolvedProperty {
    pub name: String,
    pub optional: bool,
    ts_type: P<Type>,
}

/// A loaded TypeScript project backed by `oxc-project/tsrs`.
///
/// Created once per lint run (from an explicit `--tsconfig` or auto-discovered `tsconfig.json`)
/// and shared safely across parallel file linting threads via `for_file`.
pub struct TypeProject {
    program: &'static Program,
    /// Keeps the program's arena regions alive until `Drop` frees the program.
    _regions: Arc<ProgramRegions>,
    tsconfig_path: PathBuf,
}

// SAFETY: `tsrs_compiler::Program` is `Send + Sync`; checkers are acquired per-file via
// `Program::get_type_checker_for_file`, which synchronizes access internally.
unsafe impl Send for TypeProject {}
unsafe impl Sync for TypeProject {}

impl Drop for TypeProject {
    fn drop(&mut self) {
        // SAFETY: `self.program` was created by `new_program` exclusively for this `TypeProject`
        // and never shared with `update_program`. All `FileTypeContext` borrows have ended before
        // `Drop` runs.
        unsafe {
            free_unshared_program(self.program);
        }
    }
}

struct StaticFsRef(&'static dyn FS);

impl FS for StaticFsRef {
    fn use_case_sensitive_file_names(&self) -> bool {
        self.0.use_case_sensitive_file_names()
    }

    fn file_exists(&self, path: &str) -> bool {
        self.0.file_exists(path)
    }

    fn read_file(&self, path: &str) -> Option<String> {
        self.0.read_file(path)
    }

    fn directory_exists(&self, path: &str) -> bool {
        self.0.directory_exists(path)
    }

    fn get_accessible_entries(&self, path: &str) -> tsrs_vfs::Entries {
        self.0.get_accessible_entries(path)
    }

    fn stat(&self, path: &str) -> Option<tsrs_vfs::FileInfo> {
        self.0.stat(path)
    }

    fn realpath(&self, path: &str) -> String {
        self.0.realpath(path)
    }

    fn write_file(&self, path: &str, data: &str) -> std::result::Result<(), String> {
        self.0.write_file(path, data)
    }

    fn append_file(&self, path: &str, data: &str) -> std::result::Result<(), String> {
        self.0.append_file(path, data)
    }

    fn remove(&self, path: &str) -> std::result::Result<(), String> {
        self.0.remove(path)
    }

    fn chtimes(
        &self,
        path: &str,
        atime: std::time::SystemTime,
        mtime: std::time::SystemTime,
    ) -> std::result::Result<(), String> {
        self.0.chtimes(path, atime, mtime)
    }
}

struct SimpleParseConfigHost {
    fs: Arc<dyn FS>,
    current_directory: String,
}

impl ParseConfigHost for SimpleParseConfigHost {
    fn fs(&self) -> &dyn FS {
        self.fs.as_ref()
    }

    fn get_current_directory(&self) -> &str {
        &self.current_directory
    }
}

impl TypeProject {
    /// Load a TypeScript project from an explicit `tsconfig.json` path.
    pub fn from_tsconfig(tsconfig_path: &Path) -> Result<Self> {
        let abs_tsconfig = std::fs::canonicalize(tsconfig_path).unwrap_or_else(|_| {
            if tsconfig_path.is_absolute() {
                tsconfig_path.to_path_buf()
            } else {
                std::env::current_dir()
                    .unwrap_or_else(|_| PathBuf::from("."))
                    .join(tsconfig_path)
            }
        });

        if !abs_tsconfig.is_file() {
            bail!(
                "TypeScript config file not found: {}",
                tsconfig_path.display()
            );
        }

        let current_dir = abs_tsconfig
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_string_lossy()
            .into_owned();
        let current_dir = tspath::normalize_path(&current_dir);
        let config_file_str = tspath::normalize_path(&abs_tsconfig.to_string_lossy());

        let fs: Arc<dyn FS> = Arc::new(bundled::wrap_fs(StaticFsRef(osvfs::fs())));
        let parse_host = SimpleParseConfigHost {
            fs: Arc::clone(&fs),
            current_directory: current_dir.clone(),
        };

        let mut override_opts = CompilerOptions::default();
        override_opts.no_emit = Tristate::True;

        let (parsed, errors) = get_parsed_command_line_of_config_file(
            &config_file_str,
            Some(&override_opts),
            None,
            &parse_host,
            None,
        );

        let Some(parsed) = parsed else {
            let msg = errors
                .first()
                .map(|d| d.to_string())
                .unwrap_or_else(|| "unknown tsconfig parse error".to_string());
            bail!(
                "Failed to parse TypeScript config {}: {msg}",
                tsconfig_path.display()
            );
        };

        let default_lib_path = bundled::default_lib_path();
        let compiler_host =
            new_cached_fs_compiler_host(&current_dir, fs, &default_lib_path, None, None, None);

        let regions = Arc::new(ProgramRegions::default());
        let mut opts = ProgramOptions::new(P::new(parsed), compiler_host);
        opts.checker_regions = true;
        opts.regions = Some(Arc::clone(&regions));

        let ctx = TsrsContext::background();
        let program = new_program(&ctx, opts).map_err(|err| {
            anyhow::anyhow!(
                "Failed to initialize TypeScript program from {}: {err:?}",
                tsconfig_path.display()
            )
        })?;

        // Eagerly initialize the checker pool before sharing `TypeProject` across parallel worker
        // threads. `CheckerPoolImpl::create_checkers` initializes a `OnceLock` while dispatching
        // work to `tsrs_compiler::worker_pool()` (a separate Rayon pool). If that lazy init runs
        // inside another Rayon pool (e.g. `files.par_iter()`), Rayon's cross-pool `in_worker_cross`
        // lets the initializing thread steal a sibling file task and re-enter the same `OnceLock`,
        // causing a self-deadlock.
        drop(program.get_type_checker(&ctx));

        Ok(Self {
            program,
            _regions: regions,
            tsconfig_path: abs_tsconfig,
        })
    }

    /// Walk upward from `start_dir` looking for `tsconfig.json`.
    /// Returns `Ok(None)` if no `tsconfig.json` is found in any ancestor directory.
    pub fn discover(start_dir: &Path) -> Result<Option<Self>> {
        let Some(tsconfig) = find_nearest_tsconfig(start_dir) else {
            return Ok(None);
        };
        Ok(Some(Self::from_tsconfig(&tsconfig)?))
    }

    /// Path to the loaded `tsconfig.json`.
    pub fn tsconfig_path(&self) -> &Path {
        &self.tsconfig_path
    }

    /// Acquire a per-file type checker for `path` if it belongs to this TypeScript program
    /// and its on-disk source text matches `source` (ensuring byte spans align 1:1 with `oxc_parser`).
    pub fn for_file(&self, path: &Path, source: &str) -> Option<FileTypeContext<'_>> {
        let source_file = self.lookup_source_file(path)?;
        if source_file.text() != source {
            return None;
        }
        let ctx = TsrsContext::background();
        let checker = self.program.get_type_checker_for_file(&ctx, source_file);
        Some(FileTypeContext {
            _project: self,
            source_file,
            checker,
        })
    }

    fn lookup_source_file(&self, path: &Path) -> Option<P<SourceFile>> {
        // Try canonicalized path first (matches symlink-resolved tsconfig root).
        if let Ok(canon) = std::fs::canonicalize(path) {
            let norm = tspath::normalize_path(&canon.to_string_lossy());
            if let Some(sf) = self.program.get_source_file(&norm) {
                return Some(sf);
            }
        }
        let abs = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join(path)
        };
        let norm = tspath::normalize_path(&abs.to_string_lossy());
        self.program.get_source_file(&norm)
    }
}

/// Walk upward from `start` looking for a `tsconfig.json` file.
pub fn find_nearest_tsconfig(start: &Path) -> Option<PathBuf> {
    let mut dir = if start.is_file() {
        start.parent()?.to_path_buf()
    } else {
        start.to_path_buf()
    };
    if let Ok(canon) = std::fs::canonicalize(&dir) {
        dir = canon;
    }
    loop {
        let candidate = dir.join("tsconfig.json");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// Per-file type-checking context holding a `tsrs` `CheckerHandle` and `SourceFile`.
pub struct FileTypeContext<'a> {
    _project: &'a TypeProject,
    source_file: P<SourceFile>,
    checker: CheckerHandle,
}

impl FileTypeContext<'_> {
    /// Locate the `tsrs` AST node corresponding to an `oxc_span::Span`.
    fn find_node_at_span(&self, span: Span) -> Option<P<Node>> {
        let text_len = self.source_file.text().len() as u32;
        if span.start >= span.end || span.end > text_len {
            return None;
        }

        let mut node = get_token_at_position(self.source_file, span.start);
        let mut best: Option<P<Node>> = None;

        loop {
            let start = get_start_of_node(node, self.source_file, false);
            let Some(end) = node.end().source_offset() else {
                break;
            };
            if start == span.start && end == span.end {
                best = Some(node);
            } else if start < span.start || end > span.end {
                break;
            }
            let Some(parent) = node.parent() else {
                break;
            };
            node = parent;
        }

        best
    }

    /// Check whether the TypeScript type of the expression at `span` is compatible with
    /// `expected`.
    pub fn check_placeholder_type(
        &mut self,
        span: Span,
        expected: PlaceholderExpectedType,
        placeholder: &str,
    ) -> TypeCheckOutcome {
        if expected == PlaceholderExpectedType::Any {
            return TypeCheckOutcome::Compatible;
        }
        let Some(node) = self.find_node_at_span(span) else {
            return TypeCheckOutcome::Indeterminate;
        };
        let ty = self.checker.get_type_at_location(node);
        check_ts_type_compatibility(&mut self.checker, ty, expected, placeholder)
    }

    /// Check a previously resolved property's TypeScript type against `expected`.
    pub fn check_resolved_property_type(
        &mut self,
        prop: &ResolvedProperty,
        expected: PlaceholderExpectedType,
        placeholder: &str,
    ) -> TypeCheckOutcome {
        if expected == PlaceholderExpectedType::Any {
            return TypeCheckOutcome::Compatible;
        }
        check_ts_type_compatibility(&mut self.checker, prop.ts_type, expected, placeholder)
    }

    /// Resolve the closed set of properties of an object-typed expression at `span`
    /// (such as a `values` variable, function return value, or object literal with `{ ...spread }`).
    ///
    /// Returns `None` if the type is `any`, `unknown`, a union, non-object, or has a string index
    /// signature (e.g. `Record<string, unknown>`), so callers never produce false positives.
    pub fn resolve_object_properties(&mut self, span: Span) -> Option<Vec<ResolvedProperty>> {
        let node = self.find_node_at_span(span)?;
        let ty = self.checker.get_type_at_location(node);
        let ty = resolve_type_parameter(&mut self.checker, ty);
        let flags = ty.flags();

        if flags.intersects(TypeFlags::AnyOrUnknown | TypeFlags::Never) {
            return None;
        }
        if ty.is_union() {
            return None;
        }
        if !flags.contains(TypeFlags::Object) && !ty.is_intersection() {
            return None;
        }
        if self.checker.get_string_index_type(ty).is_some() {
            return None;
        }

        let props = self.checker.get_properties_of_type(ty);
        let mut out = Vec::with_capacity(props.len());
        for &sym in props {
            let prop_type = self.checker.get_type_of_symbol(sym);
            out.push(ResolvedProperty {
                name: sym.name().to_string(),
                optional: sym.flags().contains(SymbolFlags::Optional),
                ts_type: prop_type,
            });
        }
        Some(out)
    }

    /// If the expression at `span` has an object type whose `defaultMessage` property is a
    /// string literal type (for example from `as const`), return that string literal.
    pub fn resolve_static_default_message(&mut self, span: Span) -> Option<String> {
        let node = self.find_node_at_span(span)?;
        let ty = self.checker.get_type_at_location(node);
        let ty = resolve_type_parameter(&mut self.checker, ty);
        if ty
            .flags()
            .intersects(TypeFlags::AnyOrUnknown | TypeFlags::Never)
        {
            return None;
        }
        let sym = self.checker.get_property_of_type(ty, "defaultMessage")?;
        let prop_ty = self.checker.get_type_of_symbol(sym);
        extract_string_literal(prop_ty).map(str::to_string)
    }

    /// Resolve the TypeScript type of the expression at `span`, handling shorthand object
    /// properties (`{ label }`) via `get_shorthand_assignment_value_symbol` so they resolve to
    /// the referenced variable's literal type rather than the widened property type.
    fn get_value_type_at_span(&mut self, span: Span) -> Option<P<Type>> {
        let node = self.find_node_at_span(span)?;
        if node.kind() == Kind::ShorthandPropertyAssignment
            && let Some(sym) = self
                .checker
                .get_shorthand_assignment_value_symbol(Some(node))
        {
            return Some(self.checker.get_type_of_symbol(sym));
        }
        Some(self.checker.get_type_at_location(node))
    }

    /// Returns the resolved string value if the expression at `span` resolves to a single
    /// non-empty string literal type (e.g. `const TITLE = "Welcome"`), excluding enum literals
    /// and general `string` types.
    pub fn string_literal_type_value(&mut self, span: Span) -> Option<String> {
        let ty = self.get_value_type_at_span(span)?;
        let flags = ty.flags();
        if !flags.contains(TypeFlags::StringLiteral) || flags.contains(TypeFlags::EnumLiteral) {
            return None;
        }
        extract_string_literal(ty)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    }

    /// Returns `true` if the expression at `span` resolves to a single non-empty string literal
    /// type (e.g. `const TITLE = "Welcome"`), excluding enum literals and general `string` types.
    pub fn is_non_empty_string_literal_type(&mut self, span: Span) -> bool {
        self.string_literal_type_value(span).is_some()
    }

    /// Collect all non-empty string literal values from the TypeScript type of the expression at
    /// `span`, including string literal constants, string literal props, string enum members, and
    /// unions of string literals.
    pub fn collect_string_literal_values_at_span(&mut self, span: Span) -> Vec<String> {
        let Some(ty) = self.get_value_type_at_span(span) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        collect_string_literals_from_type(&mut self.checker, ty, &mut out);
        out
    }

    /// Collect all non-empty string literal values from the properties of an object-typed
    /// expression at `values_span` (e.g. `const vals = { x: "{{name}}" } as const`, typed
    /// variables, or spread objects).
    pub fn collect_object_property_string_literals(&mut self, values_span: Span) -> Vec<String> {
        let Some(props) = self.resolve_object_properties(values_span) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for prop in props {
            collect_string_literals_from_type(&mut self.checker, prop.ts_type, &mut out);
        }
        out
    }

    /// Classify the TypeScript type of property `prop_name` on the `values` expression at
    /// `values_span` for `no-count-without-plural`.
    pub fn classify_values_property_count_type(
        &mut self,
        values_span: Span,
        prop_name: &str,
    ) -> CountPlaceholderTypeKind {
        let Some(node) = self.find_node_at_span(values_span) else {
            return CountPlaceholderTypeKind::Indeterminate;
        };
        let ty = self.checker.get_type_at_location(node);
        let ty = resolve_type_parameter(&mut self.checker, ty);
        if ty
            .flags()
            .intersects(TypeFlags::AnyOrUnknown | TypeFlags::Never)
        {
            return CountPlaceholderTypeKind::Indeterminate;
        }
        let Some(sym) = self.checker.get_property_of_type(ty, prop_name) else {
            return CountPlaceholderTypeKind::Indeterminate;
        };
        let prop_ty = self.checker.get_type_of_symbol(sym);
        classify_count_type(&mut self.checker, prop_ty)
    }

    /// Returns `true` if `call` invokes `IntlShape.formatMessage` / `IntlFormatters.formatMessage`
    /// (or `$t` / `$formatMessage`) via its receiver type or resolved callee signature, including
    /// aliased/destructured helpers such as `const { formatMessage: t } = useIntl(); t(...)`.
    pub fn is_intl_format_message_callee(&mut self, call: &CallExpression<'_>) -> bool {
        let callee = call.callee.without_parentheses();

        // 1. Member call `receiver.prop(...)` / `receiver?.prop(...)` / `receiver["prop"](...)`:
        // check whether `receiver` has type `IntlShape` / `IntlFormatters` and `prop` is a
        // message-formatting method.
        if let Some((obj_span, prop_name)) = extract_member_call_receiver_and_prop(callee)
            && is_intl_format_message_method_name(prop_name)
            && let Some(obj_node) = self.find_node_at_span(obj_span)
        {
            let obj_ty = self.checker.get_type_at_location(obj_node);
            if is_intl_shape_type(&mut self.checker, obj_ty, 0) {
                return true;
            }
        }

        // 2. General callee resolution (aliased destructuring `const { formatMessage: t } = intl`,
        // helper variables `const fmt = intl.formatMessage`, typed params `t: IntlShape['formatMessage']`,
        // etc.): inspect the call signatures of `callee`'s resolved TypeScript type.
        let Some(callee_node) = self.find_node_at_span(callee.span()) else {
            return false;
        };
        let callee_ty = self.checker.get_type_at_location(callee_node);
        let callee_ty = resolve_type_parameter(&mut self.checker, callee_ty);
        if callee_ty
            .flags()
            .intersects(TypeFlags::AnyOrUnknown | TypeFlags::Never)
        {
            return false;
        }
        let sigs = self.checker.get_call_signatures(callee_ty);
        sigs.iter().any(|&sig| {
            sig.declaration()
                .is_some_and(is_intl_format_message_signature_decl)
        })
    }

    /// Return the contextual TypeScript type names (interface, type alias, or class names) for an
    /// object literal expression at `obj_span`. Used by `no-literal-string-in-object` for optional
    /// type scoping.
    pub fn contextual_object_type_names(&mut self, obj_span: Span) -> Vec<String> {
        let Some(node) = self.find_node_at_span(obj_span) else {
            return Vec::new();
        };
        let Some(ctx_ty) = self
            .checker
            .get_contextual_type_exported(node, ContextFlags::None)
        else {
            return Vec::new();
        };
        let mut names = Vec::new();
        collect_type_names(&mut self.checker, ctx_ty, &mut names, 0);
        names
    }

    /// Return a stable unique identifier for the TypeScript symbol referenced or declared at `span`.
    /// Used by `prefer-formatted-message` to track local variables initialized from `formatMessage`
    /// across their lexical scope without name-collision false positives.
    pub fn symbol_id_at_span(&mut self, span: Span) -> Option<usize> {
        let node = self.find_node_at_span(span)?;
        let sym = self
            .checker
            .get_symbol_at_location_exported(node)
            .or_else(|| {
                let tok = get_token_at_position(self.source_file, span.start);
                self.checker.get_symbol_at_location_exported(tok)
            })?;
        Some(symbol_identity(sym))
    }

    /// Returns `true` if the JSX element whose opening tag name is at `tag_name_span` declares its
    /// `children` prop with a string-only type (e.g. `children: string`, `children?: string`, or a
    /// string literal union), meaning `<FormattedMessage />` (a `ReactElement`) cannot replace
    /// `intl.formatMessage(...)` there.
    pub fn is_jsx_element_children_string_only(&mut self, tag_name_span: Span) -> bool {
        let Some(node) = self.find_node_at_span(tag_name_span) else {
            return false;
        };
        let comp_ty = self.checker.get_type_at_location(node);
        let comp_ty = resolve_type_parameter(&mut self.checker, comp_ty);
        if comp_ty
            .flags()
            .intersects(TypeFlags::AnyOrUnknown | TypeFlags::Never)
        {
            return false;
        }

        let sigs = self.checker.get_call_signatures(comp_ty);
        let sig = sigs.first().copied().or_else(|| {
            self.checker
                .get_signatures_of_type_exported(comp_ty, SignatureKind::Construct)
                .first()
                .copied()
        });
        let Some(sig) = sig else {
            return false;
        };
        let Some(&props_param) = sig.parameters().first() else {
            return false;
        };
        let props_ty = self.checker.get_type_of_symbol(props_param);
        let props_ty = resolve_type_parameter(&mut self.checker, props_ty);
        if props_ty
            .flags()
            .intersects(TypeFlags::AnyOrUnknown | TypeFlags::Never)
        {
            return false;
        }
        let Some(children_sym) = self.checker.get_property_of_type(props_ty, "children") else {
            return false;
        };
        let children_ty = self.checker.get_type_of_symbol(children_sym);
        is_string_only_type(&mut self.checker, children_ty)
    }

    /// Classify the receiver expression at `span` for `no-native-locale-format`.
    ///
    /// Returns `Some(NativeLocaleReceiverKind)` only when TypeScript confirms that all
    /// non-nullish members of the receiver type are `Date` and/or `number` (avoiding false
    /// positives on `any`, `unknown`, custom classes, or unrelated object types).
    pub fn classify_native_locale_receiver(
        &mut self,
        span: Span,
    ) -> Option<NativeLocaleReceiverKind> {
        let node = self.find_node_at_span(span)?;
        let ty = self.checker.get_type_at_location(node);
        classify_native_locale_type(&mut self.checker, ty)
    }

    /// Classify whether a call expression is a FormatJS `IntlShape.formatMessage` call.
    ///
    /// When `receiver_span` is `Some`, inspects the receiver's TypeScript type to distinguish
    /// `IntlShape` / `IntlFormatters` from unrelated named classes (e.g. `Logger.formatMessage`).
    /// When `receiver_span` is `None`, inspects the callee's function type (e.g. destructured or
    /// aliased `const fm = intl.formatMessage`).
    pub fn classify_format_message_call(
        &mut self,
        receiver_span: Option<Span>,
        callee_span: Span,
    ) -> FormatMessageCallResolution {
        if let Some(r_span) = receiver_span {
            let Some(node) = self.find_node_at_span(r_span) else {
                return FormatMessageCallResolution::Indeterminate;
            };
            let ty = self.checker.get_type_at_location(node);
            return classify_format_message_receiver(&mut self.checker, ty);
        }

        let Some(node) = self.find_node_at_span(callee_span) else {
            return FormatMessageCallResolution::Indeterminate;
        };
        let ty = self.checker.get_type_at_location(node);
        let ty = resolve_type_parameter(&mut self.checker, ty);
        if ty.flags().intersects(
            TypeFlags::AnyOrUnknown
                | TypeFlags::Never
                | TypeFlags::TypeParameter
                | TypeFlags::IndexedAccess
                | TypeFlags::Conditional
                | TypeFlags::Substitution,
        ) {
            return FormatMessageCallResolution::Indeterminate;
        }
        if !self.checker.get_call_signatures(ty).is_empty() {
            let type_str = self.checker.type_to_string_exported(ty);
            if type_str.contains("MessageDescriptor") {
                return FormatMessageCallResolution::Confirmed;
            }
        }
        FormatMessageCallResolution::Indeterminate
    }
}

fn symbol_identity(sym: P<Symbol>) -> usize {
    std::ptr::from_ref(&*sym) as usize
}

fn extract_member_call_receiver_and_prop<'a>(
    callee: &'a Expression<'a>,
) -> Option<(Span, &'a str)> {
    match callee {
        Expression::StaticMemberExpression(m) => Some((m.object.span(), m.property.name.as_str())),
        Expression::ComputedMemberExpression(m) => {
            if let Expression::StringLiteral(s) = &m.expression {
                Some((m.object.span(), s.value.as_str()?))
            } else {
                None
            }
        }
        Expression::ChainExpression(c) => match &c.expression {
            ChainElement::StaticMemberExpression(m) => {
                Some((m.object.span(), m.property.name.as_str()))
            }
            ChainElement::ComputedMemberExpression(m) => {
                if let Expression::StringLiteral(s) = &m.expression {
                    Some((m.object.span(), s.value.as_str()?))
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => None,
    }
}

fn is_intl_format_message_method_name(name: &str) -> bool {
    matches!(name, "formatMessage" | "$t" | "$formatMessage")
}

fn is_intl_shape_name(name: &str) -> bool {
    matches!(name, "IntlShape" | "IntlFormatters")
}

fn is_intl_shape_type(checker: &mut Checker, ty: P<Type>, depth: u8) -> bool {
    if depth > 6 {
        return false;
    }
    let ty = resolve_type_parameter(checker, ty);
    let flags = ty.flags();
    if flags.intersects(TypeFlags::AnyOrUnknown | TypeFlags::Never) {
        return false;
    }
    if ty.symbol().is_some_and(|s| is_intl_shape_name(s.name())) {
        return true;
    }
    if ty
        .alias()
        .and_then(|a| a.symbol())
        .is_some_and(|s| is_intl_shape_name(s.name()))
    {
        return true;
    }
    if ty.is_intersection() {
        return ty
            .types()
            .iter()
            .any(|&member| is_intl_shape_type(checker, member, depth + 1));
    }
    if ty.is_union() {
        let non_nullish: Vec<P<Type>> = ty
            .types()
            .iter()
            .copied()
            .filter(|m| {
                !m.flags()
                    .intersects(TypeFlags::Null | TypeFlags::Undefined | TypeFlags::Void)
            })
            .collect();
        return !non_nullish.is_empty()
            && non_nullish
                .iter()
                .all(|&member| is_intl_shape_type(checker, member, depth + 1));
    }
    if flags.contains(TypeFlags::Object) {
        let bases = checker.get_base_types(ty);
        if bases
            .iter()
            .any(|&base| is_intl_shape_type(checker, base, depth + 1))
        {
            return true;
        }
        if checker.get_property_of_type(ty, "formatMessage").is_some() {
            const INTL_SIBLING_METHODS: &[&str] = &[
                "formatDate",
                "formatNumber",
                "formatTime",
                "formatPlural",
                "formatRelativeTime",
                "formatList",
                "formatDisplayName",
            ];
            if INTL_SIBLING_METHODS
                .iter()
                .any(|name| checker.get_property_of_type(ty, name).is_some())
            {
                return true;
            }
        }
    }
    false
}

fn is_intl_format_message_signature_decl(decl: P<Node>) -> bool {
    let mut cur = Some(decl);
    for _ in 0..3 {
        let Some(node) = cur else {
            break;
        };
        if let Some(sym) = node.symbol()
            && is_intl_format_message_method_name(sym.name())
            && sym
                .parent()
                .is_some_and(|parent| is_intl_shape_name(parent.name()))
        {
            return true;
        }
        cur = node.parent();
    }
    false
}

fn collect_string_literals_from_type(checker: &mut Checker, ty: P<Type>, out: &mut Vec<String>) {
    let ty = resolve_type_parameter(checker, ty);
    let flags = ty.flags();
    if flags.intersects(TypeFlags::AnyOrUnknown | TypeFlags::Never) {
        return;
    }
    if ty.is_union() {
        for &member in ty.types() {
            collect_string_literals_from_type(checker, member, out);
        }
        return;
    }
    if flags.contains(TypeFlags::StringLiteral)
        && let Some(s) = extract_string_literal(ty)
        && !s.is_empty()
    {
        out.push(s.to_string());
    }
}

fn classify_count_type(checker: &mut Checker, ty: P<Type>) -> CountPlaceholderTypeKind {
    let ty = resolve_type_parameter(checker, ty);
    let flags = ty.flags();

    if flags.intersects(
        TypeFlags::AnyOrUnknown
            | TypeFlags::Never
            | TypeFlags::TypeParameter
            | TypeFlags::IndexedAccess
            | TypeFlags::Conditional
            | TypeFlags::Substitution,
    ) {
        return CountPlaceholderTypeKind::Indeterminate;
    }

    if ty.is_union() {
        let mut has_numeric = false;
        let mut has_non_numeric = false;
        for &member in ty.types() {
            let m = resolve_type_parameter(checker, member);
            let mf = m.flags();
            if mf.intersects(TypeFlags::Null | TypeFlags::Undefined | TypeFlags::Void) {
                continue;
            }
            match classify_count_type(checker, m) {
                CountPlaceholderTypeKind::Numeric => has_numeric = true,
                CountPlaceholderTypeKind::NonNumeric => has_non_numeric = true,
                CountPlaceholderTypeKind::Indeterminate => {
                    return CountPlaceholderTypeKind::Indeterminate;
                }
            }
        }
        return match (has_numeric, has_non_numeric) {
            (true, false) => CountPlaceholderTypeKind::Numeric,
            (false, true) => CountPlaceholderTypeKind::NonNumeric,
            _ => CountPlaceholderTypeKind::Indeterminate,
        };
    }

    if flags.intersects(
        TypeFlags::Number | TypeFlags::NumberLiteral | TypeFlags::BigInt | TypeFlags::BigIntLiteral,
    ) || (flags.contains(TypeFlags::Enum) && !flags.contains(TypeFlags::StringLiteral))
    {
        return CountPlaceholderTypeKind::Numeric;
    }

    CountPlaceholderTypeKind::NonNumeric
}

fn collect_type_names(checker: &mut Checker, ty: P<Type>, out: &mut Vec<String>, depth: u8) {
    if depth > 4 {
        return;
    }
    let ty = resolve_type_parameter(checker, ty);
    if ty
        .flags()
        .intersects(TypeFlags::AnyOrUnknown | TypeFlags::Never)
    {
        return;
    }
    if let Some(alias) = ty.alias()
        && let Some(sym) = alias.symbol()
    {
        let name = sym.name();
        if !name.is_empty() && !name.starts_with("__") && !out.iter().any(|n| n == name) {
            out.push(name.to_string());
        }
    }
    if let Some(sym) = ty.symbol() {
        let name = sym.name();
        if !name.is_empty() && !name.starts_with("__") && !out.iter().any(|n| n == name) {
            out.push(name.to_string());
        }
    }
    if ty.is_union() || ty.is_intersection() {
        for &member in ty.types() {
            collect_type_names(checker, member, out, depth + 1);
        }
    }
}

fn is_string_only_type(checker: &mut Checker, ty: P<Type>) -> bool {
    let ty = resolve_type_parameter(checker, ty);
    let flags = ty.flags();
    if flags.intersects(
        TypeFlags::AnyOrUnknown
            | TypeFlags::Never
            | TypeFlags::TypeParameter
            | TypeFlags::IndexedAccess
            | TypeFlags::Conditional
            | TypeFlags::Substitution,
    ) {
        return false;
    }
    if ty.is_union() {
        let mut has_string = false;
        for &member in ty.types() {
            let m = resolve_type_parameter(checker, member);
            let mf = m.flags();
            if mf.intersects(TypeFlags::Null | TypeFlags::Undefined | TypeFlags::Void) {
                continue;
            }
            if is_string_only_type(checker, m) {
                has_string = true;
            } else {
                return false;
            }
        }
        return has_string;
    }
    flags.intersects(TypeFlags::StringLike)
}

fn resolve_type_parameter(checker: &mut Checker, ty: P<Type>) -> P<Type> {
    if ty.flags().contains(TypeFlags::TypeParameter)
        && let Some(constraint) = checker.get_base_constraint_of_type(ty)
    {
        return constraint;
    }
    ty
}

fn extract_string_literal(ty: P<Type>) -> Option<&'static str> {
    if !ty.flags().contains(TypeFlags::StringLiteral) {
        return None;
    }
    match ty.as_literal_type().value()? {
        LiteralValue::String(s) => Some(s),
        _ => None,
    }
}

fn check_ts_type_compatibility(
    checker: &mut Checker,
    ty: P<Type>,
    expected: PlaceholderExpectedType,
    placeholder: &str,
) -> TypeCheckOutcome {
    let ty = resolve_type_parameter(checker, ty);
    let flags = ty.flags();

    if flags.intersects(
        TypeFlags::AnyOrUnknown
            | TypeFlags::Never
            | TypeFlags::TypeParameter
            | TypeFlags::IndexedAccess
            | TypeFlags::Conditional
            | TypeFlags::Substitution,
    ) {
        return TypeCheckOutcome::Indeterminate;
    }

    if ty.is_union() {
        let members = ty.types();
        let all_compatible = members
            .iter()
            .all(|&member| is_single_type_compatible(checker, member, expected));
        if all_compatible {
            return TypeCheckOutcome::Compatible;
        }
        let type_str = checker.type_to_string_exported(ty);
        return TypeCheckOutcome::Incompatible(format_mismatch_message(
            expected,
            placeholder,
            &type_str,
        ));
    }

    if is_single_type_compatible(checker, ty, expected) {
        return TypeCheckOutcome::Compatible;
    }

    let type_str = canonical_type_display(checker, ty);
    TypeCheckOutcome::Incompatible(format_mismatch_message(expected, placeholder, &type_str))
}

fn is_single_type_compatible(
    checker: &mut Checker,
    ty: P<Type>,
    expected: PlaceholderExpectedType,
) -> bool {
    let ty = resolve_type_parameter(checker, ty);
    let flags = ty.flags();

    // Never false-positive on `any`, `unknown`, `never`, or unresolved conditional/indexed types.
    if flags.intersects(
        TypeFlags::AnyOrUnknown
            | TypeFlags::Never
            | TypeFlags::TypeParameter
            | TypeFlags::IndexedAccess
            | TypeFlags::Conditional
            | TypeFlags::Substitution,
    ) {
        return true;
    }

    if ty.is_union() {
        return ty
            .types()
            .iter()
            .all(|&member| is_single_type_compatible(checker, member, expected));
    }

    match expected {
        PlaceholderExpectedType::Any => true,
        PlaceholderExpectedType::NumberOrBigInt => flags.intersects(
            TypeFlags::Number
                | TypeFlags::NumberLiteral
                | TypeFlags::Enum
                | TypeFlags::BigInt
                | TypeFlags::BigIntLiteral,
        ),
        PlaceholderExpectedType::NumberOnly => {
            flags.intersects(TypeFlags::Number | TypeFlags::NumberLiteral | TypeFlags::Enum)
        }
        PlaceholderExpectedType::DateOrNumber => {
            flags.intersects(TypeFlags::Number | TypeFlags::NumberLiteral | TypeFlags::Enum)
                || is_date_type(ty)
        }
        PlaceholderExpectedType::String => flags.intersects(TypeFlags::StringLike),
        PlaceholderExpectedType::TagFunction => !checker.get_call_signatures(ty).is_empty(),
    }
}

fn is_date_type(ty: P<Type>) -> bool {
    if !ty.flags().contains(TypeFlags::Object) {
        return false;
    }
    ty.symbol().is_some_and(|sym| sym.name() == "Date")
}

fn is_boxed_number_type(ty: P<Type>) -> bool {
    if !ty.flags().contains(TypeFlags::Object) {
        return false;
    }
    ty.symbol().is_some_and(|sym| sym.name() == "Number")
}

fn classify_single_native_locale_type(ty: P<Type>) -> Option<NativeLocaleReceiverKind> {
    let flags = ty.flags();
    if flags.intersects(TypeFlags::Number | TypeFlags::NumberLiteral) {
        return Some(NativeLocaleReceiverKind::Number);
    }
    if is_date_type(ty) {
        return Some(NativeLocaleReceiverKind::Date);
    }
    if is_boxed_number_type(ty) {
        return Some(NativeLocaleReceiverKind::Number);
    }
    None
}

fn classify_native_locale_type(
    checker: &mut Checker,
    ty: P<Type>,
) -> Option<NativeLocaleReceiverKind> {
    let ty = resolve_type_parameter(checker, ty);
    let flags = ty.flags();
    if flags.intersects(
        TypeFlags::AnyOrUnknown
            | TypeFlags::Never
            | TypeFlags::TypeParameter
            | TypeFlags::IndexedAccess
            | TypeFlags::Conditional
            | TypeFlags::Substitution,
    ) {
        return None;
    }

    if ty.is_union() {
        let mut has_date = false;
        let mut has_number = false;
        for &member in ty.types() {
            let member = resolve_type_parameter(checker, member);
            if member
                .flags()
                .intersects(TypeFlags::Null | TypeFlags::Undefined | TypeFlags::Void)
            {
                continue;
            }
            match classify_single_native_locale_type(member) {
                Some(NativeLocaleReceiverKind::Date) => has_date = true,
                Some(NativeLocaleReceiverKind::Number) => has_number = true,
                Some(NativeLocaleReceiverKind::DateOrNumber) => {
                    has_date = true;
                    has_number = true;
                }
                None => return None,
            }
        }
        return match (has_date, has_number) {
            (true, false) => Some(NativeLocaleReceiverKind::Date),
            (false, true) => Some(NativeLocaleReceiverKind::Number),
            (true, true) => Some(NativeLocaleReceiverKind::DateOrNumber),
            (false, false) => None,
        };
    }

    classify_single_native_locale_type(ty)
}

fn is_named_object_type(ty: P<Type>) -> bool {
    if !ty.flags().contains(TypeFlags::Object) {
        return false;
    }
    let Some(sym) = ty.symbol() else {
        return false;
    };
    let name = sym.name();
    !name.is_empty() && name != "__type" && name != "__object"
}

fn classify_format_message_receiver(
    checker: &mut Checker,
    ty: P<Type>,
) -> FormatMessageCallResolution {
    let ty = resolve_type_parameter(checker, ty);
    let flags = ty.flags();
    if flags.intersects(
        TypeFlags::AnyOrUnknown
            | TypeFlags::Never
            | TypeFlags::TypeParameter
            | TypeFlags::IndexedAccess
            | TypeFlags::Conditional
            | TypeFlags::Substitution,
    ) {
        return FormatMessageCallResolution::Indeterminate;
    }

    if ty.is_union() {
        let mut saw_concrete = false;
        let mut all_named_non_intl = true;
        for &member in ty.types() {
            let member = resolve_type_parameter(checker, member);
            if member
                .flags()
                .intersects(TypeFlags::Null | TypeFlags::Undefined | TypeFlags::Void)
            {
                continue;
            }
            saw_concrete = true;
            if is_intl_shape_type(checker, member, 0) {
                return FormatMessageCallResolution::Confirmed;
            }
            if !is_named_object_type(member) {
                all_named_non_intl = false;
            }
        }
        return if saw_concrete && all_named_non_intl {
            FormatMessageCallResolution::NotFormatMessage
        } else {
            FormatMessageCallResolution::Indeterminate
        };
    }

    if is_intl_shape_type(checker, ty, 0) {
        return FormatMessageCallResolution::Confirmed;
    }
    if is_named_object_type(ty) {
        return FormatMessageCallResolution::NotFormatMessage;
    }
    FormatMessageCallResolution::Indeterminate
}

fn canonical_type_display(checker: &mut Checker, ty: P<Type>) -> String {
    let flags = ty.flags();
    if flags.intersects(TypeFlags::Number | TypeFlags::NumberLiteral) {
        return "number".to_string();
    }
    if flags.intersects(TypeFlags::BigInt | TypeFlags::BigIntLiteral) {
        return "bigint".to_string();
    }
    if flags.intersects(TypeFlags::StringLike) {
        return "string".to_string();
    }
    if flags.intersects(TypeFlags::Boolean | TypeFlags::BooleanLiteral) {
        return "boolean".to_string();
    }
    if flags.contains(TypeFlags::Null) {
        return "null".to_string();
    }
    if flags.intersects(TypeFlags::Undefined | TypeFlags::Void) {
        return "undefined".to_string();
    }
    if is_date_type(ty) {
        return "Date".to_string();
    }
    if !checker.get_call_signatures(ty).is_empty() {
        return "function".to_string();
    }
    checker.type_to_string_exported(ty)
}

fn format_mismatch_message(
    expected: PlaceholderExpectedType,
    placeholder: &str,
    actual: &str,
) -> String {
    match expected {
        PlaceholderExpectedType::Any => unreachable!(),
        PlaceholderExpectedType::NumberOrBigInt => {
            format!(
                "Value for placeholder \"{placeholder}\" must be a number or bigint, got {actual}."
            )
        }
        PlaceholderExpectedType::NumberOnly => {
            format!("Value for placeholder \"{placeholder}\" must be a number, got {actual}.")
        }
        PlaceholderExpectedType::DateOrNumber => {
            format!(
                "Value for placeholder \"{placeholder}\" must be a Date or number, got {actual}."
            )
        }
        PlaceholderExpectedType::String => {
            format!("Value for placeholder \"{placeholder}\" must be a string, got {actual}.")
        }
        PlaceholderExpectedType::TagFunction => {
            format!("Value for tag placeholder \"{placeholder}\" must be a function, got {actual}.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{LintConfig, RuleEntry};
    use crate::diagnostic::LintDiagnostic;
    use crate::visitor::lint_source_with_types;
    use oxc_span::SourceType;
    use std::fs;
    use tempfile::TempDir;

    fn create_ts_project(files: &[(&str, &str)]) -> (TempDir, TypeProject) {
        let dir = TempDir::new().expect("create temp dir");
        let tsconfig = dir.path().join("tsconfig.json");
        fs::write(
            &tsconfig,
            r#"{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ESNext",
    "moduleResolution": "bundler",
    "jsx": "react-jsx",
    "strict": true,
    "noEmit": true
  },
  "include": ["**/*.ts", "**/*.tsx"]
}"#,
        )
        .expect("write tsconfig");

        for (rel, content) in files {
            let full = dir.path().join(rel);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("create parent dir");
            }
            fs::write(&full, content).expect("write source file");
        }

        let project = TypeProject::from_tsconfig(&tsconfig).expect("load TypeProject");
        (dir, project)
    }

    fn lint_project_file(
        dir: &TempDir,
        project: &TypeProject,
        rel_path: &str,
        config: &LintConfig,
    ) -> Vec<LintDiagnostic> {
        let full = dir.path().join(rel_path);
        let source = fs::read_to_string(&full).expect("read file");
        let source_type = SourceType::from_path(&full).expect("source type");
        let type_ctx = project.for_file(&full, &source);
        assert!(
            type_ctx.is_some(),
            "expected FileTypeContext for {rel_path}"
        );
        lint_source_with_types(&source, source_type, config, type_ctx)
    }

    fn message_types_config() -> LintConfig {
        let mut cfg = LintConfig::default();
        cfg.rules.enforce_message_types = RuleEntry::error();
        cfg
    }

    #[test]
    fn message_types_catches_cross_file_typed_variable_and_allows_valid() {
        let (dir, project) = create_ts_project(&[
            (
                "types.ts",
                r#"
export const badCount: string = "42";
export const goodCount: number = 42;
export const goodBigInt: bigint = 42n;
export const goodDate: Date = new Date();
export const goodTag: (chunks: unknown) => unknown = (c) => c;
export const badTag: { label: string } = { label: "not a fn" };
export const anyVal: any = "anything";
export const unknownVal: unknown = "anything";
"#,
            ),
            (
                "app.ts",
                r#"
import { badCount, goodCount, goodBigInt, goodDate, goodTag, badTag, anyVal, unknownVal } from "./types";
declare const intl: { formatMessage: (d: any, v?: any) => string };

intl.formatMessage({ defaultMessage: "{count, number}" }, { count: badCount });
intl.formatMessage({ defaultMessage: "{count, number}" }, { count: goodCount });
intl.formatMessage({ defaultMessage: "{count, number}" }, { count: goodBigInt });
intl.formatMessage({ defaultMessage: "{when, date}" }, { when: goodDate });
intl.formatMessage({ defaultMessage: "<b>hello</b>" }, { b: goodTag });
intl.formatMessage({ defaultMessage: "<b>hello</b>" }, { b: badTag });
intl.formatMessage({ defaultMessage: "{count, number}" }, { count: anyVal });
intl.formatMessage({ defaultMessage: "{count, number}" }, { count: unknownVal });
"#,
            ),
        ]);

        let diags = lint_project_file(&dir, &project, "app.ts", &message_types_config());
        assert_eq!(diags.len(), 2, "diagnostics: {diags:#?}");
        assert!(diags[0].message.contains("count") && diags[0].message.contains("got string"));
        assert!(diags[1].message.contains("b") && diags[1].message.contains("must be a function"));
    }

    #[test]
    fn message_types_checks_unions() {
        let (dir, project) = create_ts_project(&[(
            "app.ts",
            r#"
declare const intl: { formatMessage: (d: any, v?: any) => string };
declare const numOrStr: number | string;
declare const numOrBig: number | bigint;
declare const dateOrNum: Date | number;
declare const dateOrStr: Date | string;

intl.formatMessage({ defaultMessage: "{a, number}" }, { a: numOrStr });
intl.formatMessage({ defaultMessage: "{b, number}" }, { b: numOrBig });
intl.formatMessage({ defaultMessage: "{c, date}" }, { c: dateOrNum });
intl.formatMessage({ defaultMessage: "{d, date}" }, { d: dateOrStr });
"#,
        )]);

        let diags = lint_project_file(&dir, &project, "app.ts", &message_types_config());
        assert_eq!(diags.len(), 2, "diagnostics: {diags:#?}");
        assert!(diags[0].message.contains("\"a\""));
        assert!(diags[1].message.contains("\"d\""));
    }

    #[test]
    fn message_types_resolves_typed_values_variable_spread_and_as_const_descriptor() {
        let (dir, project) = create_ts_project(&[
            (
                "messages.ts",
                r#"
export const ITEM_COUNT = {
  id: "item.count",
  defaultMessage: "You have {count, number} items for {user}",
} as const;
"#,
            ),
            (
                "app.tsx",
                r#"
import { ITEM_COUNT } from "./messages";
declare const intl: { formatMessage: (d: any, v?: any) => string };
declare function FormattedMessage(props: any): any;

interface BadValues {
  count: string;
}
declare const badVals: BadValues;
declare const spreadBase: { count: string; user: string };

intl.formatMessage(ITEM_COUNT, badVals);
intl.formatMessage({ defaultMessage: "{count, number} {user}" }, { ...spreadBase });
<FormattedMessage defaultMessage="{count, number} {user}" values={badVals} />;
"#,
            ),
        ]);

        let diags = lint_project_file(&dir, &project, "app.tsx", &message_types_config());
        // 1. ITEM_COUNT with badVals: missing `user` + wrong type for `count`
        // 2. spreadBase: wrong type for `count`
        // 3. FormattedMessage with badVals: missing `user` + wrong type for `count`
        assert_eq!(diags.len(), 5, "diagnostics: {diags:#?}");
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.message.contains("Missing value(s)") && d.message.contains("user"))
                .count(),
            2
        );
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.message.contains("\"count\"") && d.message.contains("got string"))
                .count(),
            3
        );
    }

    #[test]
    fn enforce_placeholders_resolves_typed_values_and_skips_index_signatures() {
        let (dir, project) = create_ts_project(&[
            (
                "messages.ts",
                r#"
export const GREETING = {
  id: "greeting",
  defaultMessage: "Hello {name}",
} as const;
"#,
            ),
            (
                "app.ts",
                r#"
import { GREETING } from "./messages";
declare const intl: { formatMessage: (d: any, v?: any) => string };

declare const wrongVals: { extra: string };
declare const spreadVals: { name: string; unused: number };
declare const recordVals: Record<string, unknown>;

intl.formatMessage({ defaultMessage: "Hi {name}" }, wrongVals);
intl.formatMessage({ defaultMessage: "Hi {name}" }, { ...spreadVals });
intl.formatMessage({ defaultMessage: "Hi {name}" }, recordVals);
intl.formatMessage(GREETING, wrongVals);
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.enforce_placeholders = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.ts", &cfg);
        // Call 1: missing `name` + unused `extra`
        // Call 2: unused `unused`
        // Call 3: Record<string, unknown> skipped (0 diagnostics)
        // Call 4: GREETING missing `name` + unused `extra`
        assert_eq!(diags.len(), 5, "diagnostics: {diags:#?}");
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.message.contains("Missing value(s)") && d.message.contains("name"))
                .count(),
            2
        );
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.message == "Value not used by the message.")
                .count(),
            3
        );
    }

    #[test]
    fn no_literal_string_flags_string_literal_constants_but_not_string_or_enum() {
        let (dir, project) = create_ts_project(&[
            (
                "constants.ts",
                r#"
export const IMPORTED_TITLE = "Welcome";
export const EMPTY_CONST = "";
export enum Status {
  Ok = "ok",
}
export function getTranslated(): string {
  return "translated";
}
"#,
            ),
            (
                "app.tsx",
                r#"
import { IMPORTED_TITLE, EMPTY_CONST, Status, getTranslated } from "./constants";

const LOCAL_LABEL = "Submit";

export function View() {
  const obj = {
    label: IMPORTED_TITLE,
  };
  const translatedObj = {
    label: getTranslated(),
  };
  return (
    <div>
      <h1>{IMPORTED_TITLE}</h1>
      <button aria-label={LOCAL_LABEL}>{getTranslated()}</button>
      <span>{Status.Ok}</span>
      <span>{EMPTY_CONST}</span>
      <span>{obj.label}</span>
      <span>{translatedObj.label}</span>
    </div>
  );
}
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.no_literal_string_in_jsx = RuleEntry::error();
        cfg.rules.no_literal_string_in_object = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert_eq!(diags.len(), 3, "diagnostics: {diags:#?}");
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.rule == "no-literal-string-in-object")
                .count(),
            1
        );
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.rule == "no-literal-string-in-jsx")
                .count(),
            2
        );
    }

    #[test]
    fn no_literal_string_in_jsx_values_exclude_applies_to_ts_literal_types() {
        let (dir, project) = create_ts_project(&[(
            "app.tsx",
            r#"
const DASH = "—";
const NBSP = "\u00a0";
const LABEL = "Hello";

export function View() {
  const obj = {
    label: DASH,
  };
  return (
    <div>
      <span>{DASH}</span>
      <span>{NBSP}</span>
      <span>{LABEL}</span>
      <input placeholder={DASH} aria-label={LABEL} />
      <span>{obj.label}</span>
    </div>
  );
}
"#,
        )]);

        let mut default_cfg = LintConfig::default();
        default_cfg.rules.no_literal_string_in_jsx = RuleEntry::error();
        let default_diags = lint_project_file(&dir, &project, "app.tsx", &default_cfg);
        assert_eq!(default_diags.len(), 5, "diagnostics: {default_diags:#?}");

        let mut cfg = LintConfig::from_oxlintrc_json(
            r#"{
                "rules": {
                    "formatjs/no-literal-string-in-jsx": [
                        "error",
                        {
                            "values": {
                                "exclude": ["^[^\\p{L}]+$"]
                            }
                        }
                    ],
                    "formatjs/no-literal-string-in-object": "error"
                }
            }"#,
        )
        .expect("parse config");
        // Verify `values.exclude` filters DASH and NBSP in JSX while still flagging LABEL
        // and leaving `no-literal-string-in-object` unaffected.
        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert_eq!(diags.len(), 3, "diagnostics: {diags:#?}");
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.rule == "no-literal-string-in-jsx")
                .count(),
            2
        );
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.rule == "no-literal-string-in-object")
                .count(),
            1
        );
        // Ensure default_cfg remains unaffected.
        cfg.rules.no_literal_string_in_object = RuleEntry::off();
        let jsx_only = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert_eq!(jsx_only.len(), 2, "diagnostics: {jsx_only:#?}");
    }

    #[test]
    fn intl_shape_receiver_and_aliased_format_message_resolution() {
        let (dir, project) = create_ts_project(&[
            (
                "intl.ts",
                r#"
export interface MessageDescriptor {
  id?: string;
  defaultMessage?: string;
  description?: string;
}
export interface IntlFormatters {
  formatMessage(descriptor: MessageDescriptor, values?: Record<string, any>): string;
  $t(descriptor: MessageDescriptor, values?: Record<string, any>): string;
}
export interface IntlShape extends IntlFormatters {
  locale: string;
}
export declare function useIntl(): IntlShape;
"#,
            ),
            (
                "app.ts",
                r#"
import { useIntl, IntlShape } from "./intl";

declare function unrelated(d: { defaultMessage: string }): string;

export function demo(translate: IntlShape["formatMessage"]) {
  const intl = useIntl();
  const { formatMessage: t, $t: tr } = intl;
  const fmt = intl.formatMessage;

  // Aliased destructured formatMessage
  t({ defaultMessage: "Hello  world" });
  // Aliased destructured $t
  tr({ defaultMessage: "Foo  bar" });
  // Assigned method reference
  fmt({ defaultMessage: "Baz  qux" });
  // Direct IntlShape.$t call
  intl.$t({ defaultMessage: "One  two" });
  // Typed parameter
  translate({ defaultMessage: "Three  four" });
  // Also flows through enforce-placeholders and enforce-message-types
  t({ defaultMessage: "Hi {name}" });
  t({ defaultMessage: "{n, number}" }, { n: "wrong" });

  // Unrelated function with similar signature must NOT be flagged
  unrelated({ defaultMessage: "Ignored  spaces" });
}
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.no_multiple_whitespaces = RuleEntry::error();
        cfg.rules.enforce_placeholders = RuleEntry::error();
        cfg.rules.enforce_message_types = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.ts", &cfg);
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.rule == "no-multiple-whitespaces")
                .count(),
            5,
            "diagnostics: {diags:#?}"
        );
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.rule == "enforce-placeholders")
                .count(),
            1,
            "diagnostics: {diags:#?}"
        );
        assert_eq!(
            diags
                .iter()
                .filter(|d| d.rule == "enforce-message-types")
                .count(),
            2,
            "diagnostics: {diags:#?}"
        );

        // Fallback without type_ctx: aliased `t(...)` is not flagged, no crash.
        let source = fs::read_to_string(dir.path().join("app.ts")).unwrap();
        let fallback_diags = lint_source_with_types(&source, SourceType::ts(), &cfg, None);
        assert_eq!(
            fallback_diags.len(),
            0,
            "without types none of the aliased helpers match syntactically: {fallback_diags:#?}"
        );
    }

    #[test]
    fn no_count_without_plural_uses_resolved_value_types_with_fallback() {
        let (dir, project) = create_ts_project(&[(
            "app.tsx",
            r#"
declare const intl: { formatMessage: (d: any, v?: any) => string };
declare function defineMessage<T>(d: T): T;
declare function FormattedMessage(props: any): any;

const items: number = 3;
const score: 1 | 2 | 3 = 2;
const big: bigint = 5n;
const countStr: string = "several";
declare const anyCount: any;
declare const anyOther: any;
declare const numVals: { widgets: number };
declare const strVals: { num: string };

// Should flag: numeric types even when not named `count`/`num`
intl.formatMessage({ defaultMessage: "{items} files" }, { items });
intl.formatMessage({ defaultMessage: "{score} points" }, { score });
intl.formatMessage({ defaultMessage: "{big} bytes" }, { big });
intl.formatMessage({ defaultMessage: "{widgets} widgets" }, numVals);
<FormattedMessage defaultMessage="{apples} apples" values={{ apples: items }} />;

// Should NOT flag: `count`-named placeholders typed as `string`
intl.formatMessage({ defaultMessage: "{count} files" }, { count: countStr });
intl.formatMessage({ defaultMessage: "{num} items" }, strVals);
<FormattedMessage defaultMessage="{total} items" values={{ total: "many" }} />;

// Indeterminate (`any` / no values): falls back to name heuristic
intl.formatMessage({ defaultMessage: "{count} files" }, { count: anyCount });
intl.formatMessage({ defaultMessage: "{items} files" }, { items: anyOther });
defineMessage({ defaultMessage: "{count} files" });
"#,
        )]);

        let mut cfg = LintConfig::default();
        cfg.rules.no_count_without_plural = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        // 5 numeric non-count-named + 2 indeterminate count-named (`anyCount` and `defineMessage`)
        assert_eq!(diags.len(), 7, "diagnostics: {diags:#?}");
        assert!(diags.iter().all(|d| d.rule == "no-count-without-plural"));

        // Fallback without `type_ctx`: pure name heuristic applies (flags only `count`/`num`/`total`)
        let source = fs::read_to_string(dir.path().join("app.tsx")).unwrap();
        let fallback_diags = lint_source_with_types(&source, SourceType::tsx(), &cfg, None);
        // `count` (string), `num` (strVals), `total` ("many"), `count` (anyCount), `count` (defineMessage)
        assert_eq!(fallback_diags.len(), 5, "fallback: {fallback_diags:#?}");
    }

    #[test]
    fn no_literal_template_placeholder_checks_typed_values() {
        let (dir, project) = create_ts_project(&[
            (
                "tokens.ts",
                r#"
export const MUSTACHE_TOKEN = "{{name}}";
export const SAFE_BRAND = "FormatJS";
export const ESCAPED_PCT = "100%%";
export enum PrintfTokens {
  Str = "%s",
  Safe = "ok",
}
"#,
            ),
            (
                "app.tsx",
                r#"
import { MUSTACHE_TOKEN, SAFE_BRAND, ESCAPED_PCT, PrintfTokens } from "./tokens";
declare const intl: { formatMessage: (d: any, v?: any) => string };
declare function FormattedMessage(props: any): any;

declare const dynamicStr: string;
declare const maybeToken: "ok" | "{{bad}}";
const typedVals = { x: "%(user)s" } as const;

export function View(props: { token: "%1$s"; normal: "hello" }) {
  // Should flag (5): constant, enum, prop, as-const values var, string-literal union
  intl.formatMessage({ defaultMessage: "Hello {x}" }, { x: MUSTACHE_TOKEN });
  intl.formatMessage({ defaultMessage: "Uploaded {x}" }, { x: PrintfTokens.Str });
  intl.formatMessage({ defaultMessage: "Hi {x}" }, typedVals);
  intl.formatMessage({ defaultMessage: "Hi {x}" }, { x: maybeToken });
  const el = <FormattedMessage defaultMessage="Hi {x}" values={{ x: props.token }} />;

  // Should NOT flag: safe constants, safe enum, escaped %%, general string
  intl.formatMessage({ defaultMessage: "Hello {x}" }, { x: SAFE_BRAND });
  intl.formatMessage({ defaultMessage: "Done {x}" }, { x: ESCAPED_PCT });
  intl.formatMessage({ defaultMessage: "Ok {x}" }, { x: PrintfTokens.Safe });
  intl.formatMessage({ defaultMessage: "Hi {x}" }, { x: props.normal });
  intl.formatMessage({ defaultMessage: "Hi {x}" }, { x: dynamicStr });
  return el;
}
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.no_literal_template_placeholder = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert_eq!(diags.len(), 5, "diagnostics: {diags:#?}");
        assert!(
            diags
                .iter()
                .all(|d| d.rule == "no-literal-template-placeholder")
        );

        // Fallback without `type_ctx`: no diagnostics for values (none in defaultMessage)
        let source = fs::read_to_string(dir.path().join("app.tsx")).unwrap();
        let fallback_diags = lint_source_with_types(&source, SourceType::tsx(), &cfg, None);
        assert_eq!(fallback_diags.len(), 0, "fallback: {fallback_diags:#?}");
    }

    #[test]
    fn no_literal_string_in_object_shorthand_constants_and_type_scoping() {
        let (dir, project) = create_ts_project(&[(
            "app.ts",
            r#"
interface MenuItem {
  label: string;
}
interface ApiPayload {
  label: string;
}
enum Status {
  Ok = "ok",
}
declare function getTranslated(): string;

const label = "Submit";
const CONFIG = { title: "Save" } as const;
const dynamicLabel: string = getTranslated();

// Shorthand property + const-asserted property + contextual types
export const menu1: MenuItem = { label };
export const menu2: MenuItem = { label: CONFIG.title };
export const menu3: MenuItem = { label: dynamicLabel };
export const menu4: MenuItem = { label: Status.Ok };
export const payload: ApiPayload = { label: "internal_key" };
export const untyped = { label };
"#,
        )]);

        // 1. Default options (no type scoping): flags menu1, menu2, payload, untyped (4)
        let mut default_cfg = LintConfig::default();
        default_cfg.rules.no_literal_string_in_object = RuleEntry::error();
        let default_diags = lint_project_file(&dir, &project, "app.ts", &default_cfg);
        assert_eq!(default_diags.len(), 4, "default diags: {default_diags:#?}");

        // 2. With optional `types` scoping: only `MenuItem` is checked (menu1, menu2 => 2)
        let scoped_cfg = LintConfig::from_oxlintrc_json(
            r#"{
                "rules": {
                    "formatjs/no-literal-string-in-object": [
                        "error",
                        {
                            "include": ["label"],
                            "types": {
                                "include": ["MenuItem"],
                                "exclude": ["ApiPayload"]
                            }
                        }
                    ]
                }
            }"#,
        )
        .expect("parse config");
        let scoped_diags = lint_project_file(&dir, &project, "app.ts", &scoped_cfg);
        assert_eq!(scoped_diags.len(), 2, "scoped diags: {scoped_diags:#?}");

        // 3. With only `types.exclude: ["ApiPayload"]`: flags menu1, menu2, untyped (3)
        let exclude_cfg = LintConfig::from_oxlintrc_json(
            r#"{
                "rules": {
                    "formatjs/no-literal-string-in-object": [
                        "error",
                        {
                            "types": {
                                "exclude": ["ApiPayload"]
                            }
                        }
                    ]
                }
            }"#,
        )
        .expect("parse config");
        let exclude_diags = lint_project_file(&dir, &project, "app.ts", &exclude_cfg);
        assert_eq!(exclude_diags.len(), 3, "exclude diags: {exclude_diags:#?}");
    }

    #[test]
    fn prefer_formatted_message_tracks_vars_and_skips_string_props() {
        let (dir, project) = create_ts_project(&[
            (
                "intl.ts",
                r#"
export interface IntlFormatters {
  formatMessage(d: { id?: string; defaultMessage?: string }, v?: Record<string, any>): string;
}
export interface IntlShape extends IntlFormatters {
  locale: string;
}
export declare function useIntl(): IntlShape;
"#,
            ),
            (
                "app.tsx",
                r#"
import { useIntl } from "./intl";

type ReactNode = string | number | boolean | null | undefined | { type: any };
function TextOnly(_props: { children: string }) {
  return null;
}
function Card(_props: { children: ReactNode }) {
  return null;
}
function Button(_props: { label: string }) {
  return null;
}

export function GoodAndBad() {
  const intl = useIntl();
  const { formatMessage: t } = intl;

  // Should flag (4):
  // 1. `msg` flowing into `<div>{msg}</div>`
  const msg = intl.formatMessage({ defaultMessage: "Hello" });
  // 2. Aliased `t(...)` variable flowing into `<Card>{aliased}</Card>` (children: ReactNode)
  const aliased = t({ defaultMessage: "World" });
  // 3. Inline `t(...)` inside `<Card>` (children: ReactNode)
  // 4. Inline `intl.formatMessage(...)` inside `<div>`

  // Should NOT flag:
  // - `stringOnlyMsg` flowing into `<TextOnly>` (children: string)
  // - Inline `intl.formatMessage(...)` inside `<TextOnly>` (children: string)
  // - `btnLabel` flowing into `<Button label={btnLabel} />` (string prop)
  // - Inline `intl.formatMessage(...)` in `<Button label={...} />` (string prop)
  const stringOnlyMsg = intl.formatMessage({ defaultMessage: "Plain" });
  const btnLabel = intl.formatMessage({ defaultMessage: "Click" });
  const unrelated = "hi";

  return (
    <div>
      <div>{msg}</div>
      <Card>{aliased}</Card>
      <Card>{t({ defaultMessage: "Inline card" })}</Card>
      <div>{intl.formatMessage({ defaultMessage: "Inline div" })}</div>
      <TextOnly>{stringOnlyMsg}</TextOnly>
      <TextOnly>{intl.formatMessage({ defaultMessage: "Inline text only" })}</TextOnly>
      <Button label={btnLabel} />
      <Button label={intl.formatMessage({ defaultMessage: "Inline prop" })} />
      <div>{unrelated}</div>
    </div>
  );
}

// Shadowed `msg` in another scope must NOT be flagged
export function OtherScope(msg: string) {
  return <div>{msg}</div>;
}
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.prefer_formatted_message = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert_eq!(diags.len(), 4, "diagnostics: {diags:#?}");
        assert!(diags.iter().all(|d| d.rule == "prefer-formatted-message"));

        // Fallback without `type_ctx`: flags inline `intl.formatMessage` in JSX children
        // (both `<div>` and `<TextOnly>`, since `TextOnly`'s `children: string` isn't known without types)
        let source = fs::read_to_string(dir.path().join("app.tsx")).unwrap();
        let fallback_diags = lint_source_with_types(&source, SourceType::tsx(), &cfg, None);
        assert_eq!(fallback_diags.len(), 2, "fallback: {fallback_diags:#?}");
    }

    #[test]
    fn no_native_locale_format_flags_date_and_number_and_ignores_custom_types() {
        let (dir, project) = create_ts_project(&[
            (
                "types.ts",
                r#"
export class CustomFormatter {
  toLocaleString(): string { return "custom"; }
  toLocaleDateString(): string { return "custom-date"; }
  toLocaleTimeString(): string { return "custom-time"; }
  toFixed(_digits?: number): string { return "0.00"; }
}
export const importedDate: Date = new Date();
export const importedPrice: number = 19.99;
"#,
            ),
            (
                "app.ts",
                r#"
import { CustomFormatter, importedDate, importedPrice } from "./types";

declare const maybeDate: Date | undefined;
declare const maybeNum: number | null;
declare const dateOrNum: Date | number;
declare const numOrStr: number | string;
declare const dateOrCustom: Date | CustomFormatter;
declare const anyVal: any;
declare const unknownVal: unknown;
declare const big: bigint;

function formatGeneric<T extends Date>(d: T) {
  return d.toLocaleDateString();
}

// Positive cases (9 diagnostics):
const a = importedDate.toLocaleString();
const b = importedDate.toLocaleDateString();
const c = importedDate.toLocaleTimeString();
const d = importedPrice.toLocaleString();
const e = importedPrice.toFixed(2);
const f = maybeDate?.toLocaleDateString();
const g = maybeNum?.toFixed(1);
const h = dateOrNum.toLocaleString();
const i = (42).toFixed(0);
// Plus formatGeneric above -> 10 diagnostics total!

// Negative cases (must produce 0 diagnostics):
const custom = new CustomFormatter();
custom.toLocaleString();
custom.toLocaleDateString();
custom.toLocaleTimeString();
custom.toFixed(2);

const plainObj = {
  toLocaleString: () => "ok",
  toFixed: () => "0",
};
plainObj.toLocaleString();
plainObj.toFixed();

const arr = [1, 2, 3];
arr.toLocaleString();

big.toLocaleString();
anyVal.toLocaleString();
anyVal.toFixed(2);
(unknownVal as any).toLocaleString();
numOrStr.toLocaleString();
dateOrCustom.toLocaleString();

// Non-locale methods on Date and number:
importedDate.toISOString();
importedDate.getTime();
importedPrice.toString();
importedPrice.toExponential(2);

// Suppressed via inline directive:
// formatjs-disable-next-line no-native-locale-format
const suppressed = new Date().toLocaleString();
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.no_native_locale_format = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.ts", &cfg);
        assert_eq!(diags.len(), 10, "diagnostics: {diags:#?}");
        for diag in &diags {
            assert_eq!(diag.rule, "no-native-locale-format");
            assert!(
                diag.message.contains("FormatJS"),
                "expected FormatJS recommendation in: {}",
                diag.message
            );
        }

        // Verify rule is opt-in (off by default in recommended and strict presets).
        let rec_diags = lint_project_file(&dir, &project, "app.ts", &LintConfig::recommended());
        assert!(
            !rec_diags
                .iter()
                .any(|d| d.rule == "no-native-locale-format"),
            "recommended should not enable no-native-locale-format"
        );
        let strict_diags = lint_project_file(&dir, &project, "app.ts", &LintConfig::strict());
        assert!(
            !strict_diags
                .iter()
                .any(|d| d.rule == "no-native-locale-format"),
            "strict should not enable no-native-locale-format"
        );
    }

    #[test]
    fn no_message_concat_uses_tsrs_for_intl_shape_and_ignores_unrelated_classes() {
        let (dir, project) = create_ts_project(&[
            (
                "intl-types.ts",
                r#"
export interface MessageDescriptor {
  id?: string;
  defaultMessage?: string;
  description?: string;
}

export interface IntlFormatters {
  formatMessage(descriptor: MessageDescriptor, values?: Record<string, unknown>): string;
  formatDate(value: Date | number): string;
  formatNumber(value: number): string;
}

export interface IntlShape extends IntlFormatters {
  locale: string;
}

export class Logger {
  formatMessage(msg: string): string {
    return `[LOG] ${msg}`;
  }
}
"#,
            ),
            (
                "app.ts",
                r#"
import { IntlShape, Logger } from "./intl-types";

declare function useIntl(): IntlShape;
declare const maybeIntl: IntlShape | undefined;
declare const userName: string;

const translator = useIntl();
const { formatMessage } = useIntl();
const fm = translator.formatMessage;

// Positive cases (7 diagnostics):
const c1 = translator.formatMessage({ defaultMessage: "Hello" }) + " " + userName;
const c2 = `${formatMessage({ defaultMessage: "Welcome" })}!`;
const c3 = fm({ defaultMessage: "Hi" }) + "!";
const c4 = maybeIntl?.formatMessage({ defaultMessage: "Saved" }) + ".";

const bound = translator.formatMessage({ defaultMessage: "Item" });
const c5 = bound + ": " + userName;
const c6 = `Label: ${bound}`;

let acc = translator.formatMessage({ defaultMessage: "Start" });
acc += " end";

// Negative cases (0 diagnostics):
const logger = new Logger();
const logLine = logger.formatMessage("started") + "\n";
const logTpl = `[INFO] ${logger.formatMessage("ready")}`;
const logBound = logger.formatMessage("done");
const logCombined = logBound + "!";

const nonMessage = translator.formatDate(new Date()) + " UTC";
const nonMessageNum = `${translator.formatNumber(42)}%`;
const proper = translator.formatMessage(
  { defaultMessage: "Hello {name}" },
  { name: userName }
);

// Suppressed via inline directive:
// formatjs-disable-next-line no-message-concat
const suppressed = translator.formatMessage({ defaultMessage: "OK" }) + "!";
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.no_message_concat = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.ts", &cfg);
        assert_eq!(diags.len(), 7, "diagnostics: {diags:#?}");
        for diag in &diags {
            assert_eq!(diag.rule, "no-message-concat");
            assert!(diag.message.contains("word order and grammar"));
        }
    }
}
