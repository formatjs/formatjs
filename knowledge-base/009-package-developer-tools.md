# Developer Tooling Packages

## @formatjs/ts-transformer

**Purpose:** TypeScript compiler transformer for compile-time message extraction and ID generation.

**How it works:**

- Hooks into the TypeScript compilation pipeline as a transformer plugin
- Intercepts `defineMessage(s)`, `formatMessage`, and `<FormattedMessage>` calls
- Generates deterministic message IDs from `defaultMessage` + `description` + `meaning`
- ID interpolation via `interpolateName` (webpack loader-utils compatible pattern: `[sha512:contenthash:base64:6]`)
- Can strip `defaultMessage` from production builds to reduce bundle size

**Used by:** babel-plugin-formatjs, eslint-plugin-formatjs, unplugin

## babel-plugin-formatjs

**Purpose:** Babel plugin providing the same functionality as ts-transformer for Babel-based builds.

**How it works:**

- Babel AST visitor detects `FormattedMessage`, `formatMessage`, `defineMessage(s)` calls
- Extracts `defaultMessage` and generates IDs
- Unwraps TypeScript `as`, `satisfies`, non-null and type assertions, Flow casts, and parentheses before evaluating descriptor values and recognizing inline descriptors or `defineMessages` maps/entries
- Rewrites strings inside wrappers; AST compilation replaces the whole message value
- Wrapper regressions live in `tests/typescript-wrappers.test.ts`; `//packages/babel-plugin-formatjs/conformance-tests:conformance-tests_test` compares extracted messages and generated IDs with unplugin and the native CLI (required, never skipped)
- Options: `removeDefaultMessage`, `idInterpolationPattern`, `overrideIdFn`, `ast` (pre-compile messages)

**Dependencies:** @babel/core, @babel/traverse, @babel/types, ts-transformer, icu-messageformat-parser

## @formatjs/unplugin

**Purpose:** Universal build plugin supporting Vite, Webpack, Rollup, esbuild, and Rspack.

**Design decisions:**

- `transform.ts` is a thin wrapper over `@formatjs/cli-lib/transform`. One native call per file parses the source, finds descriptors, evaluates and prints messages, generates IDs, and writes the edits and source map (`crates/formatjs_cli/transform.rs`)
- Uses the `formatjs_cli_napi` binding and its WASI fallback, so there is no separate native package
- `overrideIdFn` is a synchronous JavaScript callback from native code. ID patterns that Rust `IdGenerator` does not match exactly also use it, through `interpolateName`
- Source maps match `magic-string` with `hires: 'boundary'`: one segment per word and per other character, with UTF-16 columns
- Single codebase for all bundlers via `unplugin` >=3.4.0; transform filters use its `TransformHookFilter` type
- Replicates babel-plugin-formatjs + ts-transformer functionality without Babel/TS dependency
- Unwraps parentheses and TypeScript wrappers around descriptors and declaration maps
- Resolves preceding local `const` strings and aliases using OXC semantic analysis and constant evaluation through the existing `formatjs_cli_napi` binding; parameters, imports, mutable bindings, and later declarations block outer values
- Semantic analysis is built only when a descriptor value is not a literal. `@formatjs/cli-lib/static-evaluation` exposes the same evaluator for spans in UTF-16 offsets
- Rewrites shorthand descriptor properties when inserting IDs or precompiled ASTs; imported, destructured, cyclic, and dynamic values remain unresolved
- Separate entry points per bundler: `vite.ts`, `webpack.ts`, `rollup.ts`, `esbuild.ts`, `rspack.ts`

**Options:** `idInterpolationPattern`, `overrideIdFn`, `removeDefaultMessage`, `ast`, `preserveWhitespace`

**Peer deps (all optional):** vite, webpack, rollup, esbuild, @rspack/core

## eslint-plugin-formatjs

**Purpose:** ESLint rules for i18n best practices.

**Rules include:**

- Enforce message descriptions
- Prohibit certain ICU MessageFormat features
- Validate message syntax
- Enforce consistent ID patterns

`blocklist-elements` accepts blocked element names or objects containing `type`
and an `allow` exception. Exceptions match a `variable` and, when configured,
the exact selector `options`. The `recommended` and `strict` configs block
`selectordinal` and restrict `select` to `gender` with `male`, `female`, and
`other` options.

Message call recognition matches unplugin by callee name, regardless of receiver:
`formatMessage`, `$formatMessage`, `$t`, `defineMessage(s)`, and configured
`additionalFunctionNames` work as direct calls or methods, including optional
calls. `util.ts` unwraps TypeScript assertions, `satisfies`, and non-null
expressions around descriptors, `defineMessages` maps, and map entries. It keeps
the inner object/property nodes for diagnostics and fixes. Descriptor keys may
be identifiers or quoted strings. `excludeMessageDeclCalls` still excludes both
direct and namespaced declarations. Cross-tool regression tests live in
`tests/message-recognition.test.ts`. Native CLI/unplugin conformance also covers
receiver names, configured functions, descriptor keys, and wrapper combinations
in `packages/unplugin/conformance-tests/cli-unplugin-conformance.test.ts`.

