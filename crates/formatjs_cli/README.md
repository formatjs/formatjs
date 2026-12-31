# formatjs_cli

A high-performance Rust-based command-line interface for FormatJS internationalization tools.

## Overview

`formatjs_cli` is a high-performance Rust implementation of core FormatJS CLI workflows, providing fast tools for working with ICU MessageFormat messages in your internationalization workflow.

### Why Use the Native CLI?

The native Rust CLI offers significant advantages over the Node.js-based `@formatjs/cli`:

- **Faster Performance**: 20.90x faster in the checked-in extraction benchmark, with parallel parsing for large compile and verify workloads
- **Zero Node.js Runtime Dependency**: Single binary with no Node.js runtime required for supported features
- **Lower Memory Usage**: Minimal memory footprint compared to Node.js
- **Instant Startup**: No Node.js initialization overhead
- **Easy Distribution**: Standalone binaries for CI/CD pipelines
- **CI/CD Friendly**: Fast, reliable, and cache-friendly

**Benchmark results** (processing 1,000 generated files with 9,406 messages):

- Pure TypeScript Node.js CLI: ~8.5 seconds
- Hybrid Node.js/native CLI: 744.86 ms, 12,628 messages/second
- Rust CLI: 35.65 ms, 263,876 messages/second
- Speedup vs hybrid CLI: 20.90x

**Catalog benchmark results** (20,000 generated messages, Apple Silicon, 2026-05-25; includes process startup and JSON I/O):

| Workflow                       | Before   | After    | Improvement         |
| ------------------------------ | -------- | -------- | ------------------- |
| `compile --ast`                | 180.9 ms | 121.1 ms | 33.1% lower latency |
| `verify --structural-equality` | 373.3 ms | 228.8 ms | 38.7% lower latency |

The native CLI aims to match `@formatjs/cli` for supported workflows. Some Node-specific behavior is intentionally not available in the standalone Rust binary, including loading arbitrary JavaScript formatter files with `--format`.

## Threading

The native CLI parallelizes per-file and per-message work with Rayon. Extraction
uses per-file parallelism, while AST compilation and structural verification can
also parse individual messages in parallel. By default, Rayon uses the number of
available logical CPU cores. Set `RAYON_NUM_THREADS` to cap worker threads in
CPU-constrained environments:

```bash
RAYON_NUM_THREADS=4 formatjs extract "src/**/*.tsx" --out-file messages.json
```

## Features

- **Extract**: Extract messages from JavaScript and TypeScript source files
- **Compile**: Compile messages for production use with optional minification
- **Verify**: Validate message files and check for missing/extra keys
- **Lint**: Lint JavaScript and TypeScript source files across all 32 FormatJS rules with default-on `tsrs` type-aware analysis and autofix
- **Compile-Folder**: Batch compile all translation files in a folder

## Quick Start

```bash
# Download a pre-built binary from the GitHub release
# https://github.com/formatjs/formatjs/releases

# Extract messages from your source code
formatjs extract "src/**/*.tsx" --out-file messages.json

# Compile translations for production
formatjs compile "translations/*.json" --out-file compiled.json --ast

# Verify translations are complete
formatjs verify "translations/*.json" --source-locale en --missing-keys
```

## Installation

### Local Cargo installation

`formatjs_cli` is distributed as pre-built GitHub release binaries, not through
crates.io. For local development from this repository:

```bash
cargo install --path crates/formatjs_cli
formatjs --help
```

You can also run without installing:

```bash
cargo run -p formatjs_cli -- --help
cargo run -p formatjs_cli -- extract "src/**/*.tsx"
```

### Pre-Built Binaries

