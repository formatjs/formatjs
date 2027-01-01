use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use formatjs_cli::compile::{self as cli_compile, PseudoLocale};
use formatjs_cli::compile_folder as cli_compile_folder;
use formatjs_cli::extract as cli_extract;
use formatjs_cli::formatters::Formatter;
use formatjs_cli::id_generator::IdGenerator;
use formatjs_cli::transform as cli_transform;
use formatjs_cli::verify as cli_verify;
use napi::Error;
use napi::bindgen_prelude::{FnArgs, Function};
use napi_derive::napi;

#[napi(object)]
pub struct CompileOptions {
    pub format: Option<String>,
    pub ast: Option<bool>,
    pub skip_errors: Option<bool>,
    pub pseudo_locale: Option<String>,
    pub ignore_tag: Option<bool>,
    pub follow_links: Option<bool>,
    pub source_catalog: Option<String>,
}

#[napi(object)]
pub struct CompileMessage {
    pub id: String,
    pub message: String,
    pub source_file: String,
}

#[napi(object)]
#[derive(Default)]
pub struct ExtractOptions {
    pub format: Option<String>,
    pub in_file: Option<String>,
    pub id_interpolation_pattern: Option<String>,
    pub extract_source_location: Option<bool>,
    pub additional_component_names: Option<Vec<String>>,
    pub additional_function_names: Option<Vec<String>>,
    pub ignore: Option<Vec<String>>,
    pub throws: Option<bool>,
    pub pragma: Option<String>,
    pub preserve_whitespace: Option<bool>,
    pub flatten: Option<bool>,
    pub follow_links: Option<bool>,
}

#[napi(object)]
pub struct ExtractSourceInput {
    pub filename: String,
    pub source: String,
}

#[napi(object)]
#[derive(Default)]
pub struct VerifyOptions {
    pub source_locale: Option<String>,
    pub ignore: Option<Vec<String>>,
    pub missing_keys: Option<bool>,
    pub extra_keys: Option<bool>,
    pub structural_equality: Option<bool>,
    pub follow_links: Option<bool>,
    pub message_syntax: Option<String>,
}

#[napi]
pub fn verify(translation_files: Vec<String>, opts: Option<VerifyOptions>) -> napi::Result<String> {
    let opts = opts.unwrap_or_default();
    let files = translation_files
        .into_iter()
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let ignore = opts.ignore.unwrap_or_default();
    let syntax = parse_message_syntax(opts.message_syntax)?;
    let report = cli_verify::verify_files_with_syntax(
        &files,
        opts.source_locale.as_deref(),
        &ignore,
        opts.missing_keys.unwrap_or(false),
        opts.extra_keys.unwrap_or(false),
        opts.structural_equality.unwrap_or(false),
        opts.follow_links.unwrap_or(true),
        syntax,
    )
    .map_err(|error| Error::from_reason(format!("{error:#}")))?;
    serde_json::to_string(&report).map_err(to_napi_error)
}

#[napi]
pub fn verify_icu(
    catalogs_json: String,
    source_locale: String,
    missing_keys: bool,
    extra_keys: bool,
    structural_equality: bool,
) -> napi::Result<String> {
    let catalogs: HashMap<String, serde_json::Value> =
        serde_json::from_str(&catalogs_json).map_err(to_napi_error)?;
    let report = cli_verify::verify_icu_catalogs(
        &catalogs,
        &source_locale,
        missing_keys,
        extra_keys,
        structural_equality,
    )
    .map_err(|error| Error::from_reason(format!("{error:#}")))?;
    serde_json::to_string(&report).map_err(to_napi_error)
}

#[napi]
pub fn verify_java_printf(catalogs_json: String, source_locale: String) -> napi::Result<String> {
    let catalogs = serde_json::from_str(&catalogs_json).map_err(to_napi_error)?;
    let issues = formatjs_cli::java_printf::verify_catalogs(&catalogs, &source_locale)
        .map_err(|error| Error::from_reason(format!("{error:#}")))?;
    serde_json::to_string(&issues).map_err(to_napi_error)
}

