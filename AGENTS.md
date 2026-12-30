# Instructions for Agents

Scope: this file applies to the entire FormatJS repository.

## Start With The Knowledge Base

Use `knowledge-base/` for architecture details before making non-trivial
changes. The highest-signal entry points are:

- `knowledge-base/001-repo-layout.md` for repository structure, workspace import
  rules, linting, hooks, workflows, and common commands.
- `knowledge-base/001a-bazel-toolchain.md` for the Bazel, TypeScript, Gazelle,
  generated-data, and packaging model.
- `knowledge-base/002-ts-package-dependency-hierarchy.md` and
  `knowledge-base/003-rust-crate-dependency-hierarchy.md` for dependency
  direction.
- `knowledge-base/007-package-intl-polyfills.md` plus `007a` through `007l` for
  polyfill data pipelines.
- `knowledge-base/010-script-conventions.md` for TypeScript generator and CLI
  script shape.
- `knowledge-base/011-generated-packages.md` for `@formatjs_generated/*`.
- `knowledge-base/012-documentation-site.md` for the static Vite/React/MDX
  documentation site and GitHub Pages deployment.

Treat files under `knowledge-base/migrations/` as historical plans unless the
live BUILD files confirm that the plan is still current.

## Hard Rules

- Never run `bazel clean` or `bazel clean --expunge` unless the user explicitly
  asks for it.
- Use Bazel for builds, tests, generated files, package assembly, and release
  binaries. Do not replace Bazel paths with ad hoc `npm`, `yarn`, `pnpm`,
  Cargo, or shell build paths.
- Run `bazel test //...` (the full repository test suite, not just affected
  targets or subsets) before opening or updating a PR, and post proof in the PR
  description by pasting the actual `bazel test //...` summary output
  (target/test counts, elapsed time, and final pass/build result). A checked box
  or prose claim like "all tests pass" does not count, nor do partial/affected
  target runs, direct `vitest`/`tsc`/`cargo test`/`node` runs, or listing
  targets as "not run". If you cannot run `bazel test //...`, do not open the
  PR.
- During local iteration, run focused targets first for faster feedback, then
  run the full `bazel test //...` before opening or updating the PR.
- Run `bazel run //:gazelle` after TypeScript import graph or BUILD ownership
  changes.
- Use `bazel run -c opt` for Rust benchmarks; debug-mode timings are not useful.
- Keep generated TypeScript data in Bazel outputs through
  `generate_package_file()` / `formatjs_generated_package()` unless the repo
  already uses a checked-in Rust generated file path.
- Do not guess transitioned Bazel output paths. Use
  `bazel cquery --output=files <target>` when an exact artifact path matters.

## Common Commands

```bash
pnpm install
bazel build //...
bazel test //...
bazel test //packages/intl-localematcher:unit_test --test_output=all
bazel run //:gazelle
bazel run //docs:serve
bazel query 'kind(test, //packages/...)'
pnpm format
```

Root package scripts mostly delegate to Bazel. `pnpm install` is for dependency
installation; build and test work should still go through Bazel targets.

## Repository Shape

- `packages/` contains npm packages: polyfills, parsers, framework integrations,
  CLIs, and developer tooling.
- `crates/` contains Rust crates: Intl/Temporal implementations (`intl_*`,
  `temporal`), parser/CLI mirrors, and PyO3 Python bindings (`*_python`).
- `native/hermes/` contains the Hermes JSI/C++ native Intl and Temporal runtime
  backed by the Rust crates.
- `python/` contains Python packages (`intl`, `temporal`, `icu_*`) backed by
  `crates/*_python`.
- `tools/` contains Bazel macros and TypeScript build/generation helpers.
- `docs/` is the static Vite/React/MDX documentation site.
- `packages/generated/` and package-local generated-package targets feed
  `@formatjs_generated/*` data packages.
- `conformance-tests/` and package integration tests compare behavior against
  standards, ICU4J, JavaScript implementations, and Rust implementations.

## Bazel And TypeScript

The repo uses Bazel with bzlmod. `formatjs_library()` and `formatjs_test()` are
the local wrappers for TypeScript libraries and tests; Gazelle emits abstract
`ts_library` / `ts_test` rules and root `BUILD.bazel` maps them to those
wrappers.

Published packages use this rough pipeline:

```text
sources -> typecheck -> Rolldown bundle + d.ts bundle -> validation tests -> npm package
```

Internal TypeScript packages use typechecking plus per-file OXC transpilation.
Keep typechecking, transpilation, bundling, and package assembly as separate
Bazel concerns.

`tools/tsconfig.bzl` is the source of truth for TypeScript configs. Root
`tsconfig.json` is generated from it. Do not hand-tune package tsconfigs without
checking the generator path.

