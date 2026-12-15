# Instructions for Agents (`packages/eslint-plugin-formatjs`)

Scope: this file applies to `packages/eslint-plugin-formatjs/`.

## Paired Implementation With `formatjs_linter`

`packages/eslint-plugin-formatjs` is paired with the native Rust implementation
in `crates/formatjs_linter` (also exposed via `formatjs lint` in
`crates/formatjs_cli`). Both implementations must remain in strict parity.

Any change to lint rules, rule options, presets (`recommended` / `strict`), or
message-extraction semantics here MUST also:

1. Update the corresponding implementation in `crates/formatjs_linter`.
2. Update the shared cross-implementation conformance tests under
   `crates/formatjs_linter/tests/`.

## Validation Commands

```bash
bazel test //packages/eslint-plugin-formatjs/...
bazel test //crates/formatjs_linter:formatjs_linter_test
bazel test //crates/formatjs_linter/tests:conformance_test
```