#[napi(object)]
pub struct AppleResourceInput {
    pub filename: String,
    pub content: napi::bindgen_prelude::Buffer,
}

#[napi]
pub fn verify_apple_resources(
    resources: Vec<AppleResourceInput>,
    source_locale: Option<String>,
    missing_keys: bool,
    extra_keys: bool,
    structural_equality: bool,
) -> napi::Result<String> {
    let files = resources
        .into_iter()
        .map(|resource| {
            (
                std::path::PathBuf::from(resource.filename),
                resource.content.to_vec(),
            )
        })
        .collect();
    let issues = formatjs_cli::apple_resources::verify_resources(
        &files,
        source_locale.as_deref(),
        formatjs_cli::apple_resources::VerificationOptions {
            missing_keys,
            extra_keys,
            structural_equality,
        },
    )
    .map_err(|error| Error::from_reason(format!("{error:#}")))?;
    serde_json::to_string(&issues).map_err(to_napi_error)
}

#[napi(object)]
pub struct AndroidResourceInput {
    pub filename: String,
    pub content: napi::bindgen_prelude::Buffer,
}

#[napi]
pub fn verify_android_resources(
    resources: Vec<AndroidResourceInput>,
    source_locale: Option<String>,
    missing_keys: bool,
    extra_keys: bool,
    structural_equality: bool,
) -> napi::Result<String> {
    let files = resources
        .into_iter()
        .map(|resource| {
            (
                std::path::PathBuf::from(resource.filename),
                resource.content.to_vec(),
            )
        })
        .collect();
    let issues = formatjs_cli::android_resources::verify_resources(
        &files,
        source_locale.as_deref().ok_or_else(|| {
            Error::from_reason("--source-locale is required for Android verification")
        })?,
        formatjs_cli::android_resources::VerificationOptions {
            missing_keys,
            extra_keys,
            structural_equality,
        },
    )
    .map_err(|error| Error::from_reason(format!("{error:#}")))?;
    serde_json::to_string(&issues).map_err(to_napi_error)
}

#[napi]
pub fn verify_xcstrings(
    catalogs_json: String,
    source_locale: Option<String>,
    missing_keys: bool,
    structural_equality: bool,
) -> napi::Result<String> {
    let catalogs = serde_json::from_str(&catalogs_json).map_err(to_napi_error)?;
    let issues = formatjs_cli::xcstrings::verify_catalogs(
        &catalogs,
        source_locale.as_deref(),
        formatjs_cli::xcstrings::VerificationOptions {
            missing_keys,
            structural_equality,
        },
    )
    .map_err(|error| Error::from_reason(format!("{error:#}")))?;
    serde_json::to_string(&issues).map_err(to_napi_error)
}

#[napi]
pub fn supported_builtin_formatters() -> Vec<String> {
    [
        Formatter::Default,
        Formatter::Simple,
        Formatter::Transifex,
        Formatter::Smartling,
        Formatter::Lokalise,
        Formatter::Crowdin,
    ]
    .into_iter()
    .map(|formatter| formatter.as_str().to_string())
    .collect()
}

#[napi]
pub fn compile(
    translation_files: Vec<String>,
    opts: Option<CompileOptions>,
) -> napi::Result<String> {
    let opts = opts.unwrap_or_default();
    let files = translation_files
        .into_iter()
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let source_catalog = load_source_catalog(opts.source_catalog)?;

    cli_compile::compile_to_string(
        &files,
        parse_formatter(opts.format)?,
        opts.ast.unwrap_or(false),
        opts.skip_errors.unwrap_or(false),
        parse_pseudo_locale(opts.pseudo_locale)?,
        opts.ignore_tag.unwrap_or(false),
        opts.follow_links.unwrap_or(true),
        source_catalog.as_ref(),
    )
    .map_err(to_napi_error)
}