## Imports And Package Boundaries

- Root `package.json` defines `#packages/*` subpath imports.
- Internal package imports should be deep imports with runtime `.js`
  extensions, for example:

  ```ts
  import {GetOption} from '#packages/ecma402-abstract/GetOption.js'
  ```

- Do not add barrel `index.ts` exports for internal packages such as
  `ecma402-abstract`. Barrel exports are for public-facing packages.
- `ecma402-abstract` is internal and is not published to npm. It is consumed via
  `#packages/ecma402-abstract/...` and split across composite Bazel
  subpackages.
- Respect dependency layering from `knowledge-base/002-*`: lower layers should
  not depend on higher-level formatters, integrations, or CLI packages.

## Generated Data Packages

`@formatjs_generated/*` packages contain CLDR, IANA timezone, Unicode, collation,
and supported-locale data generated by Bazel. They are linked into
`node_modules` through `link_all_generated_packages()`.

When adding generated data:

1. Put generator scripts in the owning `packages/*/scripts/` Bazel package.
2. Use `generate_package_file()` for generated `.ts` outputs.
3. Add files to the relevant `formatjs_generated_package()`.
4. Regenerate the registry with `./scripts/generate_generated_packages.sh` when
   package targets are added or removed.
5. Import from `@formatjs_generated/<package>/<file>.js`.
6. Add `//:node_modules/@formatjs_generated/<package>` to Bazel deps.
7. Run `bazel run //:gazelle`.

Generated packages are bundled inline into published packages; they should not
be externalized by Rolldown.

- Derive keys and thresholds in CLDR extraction scripts from the CLDR data; do
  not hardcode upper bounds. Keep the TypeScript types aligned with the
  extracted shape without casts.

## Polyfills And ECMA-402

Polyfills should follow ECMA-402 and the relevant LDML/CLDR behavior. Check the
specific `knowledge-base/007*.md` file before changing a polyfill data pipeline.

Shared expectations:

- Exports normally include `index`, `polyfill`, `polyfill-force`, and
  `should-polyfill`.
- Locale data must stay tree-shakeable when the package uses per-locale dynamic
  loading.
- Dynamic per-locale packages include numberformat, datetimeformat,
  pluralrules, displaynames, listformat, and relativetimeformat.
- Static-data packages include durationformat, segmenter, locale,
  getcanonicallocales, supportedvaluesof, and collator.
- Most polyfills depend on `ecma402-abstract` and `intl-localematcher`;
  numberformat, datetimeformat, and pluralrules also use `bigdecimal`.
- Validate with focused unit tests plus conformance or generated-data tests when
  behavior or data changes.
- Keep TypeScript (`packages/`), Rust (`crates/`), Python (`python/`), and
  Hermes (`native/hermes/`) in parity whenever a spec, polyfill, parser, or
  Temporal behavior changes. Regenerate checked-in Rust generated data (for
  example `bazel run //crates/intl_supportedvaluesof:values`,
  `bazel run //crates/intl_locale:data`), update unit/conformance tests across
  every implementation exposing the API, and run their Bazel test targets.
- For `Intl.*` behavior fixes, check both the TypeScript (`packages/`) and Rust
  (`crates/`) implementations and verify against ICU/Node across locales,
  including non-Gregorian calendars for `DateTimeFormat`. Lock in regressions
  with the ICU4J/ICU4C conformance oracle tests when applicable.

## Rust And CLI

The Rust crates mirror key TypeScript functionality:

- `formatjs_icu_skeleton_parser` mirrors `@formatjs/icu-skeleton-parser`.
- `formatjs_icu_messageformat_parser` mirrors
  `@formatjs/icu-messageformat-parser` and also has a WASM path.
- `formatjs_linter` mirrors `eslint-plugin-formatjs`.
- `formatjs_cli` is the Rust CLI implementation for extract, compile,
  compile-folder, verify, and lint.

### Extraction And ID Parity

When changing extraction, JSX parsing, linting, or ID generation, verify that
`formatjs_cli`, `babel-plugin-formatjs`, `ts-transformer`, `unplugin`, and
`eslint-plugin-formatjs` / `formatjs_linter` still agree on the same input. Flag
changes to output, message IDs, or lint errors in the PR description so they
reach the release notes and get the right semver bump.

### Linter Parity (`eslint-plugin-formatjs` and `formatjs_linter`)

`packages/eslint-plugin-formatjs` and `crates/formatjs_linter` are paired
implementations of the same lint rule set. Whenever you add, remove, or modify
lint rules, rule options, presets (`recommended` / `strict`), or
message-extraction semantics in either implementation:

