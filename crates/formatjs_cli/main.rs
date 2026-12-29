use anyhow::Result;
use clap::{Args, Parser, Subcommand, ValueEnum};
use formatjs_cli::{compile, compile_folder, extract, formatters, lint, verify};
use std::path::PathBuf;

#[cfg(not(target_os = "windows"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Parser)]
#[command(name = "formatjs")]
#[command(author, version, about = "FormatJS CLI - Internationalization tooling", long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum FormatterType {
    /// Default formatter: extracts defaultMessage from MessageDescriptor objects
    #[value(name = "default")]
    Default,
    /// Simple formatter: pass-through for Record<string, string>
    #[value(name = "simple")]
    Simple,
    /// Transifex formatter: extracts string field
    #[value(name = "transifex")]
    Transifex,
    /// Smartling formatter: extracts message field
    #[value(name = "smartling")]
    Smartling,
    /// Lokalise formatter: extracts translation field
    #[value(name = "lokalise")]
    Lokalise,
    /// Crowdin formatter: extracts message field
    #[value(name = "crowdin")]
    Crowdin,
}

impl From<FormatterType> for formatters::Formatter {
    fn from(f: FormatterType) -> Self {
        match f {
            FormatterType::Default => formatters::Formatter::Default,
            FormatterType::Simple => formatters::Formatter::Simple,
            FormatterType::Transifex => formatters::Formatter::Transifex,
            FormatterType::Smartling => formatters::Formatter::Smartling,
            FormatterType::Lokalise => formatters::Formatter::Lokalise,
            FormatterType::Crowdin => formatters::Formatter::Crowdin,
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum PseudoLocale {
    #[value(name = "xx-LS")]
    XxLs,
    #[value(name = "xx-AC")]
    XxAc,
    #[value(name = "xx-HA")]
    XxHa,
    #[value(name = "en-XA")]
    EnXa,
    #[value(name = "en-XB")]
    EnXb,
}

impl From<PseudoLocale> for compile::PseudoLocale {
    fn from(p: PseudoLocale) -> Self {
        match p {
            PseudoLocale::XxLs => compile::PseudoLocale::XxLs,
            PseudoLocale::XxAc => compile::PseudoLocale::XxAc,
            PseudoLocale::XxHa => compile::PseudoLocale::XxHa,
            PseudoLocale::EnXa => compile::PseudoLocale::EnXa,
            PseudoLocale::EnXb => compile::PseudoLocale::EnXb,
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum MessageSyntaxType {
    Icu,
    JavaPrintf,
    ApplePrintf,
    Android,
}

impl From<MessageSyntaxType> for verify::MessageSyntax {
    fn from(syntax: MessageSyntaxType) -> Self {
        match syntax {
            MessageSyntaxType::Icu => Self::Icu,
            MessageSyntaxType::JavaPrintf => Self::JavaPrintf,
            MessageSyntaxType::ApplePrintf => Self::ApplePrintf,
            MessageSyntaxType::Android => Self::Android,
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum LintPresetType {
    Recommended,
    Strict,
}

impl From<LintPresetType> for lint::LintPreset {
    fn from(p: LintPresetType) -> Self {
        match p {
            LintPresetType::Recommended => Self::Recommended,
            LintPresetType::Strict => Self::Strict,
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum LintOutputFormatType {
    Text,
    Json,
}

impl From<LintOutputFormatType> for lint::LintOutputFormat {
    fn from(f: LintOutputFormatType) -> Self {
        match f {
            LintOutputFormatType::Text => Self::Text,
            LintOutputFormatType::Json => Self::Json,
        }
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ReportUnusedDisableDirectivesType {
    Off,
    Warn,
    Error,
}

impl From<ReportUnusedDisableDirectivesType> for lint::Severity {
    fn from(s: ReportUnusedDisableDirectivesType) -> Self {
        match s {
            ReportUnusedDisableDirectivesType::Off => Self::Off,
            ReportUnusedDisableDirectivesType::Warn => Self::Warn,
            ReportUnusedDisableDirectivesType::Error => Self::Error,
        }
    }
}

// Not a doc comment: clap would use it as the help text of every flattening command.
// The two flags override each other so the last one wins, as in the TypeScript CLI.
#[derive(Args)]
struct FollowLinksArgs {
    /// Whether to follow symbolic links when traversing directories.
    /// Defaults to true for compatibility with fast-glob behavior (e.g., pnpm symlinked node_modules).
    /// Use --no-follow-links to disable.
    #[arg(
        long,
        default_value_t = true,
        default_missing_value = "true",
        num_args = 0..=1,
        action = clap::ArgAction::Set,
        overrides_with = "no_follow_links"
    )]
    follow_links: bool,

    // Hidden because the --follow-links help already names it.
    #[arg(long, hide = true, overrides_with = "follow_links")]
    no_follow_links: bool,
}

impl FollowLinksArgs {
    fn enabled(&self) -> bool {
        self.follow_links && !self.no_follow_links
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Extract messages from JavaScript, TypeScript, Rust, and Python source files.
    Extract {
        /// File glob patterns to extract from (e.g., src/**/*.tsx)
        #[arg(value_name = "FILES")]
        files: Vec<PathBuf>,

        /// Formatter to use for output format.
        /// Available: default, simple, transifex, smartling, lokalise, crowdin
        #[arg(long, value_name = "FORMATTER")]
        format: Option<FormatterType>,

        /// File containing list of files to extract from (one per line).
        /// Used when you have a large number of files and bash chokes.
        #[arg(long, value_name = "PATH")]
        in_file: Option<PathBuf>,

        /// Target file path for aggregated .json output of all translations
        #[arg(long, value_name = "PATH")]
        out_file: Option<PathBuf>,

        /// Pattern to automatically generate IDs for messages without explicit IDs.
        /// Uses webpack loader-utils interpolateName format.
        #[arg(
            long,
            value_name = "PATTERN",
            default_value = "[sha512:contenthash:base64:6]"
        )]
        id_interpolation_pattern: String,

        /// Whether to extract metadata about message location in source file
        #[arg(long)]
        extract_source_location: bool,

        /// Additional component names to extract from (comma-separated, e.g., FormattedFooBarMessage)
        #[arg(long, value_name = "NAMES", value_delimiter = ',')]
        additional_component_names: Vec<String>,

        /// Additional function names to extract messages from (comma-separated, e.g., $t,formatMessage)
        #[arg(long, value_name = "NAMES", value_delimiter = ',')]
        additional_function_names: Vec<String>,

        /// List of glob patterns to exclude from extraction
        #[arg(long, value_name = "PATTERNS")]
        ignore: Vec<String>,

        /// Whether to throw an exception when failing to process any file in the batch
        #[arg(long)]
        throws: bool,

        /// Parse custom pragma for file metadata (e.g., @intl-meta)
        #[arg(long, value_name = "PRAGMA")]
        pragma: Option<String>,

        /// Whether to preserve whitespace and newlines
        #[arg(long)]
        preserve_whitespace: bool,

        /// Whether to hoist selectors and flatten sentences
        #[arg(long)]
        flatten: bool,

        #[command(flatten)]
        follow_links: FollowLinksArgs,
    },

    /// Compile extracted translation files into react-intl consumable JSON.
    /// Verifies that messages are valid ICU and not malformed.
    Compile {
        /// Glob patterns for translation files (e.g., foo/**/en.json)
        #[arg(value_name = "TRANSLATION_FILES")]
        translation_files: Vec<PathBuf>,

        /// Formatter to use for converting input files to Record<string, string>.
        /// Available: default, simple, transifex, smartling, lokalise, crowdin
        #[arg(long, value_name = "FORMATTER")]
        format: Option<FormatterType>,

        /// Output file path. If not provided, prints to stdout.
        #[arg(long, value_name = "PATH")]
        out_file: Option<PathBuf>,

        /// Compile each translation file separately into this folder, keeping its file name,
        /// instead of merging them into one output.
        #[arg(long, value_name = "PATH", conflicts_with = "out_file")]
        out_folder: Option<PathBuf>,

        /// Source catalog, such as the output of `formatjs extract`. Messages whose IDs are not
        /// in this file are left out before compiling.
        #[arg(long, value_name = "PATH")]
        source_catalog: Option<PathBuf>,

        /// Whether to compile to AST instead of strings
        #[arg(long)]
        ast: bool,

        /// Continue compiling after errors. Keys with errors are excluded from output.
        #[arg(long)]
        skip_errors: bool,

        /// Generate pseudo-locale files. Requires --ast.
        #[arg(long, value_name = "LOCALE")]
        pseudo_locale: Option<PseudoLocale>,

        /// Treat HTML/XML tags as string literals instead of parsing them as tag tokens
        #[arg(long)]
        ignore_tag: bool,

        #[command(flatten)]
        follow_links: FollowLinksArgs,
    },

    /// Batch compile all extracted translation JSON files in a folder.
    /// Compiles all files from source folder to output folder containing react-intl consumable JSON.
    #[command(name = "compile-folder")]
    CompileFolder {
        /// Source directory containing translation JSON files
        #[arg(value_name = "FOLDER")]
        folder: PathBuf,

        /// Output directory for compiled files
        #[arg(value_name = "OUT_FOLDER")]
        out_folder: PathBuf,

        /// Formatter to use for converting input files to Record<string, string>.
        /// Available: default, simple, transifex, smartling, lokalise, crowdin
        #[arg(long, value_name = "FORMATTER")]
        format: Option<FormatterType>,

        /// Source catalog, such as the output of `formatjs extract`. Messages whose IDs are not
        /// in this file are left out before compiling.
        #[arg(long, value_name = "PATH")]
        source_catalog: Option<PathBuf>,

        /// Whether to compile to AST
        #[arg(long)]
        ast: bool,

        /// Continue compiling after errors. Keys with errors are excluded from output.
        #[arg(long)]
        skip_errors: bool,

        /// Generate pseudo-locale files. Requires --ast.
        #[arg(long, value_name = "LOCALE")]
        pseudo_locale: Option<PseudoLocale>,

        /// Treat HTML/XML tags as string literals instead of parsing them as tag tokens
        #[arg(long)]
        ignore_tag: bool,
    },

    /// Run a series of checks on translation files to validate correctness and consistency
    Verify {
        /// Glob patterns for translation files (e.g., foo/**/en.json)
        #[arg(value_name = "TRANSLATION_FILES")]
        translation_files: Vec<PathBuf>,

        /// Source locale; required for .strings/.stringsdict and inferred for .xcstrings.
        /// Other modes require a matching <sourceLocale>.json file.
        #[arg(long, value_name = "LOCALE")]
        source_locale: Option<String>,

        /// List of glob patterns to ignore
        #[arg(long, value_name = "PATTERNS")]
        ignore: Vec<String>,

        /// Check for missing keys in target locales compared to source
        #[arg(long)]
        missing_keys: bool,

        /// Check that target locales don't have extra keys not in source locale
        #[arg(long)]
        extra_keys: bool,

        /// Check for structural equality of messages between source and target locales
        #[arg(long)]
        structural_equality: bool,

        /// Message grammar or native resource format (android or apple-printf).
        #[arg(long, value_enum, default_value = "icu")]
        message_syntax: MessageSyntaxType,

        #[command(flatten)]
        follow_links: FollowLinksArgs,
    },

    /// Lint JavaScript and TypeScript source files for FormatJS / ICU issues
    Lint {
        /// File paths, directories, or glob patterns to lint
        #[arg(value_name = "FILES")]
        files: Vec<String>,

        /// Built-in rule preset to use when no --config is provided
        #[arg(long, value_enum, default_value = "recommended")]
        preset: LintPresetType,

        /// Optional JSON or JSONC lint configuration file (oxlintrc / ESLint format; auto-discovers .formatjsrc.json or .formatjsrc.jsonc if omitted)
        #[arg(long, value_name = "PATH")]
        config: Option<PathBuf>,

        /// Path to tsconfig.json for type-aware linting (auto-discovered by default)
        #[arg(long, value_name = "PATH")]
        tsconfig: Option<PathBuf>,

        /// Disable type-aware linting and run syntactic checks only
        #[arg(long)]
        no_type_aware: bool,

        /// Apply available autofixes in place
        #[arg(long)]
        fix: bool,

        /// Output format for diagnostics
        #[arg(long, value_enum, default_value = "text")]
        format: LintOutputFormatType,

        /// Glob patterns to ignore (repeatable)
        #[arg(long, value_name = "GLOB")]
        ignore: Vec<String>,

        /// Additional component names to lint (comma-separated)
        #[arg(long, value_name = "NAMES", value_delimiter = ',')]
        additional_component_names: Vec<String>,

        /// Additional function names to lint (comma-separated)
        #[arg(long, value_name = "NAMES", value_delimiter = ',')]
        additional_function_names: Vec<String>,

        /// Treat HTML/XML tags as string literals when parsing ICU messages
        #[arg(long)]
        ignore_tag: bool,

        /// Print all supported lint rule names and exit
        #[arg(long)]
        list_rules: bool,

        /// Severity for unused formatjs-disable* directives (overrides config; default: error)
        #[arg(long, value_enum, value_name = "SEVERITY")]
        report_unused_disable_directives: Option<ReportUnusedDisableDirectivesType>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Extract {
            files,
            format,
            in_file,
            out_file,
            id_interpolation_pattern,
            extract_source_location,
            additional_component_names,
            additional_function_names,
            ignore,
            throws,
            pragma,
            preserve_whitespace,
            flatten,
            follow_links,
        } => {
            extract::extract(
                files,
                format.map(|f| f.into()),
                in_file.as_ref(),
                out_file.as_ref(),
                id_interpolation_pattern,
                *extract_source_location,
                additional_component_names,
                additional_function_names,
                ignore,
                *throws,
                pragma.as_deref(),
                *preserve_whitespace,
                *flatten,
                follow_links.enabled(),
            )?;
        }
        Commands::Compile {
            translation_files,
            format,
            out_file,
            out_folder,
            source_catalog,
            ast,
            skip_errors,
            pseudo_locale,
            ignore_tag,
            follow_links,
        } => {
            let source_catalog = source_catalog
                .as_deref()
                .map(compile::SourceCatalog::load)
                .transpose()?;
            if let Some(out_folder) = out_folder {
                compile_folder::compile_files_to_folder(
                    translation_files,
                    out_folder,
                    format.map(|f| f.into()),
                    *ast,
                    *skip_errors,
                    pseudo_locale.map(|p| p.into()),
                    *ignore_tag,
                    follow_links.enabled(),
                    source_catalog.as_ref(),
                )?;
            } else {
                compile::compile(
                    translation_files,
                    format.map(|f| f.into()),
                    out_file.as_ref(),
                    *ast,
                    *skip_errors,
                    pseudo_locale.map(|p| p.into()),
                    *ignore_tag,
                    follow_links.enabled(),
                    source_catalog.as_ref(),
                )?;
            }
        }
        Commands::CompileFolder {
            folder,
            out_folder,
            format,
            source_catalog,
            ast,
            skip_errors,
            pseudo_locale,
            ignore_tag,
        } => {
            let source_catalog = source_catalog
                .as_deref()
                .map(compile::SourceCatalog::load)
                .transpose()?;
            compile_folder::compile_folder(
                folder,
                out_folder,
                format.map(|f| f.into()),
                *ast,
                *skip_errors,
                pseudo_locale.map(|p| p.into()),
                *ignore_tag,
                source_catalog.as_ref(),
            )?;
        }
        Commands::Verify {
            translation_files,
            source_locale,
            ignore,
            missing_keys,
            extra_keys,
            structural_equality,
            message_syntax,
            follow_links,
        } => {
            verify::verify_with_syntax(
                translation_files,
                source_locale.as_deref(),
                ignore,
                *missing_keys,
                *extra_keys,
                *structural_equality,
                follow_links.enabled(),
                (*message_syntax).into(),
            )?;
        }
        Commands::Lint {
            files,
            preset,
            config,
            tsconfig,
            no_type_aware,
            fix,
            format,
            ignore,
            additional_component_names,
            additional_function_names,
            ignore_tag,
            list_rules,
            report_unused_disable_directives,
        } => {
            lint::lint(&lint::LintOptions {
                files: files.clone(),
                preset: (*preset).into(),
                config: config.clone(),
                tsconfig: tsconfig.clone(),
                no_type_aware: *no_type_aware,
                fix: *fix,
                format: (*format).into(),
                ignore: ignore.clone(),
                additional_component_names: additional_component_names.clone(),
                additional_function_names: additional_function_names.clone(),
                ignore_tag: *ignore_tag,
                list_rules: *list_rules,
                report_unused_disable_directives: report_unused_disable_directives.map(Into::into),
            })?;
        }
    }

    Ok(())
}