#[napi]
pub fn compile_folder(
    files: Vec<String>,
    out_folder: String,
    opts: Option<CompileOptions>,
) -> napi::Result<()> {
    let opts = opts.unwrap_or_default();
    let files = files.into_iter().map(PathBuf::from).collect::<Vec<_>>();
    let out_folder = PathBuf::from(out_folder);
    let source_catalog = load_source_catalog(opts.source_catalog)?;

    cli_compile_folder::compile_files_to_folder(
        &files,
        &out_folder,
        parse_formatter(opts.format)?,
        opts.ast.unwrap_or(false),
        opts.skip_errors.unwrap_or(false),
        parse_pseudo_locale(opts.pseudo_locale)?,
        opts.ignore_tag.unwrap_or(false),
        opts.follow_links.unwrap_or(true),
        source_catalog.as_ref(),
    )
    .map_err(to_napi_error)
}

#[napi]
pub fn compile_messages(
    messages: Vec<CompileMessage>,
    opts: Option<CompileOptions>,
) -> napi::Result<String> {
    let opts = opts.unwrap_or_default();
    let mut compiled_messages: cli_compile::CompiledInputMessages = BTreeMap::new();

    for message in messages {
        if let Some((existing, existing_file)) = compiled_messages.get(&message.id) {
            if existing != &message.message {
                return Err(Error::from_reason(format!(
                    "Conflicting ID \"{}\" with different translation found in these 2 files:\n  {}\n  {}",
                    message.id,
                    existing_file.display(),
                    message.source_file
                )));
            }
        }
        compiled_messages.insert(
            message.id,
            (message.message, PathBuf::from(message.source_file)),
        );
    }

    if compiled_messages.is_empty() {
        eprintln!("Warning: No messages found in translation files");
    }

    cli_compile::compile_messages_to_string(
        compiled_messages,
        opts.ast.unwrap_or(false),
        opts.skip_errors.unwrap_or(false),
        parse_pseudo_locale(opts.pseudo_locale)?,
        opts.ignore_tag.unwrap_or(false),
    )
    .map_err(to_napi_error)
}

#[napi]
pub fn extract(files: Vec<String>, opts: Option<ExtractOptions>) -> napi::Result<String> {
    let opts = opts.unwrap_or_default();
    let files = files.into_iter().map(PathBuf::from).collect::<Vec<_>>();
    let in_file = opts.in_file.map(PathBuf::from);
    let additional_component_names = opts.additional_component_names.unwrap_or_default();
    let additional_function_names = opts.additional_function_names.unwrap_or_default();
    let ignore = opts.ignore.unwrap_or_default();
    let id_interpolation_pattern = opts
        .id_interpolation_pattern
        .as_deref()
        .unwrap_or("[sha512:contenthash:base64:6]");

    cli_extract::extract_to_string(
        &files,
        parse_formatter(opts.format)?,
        in_file.as_ref(),
        id_interpolation_pattern,
        opts.extract_source_location.unwrap_or(false),
        &additional_component_names,
        &additional_function_names,
        &ignore,
        opts.throws.unwrap_or(false),
        opts.pragma.as_deref(),
        opts.preserve_whitespace.unwrap_or(false),
        opts.flatten.unwrap_or(false),
        opts.follow_links.unwrap_or(true),
    )
    .map_err(to_napi_error)
}

#[napi]
pub fn extract_sources(
    sources: Vec<ExtractSourceInput>,
    opts: Option<ExtractOptions>,
    generate_ids: Option<bool>,
) -> napi::Result<String> {
    let opts = opts.unwrap_or_default();
    let additional_component_names = opts.additional_component_names.unwrap_or_default();
    let additional_function_names = opts.additional_function_names.unwrap_or_default();
    let sources = sources
        .into_iter()
        .map(|source| cli_extract::ExtractSourceInput {
            filename: source.filename,
            source: source.source,
        })
        .collect::<Vec<_>>();
    let id_interpolation_pattern = generate_ids.unwrap_or(true).then(|| {
        opts.id_interpolation_pattern
            .as_deref()
            .unwrap_or("[sha1:contenthash:base64:6]")
    });

    let result = cli_extract::extract_sources(
        &sources,
        id_interpolation_pattern,
        opts.extract_source_location.unwrap_or(false),
        &additional_component_names,
        &additional_function_names,
        opts.throws.unwrap_or(false),
        opts.pragma.as_deref(),
        opts.preserve_whitespace.unwrap_or(false),
        opts.flatten.unwrap_or(false),
    )
    .map_err(to_napi_error)?;

    serde_json::to_string(&result).map_err(to_napi_error)
}

