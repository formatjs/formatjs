# Instructions for Agents (`crates/formatjs_linter`)

Scope: this file applies to `crates/formatjs_linter/`.

## Paired Implementation With `eslint-plugin-formatjs`

`crates/formatjs_linter` is the native Rust mirror of
`packages/eslint-plugin-formatjs` (also exposed via `formatjs lint` in
`crates/formatjs_cli`). Both implementations must remain in strict parity.

Any change to lint rules, rule options, presets (`recommended` / `strict`), or
message-extraction semantics here MUST also:

1. Update the corresponding implementation in `packages/eslint-plugin-formatjs`.
2. Update the shared cross-implementation conformance tests under
   `crates/formatjs_linter/tests/`.
3. Keep `Cargo.lock` in sync if `Cargo.toml` dependencies change (validated by
   `cargo metadata --locked` in CI).

## Validation Commands

```bash
bazel test //crates/formatjs_linter:formatjs_linter_test
bazel test //crates/formatjs_linter/tests:conformance_test
bazel test //packages/eslint-plugin-formatjs/...
bazel test //crates/formatjs_cli:formatjs_cli_test
```
