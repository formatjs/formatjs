use anyhow::{Result, bail};
use oxc_span::Span;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tsrs_ast::{Node, SourceFile, SymbolFlags};
use tsrs_astnav::{get_start_of_node, get_token_at_position};
use tsrs_checker::{Checker, LiteralValue, Type, TypeFlags};
use tsrs_compiler::{
    CheckerHandle, Context as TsrsContext, Program, ProgramOptions, ProgramRegions,
    free_unshared_program, new_cached_fs_compiler_host, new_program,
};
use tsrs_core::{CompilerOptions, P, Tristate, tspath};
use tsrs_tsoptions::{ParseConfigHost, get_parsed_command_line_of_config_file};
use tsrs_vfs::{FS, bundled, osvfs};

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

    /// Returns the resolved string value if the expression at `span` resolves to a single
    /// non-empty string literal type (e.g. `const TITLE = "Welcome"`), excluding enum literals
    /// and general `string` types.
    pub fn string_literal_type_value(&mut self, span: Span) -> Option<String> {
        let node = self.find_node_at_span(span)?;
        let ty = self.checker.get_type_at_location(node);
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
}