Emoji detection imports Unicode data through its ESM `.mjs` entry points.
Unicode 2.0.7 removed the old `.js` files. `:package_load_test` loads the
assembled plugin through its public package import and runs `no-emoji` in ESLint.

`prefer-formatted-message` autofixes verified `useIntl()` JSX children, including
fragments. It manages component imports and preserves hook calls.

**Peer dep:** `eslint@9 || 10`

`no-literal-template-placeholder` rejects Mustache-style and printf placeholders
in ICU literal text, including plural/select branches and rich-text tags. Printf
tokens need no word boundaries; `%%` pairs are consumed as escapes. The rule is
enabled in `strict`.

`prefer-full-sentence` accepts an opt-in `allowlist` of exact `argument` names
and either a `prefix` or `suffix` word token. Matching is case-sensitive and
limited to plain/number arguments. Entries apply recursively inside ICU branches
and tags; they do not suppress whitespace or other adjacency diagnostics.
The default list is empty. Consumer configuration is also checked by
`:package_load_test` against the assembled plugin in ESLint.
Ordinal `#` affixes are accepted inside `selectordinal` branches, including nested
tags and selects. Nested plurals reset the context, so cardinal `#items` remains
invalid. Ordinary argument adjacency and whitespace checks are unchanged.

`enforce-default-message` accepts `literal` (require a static message) or
`anything` (require the property, allowing dynamic values). Both presets use
`literal`. Override with `['error', 'anything']` after the preset; severity-only
overrides retain inherited options. ESLint config-merging regressions live in
`tests/enforce-default-message.test.ts`.

## @formatjs/cli-lib

**Purpose:** Core library powering both the Node.js CLI and providing programmatic APIs.

**Key APIs:**

- `extract(files, options)` — Extract messages from source files
- `compile(messages, options)` — Compile translations to ICU format
- `compileFolder(inputDir, outputDir, options)` — Batch compilation

**Extractor support:**

- JavaScript, TypeScript, JSX, and TSX source use OXC, Rust uses syn, and Python
  uses Ruff through the native `formatjs_cli_napi` extractor.
- Vue, Svelte, Handlebars, and GTS/Glimmer keep small JavaScript container
  adapters. Embedded script fragments are sent to the same native extractor.
- Native JS/TS extraction unwraps parentheses and TypeScript wrappers around
  descriptors and declaration maps, and accepts quoted descriptor keys.
- Programmatic options such as callbacks, custom ID functions, pragma metadata,
  source locations, stdin, and custom formatters are applied around structured
  native results.

`cli-lib` has no runtime dependency on TypeScript or `@formatjs/ts-transformer`.
The native binding is required for extraction and compilation. Bazel tests supply
`packages/cli-lib/formatjs_cli_napi.node` as a runfile; the loader resolves it with
`@bazel/runfiles`. Published packages load the matching native npm package.

Node extraction limits concurrent file reads using `os.availableParallelism()`
or a positive integer `RAYON_NUM_THREADS`, matching the Rust worker policy.
Input read failures and cancelled reads reject regardless of `throws`, before
output is written. Only message-processing errors retain best-effort behavior.
`tests/unit/extract-concurrency.test.ts` simulates descriptor exhaustion and
checks that failed reads preserve an existing catalog or leave output absent.

**Pseudo-locale generation:** Creates fake translations for testing (XxLs, XxAc, XxHa, EnXa, EnXb)

**Engines:** Node >= 20.12.0

**Optional peer deps:** Vue, Svelte, @glimmer/syntax, content-tag

## @formatjs/cli

**Purpose:** Command-line interface wrapping cli-lib.

**Commands:**

- `formatjs extract` — Extract messages from source files
- `formatjs compile` — Compile translation files
- `formatjs compile-folder` — Batch compile a directory

The Rust CLI (`crates/formatjs_cli/`) is a 20.90x faster drop-in replacement in the checked-in extraction benchmark, with parallelized catalog parsing for large compile and structural verify workloads.

Rust extraction propagates input read errors, including invalid UTF-8 and
`EMFILE`, regardless of `--throws`. It preserves the underlying `io::Error` and
fails before writing output. Readable files with message-processing errors
still support best-effort extraction. `test_extract_read_errors_preserve_catalog`
covers a real read failure with and without an existing output catalog.

Empty string descriptions do not contribute to generated message ID hashes, matching the TypeScript transformer. Keep `description: ""` in extracted catalogs. Regression coverage lives in the Rust ID generator and CLI/unplugin conformance tests.

