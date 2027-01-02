# Change Log

All notable changes to this project will be documented in this file.
See [Conventional Commits](https://conventionalcommits.org) for commit guidelines.

## [6.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@6.0.0...@formatjs/ts-transformer@6.0.1) (2027-01-02)


### Bug Fixes

* **@formatjs/ts-transformer:** keep spread attributes of JSX messages ([#8705](https://github.com/formatjs/formatjs/issues/8705)) ([ce3ad6e](https://github.com/formatjs/formatjs/commit/ce3ad6eb4c74daf6fc71c3a29d59e8d0cfad9eea))
* standardize object description ID generation across extractors ([#8735](https://github.com/formatjs/formatjs/issues/8735)) ([73479f9](https://github.com/formatjs/formatjs/commit/73479f91a1454dde9b5432736955682ac15b110a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.25

## [6.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@5.0.0...@formatjs/ts-transformer@6.0.0) (2026-12-29)


### ⚠ BREAKING CHANGES

* HTML entities in JSX attributes, such as `defaultMessage="Fish &amp; chips"`, are now decoded the way JSX compilers decode them before message IDs are generated ([#8682](https://github.com/formatjs/formatjs/issues/8682)). Generated IDs change for messages with such entities. Upgrade `formatjs extract` (`@formatjs/cli`, `@formatjs/cli-lib` or `formatjs_cli`), `@formatjs/ts-transformer` and `@formatjs/unplugin` together, then extract messages again and update translation catalogs. The `enforce-id` rule in `formatjs_linter` expects the new IDs.

### Bug Fixes

* **@formatjs/ts-transformer:** decode entities in JSX attributes in all extractors ([#8682](https://github.com/formatjs/formatjs/issues/8682)) ([50dede0](https://github.com/formatjs/formatjs/commit/50dede02c241015ae751d624667803176d4a7182)), closes [#8671](https://github.com/formatjs/formatjs/issues/8671)
* **@formatjs/ts-transformer:** keep defineMessages ids with their own keys ([#8623](https://github.com/formatjs/formatjs/issues/8623)) ([c749723](https://github.com/formatjs/formatjs/commit/c74972346d204b5d1f09b45ee06ee361f227e47f))


### Documentation

* add migration notes for JSX entity decoding in message IDs ([#8684](https://github.com/formatjs/formatjs/issues/8684)) ([eb39aaa](https://github.com/formatjs/formatjs/commit/eb39aaa130c6b3bebe1603a632da7188245614e2))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.24

## [5.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.5.3...@formatjs/ts-transformer@5.0.0) (2026-12-19)


### ⚠ BREAKING CHANGES

* **@formatjs/ts-transformer:** `@formatjs/ts-transformer` now uses TypeScript 7.1's `typescript/ast`, `typescript/ast/factory`, and `typescript/sync` APIs as a standalone source-to-source `transform(sourceText, opts)` / `transformSourceFile(sf, opts)` transform instead of the removed TS <= 6 `TransformerFactory` API. The `ts-jest-integration` subpath export, `ts-jest`, `ts-loader`, and the `@typescript/typescript6` compatibility shim have been removed across the repository.

### Features

* **@formatjs/ts-transformer:** upgrade to TypeScript 7.1.2 and drop TS 6 ([#8527](https://github.com/formatjs/formatjs/issues/8527)) ([3b8872a](https://github.com/formatjs/formatjs/commit/3b8872a225a462aa028bfa85f54e3d0f873f3273))

## [4.5.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.5.2...@formatjs/ts-transformer@4.5.3) (2026-11-08)


### Bug Fixes

* **@formatjs/icu-messageformat-parser:** preserve literal escapes with rawValue ([#7891](https://github.com/formatjs/formatjs/issues/7891)) ([2b4c635](https://github.com/formatjs/formatjs/commit/2b4c6354e7ab8f5b58415eb89bb0620a45d25701))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.23

## [4.5.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.5.1...@formatjs/ts-transformer@4.5.2) (2026-10-31)


### Bug Fixes

* **deps:** update dependency node to v26 ([#7724](https://github.com/formatjs/formatjs/issues/7724)) ([5d09be2](https://github.com/formatjs/formatjs/commit/5d09be28a817d3967213c01ba3c090c52db6afcc))

## [4.5.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.5.0...@formatjs/ts-transformer@4.5.1) (2026-10-19)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.22

## [4.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.22...@formatjs/ts-transformer@4.5.0) (2026-10-05)


### Features

* **@formatjs/ts-transformer:** support `[content]` in `idInterpolationPattern` ([#7530](https://github.com/formatjs/formatjs/issues/7530)) ([cb514c4](https://github.com/formatjs/formatjs/commit/cb514c466df26a4c5b05bd1dd6397ea445164e4d))


### Bug Fixes

* **@formatjs/ts-transformer:** interpolate ID placeholders in a single pass ([#7527](https://github.com/formatjs/formatjs/issues/7527)) ([3139c32](https://github.com/formatjs/formatjs/commit/3139c32ca17dbef0d60fd4a8daa0d5216243b5d2))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.21

## [4.4.22](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.21...@formatjs/ts-transformer@4.4.22) (2026-09-19)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.20

## [4.4.21](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.20...@formatjs/ts-transformer@4.4.21) (2026-09-15)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.19

## [4.4.20](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.19...@formatjs/ts-transformer@4.4.20) (2026-09-12)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.18

## 4.4.19 (2026-08-07)

## What's Changed
* chore(deps): update dependency svelte to v5.56.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6940
* chore(deps): update dependency ts-jest to v29.4.12 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6941
* chore(deps): update radix-ui-primitives monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6942
* chore(deps): update dependency rolldown-plugin-dts to v0.27.14 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6947
* chore(deps): update radix-ui-primitives monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6948
* chore(deps): update tailwindcss monorepo to v4.3.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6949
* chore(deps): update vue monorepo to v3.5.40 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6950
* chore(deps): update dependency svelte to v5.56.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6951
* chore(deps): update radix-ui-primitives monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6952
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.19 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6953
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6954
* chore(deps): update dependency fs-extra to v11.4.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6959
* chore(deps): update dependency happy-dom to v20.11.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6960
* chore(deps): update dependency lucide-react to v1.27.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6963
* chore(deps): update dependency oxlint to v1.75.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6964
* fix(formatjs_cli): extract id-only messages by @longlho in https://github.com/formatjs/formatjs/pull/6962
* chore(deps): update dependency tinybench to v6.1.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6966
* chore(deps): update dependency webpack to v5.109.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6967
* chore(deps): update dependency rollup to v4.62.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6970
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6955
* docs: add internationalization best practices by @longlho in https://github.com/formatjs/formatjs/pull/6972
* docs: add i18n best practices skill by @longlho in https://github.com/formatjs/formatjs/pull/6973
* feat(formatjs_icu_messageformat): add Rust message formatter by @longlho in https://github.com/formatjs/formatjs/pull/6974
* feat(formatjs_intl): add Rust intl runtime by @longlho in https://github.com/formatjs/formatjs/pull/6975
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6977
* Documented how to use ember-intl by @ijlee2 in https://github.com/formatjs/formatjs/pull/6946
* fix: support Rust 1.92 in new intl crates by @longlho in https://github.com/formatjs/formatjs/pull/6978
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6979
* fix: queue crate release workflows by @longlho in https://github.com/formatjs/formatjs/pull/6980
* docs: document Rust support by @longlho in https://github.com/formatjs/formatjs/pull/6981
* feat(formatjs_intl): add message fallbacks by @longlho in https://github.com/formatjs/formatjs/pull/6982
* chore(deps): update dependency @vitejs/plugin-react to v6.0.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6983
* chore(deps): update dependency @rspack/core to v2.1.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6986
* feat(formatjs_intl): support precompiled catalogs by @longlho in https://github.com/formatjs/formatjs/pull/6985
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6984
* chore(deps): update dependency webpack to v5.109.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6987
* build: remove root npmrc by @longlho in https://github.com/formatjs/formatjs/pull/6988
* fix: skip unpublished Rust crates by @longlho in https://github.com/formatjs/formatjs/pull/6992
* chore(deps): update rust crate serde_json to v1.0.151 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6945
* chore(deps): update rust crate serde to v1.0.229 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6944
* chore(deps): update rust crate anyhow to v1.0.104 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6943
* fix(deps): update rust crate base64 to 0.23 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6971
* chore(deps): update rust crate fast-glob to v1.1.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6969
* chore(deps): update rust crate proc-macro2 to v1.0.107 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6990
* fix: handle Cargo publish and merge options by @longlho in https://github.com/formatjs/formatjs/pull/6993
* chore(deps): update pnpm to v11.18.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6968
* chore(deps): update rust crate quote to v1.0.47 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6995
* chore(deps): update rust crate syn to v2.0.119 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6996
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6999
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.20 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6998
* chore(deps): update dependency rolldown to v1.2.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6965
* chore(deps): update dependency eslint to v10.8.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6957
* fix(deps): update react monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6956
* chore(deps): update dependency lucide-react to v1.28.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7001
* chore(deps): update dependency codescythe to ^0.10.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7000
* chore(deps): update dependency oxlint to v1.76.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7003
* chore(deps): update dependency vite to v8.2.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7007
* fix(formatjs_cli): fail on input resolution errors by @longlho in https://github.com/formatjs/formatjs/pull/7005
* feat(formatjs_intl): add extractable format_message macro by @longlho in https://github.com/formatjs/formatjs/pull/7018
* fix(deps): update rust crate syn to v3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7017
* fix(deps): update dependency babel-plugin-formatjs to v13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7014
* chore(deps): update actions/stale action to v11 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7011

## New Contributors
* @ijlee2 made their first contribution in https://github.com/formatjs/formatjs/pull/6946

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.18...@formatjs/ts-transformer@4.4.19


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.17

## 4.4.18 (2026-07-30)

## What's Changed
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.17 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6885
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6886
* chore(deps): update dependency vite to v8.1.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6887
* chore(deps): update dependency @babel/types to v8.0.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6888
* chore(deps): update dependency lucide-react to v1.24.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6889
* fix(@formatjs/intl-datetimeformat): apply Date method defaults by @longlho in https://github.com/formatjs/formatjs/pull/6893
* chore(deps): update rust crate regex to v1.13.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6890
* chore(deps): update pnpm to v11.11.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6892
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6894
* fix(@formatjs/unplugin): parse module ids with queries by @longlho in https://github.com/formatjs/formatjs/pull/6896
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.18 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6900
* fix(deps): update dependency babel-plugin-formatjs to v11.3.16 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6899
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6898
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6901
* chore(deps): update dependency fast-xml-parser to v5.10.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6902
* chore(deps): update dependency rolldown-plugin-dts to v0.27.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6904
* chore(deps): update dependency rolldown-plugin-dts to v0.27.9 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6905
* chore(deps): update dependency oxlint to v1.74.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6911
* chore(deps): update dependency svelte to v5.56.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6914
* chore(deps): update dependency @rspack/core to v2.1.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6913
* chore(deps): update dependency fast-xml-parser to v5.10.1 [security] by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6920
* chore(deps): update dependency rolldown-plugin-dts to v0.27.11 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6922
* chore(deps): update dependency svelte to v5.56.6 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6923
* chore(deps): update dependency vite to v8.1.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6924
* fix: repair corrupted `patches/typescript@7.0.2.patch` by @andersk in https://github.com/formatjs/formatjs/pull/6929
* fix(babel-plugin-formatjs): stop enabling JSX syntax implicitly by @andersk in https://github.com/formatjs/formatjs/pull/6930
* test(@formatjs/intl-datetimeformat): cover ar-EG locale data by @longlho in https://github.com/formatjs/formatjs/pull/6933
* feat: upgrade CLDR to 48.2.0 by @longlho in https://github.com/formatjs/formatjs/pull/6934
* fix(@formatjs/intl): include context in missing id errors by @longlho in https://github.com/formatjs/formatjs/pull/6935
* fix(deps): make native release deps host-independent by @longlho in https://github.com/formatjs/formatjs/pull/6936
* fix(icu-messageformat-parser): preserve plural context in tags by @eoinest in https://github.com/formatjs/formatjs/pull/6908
* chore(deps): update rust crate regex to v1.13.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6926
* chore(deps): update rust crate clap to v4.6.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6925
* chore(deps): update dependency oxfmt to ^0.60.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6910
* chore(deps): update dependency bazel to v9.2.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6906
* chore(deps): update napi-rs by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6903
* fix(deps): update dependency typescript to v7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6882
* chore(deps): update actions/setup-node action to v7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6909
* chore(deps): update dependency eslint to v10.7.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6897
* chore(deps): update dependency @rspack/core to v2.1.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6937
* fix(deps): update oxc to 0.141 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6915
* chore(deps): update dependency rolldown-plugin-dts to v0.27.13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6939
* chore(deps): update dependency @vitejs/plugin-react to v6.0.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6938

## New Contributors
* @eoinest made their first contribution in https://github.com/formatjs/formatjs/pull/6908

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.17...@formatjs/ts-transformer@4.4.18


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.16

## 4.4.17 (2026-07-16)

## What's Changed
* docs: add Korean (ko-KR) to homepage live demo by @moduvoice in https://github.com/formatjs/formatjs/pull/6858
* chore(deps): update OXC packages to 0.138 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6826
* chore(deps): update dependency oxfmt to ^0.57.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6824
* chore(deps): update dependency eslint to v10.6.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6821
* chore(deps): update rust crate anyhow to v1.0.103 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6861
* fix(deps): align NAPI runtime and derive by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6862
* fix(deps): update dependency babel-plugin-formatjs to v11.3.14 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6863
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.16 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6864
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6865
* chore(deps): update actions/checkout action to v7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6867
* chore(deps): update jest monorepo to v30 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6868
* fix(deps): restore Jest 29 compatibility by @longlho in https://github.com/formatjs/formatjs/pull/6872
* chore(deps): update dependency rolldown to v1.1.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6860
* fix(deps): update oxc to 0.139 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6870
* feat(babel-plugin-formatjs): require Babel 8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6869
* chore(deps): adopt TypeScript 7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6819
* chore(deps): update dependency oxfmt to ^0.58.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6875
* chore(deps): update dependency rolldown-plugin-dts to ^0.27.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6825
* chore(deps): update pnpm to v11.10.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6866
* chore(deps): update dependency rolldown to v1.1.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6878
* fix(deps): update example TypeScript to v7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6881
* fix(icu_messageformat_parser): dedupe structural variables by @longlho in https://github.com/formatjs/formatjs/pull/6883
* fix(deps): update dependency babel-plugin-formatjs to v11.3.15 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6884

## New Contributors
* @moduvoice made their first contribution in https://github.com/formatjs/formatjs/pull/6858

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.16...@formatjs/ts-transformer@4.4.17


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.15

## 4.4.16 (2026-07-11)

## What's Changed
* fix(@formatjs/icu-skeleton-parser): map e/c weekday counts 4/5/6 to long/narrow/short by @spokodev in https://github.com/formatjs/formatjs/pull/6852
* fix(deps): materialize published package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6844
* feat(@formatjs/intl-datetimeformat): update IANA timezone database to 2026c by @longlho in https://github.com/formatjs/formatjs/pull/6854
* build(@formatjs/intl-datetimeformat): make tzdata generation hermetic by @longlho in https://github.com/formatjs/formatjs/pull/6855
* fix(deps): update package manifests in release PRs by @longlho in https://github.com/formatjs/formatjs/pull/6856
* docs: update upgrade guide to reflect relaxed React 18 support by @yslpn in https://github.com/formatjs/formatjs/pull/6818

## New Contributors
* @yslpn made their first contribution in https://github.com/formatjs/formatjs/pull/6818

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.15...@formatjs/ts-transformer@4.4.16


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.14

## 4.4.15 (2026-07-09)

## What's Changed
* chore(deps): update rust crate regex to v1.12.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6813
* chore(deps): update rust crate napi to v3.9.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6812
* fix(deps): update dependency babel-plugin-formatjs to v11.3.13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6815
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.15 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6816
* fix(deps): update dependency react-intl to v10.1.13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6820
* fix(deps): update rust crate oxc_data_structures to 0.137 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6830
* chore(deps): fix pnpm install warnings by @longlho in https://github.com/formatjs/formatjs/pull/6833
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6831
* feat(@formatjs/unplugin): add rsbuild adapter by @longlho in https://github.com/formatjs/formatjs/pull/6838
* fix(@formatjs/intl-relativetimeformat): honor numberingSystem option by @greymoth-jp in https://github.com/formatjs/formatjs/pull/6835
* fix(@formatjs/icu-messageformat-parser): coalesce adjacent syntax chars when escaping by @spokodev in https://github.com/formatjs/formatjs/pull/6837
* chore: apply pre-commit cleanup by @longlho in https://github.com/formatjs/formatjs/pull/6841
* fix(@formatjs/cli-lib): handle fast-glob esm import by @longlho in https://github.com/formatjs/formatjs/pull/6845
* fix(@formatjs/intl-datetimeformat): honor hour12 with timeStyle by @longlho in https://github.com/formatjs/formatjs/pull/6846
* fix(formatjs_cli): parse JSX in JavaScript extract inputs by @longlho in https://github.com/formatjs/formatjs/pull/6850

## New Contributors
* @greymoth-jp made their first contribution in https://github.com/formatjs/formatjs/pull/6835
* @spokodev made their first contribution in https://github.com/formatjs/formatjs/pull/6837

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.14...@formatjs/ts-transformer@4.4.15


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.13

## 4.4.14 (2026-06-25)

## What's Changed
* ci: pass repository to release workflow dispatch by @longlho in https://github.com/formatjs/formatjs/pull/6740
* fix(formatjs_cli): build native packages in opt mode by @longlho in https://github.com/formatjs/formatjs/pull/6744
* fix(@formatjs/cli-lib): support Alpine native bindings by @longlho in https://github.com/formatjs/formatjs/pull/6743
* fix(deps): use Bazel graph for native release propagation by @longlho in https://github.com/formatjs/formatjs/pull/6747
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6745
* chore(deps): update dependency svelte to v5.56.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6741
* chore(deps): update commitlint monorepo to v21.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6748
* chore(deps): update dependency lefthook to v2.1.9 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6749
* fix(formatjs_cli_napi): build musl packages with bazel by @longlho in https://github.com/formatjs/formatjs/pull/6754
* fix(formatjs_cli_napi): package musl runtime library by @longlho in https://github.com/formatjs/formatjs/pull/6756
* ci(formatjs_cli): build release artifacts in opt mode by @longlho in https://github.com/formatjs/formatjs/pull/6757
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6755
* chore(deps): update dependency rolldown-plugin-dts to v0.25.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6750
* chore(deps): update eslint monorepo to v10.4.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6751
* chore(deps): update vue monorepo to v3.5.35 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6753
* chore(deps): update rspack monorepo to v2.0.6 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6752
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260603.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6765
* chore(deps): update dependency svelte to v5.56.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6766
* chore(deps): update dependency vue-eslint-parser to v10.4.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6769
* chore(deps): update dependency vite to v8.0.16 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6768
* chore(deps): update oxc dependencies to 0.134 by @longlho in https://github.com/formatjs/formatjs/pull/6764
* chore(deps): update dependency bazel to v9.1.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6773
* fix(@formatjs/intl-datetimeformat): honor numberingSystem option by @longlho in https://github.com/formatjs/formatjs/pull/6775
* fix(deps): update react monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6774
* chore(deps): update dependency oxfmt to ^0.53.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6777
* chore(deps): update vitest monorepo to v4.1.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6772
* chore(deps): update typescript-eslint monorepo to v8.61.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6771
* chore(deps): update dependency oxc-parser to ^0.134.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6776
* chore(deps): update dependency rolldown to v1.1.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6779
* chore(deps): update react monorepo to v19.2.16 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6778
* chore(deps): remove unused root dependencies by @longlho in https://github.com/formatjs/formatjs/pull/6782
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6770
* fix(@formatjs/intl-durationformat): respect numberingSystem option by @longlho in https://github.com/formatjs/formatjs/pull/6795
* fix(babel-plugin-formatjs): respect throws false for extraction errors by @longlho in https://github.com/formatjs/formatjs/pull/6798
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6797
* fix(react-intl): support react 18 peer range by @longlho in https://github.com/formatjs/formatjs/pull/6800
* test(react-intl): add React 17 typecheck fixture by @longlho in https://github.com/formatjs/formatjs/pull/6805
* test(react-intl): add React 16.8 typecheck fixture by @longlho in https://github.com/formatjs/formatjs/pull/6806
* fix(react-intl): support React 18+ consumers by @longlho in https://github.com/formatjs/formatjs/pull/6807
* fix(@formatjs/icu-messageformat-parser): print plural/select branches in canonical order by @Amund211 in https://github.com/formatjs/formatjs/pull/6802
* chore(deps): update dependency esbuild to v0.28.1 [security] by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6793
* chore(deps): update dependency oxlint to v1.70.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6786
* chore(deps): update dependency happy-dom to v20.10.6 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6784
* chore(deps): update pnpm to v11.8.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6790
* chore(deps): update dependency semver to v7.8.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6788
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260618.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6783
* chore(deps): update dependency lucide-react to v1.21.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6785
* chore(deps): update dependency @vue/test-utils to v2.4.11 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6787
* chore(deps): update dependency ts-loader to v9.6.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6781
* chore(deps): update dependency svelte to v5.56.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6789
* chore(deps): update dependency @rspack/core to v2.0.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6808
* build(deps): bump vite from 8.0.0 to 8.1.0 by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6803
* build(deps): bump esbuild from 0.28.0 to 0.28.1 by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6792
* chore(deps): update react monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6811
* chore(deps): update dependency rolldown to v1.1.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6810

## New Contributors
* @Amund211 made their first contribution in https://github.com/formatjs/formatjs/pull/6802

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.13...@formatjs/ts-transformer@4.4.14


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.12

## 4.4.13 (2026-06-05)

## What's Changed
* build: fix release-please multiline outputs by @longlho in https://github.com/formatjs/formatjs/pull/6726
* chore(deps): update pnpm to v11.4.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6727
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260527.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6729
* build: remove checked-in package intradeps by @longlho in https://github.com/formatjs/formatjs/pull/6728
* fix(formatjs_cli): support loader-utils id templates by @longlho in https://github.com/formatjs/formatjs/pull/6731
* fix(@formatjs/cli-lib): extract Svelte FormattedMessage components by @longlho in https://github.com/formatjs/formatjs/pull/6732
* fix(deps): publish generated workspace packages by @longlho in https://github.com/formatjs/formatjs/pull/6734
* chore(deps): isolate React Intl example workspaces by @longlho in https://github.com/formatjs/formatjs/pull/6737
* fix: normalize Unicode whitespace for generated ids by @longlho in https://github.com/formatjs/formatjs/pull/6736


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.12...@formatjs/ts-transformer@4.4.13

## 4.4.12 (2026-06-03)

## What's Changed
* build: dispatch release workflow for npm publishing by @longlho in https://github.com/formatjs/formatjs/pull/6677
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260521.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6679
* chore(deps): update dependency vite to v8.0.14 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6680
* chore(deps): update dependency ts-jest to v29.4.11 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6682
* chore(deps): update dependency webpack to v5.107.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6683
* chore(deps): update pnpm to v11.2.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6685
* chore(deps): update rust crate serde_json to v1.0.150 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6686
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260522.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6687
* chore: keep gazelle idempotent by @longlho in https://github.com/formatjs/formatjs/pull/6689
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260523.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6690
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260524.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6691
* chore(deps): update pnpm to v11.3.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6692
* chore(deps): update codescythe to 0.6.1 by @longlho in https://github.com/formatjs/formatjs/pull/6693
* fix(formatjs_cli): support id interpolation hash algorithms by @longlho in https://github.com/formatjs/formatjs/pull/6695
* chore(deps): update babel monorepo to v7.29.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6696
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260526.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6697
* chore(deps): update dependency oxc-transform to ^0.133.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6699
* chore(deps): update dependency webpack to v5.107.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6698
* chore(deps): update dependency oxfmt to ^0.52.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6702
* chore(deps): update dependency oxlint to v1.67.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6703
* chore(deps): update typescript-eslint monorepo to v8.60.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6704
* fix(deps): update dependency oxc-parser to ^0.133.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6705
* fix(formatjs_cli): speed up skipped message diagnostics by @longlho in https://github.com/formatjs/formatjs/pull/6709
* fix(deps): update rust crate oxc_data_structures to 0.133 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6713
* fix(deps): update rust OXC crates to 0.133 by @longlho in https://github.com/formatjs/formatjs/pull/6714
* build: verify generated package manifests from bazel deps by @longlho in https://github.com/formatjs/formatjs/pull/6701
* build: generate package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6718
* chore(deps): update dependency @rescripts/cli to v0.0.16 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6716
* chore(deps): update dependency react-scripts to v5.0.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6719
* build: align release-please with generated package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6720
* chore(deps): update dependency @rescripts/rescript-env to v0.0.14 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6717
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260527.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6724
* build: add bazel release-please workspace plugin by @longlho in https://github.com/formatjs/formatjs/pull/6723
* chore(deps): update dependency rolldown to v1.0.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6725


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.11...@formatjs/ts-transformer@4.4.12


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.11

## 4.4.11 (2026-05-27)

## What's Changed
* fix(deps): update dependency eslint to v10.4.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6612
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260515.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6610
* perf(formatjs_cli): parallelize file processing by @longlho in https://github.com/formatjs/formatjs/pull/6611
* docs(formatjs_cli): document rayon thread cap by @longlho in https://github.com/formatjs/formatjs/pull/6616
* perf(formatjs_cli): reduce parser and extract allocations by @longlho in https://github.com/formatjs/formatjs/pull/6617
* chore(deps): update dependency vike-react to v0.6.23 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6619
* chore(deps): update dependency rolldown-plugin-dts to v0.25.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6618
* bench(formatjs_cli): add OSS React Intl corpora by @longlho in https://github.com/formatjs/formatjs/pull/6621
* fix(@formatjs/unplugin): expose transform hook filters by @longlho in https://github.com/formatjs/formatjs/pull/6622
* chore(deps): update dependency oxc-transform to ^0.131.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6624
* chore(deps): update dependency oxfmt to ^0.50.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6625
* docs(formatjs_cli): document prerelease before tag by @longlho in https://github.com/formatjs/formatjs/pull/6626
* fix(deps): update oxc rust crates to 0.131 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6613
* chore(deps): update dependency oxlint to v1.65.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6627
* fix(deps): update dependency oxc-parser to ^0.131.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6628
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260516.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6629
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260517.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6630
* chore(deps): update dependency syncpack to v15.2.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6631
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260518.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6632
* chore(deps): update dependency oxc-transform to ^0.132.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6633
* chore(deps): update dependency svelte to v5.55.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6634
* chore(deps): update pnpm to v11.1.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6635
* chore(deps): update typescript-eslint monorepo to v8.59.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6636
* chore(deps): update dependency syncpack to v15.3.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6637
* fix(deps): update dependency oxc-parser to ^0.132.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6638
* perf(formatjs_cli): parallelize catalog parsing by @longlho in https://github.com/formatjs/formatjs/pull/6642
* ci: add crates trusted publishing workflow by @longlho in https://github.com/formatjs/formatjs/pull/6645
* build: add release-please pilot by @longlho in https://github.com/formatjs/formatjs/pull/6582
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260519.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6647
* chore(deps): update dependency syncpack to v15.3.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6648
* chore(deps): update dependency ts-jest to v29.4.10 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6649
* chore(deps): update dependency oxfmt to ^0.51.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6650
* chore(deps): update googleapis/release-please-action action to v5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6646
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6654
* chore(deps): update dependency lefthook to v2.1.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6651
* chore(deps): update dependency oxlint to v1.66.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6652
* ci(formatjs_cli): cross-compile release binaries on linux by @longlho in https://github.com/formatjs/formatjs/pull/6656
* ci: fix crates release dependency polling by @longlho in https://github.com/formatjs/formatjs/pull/6655
* fix(deps): update rust crate oxc to 0.132 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6639
* ci: use node24 crates auth action by @longlho in https://github.com/formatjs/formatjs/pull/6658
* build(deps): bump qs and express in /packages/react-intl/example-sandboxes/rescripts by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6623
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6657
* fix(@formatjs/unplugin): decode JSX bull entity by @longlho in https://github.com/formatjs/formatjs/pull/6662
* fix(@formatjs/cli-lib): expose native extract binding by @longlho in https://github.com/formatjs/formatjs/pull/6663
* build: publish npm from release please by @longlho in https://github.com/formatjs/formatjs/pull/6664
* fix: align release-please package components by @longlho in https://github.com/formatjs/formatjs/pull/6665
* fix: preserve release-please workspace candidates by @longlho in https://github.com/formatjs/formatjs/pull/6667
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6666
* chore(deps): update dependency rolldown to v1.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6669
* chore(deps): update dependency svelte to v5.55.9 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6670
* chore(deps): update dependency @rspack/core to v2.0.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6671
* chore(deps): update dependency vitest to v4.1.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6672
* chore(deps): update pnpm to v11.2.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6674
* chore(deps): update dependency webpack to v5.107.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6673
* chore: add codescythe hook by @longlho in https://github.com/formatjs/formatjs/pull/6668
* chore(deps): update pnpm to v11.2.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6675


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.10...@formatjs/ts-transformer@4.4.11

## [4.4.10](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.9...@formatjs/ts-transformer@4.4.10) (2026-05-22)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.4.9](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.8...@formatjs/ts-transformer@4.4.9) (2026-05-15)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.4.8](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.7...@formatjs/ts-transformer@4.4.8) (2026-05-12)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.4.7](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.6...@formatjs/ts-transformer@4.4.7) (2026-05-05)

### Bug Fixes

* **formatjs:** support TS assertions in message extraction ([#6475](https://github.com/formatjs/formatjs/issues/6475)) ([06e7cf6](https://github.com/formatjs/formatjs/commit/06e7cf6c25b83012cb023fb7882cdffd9f370012)), closes [#6474](https://github.com/formatjs/formatjs/issues/6474) - by @longlho

## [4.4.6](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.5...@formatjs/ts-transformer@4.4.6) (2026-04-29)

### Bug Fixes

* **formatjs_cli:** extract formatMessage from callbacks inside optional chains ([#6460](https://github.com/formatjs/formatjs/issues/6460)) ([cb7bb23](https://github.com/formatjs/formatjs/commit/cb7bb238098f36c4dab8f4ba8f0d97459da740e4)) - by @walkerburgin

## [4.4.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.4...@formatjs/ts-transformer@4.4.5) (2026-04-24)

### Bug Fixes

* **@formatjs/ts-transformer:** include source location in extraction warnings ([#6432](https://github.com/formatjs/formatjs/issues/6432)) ([9e55a25](https://github.com/formatjs/formatjs/commit/9e55a25ad01d9f1b3463a7a7ba8388ca699ec9a5)), closes [#6428](https://github.com/formatjs/formatjs/issues/6428) - by @longlho
* **@formatjs/ts-transformer:** restore ts-jest-integration subpath export ([#6437](https://github.com/formatjs/formatjs/issues/6437)) ([10d1f74](https://github.com/formatjs/formatjs/commit/10d1f740972df58592f885959f86e668be9c6a85)), closes [#6080](https://github.com/formatjs/formatjs/issues/6080) [#6433](https://github.com/formatjs/formatjs/issues/6433) - by @longlho

## [4.4.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.3...@formatjs/ts-transformer@4.4.4) (2026-04-13)

### Reverts

* **deps:** revert gazelle migration phases 1-3 ([#6205](https://github.com/formatjs/formatjs/issues/6205)) ([4c04aa2](https://github.com/formatjs/formatjs/commit/4c04aa2726107ab1d0b9dab8a54a82fa62a73680)), closes [#6197](https://github.com/formatjs/formatjs/issues/6197) [#6198](https://github.com/formatjs/formatjs/issues/6198) [#6199](https://github.com/formatjs/formatjs/issues/6199) [#6195](https://github.com/formatjs/formatjs/issues/6195) [#6196](https://github.com/formatjs/formatjs/issues/6196) - by @longlho

## [4.4.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.2...@formatjs/ts-transformer@4.4.3) (2026-03-27)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.1...@formatjs/ts-transformer@4.4.2) (2026-03-17)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.4.0...@formatjs/ts-transformer@4.4.1) (2026-03-16)

**Note:** Version bump only for package @formatjs/ts-transformer

# [4.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.3.3...@formatjs/ts-transformer@4.4.0) (2026-02-19)

### Features

* **@formatjs/cli-lib:** migrate from chalk to native Node styleText, bump min Node version to 20.12.0 ([49bd2ad](https://github.com/formatjs/formatjs/commit/49bd2ad2c4f2625bcab467a0d4d193ebbe002587)) - by @longlho

## [4.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.3.2...@formatjs/ts-transformer@4.3.3) (2026-02-03)

### Bug Fixes

* **@formatjs/cli-lib:** respect throws flag in extract() function ([#6011](https://github.com/formatjs/formatjs/issues/6011)) ([41cbafc](https://github.com/formatjs/formatjs/commit/41cbafc0b382329794be61fbc5c60d480beb7f50)), closes [#5994](https://github.com/formatjs/formatjs/issues/5994) - by @longlho

## [4.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.3.1...@formatjs/ts-transformer@4.3.2) (2026-02-01)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.3.0...@formatjs/ts-transformer@4.3.1) (2026-01-19)

### Bug Fixes

* **@formatjs/ts-transformer:** add file and line info to flatten errors, fix [#4161](https://github.com/formatjs/formatjs/issues/4161) ([5d9e982](https://github.com/formatjs/formatjs/commit/5d9e982d84667040978e35bb6429a0359b5545df)) - by @longlho

# [4.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.2.0...@formatjs/ts-transformer@4.3.0) (2026-01-15)

### Features

* **@formatjs/intl-segmenter:** improve Unicode 17.0 Format/Extend transparency and upgrade deps ([#5862](https://github.com/formatjs/formatjs/issues/5862)) ([effeb9c](https://github.com/formatjs/formatjs/commit/effeb9cd9d26f8c43c1e3df64a84c42dc7b12043)), closes [#29](https://github.com/formatjs/formatjs/issues/29) - by @longlho

# [4.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.1.0...@formatjs/ts-transformer@4.2.0) (2026-01-06)

### Features

* **formatjs_cli:** add support for extract ([#5817](https://github.com/formatjs/formatjs/issues/5817)) ([7f50a73](https://github.com/formatjs/formatjs/commit/7f50a7391f36dba047accf9255b2cd619addeb0b)) - by @longlho

# [4.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.0.7...@formatjs/ts-transformer@4.1.0) (2026-01-02)

### Bug Fixes

* **@formatjs/cli:** don't try to parse non core fields ([#5747](https://github.com/formatjs/formatjs/issues/5747)) ([6395940](https://github.com/formatjs/formatjs/commit/63959400061f6e573efa828b4e113559f11c9146)), closes [#5069](https://github.com/formatjs/formatjs/issues/5069) [#5069](https://github.com/formatjs/formatjs/issues/5069) [#5069](https://github.com/formatjs/formatjs/issues/5069) - by @longlho
* **@formatjs/ts-transformer:** fix optional chaining extraction, fix [#4471](https://github.com/formatjs/formatjs/issues/4471) ([#5755](https://github.com/formatjs/formatjs/issues/5755)) ([13b729e](https://github.com/formatjs/formatjs/commit/13b729ea1f486986a1d66127998ff4638a4a7213)) - by @longlho
* **@formatjs/ts-transformer:** throws when message desc values are not statically analyzable, fix [#4235](https://github.com/formatjs/formatjs/issues/4235) ([#5775](https://github.com/formatjs/formatjs/issues/5775)) ([16fdf64](https://github.com/formatjs/formatjs/commit/16fdf64951e5b9f09e65d6ee92507cf3eab456bd)) - by @longlho

### Features

* **@formatjs/ts-transformer:** flatten before id generation, fix [#3537](https://github.com/formatjs/formatjs/issues/3537) ([#5790](https://github.com/formatjs/formatjs/issues/5790)) ([ea3a9d7](https://github.com/formatjs/formatjs/commit/ea3a9d7ba811a7f24ac1495295a07ae2db653f99)) - by @longlho

## [4.0.7](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.0.6...@formatjs/ts-transformer@4.0.7) (2025-12-26)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.0.6](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.0.5...@formatjs/ts-transformer@4.0.6) (2025-12-23)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.0.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.0.4...@formatjs/ts-transformer@4.0.5) (2025-12-23)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.0.3...@formatjs/ts-transformer@4.0.4) (2025-12-19)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.0.2...@formatjs/ts-transformer@4.0.3) (2025-12-18)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.0.1...@formatjs/ts-transformer@4.0.2) (2025-12-17)

### Bug Fixes

* **@formatjs/cli-lib:** fix fs-extra imports, fix [#5569](https://github.com/formatjs/formatjs/issues/5569) ([76c8793](https://github.com/formatjs/formatjs/commit/76c8793bf8a0744ad9a7c64ab3adbe5c1434898f)) - by @longlho

## [4.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@4.0.0...@formatjs/ts-transformer@4.0.1) (2025-12-15)

**Note:** Version bump only for package @formatjs/ts-transformer

## [4.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.14.2...@formatjs/ts-transformer@4.0.0) (2025-12-15)

### ⚠ BREAKING CHANGES

* **@formatjs/ts-transformer:** convert to ESM only (#5208)

### Features

* **@formatjs/ts-transformer:** convert to ESM only ([#5208](https://github.com/formatjs/formatjs/issues/5208)) ([c00f9f3](https://github.com/formatjs/formatjs/commit/c00f9f3199c3a21c74533175918499084bb6d0d1)) - by @longlho

## [3.14.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.14.1...@formatjs/ts-transformer@3.14.2) (2025-10-09)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.14.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.14.0...@formatjs/ts-transformer@3.14.1) (2025-10-03)

**Note:** Version bump only for package @formatjs/ts-transformer

# [3.14.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.34...@formatjs/ts-transformer@3.14.0) (2025-06-15)

### Features

* **eslint-plugin-formatjs:** support tagged template expression like dedent ([#5016](https://github.com/formatjs/formatjs/issues/5016)) ([be97996](https://github.com/formatjs/formatjs/commit/be979961e54ea8c5369e8631a293909f5a5dcd61)), closes [#5015](https://github.com/formatjs/formatjs/issues/5015) - by @longlho

## [3.13.34](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.33...@formatjs/ts-transformer@3.13.34) (2025-03-26)

### Bug Fixes

* drop TS reqs, fix [#4917](https://github.com/formatjs/formatjs/issues/4917) ([f28e20d](https://github.com/formatjs/formatjs/commit/f28e20db2759a4345cb58054a324de6a9ffb5e63)) - by @longlho

## [3.13.33](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.32...@formatjs/ts-transformer@3.13.33) (2025-03-23)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.32](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.31...@formatjs/ts-transformer@3.13.32) (2025-02-09)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.31](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.30...@formatjs/ts-transformer@3.13.31) (2025-01-20)

### Bug Fixes

* relax React deps to include 19 ([3eeb159](https://github.com/formatjs/formatjs/commit/3eeb1598732f508fae6343860d34f80824a82fa3)), closes [#4796](https://github.com/formatjs/formatjs/issues/4796) [#4797](https://github.com/formatjs/formatjs/issues/4797) - by @longlho

## [3.13.30](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.29...@formatjs/ts-transformer@3.13.30) (2025-01-20)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.29](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.28...@formatjs/ts-transformer@3.13.29) (2025-01-20)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.28](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.27...@formatjs/ts-transformer@3.13.28) (2025-01-17)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.27](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.26...@formatjs/ts-transformer@3.13.27) (2025-01-02)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.26](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.25...@formatjs/ts-transformer@3.13.26) (2024-12-09)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.25](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.24...@formatjs/ts-transformer@3.13.25) (2024-12-09)

### Bug Fixes

* turn on isolatedDeclarations and specify explicit types everywhere ([4d855c2](https://github.com/formatjs/formatjs/commit/4d855c2324426633eb84c346c76a5fd1ac854780)) - by @longlho

## [3.13.24](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.23...@formatjs/ts-transformer@3.13.24) (2024-12-08)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.23](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.22...@formatjs/ts-transformer@3.13.23) (2024-11-18)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.22](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.21...@formatjs/ts-transformer@3.13.22) (2024-11-04)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.21](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.20...@formatjs/ts-transformer@3.13.21) (2024-11-02)

### Bug Fixes

* **deps:** update dependency @types/node to v22 ([#4658](https://github.com/formatjs/formatjs/issues/4658)) ([97233ea](https://github.com/formatjs/formatjs/commit/97233ea8c77e4d5e544d65c5dd181ab724b29c59)) - by @renovate[bot]

## [3.13.20](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.19...@formatjs/ts-transformer@3.13.20) (2024-10-25)

### Bug Fixes

* relax tslib req to 2 instead of 2.7 ([930c3e8](https://github.com/formatjs/formatjs/commit/930c3e8ddcc160fde7466449575455f135f78ca6)) - by @longlho

## [3.13.19](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.18...@formatjs/ts-transformer@3.13.19) (2024-10-25)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.18](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.17...@formatjs/ts-transformer@3.13.18) (2024-10-24)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.17](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.16...@formatjs/ts-transformer@3.13.17) (2024-10-21)

### Bug Fixes

* **deps:** update dependency @types/node to v20 ([#4617](https://github.com/formatjs/formatjs/issues/4617)) ([80f8055](https://github.com/formatjs/formatjs/commit/80f80559989b7f4549f20ad9ebfa90e838c8b2ac)) - by @renovate[bot]

## [3.13.16](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.14...@formatjs/ts-transformer@3.13.16) (2024-10-12)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.15](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.14...@formatjs/ts-transformer@3.13.15) (2024-10-09)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.14](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.13...@formatjs/ts-transformer@3.13.14) (2024-05-19)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.13](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.12...@formatjs/ts-transformer@3.13.13) (2024-05-18)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.12](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.11...@formatjs/ts-transformer@3.13.12) (2024-01-26)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.11](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.10...@formatjs/ts-transformer@3.13.11) (2024-01-16)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.10](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.9...@formatjs/ts-transformer@3.13.10) (2024-01-16)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.9](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.8...@formatjs/ts-transformer@3.13.9) (2023-11-14)

### Bug Fixes

* **@formatjs/intl-durationformat:** add polyfill detector + docs ([d6d237a](https://github.com/formatjs/formatjs/commit/d6d237a2ffca73d5e3824df17bf5ebf7e7b135a8)) - by @

## [3.13.8](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.7...@formatjs/ts-transformer@3.13.8) (2023-11-12)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.7](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.6...@formatjs/ts-transformer@3.13.7) (2023-11-06)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.6](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.5...@formatjs/ts-transformer@3.13.6) (2023-10-16)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.4...@formatjs/ts-transformer@3.13.5) (2023-09-10)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.3...@formatjs/ts-transformer@3.13.4) (2023-09-07)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.2...@formatjs/ts-transformer@3.13.3) (2023-06-12)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.1...@formatjs/ts-transformer@3.13.2) (2023-06-06)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.13.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.13.0...@formatjs/ts-transformer@3.13.1) (2023-05-01)

**Note:** Version bump only for package @formatjs/ts-transformer

# [3.13.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.12.0...@formatjs/ts-transformer@3.13.0) (2023-04-17)

### Features

* **@formatjs/ts-transformer:** support TS5 ([8932ba4](https://github.com/formatjs/formatjs/commit/8932ba4f5308ceddde370e46264080caa8100d6b))
* upgrade TS support to v5 ([2c43dc1](https://github.com/formatjs/formatjs/commit/2c43dc1275d7ca940fae80419e3d6e4143bfbfef))

# [3.12.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.11.6...@formatjs/ts-transformer@3.12.0) (2023-02-20)

### Features

* **babel-plugin-formatjs:** support $t by default ([f55cd1d](https://github.com/formatjs/formatjs/commit/f55cd1dadc0f01aba7a461357b061abae86d1d41))

## [3.11.6](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.11.5...@formatjs/ts-transformer@3.11.6) (2023-01-30)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.11.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.11.4...@formatjs/ts-transformer@3.11.5) (2022-12-02)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.11.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.11.2...@formatjs/ts-transformer@3.11.4) (2022-12-01)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.11.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.11.2...@formatjs/ts-transformer@3.11.3) (2022-12-01)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.11.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.11.1...@formatjs/ts-transformer@3.11.2) (2022-11-29)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.11.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.11.0...@formatjs/ts-transformer@3.11.1) (2022-10-17)

### Bug Fixes

* **@formatjs/ts-transformer:** change ts-jest peer dependencies to be >= 27 ([#3862](https://github.com/formatjs/formatjs/issues/3862)) ([c2154eb](https://github.com/formatjs/formatjs/commit/c2154eb11af2926c76ec08acc87d2802bbc07668))

# [3.11.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.10.1...@formatjs/ts-transformer@3.11.0) (2022-10-13)

### Bug Fixes

* **@formatjs/ts-transformer:** regex to support base64url ([7b7e689](https://github.com/formatjs/formatjs/commit/7b7e689e584f4e8777ffca58df2658b37bc8eaa1))

### Features

* **@formatjs/intl,react-intl:** move IntlFormatter type parameters to methods ([#3858](https://github.com/formatjs/formatjs/issues/3858)) ([0d03bb6](https://github.com/formatjs/formatjs/commit/0d03bb66123cb49fbd1c7d27908979bc4521b41f))

## [3.10.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.10.0...@formatjs/ts-transformer@3.10.1) (2022-09-28)

### Reverts

* Revert "chore(deps): bump chalk from 4.1.2 to 5.0.1 (#3794)" ([f1af8b1](https://github.com/formatjs/formatjs/commit/f1af8b13433d1d98ed55addf5450dcafa4b8bdae)), closes [#3794](https://github.com/formatjs/formatjs/issues/3794)

# [3.10.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.11...@formatjs/ts-transformer@3.10.0) (2022-08-27)

### Features

* **@formatjs/ts-transformer:** support TypeScript 4.7 syntax ([#3764](https://github.com/formatjs/formatjs/issues/3764)) ([1b3388e](https://github.com/formatjs/formatjs/commit/1b3388e9344de3a948068f5cf449341c1eb597a8))

## [3.9.11](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.10...@formatjs/ts-transformer@3.9.11) (2022-08-21)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.9.10](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.9...@formatjs/ts-transformer@3.9.10) (2022-08-18)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.9.9](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.8...@formatjs/ts-transformer@3.9.9) (2022-07-04)

### Bug Fixes

* **@formatjs/ts-transformer:** update package.json to allow ts-jest 28 in peer dependencies ([#3685](https://github.com/formatjs/formatjs/issues/3685)) ([a6b5f2c](https://github.com/formatjs/formatjs/commit/a6b5f2c21334ebd3b1fe28f3b42e60eef8bc6cb8))

## [3.9.8](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.7...@formatjs/ts-transformer@3.9.8) (2022-06-06)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.9.7](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.6...@formatjs/ts-transformer@3.9.7) (2022-05-20)

### Bug Fixes

* **@formatjs/ts-transformer:** fix description obj serialization, fix [#3575](https://github.com/formatjs/formatjs/issues/3575) ([93cd1e2](https://github.com/formatjs/formatjs/commit/93cd1e28f461618404cea45a8fe595c23c6b562a))

## [3.9.6](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.5...@formatjs/ts-transformer@3.9.6) (2022-05-19)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.9.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.4...@formatjs/ts-transformer@3.9.5) (2022-05-19)

### Bug Fixes

* **react-intl:** fix type issue with react18, fix [#3550](https://github.com/formatjs/formatjs/issues/3550) ([2567b93](https://github.com/formatjs/formatjs/commit/2567b932c5d18b097a43842563046c20ce0c49f1))

## [3.9.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.3...@formatjs/ts-transformer@3.9.4) (2022-04-27)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.9.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.2...@formatjs/ts-transformer@3.9.3) (2022-03-26)

### Bug Fixes

* **@formatjs/ts-transformer:** replace deprecated String.prototype.substr() ([#3496](https://github.com/formatjs/formatjs/issues/3496)) ([b2942f0](https://github.com/formatjs/formatjs/commit/b2942f0a2d8d7de3833539395371567a0f5b8b41))

## [3.9.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.1...@formatjs/ts-transformer@3.9.2) (2022-02-06)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.9.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.9.0...@formatjs/ts-transformer@3.9.1) (2022-01-24)

**Note:** Version bump only for package @formatjs/ts-transformer

# [3.9.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.8.2...@formatjs/ts-transformer@3.9.0) (2022-01-20)

### Features

* **@formatjs/ts-transformer:** extract object-type description, fix [#3373](https://github.com/formatjs/formatjs/issues/3373) ([3f75923](https://github.com/formatjs/formatjs/commit/3f75923d5b7d5da2ff73c1d8600ab4148b0ed2dd))

## [3.8.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.8.1...@formatjs/ts-transformer@3.8.2) (2022-01-09)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.8.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.8.0...@formatjs/ts-transformer@3.8.1) (2022-01-03)

**Note:** Version bump only for package @formatjs/ts-transformer

# [3.8.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.7.0...@formatjs/ts-transformer@3.8.0) (2022-01-03)

### Features

* **eslint-plugin-formatjs:** bump eslint peerDep version to 8 ([d143d38](https://github.com/formatjs/formatjs/commit/d143d38ea1115b2481e2dad71b2d934ca2e3cedc))

# [3.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.6.0...@formatjs/ts-transformer@3.7.0) (2021-12-01)

### Features

* support TS 4.5, fix [#3276](https://github.com/formatjs/formatjs/issues/3276) ([31e0699](https://github.com/formatjs/formatjs/commit/31e069972aa16e14532531b9e597cff73a3f4897))

# [3.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.5.1...@formatjs/ts-transformer@3.6.0) (2021-10-22)

### Features

* **@formatjs/ts-transformer:** upgrade to TS 4.4 ([5867563](https://github.com/formatjs/formatjs/commit/5867563f554aef98f467d6b874d69b9aaa49c36e))

## [3.5.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.5.0...@formatjs/ts-transformer@3.5.1) (2021-10-17)

**Note:** Version bump only for package @formatjs/ts-transformer

# [3.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.10...@formatjs/ts-transformer@3.5.0) (2021-09-27)

### Bug Fixes

* **@formatjs/ts-transformer:** move @types/node to dep ([6a07668](https://github.com/formatjs/formatjs/commit/6a07668010a68b0a3e3aed9b3801c74cbd860101))
* **@formatjs/ts-transformer:** move typescript back to dep, fix [#3173](https://github.com/formatjs/formatjs/issues/3173) ([3b52418](https://github.com/formatjs/formatjs/commit/3b5241828ed4d1705eb00d2e32136b1fc6f5ba6d))

### Features

* **@formatjs/cli:** upgrade vue libs, handle script setup, fix [#3181](https://github.com/formatjs/formatjs/issues/3181) ([a7b2960](https://github.com/formatjs/formatjs/commit/a7b296088367d1eeea3b142f0651920ffc2bc505))

## [3.4.10](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.9...@formatjs/ts-transformer@3.4.10) (2021-08-24)

### Bug Fixes

* **@formatjs/ts-transformer:** add chalk to dependencies ([b355b9b](https://github.com/formatjs/formatjs/commit/b355b9b15e96ea8f71c035005b8366681288c817))

## [3.4.9](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.8...@formatjs/ts-transformer@3.4.9) (2021-08-21)

### Bug Fixes

* **@formatjs/ts-transformer:** use console.error to avoid async process.stderr issue ([b7886a9](https://github.com/formatjs/formatjs/commit/b7886a9552c62b1c4e311cf74960fbec6ccb3a05))

## [3.4.8](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.7...@formatjs/ts-transformer@3.4.8) (2021-08-15)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.4.7](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.6...@formatjs/ts-transformer@3.4.7) (2021-08-06)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.4.6](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.5...@formatjs/ts-transformer@3.4.6) (2021-07-24)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.4.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.4...@formatjs/ts-transformer@3.4.5) (2021-07-06)

### Bug Fixes

* **@formatjs/cli:** stringify opts when log debug msg ([243cac8](https://github.com/formatjs/formatjs/commit/243cac8839afab27007d00c97c690f2a5cb98dd3))

## [3.4.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.3...@formatjs/ts-transformer@3.4.4) (2021-06-26)

### Bug Fixes

* **@formatjs/ts-transformer:** fix issue with null number style, fix [#2993](https://github.com/formatjs/formatjs/issues/2993) ([8d1be8c](https://github.com/formatjs/formatjs/commit/8d1be8ce7dc72d8b1be178063090de5d6d389a0b))

## [3.4.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.2...@formatjs/ts-transformer@3.4.3) (2021-06-21)

### Bug Fixes

* **@formatjs/ts-transformer:** move typescript to peerDependencies ([42efc60](https://github.com/formatjs/formatjs/commit/42efc604a47a73bc142903aebf3c23f1f16763ad)), closes [#2991](https://github.com/formatjs/formatjs/issues/2991)

## [3.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.1...@formatjs/ts-transformer@3.4.2) (2021-06-09)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.4.0...@formatjs/ts-transformer@3.4.1) (2021-06-05)

**Note:** Version bump only for package @formatjs/ts-transformer

# [3.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.16...@formatjs/ts-transformer@3.4.0) (2021-06-04)

### Features

* **@formatjs/ts-transformer:** support ts-jest 27, fix [#2942](https://github.com/formatjs/formatjs/issues/2942) ([7d994e4](https://github.com/formatjs/formatjs/commit/7d994e485f0e615f8e08fe3befb78d4416edbaaa))

## [3.3.16](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.15...@formatjs/ts-transformer@3.3.16) (2021-06-01)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.15](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.14...@formatjs/ts-transformer@3.3.15) (2021-05-23)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.14](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.13...@formatjs/ts-transformer@3.3.14) (2021-05-20)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.13](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.12...@formatjs/ts-transformer@3.3.13) (2021-05-17)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.12](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.11...@formatjs/ts-transformer@3.3.12) (2021-05-10)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.11](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.10...@formatjs/ts-transformer@3.3.11) (2021-05-02)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.10](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.9...@formatjs/ts-transformer@3.3.10) (2021-04-26)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.9](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.8...@formatjs/ts-transformer@3.3.9) (2021-04-26)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.8](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.7...@formatjs/ts-transformer@3.3.8) (2021-04-21)

### Bug Fixes

* **@formatjs/ts-transformer:** fix AST node construction when key is invalid identifier, fix [#2823](https://github.com/formatjs/formatjs/issues/2823) ([ddb4375](https://github.com/formatjs/formatjs/commit/ddb4375986776d9ce1041b6e955e1bc6de7c242d))

## [3.3.7](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.6...@formatjs/ts-transformer@3.3.7) (2021-04-12)

### Bug Fixes

* **@formatjs/ts-transformer:** relax member method AST check, [#2808](https://github.com/formatjs/formatjs/issues/2808) ([4260ab4](https://github.com/formatjs/formatjs/commit/4260ab471d02bed8f6667d0606e6a373ebbbb517))

## [3.3.6](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.5...@formatjs/ts-transformer@3.3.6) (2021-04-04)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.4...@formatjs/ts-transformer@3.3.5) (2021-04-03)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.3...@formatjs/ts-transformer@3.3.4) (2021-03-30)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.2...@formatjs/ts-transformer@3.3.3) (2021-03-28)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.1...@formatjs/ts-transformer@3.3.2) (2021-03-28)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.3.0...@formatjs/ts-transformer@3.3.1) (2021-03-27)

### Bug Fixes

* **@formatjs/ts-transformer:** fix missing dep ([b4a94c3](https://github.com/formatjs/formatjs/commit/b4a94c3870c758f1c57101836593c9929bb500e3))

# [3.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.2.2...@formatjs/ts-transformer@3.3.0) (2021-03-27)

### Features

* **@formatjs/ts-transformer:** switch parser to @formatjs/icu-messageformat-parser (6x faster) ([82a4070](https://github.com/formatjs/formatjs/commit/82a40709838a4d3e26e5e36c3fef3163cb13f365))

## [3.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.2.1...@formatjs/ts-transformer@3.2.2) (2021-03-26)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.2.0...@formatjs/ts-transformer@3.2.1) (2021-03-15)

**Note:** Version bump only for package @formatjs/ts-transformer

# [3.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.1.5...@formatjs/ts-transformer@3.2.0) (2021-03-01)

### Features

* **@formatjs/ts-transformer:** add support for string literals within curly braces for JSX component props ([#2648](https://github.com/formatjs/formatjs/issues/2648)) ([3cdad26](https://github.com/formatjs/formatjs/commit/3cdad2673e2dba4a57ba5233b0ed7d6052fba932))

## [3.1.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.1.4...@formatjs/ts-transformer@3.1.5) (2021-02-25)

### Bug Fixes

* bump tslib version dep ([37577d2](https://github.com/formatjs/formatjs/commit/37577d22bf28d23de1d8013ba0047cf221ad8840)), closes [#2645](https://github.com/formatjs/formatjs/issues/2645)

## [3.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.1.3...@formatjs/ts-transformer@3.1.4) (2021-02-25)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.1.2...@formatjs/ts-transformer@3.1.3) (2021-02-22)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.1.1...@formatjs/ts-transformer@3.1.2) (2021-02-21)

### Reverts

* Revert "fix(@formatjs/ts-transformer): move typescript & tslib to peerDependencies (#2621)" ([af04601](https://github.com/formatjs/formatjs/commit/af04601cca78a1385f2859e4d4a5633c85adf904)), closes [#2621](https://github.com/formatjs/formatjs/issues/2621) [#2623](https://github.com/formatjs/formatjs/issues/2623)

## [3.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.1.0...@formatjs/ts-transformer@3.1.1) (2021-02-21)

### Bug Fixes

* **@formatjs/ts-transformer:** move typescript & tslib to peerDependencies ([#2621](https://github.com/formatjs/formatjs/issues/2621)) ([a0baae3](https://github.com/formatjs/formatjs/commit/a0baae3c402cd40e5097bc5aa1adb52a4bd566a3)), closes [#2620](https://github.com/formatjs/formatjs/issues/2620)

# [3.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.0.4...@formatjs/ts-transformer@3.1.0) (2021-02-13)

### Features

* **@formatjs/ts-transformer:** support preserving whitespace and newlines ([99e3b89](https://github.com/formatjs/formatjs/commit/99e3b896c2f6ffe4bf805379be44ee772dded806))

## [3.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.0.3...@formatjs/ts-transformer@3.0.4) (2021-01-27)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.0.2...@formatjs/ts-transformer@3.0.3) (2021-01-26)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.0.1...@formatjs/ts-transformer@3.0.2) (2021-01-25)

**Note:** Version bump only for package @formatjs/ts-transformer

## [3.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@3.0.0...@formatjs/ts-transformer@3.0.1) (2021-01-05)

**Note:** Version bump only for package @formatjs/ts-transformer

# [3.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.13.0...@formatjs/ts-transformer@3.0.0) (2021-01-04)

### Features

* **@formatjs/ts-transformer:** remove extractFromFormatMessageCall ([25f6376](https://github.com/formatjs/formatjs/commit/25f6376011d0009630fa8599400ee0e8e284c20f))

### BREAKING CHANGES

* **@formatjs/ts-transformer:** This has been turned on by default.

# [2.13.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.13...@formatjs/ts-transformer@2.13.0) (2021-01-04)

### Features

* **@formatjs/ts-transformer:** allow setting `additionalFunctionNames` to extract from custom function calls ([96fc3b1](https://github.com/formatjs/formatjs/commit/96fc3b1370eafbbab52f1de4c4d477f9ff2510a0))

## [2.12.13](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.12...@formatjs/ts-transformer@2.12.13) (2021-01-02)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.12.12](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.11...@formatjs/ts-transformer@2.12.12) (2021-01-01)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.12.11](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.10...@formatjs/ts-transformer@2.12.11) (2020-12-17)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.12.10](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.9...@formatjs/ts-transformer@2.12.10) (2020-11-27)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.12.9](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.8...@formatjs/ts-transformer@2.12.9) (2020-11-26)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.12.8](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.7...@formatjs/ts-transformer@2.12.8) (2020-11-20)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.12.7](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.6...@formatjs/ts-transformer@2.12.7) (2020-11-12)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.12.6](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.5...@formatjs/ts-transformer@2.12.6) (2020-11-10)

### Bug Fixes

* **@formatjs/ts-transformer:** set ts-jest dep as optional, fix [#2299](https://github.com/formatjs/formatjs/issues/2299) ([07b6ae8](https://github.com/formatjs/formatjs/commit/07b6ae8d3c722e0135d7c23c335271f4e6906270))

## [2.12.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.4...@formatjs/ts-transformer@2.12.5) (2020-11-09)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.12.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.3...@formatjs/ts-transformer@2.12.4) (2020-11-09)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.12.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.2...@formatjs/ts-transformer@2.12.3) (2020-11-05)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.12.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.1...@formatjs/ts-transformer@2.12.2) (2020-11-05)

### Bug Fixes

* **@formatjs/ts-transformer:** lock down monorepo dep version ([b171ad0](https://github.com/formatjs/formatjs/commit/b171ad0c396330e01536a086f49c3a2a8fddaa91))

## [2.12.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.12.0...@formatjs/ts-transformer@2.12.1) (2020-11-04)

**Note:** Version bump only for package @formatjs/ts-transformer

# [2.12.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.11.5...@formatjs/ts-transformer@2.12.0) (2020-10-28)

### Features

* **@formatjs/ts-transformer:** add string concat static evaluation, fix [#2252](https://github.com/formatjs/formatjs/issues/2252) ([24454ba](https://github.com/formatjs/formatjs/commit/24454ba57e76ef9cf9ef75a2c17ee7fd825100d0))

## [2.11.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.11.4...@formatjs/ts-transformer@2.11.5) (2020-10-27)

### Bug Fixes

* **@formatjs/ts-transformer:** clarify comment in docstring ([d729c4a](https://github.com/formatjs/formatjs/commit/d729c4ad496a476c9293c973486b12599d6e753c))
* **@formatjs/ts-transformer:** fix resourcePath interpolation ([09ed2de](https://github.com/formatjs/formatjs/commit/09ed2de1617afdbff2391731279c522ac60cc929))

## [2.11.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.11.3...@formatjs/ts-transformer@2.11.4) (2020-10-25)

### Bug Fixes

* **@formatjs/ts-transformer:** fix node clone issue, fix [#2152](https://github.com/formatjs/formatjs/issues/2152) ([556cb3b](https://github.com/formatjs/formatjs/commit/556cb3baaa0968186d0ad36d4cddadeacd05e89b))

## [2.11.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.11.2...@formatjs/ts-transformer@2.11.3) (2020-10-10)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.11.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.11.1...@formatjs/ts-transformer@2.11.2) (2020-10-08)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.11.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.11.0...@formatjs/ts-transformer@2.11.1) (2020-10-01)

### Bug Fixes

* **@formatjs/ts-transformer:** capture template literal in jsx node, fix [#2158](https://github.com/formatjs/formatjs/issues/2158) ([b75097e](https://github.com/formatjs/formatjs/commit/b75097ebbd967a237681abeaa1589260437d739e))

# [2.11.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.10.1...@formatjs/ts-transformer@2.11.0) (2020-09-25)

### Features

* **@formatjs/ts-transformer:** add 1st party ts-jest-integration, update docs, fix [#2088](https://github.com/formatjs/formatjs/issues/2088) ([3a0b0a5](https://github.com/formatjs/formatjs/commit/3a0b0a5f3eed4796cffc7a6cbeb3bf1be4267cb6))

## [2.10.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.10.0...@formatjs/ts-transformer@2.10.1) (2020-09-18)

**Note:** Version bump only for package @formatjs/ts-transformer

# [2.10.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.9.1...@formatjs/ts-transformer@2.10.0) (2020-09-12)

### Features

* **@formatjs/ts-transformer:** expose integration w/ ts-jest, fix [#2088](https://github.com/formatjs/formatjs/issues/2088) ([7e8fc33](https://github.com/formatjs/formatjs/commit/7e8fc33a431ac61fd9786a78178342b4f094216e))

## [2.9.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.9.0...@formatjs/ts-transformer@2.9.1) (2020-09-09)

**Note:** Version bump only for package @formatjs/ts-transformer

# [2.9.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.8.0...@formatjs/ts-transformer@2.9.0) (2020-09-03)

### Features

* **@formatjs/ts-transformer:** trim trailing/leading spaces, newlines & ([6eaa774](https://github.com/formatjs/formatjs/commit/6eaa7743e86d3ec63e1612308aa15dcddd3e8135)), closes [#2028](https://github.com/formatjs/formatjs/issues/2028)

# [2.8.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.10...@formatjs/ts-transformer@2.8.0) (2020-08-30)

### Features

* **@formatjs/ts-transformer:** upgrade TS to 4.0 ([ce739be](https://github.com/formatjs/formatjs/commit/ce739be24ef50ceabc4d24530807c4bf6e53d5f3))

## [2.7.10](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.9...@formatjs/ts-transformer@2.7.10) (2020-08-28)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.7.9](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.8...@formatjs/ts-transformer@2.7.9) (2020-08-25)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.7.8](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.7...@formatjs/ts-transformer@2.7.8) (2020-08-22)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.7.7](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.6...@formatjs/ts-transformer@2.7.7) (2020-08-21)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.7.6](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.5...@formatjs/ts-transformer@2.7.6) (2020-08-20)

### Bug Fixes

* bump intl-messageformat-parser ([8bbfa04](https://github.com/formatjs/formatjs/commit/8bbfa047da159662700b7e500879da20e54c0f0b))

## [2.7.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.4...@formatjs/ts-transformer@2.7.5) (2020-08-19)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.7.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.3...@formatjs/ts-transformer@2.7.4) (2020-08-19)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.7.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.2...@formatjs/ts-transformer@2.7.3) (2020-08-18)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.7.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.1...@formatjs/ts-transformer@2.7.2) (2020-08-17)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.7.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.7.0...@formatjs/ts-transformer@2.7.1) (2020-08-14)

**Note:** Version bump only for package @formatjs/ts-transformer

# [2.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.6.0...@formatjs/ts-transformer@2.7.0) (2020-08-14)

### Features

* **@formatjs/ts-transformer:** add --ast to precompile defaultMessage ([197ae81](https://github.com/formatjs/formatjs/commit/197ae816a42ad8e75b64e72b1265e0f305aeefb3))

# [2.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.5.1...@formatjs/ts-transformer@2.6.0) (2020-08-07)

### Features

* **@formatjs/ts-transformer:** allow to override user defined message id via `overrideIdFn` as function ([#1926](https://github.com/formatjs/formatjs/issues/1926)) ([6af7846](https://github.com/formatjs/formatjs/commit/6af7846758c1e6832d75e1d0dfd8c4b8c064203c))

## [2.5.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.5.0...@formatjs/ts-transformer@2.5.1) (2020-07-29)

### Bug Fixes

* **@formatjs/ts-transformer:** declare TS as dependency, fix [#1884](https://github.com/formatjs/formatjs/issues/1884) ([0a08310](https://github.com/formatjs/formatjs/commit/0a08310c48e6e6477096036feafc330e3613ac0b))

# [2.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.4.2...@formatjs/ts-transformer@2.5.0) (2020-07-25)

### Bug Fixes

* **@formatjs/ts-transformer:** fix `{} as const` case ([d010b50](https://github.com/formatjs/formatjs/commit/d010b502616e1b0d1bb3ca9501a74bc14f984d3d))

### Features

* **@formatjs/ts-transformer:** add support for pragma ([5096238](https://github.com/formatjs/formatjs/commit/50962386779d1751cfc481b22a4454f30ae4c7e0))

## [2.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.4.1...@formatjs/ts-transformer@2.4.2) (2020-07-24)

### Bug Fixes

* **@formatjs/ts-transformer:** fix deps ([9c06488](https://github.com/formatjs/formatjs/commit/9c06488b2c4dfb8cf2f01258e28041f5bf472570))

## [2.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.4.0...@formatjs/ts-transformer@2.4.1) (2020-07-16)

### Reverts

* Revert "feat(@formatjs/intl-utils): remove custom LDMLPluralRuleType and use TS3.9 type" ([1a6eeac](https://github.com/formatjs/formatjs/commit/1a6eeac8c59184825968ffddc35374c83f3fe782))

# [2.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.3.0...@formatjs/ts-transformer@2.4.0) (2020-07-14)

### Features

* **@formatjs/intl-utils:** remove custom LDMLPluralRuleType and use TS3.9 type ([8e433d5](https://github.com/formatjs/formatjs/commit/8e433d5afdbf64f7a952d6345e50cad29bbb7083))

# [2.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.2.1...@formatjs/ts-transformer@2.3.0) (2020-07-14)

### Features

* publish ([b6e3465](https://github.com/formatjs/formatjs/commit/b6e3465ac95b3fa481f3c89f077a66ac004f7c27))

## [2.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.2.1...@formatjs/ts-transformer@2.2.2) (2020-07-09)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.2.0...@formatjs/ts-transformer@2.2.1) (2020-07-03)

**Note:** Version bump only for package @formatjs/ts-transformer

# [2.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.1.4...@formatjs/ts-transformer@2.2.0) (2020-07-01)

### Features

* **@formatjs/ts-transformer:** move interpolate-name here ([232d190](https://github.com/formatjs/formatjs/commit/232d190df037b81a88c6b0147a82b586b5ed7fb3))

## [2.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.1.3...@formatjs/ts-transformer@2.1.4) (2020-06-23)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.1.2...@formatjs/ts-transformer@2.1.3) (2020-06-20)

**Note:** Version bump only for package @formatjs/ts-transformer

## [2.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.1.1...@formatjs/ts-transformer@2.1.2) (2020-06-04)

### Bug Fixes

* **@formatjs/intl-utils:** don't export interpolateName from index ([72f1566](https://github.com/formatjs/formatjs/commit/72f15662b321046fd3092bb917934790eb6803a6)), closes [#1700](https://github.com/formatjs/formatjs/issues/1700)

## [2.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.1.0...@formatjs/ts-transformer@2.1.1) (2020-06-04)

### Bug Fixes

* **@formatjs/ts-transformer:** remove loader-utils dep ([927b3bc](https://github.com/formatjs/formatjs/commit/927b3bc79eea2ea6f0adb7e7008587f9d630a7de))

# [2.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.0.5...@formatjs/ts-transformer@2.1.0) (2020-06-04)

### Features

* **@formatjs/intl-utils:** Add interpolateName ([4d09912](https://github.com/formatjs/formatjs/commit/4d09912e55c79a5246f18fe69c3646b7deb04f1b))

## [2.0.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.0.4...@formatjs/ts-transformer@2.0.5) (2020-05-08)

### Bug Fixes

* **@formatjs/ts-transformer:** fix ID mangling ([7d3c701](https://github.com/formatjs/formatjs/commit/7d3c70179b7297c607963a33148fd63a619d66ed))

## [2.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.0.3...@formatjs/ts-transformer@2.0.4) (2020-05-08)

### Bug Fixes

* **@formatjs/ts-transformer:** preserve other attr in the component ([b51f573](https://github.com/formatjs/formatjs/commit/b51f57300d5a371c979dca7d321acdcfd184fefc))

## [2.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.0.2...@formatjs/ts-transformer@2.0.3) (2020-05-08)

### Bug Fixes

* **@formatjs/ts-transformer:** ignore msgs without id & defaultMessage ([903beed](https://github.com/formatjs/formatjs/commit/903beedfa393d087e51831b9a5b2ede7b9e03e15))

## [2.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.0.1...@formatjs/ts-transformer@2.0.2) (2020-05-08)

### Bug Fixes

* **@formatjs/ts-transformer:** fix nested formatMessage case ([9d6592f](https://github.com/formatjs/formatjs/commit/9d6592f8269b1e17cc326e02a1675cbe0f47c41c))
* **@formatjs/ts-transformer:** rm _ from macro list ([92d5eaa](https://github.com/formatjs/formatjs/commit/92d5eaa4abaf614a186bc4add4c8551c5c729dcb))

## [2.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@2.0.0...@formatjs/ts-transformer@2.0.1) (2020-05-07)

### Bug Fixes

* **@formatjs/ts-transformer:** add extraction for defineMessage also ([c2a8a37](https://github.com/formatjs/formatjs/commit/c2a8a3765499b09c253895f02a452e3eaf9eddc0))

# [2.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.1.7...@formatjs/ts-transformer@2.0.0) (2020-05-07)

### Features

* **@formatjs/ts-transformer:** rm dependency on typechecker ([46a675f](https://github.com/formatjs/formatjs/commit/46a675f572017f2bffe7a42dcc0bf68a824aaf69))

### BREAKING CHANGES

* **@formatjs/ts-transformer:** Also remove `moduleSourceName` option
Dependency on typechecker means we cannot run w/ just `transpileModule`
Typechecking is also a lot slower

## [1.1.7](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.1.6...@formatjs/ts-transformer@1.1.7) (2020-05-06)

### Bug Fixes

* **@formatjs/ts-transformer:** expand extraction to `formatMessage()` as well ([146f1d3](https://github.com/formatjs/formatjs/commit/146f1d39fe0f42cba04dc25c391d03a5fbb39d28))

## 1.1.6 (2020-04-28)

**Note:** Version bump only for package @formatjs/ts-transformer

## [1.1.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.1.4...@formatjs/ts-transformer@1.1.5) (2020-04-25)

**Note:** Version bump only for package @formatjs/ts-transformer

## [1.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.1.3...@formatjs/ts-transformer@1.1.4) (2020-04-24)

### Bug Fixes

* **eslint-plugin-formatjs:** add missing dep ([776390e](https://github.com/formatjs/formatjs/commit/776390e9d6cb3bc1eef07b2e92057136cfe95b76))

## [1.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.1.2...@formatjs/ts-transformer@1.1.3) (2020-04-20)

**Note:** Version bump only for package @formatjs/ts-transformer

## [1.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.1.1...@formatjs/ts-transformer@1.1.2) (2020-04-16)

### Bug Fixes

* **@formatjs/ts-transformer:** fix id generation when description is falsy ([c6a862a](https://github.com/formatjs/formatjs/commit/c6a862adc3f378d1d21130a557e291292bca9d78))

## [1.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.1.0...@formatjs/ts-transformer@1.1.1) (2020-03-29)

**Note:** Version bump only for package @formatjs/ts-transformer

# [1.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.12...@formatjs/ts-transformer@1.1.0) (2020-03-22)

### Features

* **@formatjs/ts-transformer:** rm support for FormattedHTMLMessage ([ac592fa](https://github.com/formatjs/formatjs/commit/ac592fa90e5eb9e486462c7c75167879bb3ce86d))

## [1.0.12](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.11...@formatjs/ts-transformer@1.0.12) (2020-03-18)

**Note:** Version bump only for package @formatjs/ts-transformer

## [1.0.11](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.10...@formatjs/ts-transformer@1.0.11) (2019-11-26)

### Bug Fixes

* **@formatjs/ts-transformer:** use .text instead of .getText ([961a680](https://github.com/formatjs/formatjs/commit/961a680e687506db1fb81b682ef773fd6c538258))

## [1.0.10](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.9...@formatjs/ts-transformer@1.0.10) (2019-11-26)

### Bug Fixes

* **@formatjs/ts-transformer:** fix quote issue ([a9edba2](https://github.com/formatjs/formatjs/commit/a9edba2182ee0ffa6e6c6d482e6dcd9882eba9c0))

## [1.0.9](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.8...@formatjs/ts-transformer@1.0.9) (2019-11-25)

**Note:** Version bump only for package @formatjs/ts-transformer

## [1.0.8](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.7...@formatjs/ts-transformer@1.0.8) (2019-11-20)

### Bug Fixes

* **lint:** fix lint config and rerun ([041eb99](https://github.com/formatjs/formatjs/commit/041eb99706164048b5b8ce7079955897ce27ed70))

## [1.0.7](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.6...@formatjs/ts-transformer@1.0.7) (2019-11-10)

### Bug Fixes

* **intl-messageformat:** pass raw locales down to individual formatters ([3a74c2e](https://github.com/formatjs/formatjs/commit/3a74c2e7c6592de3a4f5ca182c5846fe095abe55)), closes [#255](https://github.com/formatjs/formatjs/issues/255)

## [1.0.6](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.5...@formatjs/ts-transformer@1.0.6) (2019-11-08)

### Bug Fixes

* **@formatjs/ts-transformer:** handle props.intl.formatMessage case ([afaa03d](https://github.com/formatjs/formatjs/commit/afaa03d3104145523c11ebe3ba85f92e560ee8a7))

## [1.0.5](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.4...@formatjs/ts-transformer@1.0.5) (2019-11-07)

### Bug Fixes

* **@formatjs/ts-transformer:** fix AST node manipulation ([1c9850e](https://github.com/formatjs/formatjs/commit/1c9850e4f21ad96c5096dafbf12081b3c6efd5c1))

## [1.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.3...@formatjs/ts-transformer@1.0.4) (2019-11-07)

### Bug Fixes

* **@formatjs/ts-transformer:** preserve multi arguments in formatMessage call ([3404c12](https://github.com/formatjs/formatjs/commit/3404c12aacc2bd75db8fd9a2213b0ef7c7ae95e7))

## [1.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.2...@formatjs/ts-transformer@1.0.3) (2019-11-06)

### Bug Fixes

* **@formatjs/ts-transformer:** fix overrideIdFn string case ([ad87c54](https://github.com/formatjs/formatjs/commit/ad87c5414601ba8d9f662c1c6d88f7ad2fb54031))

## [1.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/ts-transformer@1.0.1...@formatjs/ts-transformer@1.0.2) (2019-11-06)

### Bug Fixes

* **@formatjs/ts-transformer:** handle case where we dont import hooks ([6afb5af](https://github.com/formatjs/formatjs/commit/6afb5af6ca1246327d36d06c4930dec21f8b0421))

## 1.0.1 (2019-11-05)

**Note:** Version bump only for package @formatjs/ts-transformer
