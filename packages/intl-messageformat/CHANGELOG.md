# Change Log

All notable changes to this project will be documented in this file.
See [Conventional Commits](https://conventionalcommits.org) for commit guidelines.

## [13.1.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@13.1.0...intl-messageformat@13.1.1) (2027-01-02)


### Bug Fixes

* **@formatjs/icu-skeleton-parser:** keep the hour of j skeletons in precompiled messages ([#8718](https://github.com/formatjs/formatjs/issues/8718)) ([e6d0932](https://github.com/formatjs/formatjs/commit/e6d09322fdafdfb2901fe0b4489997b1b5530551))
* **intl-messageformat:** format date and time skeletons in the configured time zone ([#8700](https://github.com/formatjs/formatjs/issues/8700)) ([180159e](https://github.com/formatjs/formatjs/commit/180159e20f4c5afdb27d49cc0da944834af78347))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.25

## [13.1.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@13.0.0...intl-messageformat@13.1.0) (2026-12-29)


### Features

* **@formatjs/icu-skeleton-parser:** sweep ICU 79.1 number & datetime skeletons ([#8612](https://github.com/formatjs/formatjs/issues/8612)) ([3f87954](https://github.com/formatjs/formatjs/commit/3f87954ff7676cb21b5f45ec25f9e610f5f85bb6))


### Bug Fixes

* **intl-messageformat:** accept dateStyle and timeStyle when overriding a default format ([#8696](https://github.com/formatjs/formatjs/issues/8696)) ([3260180](https://github.com/formatjs/formatjs/commit/32601809204d2c60fa523b3ca6a994ab3484c29b))
* **intl-messageformat:** keep every bigint digit in plural # ([#8651](https://github.com/formatjs/formatjs/issues/8651)) ([7bc43a4](https://github.com/formatjs/formatjs/commit/7bc43a446e0d068348550ffa4d7fb5423fce91ac))
* **intl-messageformat:** use the configured time zone for a date without a style ([#8686](https://github.com/formatjs/formatjs/issues/8686)) ([1888b49](https://github.com/formatjs/formatjs/commit/1888b4987c0c4e18ed106c42a64fd6d28a647529))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.24

## [13.0.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.2.2...intl-messageformat@13.0.0) (2026-12-19)


### ⚠ BREAKING CHANGES

* **@formatjs/ts-transformer:** `@formatjs/ts-transformer` now uses TypeScript 7.1's `typescript/ast`, `typescript/ast/factory`, and `typescript/sync` APIs as a standalone source-to-source `transform(sourceText, opts)` / `transformSourceFile(sf, opts)` transform instead of the removed TS <= 6 `TransformerFactory` API. The `ts-jest-integration` subpath export, `ts-jest`, `ts-loader`, and the `@typescript/typescript6` compatibility shim have been removed across the repository.

### Features

* **@formatjs/ts-transformer:** upgrade to TypeScript 7.1.2 and drop TS 6 ([#8527](https://github.com/formatjs/formatjs/issues/8527)) ([3b8872a](https://github.com/formatjs/formatjs/commit/3b8872a225a462aa028bfa85f54e3d0f873f3273))

## [12.2.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.2.1...intl-messageformat@12.2.2) (2026-12-18)


### Bug Fixes

* build .iife.js bundles as IIFEs ([#8499](https://github.com/formatjs/formatjs/issues/8499)) ([0886180](https://github.com/formatjs/formatjs/commit/0886180fe6e6790371086b6f1ee565cd8f10cc84))

## [12.2.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.2.0...intl-messageformat@12.2.1) (2026-11-23)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/fast-memoize bumped to 3.1.8

## [12.2.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.1.5...intl-messageformat@12.2.0) (2026-11-17)


### Features

* **@formatjs/intl-numberformat:** keep trailing zeros ([#7934](https://github.com/formatjs/formatjs/issues/7934)) ([70a4b89](https://github.com/formatjs/formatjs/commit/70a4b89d0fdf8a67d23bed1d4e12010292343d29))

## [12.1.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.1.4...intl-messageformat@12.1.5) (2026-11-08)


### Bug Fixes

* **@formatjs/icu-messageformat-parser:** preserve literal escapes with rawValue ([#7891](https://github.com/formatjs/formatjs/issues/7891)) ([2b4c635](https://github.com/formatjs/formatjs/commit/2b4c6354e7ab8f5b58415eb89bb0620a45d25701))
* **@formatjs/icu-messageformat-parser:** preserve plural pound scope when flattening ([#7894](https://github.com/formatjs/formatjs/issues/7894)) ([02fccca](https://github.com/formatjs/formatjs/commit/02fcccae8b3b10bcb668becc7188b256d39fa7b9))
* **@formatjs/icu-skeleton-parser:** preserve core unit identifiers ([#7893](https://github.com/formatjs/formatjs/issues/7893)) ([8ba299d](https://github.com/formatjs/formatjs/commit/8ba299d087559304bcc33975fb9ba76437daadc6))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.23

## [12.1.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.1.3...intl-messageformat@12.1.4) (2026-10-19)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.22

## [12.1.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.1.2...intl-messageformat@12.1.3) (2026-10-05)


### Bug Fixes

* **@formatjs/icu-messageformat-parser:** tolerate MicrosoftAjax startsWith override ([#7549](https://github.com/formatjs/formatjs/issues/7549)) ([6b3869a](https://github.com/formatjs/formatjs/commit/6b3869a0b06d785fbc85a20b7d33ba8d643fa9f5))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.21

## [12.1.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.1.1...intl-messageformat@12.1.2) (2026-09-19)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.20

## [12.1.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.1.0...intl-messageformat@12.1.1) (2026-09-18)


### Bug Fixes

* **eslint-plugin-formatjs:** generate lint-compatible empty message contracts ([#7442](https://github.com/formatjs/formatjs/issues/7442)) ([799efaf](https://github.com/formatjs/formatjs/commit/799efafaebbd242cca5bf8f421e40c416dc89276))

## [12.1.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.0.0...intl-messageformat@12.1.0) (2026-09-16)


### Features

* **@formatjs/intl:** support opt-in branded message text ([#7436](https://github.com/formatjs/formatjs/issues/7436)) ([152ee1c](https://github.com/formatjs/formatjs/commit/152ee1cd52b49fb7d7ba98cb5464ab28b1b8ccfa))

## [12.0.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@12.0.0-rc.0...intl-messageformat@12.0.0) (2026-09-15)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.19

## [12.0.0-rc.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.2.15...intl-messageformat@12.0.0-rc.0) (2026-09-13)


### ⚠ BREAKING CHANGES

* **intl-messageformat:** intl-messageformat, @formatjs/intl, and react-intl now require TypeScript 5.4 or newer, including projects that do not enable typed messages.

### Features

* **eslint-plugin-formatjs:** align placeholder checks and simplify generated types ([#7374](https://github.com/formatjs/formatjs/issues/7374)) ([f655fae](https://github.com/formatjs/formatjs/commit/f655fae3bc77c3fdaa662d5d579c4e1de0037647))
* **intl-messageformat:** require TS 5.4 and add typed ICU contracts ([#7370](https://github.com/formatjs/formatjs/issues/7370)) ([e8620f8](https://github.com/formatjs/formatjs/commit/e8620f8e0465e817ba1a50a7ba856a1d37ca7a47))

## [11.2.15](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.2.14...intl-messageformat@11.2.15) (2026-09-12)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.18

## 11.2.14 (2026-08-07)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/intl-messageformat@11.2.13...intl-messageformat@11.2.14


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.17

## 11.2.13 (2026-07-30)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/intl-messageformat@11.2.12...intl-messageformat@11.2.13


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.16

## 11.2.12 (2026-07-16)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/intl-messageformat@11.2.11...intl-messageformat@11.2.12


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.15

## 11.2.11 (2026-07-11)

## What's Changed
* fix(@formatjs/icu-skeleton-parser): map e/c weekday counts 4/5/6 to long/narrow/short by @spokodev in https://github.com/formatjs/formatjs/pull/6852
* fix(deps): materialize published package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6844
* feat(@formatjs/intl-datetimeformat): update IANA timezone database to 2026c by @longlho in https://github.com/formatjs/formatjs/pull/6854
* build(@formatjs/intl-datetimeformat): make tzdata generation hermetic by @longlho in https://github.com/formatjs/formatjs/pull/6855
* fix(deps): update package manifests in release PRs by @longlho in https://github.com/formatjs/formatjs/pull/6856
* docs: update upgrade guide to reflect relaxed React 18 support by @yslpn in https://github.com/formatjs/formatjs/pull/6818

## New Contributors
* @yslpn made their first contribution in https://github.com/formatjs/formatjs/pull/6818

**Full Changelog**: https://github.com/formatjs/formatjs/compare/intl-messageformat@11.2.10...intl-messageformat@11.2.11


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/fast-memoize bumped to 3.1.7
    * @formatjs/icu-messageformat-parser bumped to 3.5.14

## 11.2.10 (2026-07-09)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/intl-messageformat@11.2.9...intl-messageformat@11.2.10


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.13

## 11.2.9 (2026-06-25)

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
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6733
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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/intl-messageformat@11.2.8...intl-messageformat@11.2.9


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.12

## 11.2.8 (2026-06-03)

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
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6676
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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/intl-messageformat@11.2.7...intl-messageformat@11.2.8


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/fast-memoize bumped to 3.1.6
    * @formatjs/icu-messageformat-parser bumped to 3.5.11

## [11.2.7](github.com/formatjs/formatjs/compare/intl-messageformat@11.2.6...intl-messageformat@11.2.7) (2026-05-22)

**Note:** Version bump only for package intl-messageformat

## [11.2.6](github.com/formatjs/formatjs/compare/intl-messageformat@11.2.5...intl-messageformat@11.2.6) (2026-05-15)

**Note:** Version bump only for package intl-messageformat

## [11.2.5](github.com/formatjs/formatjs/compare/intl-messageformat@11.2.4...intl-messageformat@11.2.5) (2026-05-12)

**Note:** Version bump only for package intl-messageformat

## [11.2.4](github.com/formatjs/formatjs/compare/intl-messageformat@11.2.3...intl-messageformat@11.2.4) (2026-05-05)

**Note:** Version bump only for package intl-messageformat

## [11.2.3](github.com/formatjs/formatjs/compare/intl-messageformat@11.2.2...intl-messageformat@11.2.3) (2026-04-29)

**Note:** Version bump only for package intl-messageformat

## [11.2.2](github.com/formatjs/formatjs/compare/intl-messageformat@11.2.1...intl-messageformat@11.2.2) (2026-04-24)

**Note:** Version bump only for package intl-messageformat

## [11.2.1](github.com/formatjs/formatjs/compare/intl-messageformat@11.2.0...intl-messageformat@11.2.1) (2026-04-13)

### Bug Fixes

* **deps:** fix broken GitHub URLs in changelogs ([#6252](/github.com/formatjs/formatjs/issues/6252)) ([f6f693f](github.com/formatjs/formatjs/commits/f6f693f2f4f1f415973346b1cb8b07f5a640e182)), closes [#6248](github.com/formatjs/formatjs/issues/6248) - by @longlho

### Reverts

* **deps:** revert gazelle migration phases 1-3 ([#6205](/github.com/formatjs/formatjs/issues/6205)) ([4c04aa2](github.com/formatjs/formatjs/commits/4c04aa2726107ab1d0b9dab8a54a82fa62a73680)), closes [#6197](github.com/formatjs/formatjs/issues/6197) [#6198](github.com/formatjs/formatjs/issues/6198) [#6199](github.com/formatjs/formatjs/issues/6199) [#6195](github.com/formatjs/formatjs/issues/6195) [#6196](github.com/formatjs/formatjs/issues/6196) - by @longlho

# [11.2.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.1.3...intl-messageformat@11.2.0) (2026-03-17)

### Features

* **@formatjs/ecma402-abstract:** migrate from decimal.js to @formatjs/bigdecimal ([#6148](https://github.com/formatjs/formatjs/issues/6148)) ([93744d4](https://github.com/formatjs/formatjs/commits/93744d4732ab2dfdc93e7ddb2a73e80a6e461534)) - by @longlho

## [11.1.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.1.2...intl-messageformat@11.1.3) (2026-03-16)

**Note:** Version bump only for package intl-messageformat

## [11.1.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.1.1...intl-messageformat@11.1.2) (2026-02-01)

**Note:** Version bump only for package intl-messageformat

## [11.1.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.1.0...intl-messageformat@11.1.1) (2026-01-19)

**Note:** Version bump only for package intl-messageformat

# [11.1.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.0.9...intl-messageformat@11.1.0) (2026-01-15)

### Features

* **@formatjs/intl-segmenter:** improve Unicode 17.0 Format/Extend transparency and upgrade deps ([#5862](https://github.com/formatjs/formatjs/issues/5862)) ([effeb9c](https://github.com/formatjs/formatjs/commits/effeb9cd9d26f8c43c1e3df64a84c42dc7b12043)), closes [#29](https://github.com/formatjs/formatjs/issues/29) - by @longlho

## [11.0.9](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.0.8...intl-messageformat@11.0.9) (2026-01-06)

**Note:** Version bump only for package intl-messageformat

## [11.0.8](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.0.7...intl-messageformat@11.0.8) (2026-01-02)

### Bug Fixes

* **intl-messageformat:** fix value having special key like constructor, fix #[#4490](https://github.com/formatjs/formatjs/issues/4490) ([#5751](https://github.com/formatjs/formatjs/issues/5751)) ([83d24fe](https://github.com/formatjs/formatjs/commits/83d24fe00c3eedac8d8a298abb1d1d93509fef80)) - by @longlho
* **intl-messageformat:** handle bigint, fix [#5081](https://github.com/formatjs/formatjs/issues/5081) ([#5743](https://github.com/formatjs/formatjs/issues/5743)) ([aa40318](https://github.com/formatjs/formatjs/commits/aa4031838aa136db882d1f6ba6101480094014ff)) - by @longlho

## [11.0.7](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.0.6...intl-messageformat@11.0.7) (2025-12-26)

**Note:** Version bump only for package intl-messageformat

## [11.0.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.0.5...intl-messageformat@11.0.6) (2025-12-23)

**Note:** Version bump only for package intl-messageformat

## [11.0.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.0.4...intl-messageformat@11.0.5) (2025-12-23)

**Note:** Version bump only for package intl-messageformat

## [11.0.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.0.3...intl-messageformat@11.0.4) (2025-12-19)

**Note:** Version bump only for package intl-messageformat

## [11.0.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.0.2...intl-messageformat@11.0.3) (2025-12-18)

**Note:** Version bump only for package intl-messageformat

## [11.0.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.0.1...intl-messageformat@11.0.2) (2025-12-17)

**Note:** Version bump only for package intl-messageformat

## [11.0.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@11.0.0...intl-messageformat@11.0.1) (2025-12-15)

**Note:** Version bump only for package intl-messageformat

## [11.0.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.18...intl-messageformat@11.0.0) (2025-12-15)

### ⚠ BREAKING CHANGES

* **intl-messageformat:** convert to esm (#5456)
* **@formatjs/intl-pluralrules:** convert to esm (#5436)

### Features

* **@formatjs/intl-pluralrules:** convert to esm ([#5436](https://github.com/formatjs/formatjs/issues/5436)) ([0ed2ff9](https://github.com/formatjs/formatjs/commit/0ed2ff979aa24088265f953d205a1d0c0029a433)) - by @longlho
* **intl-messageformat:** convert to esm ([#5456](https://github.com/formatjs/formatjs/issues/5456)) ([e6459ea](https://github.com/formatjs/formatjs/commit/e6459ea4563c4ea942ae0991317f8407ba8e1154)) - by @longlho

## [10.7.18](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.17...intl-messageformat@10.7.18) (2025-10-09)

**Note:** Version bump only for package intl-messageformat

## [10.7.17](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.16...intl-messageformat@10.7.17) (2025-10-03)

**Note:** Version bump only for package intl-messageformat

## [10.7.16](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.15...intl-messageformat@10.7.16) (2025-03-23)

**Note:** Version bump only for package intl-messageformat

## [10.7.15](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.14...intl-messageformat@10.7.15) (2025-02-09)

**Note:** Version bump only for package intl-messageformat

## [10.7.14](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.13...intl-messageformat@10.7.14) (2025-01-20)

**Note:** Version bump only for package intl-messageformat

## [10.7.13](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.12...intl-messageformat@10.7.13) (2025-01-20)

**Note:** Version bump only for package intl-messageformat

## [10.7.12](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.11...intl-messageformat@10.7.12) (2025-01-17)

**Note:** Version bump only for package intl-messageformat

## [10.7.11](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.10...intl-messageformat@10.7.11) (2025-01-02)

**Note:** Version bump only for package intl-messageformat

## [10.7.10](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.9...intl-messageformat@10.7.10) (2024-12-09)

**Note:** Version bump only for package intl-messageformat

## [10.7.9](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.8...intl-messageformat@10.7.9) (2024-12-09)

### Bug Fixes

* turn on isolatedDeclarations and specify explicit types everywhere ([4d855c2](https://github.com/formatjs/formatjs/commit/4d855c2324426633eb84c346c76a5fd1ac854780)) - by @longlho

## [10.7.8](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.7...intl-messageformat@10.7.8) (2024-12-08)

**Note:** Version bump only for package intl-messageformat

## [10.7.7](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.6...intl-messageformat@10.7.7) (2024-11-18)

**Note:** Version bump only for package intl-messageformat

## [10.7.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.5...intl-messageformat@10.7.6) (2024-11-05)

### Bug Fixes

* **react-intl:** fix type inference and overload for formatMessage, fix [#4538](https://github.com/formatjs/formatjs/issues/4538) ([5073395](https://github.com/formatjs/formatjs/commit/5073395a49628b273dc99ff750a564ee881c751b)) - by @longlho

## [10.7.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.4...intl-messageformat@10.7.5) (2024-11-04)

**Note:** Version bump only for package intl-messageformat

## [10.7.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.3...intl-messageformat@10.7.4) (2024-11-02)

**Note:** Version bump only for package intl-messageformat

## [10.7.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.2...intl-messageformat@10.7.3) (2024-10-25)

### Bug Fixes

* relax tslib req to 2 instead of 2.7 ([930c3e8](https://github.com/formatjs/formatjs/commit/930c3e8ddcc160fde7466449575455f135f78ca6)) - by @longlho

## [10.7.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.1...intl-messageformat@10.7.2) (2024-10-25)

**Note:** Version bump only for package intl-messageformat

## [10.7.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.7.0...intl-messageformat@10.7.1) (2024-10-21)

**Note:** Version bump only for package intl-messageformat

# [10.7.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.14...intl-messageformat@10.7.0) (2024-10-12)

### Features

* **intl-messageformat:** use memoized constructor creation for perf ([12f94f7](https://github.com/formatjs/formatjs/commit/12f94f778c6453a75cc7a3c7ac0fc587b6f4a157)) - by @longlho

# [10.6.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.14...intl-messageformat@10.6.0) (2024-10-09)

### Features

* **intl-messageformat:** use memoized constructor creation for perf ([12f94f7](https://github.com/formatjs/formatjs/commit/12f94f778c6453a75cc7a3c7ac0fc587b6f4a157)) - by @longlho

## [10.5.14](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.13...intl-messageformat@10.5.14) (2024-05-19)

**Note:** Version bump only for package intl-messageformat

## [10.5.13](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.12...intl-messageformat@10.5.13) (2024-05-18)

**Note:** Version bump only for package intl-messageformat

## [10.5.12](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.11...intl-messageformat@10.5.12) (2024-05-05)

**Note:** Version bump only for package intl-messageformat

## [10.5.11](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.10...intl-messageformat@10.5.11) (2024-01-26)

**Note:** Version bump only for package intl-messageformat

## [10.5.10](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.9...intl-messageformat@10.5.10) (2024-01-16)

**Note:** Version bump only for package intl-messageformat

## [10.5.9](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.8...intl-messageformat@10.5.9) (2024-01-16)

**Note:** Version bump only for package intl-messageformat

## [10.5.8](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.7...intl-messageformat@10.5.8) (2023-11-14)

### Bug Fixes

* **@formatjs/intl-durationformat:** add polyfill detector + docs ([d6d237a](https://github.com/formatjs/formatjs/commit/d6d237a2ffca73d5e3824df17bf5ebf7e7b135a8)) - by @

## [10.5.7](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.6...intl-messageformat@10.5.7) (2023-11-12)

### Bug Fixes

* **intl-messageformat:** export {IntlMessageFormat} for backwards compat ([fdd2d78](https://github.com/formatjs/formatjs/commit/fdd2d78d7ed4c43c22de207c99f57b7084700474)), closes [#4255](https://github.com/formatjs/formatjs/issues/4255)

## [10.5.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.5...intl-messageformat@10.5.6) (2023-11-12)

**Note:** Version bump only for package intl-messageformat

## [10.5.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.4...intl-messageformat@10.5.5) (2023-11-06)

**Note:** Version bump only for package intl-messageformat

## [10.5.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.3...intl-messageformat@10.5.4) (2023-10-16)

**Note:** Version bump only for package intl-messageformat

## [10.5.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.2...intl-messageformat@10.5.3) (2023-09-18)

**Note:** Version bump only for package intl-messageformat

## [10.5.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.1...intl-messageformat@10.5.2) (2023-09-10)

**Note:** Version bump only for package intl-messageformat

## [10.5.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.5.0...intl-messageformat@10.5.1) (2023-09-07)

**Note:** Version bump only for package intl-messageformat

# [10.5.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.4.0...intl-messageformat@10.5.0) (2023-06-12)

### Features

* **@formatjs/intl,@formatjs/fast-memoize,@formatjs/icu-messageformat-parser,@formatjs/intl-displaynames,@formatjs/intl-listformat,intl-messageformat,@formatjs/ecma402-abstract,@formatjs/intl-numberformat,@formatjs/icu-skeleton-parser:** Revert esm conditional exports ([#4129](https://github.com/formatjs/formatjs/issues/4129)) ([78edf46](https://github.com/formatjs/formatjs/commit/78edf460a466a7021e3753be53fd9c6af00f2d96)), closes [#4128](https://github.com/formatjs/formatjs/issues/4128) [#4127](https://github.com/formatjs/formatjs/issues/4127) [#4126](https://github.com/formatjs/formatjs/issues/4126)

# [10.4.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.3.5...intl-messageformat@10.4.0) (2023-06-06)

### Features

* **@formatjs/intl,@formatjs/fast-memoize,@formatjs/icu-messageformat-parser,@formatjs/intl-displaynames,@formatjs/intl-listformat,intl-messageformat,@formatjs/ecma402-abstract,@formatjs/intl-numberformat,@formatjs/icu-skeleton-parser:** esm conditional exports ([#4109](https://github.com/formatjs/formatjs/issues/4109)) ([e0d593c](https://github.com/formatjs/formatjs/commit/e0d593cc3af3a317a6bd20c441191e5bbb136a93)), closes [#4013](https://github.com/formatjs/formatjs/issues/4013)

## [10.3.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.3.4...intl-messageformat@10.3.5) (2023-05-01)

**Note:** Version bump only for package intl-messageformat

## [10.3.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.3.3...intl-messageformat@10.3.4) (2023-04-17)

**Note:** Version bump only for package intl-messageformat

## [10.3.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.3.2...intl-messageformat@10.3.3) (2023-03-21)

**Note:** Version bump only for package intl-messageformat

## [10.3.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.3.0...intl-messageformat@10.3.1) (2023-02-20)

**Note:** Version bump only for package intl-messageformat

# [10.3.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.2.6...intl-messageformat@10.3.0) (2023-01-30)

### Features

* **intl-messageformat:** support more parse options in constructor ([e6b43dc](https://github.com/formatjs/formatjs/commit/e6b43dcc244c53dbfae2a877e1e07546678741db))

## [10.2.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.2.5...intl-messageformat@10.2.6) (2023-01-26)

**Note:** Version bump only for package intl-messageformat

## [10.2.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.2.4...intl-messageformat@10.2.5) (2022-12-02)

**Note:** Version bump only for package intl-messageformat

## [10.2.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.2.2...intl-messageformat@10.2.4) (2022-12-01)

**Note:** Version bump only for package intl-messageformat

## [10.2.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.2.2...intl-messageformat@10.2.3) (2022-12-01)

**Note:** Version bump only for package intl-messageformat

## [10.2.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.2.1...intl-messageformat@10.2.2) (2022-11-29)

**Note:** Version bump only for package intl-messageformat

## [10.2.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.2.0...intl-messageformat@10.2.1) (2022-10-17)

**Note:** Version bump only for package intl-messageformat

# [10.2.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.1.5...intl-messageformat@10.2.0) (2022-10-13)

### Features

* **@formatjs/intl,react-intl:** move IntlFormatter type parameters to methods ([#3858](https://github.com/formatjs/formatjs/issues/3858)) ([0d03bb6](https://github.com/formatjs/formatjs/commit/0d03bb66123cb49fbd1c7d27908979bc4521b41f))

## [10.1.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.1.4...intl-messageformat@10.1.5) (2022-09-28)

**Note:** Version bump only for package intl-messageformat

## [10.1.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.1.3...intl-messageformat@10.1.4) (2022-08-27)

**Note:** Version bump only for package intl-messageformat

## [10.1.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.1.2...intl-messageformat@10.1.3) (2022-08-21)

**Note:** Version bump only for package intl-messageformat

## [10.1.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.1.1...intl-messageformat@10.1.2) (2022-08-18)

**Note:** Version bump only for package intl-messageformat

## [10.1.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.1.0...intl-messageformat@10.1.1) (2022-07-04)

**Note:** Version bump only for package intl-messageformat

# [10.1.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.0.1...intl-messageformat@10.1.0) (2022-06-06)

### Features

* **@formatjs/intl:** allow module augmentation for custom formatters ([#3634](https://github.com/formatjs/formatjs/issues/3634)) ([49b2588](https://github.com/formatjs/formatjs/commit/49b2588e1efe135debed9935cb217d2cb5937f07))

## [10.0.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@10.0.0...intl-messageformat@10.0.1) (2022-05-19)

**Note:** Version bump only for package intl-messageformat

# [10.0.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.13.0...intl-messageformat@10.0.0) (2022-05-19)

### Bug Fixes

* **intl-messageformat:** check Intl.Locale existence before usage ([590f1f8](https://github.com/formatjs/formatjs/commit/590f1f81b26934c6dc7a55fff938df5436c6f158)), closes [#3588](https://github.com/formatjs/formatjs/issues/3588)
* **react-intl:** fix type issue with react18, fix [#3550](https://github.com/formatjs/formatjs/issues/3550) ([2567b93](https://github.com/formatjs/formatjs/commit/2567b932c5d18b097a43842563046c20ce0c49f1))

### Features

* **@formatjs/cli:** package CLI into a single file ([1760787](https://github.com/formatjs/formatjs/commit/176078792894d18b0af72ce1f413f25835f7eb44)), closes [#3547](https://github.com/formatjs/formatjs/issues/3547)

### BREAKING CHANGES

* **@formatjs/cli:** we push @vue/compiler-core out to `peerDependencies` so if u use vue u should pull this in manuallywip on packaging cli.

# [9.13.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.12.0...intl-messageformat@9.13.0) (2022-04-27)

### Features

* **@formatjs/icu-messageformat-parser:** preprocess 'j' date time skeleton before parsing as suggested in the Unicode guide ([#3544](https://github.com/formatjs/formatjs/issues/3544)) ([7173e29](https://github.com/formatjs/formatjs/commit/7173e297a229254dd9faed4abe25db17fb96dc68))

# [9.12.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.11.4...intl-messageformat@9.12.0) (2022-03-26)

### Features

* **intl-messageformat:** default undefined time style to medium to match with ICU ([10400af](https://github.com/formatjs/formatjs/commit/10400af24dbcf397f1bf40e621ca13df66ccaf97)), closes [#3497](https://github.com/formatjs/formatjs/issues/3497)

## [9.11.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.11.3...intl-messageformat@9.11.4) (2022-02-06)

**Note:** Version bump only for package intl-messageformat

## [9.11.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.11.2...intl-messageformat@9.11.3) (2022-01-24)

**Note:** Version bump only for package intl-messageformat

## [9.11.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.11.1...intl-messageformat@9.11.2) (2022-01-14)

**Note:** Version bump only for package intl-messageformat

## [9.11.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.11.0...intl-messageformat@9.11.1) (2022-01-03)

**Note:** Version bump only for package intl-messageformat

# [9.11.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.10.0...intl-messageformat@9.11.0) (2021-12-20)

### Features

* **react-intl:** Allow setting a stricter type for locale ([#3284](https://github.com/formatjs/formatjs/issues/3284)) ([c4693d4](https://github.com/formatjs/formatjs/commit/c4693d4c69d3e3036544524720b5a077f3b17786))

# [9.10.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.9.6...intl-messageformat@9.10.0) (2021-12-01)

### Features

* support TS 4.5, fix [#3276](https://github.com/formatjs/formatjs/issues/3276) ([31e0699](https://github.com/formatjs/formatjs/commit/31e069972aa16e14532531b9e597cff73a3f4897))

## [9.9.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.9.5...intl-messageformat@9.9.6) (2021-11-14)

### Reverts

* Revert "fix(intl-messageformat): throw when a value is `undefined` or `null` (#3256)" ([11127cb](https://github.com/formatjs/formatjs/commit/11127cb0f6f605ea613974e1be489f151cbae73b)), closes [#3256](https://github.com/formatjs/formatjs/issues/3256) [#3263](https://github.com/formatjs/formatjs/issues/3263)

## [9.9.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.9.4...intl-messageformat@9.9.5) (2021-11-09)

### Bug Fixes

* **intl-messageformat:** throw when a value is `undefined` or `null` ([#3256](https://github.com/formatjs/formatjs/issues/3256)) ([b3ac86d](https://github.com/formatjs/formatjs/commit/b3ac86d9a3eb082e349b1683312131df96796231))

## [9.9.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.9.3...intl-messageformat@9.9.4) (2021-10-22)

**Note:** Version bump only for package intl-messageformat

## [9.9.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.9.2...intl-messageformat@9.9.3) (2021-10-17)

**Note:** Version bump only for package intl-messageformat

## [9.9.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.9.1...intl-messageformat@9.9.2) (2021-09-27)

**Note:** Version bump only for package intl-messageformat

## [9.9.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.9.0...intl-messageformat@9.9.1) (2021-08-21)

**Note:** Version bump only for package intl-messageformat

# [9.9.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.8.2...intl-messageformat@9.9.0) (2021-08-15)

### Features

* **@formatjs/fast-memoize:** remove unused Cache.has ([#3102](https://github.com/formatjs/formatjs/issues/3102)) ([5e9a425](https://github.com/formatjs/formatjs/commit/5e9a425519fd2b2473172687fccb58a6979ec81e))

## [9.8.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.8.1...intl-messageformat@9.8.2) (2021-08-06)

**Note:** Version bump only for package intl-messageformat

## [9.8.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.8.0...intl-messageformat@9.8.1) (2021-07-24)

**Note:** Version bump only for package intl-messageformat

# [9.8.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.7.1...intl-messageformat@9.8.0) (2021-07-23)

### Features

* **intl-messageformat:** generate modern web bundle as intl-messageformat.esm.js ([#3063](https://github.com/formatjs/formatjs/issues/3063)) ([829870d](https://github.com/formatjs/formatjs/commit/829870d8256957a7f46ec2a516e4a8b19cfb3e02))

## [9.7.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.7.0...intl-messageformat@9.7.1) (2021-06-26)

**Note:** Version bump only for package intl-messageformat

# [9.7.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.18...intl-messageformat@9.7.0) (2021-06-21)

### Features

* **intl-messageformat:** support argstyle integer natively, fix [#2989](https://github.com/formatjs/formatjs/issues/2989) ([ac94068](https://github.com/formatjs/formatjs/commit/ac94068752b38cb53f8c49a08adce16336e7b721))

## [9.6.18](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.17...intl-messageformat@9.6.18) (2021-06-05)

**Note:** Version bump only for package intl-messageformat

## [9.6.17](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.16...intl-messageformat@9.6.17) (2021-06-01)

**Note:** Version bump only for package intl-messageformat

## [9.6.16](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.15...intl-messageformat@9.6.16) (2021-05-23)

**Note:** Version bump only for package intl-messageformat

## [9.6.15](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.14...intl-messageformat@9.6.15) (2021-05-20)

**Note:** Version bump only for package intl-messageformat

## [9.6.14](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.13...intl-messageformat@9.6.14) (2021-05-17)

**Note:** Version bump only for package intl-messageformat

## [9.6.13](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.12...intl-messageformat@9.6.13) (2021-05-10)

**Note:** Version bump only for package intl-messageformat

## [9.6.12](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.11...intl-messageformat@9.6.12) (2021-05-02)

**Note:** Version bump only for package intl-messageformat

## [9.6.11](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.10...intl-messageformat@9.6.11) (2021-04-26)

**Note:** Version bump only for package intl-messageformat

## [9.6.10](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.9...intl-messageformat@9.6.10) (2021-04-26)

**Note:** Version bump only for package intl-messageformat

## [9.6.9](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.8...intl-messageformat@9.6.9) (2021-04-26)

### Bug Fixes

* **intl-messageformat:** fix fast-memoize import ([0065f99](https://github.com/formatjs/formatjs/commit/0065f990b084dee0abea1c5ad21517091c50c2e4))
* **intl-messageformat:** use fast-memoize ESM fork ([87596b1](https://github.com/formatjs/formatjs/commit/87596b1535eea645b3d140d8b79b9b465e61cb5e))

## [9.6.8](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.7...intl-messageformat@9.6.8) (2021-04-21)

**Note:** Version bump only for package intl-messageformat

## [9.6.7](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.6...intl-messageformat@9.6.7) (2021-04-12)

**Note:** Version bump only for package intl-messageformat

## [9.6.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.5...intl-messageformat@9.6.6) (2021-04-04)

**Note:** Version bump only for package intl-messageformat

## [9.6.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.4...intl-messageformat@9.6.5) (2021-04-03)

**Note:** Version bump only for package intl-messageformat

## [9.6.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.3...intl-messageformat@9.6.4) (2021-03-30)

**Note:** Version bump only for package intl-messageformat

## [9.6.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.2...intl-messageformat@9.6.3) (2021-03-28)

**Note:** Version bump only for package intl-messageformat

## [9.6.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.1...intl-messageformat@9.6.2) (2021-03-28)

**Note:** Version bump only for package intl-messageformat

## [9.6.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.6.0...intl-messageformat@9.6.1) (2021-03-27)

### Bug Fixes

* **intl-messageformat:** fix missing dep ([d2e6721](https://github.com/formatjs/formatjs/commit/d2e672145e50705e43ad526ee2e9f2307e8697a1))

# [9.6.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.5.4...intl-messageformat@9.6.0) (2021-03-27)

### Features

* **intl-messageformat:** switch parser to @formatjs/icu-messageformat-parser (6x faster) ([c53882f](https://github.com/formatjs/formatjs/commit/c53882fc5eab514607d6c00ee4e377999925a909))

## [9.5.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.5.3...intl-messageformat@9.5.4) (2021-03-26)

**Note:** Version bump only for package intl-messageformat

## [9.5.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.5.2...intl-messageformat@9.5.3) (2021-03-15)

**Note:** Version bump only for package intl-messageformat

## [9.5.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.5.1...intl-messageformat@9.5.2) (2021-03-01)

**Note:** Version bump only for package intl-messageformat

## [9.5.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.5.0...intl-messageformat@9.5.1) (2021-02-25)

### Bug Fixes

* bump tslib version dep ([37577d2](https://github.com/formatjs/formatjs/commit/37577d22bf28d23de1d8013ba0047cf221ad8840)), closes [#2645](https://github.com/formatjs/formatjs/issues/2645)

# [9.5.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.4.9...intl-messageformat@9.5.0) (2021-02-25)

### Features

* **intl-messageformat:** support TS4.2 ([fdacd6f](https://github.com/formatjs/formatjs/commit/fdacd6fda410e00818c2802a97ac72dab1bf8e62))

## [9.4.9](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.4.8...intl-messageformat@9.4.9) (2021-02-22)

**Note:** Version bump only for package intl-messageformat

## [9.4.8](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.4.7...intl-messageformat@9.4.8) (2021-02-21)

**Note:** Version bump only for package intl-messageformat

## [9.4.7](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.4.6...intl-messageformat@9.4.7) (2021-02-13)

**Note:** Version bump only for package intl-messageformat

## [9.4.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.4.5...intl-messageformat@9.4.6) (2021-01-27)

**Note:** Version bump only for package intl-messageformat

## [9.4.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.4.4...intl-messageformat@9.4.5) (2021-01-26)

**Note:** Version bump only for package intl-messageformat

## [9.4.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.4.3...intl-messageformat@9.4.4) (2021-01-25)

**Note:** Version bump only for package intl-messageformat

## [9.4.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.4.2...intl-messageformat@9.4.3) (2021-01-05)

**Note:** Version bump only for package intl-messageformat

## [9.4.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.4.1...intl-messageformat@9.4.2) (2021-01-02)

**Note:** Version bump only for package intl-messageformat

## [9.4.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.4.0...intl-messageformat@9.4.1) (2021-01-01)

**Note:** Version bump only for package intl-messageformat

# [9.4.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.20...intl-messageformat@9.4.0) (2020-12-17)

### Features

* **intl-messageformat:** format scale stem in number skeleton correctly, fix [#2414](https://github.com/formatjs/formatjs/issues/2414) ([e48b60c](https://github.com/formatjs/formatjs/commit/e48b60c776725ca3d0f52e677d25ab86e1a7d91a))

## [9.3.20](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.19...intl-messageformat@9.3.20) (2020-11-27)

**Note:** Version bump only for package intl-messageformat

## [9.3.19](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.18...intl-messageformat@9.3.19) (2020-11-20)

**Note:** Version bump only for package intl-messageformat

## [9.3.18](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.17...intl-messageformat@9.3.18) (2020-11-12)

**Note:** Version bump only for package intl-messageformat

## [9.3.17](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.16...intl-messageformat@9.3.17) (2020-11-09)

**Note:** Version bump only for package intl-messageformat

## [9.3.16](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.15...intl-messageformat@9.3.16) (2020-11-09)

**Note:** Version bump only for package intl-messageformat

## [9.3.15](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.14...intl-messageformat@9.3.15) (2020-11-05)

**Note:** Version bump only for package intl-messageformat

## [9.3.14](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.13...intl-messageformat@9.3.14) (2020-11-05)

### Bug Fixes

* **intl-messageformat:** lock down monorepo dep version ([5f7db81](https://github.com/formatjs/formatjs/commit/5f7db81c43bce97639c5236425ee36c173b0701a))

## [9.3.13](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.12...intl-messageformat@9.3.13) (2020-11-04)

**Note:** Version bump only for package intl-messageformat

## [9.3.12](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.11...intl-messageformat@9.3.12) (2020-10-25)

**Note:** Version bump only for package intl-messageformat

## [9.3.11](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.10...intl-messageformat@9.3.11) (2020-10-10)

**Note:** Version bump only for package intl-messageformat

## [9.3.10](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.9...intl-messageformat@9.3.10) (2020-10-08)

**Note:** Version bump only for package intl-messageformat

## [9.3.9](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.8...intl-messageformat@9.3.9) (2020-10-01)

**Note:** Version bump only for package intl-messageformat

## [9.3.8](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.7...intl-messageformat@9.3.8) (2020-09-18)

**Note:** Version bump only for package intl-messageformat

## [9.3.7](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.6...intl-messageformat@9.3.7) (2020-09-09)

**Note:** Version bump only for package intl-messageformat

## [9.3.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.5...intl-messageformat@9.3.6) (2020-08-28)

**Note:** Version bump only for package intl-messageformat

## [9.3.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.4...intl-messageformat@9.3.5) (2020-08-25)

**Note:** Version bump only for package intl-messageformat

## [9.3.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.3...intl-messageformat@9.3.4) (2020-08-22)

**Note:** Version bump only for package intl-messageformat

## [9.3.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.2...intl-messageformat@9.3.3) (2020-08-21)

**Note:** Version bump only for package intl-messageformat

## [9.3.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.1...intl-messageformat@9.3.2) (2020-08-20)

### Bug Fixes

* bump intl-messageformat-parser ([8bbfa04](https://github.com/formatjs/formatjs/commit/8bbfa047da159662700b7e500879da20e54c0f0b))

## [9.3.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.3.0...intl-messageformat@9.3.1) (2020-08-19)

**Note:** Version bump only for package intl-messageformat

# [9.3.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.2.5...intl-messageformat@9.3.0) (2020-08-19)

### Features

* **intl-messageformat:** use parser shouldParseSkeleton ([00fa8b0](https://github.com/formatjs/formatjs/commit/00fa8b0d1e4815b96b3b663578dcaf6cb6212159))

## [9.2.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.2.4...intl-messageformat@9.2.5) (2020-08-18)

**Note:** Version bump only for package intl-messageformat

## [9.2.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.2.3...intl-messageformat@9.2.4) (2020-08-17)

**Note:** Version bump only for package intl-messageformat

## [9.2.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.2.2...intl-messageformat@9.2.3) (2020-08-14)

**Note:** Version bump only for package intl-messageformat

## [9.2.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.2.1...intl-messageformat@9.2.2) (2020-08-14)

**Note:** Version bump only for package intl-messageformat

## [9.2.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.2.0...intl-messageformat@9.2.1) (2020-08-13)

**Note:** Version bump only for package intl-messageformat

# [9.2.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.1.7...intl-messageformat@9.2.0) (2020-07-30)

### Features

* **intl-messageformat:** rm dep on intl-format-cache and use fast-memoize ([1a7eb02](https://github.com/formatjs/formatjs/commit/1a7eb0210f1a171eb5291a79bb9f3cc855c5e12f))

## [9.1.7](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.1.6...intl-messageformat@9.1.7) (2020-07-24)

**Note:** Version bump only for package intl-messageformat

## [9.1.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.1.5...intl-messageformat@9.1.6) (2020-07-21)

**Note:** Version bump only for package intl-messageformat

## [9.1.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.1.4...intl-messageformat@9.1.5) (2020-07-17)

### Bug Fixes

* **intl-messageformat:** add back intl-messageformat.umd.js, fix [#1846](https://github.com/formatjs/formatjs/issues/1846) ([81465b0](https://github.com/formatjs/formatjs/commit/81465b09bbaf44957d13d4e0f4ace23a2030047d))

## [9.1.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.1.3...intl-messageformat@9.1.4) (2020-07-16)

**Note:** Version bump only for package intl-messageformat

## [9.1.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.1.1...intl-messageformat@9.1.3) (2020-07-14)

### Bug Fixes

* **react-intl:** fix rollup'ed type def file ([bddb88e](https://github.com/formatjs/formatjs/commit/bddb88e7435854b3152f2fbdc72b50054d9bad76))

## [9.1.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.1.1...intl-messageformat@9.1.2) (2020-07-14)

### Bug Fixes

* **react-intl:** fix rollup'ed type def file ([bddb88e](https://github.com/formatjs/formatjs/commit/bddb88e7435854b3152f2fbdc72b50054d9bad76))

## [9.1.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.1.0...intl-messageformat@9.1.1) (2020-07-14)

**Note:** Version bump only for package intl-messageformat

# [9.1.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.0.2...intl-messageformat@9.1.0) (2020-07-14)

### Features

* publish ([b6e3465](https://github.com/formatjs/formatjs/commit/b6e3465ac95b3fa481f3c89f077a66ac004f7c27))

## [9.0.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.0.2...intl-messageformat@9.0.3) (2020-07-09)

**Note:** Version bump only for package intl-messageformat

## [9.0.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.0.1...intl-messageformat@9.0.2) (2020-07-03)

**Note:** Version bump only for package intl-messageformat

## [9.0.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@9.0.0...intl-messageformat@9.0.1) (2020-07-03)

**Note:** Version bump only for package intl-messageformat

# [9.0.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.4.1...intl-messageformat@9.0.0) (2020-07-03)

### Features

* **intl-messageformat:** make FormatXMLElementFn non-variadic ([f2963bf](https://github.com/formatjs/formatjs/commit/f2963bf17ec9809b13fffdb52d68f70439ba186b))

### BREAKING CHANGES

* **intl-messageformat:** This effectively change the signature for formatter
function from `(...chunks) => any` to `(chunks) => any`. This solves a
couple of issues:
1. We received user feedback that variadic function is not as ergonomic
2. Right now there's not way to distinguish between 2 chunks that have
the same tag, e.g `<b>on</b> and <b>on</b>`. The function would
receive 2 chunks that are identical. By consoliding to the 1st param we
can reserve additional params to provide mode metadata in the future

## [8.4.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.4.0...intl-messageformat@8.4.1) (2020-07-01)

**Note:** Version bump only for package intl-messageformat

# [8.4.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.26...intl-messageformat@8.4.0) (2020-06-26)

### Features

* **intl-messageformat:** pass `ignoreTag` to parser ([386459b](https://github.com/formatjs/formatjs/commit/386459ba472734ff21ba19374e2700e52382cd22)), closes [#1755](https://github.com/formatjs/formatjs/issues/1755)

## [8.3.26](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.25...intl-messageformat@8.3.26) (2020-06-23)

**Note:** Version bump only for package intl-messageformat

## [8.3.25](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.24...intl-messageformat@8.3.25) (2020-06-23)

**Note:** Version bump only for package intl-messageformat

## [8.3.24](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.23...intl-messageformat@8.3.24) (2020-06-20)

**Note:** Version bump only for package intl-messageformat

## [8.3.23](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.22...intl-messageformat@8.3.23) (2020-06-06)

**Note:** Version bump only for package intl-messageformat

## [8.3.22](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.21...intl-messageformat@8.3.22) (2020-06-06)

**Note:** Version bump only for package intl-messageformat

## [8.3.21](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.20...intl-messageformat@8.3.21) (2020-06-04)

**Note:** Version bump only for package intl-messageformat

## [8.3.20](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.19...intl-messageformat@8.3.20) (2020-06-04)

**Note:** Version bump only for package intl-messageformat

## [8.3.19](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.18...intl-messageformat@8.3.19) (2020-06-03)

**Note:** Version bump only for package intl-messageformat

## [8.3.18](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.17...intl-messageformat@8.3.18) (2020-05-28)

**Note:** Version bump only for package intl-messageformat

## [8.3.17](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.16...intl-messageformat@8.3.17) (2020-05-27)

**Note:** Version bump only for package intl-messageformat

## [8.3.16](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.15...intl-messageformat@8.3.16) (2020-05-25)

**Note:** Version bump only for package intl-messageformat

## [8.3.15](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.14...intl-messageformat@8.3.15) (2020-05-23)

**Note:** Version bump only for package intl-messageformat

## [8.3.14](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.13...intl-messageformat@8.3.14) (2020-05-23)

**Note:** Version bump only for package intl-messageformat

## [8.3.13](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.12...intl-messageformat@8.3.13) (2020-05-21)

### Bug Fixes

* **intl-messageformat:** fix rendering tag inside plural, fix [#1680](https://github.com/formatjs/formatjs/issues/1680) ([dd4f6c6](https://github.com/formatjs/formatjs/commit/dd4f6c626055688b8b596b164f0836e9ea65fb1e))

## [8.3.12](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.11...intl-messageformat@8.3.12) (2020-05-21)

**Note:** Version bump only for package intl-messageformat

## [8.3.11](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.10...intl-messageformat@8.3.11) (2020-05-16)

**Note:** Version bump only for package intl-messageformat

## [8.3.10](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.9...intl-messageformat@8.3.10) (2020-05-05)

**Note:** Version bump only for package intl-messageformat

## 8.3.9 (2020-04-28)

### Bug Fixes

* **intl-messageformat:** fix issue where skeleton not getting parsed in date format ([9cc6049](https://github.com/formatjs/formatjs/commit/9cc6049b7139f8c9c843542a10a48c7faa64a880))

## [8.3.8](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.7...intl-messageformat@8.3.8) (2020-04-24)

### Bug Fixes

* **eslint-plugin-formatjs:** add missing dep ([776390e](https://github.com/formatjs/formatjs/commit/776390e9d6cb3bc1eef07b2e92057136cfe95b76))

## [8.3.7](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.6...intl-messageformat@8.3.7) (2020-04-20)

### Bug Fixes

* **intl-messageformat:** IntlMessageFormat.defaultLocale is upda… ([#653](https://github.com/formatjs/formatjs/issues/653)) ([31d1422](https://github.com/formatjs/formatjs/commit/31d14226543765e4fb6dba535d6159a8bfa2719a)), closes [#587](https://github.com/formatjs/formatjs/issues/587)

## [8.3.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.5...intl-messageformat@8.3.6) (2020-04-14)

### Bug Fixes

* clean up tsbuildinfo before full build ([c301ca0](https://github.com/formatjs/formatjs/commit/c301ca02e0c319a0eb03921533053f0334ae5df1))

## [8.3.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.4...intl-messageformat@8.3.5) (2020-04-12)

**Note:** Version bump only for package intl-messageformat

## [8.3.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.3...intl-messageformat@8.3.4) (2020-04-11)

**Note:** Version bump only for package intl-messageformat

## [8.3.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.2...intl-messageformat@8.3.3) (2020-03-30)

**Note:** Version bump only for package intl-messageformat

## [8.3.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.1...intl-messageformat@8.3.2) (2020-03-28)

### Bug Fixes

* **intl-messageformat:** add FormatXMLElementFn generic return type ([9b4516c](https://github.com/formatjs/formatjs/commit/9b4516cd1be9fcc1d98fecef31949caa415530c2))

## [8.3.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.3.0...intl-messageformat@8.3.1) (2020-03-26)

### Bug Fixes

* **intl-messageformat:** add missing import to formatters ([be26f59](https://github.com/formatjs/formatjs/commit/be26f591fb373cfca5c0469572bf6a24692bacdc))

# [8.3.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.2.3...intl-messageformat@8.3.0) (2020-03-26)

### Features

* **intl-messageformat:** add more debug info to errors ([58dd475](https://github.com/formatjs/formatjs/commit/58dd475f90d1d11c8085fa554c9229b0f1f65a1d))

## [8.2.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.2.2...intl-messageformat@8.2.3) (2020-03-21)

### Bug Fixes

* **intl-messageformat:** change ErrorCode to string enum ([db8662a](https://github.com/formatjs/formatjs/commit/db8662aaf7571ce035f716611901882a89e193da))

## [8.2.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.2.1...intl-messageformat@8.2.2) (2020-03-18)

**Note:** Version bump only for package intl-messageformat

## [8.2.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.2.0...intl-messageformat@8.2.1) (2020-03-05)

### Bug Fixes

* **intl-messageformat:** export Error obj ([614debb](https://github.com/formatjs/formatjs/commit/614debb80f654966bc3ba832d6e5603be88da3d9))

# [8.2.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.1.0...intl-messageformat@8.2.0) (2020-03-05)

### Features

* **intl-messageformat:** Add error type for better debugging ([6200573](https://github.com/formatjs/formatjs/commit/6200573c9f88b23f157bede7305fcc5da64b842b))

# [8.1.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@8.0.0...intl-messageformat@8.1.0) (2020-03-05)

### Features

* **intl-messageformat-parser:** Allow - in embedded HTML tag ([43aa6a7](https://github.com/formatjs/formatjs/commit/43aa6a727ab6fd5eb3fb4d8c4035039a2c27b6c5)), closes [#545](https://github.com/formatjs/formatjs/issues/545)

# [8.0.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.8.3...intl-messageformat@8.0.0) (2020-03-04)

### Features

* **intl-messageformat:** combine formatHTMLMessage into format ([d59fbf1](https://github.com/formatjs/formatjs/commit/d59fbf1a4a017a3a023254cb9947575eef9cf803))

### BREAKING CHANGES

* **intl-messageformat:** We've modified the way we parse and format embedded
XML/HTML as follow:

1. `formatHTMLMessage` has been combined with `format`
2. All tags specified must have corresponding values and will throw
error if it's missing, e.g: `new IntlMessageFormat("a
<b>strong</b>").format({ b: (...chunks) => <strong>chunks</strong> })`
3. Self-closing tags are treated as string literal by default. We don't
allow formatting self-closing tags because we already use ICU
`{placeholder}` syntax for that.
4. XML/HTML tags are escaped using apostrophe just like other ICU
constructs.
5. Remove dependency on DOMParser and restrictions on void element like
`<link>`. This effectively means you don't need to polyfill DOMParser in
Node anymore

fix(intl-messageformat-parser): fix escaping for XML tag

## [7.8.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.8.3...intl-messageformat@7.8.4) (2020-01-27)

**Note:** Version bump only for package intl-messageformat

## [7.8.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.8.2...intl-messageformat@7.8.3) (2020-01-22)

**Note:** Version bump only for package intl-messageformat

## [7.8.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.8.1...intl-messageformat@7.8.2) (2020-01-09)

**Note:** Version bump only for package intl-messageformat

## [7.8.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.8.0...intl-messageformat@7.8.1) (2020-01-08)

**Note:** Version bump only for package intl-messageformat

# [7.8.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.7.5...intl-messageformat@7.8.0) (2020-01-06)

### Bug Fixes

* **eslint-plugin-format:** fix eslint-plugin-formatjs type error ([b647552](https://github.com/formatjs/formatjs/commit/b6475523bf816e2ac3be6c03d0b565fccb2b5c29))

### Features

* **intl-messageformat:** use the new pound element AST node in plural argument ([9519103](https://github.com/formatjs/formatjs/commit/95191035397901ccc72564be57de3fa77ef9af96))

## [7.7.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.7.4...intl-messageformat@7.7.5) (2019-12-27)

**Note:** Version bump only for package intl-messageformat

## [7.7.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.7.3...intl-messageformat@7.7.4) (2019-12-27)

**Note:** Version bump only for package intl-messageformat

## [7.7.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.7.2...intl-messageformat@7.7.3) (2019-12-26)

**Note:** Version bump only for package intl-messageformat

## [7.7.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.7.1...intl-messageformat@7.7.2) (2019-12-04)

**Note:** Version bump only for package intl-messageformat

## [7.7.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.7.0...intl-messageformat@7.7.1) (2019-12-02)

**Note:** Version bump only for package intl-messageformat

# [7.7.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.6.2...intl-messageformat@7.7.0) (2019-12-01)

### Features

* **intl-messageformat:** Integrate parser's number skeleton ([c4ec029](https://github.com/formatjs/formatjs/commit/c4ec029322de34477997531ae8e9bb937cb0d52d))

## [7.6.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.6.1...intl-messageformat@7.6.2) (2019-12-01)

**Note:** Version bump only for package intl-messageformat

## [7.6.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.6.0...intl-messageformat@7.6.1) (2019-11-26)

**Note:** Version bump only for package intl-messageformat

# [7.6.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.5.6...intl-messageformat@7.6.0) (2019-11-25)

### Bug Fixes

* **intl-messageformat:** remove re-export for parseDateTimeSkeleton ([8611aa4](https://github.com/formatjs/formatjs/commit/8611aa4f950ee1d42ea5e631a6fc8b50bae0383a))

### Features

* **eslint-plugin-formatjs:** add supported-datetime-skeleton rules ([c121a9a](https://github.com/formatjs/formatjs/commit/c121a9a9a52f21fbe1fdfc70e31c0275efbd0f8d))
* **intl-messageformat:** add limited support for date time skeleton ([07795b9](https://github.com/formatjs/formatjs/commit/07795b9e5e0116ffaf5f410c4e1c1a375f86ba8a))

## [7.5.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.5.5...intl-messageformat@7.5.6) (2019-11-25)

**Note:** Version bump only for package intl-messageformat

## [7.5.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.5.4...intl-messageformat@7.5.5) (2019-11-23)

**Note:** Version bump only for package intl-messageformat

## [7.5.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.5.3...intl-messageformat@7.5.4) (2019-11-21)

### Bug Fixes

* **intl-messageformat:** use api-extractor to combine type definitions ([6c6af9d](https://github.com/formatjs/formatjs/commit/6c6af9d837d13938fa647cbbbaf2f417935908fd))

## [7.5.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.5.2...intl-messageformat@7.5.3) (2019-11-20)

### Bug Fixes

* **lint:** fix lint config and rerun ([041eb99](https://github.com/formatjs/formatjs/commit/041eb99706164048b5b8ce7079955897ce27ed70))

## [7.5.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.5.1...intl-messageformat@7.5.2) (2019-11-11)

**Note:** Version bump only for package intl-messageformat

## [7.5.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.5.0...intl-messageformat@7.5.1) (2019-11-10)

### Bug Fixes

* **intl-messageformat:** pass raw locales down to individual formatters ([3a74c2e](https://github.com/formatjs/formatjs/commit/3a74c2e7c6592de3a4f5ca182c5846fe095abe55)), closes [#255](https://github.com/formatjs/formatjs/issues/255)

# [7.5.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.3.3...intl-messageformat@7.5.0) (2019-10-30)

### Features

* **@formatjs/cli:** A CLI for formatjs ([#234](https://github.com/formatjs/formatjs/issues/234)) ([1f57a0b](https://github.com/formatjs/formatjs/commit/1f57a0b0921e0228cf3fd4eff756b0cd17e28fb5))

# [7.4.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.3.3...intl-messageformat@7.4.0) (2019-10-30)

### Features

* **@formatjs/cli:** A CLI for formatjs ([#234](https://github.com/formatjs/formatjs/issues/234)) ([1f57a0b](https://github.com/formatjs/formatjs/commit/1f57a0b0921e0228cf3fd4eff756b0cd17e28fb5))

## [7.3.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.3.2...intl-messageformat@7.3.3) (2019-10-23)

### Bug Fixes

* **intl-messageformat:** fix formatHTMLMessage @ regex ([d1b7c8c](https://github.com/formatjs/formatjs/commit/d1b7c8c14a0b90f8d059a8dc3e12ce7976192975)), closes [#217](https://github.com/formatjs/formatjs/issues/217)
* **intl-messageformat:** handle nested # in plural correctly, fix [#202](https://github.com/formatjs/formatjs/issues/202) ([22121b2](https://github.com/formatjs/formatjs/commit/22121b210b566ad3dd509e4cbf47d3c245742928))

## [7.3.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.3.1...intl-messageformat@7.3.2) (2019-10-01)

**Note:** Version bump only for package intl-messageformat

## [7.3.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.3.0...intl-messageformat@7.3.1) (2019-09-27)

**Note:** Version bump only for package intl-messageformat

# [7.3.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.2.4...intl-messageformat@7.3.0) (2019-09-20)

### Bug Fixes

* **@formatjs/intl-pluralrules:** rm side effects array due to build complication ([f22e552](https://github.com/formatjs/formatjs/commit/f22e552))

### Features

* **intl-messageformat:** mark the package as side-effects free ([a1a08ae](https://github.com/formatjs/formatjs/commit/a1a08ae))
* **intl-messageformat:** throw FormatError when trying to format plural but Intl.PluralRules is not available ([6294570](https://github.com/formatjs/formatjs/commit/6294570))

## [7.2.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.2.3...intl-messageformat@7.2.4) (2019-09-17)

**Note:** Version bump only for package intl-messageformat

## [7.2.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.2.2...intl-messageformat@7.2.3) (2019-09-15)

**Note:** Version bump only for package intl-messageformat

## [7.2.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.2.1...intl-messageformat@7.2.2) (2019-09-13)

### Bug Fixes

* **intl-messageformat:** fix chrome v77 issue where NumberFormat.supportedLocalesOf(cy) broke ([4b1605c](https://github.com/formatjs/formatjs/commit/4b1605c))

## [7.2.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.2.0...intl-messageformat@7.2.1) (2019-09-09)

### Bug Fixes

* **intl-messageformat:** handle closing tag nested inside regular tag ([08c970a](https://github.com/formatjs/formatjs/commit/08c970a))

# [7.2.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.1.6...intl-messageformat@7.2.0) (2019-09-09)

### Features

* **intl-messageformat:** support nested tag, fix [#176](https://github.com/formatjs/formatjs/issues/176) ([a857239](https://github.com/formatjs/formatjs/commit/a857239))

## [7.1.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.1.5...intl-messageformat@7.1.6) (2019-09-03)

**Note:** Version bump only for package intl-messageformat

## [7.1.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.1.4...intl-messageformat@7.1.5) (2019-09-03)

**Note:** Version bump only for package intl-messageformat

## [7.1.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.1.3...intl-messageformat@7.1.4) (2019-09-03)

**Note:** Version bump only for package intl-messageformat

## [7.1.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.1.2...intl-messageformat@7.1.3) (2019-09-03)

**Note:** Version bump only for package intl-messageformat

## [7.1.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.1.1...intl-messageformat@7.1.2) (2019-08-29)

**Note:** Version bump only for package intl-messageformat

## [7.1.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.1.0...intl-messageformat@7.1.1) (2019-08-29)

### Bug Fixes

* **intl-messageformat-parser:** throw when there are duplicates in select/plural, fix [#168](https://github.com/formatjs/formatjs/issues/168) ([0c3a0e0](https://github.com/formatjs/formatjs/commit/0c3a0e0))

# [7.1.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@7.0.0...intl-messageformat@7.1.0) (2019-08-28)

### Features

* **intl-messageformat:** throw FormatError if self-closing tag is used ([#166](https://github.com/formatjs/formatjs/issues/166)) ([3e0934d](https://github.com/formatjs/formatjs/commit/3e0934d))

# [7.0.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.11...intl-messageformat@7.0.0) (2019-08-26)

### Bug Fixes

* **intl-messageformat:** Fix case-sensitive tag ([69b6eae](https://github.com/formatjs/formatjs/commit/69b6eae))

### Features

* **intl-messageformat:** switch to text/html to parse HTML message ([f1d952f](https://github.com/formatjs/formatjs/commit/f1d952f)), closes [#152](https://github.com/formatjs/formatjs/issues/152) [#148](https://github.com/formatjs/formatjs/issues/148)

### BREAKING CHANGES

* **intl-messageformat:** Rename `formatXMLMessage` to `formatHTMLMessage`

## [6.1.11](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.10...intl-messageformat@6.1.11) (2019-08-19)

**Note:** Version bump only for package intl-messageformat

## [6.1.10](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.9...intl-messageformat@6.1.10) (2019-08-21)

### Bug Fixes

* **intl-messageformat:** filter out XML a bit more aggressively ([36af40e](https://github.com/formatjs/formatjs/commit/36af40e)), closes [#148](https://github.com/formatjs/formatjs/issues/148)

## [6.1.9](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.8...intl-messageformat@6.1.9) (2019-08-19)

**Note:** Version bump only for package intl-messageformat

## [6.1.8](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.7...intl-messageformat@6.1.8) (2019-08-16)

**Note:** Version bump only for package intl-messageformat

## [6.1.7](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.6...intl-messageformat@6.1.7) (2019-08-16)

**Note:** Version bump only for package intl-messageformat

## [6.1.6](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.5...intl-messageformat@6.1.6) (2019-08-16)

### Bug Fixes

* **intl-messageformat:** fix empty value in formatting ([9f820ea](https://github.com/formatjs/formatjs/commit/9f820ea)), closes [#156](https://github.com/formatjs/formatjs/issues/156)

## [6.1.5](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.4...intl-messageformat@6.1.5) (2019-08-13)

### Bug Fixes

* **intl-messageformat:** handle formatXMLMessage better ([c03ecf8](https://github.com/formatjs/formatjs/commit/c03ecf8))

## [6.1.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.3...intl-messageformat@6.1.4) (2019-08-12)

**Note:** Version bump only for package intl-messageformat

## [6.1.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.2...intl-messageformat@6.1.3) (2019-08-11)

### Bug Fixes

* generate lib instead of mjs ([05e63b3](https://github.com/formatjs/formatjs/commit/05e63b3))

## [6.1.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.1...intl-messageformat@6.1.2) (2019-08-10)

### Bug Fixes

* **intl-messageformat-parser:** allow negative in plural rule, fixes [#146](https://github.com/formatjs/formatjs/issues/146) ([50c7710](https://github.com/formatjs/formatjs/commit/50c7710))

## [6.1.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.1.0...intl-messageformat@6.1.1) (2019-08-09)

**Note:** Version bump only for package intl-messageformat

# [6.1.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.0.4...intl-messageformat@6.1.0) (2019-08-08)

### Features

* **intl-messageformat:** rm core bundle for now ([5311ac2](https://github.com/formatjs/formatjs/commit/5311ac2))

## [6.0.4](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.0.3...intl-messageformat@6.0.4) (2019-08-07)

**Note:** Version bump only for package intl-messageformat

## [6.0.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.0.2...intl-messageformat@6.0.3) (2019-08-06)

### Bug Fixes

* generate .mjs instead of lib ([0c34ee4](https://github.com/formatjs/formatjs/commit/0c34ee4))

## [6.0.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.0.1...intl-messageformat@6.0.2) (2019-08-02)

**Note:** Version bump only for package intl-messageformat

## [6.0.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@6.0.0...intl-messageformat@6.0.1) (2019-07-29)

### Bug Fixes

* **intl-messageformat-parser:** argStyleText can contain syntax characters and quoted string now ([#136](https://github.com/formatjs/formatjs/issues/136)) ([b39ea08](https://github.com/formatjs/formatjs/commit/b39ea08)), closes [#135](https://github.com/formatjs/formatjs/issues/135)

# [6.0.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.4.3...intl-messageformat@6.0.0) (2019-07-29)

### Features

* **intl-messageformat-parser:** add parser for number skeleton and date skeleton ([#131](https://github.com/formatjs/formatjs/issues/131)) ([dbe6799](https://github.com/formatjs/formatjs/commit/dbe6799))
* **intl-messageformat-parser:** revamped quote rule ([#134](https://github.com/formatjs/formatjs/issues/134)) ([5661177](https://github.com/formatjs/formatjs/commit/5661177))

### BREAKING CHANGES

* **intl-messageformat-parser:** This changes how we escape chars in messages, instead of `\` we now use apostrophe which is more aligned with ICU4J & ICU4C

## [5.4.3](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.4.2...intl-messageformat@5.4.3) (2019-07-25)

### Bug Fixes

* **intl-messageformat:** fix regex, fix [#130](https://github.com/formatjs/formatjs/issues/130) ([f597630](https://github.com/formatjs/formatjs/commit/f597630))

## [5.4.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.4.1...intl-messageformat@5.4.2) (2019-07-25)

### Bug Fixes

* **intl-messageformat:** Include Date in PrimitiveType ([1feca57](https://github.com/formatjs/formatjs/commit/1feca57)), closes [#127](https://github.com/formatjs/formatjs/issues/127)

## [5.4.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.4.0...intl-messageformat@5.4.1) (2019-07-25)

### Bug Fixes

* **intl-messageformat:** fix formatXMLMessage w/o tag ([8d3bfcd](https://github.com/formatjs/formatjs/commit/8d3bfcd))

# [5.4.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.3.0...intl-messageformat@5.4.0) (2019-07-25)

### Features

* **intl-messageformat:** allow mixed placeholder & XML together… ([#126](https://github.com/formatjs/formatjs/issues/126)) ([4a624c0](https://github.com/formatjs/formatjs/commit/4a624c0))

# [5.3.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.2.0...intl-messageformat@5.3.0) (2019-07-25)

### Features

* **intl-messageformat:** allow passing in object to formatXMLMessage ([ce05b8a](https://github.com/formatjs/formatjs/commit/ce05b8a))

# [5.2.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.1.2...intl-messageformat@5.2.0) (2019-07-25)

### Features

* **intl-messageformat:** Add xml formatting ([#124](https://github.com/formatjs/formatjs/issues/124)) ([72cdafc](https://github.com/formatjs/formatjs/commit/72cdafc))

## [5.1.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.1.1...intl-messageformat@5.1.2) (2019-07-23)

**Note:** Version bump only for package intl-messageformat

## [5.1.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.1.0...intl-messageformat@5.1.1) (2019-07-12)

**Note:** Version bump only for package intl-messageformat

# [5.1.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.0.1...intl-messageformat@5.1.0) (2019-07-12)

### Features

- **intl-messageformat:** Add `formatToParts` ([0680f58](https://github.com/formatjs/formatjs/commit/0680f58))
- **intl-messageformat:** export Part types ([450c495](https://github.com/formatjs/formatjs/commit/450c495))
- **intl-messageformat-parser:** add printer to print AST to string ([ec0eaa2](https://github.com/formatjs/formatjs/commit/ec0eaa2))

## [5.0.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@5.0.0...intl-messageformat@5.0.1) (2019-07-09)

**Note:** Version bump only for package intl-messageformat

# [5.0.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@4.4.0...intl-messageformat@5.0.0) (2019-07-08)

### Features

- **intl-messageformat-parser:** Rewrite grammar ([#112](https://github.com/formatjs/formatjs/issues/112)) ([093de35](https://github.com/formatjs/formatjs/commit/093de35))

### BREAKING CHANGES

- **intl-messageformat-parser:** This completely changes the AST produced by the parser

Before:

```
complex_msg AST length 12567
normal_msg AST length 2638
simple_msg AST length 567
string_msg AST length 288
complex_msg x 3,405 ops/sec ±5.44% (81 runs sampled)
normal_msg x 27,513 ops/sec ±2.14% (87 runs sampled)
simple_msg x 113,043 ops/sec ±1.20% (89 runs sampled)
string_msg x 147,838 ops/sec ±0.78% (90 runs sampled)
```

After:

```
complex_msg AST length 2053
normal_msg AST length 410
simple_msg AST length 79
string_msg AST length 36
complex_msg x 3,926 ops/sec ±2.37% (90 runs sampled)
normal_msg x 27,641 ops/sec ±3.93% (86 runs sampled)
simple_msg x 100,764 ops/sec ±5.35% (79 runs sampled)
string_msg x 120,362 ops/sec ±7.11% (74 runs sampled)
```

- feat: normalize hashtag token in plural

- feat(intl-messageformat): adapt to new AST

- feat(babel-plugin-react-intl): adapt to new AST

# [4.4.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@4.3.0...intl-messageformat@4.4.0) (2019-06-28)

### Features

- **intl-messageformat:** export core entry point ([ca7eeae](https://github.com/formatjs/formatjs/commit/ca7eeae))

# [4.3.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@4.2.1...intl-messageformat@4.3.0) (2019-06-27)

### Features

- **intl-messageformat:** allow passing in formatters ([#107](https://github.com/formatjs/formatjs/issues/107)) ([3605693](https://github.com/formatjs/formatjs/commit/3605693))

## [4.2.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@4.2.0...intl-messageformat@4.2.1) (2019-06-26)

**Note:** Version bump only for package intl-messageformat

# [4.2.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@4.1.2...intl-messageformat@4.2.0) (2019-06-27)

### Features

- **intl-relativetimeformat:** make intl-relativetimeformat test262-compliant ([#95](https://github.com/formatjs/formatjs/issues/95)) ([91669a3](https://github.com/formatjs/formatjs/commit/91669a3))
- **intl-utils:** Add intl-utils ([#98](https://github.com/formatjs/formatjs/issues/98)) ([2329c57](https://github.com/formatjs/formatjs/commit/2329c57))

## [4.1.2](https://github.com/formatjs/formatjs/compare/intl-messageformat@4.1.1...intl-messageformat@4.1.2) (2019-06-18)

**Note:** Version bump only for package intl-messageformat

## [4.1.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@4.1.0...intl-messageformat@4.1.1) (2019-06-18)

**Note:** Version bump only for package intl-messageformat

# [4.1.0](https://github.com/formatjs/formatjs/compare/intl-messageformat@4.0.1...intl-messageformat@4.1.0) (2019-06-18)

### Features

- **intl-format-cache:** fix TS definition ([71ae9eb](https://github.com/formatjs/formatjs/commit/71ae9eb))

## [4.0.1](https://github.com/formatjs/formatjs/compare/intl-messageformat@4.0.0...intl-messageformat@4.0.1) (2019-06-12)

**Note:** Version bump only for package intl-messageformat

# [4.0.0](https://github.com/formatjs/intl-messageformat/compare/intl-messageformat@3.3.0...intl-messageformat@4.0.0) (2019-06-05)

### Features

- add package intl-relativetimeformat ([#51](https://github.com/formatjs/intl-messageformat/issues/51)) ([48c0f43](https://github.com/formatjs/intl-messageformat/commit/48c0f43))
- **intl-messageformat:** rm bundled intl-pluralrules ([a8526c3](https://github.com/formatjs/intl-messageformat/commit/a8526c3))
- **intl-messageformat:** rm rolluped dist ([a126939](https://github.com/formatjs/intl-messageformat/commit/a126939))

### BREAKING CHANGES

- **intl-messageformat:** Change dist files packaged. Entry point should stay the
  same though.
- **intl-messageformat:** We no longer include intl-pluralrules in our main index
  file. Consumer should polyfill accordingly.

# [3.3.0](https://github.com/formatjs/intl-messageformat/compare/intl-messageformat@3.1.4...intl-messageformat@3.3.0) (2019-06-03)

### Features

- **intl-messageformat:** Add `getAst` method ([3d6c289](https://github.com/formatjs/intl-messageformat/commit/3d6c289))

# [3.2.0](https://github.com/formatjs/intl-messageformat/compare/intl-messageformat@3.1.4...intl-messageformat@3.2.0) (2019-06-03)

### Features

- **intl-messageformat:** Add `getAst` method ([3d6c289](https://github.com/formatjs/intl-messageformat/commit/3d6c289))

## [3.1.4](https://github.com/formatjs/intl-messageformat/compare/intl-messageformat@3.1.3...intl-messageformat@3.1.4) (2019-05-31)

**Note:** Version bump only for package intl-messageformat

## [3.1.3](https://github.com/formatjs/intl-messageformat/compare/intl-messageformat@3.1.2...intl-messageformat@3.1.3) (2019-05-28)

### Bug Fixes

- **intl-messageformat:** fix [#36](https://github.com/formatjs/intl-messageformat/issues/36) and config merging ([#40](https://github.com/formatjs/intl-messageformat/issues/40)) ([4a9969f](https://github.com/formatjs/intl-messageformat/commit/4a9969f))

## [3.1.2](https://github.com/formatjs/intl-messageformat/compare/intl-messageformat@3.1.2...intl-messageformat@3.1.2) (2019-05-28)

### Bug Fixes

- **intl-messageformat:** fix [#36](https://github.com/formatjs/intl-messageformat/issues/36) and config merging ([#40](https://github.com/formatjs/intl-messageformat/issues/40)) ([4a9969f](https://github.com/formatjs/intl-messageformat/commit/4a9969f))