Extractors join the parts of a concatenated `defaultMessage` before they normalize its whitespace, so repeated whitespace across a `+` collapses like it does in a single literal. Conformance coverage lives in `packages/babel-plugin-formatjs/conformance-tests`.

## Utility Packages

### @formatjs/bigdecimal

BigInt-backed decimal arithmetic. Lightweight replacement for decimal.js, providing the arbitrary precision required by ECMA-402 NumberFormat for correct rounding behavior. Representation: `mantissa * 10^exponent` with special flags for NaN, Infinity, -0. No runtime dependencies.

### @formatjs/fast-memoize

Fork of the `fast-memoize` library. Used throughout for caching formatter instances and locale matching results.

### @formatjs/icu-skeleton-parser

Parses ICU number/datetime skeleton syntax (the `::` notation in MessageFormat) into `Intl.NumberFormatOptions` / `Intl.DateTimeFormatOptions`. Exports: `parseNumberSkeleton`, `parseDateTimeSkeleton`.

### @formatjs/utils

Collection of i18n utility functions: `canonicalizeCountryCode`, `defaultCurrency`, `defaultLocale`, `defaultTimezone`, `currencyMinorScale`.

### @formatjs/ecma376

ECMA-376 (Office Open XML) number format generation. Used for spreadsheet number formatting compatibility.

## Parser-backed message contracts

`enforce-message-types` is an opt-in ESLint rule. Its `generateTypes` option
(default false) annotates static `defineMessage(s)` calls imported from the core
or React Intl client/server entry points. Existing generated contracts are
checked even when generation for untyped calls is disabled. Neither preset
changes. Import aliases and namespace imports are resolved through lexical scope.

`message-types.ts` derives contracts from the ICU AST. It visits every branch,
merges repeated arguments, and reports incompatible formatted uses. Autofix
replaces the first contract generic, including handwritten types, without a marker.
It hoists MessageTag/MessageValue to normal type imports, reuses visible aliases,
and avoids collisions with bindings in the file. Helper results carry a required phantom symbol contract, including the default
empty contract;
legacy formatter overloads exclude that symbol so invalid typed calls cannot
fall back to permissive checking. Runtime descriptors remain plain objects.
React Intl client/server helpers share the core implementation.

Run focused ESLint, core Intl, and React Intl tests and their separate
`_typecheck` targets. Public behavior and limitations are documented in the
linter guide. Source contracts do not prove translation coverage or runtime
formatting success.

The same rule handles default, named, aliased, and namespace imports of
`IntlMessageFormat`. Constructor fixes annotate the class generic, preserve
runtime arguments, and read static `ignoreTag` from constructor options.
The formatter package owns shared contracts; ESLint only derives them from the
parser AST. Validate all four package `:all` targets, including explicit
TypeScript test checks, when changing this boundary.

Inline formatter calls receive the generated ICU contract as their first generic.
The formatter signature validates both descriptors and values without assertions
or runtime wrappers. Refreshes replace only the first generic and preserve the
optional second rich-output generic. Handwritten contracts are refreshed too;
descriptor assertions remain caller-owned.
The moduleSource option selects the public type import for wrapper-based call
sites; otherwise the first FormatJS import supplies it, with @formatjs/intl as
fallback. Tests compile and run generated inline syntax against public entrypoints.

The two placeholder rules share placeholder-checks.ts and the parser AST
collector. enforce-placeholders remains supported for JS and existing presets.
enforce-message-types falls back to the same inline checks for JS, JSX, Vue, and
untyped calls; verified/generated contracts delegate value checking to TypeScript.
Both accept ignoreList. Generated ignored fields are optional, including explicitly
listed extra names; their supplied values still have the derived types.
Use one rule per file to avoid duplicate diagnostics. Run the original placeholder
suite against both rules, plus generation and public type tests.

For explicitly annotated `defineMessages` variables, the rule replaces supported
descriptor maps with per-key `TypedMessageDescriptor` types. It refreshes the
annotation alongside the call generic, reusing hoisted imports. Generate readonly
catalog and argument properties and explicit declarations for `isolatedDeclarations`. Keys come from
actual messages, replacing broad index signatures, optional entries, and original
key constraints. This is a breaking change for generated annotations. Unsupported
annotations report a diagnostic without a fix.

Message contracts use readonly properties consistently for defineMessage(s),
inline formatMessage/$t calls, and IntlMessageFormat constructors, including
optional ignored arguments. No runtime freezing is introduced.

Empty helper contracts use the API defaults: autofix omits `defineMessage<{}>`,
all-empty `defineMessages` generics, and `TypedMessageDescriptor<{}>` annotations.
Explicit second metadata generics retain their first argument. Nonempty contracts
continue to be generated and refreshed from the ICU parser.
