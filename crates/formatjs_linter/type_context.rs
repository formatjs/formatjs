use anyhow::{Result, bail};
use oxc_ast::ast::{CallExpression, ChainElement, Expression};
use oxc_span::{GetSpan, Span};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tsrs_ast::{Kind, Node, NodeFlags, SourceFile, Symbol, SymbolFlags};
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

/// Built-in prototypes with locale-aware formatting methods found among the non-nullish
/// members of a receiver type.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LocaleFormatReceiver {
    pub(crate) date: bool,
    pub(crate) number: bool,
    pub(crate) bigint: bool,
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

/// Static message descriptor fields resolved via `tsrs` from a referenced descriptor expression
/// (such as `messages.greeting`, `greetingMessage`, or `{...messages.greeting}`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedMessageDescriptor {
    pub default_message: String,
    pub id: Option<String>,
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

    /// If the expression at `span` resolves to a finite set of string literal values (a single
    /// string literal, string enum member, or a union composed exclusively of string literals),
    /// return those values in deterministic sorted order.
    ///
    /// Preserves control-flow narrowing on shorthand object properties (`{ role }`) while falling
    /// back to the referenced symbol's type when an object literal widens a `const` literal.
    /// Returns `None` for general `string`, open template literals, non-string types, `any`,
    /// `unknown`, or `never`.
    pub fn finite_string_literals_at_span(&mut self, span: Span) -> Option<Vec<String>> {
        let node = self.find_node_at_span(span)?;
        let loc_ty = self.checker.get_type_at_location(node);
        if let Some(lits) = extract_finite_string_literals(&mut self.checker, loc_ty) {
            return Some(lits);
        }
        if node.kind() == Kind::ShorthandPropertyAssignment
            && let Some(sym) = self
                .checker
                .get_shorthand_assignment_value_symbol(Some(node))
        {
            let sym_ty = self.checker.get_type_of_symbol(sym);
            return extract_finite_string_literals(&mut self.checker, sym_ty);
        }
        None
    }

    /// Same as [`Self::finite_string_literals_at_span`], for a previously resolved object property.
    pub fn resolved_property_finite_string_literals(
        &mut self,
        prop: &ResolvedProperty,
    ) -> Option<Vec<String>> {
        extract_finite_string_literals(&mut self.checker, prop.ts_type)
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

    /// Returns `true` if the object-typed expression at `span` (for example a JSX spread attribute
    /// `{...messages.greeting}`) resolves to a closed object type that does NOT define `prop_name`.
    pub fn object_definitely_lacks_property(&mut self, span: Span, prop_name: &str) -> bool {
        let Some(props) = self.resolve_object_properties(span) else {
            return false;
        };
        !props.iter().any(|p| p.name == prop_name)
    }

    /// Resolve a referenced message descriptor expression at `span` (such as `messages.greeting`,
    /// `greetingMessage`, or `{...messages.greeting}`) to its static `defaultMessage` (and optional
    /// `id`) via `tsrs`.
    ///
    /// Checks both string-literal property types (e.g. `as const` or literal type annotations) and
    /// symbol/declaration/property lookup across the `tsrs` program (covering same-file and
    /// cross-file `defineMessage` / `defineMessages` calls, `const` object literals, re-exports,
    /// default exports, and destructured bindings).
    ///
    /// Returns `None` when the expression does not resolve to a descriptor with a static string
    /// `defaultMessage`.
    pub fn resolve_referenced_descriptor(
        &mut self,
        span: Span,
    ) -> Option<ResolvedMessageDescriptor> {
        let node = self.find_node_at_span(span)?;

        // 1. Fast path: string-literal property type (e.g. `as const`, literal type annotations).
        let ty = self.checker.get_type_at_location(node);
        let ty = resolve_type_parameter(&mut self.checker, ty);
        if !ty
            .flags()
            .intersects(TypeFlags::AnyOrUnknown | TypeFlags::Never)
            && let Some(sym) = self.checker.get_property_of_type(ty, "defaultMessage")
        {
            let prop_ty = self.checker.get_type_of_symbol(sym);
            if let Some(dm) = extract_string_literal(prop_ty) {
                let id = self
                    .checker
                    .get_property_of_type(ty, "id")
                    .and_then(|id_sym| {
                        let id_ty = self.checker.get_type_of_symbol(id_sym);
                        extract_string_literal(id_ty).map(str::to_string)
                    });
                return Some(ResolvedMessageDescriptor {
                    default_message: dm.to_string(),
                    id,
                });
            }
        }

        // 2. Symbol / declaration / AST resolution across the `tsrs` program.
        let obj_lit = resolve_expr_to_object_literal(&mut self.checker, node, 0)?;
        extract_descriptor_from_tsrs_object(&mut self.checker, obj_lit, 0)
    }

    /// If the expression at `span` resolves to a message descriptor with a static `defaultMessage`
    /// (via a string-literal property type or symbol/declaration lookup across the `tsrs` program),
    /// return that `defaultMessage`.
    pub fn resolve_static_default_message(&mut self, span: Span) -> Option<String> {
        self.resolve_referenced_descriptor(span)
            .map(|d| d.default_message)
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
        match self.locale_format_receiver(span)? {
            LocaleFormatReceiver { bigint: true, .. } => None,
            LocaleFormatReceiver {
                date: true,
                number: true,
                ..
            } => Some(NativeLocaleReceiverKind::DateOrNumber),
            LocaleFormatReceiver { date: true, .. } => Some(NativeLocaleReceiverKind::Date),
            LocaleFormatReceiver { number: true, .. } => Some(NativeLocaleReceiverKind::Number),
            _ => None,
        }
    }

    /// Returns the built-in prototypes the receiver at `span` can resolve to, or `None` unless
    /// TypeScript confirms that every non-nullish member is `Date`, `number`, or `bigint`.
    pub(crate) fn locale_format_receiver(&mut self, span: Span) -> Option<LocaleFormatReceiver> {
        let node = self.find_node_at_span(span)?;
        let ty = self.checker.get_type_at_location(node);
        classify_locale_format_receiver(&mut self.checker, ty)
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

    /// Returns `true` if TypeScript confirms that all non-nullish members of the receiver
    /// expression at `span` are `string` (including string literals, template literals, boxed
    /// `String`, and type parameters constrained to `string`).
    pub fn is_string_receiver(&mut self, span: Span) -> bool {
        let Some(node) = self.find_node_at_span(span) else {
            return false;
        };
        let ty = self.checker.get_type_at_location(node);
        is_string_receiver_type(&mut self.checker, ty)
    }

    /// Returns `true` if TypeScript resolves the expression at `span` to a hardcoded locale type:
    /// a single string literal (including string enum members, optionally with
    /// `null`/`undefined`), or an array/readonly-array/tuple whose element type(s) are each a
    /// single string literal (such as `as const` arrays/tuples).
    ///
    /// Returns `false` for unions of two or more literals (e.g. `"en" | "ja"`), which describe a
    /// locale selected at runtime, and for dynamic `string`, `string[]`, `readonly string[]`, `undefined`,
    /// `any`, `unknown`, and non-literal types.
    pub fn is_hardcoded_locale_type(&mut self, span: Span) -> bool {
        let Some(ty) = self.get_value_type_at_span(span) else {
            return false;
        };
        is_hardcoded_locale_ts_type(&mut self.checker, ty)
    }

    /// Returns `true` if TypeScript confirms that all non-nullish members of the receiver
    /// expression at `span` are an array, readonly array, or non-empty tuple of `string`
    /// (`string[]`, `readonly string[]`, `Array<string>`, `ReadonlyArray<string>`, `[string, ...]`).
    pub fn is_string_array_receiver(&mut self, span: Span) -> bool {
        let Some(node) = self.find_node_at_span(span) else {
            return false;
        };
        let ty = self.checker.get_type_at_location(node);
        is_string_array_type(&mut self.checker, ty, 0)
    }

    /// Returns `true` if TypeScript confirms that all non-nullish members of the expression at
    /// `span` are `number` (including numeric literal unions, boxed `Number`, and type parameters
    /// constrained to `number`), excluding enums (`Enum` / `EnumLiteral`), `bigint`, `boolean`,
    /// `string`, `any`, `unknown`, and object types.
    pub fn is_number_type(&mut self, span: Span) -> bool {
        let Some(ty) = self.get_value_type_at_span(span) else {
            return false;
        };
        is_numeric_ts_type(&mut self.checker, ty, false, 0)
    }

    /// Returns `true` if TypeScript confirms that all non-nullish members of the expression at
    /// `span` are numeric (`number`, `bigint`, numeric literal unions, boxed `Number`, or type
    /// parameters constrained to numeric types), excluding enums (`Enum` / `EnumLiteral`),
    /// `string`, `boolean`, `any`, `unknown`, and object types.
    pub fn is_numeric_type(&mut self, span: Span) -> bool {
        let Some(ty) = self.get_value_type_at_span(span) else {
            return false;
        };
        is_numeric_ts_type(&mut self.checker, ty, true, 0)
    }
}

fn symbol_identity(sym: P<Symbol>) -> usize {
    std::ptr::from_ref(&*sym) as usize
}

const MAX_DESCRIPTOR_RESOLVE_DEPTH: u8 = 12;

fn unwrap_tsrs_expr(mut node: P<Node>) -> P<Node> {
    loop {
        match node.kind() {
            Kind::ParenthesizedExpression => {
                node = node.as_parenthesized_expression().expression();
            }
            Kind::AsExpression => {
                node = node.as_as_expression().expression();
            }
            Kind::SatisfiesExpression => {
                node = node.as_satisfies_expression().expression();
            }
            Kind::TypeAssertionExpression => {
                node = node.as_type_assertion().expression();
            }
            Kind::NonNullExpression => {
                node = node.as_non_null_expression().expression();
            }
            _ => return node,
        }
    }
}

fn is_const_variable_declaration(var_decl: P<Node>) -> bool {
    var_decl
        .parent()
        .is_some_and(|list| list.flags().contains(NodeFlags::Const))
}

fn get_tsrs_property_name(node: P<Node>) -> Option<String> {
    match node.kind() {
        Kind::Identifier => Some(node.as_identifier().text().to_string()),
        Kind::StringLiteral => Some(node.as_string_literal().text().to_string()),
        Kind::NoSubstitutionTemplateLiteral => Some(
            node.as_no_substitution_template_literal()
                .text()
                .to_string(),
        ),
        Kind::NumericLiteral => Some(node.as_numeric_literal().text().to_string()),
        _ => None,
    }
}

fn is_define_message_or_messages_call(checker: &mut Checker, call_node: P<Node>) -> bool {
    let call = call_node.as_call_expression();
    let callee = unwrap_tsrs_expr(call.expression);
    match callee.kind() {
        Kind::Identifier => {
            let name = callee.as_identifier().text();
            if name == "defineMessage" || name == "defineMessages" {
                return true;
            }
            if let Some(mut sym) = checker.get_symbol_at_location_exported(callee) {
                if sym.flags().contains(SymbolFlags::Alias) {
                    sym = checker.get_aliased_symbol(sym);
                }
                let resolved_name = sym.name();
                return resolved_name == "defineMessage" || resolved_name == "defineMessages";
            }
            false
        }
        Kind::PropertyAccessExpression => {
            let name = callee.as_property_access_expression().name;
            get_tsrs_property_name(name)
                .is_some_and(|n| n == "defineMessage" || n == "defineMessages")
        }
        _ => false,
    }
}

fn eval_tsrs_static_string(checker: &mut Checker, node: P<Node>, depth: u8) -> Option<String> {
    if depth > MAX_DESCRIPTOR_RESOLVE_DEPTH {
        return None;
    }
    let node = unwrap_tsrs_expr(node);
    match node.kind() {
        Kind::StringLiteral => Some(node.as_string_literal().text().to_string()),
        Kind::NoSubstitutionTemplateLiteral => Some(
            node.as_no_substitution_template_literal()
                .text()
                .to_string(),
        ),
        Kind::BinaryExpression => {
            let bin = node.as_binary_expression();
            if bin.operator_token().kind() == Kind::PlusToken {
                let left = eval_tsrs_static_string(checker, bin.left(), depth + 1)?;
                let right = eval_tsrs_static_string(checker, bin.right(), depth + 1)?;
                Some(format!("{left}{right}"))
            } else {
                None
            }
        }
        Kind::Identifier => {
            let ty = checker.get_type_at_location(node);
            if ty.flags().contains(TypeFlags::StringLiteral)
                && !ty.flags().contains(TypeFlags::EnumLiteral)
                && let Some(s) = extract_string_literal(ty)
            {
                return Some(s.to_string());
            }
            let mut sym = checker.get_symbol_at_location_exported(node)?;
            if sym.flags().contains(SymbolFlags::Alias) {
                sym = checker.get_aliased_symbol(sym);
            }
            let decl = sym.value_declaration()?;
            if decl.kind() == Kind::VariableDeclaration
                && is_const_variable_declaration(decl)
                && let Some(init) = decl.as_variable_declaration().initializer()
            {
                return eval_tsrs_static_string(checker, init, depth + 1);
            }
            None
        }
        _ => None,
    }
}

fn resolve_symbol_to_object_literal(
    checker: &mut Checker,
    mut sym: P<Symbol>,
    depth: u8,
) -> Option<P<Node>> {
    if depth > MAX_DESCRIPTOR_RESOLVE_DEPTH {
        return None;
    }
    if sym.flags().contains(SymbolFlags::Alias) {
        sym = checker.get_aliased_symbol(sym);
    }

    let mut decls = Vec::new();
    if let Some(val_decl) = sym.value_declaration() {
        decls.push(val_decl);
    }
    for &decl in sym.declarations() {
        if !decls.contains(&decl) {
            decls.push(decl);
        }
    }

    for decl in decls {
        match decl.kind() {
            Kind::VariableDeclaration => {
                if !is_const_variable_declaration(decl) {
                    continue;
                }
                if let Some(init) = decl.as_variable_declaration().initializer()
                    && let Some(obj) = resolve_expr_to_object_literal(checker, init, depth + 1)
                {
                    return Some(obj);
                }
            }
            Kind::ExportAssignment => {
                let expr = decl.as_export_assignment().expression();
                if let Some(obj) = resolve_expr_to_object_literal(checker, expr, depth + 1) {
                    return Some(obj);
                }
            }
            Kind::PropertyAssignment => {
                let init = decl.as_property_assignment().initializer();
                if let Some(obj) = resolve_expr_to_object_literal(checker, init, depth + 1) {
                    return Some(obj);
                }
            }
            Kind::ShorthandPropertyAssignment => {
                if let Some(val_sym) = checker.get_shorthand_assignment_value_symbol(Some(decl))
                    && let Some(obj) = resolve_symbol_to_object_literal(checker, val_sym, depth + 1)
                {
                    return Some(obj);
                }
            }
            Kind::PropertyDeclaration => {
                if let Some(init) = decl.as_property_declaration().initializer()
                    && let Some(obj) = resolve_expr_to_object_literal(checker, init, depth + 1)
                {
                    return Some(obj);
                }
            }
            Kind::BindingElement => {
                let elem = decl.as_binding_element();
                let key_node = elem.property_name().or(elem.name);
                if let Some(key_node) = key_node
                    && let Some(key) = get_tsrs_property_name(key_node)
                    && let Some(pattern) = decl.parent()
                    && pattern.kind() == Kind::ObjectBindingPattern
                    && let Some(var_decl) = pattern.parent()
                    && var_decl.kind() == Kind::VariableDeclaration
                    && is_const_variable_declaration(var_decl)
                    && let Some(init) = var_decl.as_variable_declaration().initializer()
                    && let Some(parent_obj) =
                        resolve_expr_to_object_literal(checker, init, depth + 1)
                    && let Some(found) =
                        lookup_property_object_literal(checker, parent_obj, &key, depth + 1)
                {
                    return Some(found);
                }
            }
            _ => {}
        }
    }

    None
}

fn resolve_expr_to_object_literal(
    checker: &mut Checker,
    node: P<Node>,
    depth: u8,
) -> Option<P<Node>> {
    if depth > MAX_DESCRIPTOR_RESOLVE_DEPTH {
        return None;
    }
    let node = unwrap_tsrs_expr(node);
    match node.kind() {
        Kind::ObjectLiteralExpression => Some(node),
        Kind::CallExpression => {
            if !is_define_message_or_messages_call(checker, node) {
                return None;
            }
            let first_arg = *node.as_call_expression().arguments().nodes().first()?;
            resolve_expr_to_object_literal(checker, first_arg, depth + 1)
        }
        Kind::Identifier => {
            let sym = checker.get_symbol_at_location_exported(node)?;
            resolve_symbol_to_object_literal(checker, sym, depth + 1)
        }
        Kind::PropertyAccessExpression => {
            let prop_access = node.as_property_access_expression();
            if let Some(sym) = checker
                .get_symbol_at_location_exported(node)
                .or_else(|| checker.get_symbol_at_location_exported(prop_access.name))
                && let Some(obj) = resolve_symbol_to_object_literal(checker, sym, depth + 1)
            {
                return Some(obj);
            }
            let key = get_tsrs_property_name(prop_access.name)?;
            let parent_obj =
                resolve_expr_to_object_literal(checker, prop_access.expression, depth + 1)?;
            lookup_property_object_literal(checker, parent_obj, &key, depth + 1)
        }
        Kind::ElementAccessExpression => {
            let elem_access = node.as_element_access_expression();
            let key = eval_tsrs_static_string(checker, elem_access.argument_expression, depth + 1)?;
            let parent_obj =
                resolve_expr_to_object_literal(checker, elem_access.expression, depth + 1)?;
            lookup_property_object_literal(checker, parent_obj, &key, depth + 1)
        }
        _ => None,
    }
}

fn lookup_property_object_literal(
    checker: &mut Checker,
    obj_lit: P<Node>,
    target_key: &str,
    depth: u8,
) -> Option<P<Node>> {
    if depth > MAX_DESCRIPTOR_RESOLVE_DEPTH {
        return None;
    }
    let props = obj_lit.as_object_literal_expression().properties().nodes();
    for &prop in props.iter().rev() {
        match prop.kind() {
            Kind::PropertyAssignment => {
                let pa = prop.as_property_assignment();
                if get_tsrs_property_name(pa.name()).as_deref() == Some(target_key) {
                    return resolve_expr_to_object_literal(checker, pa.initializer(), depth + 1);
                }
            }
            Kind::ShorthandPropertyAssignment => {
                let spa = prop.as_shorthand_property_assignment();
                if get_tsrs_property_name(spa.name()).as_deref() == Some(target_key) {
                    let sym = checker.get_shorthand_assignment_value_symbol(Some(prop))?;
                    return resolve_symbol_to_object_literal(checker, sym, depth + 1);
                }
            }
            Kind::SpreadAssignment => {
                let spread = prop.as_spread_assignment();
                if let Some(spread_obj) =
                    resolve_expr_to_object_literal(checker, spread.expression(), depth + 1)
                    && let Some(found) =
                        lookup_property_object_literal(checker, spread_obj, target_key, depth + 1)
                {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

fn lookup_property_static_string(
    checker: &mut Checker,
    obj_lit: P<Node>,
    target_key: &str,
    depth: u8,
) -> Option<String> {
    if depth > MAX_DESCRIPTOR_RESOLVE_DEPTH {
        return None;
    }
    let props = obj_lit.as_object_literal_expression().properties().nodes();
    for &prop in props.iter().rev() {
        match prop.kind() {
            Kind::PropertyAssignment => {
                let pa = prop.as_property_assignment();
                if get_tsrs_property_name(pa.name()).as_deref() == Some(target_key) {
                    return eval_tsrs_static_string(checker, pa.initializer(), depth + 1);
                }
            }
            Kind::ShorthandPropertyAssignment => {
                let spa = prop.as_shorthand_property_assignment();
                if get_tsrs_property_name(spa.name()).as_deref() == Some(target_key) {
                    let sym = checker.get_shorthand_assignment_value_symbol(Some(prop))?;
                    let sym = if sym.flags().contains(SymbolFlags::Alias) {
                        checker.get_aliased_symbol(sym)
                    } else {
                        sym
                    };
                    let decl = sym.value_declaration()?;
                    if decl.kind() == Kind::VariableDeclaration
                        && is_const_variable_declaration(decl)
                        && let Some(init) = decl.as_variable_declaration().initializer()
                    {
                        return eval_tsrs_static_string(checker, init, depth + 1);
                    }
                    return None;
                }
            }
            Kind::SpreadAssignment => {
                let spread = prop.as_spread_assignment();
                if let Some(spread_obj) =
                    resolve_expr_to_object_literal(checker, spread.expression(), depth + 1)
                    && let Some(found) =
                        lookup_property_static_string(checker, spread_obj, target_key, depth + 1)
                {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

fn extract_descriptor_from_tsrs_object(
    checker: &mut Checker,
    obj_lit: P<Node>,
    depth: u8,
) -> Option<ResolvedMessageDescriptor> {
    let default_message = lookup_property_static_string(checker, obj_lit, "defaultMessage", depth)?;
    let id = lookup_property_static_string(checker, obj_lit, "id", depth);
    Some(ResolvedMessageDescriptor {
        default_message,
        id,
    })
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

fn extract_finite_string_literals(checker: &mut Checker, ty: P<Type>) -> Option<Vec<String>> {
    let mut out = BTreeSet::new();
    if collect_finite_string_literals(checker, ty, &mut out, 0) && !out.is_empty() {
        Some(out.into_iter().collect())
    } else {
        None
    }
}

fn collect_finite_string_literals(
    checker: &mut Checker,
    ty: P<Type>,
    out: &mut BTreeSet<String>,
    depth: u8,
) -> bool {
    if depth > 8 {
        return false;
    }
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
        let members = ty.types();
        if members.is_empty() {
            return false;
        }
        return members
            .iter()
            .all(|&member| collect_finite_string_literals(checker, member, out, depth + 1));
    }
    if ty.is_intersection() {
        let mut temp = BTreeSet::new();
        for &member in ty.types() {
            if collect_finite_string_literals(checker, member, &mut temp, depth + 1) {
                out.extend(temp);
                return true;
            }
            temp.clear();
        }
        return false;
    }
    if flags.contains(TypeFlags::StringLiteral)
        && let Some(s) = extract_string_literal(ty)
    {
        out.insert(s.to_string());
        return true;
    }
    false
}

fn is_global_function_type(ty: P<Type>) -> bool {
    ty.flags().contains(TypeFlags::Object)
        && ty.symbol().is_some_and(|sym| sym.name() == "Function")
}

fn is_callable_type(checker: &mut Checker, ty: P<Type>) -> bool {
    !checker.get_call_signatures(ty).is_empty() || is_global_function_type(ty)
}

fn is_callable_for_tag(checker: &mut Checker, ty: P<Type>) -> bool {
    let sigs = checker.get_call_signatures(ty);
    if !sigs.is_empty() {
        return sigs.iter().any(|&sig| sig.min_argument_count() <= 1);
    }
    is_global_function_type(ty)
}

fn is_callable_or_indeterminate(checker: &mut Checker, ty: P<Type>) -> bool {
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
        return true;
    }
    if ty.is_union() {
        return ty
            .types()
            .iter()
            .all(|&member| is_callable_or_indeterminate(checker, member));
    }
    if ty.is_intersection() {
        return is_callable_type(checker, ty)
            || ty
                .types()
                .iter()
                .any(|&member| is_callable_or_indeterminate(checker, member));
    }
    is_callable_type(checker, ty)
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
        if expected == PlaceholderExpectedType::TagFunction
            && members
                .iter()
                .all(|&member| is_callable_or_indeterminate(checker, member))
        {
            return TypeCheckOutcome::Incompatible(format_tag_arity_mismatch_message(
                placeholder,
                &type_str,
            ));
        }
        return TypeCheckOutcome::Incompatible(format_mismatch_message(
            expected,
            placeholder,
            &type_str,
        ));
    }

    if is_single_type_compatible(checker, ty, expected) {
        return TypeCheckOutcome::Compatible;
    }

    if expected == PlaceholderExpectedType::TagFunction && is_callable_or_indeterminate(checker, ty)
    {
        let type_str = checker.type_to_string_exported(ty);
        return TypeCheckOutcome::Incompatible(format_tag_arity_mismatch_message(
            placeholder,
            &type_str,
        ));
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

    if ty.is_intersection() {
        if expected == PlaceholderExpectedType::TagFunction && is_callable_for_tag(checker, ty) {
            return true;
        }
        return ty
            .types()
            .iter()
            .any(|&member| is_single_type_compatible(checker, member, expected));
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
        PlaceholderExpectedType::String => is_single_string_type(ty),
        PlaceholderExpectedType::TagFunction => is_callable_for_tag(checker, ty),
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

fn is_bigint_type(ty: P<Type>) -> bool {
    ty.flags()
        .intersects(TypeFlags::BigInt | TypeFlags::BigIntLiteral)
        || (ty.flags().contains(TypeFlags::Object)
            && ty.symbol().is_some_and(|sym| sym.name() == "BigInt"))
}

fn classify_locale_format_receiver(
    checker: &mut Checker,
    ty: P<Type>,
) -> Option<LocaleFormatReceiver> {
    let ty = resolve_type_parameter(checker, ty);
    let members = if ty.is_union() {
        ty.types().to_vec()
    } else {
        vec![ty]
    };

    let mut receiver = LocaleFormatReceiver::default();
    for member in members {
        let member = resolve_type_parameter(checker, member);
        let flags = member.flags();
        if flags.intersects(TypeFlags::Null | TypeFlags::Undefined | TypeFlags::Void) {
            continue;
        }
        if is_date_type(member) {
            receiver.date = true;
        } else if flags.intersects(TypeFlags::Number | TypeFlags::NumberLiteral)
            || is_boxed_number_type(member)
        {
            receiver.number = true;
        } else if is_bigint_type(member) {
            receiver.bigint = true;
        } else {
            return None;
        }
    }
    (receiver != LocaleFormatReceiver::default()).then_some(receiver)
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

fn is_boxed_string_type(ty: P<Type>) -> bool {
    if !ty.flags().contains(TypeFlags::Object) {
        return false;
    }
    ty.symbol().is_some_and(|sym| sym.name() == "String")
}

fn is_single_string_type(ty: P<Type>) -> bool {
    ty.flags().intersects(TypeFlags::StringLike) || is_boxed_string_type(ty)
}

fn is_string_receiver_type(checker: &mut Checker, ty: P<Type>) -> bool {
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
            if m.flags()
                .intersects(TypeFlags::Null | TypeFlags::Undefined | TypeFlags::Void)
            {
                continue;
            }
            if is_string_receiver_type(checker, m) {
                has_string = true;
            } else {
                return false;
            }
        }
        return has_string;
    }
    is_single_string_type(ty)
}

/// Returns the only non-nullish member of `ty`, or `None` when there are none or several.
fn sole_non_nullish_type(checker: &mut Checker, ty: P<Type>) -> Option<P<Type>> {
    let ty = resolve_type_parameter(checker, ty);
    if !ty.is_union() {
        return Some(ty);
    }
    let mut members = ty.types().iter().copied().filter(|member| {
        !member
            .flags()
            .intersects(TypeFlags::Null | TypeFlags::Undefined | TypeFlags::Void)
    });
    let sole = members.next()?;
    if members.next().is_some() {
        return None;
    }
    Some(resolve_type_parameter(checker, sole))
}

fn is_single_string_literal_type(checker: &mut Checker, ty: P<Type>) -> bool {
    sole_non_nullish_type(checker, ty)
        .is_some_and(|ty| ty.flags().contains(TypeFlags::StringLiteral))
}

fn is_hardcoded_locale_ts_type(checker: &mut Checker, ty: P<Type>) -> bool {
    // A union of several locales is a runtime choice, not a hardcoded one.
    let Some(ty) = sole_non_nullish_type(checker, ty) else {
        return false;
    };
    if ty.flags().contains(TypeFlags::StringLiteral) {
        return true;
    }
    if checker.is_array_type(ty) {
        return checker
            .get_element_type_of_array_type_exported(ty)
            .is_some_and(|elem| is_single_string_literal_type(checker, elem));
    }
    if ty.is_tuple_type() {
        let elem_types = checker.get_type_arguments(ty);
        return !elem_types.is_empty()
            && elem_types
                .iter()
                .all(|&elem| is_single_string_literal_type(checker, elem));
    }
    false
}

fn is_strict_string_element_type(checker: &mut Checker, ty: P<Type>) -> bool {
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
        let members = ty.types();
        return !members.is_empty()
            && members
                .iter()
                .all(|&member| is_strict_string_element_type(checker, member));
    }
    is_single_string_type(ty)
}

fn is_string_array_type(checker: &mut Checker, ty: P<Type>, depth: u8) -> bool {
    if depth > 4 {
        return false;
    }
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
        let mut has_array = false;
        for &member in ty.types() {
            let m = resolve_type_parameter(checker, member);
            if m.flags()
                .intersects(TypeFlags::Null | TypeFlags::Undefined | TypeFlags::Void)
            {
                continue;
            }
            if is_string_array_type(checker, m, depth + 1) {
                has_array = true;
            } else {
                return false;
            }
        }
        return has_array;
    }
    if checker.is_array_type(ty) {
        let Some(elem_ty) = checker.get_element_type_of_array_type_exported(ty) else {
            return false;
        };
        return is_strict_string_element_type(checker, elem_ty);
    }
    if ty.is_tuple_type() {
        let elem_types = checker.get_type_arguments(ty);
        return !elem_types.is_empty()
            && elem_types
                .iter()
                .all(|&elem| is_strict_string_element_type(checker, elem));
    }
    false
}

fn is_numeric_ts_type(checker: &mut Checker, ty: P<Type>, allow_bigint: bool, depth: u8) -> bool {
    if depth > 4 {
        return false;
    }
    let ty = resolve_type_parameter(checker, ty);
    let flags = ty.flags();
    if flags.intersects(
        TypeFlags::AnyOrUnknown
            | TypeFlags::Never
            | TypeFlags::TypeParameter
            | TypeFlags::IndexedAccess
            | TypeFlags::Conditional
            | TypeFlags::Substitution
            | TypeFlags::Enum
            | TypeFlags::EnumLiteral,
    ) {
        return false;
    }
    if ty.is_union() {
        let mut has_numeric = false;
        for &member in ty.types() {
            let m = resolve_type_parameter(checker, member);
            if m.flags()
                .intersects(TypeFlags::Null | TypeFlags::Undefined | TypeFlags::Void)
            {
                continue;
            }
            if is_numeric_ts_type(checker, m, allow_bigint, depth + 1) {
                has_numeric = true;
            } else {
                return false;
            }
        }
        return has_numeric;
    }
    if flags.intersects(TypeFlags::Number | TypeFlags::NumberLiteral) || is_boxed_number_type(ty) {
        return true;
    }
    if allow_bigint && flags.intersects(TypeFlags::BigInt | TypeFlags::BigIntLiteral) {
        return true;
    }
    false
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

fn format_tag_arity_mismatch_message(placeholder: &str, actual: &str) -> String {
    format!(
        "Value for tag placeholder \"{placeholder}\" must be a function accepting at most 1 argument, got {actual}."
    )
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
document.body.textContent = importedPrice.toFixed(2);
const f = maybeDate?.toLocaleDateString();
document.body.textContent = maybeNum?.toFixed(1);
const h = dateOrNum.toLocaleString();
document.body.textContent = (42).toFixed(0);
// Plus formatGeneric above -> 10 diagnostics total!

// Negative cases (must produce 0 diagnostics):
const custom = new CustomFormatter();
custom.toLocaleString();
custom.toLocaleDateString();
custom.toLocaleTimeString();
document.body.textContent = custom.toFixed(2);

const plainObj = {
  toLocaleString: () => "ok",
  toFixed: () => "0",
};
plainObj.toLocaleString();
document.body.textContent = plainObj.toFixed();

const arr = [1, 2, 3];
arr.toLocaleString();

big.toLocaleString();
anyVal.toLocaleString();
document.body.textContent = anyVal.toFixed(2);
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

    /// Lints `prelude` followed by each statement on its own and returns the statements that
    /// `rule` reported.
    fn reported_statements<'s>(
        prelude: &str,
        statements: &[&'s str],
        cfg: &LintConfig,
        rule: &str,
    ) -> Vec<&'s str> {
        let mut source = format!("{prelude}\n");
        let mut ranges = Vec::new();
        for statement in statements {
            let start = source.len();
            source.push_str(statement);
            ranges.push(start..source.len());
            source.push('\n');
        }
        let (dir, project) = create_ts_project(&[("app.tsx", &source)]);
        let diags = lint_project_file(&dir, &project, "app.tsx", cfg);
        assert!(diags.iter().all(|diag| diag.rule == rule), "{diags:#?}");
        statements
            .iter()
            .zip(ranges)
            .filter(|(_, range)| {
                diags
                    .iter()
                    .any(|diag| range.contains(&(diag.span().start as usize)))
            })
            .map(|(statement, _)| *statement)
            .collect()
    }

    #[test]
    fn no_native_locale_format_reports_only_displayed_numbers() {
        let prelude = r#"
declare const n: number;
declare const m: number;
declare const first: boolean;
declare const date: Date;
declare const message: any;
declare const intl: { locale: string; formatMessage(message: any, values?: any): string };
declare const element: any;
declare const points: { x: number; y: number }[];
declare function Meter(props: any): any;
declare function FormattedMessage(props: any): any;
declare function show(value: string): void;
"#;
        let mut cfg = LintConfig::default();
        cfg.rules.no_native_locale_format = RuleEntry::error();
        let rule = "no-native-locale-format";

        let allowed = [
            // Rounding, comparison, and logging.
            "Number(n.toFixed(2));",
            "n.toFixed(2) === m.toFixed(2);",
            "console.log(`took ${n.toFixed(1)} ms`);",
            // CSS and SVG.
            "`translate(${n.toFixed(1)}%, ${m.toFixed(1)}%)`;",
            "element.style.opacity = n.toFixed(2);",
            "element.setAttribute('cx', n.toFixed(1));",
            "<div style={{ width: `${n.toFixed(1)}%` }} />;",
            "<style>{`.bar { width: ${n.toFixed(1)}%; }`}</style>;",
            "<path d={`M${n.toFixed(1)} ${m.toFixed(1)}`} />;",
            "<Meter points={points.map((p) => p.x.toFixed(1)).join(' ')} />;",
            // Machine-readable form values.
            "<input value={n.toFixed(1)} />;",
            // The message or component can still format a number.
            "intl.formatMessage(message, { share: Number(n.toFixed(1)) });",
            "<Meter value={Number(n.toFixed(1))} />;",
            "<p>{n.toFixed(1) === '0.0' ? null : 'Some'}</p>;",
            // The consumer is not part of the expression.
            "const rounded = n.toFixed(1);",
            "show(n.toFixed(2));",
            "const format = (value: number) => `${value.toFixed(1)}%`;",
            // Already localized.
            "date.toLocaleDateString(intl.locale);",
            "n.toLocaleString([intl.locale, 'en']);",
        ];
        assert_eq!(
            reported_statements(prelude, &allowed, &cfg, rule),
            Vec::<&str>::new()
        );

        let displayed = [
            "<p>{n.toFixed(1)}</p>;",
            "<>{first && `${n.toFixed(1)}%`}</>;",
            "<p>{first ? n.toFixed(1) + ' MB' : null}</p>;",
            "<p>{n.toFixed(1).replace('.0', '')}</p>;",
            "<p>{Number(n.toFixed(1))}</p>;",
            "<p>{`${+n.toFixed(1)}%`}</p>;",
            "<p>{points.map((p) => p.x.toFixed(1)).join(' / ')}</p>;",
            "<p>{points.map((p) => <b>{p.x.toFixed(1)}</b>)}</p>;",
            "<p title={`${n.toFixed(1)}, ${m.toFixed(1)}`} />;",
            "<Meter value={n.toFixed(1)} />;",
            "intl.formatMessage(message, { share: n.toFixed(1) });",
            "<FormattedMessage id=\"share\" values={{ share: `${n.toFixed(1)}%` }} />;",
            "element.textContent = n.toFixed(1);",
            "element.setAttribute('aria-label', n.toFixed(1));",
            "date.toLocaleDateString();",
            "date.toLocaleDateString(undefined, { month: 'short' });",
            "date.toLocaleDateString('en-US');",
            "n.toLocaleString(['en-US']);",
        ];
        assert_eq!(
            reported_statements(prelude, &displayed, &cfg, rule),
            displayed
        );
    }

    #[test]
    fn no_unlocalized_sort_skips_order_that_only_has_to_be_stable() {
        let prelude = r#"
declare const names: string[];
declare const others: string[];
declare const record: Record<string, number>;
declare const first: boolean;
declare function readdirSync(path: string): string[];
declare function readdir(path: string): Promise<string[]>;
declare function isEqual(a: unknown, b: unknown): boolean;
declare function expect(value: unknown): any;
declare function show(value: unknown): void;
"#;
        let mut cfg = LintConfig::default();
        cfg.rules.no_unlocalized_sort = RuleEntry::error();
        let rule = "no-unlocalized-sort";

        let stable = [
            "JSON.stringify([...names].sort());",
            "JSON.stringify({ names: first ? names.toSorted() : null });",
            "names.sort().join(',');",
            "names.sort().map((name) => name.trim()).join('|');",
            "names.sort().join();",
            "names.toSorted().every((name, index) => name === others[index]);",
            "isEqual(names.toSorted(), others.toSorted());",
            "expect(names.sort()).toEqual(others.sort());",
            "console.log(names.sort());",
            "Object.keys(record).sort();",
            "Object.keys(record).filter((key) => key !== 'id').sort();",
            "readdirSync('.').sort();",
            "async function list() { return (await readdir('.')).sort(); }",
        ];
        assert_eq!(
            reported_statements(prelude, &stable, &cfg, rule),
            Vec::<&str>::new()
        );

        let displayed = [
            "show(names.sort());",
            "names.sort().join(', ');",
            "names.sort().join('\\n');",
            "names.sort().map((name) => `<li>${name}</li>`).join('');",
            "names.sort().map((name) => <li>{name}</li>);",
            "Object.values({ name: 'value' }).sort();",
            "Object.keys(record).map((key) => key.toUpperCase()).sort();",
            "const sorted = names.toSorted();",
        ];
        assert_eq!(
            reported_statements(prelude, &displayed, &cfg, rule),
            displayed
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

    #[test]
    fn resolve_referenced_descriptor_extracts_default_message_and_id() {
        let (dir, project) = create_ts_project(&[
            (
                "react-intl.d.ts",
                r#"
export interface MessageDescriptor {
  id?: string;
  description?: string | object;
  defaultMessage?: string;
}
export declare function defineMessage<T extends MessageDescriptor>(msg: T): T;
export declare function defineMessages<K extends string, T extends Record<K, MessageDescriptor>>(msgs: T): T;
"#,
            ),
            (
                "messages.ts",
                r#"
import { defineMessage, defineMessages } from "./react-intl";

export const messages = defineMessages({
  greeting: {
    id: "app.greeting",
    defaultMessage: "Hello {name}",
  },
  noId: {
    defaultMessage: "Welcome {user}",
  },
});

export const single = defineMessage({
  id: "app.single",
  defaultMessage: "{count, plural, one {# item} other {# items}}",
});

export const constObj = {
  id: "app.const",
  defaultMessage: "Const {x}",
} as const;
"#,
            ),
            (
                "app.ts",
                r#"
import { messages, single, constObj } from "./messages";
const a = messages.greeting;
const b = messages.noId;
const c = single;
const d = constObj;
"#,
            ),
        ]);

        let app_path = dir.path().join("app.ts");
        let app_src = fs::read_to_string(&app_path).expect("read app.ts");
        let mut tc = project
            .for_file(&app_path, &app_src)
            .expect("type context for app.ts");

        let span_of = |needle: &str| {
            let start = app_src.find(needle).expect("find needle") as u32;
            Span::new(start, start + needle.len() as u32)
        };

        assert_eq!(
            tc.resolve_referenced_descriptor(span_of("messages.greeting")),
            Some(ResolvedMessageDescriptor {
                default_message: "Hello {name}".to_string(),
                id: Some("app.greeting".to_string()),
            })
        );
        assert_eq!(
            tc.resolve_referenced_descriptor(span_of("messages.noId")),
            Some(ResolvedMessageDescriptor {
                default_message: "Welcome {user}".to_string(),
                id: None,
            })
        );
        assert_eq!(
            tc.resolve_referenced_descriptor(span_of("single;"))
                .or_else(|| {
                    let pos = app_src.find("const c = single").unwrap() + "const c = ".len();
                    tc.resolve_referenced_descriptor(Span::new(
                        pos as u32,
                        (pos + "single".len()) as u32,
                    ))
                }),
            Some(ResolvedMessageDescriptor {
                default_message: "{count, plural, one {# item} other {# items}}".to_string(),
                id: Some("app.single".to_string()),
            })
        );
        let d_pos = app_src.find("const d = constObj").unwrap() + "const d = ".len();
        assert_eq!(
            tc.resolve_referenced_descriptor(Span::new(
                d_pos as u32,
                (d_pos + "constObj".len()) as u32
            )),
            Some(ResolvedMessageDescriptor {
                default_message: "Const {x}".to_string(),
                id: Some("app.const".to_string()),
            })
        );
    }

    #[test]
    fn same_file_define_message_and_define_messages_validate_call_sites() {
        let (dir, project) = create_ts_project(&[(
            "app.ts",
            r#"
interface MessageDescriptor {
  id?: string;
  description?: string;
  defaultMessage?: string;
}
declare function defineMessage(msg: MessageDescriptor): MessageDescriptor;
declare function defineMessages<K extends string>(msgs: Record<K, MessageDescriptor>): Record<K, MessageDescriptor>;
declare const intl: {
  formatMessage(desc: MessageDescriptor, values?: Record<string, unknown>): string;
};

const messages = defineMessages({
  greeting: {
    id: "greeting",
    defaultMessage: "Hello {name}",
  },
  items: {
    id: "items",
    defaultMessage: "{count, plural, one {# item} other {# items}}",
  },
  unpluralized: {
    id: "unpluralized",
    defaultMessage: "Found {items} results",
  },
});

const singleMessage = defineMessage({
  id: "single",
  defaultMessage: "Total: {total, number}",
});

const plainConst = {
  id: "plain",
  defaultMessage: "Plain {who}",
};

const { greeting } = messages;

// Invalid: missing placeholder on defineMessages member
intl.formatMessage(messages.greeting);
// Invalid: unused placeholder on destructured descriptor
intl.formatMessage(greeting, { name: "World", extra: 1 });
// Invalid: wrong value type on defineMessages member (string for plural)
intl.formatMessage(messages.items, { count: "bad" });
// Invalid: wrong value type on defineMessage identifier (string for number)
intl.formatMessage(singleMessage, { total: "not-a-number" });
// Invalid: missing placeholder on plain const object literal
intl.formatMessage(plainConst, {});
// Invalid: computed element access missing placeholder
intl.formatMessage(messages["greeting"], {});
// Invalid: no-count-without-plural with numeric value
declare const itemCount: number;
intl.formatMessage(messages.unpluralized, { items: itemCount });

// Valid call sites (0 diagnostics):
intl.formatMessage(messages.greeting, { name: "World" });
intl.formatMessage(greeting, { name: "World" });
intl.formatMessage(messages.items, { count: 3 });
intl.formatMessage(singleMessage, { total: 42 });
intl.formatMessage(plainConst, { who: "Ada" });
intl.formatMessage(messages["greeting"], { name: "World" });
intl.formatMessage(messages.unpluralized, { items: "many" });
"#,
        )]);

        let mut cfg = LintConfig::default();
        cfg.rules.enforce_placeholders = RuleEntry::error();
        cfg.rules.enforce_message_types = RuleEntry::error();
        cfg.rules.no_count_without_plural = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.ts", &cfg);

        let placeholder_diags: Vec<_> = diags
            .iter()
            .filter(|d| d.rule == "enforce-placeholders")
            .collect();
        let type_diags: Vec<_> = diags
            .iter()
            .filter(|d| d.rule == "enforce-message-types")
            .collect();
        let count_diags: Vec<_> = diags
            .iter()
            .filter(|d| d.rule == "no-count-without-plural")
            .collect();

        // Missing on messages.greeting, unused on greeting, missing on plainConst, missing on messages["greeting"]
        assert_eq!(
            placeholder_diags.len(),
            4,
            "placeholder_diags: {placeholder_diags:#?}"
        );
        // Missing on messages.greeting, wrong type on messages.items, wrong type on singleMessage,
        // missing on plainConst, missing on messages["greeting"]
        assert_eq!(type_diags.len(), 5, "type_diags: {type_diags:#?}");
        assert!(
            type_diags
                .iter()
                .any(|d| d.message.contains("\"count\"") && d.message.contains("number or bigint")),
            "type_diags: {type_diags:#?}"
        );
        assert!(
            type_diags
                .iter()
                .any(|d| d.message.contains("\"total\"") && d.message.contains("number or bigint")),
            "type_diags: {type_diags:#?}"
        );
        // Only the numeric `{ items: itemCount }` call site (not `{ items: "many" }` and not the definition)
        assert_eq!(count_diags.len(), 1, "count_diags: {count_diags:#?}");
    }

    #[test]
    fn cross_file_imported_descriptors_jsx_and_aliased_format_message() {
        let (dir, project) = create_ts_project(&[
            (
                "intl.d.ts",
                r#"
export interface MessageDescriptor {
  id?: string;
  description?: string;
  defaultMessage?: string;
}
export interface IntlFormatters {
  formatMessage(descriptor: MessageDescriptor, values?: Record<string, unknown>): string;
  formatDate(value: Date | number): string;
}
export interface IntlShape extends IntlFormatters {
  locale: string;
}
export declare function useIntl(): IntlShape;
export declare function defineMessage<T extends MessageDescriptor>(msg: T): T;
export declare function defineMessages<K extends string, T extends Record<K, MessageDescriptor>>(msgs: T): T;
export declare function FormattedMessage(props: MessageDescriptor & { values?: Record<string, unknown> }): any;
"#,
            ),
            (
                "messages.ts",
                r#"
import { defineMessage, defineMessages } from "./intl";

export const messages = defineMessages({
  greeting: {
    id: "cross.greeting",
    defaultMessage: "Hello {name}",
  },
  pluralCount: {
    id: "cross.pluralCount",
    defaultMessage: "{count, plural, one {# file} other {# files}}",
  },
  rawCount: {
    id: "cross.rawCount",
    defaultMessage: "Deleted {files} files",
  },
});

export const singleGreeting = defineMessage({
  id: "cross.single",
  defaultMessage: "Signed in as {user}",
});
"#,
            ),
            (
                "default-messages.ts",
                r#"
import { defineMessages } from "./intl";

export default defineMessages({
  banner: {
    id: "banner",
    defaultMessage: "Welcome {title}",
  },
});
"#,
            ),
            (
                "app.tsx",
                r#"
import { useIntl, FormattedMessage } from "./intl";
import { messages, singleGreeting } from "./messages";
import defaultMessages from "./default-messages";
import * as nsMessages from "./messages";

declare const numFiles: number;
declare const opaqueProps: any;

export function App() {
  const intl = useIntl();
  const { formatMessage: t } = useIntl();
  const fm = intl.formatMessage;

  // Invalid cross-file calls:
  intl.formatMessage(messages.greeting);
  t(messages.pluralCount, { count: "bad" });
  fm(singleGreeting, { wrong: "x" });
  intl.formatMessage(defaultMessages.banner, {});
  intl.formatMessage(nsMessages.singleGreeting, {});
  intl.formatMessage(messages.rawCount, { files: numFiles });

  // Invalid cross-file JSX spreads:
  const j1 = <FormattedMessage {...messages.pluralCount} values={{ count: "bad" }} />;
  const j2 = <FormattedMessage {...messages.greeting} />;
  const j3 = <FormattedMessage {...messages.rawCount} values={{ files: numFiles }} />;
  const j4 = <FormattedMessage {...messages.greeting} values={{ name: "{{user}}" }} />;

  // Valid cross-file calls & JSX:
  intl.formatMessage(messages.greeting, { name: "Ada" });
  t(messages.pluralCount, { count: 2 });
  fm(singleGreeting, { user: "Ada" });
  intl.formatMessage(defaultMessages.banner, { title: "Home" });
  intl.formatMessage(nsMessages.singleGreeting, { user: "Ada" });
  const ok1 = <FormattedMessage {...messages.pluralCount} values={{ count: 5 }} />;
  const ok2 = <FormattedMessage {...messages.greeting} values={{ name: "Ada" }} />;
  const ok3 = <FormattedMessage {...messages.greeting} {...opaqueProps} />;

  return [j1, j2, j3, j4, ok1, ok2, ok3];
}
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.enforce_placeholders = RuleEntry::error();
        cfg.rules.enforce_message_types = RuleEntry::error();
        cfg.rules.no_count_without_plural = RuleEntry::error();
        cfg.rules.no_literal_template_placeholder = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);

        let placeholder_diags: Vec<_> = diags
            .iter()
            .filter(|d| d.rule == "enforce-placeholders")
            .collect();
        let type_diags: Vec<_> = diags
            .iter()
            .filter(|d| d.rule == "enforce-message-types")
            .collect();
        let count_diags: Vec<_> = diags
            .iter()
            .filter(|d| d.rule == "no-count-without-plural")
            .collect();
        let template_diags: Vec<_> = diags
            .iter()
            .filter(|d| d.rule == "no-literal-template-placeholder")
            .collect();

        // Missing on: messages.greeting, singleGreeting (missing + unused = 2), defaultMessages.banner,
        // nsMessages.singleGreeting, JSX j2 (<FormattedMessage {...messages.greeting} />)
        assert_eq!(
            placeholder_diags.len(),
            6,
            "placeholder_diags: {placeholder_diags:#?}"
        );
        // enforce-message-types on: messages.greeting (missing), t(messages.pluralCount, bad),
        // fm(singleGreeting, missing), defaultMessages.banner (missing),
        // nsMessages.singleGreeting (missing), j1 (bad count), j2 (missing)
        assert_eq!(type_diags.len(), 7, "type_diags: {type_diags:#?}");
        // no-count-without-plural on: intl.formatMessage(messages.rawCount, { files: numFiles }) + j3
        assert_eq!(count_diags.len(), 2, "count_diags: {count_diags:#?}");
        // no-literal-template-placeholder on j4 values={{ name: "{{user}}" }}
        assert_eq!(
            template_diags.len(),
            1,
            "template_diags: {template_diags:#?}"
        );
    }

    #[test]
    fn referenced_descriptors_do_not_duplicate_definition_only_diagnostics() {
        let (dir, project) = create_ts_project(&[
            (
                "messages.ts",
                r#"
interface MessageDescriptor {
  id?: string;
  description?: string;
  defaultMessage?: string;
}
declare function defineMessages<K extends string>(msgs: Record<K, MessageDescriptor>): Record<K, MessageDescriptor>;

export const badMessages = defineMessages({
  // Deliberately violates: enforce-description, no-camel-case, no-multiple-whitespaces,
  // no-literal-template-placeholder (in defaultMessage)
  camelAndSpaces: {
    id: "bad.1",
    defaultMessage: "Hello  {userName} {{legacy}}",
  },
  // Deliberately violates: no-invalid-icu, enforce-description
  brokenIcu: {
    id: "bad.2",
    defaultMessage: "Broken {unclosed",
  },
});
"#,
            ),
            (
                "app.tsx",
                r#"
import { badMessages } from "./messages";

declare const intl: {
  formatMessage(desc: any, values?: Record<string, unknown>): string;
};
declare function FormattedMessage(props: any): any;

// Call sites pass valid values — ZERO descriptor-definition diagnostics should fire here!
intl.formatMessage(badMessages.camelAndSpaces, { userName: "Ada" });
intl.formatMessage(badMessages.brokenIcu);
export const el = <FormattedMessage {...badMessages.camelAndSpaces} values={{ userName: "Ada" }} />;
export const el2 = <FormattedMessage {...badMessages.brokenIcu} />;
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.enforce_description = RuleEntry::error();
        cfg.rules.enforce_default_message = RuleEntry::error();
        cfg.rules.no_camel_case = RuleEntry::error();
        cfg.rules.no_invalid_icu = RuleEntry::error();
        cfg.rules.no_multiple_whitespaces = RuleEntry::error();
        cfg.rules.no_literal_template_placeholder = RuleEntry::error();
        cfg.rules.enforce_placeholders = RuleEntry::error();
        cfg.rules.enforce_message_types = RuleEntry::error();
        cfg.rules.no_count_without_plural = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert!(
            diags.is_empty(),
            "Expected zero diagnostics at call sites for descriptor-definition-only rules, got: {diags:#?}"
        );
    }

    #[test]
    fn dynamic_and_mutable_descriptors_and_no_type_ctx_skip_cleanly() {
        let (dir, project) = create_ts_project(&[(
            "app.ts",
            r#"
interface MessageDescriptor {
  id?: string;
  defaultMessage?: string;
}
declare function defineMessage(msg: MessageDescriptor): MessageDescriptor;
declare function getDynamicMessage(): string;
declare const intl: {
  formatMessage(desc: MessageDescriptor, values?: Record<string, unknown>): string;
};

const dynamicDesc = defineMessage({
  id: "dyn",
  defaultMessage: getDynamicMessage(),
});

let mutableDesc = defineMessage({
  id: "mut",
  defaultMessage: "Hello {name}",
});
mutableDesc = { id: "mut2", defaultMessage: "No placeholders" };

intl.formatMessage(dynamicDesc, { anything: 1 });
intl.formatMessage(mutableDesc);
"#,
        )]);

        let mut cfg = LintConfig::default();
        cfg.rules.enforce_placeholders = RuleEntry::error();
        cfg.rules.enforce_message_types = RuleEntry::error();
        cfg.rules.no_count_without_plural = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.ts", &cfg);
        assert!(diags.is_empty(), "Unexpected diagnostics: {diags:#?}");

        // Without FileTypeContext, referenced descriptors degrade gracefully with 0 false positives.
        let src = fs::read_to_string(dir.path().join("app.ts")).unwrap();
        let no_type_diags = lint_source_with_types(&src, SourceType::ts(), &cfg, None);
        assert!(
            no_type_diags.is_empty(),
            "Unexpected diagnostics without type_ctx: {no_type_diags:#?}"
        );
    }

    #[test]
    fn no_hardcoded_locale_checks_intl_and_string_methods_with_tsrs() {
        let (dir, project) = create_ts_project(&[
            (
                "locales.ts",
                r#"
export const DEFAULT_LOCALE = "en-US";
export const FALLBACK_LOCALES = ["en-US", "en"] as const;
export enum SupportedLocale {
  En = "en-US",
  Fr = "fr-FR",
}
export class CustomText {
  localeCompare(_other: string, _locales?: string): number { return 0; }
  toLocaleLowerCase(_locales?: string): string { return ""; }
  toLocaleUpperCase(_locales?: string): string { return ""; }
}
"#,
            ),
            (
                "app.ts",
                r#"
import { DEFAULT_LOCALE, FALLBACK_LOCALES, SupportedLocale, CustomText } from "./locales";

declare const intl: { locale: string };
declare function useIntl(): { locale: string };
declare const dynamicLocale: string;
declare const dynamicLocales: readonly string[];
declare const mutableLocales: string[];
declare const literalUnion: "en-US" | "fr-FR";
declare const enumLocale: SupportedLocale;
declare const maybeStr: string | undefined;
declare const strOrCustom: string | CustomText;
declare const anyVal: any;
declare const unknownVal: unknown;
declare const str: string;

function upperGeneric<T extends string>(s: T) {
  return s.toLocaleUpperCase("tr-TR");
}

// Positive cases (19 diagnostics total including upperGeneric above):
new Intl.DateTimeFormat("en-US");
Intl.NumberFormat(["en-US", "en"]);
new Intl.RelativeTimeFormat(DEFAULT_LOCALE);
new Intl.ListFormat(FALLBACK_LOCALES);
new Intl.PluralRules(SupportedLocale.En);
new Intl.Segmenter(`ja-JP`);
new Intl.DurationFormat("de-DE");
Intl.getCanonicalLocales("fr-FR");
Intl.NumberFormat(DEFAULT_LOCALE);
new Intl.DateTimeFormat([DEFAULT_LOCALE, "en"]);
new Intl.DateTimeFormat(FALLBACK_LOCALES);
str.localeCompare("other", "en-US");
str.localeCompare("other", DEFAULT_LOCALE);
str.localeCompare("other", FALLBACK_LOCALES);
str.toLocaleLowerCase("tr-TR");
str.toLocaleUpperCase(SupportedLocale.Fr);
maybeStr?.toLocaleLowerCase("de-DE");
"literal".toLocaleUpperCase("en-US");

// Negative cases (must produce 0 diagnostics):
new Intl.DateTimeFormat();
new Intl.DateTimeFormat(undefined);
new Intl.DateTimeFormat(intl.locale);
new Intl.NumberFormat(useIntl().locale);
new Intl.Collator(dynamicLocale);
new Intl.ListFormat(dynamicLocales);
new Intl.PluralRules(mutableLocales);
new Intl.DateTimeFormat([intl.locale, "en-US"]);
new Intl.DateTimeFormat([]);
new Intl.DateTimeFormat(anyVal);
new Intl.DateTimeFormat(unknownVal as any);
Intl.getCanonicalLocales(dynamicLocale);
new Intl.Collator(enumLocale);
new Intl.DisplayNames(literalUnion, { type: "region" });

str.localeCompare("other");
str.localeCompare("other", undefined);
str.localeCompare("other", intl.locale);
str.toLocaleLowerCase();
str.toLocaleLowerCase(undefined);
str.toLocaleLowerCase(intl.locale);
str.toLocaleUpperCase(dynamicLocales);

const custom = new CustomText();
custom.localeCompare("other", "en-US");
custom.toLocaleLowerCase("tr-TR");
custom.toLocaleUpperCase("en-US");

const plainObj = {
  localeCompare: (_other: string, _loc?: string) => 0,
  toLocaleLowerCase: (_loc?: string) => "",
  toLocaleUpperCase: (_loc?: string) => "",
};
plainObj.localeCompare("b", "en-US");
plainObj.toLocaleLowerCase("tr-TR");
plainObj.toLocaleUpperCase("tr-TR");

strOrCustom.toLocaleLowerCase("tr-TR");
anyVal.toLocaleUpperCase("en-US");

// Suppressed via inline directive:
// formatjs-disable-next-line no-hardcoded-locale
new Intl.DateTimeFormat("en-US");
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.no_hardcoded_locale = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.ts", &cfg);
        assert_eq!(diags.len(), 19, "diagnostics: {diags:#?}");
        for diag in &diags {
            assert_eq!(diag.rule, "no-hardcoded-locale");
            assert!(
                diag.message.contains("intl.locale"),
                "expected intl.locale recommendation in: {}",
                diag.message
            );
        }

        // Verify rule is opt-in (off by default in recommended and strict presets).
        let rec_diags = lint_project_file(&dir, &project, "app.ts", &LintConfig::recommended());
        assert!(
            !rec_diags.iter().any(|d| d.rule == "no-hardcoded-locale"),
            "recommended should not enable no-hardcoded-locale"
        );
        let strict_diags = lint_project_file(&dir, &project, "app.ts", &LintConfig::strict());
        assert!(
            !strict_diags.iter().any(|d| d.rule == "no-hardcoded-locale"),
            "strict should not enable no-hardcoded-locale"
        );
    }

    fn hardcoded_locale_lines(source: &str) -> Vec<usize> {
        let (dir, project) = create_ts_project(&[("app.ts", source)]);
        let mut cfg = LintConfig::default();
        cfg.rules.no_hardcoded_locale = RuleEntry::error();
        lint_project_file(&dir, &project, "app.ts", &cfg)
            .iter()
            .map(|d| source[..d.start as usize].matches('\n').count() + 1)
            .collect()
    }

    /// Lines of `source` ending in `// error`, which mark where diagnostics are expected.
    fn expected_error_lines(source: &str) -> Vec<usize> {
        source
            .lines()
            .enumerate()
            .filter(|(_, line)| line.ends_with("// error"))
            .map(|(i, _)| i + 1)
            .collect()
    }

    #[test]
    fn no_hardcoded_locale_checks_number_date_and_bigint_formatting() {
        let source = r#"
const LOCALE = "en-US";
const LOCALES = ["en-US", "en"] as const;
declare const locale: string;
declare const num: number;
declare const big: bigint;
declare const date: Date;
declare const maybeDate: Date | null | undefined;
declare const numOrBig: number | bigint;
declare const dateOrNum: Date | number;
declare const numOrString: number | string;
declare const anyVal: any;
class Money {
  toLocaleString(_locales?: string): string { return ""; }
  toLocaleDateString(_locales?: string): string { return ""; }
}
declare const money: Money;
declare const numOrMoney: number | Money;
function generic<T extends number>(value: T) {
  return value.toLocaleString("en-US"); // error
}

num.toLocaleString("en-US"); // error
num.toLocaleString(["en-US", "en"], { maximumFractionDigits: 2 }); // error
num.toLocaleString(LOCALE); // error
num["toLocaleString"](LOCALES); // error
(123).toLocaleString("en-US"); // error
big.toLocaleString("de-DE"); // error
10n.toLocaleString("de-DE"); // error
numOrBig.toLocaleString("en-US"); // error
dateOrNum.toLocaleString("en-US"); // error
date.toLocaleString("en-US"); // error
date.toLocaleDateString("ja-JP", { month: "long" }); // error
date.toLocaleTimeString(`fr-FR`); // error
maybeDate?.toLocaleDateString("en-US"); // error
new Date().toLocaleDateString("ja-JP"); // error

num.toLocaleString();
num.toLocaleString(undefined, { maximumFractionDigits: 2 });
num.toLocaleString(locale);
num.toLocaleString([locale, "en-US"]);
date.toLocaleDateString(locale);
date.toLocaleTimeString([], { hour: "numeric" });
num.toFixed(2);
money.toLocaleString("en-US");
money.toLocaleDateString("en-US");
numOrMoney.toLocaleString("en-US");
numOrString.toLocaleString("en-US");
anyVal.toLocaleString("en-US");
// formatjs-disable-next-line no-hardcoded-locale
num.toLocaleString("en-US");
"#;
        assert_eq!(hardcoded_locale_lines(source), expected_error_lines(source));
    }

    #[test]
    fn no_hardcoded_locale_allows_unions_of_multiple_locales() {
        let source = r#"
type Locale = "en" | "fr" | "de";
enum LocaleEnum { En = "en", Fr = "fr" }
const EN = ["en"] as const;
const JA = ["ja"] as const;
declare const num: number;
declare const str: string;
declare const enumLocale: LocaleEnum;
declare const localeList: readonly Locale[];
declare const localeTuple: readonly [Locale, "en"];
declare const eitherTuple: typeof EN | typeof JA;
declare const single: "en";
declare const maybeSingle: "en" | undefined;
declare const singleList: "en"[];

function format(inline: "en" | "ja", alias: Locale, optional?: Locale) {
  new Intl.NumberFormat(inline);
  new Intl.DateTimeFormat(alias);
  new Intl.DateTimeFormat(optional);
  new Intl.Collator([alias]);
  str.localeCompare("b", alias);
  num.toLocaleString(inline);
  new Date().toLocaleDateString(alias);
}
function generic<T extends Locale>(locale: T) {
  return new Intl.NumberFormat(locale);
}
new Intl.NumberFormat(enumLocale);
new Intl.NumberFormat(localeList);
new Intl.NumberFormat(localeTuple);
new Intl.NumberFormat(eitherTuple);
new Intl.NumberFormat(LOCALES_BY_REGION.us as Locale);
declare const LOCALES_BY_REGION: Record<string, string>;

new Intl.NumberFormat(LocaleEnum.En); // error
new Intl.NumberFormat(EN); // error
new Intl.NumberFormat(["en", "fr"]); // error
new Intl.NumberFormat(single); // error
new Intl.NumberFormat(maybeSingle); // error
new Intl.NumberFormat(singleList); // error
"#;
        assert_eq!(hardcoded_locale_lines(source), expected_error_lines(source));
    }

    #[test]
    fn no_native_locale_format_still_ignores_bigint() {
        let (dir, project) = create_ts_project(&[(
            "app.ts",
            "declare const big: bigint;\ndeclare const either: number | bigint;\nbig.toLocaleString();\neither.toLocaleString();\n",
        )]);
        let mut cfg = LintConfig::default();
        cfg.rules.no_native_locale_format = RuleEntry::error();
        let diags = lint_project_file(&dir, &project, "app.ts", &cfg);
        assert!(diags.is_empty(), "diagnostics: {diags:#?}");
    }

    #[test]
    fn no_unlocalized_sort_checks_string_arrays_and_naive_comparators() {
        let (dir, project) = create_ts_project(&[
            (
                "types.ts",
                r#"
export class CustomCollection {
  sort(_cmp?: (a: string, b: string) => number): this { return this; }
  toSorted(_cmp?: (a: string, b: string) => number): CustomCollection { return this; }
}
export const importedNames: string[] = ["b", "a"];
export const readonlyNames: readonly string[] = ["b", "a"];
export const literalTuple = ["b", "a"] as const;
"#,
            ),
            (
                "app.ts",
                r#"
import { CustomCollection, importedNames, readonlyNames, literalTuple } from "./types";

declare const intl: { locale: string };
declare const arrGeneric: Array<string>;
declare const readonlyGeneric: ReadonlyArray<string>;
declare const strTuple: [string, string];
declare const literalArr: ("alpha" | "beta")[];
declare const maybeNames: string[] | undefined;
declare const nums: number[];
declare const objs: { name: string }[];
declare const anyArr: any[];
declare const unknownArr: unknown[];
declare const mixedArr: (string | number)[];
declare const priority: Record<string, number>;

function sortGeneric<T extends string[]>(items: T) {
  return items.sort();
}

// Positive cases (14 diagnostics total including sortGeneric above):
importedNames.sort();
importedNames.toSorted();
readonlyNames.toSorted();
arrGeneric.sort();
readonlyGeneric.toSorted();
strTuple.sort();
literalTuple.toSorted();
literalArr.sort();
maybeNames?.sort();
importedNames.sort(undefined);
importedNames.sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
importedNames.toSorted((a, b) => (a >= b ? 1 : -1));
importedNames.sort(function (a, b) {
  if (a < b) return -1;
  if (a > b) return 1;
  return 0;
});
importedNames.sort((a, b) => (a.toLowerCase() < b.toLowerCase() ? -1 : 1));

// Negative cases (must produce 0 diagnostics):
const collator = new Intl.Collator(intl.locale);
importedNames.sort(collator.compare);
importedNames.toSorted(new Intl.Collator(intl.locale).compare);
importedNames.sort((a, b) => a.localeCompare(b, intl.locale));
importedNames.sort((a, b) => a.length - b.length);
importedNames.sort((a, b) => (a.length < b.length ? -1 : a.length > b.length ? 1 : 0));
importedNames.sort((a, b) => (priority[a] < priority[b] ? -1 : 1));

nums.sort();
nums.sort((a, b) => (a < b ? -1 : 1));
objs.sort();
objs.sort((a, b) => (a.name < b.name ? -1 : 1));
anyArr.sort();
unknownArr.sort();
mixedArr.sort();

const custom = new CustomCollection();
custom.sort();
custom.toSorted();

// Suppressed via inline directive:
// formatjs-disable-next-line no-unlocalized-sort
importedNames.sort();
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.no_unlocalized_sort = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.ts", &cfg);
        assert_eq!(diags.len(), 15, "diagnostics: {diags:#?}");
        for diag in &diags {
            assert_eq!(diag.rule, "no-unlocalized-sort");
            assert!(
                diag.message.contains("Intl.Collator") && diag.message.contains("localeCompare"),
                "expected Intl.Collator / localeCompare recommendation in: {}",
                diag.message
            );
        }

        // Verify rule is opt-in (off by default in recommended and strict presets).
        let rec_diags = lint_project_file(&dir, &project, "app.ts", &LintConfig::recommended());
        assert!(
            !rec_diags.iter().any(|d| d.rule == "no-unlocalized-sort"),
            "recommended should not enable no-unlocalized-sort"
        );
        let strict_diags = lint_project_file(&dir, &project, "app.ts", &LintConfig::strict());
        assert!(
            !strict_diags.iter().any(|d| d.rule == "no-unlocalized-sort"),
            "strict should not enable no-unlocalized-sort"
        );
    }

    #[test]
    fn enforce_message_types_select_non_string_and_literal_unions() {
        let (dir, project) = create_ts_project(&[(
            "app.tsx",
            r#"
declare const intl: { formatMessage: (d: any, v?: any) => string };
declare function FormattedMessage(props: any): any;

enum StrRole {
  Admin = "admin",
  User = "user",
}
enum StrRoleWithGuest {
  Admin = "admin",
  Guest = "guest",
}
enum NumRole {
  Admin = 0,
  User = 1,
}
type BrandedString = string & { readonly __brand: "role" };

declare const numVal: number;
declare const boolVal: boolean;
declare const dateVal: Date;
declare const objVal: { role: string };
declare const fnVal: () => string;
declare const mixedUnion: "admin" | number;
declare const nullableRole: "admin" | undefined;
declare const numEnumVal: NumRole;

declare const validUnion: "admin" | "user";
declare const invalidUnion: "admin" | "guest";
declare const multiInvalidUnion: "guest" | "owner";
declare const strEnumValid: StrRole;
declare const strEnumInvalid: StrRoleWithGuest;
declare const dynamicStr: string;
declare const brandedStr: BrandedString;
declare const anyVal: any;
declare const unknownVal: unknown;
declare const invalidValsVar: { role: "admin" | "guest" };
declare const spreadBadRole: { role: "admni" };
declare const spreadNumRole: { role: number };

const typoConst = "admni";
const validConst = "admin";

// --- 1. Non-string types for select (with `other` present) must all be flagged (9) ---
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: numVal });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: boolVal });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: dateVal });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: objVal });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: fnVal });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: mixedUnion });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: nullableRole });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: numEnumVal });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { ...spreadNumRole });

// --- 2. Unmatched finite string literals when `other` is MISSING must be flagged (8) ---
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: "admni" });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: typoConst });
{
  const role = "admni";
  intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role });
}
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: invalidUnion });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: multiInvalidUnion });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: strEnumInvalid });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, invalidValsVar);
<FormattedMessage defaultMessage="{role, select, admin {A} user {U}}" values={{ ...spreadBadRole }} />;