Download pre-built native binaries from the [GitHub Releases](https://github.com/formatjs/formatjs/releases) page.

**Available binaries:**

- `formatjs_cli-darwin-arm64` - macOS Apple Silicon
- `formatjs_cli-linux-arm64` - Linux ARM64
- `formatjs_cli-linux-x64` - Linux x86_64
- `formatjs_cli-win32-x64.exe` - Windows x64

**Installation steps:**

1. Download the appropriate binary for your platform:

   ```bash
   # macOS Apple Silicon
   curl -L https://github.com/formatjs/formatjs/releases/download/<version>/formatjs_cli-darwin-arm64 -o formatjs

   # Linux x86_64
   curl -L https://github.com/formatjs/formatjs/releases/download/<version>/formatjs_cli-linux-x64 -o formatjs

   # Linux ARM64
   curl -L https://github.com/formatjs/formatjs/releases/download/<version>/formatjs_cli-linux-arm64 -o formatjs

   # Windows x64
   curl.exe -L https://github.com/formatjs/formatjs/releases/download/<version>/formatjs_cli-win32-x64.exe -o formatjs.exe
   ```

2. On macOS or Linux, make it executable:

   ```bash
   chmod +x formatjs
   ```

3. On macOS or Linux, optionally move it to your PATH:

   ```bash
   sudo mv formatjs /usr/local/bin/
   ```

4. Verify installation:
   ```bash
   formatjs --version
   ```

### Using Bazel

Build the CLI using Bazel for host platform:

```bash
bazel build //crates/formatjs_cli:formatjs
```

Run directly with Bazel:

```bash
bazel run //crates/formatjs_cli:formatjs -- --help
```

### Cross-Platform Release Builds

Build the release binaries for Darwin ARM64, Linux x64, Linux ARM64, and Windows x64:

```bash
bazel build --compilation_mode=opt \
  //crates/formatjs_cli:release_binary_darwin_arm64 \
  //crates/formatjs_cli:release_binary_linux_x64 \
  //crates/formatjs_cli:release_binary_linux_arm64 \
  //crates/formatjs_cli:release_binary_windows_x64
```

Use `bazel cquery --output=files <target>` to locate each binary:

```bash
bazel cquery --output=files //crates/formatjs_cli:release_binary_darwin_arm64
bazel cquery --output=files //crates/formatjs_cli:release_binary_linux_x64
bazel cquery --output=files //crates/formatjs_cli:release_binary_linux_arm64
bazel cquery --output=files //crates/formatjs_cli:release_binary_windows_x64
```

### Local Cargo Build

Build and install from the local checkout using Cargo:

```bash
cd crates/formatjs_cli
cargo build --release
cargo install --path .
```

The built binary is `target/release/formatjs`.

## Usage

### Extract Command

Extract string messages from React components that use react-intl:

```bash
formatjs extract "src/**/*.tsx" --out-file messages.json
```

Rust extraction reads `formatjs_intl::message_descriptor!` descriptors and
inline `formatjs_intl::format_message!` or `formatjs_intl::formatted_message!` calls. Missing IDs use
`[sha512:contenthash:base64:10]`:

```rust
const GREETING: formatjs_intl::MessageDescriptor = formatjs_intl::message_descriptor!(
    default_message: "Hello, {name}!",
    description: "Greeting"
);

let greeting = formatjs_intl::format_message!(
    &intl,
    default_message: "Hello, {name}!",
    description: "Greeting",
    values: { name: user.name() },
);
```

Inline value names are checked against `default_message` at compile time.
Existing values maps remain supported for dynamic or reused values.

```bash
formatjs extract "src/**/*.rs" --out-file messages.json
```

Python extraction reads explicit `define_message` declarations and inline
`format_message` calls. `id` is optional; missing IDs use
`[sha512:contenthash:base64:10]`. Descriptor fields must be string literals;
`values` may be dynamic mappings or arbitrary keyword arguments. Descriptor
objects declared elsewhere are extracted from their `define_message` call.

```python
from my_app.i18n import define_message

GREETING = define_message(
    id="greeting",
    default_message="Hello, {name}!",
    description="Greeting shown on the home page",
)

greeting = intl.format_message(
    default_message="Hello, {name}!",
    description="Greeting shown on the home page",
    name=user.name,
)
```

```bash
formatjs extract "src/**/*.py" --out-file messages.json
```

**Full example with options:**

```bash
formatjs extract "src/**/*.{js,ts,tsx}" \
  --out-file extracted.json \
  --id-interpolation-pattern '[sha512:contenthash:base64:6]' \
  --additional-function-names t,__ \
  --flatten \
  --extract-source-location
```

**Options:**

- `[FILES]...` - JavaScript, TypeScript, Rust, or Python glob patterns (e.g., `src/**/*.tsx`)
- `--format <FORMATTER>` - Built-in formatter controlling JSON output shape (`default`, `simple`, `transifex`, `smartling`, `lokalise`, or `crowdin`)
- `--in-file <PATH>` - File containing list of files to extract (one per line)
- `--out-file <PATH>` - Target file for aggregated .json output
- `--id-interpolation-pattern <PATTERN>` - Pattern to auto-generate message IDs (default: `[sha512:contenthash:base64:6]`)
- `--extract-source-location` - Extract metadata about message location in source
- `--additional-component-names <NAMES>` - Additional component names to extract from (comma-separated)
- `--additional-function-names <NAMES>` - Additional function names to extract from (comma-separated)
- `--ignore <PATTERNS>` - Glob patterns to exclude
- `--throws` - Exit with an error when input resolution, traversal, or extraction fails
- `--pragma <PRAGMA>` - Parse custom pragma for file metadata (e.g., `@intl-meta`)
- `--preserve-whitespace` - Preserve whitespace and newlines
- `--flatten` - Hoist selectors and flatten sentences
- `--no-follow-links` - Do not follow symbolic links when traversing directories (followed by default)

### Compile Command

Compile extracted translation files into react-intl consumable JSON:

```bash
formatjs compile "lang/*.json" --out-file compiled.json
```

**Full example with options:**

```bash
formatjs compile "lang/*.json" \
  --out-file compiled.json \
  --ast
```

**Options:**

- `[TRANSLATION_FILES]...` - Glob patterns for translation files (e.g., `foo/**/en.json`)
- `--format <FORMATTER>` - Built-in formatter that converts input to `Record<string, string>` (`default`, `simple`, `transifex`, `smartling`, `lokalise`, or `crowdin`)
- `--out-file <PATH>` - Output file path (prints to stdout if not provided)
- `--out-folder <PATH>` - Compile each translation file separately into this folder, keeping its file name, instead of merging them. File names must be unique; cannot be combined with `--out-file`
- `--source-catalog <PATH>` - Leave out messages whose IDs are not in this source catalog
- `--ast` - Compile to AST instead of strings
- `--skip-errors` - Continue compiling after errors (excludes keys with errors)
- `--pseudo-locale <LOCALE>` - Generate pseudo-locale AST output; requires `--ast`
  - Values: `xx-LS`, `xx-AC`, `xx-HA`, `en-XA`, `en-XB`
- `--ignore-tag` - Treat HTML/XML tags as string literals
- `--no-follow-links` - Do not follow symbolic links when traversing directories (followed by default)

### Compile-Folder Command

Batch compile all translation JSON files in a folder:

```bash
formatjs compile-folder lang/ dist/lang/
```

**Full example with options:**

```bash
formatjs compile-folder lang/ dist/lang/ --ast
```

**Options:**

- `<FOLDER>` - Source directory containing translation JSON files
- `<OUT_FOLDER>` - Output directory for compiled files
- `--format <FORMATTER>` - Built-in formatter (`default`, `simple`, `transifex`, `smartling`, `lokalise`, or `crowdin`)
- `--source-catalog <PATH>` - Leave out messages whose IDs are not in this source catalog
- `--ast` - Compile to AST

### Verify Command

Run checks on translation files to validate correctness:

```bash
formatjs verify "lang/*.json" --source-locale en --missing-keys
```

**Full example with all checks:**

```bash
formatjs verify "lang/*.json" \
  --source-locale en \
  --missing-keys \
  --extra-keys \
  --structural-equality
```

**Options:**

- `[TRANSLATION_FILES]...` - Glob patterns for translation files
- `--source-locale <LOCALE>` - Required for per-locale JSON (e.g., `en`); inferred from Apple catalogs
- `--ignore <PATTERNS>` - Glob patterns to ignore
- `--missing-keys` - Check for missing keys in target locales
- `--extra-keys` - Check for extra keys not in source locale
- `--structural-equality` - Check structural equality of messages
- `--no-follow-links` - Do not follow symbolic links when traversing directories (followed by default)

### Lint Command

Lint JavaScript and TypeScript source files across all 32 FormatJS rules with
default-on native Rust type-aware linting via `tsrs`:

```bash
formatjs lint "src/**/*.{ts,tsx}"
formatjs lint "src/**/*.{ts,tsx}" --preset strict --fix
formatjs lint "src/**/*.{ts,tsx}" --tsconfig tsconfig.app.json
formatjs lint "src/**/*.{ts,tsx}" --no-type-aware
```

**Options:**

- `[FILES]...` - JavaScript/TypeScript file paths, directories, or glob patterns
- `--preset <recommended|strict>` - Built-in rule preset when `--config` is omitted (default: `recommended`)
- `--config <PATH>` - ESLint / `.oxlintrc.json`-compatible JSON or JSONC lint config (supports `//` and `/* ... */` comments and trailing commas; auto-discovers `.formatjsrc.json` or `.formatjsrc.jsonc` if omitted)
- `--tsconfig <PATH>` - Explicit path to `tsconfig.json` for type-aware linting (otherwise auto-discovered)
- `--no-type-aware` - Disable `tsrs` type-aware linting and run syntactic checks only
- `--fix` - Apply available autofixes in place
- `--format <text|json>` - Output format (default: `text`)
- `--ignore <GLOB>` - Glob patterns to exclude (repeatable)
- `--report-unused-disable-directives <off|warn|error>` - Severity for unused `formatjs-disable*` directives (overrides config; default: `error`)
- `--list-rules` - Print all 32 supported rule names and exit

## Migrating from v1 to v2

`formatjs extract` now decodes HTML entities in JSX attributes, as JSX compilers
do. `defaultMessage="Fish &amp; chips"` is extracted as `Fish & chips`, so the
generated ID of such a message changes.

Extract your messages again and update the IDs in your translation catalogs. If
you use `@formatjs/ts-transformer` or `@formatjs/unplugin`, upgrade them at the
same time so that build-time and extracted IDs match.

## Compatibility Notes

`formatjs_cli` is intended to match `@formatjs/cli` where the Rust implementation supports the same feature. Known differences include:

- `--format` accepts built-in formatter names only. The Node.js CLI can also load custom JavaScript formatter files.
- Extraction currently targets JavaScript and TypeScript source files. Framework template extraction for Vue, Svelte, Handlebars, Glimmer, GTS, and GJS is handled by the Node.js CLI.

## Development

### Running Tests

Using Bazel:

```bash
bazel test //crates/formatjs_cli:formatjs_cli_test
```

Tests live in standalone `*.test.rs` modules and exercise public APIs. Gazelle
collects them into one test target and generates the crate root through the
repository's test macro.

### Project Structure

```text
crates/formatjs_cli/
├── Cargo.toml
├── BUILD.bazel
├── lib.rs
├── main.rs
├── extract.rs
├── extract.test.rs
└── formatters/
    ├── mod.rs
    └── mod.test.rs
```

## Dependencies

- `clap`: Command-line argument parsing
- `anyhow`: Error handling
- `serde` & `serde_json`: JSON serialization
- `formatjs_icu_messageformat_parser`: ICU MessageFormat parsing
- `formatjs_icu_skeleton_parser`: ICU skeleton parsing

## Performance

This Rust implementation provides significant performance improvements over the Node.js-based CLI, especially for:

- **Large codebases**: 10-100x faster extraction and compilation
- **Batch processing**: Parallel file and message processing for large catalogs
- **CI/CD pipelines**: Faster builds and deployments
- **Memory efficiency**: Lower memory usage for large message catalogs

See the [benchmarks](../../benchmarks/cli-comparison) for detailed performance comparisons.

## Contributing

Contributions are welcome! Please see the main [FormatJS repository](https://github.com/formatjs/formatjs) for contribution guidelines.

## License

MIT

## Related Packages

- [@formatjs/cli](../../packages/cli) - Node.js-based CLI
- [formatjs_icu_messageformat_parser](../icu_messageformat_parser) - ICU MessageFormat parser
- [formatjs_icu_skeleton_parser](../icu_skeleton_parser) - ICU skeleton parser

### Java printf verification

Use Java Formatter syntax explicitly for Android-style messages:

```bash
formatjs verify "lang/*.json" \
  --source-locale en \
  --message-syntax java-printf \
  --missing-keys --extra-keys --structural-equality
```

`--message-syntax` defaults to `icu` and selects the grammar for `--structural-equality`.
Both the Rust binary and npm CLI use the same Rust Java printf validator.
Malformed source messages fail even when no target key matches; malformed target messages also fail.
Diagnostics identify locale, message ID and syntax error or incompatible argument requirement.

Resolved argument indices and their sets of conversion requirements must match.
Explicit reordering, repeated uses of the same argument, uppercase variants and compatible numeric/date presentation changes are allowed.
Missing or extra arguments and changed requirements fail.
String, boolean, hash, character, integer, floating-point and date/time uses are distinct; `%#s`, signed octal/hexadecimal flags and hexadecimal floats retain their narrower requirements.
Width/precision changes are allowed when Java syntax permits them. Runtime Java values/types and date fields are not inferred.

Input remains JSON catalogs with string leaves, optionally nested. This mode does not read Android XML.
Decode XML, skip `formatted="false"`, and emit each independently formatted plural/array item as its own message before verification.

### Apple resource verification

```sh
formatjs verify 'Resources/**/*.xcstrings' \
  --message-syntax apple-printf --structural-equality --missing-keys
```

Apple mode accepts `.xcstrings` versions 1.0/1.1. Rust and npm CLIs share
catalog loading and validation in Rust. Source language is inferred; an explicit
`--source-locale` must match `sourceLanguage`. Source values fall back to keys.

Nested plural/device variants and named substitutions use their catalog context.
`%#@name@` resolves via `argNum`/`formatSpecifier`; branch `%arg` uses its owning
argument. Plural categories may differ; selectors may be omitted. Other argument
types, lengths and dynamic width/precision roles must survive. Files namespace
independent string tables. `shouldTranslate: false` entries are skipped.

`--missing-keys` checks locales found across supplied catalogs. `--extra-keys`
has no additional effect on a catalog's shared key set. Translation states remain
metadata, not a completeness check. Validation never rewrites input.

Formatting is inferred from source argument specifiers or substitution metadata;
plain percentages remain literal. Whitespace after percent is ambiguous and alone
does not identify a format. Root plurals with multiple numeric arguments need
explicit substitution metadata; nested named substitutions and unknown axes fail
explicitly. Flat JSON is unsupported.

Native `.strings` and XML `.stringsdict` files are supported directly:

```sh
formatjs verify 'Resources/**/*.strings*' --source-locale en \
  --message-syntax apple-printf --structural-equality --missing-keys --extra-keys
```

Files must live under `<locale>.lproj`; `--source-locale` is required. The resource
directory and table name namespace keys. Plain and plural files for the same table
are checked together; plural entries override matching plain fallbacks, as in Foundation.
Different tables
may use the same key independently. Empty locale files still participate in missing-key
checks; `--extra-keys` reports target keys absent from that table's source locale.

The parser accepts UTF-8 (optional BOM) and BOM-marked UTF-16, quoted or bare strings,
comments, Unicode/octal escapes, and XML plist dictionaries. It rejects duplicate keys,
malformed escapes/XML, unbound plural variables, and unsupported plural metadata.
Plural rules use `NSStringPluralRuleType`, `NSStringFormatValueTypeKey`, and required
`other`. Existing Apple printf type, position, length, and plural-ownership checks apply.
Parsing preserves source descriptions; verification never rewrites resource files.
Binary plists and non-plural stringsdict rules are unsupported.

### Android resource verification

```sh
formatjs verify 'app/src/main/res/**/*.xml' \
  --message-syntax android --source-locale en \
  --structural-equality --missing-keys --extra-keys
```

Both Rust and npm CLIs use the same Rust Android resource parser. It reads UTF-8
`<resources>` XML containing strings, string arrays and plurals. Resources are
grouped by their `res` directory, regardless of XML filename. `values` supplies
`--source-locale`; localized folders support `values-fr`, `values-pt-rBR` and
`values-b+sr+Latn`. Legacy `iw`, `in` and `ji` normalize to `he`, `id` and `yi`.
Additional configuration qualifiers such as `values-fr-night` are rejected;
verify separate configurations independently. Files from separate source sets
are separate catalogs, without Android overlay resolution.

XML entities (including declared internal entities) decode before Android quotes,
backslash escapes and whitespace handling. Quoted apostrophes, `\'`, U+2019 and
numeric non-breaking spaces are accepted. Undeclared entities, malformed XML,
unescaped apostrophes and invalid Unicode escapes fail. External entities are
never fetched. Verification never rewrites XML or enforces typography, brand spelling or CDATA
spelling. Structural equality also preserves custom entity references.

`--structural-equality` uses Java printf argument compatibility on decoded item
text, checks array lengths and formatting-mode changes, and validates source and
target printf syntax. `formatted="false"` skips printf checks; item attributes
override their resource. Plurals require distinct supported quantities and
`other`; target-only quantities compare against the source `other` item.
Locale-specific category equality is not required. `translatable="false"`
resources are excluded, and unrelated Android resource types are ignored.

`--structural-equality` also requires plural items to use a quantity the
locale's CLDR cardinal rules select, so `one` in `values-ja` or `few` in
`values-es` fails. Android never looks those items up, and lint reports them as
`UnusedQuantity`. Source and target locales are both checked. Lookup drops trailing subtags (`b+sr+Latn` uses `sr`);
languages CLDR has no rules for are skipped. Data comes from the bundled
`cldr-core`; `vi` `one` and `gl` `many` are also rejected because current
Android lint still uses CLDR 42, which lacks them.

This is a string-resource verifier, not a replacement for AAPT2 resource linking.
See [Android string resource rules](https://developer.android.com/guide/topics/resources/string-resource#FormattingAndStyling).

#### Preserve custom entity references

In Android mode, `--structural-equality` compares custom XML entity names and
occurrence counts in each corresponding string, array item or plural item:

```sh
formatjs verify 'app/src/main/res/**/*.xml' \
  --message-syntax android --source-locale en \
  --structural-equality --missing-keys
```

`&brand;` cannot become literal text or another entity, and repeated references
cannot be dropped or duplicated. Reordering within an item is allowed; moving
references between array/plural items fails. Target-only plural categories use
the source `other` item. Checks include inline attributes and apply even with
`formatted="false"`, which only skips printf checks. Missing resources still
require `--missing-keys`.

Predefined XML entities (`amp`, `lt`, `gt`, `apos`, `quot`), numeric references,
comments, processing instructions and CDATA contents are excluded. For example,
`&amp;brand;` and `<![CDATA[&brand;]]>` are literal text, not references to `brand`.
Entity definitions remain validated XML, but their replacement values are not
compared. Basic XML verification without `--structural-equality` still accepts
equivalent expanded text.

#### Preserve native markup and resource references

Android `--structural-equality` also compares inline element names, attributes,
counts and nesting in each corresponding item. Sibling reordering is allowed;
XLIFF wrappers are metadata and do not affect this comparison. XML namespace
prefix spelling and attribute order do not matter. Escaped HTML and CDATA remain
text; their HTML contents are not parsed. Text-to-span positions are not compared.

Whole-value resource references such as `@string/name`, `@android:string/ok` and
`?attr/name` must keep their targets. `@null` and `@empty` are also preserved.
Theme shorthand `?name` is equivalent to `?attr/name`; package prefixes resolve
through Android resource namespace declarations. Detection uses XML-decoded
text before Android unescaping: `\@string/name` and `"@string/name"` are literal
text, so neither can replace an actual reference. Native styled spans also force
text interpretation, as in AAPT2. Resource lookup and linking remain AAPT2's job.

These checks apply to strings, array items and plural items, including
`formatted="false"`. Target-only plural quantities compare against source `other`.
