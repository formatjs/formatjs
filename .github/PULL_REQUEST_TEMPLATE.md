<!-- What changed and why? Link any issue this resolves, e.g. "Fixes #123". -->

## Verification

<!-- Required: paste the actual `bazel test //...` summary output (target/test counts, elapsed time, and final pass/build result) as proof that the full test suite ran and passed. Affected-targets-only runs, checkboxes, prose claims, "not run" listings, and direct `vitest`/`tsc`/`cargo test`/`node` runs do not count; PRs without posted output proof are blocked. -->

## Checklist

See the [contribution standards](https://github.com/formatjs/formatjs/blob/main/CONTRIBUTING.md#pull-request-and-ai-assisted-contribution-standards).

- [ ] The PR title and commits follow Conventional Commits.
- [ ] I ran `bazel test //...` (full test suite, not just affected targets) and pasted the summary output above as proof. Direct `vitest`, `tsc`, `cargo test`, or `node` runs and prose claims do not count.
- [ ] Sibling implementations (TypeScript/Rust, all extractors) and translated docs are in sync, or I explained why they are not affected.
- [ ] I called out any change to formatted output, message IDs, default values, or lint errors.