- Update BOTH `packages/eslint-plugin-formatjs` and `crates/formatjs_linter`.
- Update the shared cross-implementation conformance tests to cover the change.
- Run the full parity test suite before finishing:

```bash
bazel test //crates/formatjs_linter/tests:conformance_test //crates/formatjs_linter:formatjs_linter_test //packages/eslint-plugin-formatjs/...
```

Keep `Cargo.lock` in sync whenever adding workspace crates or changing workspace
dependencies; CI validates lockfile consistency with `cargo metadata --locked`.

Use Bazel targets for Rust validation and release binaries. Useful focused
targets include:

```bash
bazel test //crates/formatjs_cli:formatjs_cli_test
bazel test //crates/formatjs_linter:formatjs_linter_test
bazel test //crates/formatjs_linter/tests:conformance_test
bazel test //packages/cli/integration-tests:conformance_test
bazel run -c opt //crates/icu_messageformat_parser:parser_bench -- --bench
```

Release Please owns version/changelog PRs and GitHub release creation. It calls
`.github/workflows/release.yml` with released npm package paths for npm Trusted
Publishing. Rust crate releases publish through
`.github/workflows/crates-release.yml` with crates.io trusted publishing. For
`formatjs_cli` binary artifacts, stay on the Bazel release path in
`.github/workflows/rust-cli-release.yml` and
`crates/formatjs_cli/release_binary.bzl`; that workflow uploads binaries and
checksums to the Release Please-created `formatjs_cli_v<version>` release
without replacing changelog notes. Keep `crates/formatjs_cli/Cargo.toml`,
`Cargo.lock`, and Bazel version metadata in sync, and verify the built binary's
`--version`.

## Scripts And Generators

For TypeScript scripts in `tools/` or `packages/*/scripts/`:

- Keep build-time scripts in their own Bazel package.
- Define a typed `Args` interface and parse flags with `parseArgs` from
  `node:util`. Declare every flag callers pass; unknown flags are errors.
- Put logic in `main(args: Args)`.
- Use an `import.meta.filename === process.argv[1]` entrypoint guard.
- Declare repeatable flags with `multiple: true` and type them as `string[]`.
- Use real parsers for structured formats such as XML. Do not parse XML with
  tag or attribute regexes.

## Formatting, Hooks, And Commits

Formatting and linting are enforced by lefthook, oxfmt, oxlint, ast-grep,
buildifier, rustfmt, and commitlint. Generated package manifest ordering and
dependency ranges come from `tools/package_json_policy.bzl`. `pnpm format` runs
the pre-commit hook stack for all files.

Commit messages use Conventional Commits:

```text
<type>(<scope>): <subject>
```

Use the full package name from `package.json` for scopes, a Rust crate name for
crate changes, or `deps` for repo-wide dependency/internal maintenance.
`@formatjs/ecma402-abstract` is not a valid commit scope because it is not an
npm package.

## Reviewing Pull Requests

Hold PRs to the standards in `CONTRIBUTING.md`.

- **Block PRs without posted `bazel test //...` proof.** Do not approve or merge
  a PR unless `bazel test //...` (the full test suite) ran and passed and the PR
  description includes posted proof (the actual `bazel test //...` summary
  output with target/test counts, elapsed time, and final pass/build result).
  Request changes if output proof is missing, replaced by a checkbox or prose
  claim, partial/affected-targets-only, listed as "not run", or replaced by
  direct `vitest`, `tsc`, `cargo test`, or `node` runs. Maintainers may close
  these PRs without review.
- **CI approval is a trust boundary.** On a fork PR, a GitHub **Approve** review
  starts BuildBuddy runs with credentials, and **Approve workflows to run**
  starts GitHub Actions. Do neither until you have read every changed line if
  the PR touches `.github/`, `BUILD.bazel`, `*.bzl`, `tools/`, `scripts/`,
  `package.json`, lockfiles, or other build and CI config such as `.bazelrc`,
  `MODULE.bazel`, `buildbuddy.yaml`, or `patches/`. Read again after new commits.
- **Verify, don't trust PR prose.** Check claims in the description against the
  code, ICU/Node oracles, and tests. A claim that tests passed is not evidence.

## Documentation

When a shipped API, workflow, generated-data model, or CLI behavior changes,
update both public docs and the relevant `knowledge-base/` page. For docs-page
additions, remember that `docs:sitemap_test` may require regenerating the
sitemap with `bazel run //docs:sitemap`.

- Apply code-snippet and example fixes in `docs/src/docs/` to all 8 translated
  locales under `docs/src/docs-i18n/<locale>/` too. English is only a fallback
  when a translated file is missing.
