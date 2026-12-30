<!-- What changed and why? Link any issue this resolves, e.g. "Fixes #123". -->

## Verification

<!-- Required: the exact `bazel test` commands you ran on all affected targets, and their results. PRs without them are blocked. -->

## Checklist

See the [contribution standards](https://github.com/formatjs/formatjs/blob/main/CONTRIBUTING.md#pull-request-and-ai-assisted-contribution-standards).

- [ ] The PR title and commits follow Conventional Commits.
- [ ] I ran `bazel test` on all affected targets and listed the commands and results above. Direct `vitest`, `tsc`, `cargo test`, or `node` runs do not count.
- [ ] Sibling implementations (TypeScript/Rust, all extractors) and translated docs are in sync, or I explained why they are not affected.
- [ ] I called out any change to formatted output, message IDs, default values, or lint errors.