#[napi]
pub fn extract_sources_to_string(
    sources: Vec<ExtractSourceInput>,
    opts: Option<ExtractOptions>,
) -> napi::Result<String> {
    let opts = opts.unwrap_or_default();
    let additional_component_names = opts.additional_component_names.unwrap_or_default();
    let additional_function_names = opts.additional_function_names.unwrap_or_default();
    let sources = sources
        .into_iter()
        .map(|source| cli_extract::ExtractSourceInput {
            filename: source.filename,
            source: source.source,
        })
        .collect::<Vec<_>>();
    let id_interpolation_pattern = opts
        .id_interpolation_pattern
        .as_deref()
        .unwrap_or("[sha1:contenthash:base64:6]");

    cli_extract::extract_sources_to_string(
        &sources,
        parse_formatter(opts.format)?,
        id_interpolation_pattern,
        opts.extract_source_location.unwrap_or(false),
        &additional_component_names,
        &additional_function_names,
        opts.throws.unwrap_or(false),
        opts.pragma.as_deref(),
        opts.preserve_whitespace.unwrap_or(false),
        opts.flatten.unwrap_or(false),
    )
    .map_err(to_napi_error)
}

#[napi]
pub fn format_messages(messages_json: String, format: Option<String>) -> napi::Result<String> {
    let messages: BTreeMap<String, formatjs_cli::extractor::MessageDescriptor> =
        serde_json::from_str(&messages_json).map_err(to_napi_error)?;
    cli_extract::format_extracted_messages(&messages, parse_formatter(format)?)
        .map_err(to_napi_error)
}

#[napi]
pub fn generate_id(
    pattern: String,
    default_message: Option<String>,
    description_json: Option<String>,
    filename: Option<String>,
) -> napi::Result<String> {
    let description = description_json
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(to_napi_error)?;
    IdGenerator::new(&pattern)
        .and_then(|generator| {
            generator.generate(
                default_message.as_deref(),
                &description,
                filename.as_deref().map(std::path::Path::new),
            )
        })
        .map_err(to_napi_error)
}

impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            format: None,
            ast: None,
            skip_errors: None,
            pseudo_locale: None,
            ignore_tag: None,
            follow_links: None,
            source_catalog: None,
        }
    }
}

fn parse_message_syntax(message_syntax: Option<String>) -> napi::Result<cli_verify::MessageSyntax> {
    match message_syntax.as_deref().unwrap_or("icu") {
        "icu" => Ok(cli_verify::MessageSyntax::Icu),
        "java-printf" => Ok(cli_verify::MessageSyntax::JavaPrintf),
        "apple-printf" => Ok(cli_verify::MessageSyntax::ApplePrintf),
        "android" => Ok(cli_verify::MessageSyntax::Android),
        other => Err(Error::from_reason(format!(
            "Unknown message syntax '{other}'. Available syntaxes: icu, java-printf, apple-printf, android"
        ))),
    }
}

fn parse_formatter(format: Option<String>) -> napi::Result<Option<Formatter>> {
    format
        .map(|name| Formatter::from_str(&name).map_err(to_napi_error))
        .transpose()
}

fn load_source_catalog(path: Option<String>) -> napi::Result<Option<cli_compile::SourceCatalog>> {
    path.map(|path| {
        cli_compile::SourceCatalog::load(std::path::Path::new(&path))
            .map_err(|error| Error::from_reason(format!("{error:#}")))
    })
    .transpose()
}

fn parse_pseudo_locale(pseudo_locale: Option<String>) -> napi::Result<Option<PseudoLocale>> {
    pseudo_locale
        .map(|locale| match locale.as_str() {
            "xx-LS" => Ok(PseudoLocale::XxLs),
            "xx-AC" => Ok(PseudoLocale::XxAc),
            "xx-HA" => Ok(PseudoLocale::XxHa),
            "en-XA" => Ok(PseudoLocale::EnXa),
            "en-XB" => Ok(PseudoLocale::EnXb),
            _ => Err(Error::from_reason(format!(
                "Unknown pseudo locale '{}'. Available pseudo locales: xx-LS, xx-AC, xx-HA, en-XA, en-XB",
                locale
            ))),
        })
        .transpose()
}