// --- 3. Valid cases (must produce 0 diagnostics) ---
// Valid literals / unions / enums / dynamic string / branded string / any / unknown without `other`
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: "admin" });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: validConst });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: validUnion });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: strEnumValid });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: dynamicStr });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: brandedStr });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: anyVal });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role: unknownVal });

// Control-flow narrowing on shorthand property
function narrowed(role: "admin" | "guest") {
  if (role === "admin") {
    intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U}}" }, { role });
  }
}

// When `other` IS present, unmatched string literals must NOT false-positive
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: "admni" });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: typoConst });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: invalidUnion });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, { role: strEnumInvalid });
intl.formatMessage({ defaultMessage: "{role, select, admin {A} user {U} other {O}}" }, invalidValsVar);
"#,
        )]);

        let cfg = message_types_config();
        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert_eq!(diags.len(), 17, "diagnostics: {diags:#?}");

        let non_string_diags: Vec<_> = diags
            .iter()
            .filter(|d| d.message.contains("must be a string"))
            .collect();
        assert_eq!(
            non_string_diags.len(),
            9,
            "non-string: {non_string_diags:#?}"
        );

        let unmatched_diags: Vec<_> = diags
            .iter()
            .filter(|d| {
                d.message.contains("select placeholder \"role\"")
                    && d.message.contains("match any case")
            })
            .collect();
        assert_eq!(unmatched_diags.len(), 8, "unmatched: {unmatched_diags:#?}");
        assert!(
            unmatched_diags
                .iter()
                .any(|d| d.message.contains("\"guest\", \"owner\"")),
            "expected multi-literal union message in: {unmatched_diags:#?}"
        );

        // Graceful fallback without FileTypeContext: dynamic typed vars must not false-positive
        let source = fs::read_to_string(dir.path().join("app.tsx")).unwrap();
        let fallback_diags = lint_source_with_types(&source, SourceType::tsx(), &cfg, None);
        assert_eq!(fallback_diags.len(), 0, "fallback: {fallback_diags:#?}");
    }

    #[test]
    fn enforce_message_types_rich_text_tag_callbacks() {
        let (dir, project) = create_ts_project(&[
            (
                "helpers.ts",
                r#"
export function formatBold(chunks: unknown): unknown {
  return chunks;
}
export function formatNoArgs(): string {
  return "static";
}
export function formatOptional(chunks?: unknown): unknown {
  return chunks;
}
export function formatRest(...args: unknown[]): unknown {
  return args;
}
export function formatOneRequiredOneOptional(chunks: unknown, extra?: number): unknown {
  return extra ? chunks : null;
}
export function formatOverloaded(chunks: string): string;
export function formatOverloaded(a: string, b: number): string;
export function formatOverloaded(a: string, _b?: number): string {
  return a;
}
export function formatTooManyArgs(a: string, b: number): string {
  return `${a}:${b}`;
}
export const notAFunctionStr: string = "bold";
export const notAFunctionNum: number = 42;
export const notAFunctionBool: boolean = true;
export const notAFunctionDate: Date = new Date();
export const notAFunctionObj: { label: string } = { label: "b" };
export class BoldClass {
  constructor(public chunks: unknown) {}
}
"#,
            ),
            (
                "app.tsx",
                r#"
import {
  formatBold,
  formatNoArgs,
  formatOptional,
  formatRest,
  formatOneRequiredOneOptional,
  formatOverloaded,
  formatTooManyArgs,
  notAFunctionStr,
  notAFunctionNum,
  notAFunctionBool,
  notAFunctionDate,
  notAFunctionObj,
  BoldClass,
} from "./helpers";

declare const intl: { formatMessage: (d: any, v?: any) => string };
declare function FormattedMessage(props: any): any;

interface CallableTag {
  (chunks: unknown): unknown;
}
type TaggedFn = ((chunks: unknown) => unknown) & { displayName: string };

interface Props {
  goodTag: (chunks: unknown) => unknown;
  badTag: string;
  maybeTag: ((chunks: unknown) => unknown) | undefined;
  twoArgTag: (a: string, b: number) => string;
  callableIface: CallableTag;
  taggedFn: TaggedFn;
  genericFn: Function;
  unionGoodFn: ((c: string) => string) | ((c: string) => number);
  anyTag: any;
  unknownTag: unknown;
}

export function Component(props: Props) {
  const badVals: { b: number; link: (a: string, b: number) => string } = {
    b: 1,
    link: formatTooManyArgs,
  };

  // --- Invalid tag values (11) ---
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: notAFunctionStr });
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: notAFunctionNum });
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: notAFunctionBool });
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: notAFunctionDate });
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: notAFunctionObj });
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: BoldClass });
  intl.formatMessage({ defaultMessage: "<link>go</link>" }, { link: props.badTag });
  intl.formatMessage({ defaultMessage: "<link>go</link>" }, { link: props.maybeTag });
  intl.formatMessage({ defaultMessage: "<link>go</link>" }, { link: formatTooManyArgs });
  <FormattedMessage defaultMessage="<b>hi</b> <link>go</link>" values={badVals} />;

  // --- Valid tag values (must produce 0 diagnostics) ---
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: formatBold });
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: formatNoArgs });
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: formatOptional });
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: formatRest });
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: formatOneRequiredOneOptional });
  intl.formatMessage({ defaultMessage: "<b>hi</b>" }, { b: formatOverloaded });
  intl.formatMessage({ defaultMessage: "<link>go</link>" }, { link: props.goodTag });
  intl.formatMessage({ defaultMessage: "<link>go</link>" }, { link: props.callableIface });
  intl.formatMessage({ defaultMessage: "<link>go</link>" }, { link: props.taggedFn });
  intl.formatMessage({ defaultMessage: "<link>go</link>" }, { link: props.genericFn });
  intl.formatMessage({ defaultMessage: "<link>go</link>" }, { link: props.unionGoodFn });
  intl.formatMessage({ defaultMessage: "<link>go</link>" }, { link: props.anyTag });
  intl.formatMessage({ defaultMessage: "<link>go</link>" }, { link: props.unknownTag });
  <FormattedMessage defaultMessage="<b>hi</b>" values={{ b: props.goodTag }} />;
}
"#,
            ),
        ]);

        let cfg = message_types_config();
        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert_eq!(diags.len(), 11, "diagnostics: {diags:#?}");

        let arity_diags: Vec<_> = diags
            .iter()
            .filter(|d| d.message.contains("accepting at most 1 argument"))
            .collect();
        assert_eq!(arity_diags.len(), 2, "arity diagnostics: {arity_diags:#?}");

        let non_fn_diags: Vec<_> = diags
            .iter()
            .filter(|d| d.message.contains("must be a function, got"))
            .collect();
        assert_eq!(
            non_fn_diags.len(),
            9,
            "non-fn diagnostics: {non_fn_diags:#?}"
        );

        // Graceful fallback without FileTypeContext: typed variables/props must not false-positive
        let source = fs::read_to_string(dir.path().join("app.tsx")).unwrap();
        let fallback_diags = lint_source_with_types(&source, SourceType::tsx(), &cfg, None);
        assert_eq!(fallback_diags.len(), 0, "fallback: {fallback_diags:#?}");
    }

    #[test]
    fn enforce_message_types_select_and_tags_cross_file_descriptors() {
        let (dir, project) = create_ts_project(&[
            (
                "messages.ts",
                r#"
declare function defineMessages<T>(msgs: T): T;

export const messages = defineMessages({
  strictRole: {
    id: "role.strict",
    defaultMessage: "{role, select, admin {Admin} user {User}}",
  },
  fallbackRole: {
    id: "role.fallback",
    defaultMessage: "{role, select, admin {Admin} other {Member}}",
  },
  richLink: {
    id: "rich.link",
    defaultMessage: "Read <link>the docs</link>",
  },
});
"#,
            ),
            (
                "app.tsx",
                r#"
import { messages } from "./messages";
declare const intl: { formatMessage: (d: any, v?: any) => string };
declare function FormattedMessage(props: any): any;

declare const badRoleUnion: "admin" | "guest";
declare const goodRoleUnion: "admin" | "user";
declare const badLinkVal: { href: string };
declare const goodLinkVal: (chunks: unknown) => unknown;

// Invalid (4)
intl.formatMessage(messages.strictRole, { role: badRoleUnion });
intl.formatMessage(messages.fallbackRole, { role: 123 });
intl.formatMessage(messages.richLink, { link: badLinkVal });
<FormattedMessage {...messages.richLink} values={{ link: badLinkVal }} />;

// Valid (0)
intl.formatMessage(messages.strictRole, { role: goodRoleUnion });
intl.formatMessage(messages.fallbackRole, { role: badRoleUnion });
intl.formatMessage(messages.richLink, { link: goodLinkVal });
<FormattedMessage {...messages.richLink} values={{ link: goodLinkVal }} />;
"#,
            ),
        ]);

        let cfg = message_types_config();
        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert_eq!(diags.len(), 4, "diagnostics: {diags:#?}");
        assert!(diags.iter().any(|d| {
            d.message
                .contains("Value \"guest\" for select placeholder \"role\"")
        }));
        assert!(diags.iter().any(|d| {
            d.message
                .contains("placeholder \"role\" must be a string, got number")
        }));
        assert_eq!(
            diags
                .iter()
                .filter(|d| d
                    .message
                    .contains("tag placeholder \"link\" must be a function"))
                .count(),
            2
        );
    }

    #[test]
    fn no_manual_plural_checks_number_comparisons_and_guards_false_positives() {
        let (dir, project) = create_ts_project(&[
            (
                "types.ts",
                r#"
export enum StatusCode {
  Inactive = 0,
  Active = 1,
  Pending = 2,
}
export const importedCount: number = 3;
"#,
            ),
            (
                "app.tsx",
                r#"
import { StatusCode, importedCount } from "./types";

declare const count: number;
declare const n: number;
declare const items: string[];
declare const maybeCount: number | undefined;
declare const literalNumUnion: 0 | 1 | 2;
declare const flag: boolean;
declare const strVal: string;
declare const status: StatusCode;
declare const anyVal: any;
declare const unknownVal: unknown;
declare const mixedVal: number | string;
declare const bigVal: bigint;
declare function getLabel(): string;

function genericCount<T extends number>(x: T) {
  return x === 1 ? "item" : "items";
}

// Positive cases (14 diagnostics total including genericCount above):
const p1 = count === 1 ? "item" : "items";
const p2 = count !== 1 ? "files" : "file";
const p3 = count > 1 ? `${count} items` : `${count} item`;
const p4 = `${count} item${count === 1 ? "" : "s"}`;
const p5 = `Found ${n} ${n === 1 ? "result" : "results"}`;
const p6 = count == 1 ? "entry" : "entries";
const p7 = count != 1 ? "categories" : "category";
const p8 = count <= 1 ? "person" : "people";
const p9 = count < 2 ? "1 box" : `${count} boxes`;
const p10 = 1 === importedCount ? "child" : "children";
const p11 = items.length === 1 ? "" : "es";
const p12 = maybeCount === 0 ? "No items" : `${maybeCount} items`;
const p13 = `There ${literalNumUnion === 1 ? "is" : "are"} ${literalNumUnion} items`;

// Negative cases: non-number tested expressions (must produce 0 diagnostics):
const n1 = (flag as boolean) == (1 as any) ? "item" : "items";
const n2 = (strVal as any) === 1 ? "item" : "items";
const n3 = status === 1 ? "item" : "items";
const n4 = anyVal === 1 ? "item" : "items";
const n5 = unknownVal === 1 ? "item" : "items";
const n6 = mixedVal === 1 ? "item" : "items";
const n7 = bigVal == (1 as any) ? "item" : "items";

// Negative cases: non-string branches (must produce 0 diagnostics):
const n8 = count === 1 ? 10 : 20;
const n9 = count === 1 ? <span>item</span> : <span>items</span>;
const n10 = count === 1 ? getLabel() : "items";
const n11 = count === 1 ? strVal : "items";

// Negative cases: unrelated non-plural strings (must produce 0 diagnostics):
const n12 = count === 1 ? "active" : "inactive";
const n13 = count === 1 ? "enabled" : "disabled";
const n14 = count === 0 ? "ok" : "error";
const n15 = count === 1 ? "first" : "other";
const n16 = count === 1 ? "" : "extra";
const n17 = count === 1 ? "is" : "are";
const n18 = count > 5 ? "item" : "items";

// Suppressed via inline directive:
// formatjs-disable-next-line no-manual-plural
const s1 = count === 1 ? "item" : "items";

export { genericCount, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, n1, n2, n3, n4, n5, n6, n7, n8, n9, n10, n11, n12, n13, n14, n15, n16, n17, n18, s1 };
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.no_manual_plural = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert_eq!(diags.len(), 14, "diagnostics: {diags:#?}");
        for diag in &diags {
            assert_eq!(diag.rule, "no-manual-plural");
            assert!(
                diag.message.contains("plural"),
                "expected ICU plural recommendation in: {}",
                diag.message
            );
        }

        // Verify rule is opt-in (off by default in recommended and strict presets).
        let rec_diags = lint_project_file(&dir, &project, "app.tsx", &LintConfig::recommended());
        assert!(
            !rec_diags.iter().any(|d| d.rule == "no-manual-plural"),
            "recommended should not enable no-manual-plural"
        );
        let strict_diags = lint_project_file(&dir, &project, "app.tsx", &LintConfig::strict());
        assert!(
            !strict_diags.iter().any(|d| d.rule == "no-manual-plural"),
            "strict should not enable no-manual-plural"
        );
    }

    #[test]
    fn no_hardcoded_currency_checks_numeric_interpolations_in_templates_binary_and_jsx() {
        let (dir, project) = create_ts_project(&[
            (
                "types.ts",
                r#"
export enum Tier {
  Basic = 1,
  Pro = 2,
}
export const importedPrice: number = 19.99;
export const importedCents: bigint = 1999n;
"#,
            ),
            (
                "app.tsx",
                r#"
import { Tier, importedPrice, importedCents } from "./types";

declare const price: number;
declare const amount: number;
declare const total: number;
declare const bigAmount: bigint;
declare const numOrBigInt: number | bigint;
declare const maybePrice: number | undefined;
declare const strVar: string;
declare const anyVal: any;
declare const unknownVal: unknown;
declare const objVal: { amount: number };
declare const mixedVal: number | string;
declare const tier: Tier;
declare function sql(strings: TemplateStringsArray, ...values: unknown[]): string;

function formatGeneric<T extends number>(val: T) {
  return `$${val}`;
}

// Positive cases (18 diagnostics total including formatGeneric above):
const t1 = `$${price}`;
const t2 = `${amount}€`;
const t3 = `£${total}`;
const t4 = `¥${price}`;
const t5 = `₹${price}`;
const t6 = `₩${price}`;
const t7 = `USD ${price}`;
const t8 = `${price} USD`;
const t9 = `Total: $${importedPrice}`;
const t10 = `$${importedCents}`;
const t11 = `$${numOrBigInt}`;
const t12 = `EUR ${maybePrice}`;
const b1 = "$" + price;
const b2 = price + "€";
const b3 = "USD " + bigAmount;
const j1 = <span>${price}</span>;
const j2 = <span>{price}€</span>;
const j3 = <span>{price} USD</span>;

// Negative cases: non-numeric types (must produce 0 diagnostics):
const neg1 = `$${strVar}`;
const neg2 = `${strVar}€`;
const neg3 = `USD ${strVar}`;
const neg4 = `$${anyVal}`;
const neg5 = `$${unknownVal}`;
const neg6 = `$${objVal}`;
const neg7 = `$${mixedVal}`;
const neg8 = `$${tier}`;
const neg9 = "$" + strVar;
const neg10 = strVar + "€";
const neg11 = <span>${strVar}</span>;
const neg12 = <span>{anyVal} USD</span>;
const neg13 = <span>{unknownVal}€</span>;

// Negative cases: non-currency text or tagged template DSL (must produce 0 diagnostics):
const neg14 = `Count: ${price}`;
const neg15 = `${price} items`;
const neg16 = `ALL ${price}`;
const neg17 = `TOP ${price}`;
const neg18 = sql`SELECT * FROM items WHERE price > $${price}`;
const neg19 = <span>{price} items</span>;

// Suppressed via inline directive:
// formatjs-disable-next-line no-hardcoded-currency
const sup1 = `$${price}`;

export { formatGeneric, t1, t2, t3, t4, t5, t6, t7, t8, t9, t10, t11, t12, b1, b2, b3, j1, j2, j3, neg1, neg2, neg3, neg4, neg5, neg6, neg7, neg8, neg9, neg10, neg11, neg12, neg13, neg14, neg15, neg16, neg17, neg18, neg19, sup1 };
"#,
            ),
        ]);

        let mut cfg = LintConfig::default();
        cfg.rules.no_hardcoded_currency = RuleEntry::error();

        let diags = lint_project_file(&dir, &project, "app.tsx", &cfg);
        assert_eq!(diags.len(), 19, "diagnostics: {diags:#?}");
        for diag in &diags {
            assert_eq!(diag.rule, "no-hardcoded-currency");
            assert!(
                diag.message.contains("intl.formatNumber")
                    && diag.message.contains("FormattedNumber"),
                "expected formatNumber / FormattedNumber recommendation in: {}",
                diag.message
            );
        }

        // Verify rule is opt-in (off by default in recommended and strict presets).
        let rec_diags = lint_project_file(&dir, &project, "app.tsx", &LintConfig::recommended());
        assert!(
            !rec_diags.iter().any(|d| d.rule == "no-hardcoded-currency"),
            "recommended should not enable no-hardcoded-currency"
        );
        let strict_diags = lint_project_file(&dir, &project, "app.tsx", &LintConfig::strict());
        assert!(
            !strict_diags
                .iter()
                .any(|d| d.rule == "no-hardcoded-currency"),
            "strict should not enable no-hardcoded-currency"
        );
    }
}