fn to_napi_error(error: impl std::fmt::Display) -> Error {
    Error::from_reason(error.to_string())
}

#[napi(object)]
pub struct EvaluationSpan {
    pub start: u32,
    pub end: u32,
}

#[napi(object)]
pub struct EvaluatedString {
    pub start: u32,
    pub end: u32,
    pub value: String,
}

#[napi]
pub fn evaluate_strings(
    source: String,
    filename: String,
    spans: Vec<EvaluationSpan>,
) -> napi::Result<Vec<EvaluatedString>> {
    let spans = spans
        .into_iter()
        .map(|span| (span.start, span.end))
        .collect::<Vec<_>>();
    formatjs_cli::static_evaluation::evaluate_strings(&source, &filename, &spans)
        .map(|values| {
            values
                .into_iter()
                .map(|value| EvaluatedString {
                    start: value.start,
                    end: value.end,
                    value: value.value,
                })
                .collect()
        })
        .map_err(to_napi_error)
}

#[napi(object)]
#[derive(Default)]
pub struct TransformOptions {
    pub additional_component_names: Option<Vec<String>>,
    pub additional_function_names: Option<Vec<String>>,
    pub ast: Option<bool>,
    pub flatten: Option<bool>,
    /// Pattern for messages without an ID. Not used with `resolve_id`.
    pub id_interpolation_pattern: Option<String>,
    pub preserve_whitespace: Option<bool>,
    pub remove_default_message: Option<bool>,
    pub source_map: Option<bool>,
}

#[napi(object)]
pub struct TransformResult {
    pub code: String,
    /// Source map v3 `mappings`.
    pub mappings: Option<String>,
}

type ResolveId<'a> =
    Function<'a, FnArgs<(Option<String>, Option<String>, Option<String>)>, Option<String>>;

/// Rewrite the message descriptors in a source file. Returns null when there are none.
///
/// `resolve_id` gets the ID, default message and JSON-encoded description, and returns the new ID.
#[napi]
pub fn transform(
    source: String,
    module_id: String,
    opts: Option<TransformOptions>,
    resolve_id: Option<ResolveId>,
) -> napi::Result<Option<TransformResult>> {
    let opts = opts.unwrap_or_default();
    let options = cli_transform::TransformOptions {
        additional_component_names: opts.additional_component_names.unwrap_or_default(),
        additional_function_names: opts.additional_function_names.unwrap_or_default(),
        remove_default_message: opts.remove_default_message.unwrap_or(false),
        ast: opts.ast.unwrap_or(false),
        preserve_whitespace: opts.preserve_whitespace.unwrap_or(false),
        flatten: opts.flatten.unwrap_or(false),
        source_map: opts.source_map.unwrap_or(false),
    };
    let mut messages =
        cli_transform::collect_messages(&source, &module_id, &options).map_err(to_napi_error)?;
    if let Some(resolve_id) = resolve_id {
        for message in &mut messages {
            let description_json = message
                .description
                .as_ref()
                .map(serde_json::to_string)
                .transpose()
                .map_err(to_napi_error)?;
            message.id = resolve_id.call(FnArgs::from((
                message.id.clone(),
                message.default_message.clone(),
                description_json,
            )))?;
        }
    } else if let Some(pattern) = opts.id_interpolation_pattern {
        cli_transform::generate_ids(&mut messages, &pattern, &module_id).map_err(to_napi_error)?;
    }
    cli_transform::print_messages(&source, &messages, &options)
        .map(|output| {
            output.map(|output| TransformResult {
                code: output.code,
                mappings: output.mappings,
            })
        })
        // JSON, so that JavaScript can rebuild the parser's own error.
        .map_err(|error| {
            Error::new(
                napi::Status::InvalidArg,
                serde_json::json!({
                    "kind": error.kind.to_string(),
                    "location": error.location,
                    "message": error.message,
                }),
            )
        })
}
