# Change Log

All notable changes to this project will be documented in this file.
See [Conventional Commits](https://conventionalcommits.org) for commit guidelines.

## [13.0.14](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.13...babel-plugin-formatjs@13.0.14) (2027-01-02)


### Bug Fixes

* **formatjs_cli:** normalize whitespace in concatenated messages ([#8737](https://github.com/formatjs/formatjs/issues/8737)) ([e6f58d3](https://github.com/formatjs/formatjs/commit/e6f58d3f34ce52feeb4c69802c6b6ec377156045))
* standardize object description ID generation across extractors ([#8735](https://github.com/formatjs/formatjs/issues/8735)) ([73479f9](https://github.com/formatjs/formatjs/commit/73479f91a1454dde9b5432736955682ac15b110a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.25
    * @formatjs/ts-transformer bumped to 6.0.1

## [13.0.13](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.12...babel-plugin-formatjs@13.0.13) (2026-12-29)


### Bug Fixes

* **@formatjs/ts-transformer:** decode entities in JSX attributes in all extractors ([#8682](https://github.com/formatjs/formatjs/issues/8682)) ([50dede0](https://github.com/formatjs/formatjs/commit/50dede02c241015ae751d624667803176d4a7182)), closes [#8671](https://github.com/formatjs/formatjs/issues/8671)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.24
    * @formatjs/ts-transformer bumped to 6.0.0

## [13.0.12](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.11...babel-plugin-formatjs@13.0.12) (2026-12-19)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/ts-transformer bumped to 5.0.0

## [13.0.11](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.10...babel-plugin-formatjs@13.0.11) (2026-11-08)


### Bug Fixes

* **@formatjs/icu-messageformat-parser:** preserve literal escapes with rawValue ([#7891](https://github.com/formatjs/formatjs/issues/7891)) ([2b4c635](https://github.com/formatjs/formatjs/commit/2b4c6354e7ab8f5b58415eb89bb0620a45d25701))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.23
    * @formatjs/ts-transformer bumped to 4.5.3

## [13.0.10](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.9...babel-plugin-formatjs@13.0.10) (2026-10-31)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/ts-transformer bumped to 4.5.2

## [13.0.9](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.8...babel-plugin-formatjs@13.0.9) (2026-10-27)


### Bug Fixes

* **@formatjs/unplugin:** evaluate local message constants with OXC ([#7686](https://github.com/formatjs/formatjs/issues/7686)) ([e5b666b](https://github.com/formatjs/formatjs/commit/e5b666bd0084f52a3d687ea31670937b39d26e92))

## [13.0.8](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.7...babel-plugin-formatjs@13.0.8) (2026-10-19)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.22
    * @formatjs/ts-transformer bumped to 4.5.1

## [13.0.7](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.6...babel-plugin-formatjs@13.0.7) (2026-10-05)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.21
    * @formatjs/ts-transformer bumped to 4.5.0

## [13.0.6](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.5...babel-plugin-formatjs@13.0.6) (2026-09-19)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.20
    * @formatjs/ts-transformer bumped to 4.4.22

## [13.0.5](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.4...babel-plugin-formatjs@13.0.5) (2026-09-15)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.19
    * @formatjs/ts-transformer bumped to 4.4.21

## [13.0.4](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.3...babel-plugin-formatjs@13.0.4) (2026-09-12)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.18
    * @formatjs/ts-transformer bumped to 4.4.20

## 13.0.3 (2026-09-03)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* build(deps): align Renovate Bazel lock command by @longlho in https://github.com/formatjs/formatjs/pull/7122
* build: cross-compile Python release wheels by @longlho in https://github.com/formatjs/formatjs/pull/7121
* fix: rename Python intl distribution by @longlho in https://github.com/formatjs/formatjs/pull/7123
* fix: validate released Python versions by @longlho in https://github.com/formatjs/formatjs/pull/7125
* feat(formatjs_cli): extract Python format_message calls by @longlho in https://github.com/formatjs/formatjs/pull/7129
* feat(formatjs_intl): align Python runtime fallback by @longlho in https://github.com/formatjs/formatjs/pull/7130
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7133
* build(deps): update Bazel lockfiles for Renovate PRs by @longlho in https://github.com/formatjs/formatjs/pull/7135
* build(deps): publish dispatched Renovate check results by @longlho in https://github.com/formatjs/formatjs/pull/7136
* build(deps): publish Renovate required statuses by @longlho in https://github.com/formatjs/formatjs/pull/7137
* fix(eslint-plugin-formatjs): align message recognition across tools by @longlho in https://github.com/formatjs/formatjs/pull/7151
* fix(babel-plugin-formatjs): support transparent expression wrappers by @longlho in https://github.com/formatjs/formatjs/pull/7156


**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.2...babel-plugin-formatjs@13.0.3

## 13.0.2 (2026-08-30)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* feat(formatjs_intl): accept inline named values by @longlho in https://github.com/formatjs/formatjs/pull/7031
* chore(deps): exclude Renovate from release notes by @longlho in https://github.com/formatjs/formatjs/pull/7030
* feat(eslint-plugin-formatjs): detect glued placeholders by @longlho in https://github.com/formatjs/formatjs/pull/7036
* docs: cover units and calendar names in i18n skill by @longlho in https://github.com/formatjs/formatjs/pull/7042
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7037
* fix(@formatjs/cli-lib): use native extraction by @longlho in https://github.com/formatjs/formatjs/pull/7046
* fix: recover partial npm releases by @longlho in https://github.com/formatjs/formatjs/pull/7053
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7047
* docs: sync i18n best practices skill and guide by @longlho in https://github.com/formatjs/formatjs/pull/7062
* feat: add localization review and translation skills by @longlho in https://github.com/formatjs/formatjs/pull/7065
* docs: add top-level skills section by @longlho in https://github.com/formatjs/formatjs/pull/7066
* refactor: replace Vike with static Vite docs by @longlho in https://github.com/formatjs/formatjs/pull/7068
* docs: add agent skills overview by @longlho in https://github.com/formatjs/formatjs/pull/7069
* docs: document native date range formatting by @longlho in https://github.com/formatjs/formatjs/pull/7070
* test: add local Codex skill evals by @longlho in https://github.com/formatjs/formatjs/pull/7071
* feat(eslint-plugin-formatjs): allow conditional ICU element blocklists by @longlho in https://github.com/formatjs/formatjs/pull/7073
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7064
* test: use neutral brands in skill evals by @longlho in https://github.com/formatjs/formatjs/pull/7090
* feat(formatjs_cli): extract messages from Python by @longlho in https://github.com/formatjs/formatjs/pull/7097
* fix: tighten formatted value placeholder guidance by @longlho in https://github.com/formatjs/formatjs/pull/7099
* fix: retain binary-only Cargo release candidates by @longlho in https://github.com/formatjs/formatjs/pull/7102
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7079
* fix: enable Git long paths for Windows release by @longlho in https://github.com/formatjs/formatjs/pull/7105
* build: cross-compile release artifacts on Linux by @longlho in https://github.com/formatjs/formatjs/pull/7106
* build: add Python native wheel scaffolding by @longlho in https://github.com/formatjs/formatjs/pull/7108
* build: migrate to bazel_lib by @longlho in https://github.com/formatjs/formatjs/pull/7109
* feat: add Python bindings for Rust intl packages by @longlho in https://github.com/formatjs/formatjs/pull/7111
* fix: configure Python Release Please strategy by @longlho in https://github.com/formatjs/formatjs/pull/7114
* fix: bootstrap Python package versions by @longlho in https://github.com/formatjs/formatjs/pull/7117
* build(deps): regenerate Bazel lockfile in Renovate updates by @longlho in https://github.com/formatjs/formatjs/pull/7119


**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.1...babel-plugin-formatjs@13.0.2

## 13.0.1 (2026-08-07)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@13.0.0...babel-plugin-formatjs@13.0.1


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.17
    * @formatjs/ts-transformer bumped to 4.4.19

## 13.0.0 (2026-07-30)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@12.0.0...babel-plugin-formatjs@13.0.0


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.16
    * @formatjs/ts-transformer bumped to 4.4.18

## 12.0.0 (2026-07-16)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.16...babel-plugin-formatjs@12.0.0


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.15
    * @formatjs/ts-transformer bumped to 4.4.17

## 11.3.16 (2026-07-11)

## What's Changed
* fix(@formatjs/icu-skeleton-parser): map e/c weekday counts 4/5/6 to long/narrow/short by @spokodev in https://github.com/formatjs/formatjs/pull/6852
* fix(deps): materialize published package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6844
* feat(@formatjs/intl-datetimeformat): update IANA timezone database to 2026c by @longlho in https://github.com/formatjs/formatjs/pull/6854
* build(@formatjs/intl-datetimeformat): make tzdata generation hermetic by @longlho in https://github.com/formatjs/formatjs/pull/6855
* fix(deps): update package manifests in release PRs by @longlho in https://github.com/formatjs/formatjs/pull/6856
* docs: update upgrade guide to reflect relaxed React 18 support by @yslpn in https://github.com/formatjs/formatjs/pull/6818

## New Contributors
* @yslpn made their first contribution in https://github.com/formatjs/formatjs/pull/6818

**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.15...babel-plugin-formatjs@11.3.16


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.14
    * @formatjs/ts-transformer bumped to 4.4.16

## 11.3.15 (2026-07-09)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.14...babel-plugin-formatjs@11.3.15


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.13
    * @formatjs/ts-transformer bumped to 4.4.15

## 11.3.14 (2026-06-25)

## What's Changed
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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.13...babel-plugin-formatjs@11.3.14


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.12
    * @formatjs/ts-transformer bumped to 4.4.14

## 11.3.13 (2026-06-15)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.12...babel-plugin-formatjs@11.3.13

## 11.3.12 (2026-06-05)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.11...babel-plugin-formatjs@11.3.12


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/ts-transformer bumped to 4.4.13

## 11.3.11 (2026-06-03)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.10...babel-plugin-formatjs@11.3.11


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.11
    * @formatjs/ts-transformer bumped to 4.4.12

## 11.3.10 (2026-05-27)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.9...babel-plugin-formatjs@11.3.10


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/ts-transformer bumped to 4.4.11

## [11.3.9](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.8...babel-plugin-formatjs@11.3.9) (2026-05-22)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.3.8](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.7...babel-plugin-formatjs@11.3.8) (2026-05-15)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.3.7](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.6...babel-plugin-formatjs@11.3.7) (2026-05-12)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.3.6](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.5...babel-plugin-formatjs@11.3.6) (2026-05-05)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.3.5](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.4...babel-plugin-formatjs@11.3.5) (2026-04-29)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.3.4](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.3...babel-plugin-formatjs@11.3.4) (2026-04-24)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.3.3](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.2...babel-plugin-formatjs@11.3.3) (2026-04-13)

### Reverts

* **deps:** revert gazelle migration phases 1-3 ([#6205](https://github.com/formatjs/formatjs/issues/6205)) ([4c04aa2](https://github.com/formatjs/formatjs/commit/4c04aa2726107ab1d0b9dab8a54a82fa62a73680)), closes [#6197](https://github.com/formatjs/formatjs/issues/6197) [#6198](https://github.com/formatjs/formatjs/issues/6198) [#6199](https://github.com/formatjs/formatjs/issues/6199) [#6195](https://github.com/formatjs/formatjs/issues/6195) [#6196](https://github.com/formatjs/formatjs/issues/6196) - by @longlho

## [11.3.2](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.1...babel-plugin-formatjs@11.3.2) (2026-03-27)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.3.1](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.3.0...babel-plugin-formatjs@11.3.1) (2026-03-17)

**Note:** Version bump only for package babel-plugin-formatjs

# [11.3.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.2.5...babel-plugin-formatjs@11.3.0) (2026-03-17)

### Features

* **@formatjs/cli-lib:** add AbortSignal support to extract() and compile() ([#6131](https://github.com/formatjs/formatjs/issues/6131)) ([19fd7e0](https://github.com/formatjs/formatjs/commit/19fd7e07049d44a5f3b282d3930616690d9fb3e6)), closes [#6067](https://github.com/formatjs/formatjs/issues/6067) - by @longlho

## [11.2.5](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.2.4...babel-plugin-formatjs@11.2.5) (2026-03-16)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.2.4](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.2.3...babel-plugin-formatjs@11.2.4) (2026-02-19)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.2.3](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.2.2...babel-plugin-formatjs@11.2.3) (2026-02-03)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.2.2](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.2.1...babel-plugin-formatjs@11.2.2) (2026-02-01)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.2.1](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.2.0...babel-plugin-formatjs@11.2.1) (2026-01-19)

### Bug Fixes

* **@formatjs/ts-transformer:** add file and line info to flatten errors, fix [#4161](https://github.com/formatjs/formatjs/issues/4161) ([5d9e982](https://github.com/formatjs/formatjs/commit/5d9e982d84667040978e35bb6429a0359b5545df)) - by @longlho

# [11.2.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.1.1...babel-plugin-formatjs@11.2.0) (2026-01-15)

### Features

* **@formatjs/intl-segmenter:** improve Unicode 17.0 Format/Extend transparency and upgrade deps ([#5862](https://github.com/formatjs/formatjs/issues/5862)) ([effeb9c](https://github.com/formatjs/formatjs/commit/effeb9cd9d26f8c43c1e3df64a84c42dc7b12043)), closes [#29](https://github.com/formatjs/formatjs/issues/29) - by @longlho

## [11.1.1](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.1.0...babel-plugin-formatjs@11.1.1) (2026-01-06)

**Note:** Version bump only for package babel-plugin-formatjs

# [11.1.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.0.8...babel-plugin-formatjs@11.1.0) (2026-01-02)

### Bug Fixes

* **@formatjs/ts-transformer:** fix optional chaining extraction, fix [#4471](https://github.com/formatjs/formatjs/issues/4471) ([#5755](https://github.com/formatjs/formatjs/issues/5755)) ([13b729e](https://github.com/formatjs/formatjs/commit/13b729ea1f486986a1d66127998ff4638a4a7213)) - by @longlho

### Features

* **@formatjs/ts-transformer:** flatten before id generation, fix [#3537](https://github.com/formatjs/formatjs/issues/3537) ([#5790](https://github.com/formatjs/formatjs/issues/5790)) ([ea3a9d7](https://github.com/formatjs/formatjs/commit/ea3a9d7ba811a7f24ac1495295a07ae2db653f99)) - by @longlho

## [11.0.8](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.0.7...babel-plugin-formatjs@11.0.8) (2025-12-28)

### Bug Fixes

* **babel-plugin-formatjs:** remove stray `console.log` ([#5712](https://github.com/formatjs/formatjs/issues/5712)) ([da45180](https://github.com/formatjs/formatjs/commit/da45180c1733d41e983ff49d295d878dd5c86f98)) - by @andersk

## [11.0.7](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.0.6...babel-plugin-formatjs@11.0.7) (2025-12-26)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.0.6](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.0.5...babel-plugin-formatjs@11.0.6) (2025-12-23)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.0.5](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.0.4...babel-plugin-formatjs@11.0.5) (2025-12-23)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.0.4](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.0.3...babel-plugin-formatjs@11.0.4) (2025-12-19)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.0.3](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.0.2...babel-plugin-formatjs@11.0.3) (2025-12-18)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.0.2](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.0.1...babel-plugin-formatjs@11.0.2) (2025-12-17)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.0.1](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@11.0.0...babel-plugin-formatjs@11.0.1) (2025-12-15)

**Note:** Version bump only for package babel-plugin-formatjs

## [11.0.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.41...babel-plugin-formatjs@11.0.0) (2025-12-15)

### ⚠ BREAKING CHANGES

* **babel-plugin-formatjs:** convert to ESM only (breaking change) (#5202)

### Features

* **babel-plugin-formatjs:** convert to ESM only (breaking change) ([#5202](https://github.com/formatjs/formatjs/issues/5202)) ([7e13d3a](https://github.com/formatjs/formatjs/commit/7e13d3a82810badce3390f03b46d5e502c9cf538)) - by @longlho

### Bug Fixes

* **babel-plugin-formatjs:** small ext miss ([#5211](https://github.com/formatjs/formatjs/issues/5211)) ([c9f4370](https://github.com/formatjs/formatjs/commit/c9f4370080a8124ca6968e223b79458e65ae242b)) - by @longlho

## [10.5.41](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.40...babel-plugin-formatjs@10.5.41) (2025-10-09)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.40](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.39...babel-plugin-formatjs@10.5.40) (2025-10-03)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.39](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.38...babel-plugin-formatjs@10.5.39) (2025-06-15)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.38](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.37...babel-plugin-formatjs@10.5.38) (2025-05-05)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.37](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.36...babel-plugin-formatjs@10.5.37) (2025-03-26)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.36](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.35...babel-plugin-formatjs@10.5.36) (2025-03-23)

### Bug Fixes

* **babel-plugin-formatjs:** update [@babel](https://github.com/babel) dep for security fix ([13075e1](https://github.com/formatjs/formatjs/commit/13075e176dc8975345061d4d4781ddb1da6b5703)), closes [#4908](https://github.com/formatjs/formatjs/issues/4908) - by @longlho

## [10.5.35](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.34...babel-plugin-formatjs@10.5.35) (2025-02-09)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.34](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.33...babel-plugin-formatjs@10.5.34) (2025-01-20)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.33](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.32...babel-plugin-formatjs@10.5.33) (2025-01-20)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.32](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.31...babel-plugin-formatjs@10.5.32) (2025-01-20)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.31](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.30...babel-plugin-formatjs@10.5.31) (2025-01-17)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.30](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.29...babel-plugin-formatjs@10.5.30) (2025-01-02)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.29](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.28...babel-plugin-formatjs@10.5.29) (2024-12-09)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.28](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.27...babel-plugin-formatjs@10.5.28) (2024-12-09)

### Bug Fixes

* turn on isolatedDeclarations and specify explicit types everywhere ([4d855c2](https://github.com/formatjs/formatjs/commit/4d855c2324426633eb84c346c76a5fd1ac854780)) - by @longlho

## [10.5.27](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.26...babel-plugin-formatjs@10.5.27) (2024-12-08)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.26](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.25...babel-plugin-formatjs@10.5.26) (2024-11-18)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.25](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.24...babel-plugin-formatjs@10.5.25) (2024-11-18)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.24](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.23...babel-plugin-formatjs@10.5.24) (2024-11-04)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.23](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.22...babel-plugin-formatjs@10.5.23) (2024-11-02)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.22](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.21...babel-plugin-formatjs@10.5.22) (2024-10-25)

### Bug Fixes

* relax tslib req to 2 instead of 2.7 ([930c3e8](https://github.com/formatjs/formatjs/commit/930c3e8ddcc160fde7466449575455f135f78ca6)) - by @longlho

## [10.5.21](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.20...babel-plugin-formatjs@10.5.21) (2024-10-25)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.20](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.19...babel-plugin-formatjs@10.5.20) (2024-10-24)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.19](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.18...babel-plugin-formatjs@10.5.19) (2024-10-21)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.18](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.16...babel-plugin-formatjs@10.5.18) (2024-10-12)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.17](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.16...babel-plugin-formatjs@10.5.17) (2024-10-09)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.16](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.15...babel-plugin-formatjs@10.5.16) (2024-05-19)

### Bug Fixes

* **deps:** update dependency @babel/traverse to v7.23.2 [security] ([#4361](https://github.com/formatjs/formatjs/issues/4361)) ([db7f965](https://github.com/formatjs/formatjs/commit/db7f9656012af5b65cb9174e031f48b5cf4bf325)) - by @renovate[bot]

## [10.5.15](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.14...babel-plugin-formatjs@10.5.15) (2024-05-18)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.14](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.13...babel-plugin-formatjs@10.5.14) (2024-03-24)

### Bug Fixes

* **babel-plugin-formatjs:** fix crash on arg-less $t ([#4342](https://github.com/formatjs/formatjs/issues/4342)) ([4362708](https://github.com/formatjs/formatjs/commit/4362708bea89178dbb9700ed39c8515080dd2b89)) - by @alexzherdev

## [10.5.13](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.12...babel-plugin-formatjs@10.5.13) (2024-01-26)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.12](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.11...babel-plugin-formatjs@10.5.12) (2024-01-16)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.11](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.10...babel-plugin-formatjs@10.5.11) (2024-01-16)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.10](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.9...babel-plugin-formatjs@10.5.10) (2023-11-14)

### Bug Fixes

* **@formatjs/intl-durationformat:** add polyfill detector + docs ([d6d237a](https://github.com/formatjs/formatjs/commit/d6d237a2ffca73d5e3824df17bf5ebf7e7b135a8)) - by @

## [10.5.9](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.8...babel-plugin-formatjs@10.5.9) (2023-11-12)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.8](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.7...babel-plugin-formatjs@10.5.8) (2023-11-06)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.7](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.6...babel-plugin-formatjs@10.5.7) (2023-10-16)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.6](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.5...babel-plugin-formatjs@10.5.6) (2023-09-18)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.5](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.4...babel-plugin-formatjs@10.5.5) (2023-09-10)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.4](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.3...babel-plugin-formatjs@10.5.4) (2023-09-07)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.3](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.2...babel-plugin-formatjs@10.5.3) (2023-06-12)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.5.2](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.1...babel-plugin-formatjs@10.5.2) (2023-06-06)

### Bug Fixes

* **@formatjs/swc-plugin-experimental:** visit JSX nested within the call expression ([#4111](https://github.com/formatjs/formatjs/issues/4111)) ([0d73ea7](https://github.com/formatjs/formatjs/commit/0d73ea7bfd8a5af4116a6e275bf21f163128ddce))

## [10.5.1](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.5.0...babel-plugin-formatjs@10.5.1) (2023-05-01)

**Note:** Version bump only for package babel-plugin-formatjs

# [10.5.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.4.0...babel-plugin-formatjs@10.5.0) (2023-04-17)

### Features

* upgrade TS support to v5 ([2c43dc1](https://github.com/formatjs/formatjs/commit/2c43dc1275d7ca940fae80419e3d6e4143bfbfef))

# [10.4.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.36...babel-plugin-formatjs@10.4.0) (2023-02-20)

### Features

* **babel-plugin-formatjs:** support $t by default ([f55cd1d](https://github.com/formatjs/formatjs/commit/f55cd1dadc0f01aba7a461357b061abae86d1d41))

## [10.3.36](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.35...babel-plugin-formatjs@10.3.36) (2023-01-30)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.35](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.34...babel-plugin-formatjs@10.3.35) (2022-12-02)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.34](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.32...babel-plugin-formatjs@10.3.34) (2022-12-01)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.33](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.32...babel-plugin-formatjs@10.3.33) (2022-12-01)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.32](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.31...babel-plugin-formatjs@10.3.32) (2022-11-29)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.31](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.30...babel-plugin-formatjs@10.3.31) (2022-10-17)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.30](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.29...babel-plugin-formatjs@10.3.30) (2022-10-13)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.29](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.28...babel-plugin-formatjs@10.3.29) (2022-09-28)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.28](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.27...babel-plugin-formatjs@10.3.28) (2022-08-27)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.27](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.26...babel-plugin-formatjs@10.3.27) (2022-08-21)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.26](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.25...babel-plugin-formatjs@10.3.26) (2022-08-18)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.25](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.24...babel-plugin-formatjs@10.3.25) (2022-07-04)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.24](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.23...babel-plugin-formatjs@10.3.24) (2022-06-06)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.23](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.22...babel-plugin-formatjs@10.3.23) (2022-05-20)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.22](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.21...babel-plugin-formatjs@10.3.22) (2022-05-19)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.21](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.20...babel-plugin-formatjs@10.3.21) (2022-05-19)

### Bug Fixes

* **react-intl:** fix type issue with react18, fix [#3550](https://github.com/formatjs/formatjs/issues/3550) ([2567b93](https://github.com/formatjs/formatjs/commit/2567b932c5d18b097a43842563046c20ce0c49f1))

## [10.3.20](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.19...babel-plugin-formatjs@10.3.20) (2022-04-27)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.19](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.18...babel-plugin-formatjs@10.3.19) (2022-03-26)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.18](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.17...babel-plugin-formatjs@10.3.18) (2022-02-06)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.17](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.16...babel-plugin-formatjs@10.3.17) (2022-01-24)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.16](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.15...babel-plugin-formatjs@10.3.16) (2022-01-20)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.15](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.14...babel-plugin-formatjs@10.3.15) (2022-01-09)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.14](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.13...babel-plugin-formatjs@10.3.14) (2022-01-03)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.13](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.12...babel-plugin-formatjs@10.3.13) (2022-01-03)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.12](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.11...babel-plugin-formatjs@10.3.12) (2021-12-01)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.11](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.10...babel-plugin-formatjs@10.3.11) (2021-10-22)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.10](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.9...babel-plugin-formatjs@10.3.10) (2021-10-17)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.9](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.8...babel-plugin-formatjs@10.3.9) (2021-09-27)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.8](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.7...babel-plugin-formatjs@10.3.8) (2021-09-04)

### Bug Fixes

* **babel-plugin-formatjs:** dont try to compile already compiled messages, fix [#3112](https://github.com/formatjs/formatjs/issues/3112) ([c29db02](https://github.com/formatjs/formatjs/commit/c29db02fee342964e42fda2bd224a48df92e474b))

## [10.3.7](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.6...babel-plugin-formatjs@10.3.7) (2021-08-24)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.6](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.5...babel-plugin-formatjs@10.3.6) (2021-08-21)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.5](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.4...babel-plugin-formatjs@10.3.5) (2021-08-15)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.4](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.3...babel-plugin-formatjs@10.3.4) (2021-08-06)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.3](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.2...babel-plugin-formatjs@10.3.3) (2021-07-24)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.2](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.1...babel-plugin-formatjs@10.3.2) (2021-07-06)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.3.1](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.3.0...babel-plugin-formatjs@10.3.1) (2021-06-26)

**Note:** Version bump only for package babel-plugin-formatjs

# [10.3.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.20...babel-plugin-formatjs@10.3.0) (2021-06-21)

### Features

* **babel-plugin-formatjs:** skip message extraction if defaultMessage isn't provided ([#2975](https://github.com/formatjs/formatjs/issues/2975)) ([cb4e5bd](https://github.com/formatjs/formatjs/commit/cb4e5bd960105641116c3ed1dc5bf413d4184a6f))

## [10.2.20](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.19...babel-plugin-formatjs@10.2.20) (2021-06-14)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.19](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.18...babel-plugin-formatjs@10.2.19) (2021-06-09)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.18](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.17...babel-plugin-formatjs@10.2.18) (2021-06-05)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.17](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.16...babel-plugin-formatjs@10.2.17) (2021-06-04)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.16](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.15...babel-plugin-formatjs@10.2.16) (2021-06-01)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.15](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.14...babel-plugin-formatjs@10.2.15) (2021-05-23)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.14](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.13...babel-plugin-formatjs@10.2.14) (2021-05-20)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.13](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.12...babel-plugin-formatjs@10.2.13) (2021-05-17)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.12](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.11...babel-plugin-formatjs@10.2.12) (2021-05-10)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.11](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.10...babel-plugin-formatjs@10.2.11) (2021-05-02)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.10](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.9...babel-plugin-formatjs@10.2.10) (2021-04-26)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.9](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.8...babel-plugin-formatjs@10.2.9) (2021-04-26)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.8](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.7...babel-plugin-formatjs@10.2.8) (2021-04-21)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.7](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.6...babel-plugin-formatjs@10.2.7) (2021-04-12)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.6](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.5...babel-plugin-formatjs@10.2.6) (2021-04-04)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.5](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.4...babel-plugin-formatjs@10.2.5) (2021-04-03)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.4](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.3...babel-plugin-formatjs@10.2.4) (2021-03-30)

### Bug Fixes

* **babel-plugin-formatjs:** Support string literal keys for defineMessage ([#2775](https://github.com/formatjs/formatjs/issues/2775)) ([23c564f](https://github.com/formatjs/formatjs/commit/23c564ff38c4b95ce925618df09441eb2004320f))

## [10.2.3](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.2...babel-plugin-formatjs@10.2.3) (2021-03-28)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.2](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.1...babel-plugin-formatjs@10.2.2) (2021-03-28)

**Note:** Version bump only for package babel-plugin-formatjs

## [10.2.1](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.2.0...babel-plugin-formatjs@10.2.1) (2021-03-27)

### Bug Fixes

* **babel-plugin-formatjs:** fix missing dep ([9908e58](https://github.com/formatjs/formatjs/commit/9908e58e2089783a570921b9c684aa6f455f54e0))

# [10.2.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.1.0...babel-plugin-formatjs@10.2.0) (2021-03-27)

### Features

* **babel-plugin-formatjs:** switch parser to @formatjs/icu-messageformat-parser (6x faster) ([89fdade](https://github.com/formatjs/formatjs/commit/89fdade3b96f56fadf62e2126b9e7f5483b67cfe))

# [10.1.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@10.0.0...babel-plugin-formatjs@10.1.0) (2021-03-26)

### Features

* **babel-plugin-formatjs:** specify default idInterpolationPattern, fix [#2755](https://github.com/formatjs/formatjs/issues/2755) ([6fbc344](https://github.com/formatjs/formatjs/commit/6fbc344103ca67b96754f1fa18e5ad4096d15621))

# [10.0.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.2.5...babel-plugin-formatjs@10.0.0) (2021-03-26)

### Features

* **babel-plugin-formatjs:** change default value for idInterpolationPattern to [sha512:contenthash:base64:6] in order to avoid hash collisions happening with [contenthash:5] ([635633d](https://github.com/formatjs/formatjs/commit/635633d9aa6db0c02e340c96cb56fffe2cde54ee))

### BREAKING CHANGES

* **babel-plugin-formatjs:** If you don't explicitly set the ID pattern this will result in a new IDs for your lang files

## [9.2.5](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.2.4...babel-plugin-formatjs@9.2.5) (2021-03-15)

**Note:** Version bump only for package babel-plugin-formatjs

## [9.2.4](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.2.3...babel-plugin-formatjs@9.2.4) (2021-03-10)

### Bug Fixes

* **babel-plugin-formatjs:** fix node insertion issue, fix [#2663](https://github.com/formatjs/formatjs/issues/2663) ([d06d410](https://github.com/formatjs/formatjs/commit/d06d4107d5dedf91f99cd6d433f346aa65c6fe1e))

## [9.2.3](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.2.2...babel-plugin-formatjs@9.2.3) (2021-03-08)

### Bug Fixes

* **babel-plugin-formatjs:** remove msg aggregation, fix [#2663](https://github.com/formatjs/formatjs/issues/2663) ([4dbbec9](https://github.com/formatjs/formatjs/commit/4dbbec9ce41ed29af1acd6ba2e544836ddb23a5c))

## [9.2.2](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.2.1...babel-plugin-formatjs@9.2.2) (2021-03-01)

**Note:** Version bump only for package babel-plugin-formatjs

## [9.2.1](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.2.0...babel-plugin-formatjs@9.2.1) (2021-02-25)

### Bug Fixes

* bump tslib version dep ([37577d2](https://github.com/formatjs/formatjs/commit/37577d22bf28d23de1d8013ba0047cf221ad8840)), closes [#2645](https://github.com/formatjs/formatjs/issues/2645)

# [9.2.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.1.4...babel-plugin-formatjs@9.2.0) (2021-02-25)

### Features

* **babel-plugin-formatjs:** relax function call check to allow foobar.formatMessage ([d26dfdd](https://github.com/formatjs/formatjs/commit/d26dfdd0bf431b00df6bd7411e3fd4ff98b6e2b4))

## [9.1.4](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.1.3...babel-plugin-formatjs@9.1.4) (2021-02-25)

**Note:** Version bump only for package babel-plugin-formatjs

## [9.1.3](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.1.2...babel-plugin-formatjs@9.1.3) (2021-02-22)

**Note:** Version bump only for package babel-plugin-formatjs

## [9.1.2](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.1.1...babel-plugin-formatjs@9.1.2) (2021-02-21)

**Note:** Version bump only for package babel-plugin-formatjs

## [9.1.1](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.1.0...babel-plugin-formatjs@9.1.1) (2021-02-21)

**Note:** Version bump only for package babel-plugin-formatjs

# [9.1.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.0.4...babel-plugin-formatjs@9.1.0) (2021-02-13)

### Features

* **babel-plugin-formatjs:** support preserving whitespace and newlines ([0172f46](https://github.com/formatjs/formatjs/commit/0172f46e3e4b554c25579bb7c3563b2879522d91))

## [9.0.4](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.0.3...babel-plugin-formatjs@9.0.4) (2021-01-27)

**Note:** Version bump only for package babel-plugin-formatjs

## [9.0.3](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.0.2...babel-plugin-formatjs@9.0.3) (2021-01-26)

**Note:** Version bump only for package babel-plugin-formatjs

## [9.0.2](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.0.1...babel-plugin-formatjs@9.0.2) (2021-01-25)

**Note:** Version bump only for package babel-plugin-formatjs

## [9.0.1](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@9.0.0...babel-plugin-formatjs@9.0.1) (2021-01-05)

**Note:** Version bump only for package babel-plugin-formatjs

# [9.0.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@8.4.0...babel-plugin-formatjs@9.0.0) (2021-01-04)

### Bug Fixes

* **babel-plugin-formatjs:** fix package description ([69c509d](https://github.com/formatjs/formatjs/commit/69c509dc7a7d76c37263bb6b185af26c939a7028))

### Features

* **babel-plugin-formatjs:** change result metadata key from react-intl to formatjs ([73a8d2f](https://github.com/formatjs/formatjs/commit/73a8d2f01977aa16055dfe275a2f66584e279a10))
* **babel-plugin-formatjs:** remove moduleSourceName and extractFromFormatMessageCall (on by default) ([e310baf](https://github.com/formatjs/formatjs/commit/e310baf561b0313f251d16e9b97109cd40cbcf0e))

### BREAKING CHANGES

* **babel-plugin-formatjs:** `moduleSourceName` is not relevant and used a whole
lot. We've removed `extractFromFormatMessageCall` and turn it on by
default to avoid config confusion.
* **babel-plugin-formatjs:** If you use this plugin programmatically,
`metadata['react-int']` is now `metadata['formatjs']`

# [8.4.0](https://github.com/formatjs/formatjs/compare/babel-plugin-formatjs@8.3.0...babel-plugin-formatjs@8.4.0) (2021-01-04)

### Features

* **babel-plugin-formatjs:** add additionalFunctionNames feature to extract from custom function calls ([043ac50](https://github.com/formatjs/formatjs/commit/043ac509da0e55a8639877a35550df81385a3155))

# 8.3.0 (2021-01-04)

### Features

* **babel-plugin-formatjs:** rename babel-plugin-react-intl to babel-plugin-formatjs ([c9357b7](https://github.com/formatjs/formatjs/commit/c9357b7968c3c7e5c9335ff0058e47da0cb5c6c7))

## [8.2.25](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.24...babel-plugin-react-intl@8.2.25) (2021-01-04)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.24](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.23...babel-plugin-react-intl@8.2.24) (2021-01-02)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.23](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.22...babel-plugin-react-intl@8.2.23) (2021-01-01)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.22](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.21...babel-plugin-react-intl@8.2.22) (2020-12-17)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.21](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.20...babel-plugin-react-intl@8.2.21) (2020-11-27)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.20](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.19...babel-plugin-react-intl@8.2.20) (2020-11-26)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.19](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.18...babel-plugin-react-intl@8.2.19) (2020-11-20)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.18](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.17...babel-plugin-react-intl@8.2.18) (2020-11-19)

### Bug Fixes

* **babel-plugin-react-intl:** idInterpolationPattern ([#2311](https://github.com/formatjs/formatjs/issues/2311)) ([2cb1249](https://github.com/formatjs/formatjs/commit/2cb1249ef68b04ca75c0ce2d1e55ec1086de2532))

## [8.2.17](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.16...babel-plugin-react-intl@8.2.17) (2020-11-12)

### Bug Fixes

* **babel-plugin-react-intl:** fix babel crash with `removeDefaultMessage` ([#2306](https://github.com/formatjs/formatjs/issues/2306)) ([847bee8](https://github.com/formatjs/formatjs/commit/847bee8c084e0093dc233d578719aff3702a7939)), closes [#2305](https://github.com/formatjs/formatjs/issues/2305)

## [8.2.16](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.15...babel-plugin-react-intl@8.2.16) (2020-11-10)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.15](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.14...babel-plugin-react-intl@8.2.15) (2020-11-09)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.14](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.13...babel-plugin-react-intl@8.2.14) (2020-11-09)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.13](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.12...babel-plugin-react-intl@8.2.13) (2020-11-05)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.12](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.11...babel-plugin-react-intl@8.2.12) (2020-11-05)

### Bug Fixes

* **babel-plugin-react-intl:** lock down monorepo dep version ([652daa7](https://github.com/formatjs/formatjs/commit/652daa754a91e35384a4a17f64916478126696e2))

## [8.2.11](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.10...babel-plugin-react-intl@8.2.11) (2020-11-04)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.10](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.9...babel-plugin-react-intl@8.2.10) (2020-10-28)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.9](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.8...babel-plugin-react-intl@8.2.9) (2020-10-27)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.8](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.7...babel-plugin-react-intl@8.2.8) (2020-10-25)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.7](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.6...babel-plugin-react-intl@8.2.7) (2020-10-10)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.6](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.5...babel-plugin-react-intl@8.2.6) (2020-10-08)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.5](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.4...babel-plugin-react-intl@8.2.5) (2020-10-01)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.4](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.3...babel-plugin-react-intl@8.2.4) (2020-09-25)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.3](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.2...babel-plugin-react-intl@8.2.3) (2020-09-18)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.2](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.1...babel-plugin-react-intl@8.2.2) (2020-09-12)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.2.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.2.0...babel-plugin-react-intl@8.2.1) (2020-09-09)

**Note:** Version bump only for package babel-plugin-react-intl

# [8.2.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.11...babel-plugin-react-intl@8.2.0) (2020-09-03)

### Features

* **babel-plugin-react-intl:** trim trailing/leading spaces, newlines & consecutive whitespaces ([9d0ead2](https://github.com/formatjs/formatjs/commit/9d0ead288c7f2de8047de658d604e810664236d8)), closes [#2028](https://github.com/formatjs/formatjs/issues/2028)

## [8.1.11](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.10...babel-plugin-react-intl@8.1.11) (2020-08-30)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.1.10](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.9...babel-plugin-react-intl@8.1.10) (2020-08-28)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.1.9](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.8...babel-plugin-react-intl@8.1.9) (2020-08-25)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.1.8](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.7...babel-plugin-react-intl@8.1.8) (2020-08-22)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.1.7](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.6...babel-plugin-react-intl@8.1.7) (2020-08-21)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.1.6](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.5...babel-plugin-react-intl@8.1.6) (2020-08-20)

### Bug Fixes

* bump intl-messageformat-parser ([8bbfa04](https://github.com/formatjs/formatjs/commit/8bbfa047da159662700b7e500879da20e54c0f0b))

## [8.1.5](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.4...babel-plugin-react-intl@8.1.5) (2020-08-19)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.1.4](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.3...babel-plugin-react-intl@8.1.4) (2020-08-19)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.1.3](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.2...babel-plugin-react-intl@8.1.3) (2020-08-18)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.1.2](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.1...babel-plugin-react-intl@8.1.2) (2020-08-17)

**Note:** Version bump only for package babel-plugin-react-intl

## [8.1.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.1.0...babel-plugin-react-intl@8.1.1) (2020-08-14)

**Note:** Version bump only for package babel-plugin-react-intl

# [8.1.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.0.1...babel-plugin-react-intl@8.1.0) (2020-08-14)

### Features

* **babel-plugin-react-intl:** add --ast flag to compile defaultMessage to AST during transpilation ([1953149](https://github.com/formatjs/formatjs/commit/19531490a70c6d9a43ffdfe85c0b48a0ad0efa92))

## [8.0.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@8.0.0...babel-plugin-react-intl@8.0.1) (2020-08-13)

**Note:** Version bump only for package babel-plugin-react-intl

# [8.0.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.9.4...babel-plugin-react-intl@8.0.0) (2020-08-09)

### Features

* **babel-plugin-react-intl:** remove `messagesDir`, `workspaceRoot`, `outputEmptyJson` ([47ca556](https://github.com/formatjs/formatjs/commit/47ca556c1405eec7b7b2660275ae84a019112b2b))

### BREAKING CHANGES

* **babel-plugin-react-intl:** Since we've introduced `@formatjs/cli` and multiple
guides regarding i18n workflow, we want to consolidate extraction to the
CLI instead of combining it with code transformation as a side effects.
Therefore, since this release `babel-plugin-react-intl` will be purely
for code transformation such as validating messages, remove description,
autoinject IDs and remove descriptions.
All extractions should be done using `@formatjs/cli` using `npx formatjs
extract` & `npx formatjs compile`.

## [7.9.4](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.9.3...babel-plugin-react-intl@7.9.4) (2020-08-07)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.9.3](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.9.2...babel-plugin-react-intl@7.9.3) (2020-08-06)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.9.2](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.9.1...babel-plugin-react-intl@7.9.2) (2020-07-29)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.9.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.9.0...babel-plugin-react-intl@7.9.1) (2020-07-25)

### Bug Fixes

* **babel-plugin-react-intl:** tweak overrideIdFn signature in options ([4fd8163](https://github.com/formatjs/formatjs/commit/4fd81632722bea7dcad54588dca5d711e8e9cb64))

# [7.9.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.8.3...babel-plugin-react-intl@7.9.0) (2020-07-24)

### Bug Fixes

* **babel-plugin-react-intl:** default idInterpolationPattern to [contenthash:5] ([1530f78](https://github.com/formatjs/formatjs/commit/1530f7870b849e8fab3f140a642e719877f0000e))

### Features

* **babel-plugin-react-intl:** introduce idInterpolationPattern option ([61eb96e](https://github.com/formatjs/formatjs/commit/61eb96ed70c4698e24373ba33110419fcea746c1))

## [7.8.3](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.8.2...babel-plugin-react-intl@7.8.3) (2020-07-21)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.8.2](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.8.1...babel-plugin-react-intl@7.8.2) (2020-07-17)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.8.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.8.0...babel-plugin-react-intl@7.8.1) (2020-07-16)

**Note:** Version bump only for package babel-plugin-react-intl

# [7.8.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.7.3...babel-plugin-react-intl@7.8.0) (2020-07-15)

### Features

* **babel-plugin-react-intl:** add `workspaceRoot` option, fix [#1649](https://github.com/formatjs/formatjs/issues/1649) ([16df60b](https://github.com/formatjs/formatjs/commit/16df60bc091a517df6d9cf072b5c6dba49de3a8c))

## [7.7.3](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.7.1...babel-plugin-react-intl@7.7.3) (2020-07-14)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.7.2](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.7.1...babel-plugin-react-intl@7.7.2) (2020-07-14)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.7.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.7.0...babel-plugin-react-intl@7.7.1) (2020-07-14)

**Note:** Version bump only for package babel-plugin-react-intl

# [7.7.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.28...babel-plugin-react-intl@7.7.0) (2020-07-14)

### Features

* publish ([b6e3465](https://github.com/formatjs/formatjs/commit/b6e3465ac95b3fa481f3c89f077a66ac004f7c27))
* **babel-plugin-react-intl:** rm references to @formatjs/macro ([508df3b](https://github.com/formatjs/formatjs/commit/508df3bbbfcd3aafdeb368e67062581a7f804154))

# [7.6.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.28...babel-plugin-react-intl@7.6.0) (2020-07-09)

### Features

* **babel-plugin-react-intl:** rm references to @formatjs/macro ([508df3b](https://github.com/formatjs/formatjs/commit/508df3bbbfcd3aafdeb368e67062581a7f804154))

## [7.5.28](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.27...babel-plugin-react-intl@7.5.28) (2020-07-03)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.27](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.26...babel-plugin-react-intl@7.5.27) (2020-07-03)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.26](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.25...babel-plugin-react-intl@7.5.26) (2020-07-03)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.25](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.24...babel-plugin-react-intl@7.5.25) (2020-07-01)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.24](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.23...babel-plugin-react-intl@7.5.24) (2020-06-26)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.23](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.22...babel-plugin-react-intl@7.5.23) (2020-06-23)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.22](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.21...babel-plugin-react-intl@7.5.22) (2020-06-23)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.21](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.20...babel-plugin-react-intl@7.5.21) (2020-06-20)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.20](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.19...babel-plugin-react-intl@7.5.20) (2020-06-06)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.19](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.18...babel-plugin-react-intl@7.5.19) (2020-06-06)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.18](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.17...babel-plugin-react-intl@7.5.18) (2020-06-04)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.17](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.16...babel-plugin-react-intl@7.5.17) (2020-06-04)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.16](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.15...babel-plugin-react-intl@7.5.16) (2020-06-03)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.15](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.14...babel-plugin-react-intl@7.5.15) (2020-05-28)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.14](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.13...babel-plugin-react-intl@7.5.14) (2020-05-27)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.13](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.12...babel-plugin-react-intl@7.5.13) (2020-05-25)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.12](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.11...babel-plugin-react-intl@7.5.12) (2020-05-23)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.11](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.10...babel-plugin-react-intl@7.5.11) (2020-05-23)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.10](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.9...babel-plugin-react-intl@7.5.10) (2020-05-21)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.9](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.8...babel-plugin-react-intl@7.5.9) (2020-05-21)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.8](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.7...babel-plugin-react-intl@7.5.8) (2020-05-16)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.7](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.6...babel-plugin-react-intl@7.5.7) (2020-05-08)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.6](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.5...babel-plugin-react-intl@7.5.6) (2020-05-06)

### Bug Fixes

* **babel-plugin-react-intl:** extract from `useIntl`, fix [#1633](https://github.com/formatjs/formatjs/issues/1633) ([3f14e5d](https://github.com/formatjs/formatjs/commit/3f14e5da118f51ab350037c5ff1a05701e9779e9))

## [7.5.5](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.4...babel-plugin-react-intl@7.5.5) (2020-05-05)

**Note:** Version bump only for package babel-plugin-react-intl

## 7.5.4 (2020-04-28)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.3](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.2...babel-plugin-react-intl@7.5.3) (2020-04-25)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.5.2](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.1...babel-plugin-react-intl@7.5.2) (2020-04-24)

### Bug Fixes

* **eslint-plugin-formatjs:** add missing dep ([776390e](https://github.com/formatjs/formatjs/commit/776390e9d6cb3bc1eef07b2e92057136cfe95b76))

## [7.5.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.5.0...babel-plugin-react-intl@7.5.1) (2020-04-20)

**Note:** Version bump only for package babel-plugin-react-intl

# [7.5.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.4.3...babel-plugin-react-intl@7.5.0) (2020-04-14)

### Bug Fixes

* clean up tsbuildinfo before full build ([c301ca0](https://github.com/formatjs/formatjs/commit/c301ca02e0c319a0eb03921533053f0334ae5df1))

### Features

* **babel-plugin-react-intl:** support extracting single message from `defineMessage` macro ([f7ce912](https://github.com/formatjs/formatjs/commit/f7ce912a13e8d1050fe9c2b363390c3c7f3b290b))

## [7.4.3](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.4.2...babel-plugin-react-intl@7.4.3) (2020-04-13)

### Bug Fixes

* **babel-plugin-react-intl:** fix README link ([afc92d4](https://github.com/formatjs/formatjs/commit/afc92d4e35aa00756fcdba0d4f3ac0ace8fb7954))

## [7.4.2](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.4.1...babel-plugin-react-intl@7.4.2) (2020-04-12)

**Note:** Version bump only for package babel-plugin-react-intl

## [7.4.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.4.0...babel-plugin-react-intl@7.4.1) (2020-04-12)

### Bug Fixes

* **babel-plugin-react-intl:** fix pragma parsing so it can search for non-import nodes ([7df5060](https://github.com/formatjs/formatjs/commit/7df50602899b5e4a6ce945ce093c9c1781d7565a))

# [7.4.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.3.0...babel-plugin-react-intl@7.4.0) (2020-04-11)

### Features

* **@formatjs/cli:** add support for pragma ([b6c8352](https://github.com/formatjs/formatjs/commit/b6c8352f5181bcb1adbb520cca01191527bc20bb))
* **babel-plugin-react-intl:** add option to parse pragma ([af58ad2](https://github.com/formatjs/formatjs/commit/af58ad2f2fcb06bf20804e2f5cb357c739f34003))

# [7.3.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.2.1...babel-plugin-react-intl@7.3.0) (2020-04-11)

### Features

* **@formatjs/cli:** add --throws option to prevent throwing on a single file ([7539936](https://github.com/formatjs/formatjs/commit/75399368f6ddd591b3fbe9c3ed6d9a30bea3586f))

## [7.2.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.2.0...babel-plugin-react-intl@7.2.1) (2020-04-11)

### Bug Fixes

* **@formatjs/cli:** export raw extraction method that returns all messages ([45fc546](https://github.com/formatjs/formatjs/commit/45fc5464e05a30071d4f058a66de35f5f0a08e43))
* **babel-plugin-react-intl:** add missing dep, fix [#586](https://github.com/formatjs/formatjs/issues/586) ([1419526](https://github.com/formatjs/formatjs/commit/14195267916f15ba2f4f0635c519797efeef9fb5))

# [7.2.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.1.1...babel-plugin-react-intl@7.2.0) (2020-04-11)

### Features

* **@formatjs/cli:** export extracting API ([08db726](https://github.com/formatjs/formatjs/commit/08db7261721137a1a275fd2c29a0633c19034fd3))

## [7.1.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.1.0...babel-plugin-react-intl@7.1.1) (2020-03-30)

**Note:** Version bump only for package babel-plugin-react-intl

# [7.1.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@7.0.0...babel-plugin-react-intl@7.1.0) (2020-03-29)

### Features

* **babel-plugin-react-intl:** add destructured formatMessage su… ([#582](https://github.com/formatjs/formatjs/issues/582)) ([8549258](https://github.com/formatjs/formatjs/commit/854925800a8fc206292055c184015c5e603b9807))

# [7.0.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@6.2.0...babel-plugin-react-intl@7.0.0) (2020-03-22)

### Features

* **babel-plugin-react-intl:** remove FormattedHTMLMessage extraction ([f962fdf](https://github.com/formatjs/formatjs/commit/f962fdf06118bda5bfb7f239962defced5597920))

### BREAKING CHANGES

* **babel-plugin-react-intl:** As of react-intl@4.x, `FormattedHTMLMessage` is no longer supported so
we're removing this from our babel plugin as well

# [6.2.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@6.1.0...babel-plugin-react-intl@6.2.0) (2020-03-18)

### Features

* **babel-plugin-react-intl:** add outputEmptyJson option ([a4f85ab](https://github.com/formatjs/formatjs/commit/a4f85ab47af4c2f2500363c3d5cc053ec126644c))

# [6.1.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@6.0.1...babel-plugin-react-intl@6.1.0) (2020-03-18)

### Bug Fixes

* **babel-plugin-react-intl:** extract messages without defaultMessage, fix [#536](https://github.com/formatjs/formatjs/issues/536) ([dafa46b](https://github.com/formatjs/formatjs/commit/dafa46b2bd5a8f22f2d57e2adf7a33c51095f18b))

### Features

* **babel-plugin-react-intl:** add filename as param to overrideIdFn ([30b9de9](https://github.com/formatjs/formatjs/commit/30b9de9e631928d3f543ee2b8094a1b608ee95d0)), closes [#495](https://github.com/formatjs/formatjs/issues/495) [#496](https://github.com/formatjs/formatjs/issues/496)
* **babel-plugin-react-intl:** output file with empty [] if src has no messages ([43dae5b](https://github.com/formatjs/formatjs/commit/43dae5b2a1554de8d40d4248a9c4a3622904406b)), closes [#553](https://github.com/formatjs/formatjs/issues/553)

## [6.0.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@6.0.0...babel-plugin-react-intl@6.0.1) (2020-03-05)

**Note:** Version bump only for package babel-plugin-react-intl

# [6.0.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.17...babel-plugin-react-intl@6.0.0) (2020-03-04)

### Features

* **intl-messageformat-parser:** Add native support for parsing XML tag ([51c49fa](https://github.com/formatjs/formatjs/commit/51c49faa46880ae6e005125c59fa23b59f0e7083))

### BREAKING CHANGES

* **intl-messageformat-parser:** This changes the AST and causes potential conflicts
with previous parser version
fix(eslint-plugin-formatjs): Adapt to new parser
chore(babel-plugin-react-intl): update package lock

## [5.1.18](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.17...babel-plugin-react-intl@5.1.18) (2020-01-27)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.17](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.16...babel-plugin-react-intl@5.1.17) (2020-01-22)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.16](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.15...babel-plugin-react-intl@5.1.16) (2020-01-09)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.15](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.14...babel-plugin-react-intl@5.1.15) (2020-01-08)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.14](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.13...babel-plugin-react-intl@5.1.14) (2020-01-06)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.13](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.12...babel-plugin-react-intl@5.1.13) (2019-12-27)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.12](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.11...babel-plugin-react-intl@5.1.12) (2019-12-26)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.11](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.10...babel-plugin-react-intl@5.1.11) (2019-12-04)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.10](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.9...babel-plugin-react-intl@5.1.10) (2019-12-02)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.9](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.8...babel-plugin-react-intl@5.1.9) (2019-12-01)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.8](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.7...babel-plugin-react-intl@5.1.8) (2019-11-26)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.7](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.6...babel-plugin-react-intl@5.1.7) (2019-11-25)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.6](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.5...babel-plugin-react-intl@5.1.6) (2019-11-25)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.5](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.4...babel-plugin-react-intl@5.1.5) (2019-11-23)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.4](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.3...babel-plugin-react-intl@5.1.4) (2019-11-21)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.3](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.2...babel-plugin-react-intl@5.1.3) (2019-11-20)

### Bug Fixes

* **lint:** fix lint config and rerun ([041eb99](https://github.com/formatjs/formatjs/commit/041eb99706164048b5b8ce7079955897ce27ed70))

## [5.1.2](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.1...babel-plugin-react-intl@5.1.2) (2019-11-10)

**Note:** Version bump only for package babel-plugin-react-intl

## [5.1.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.1.0...babel-plugin-react-intl@5.1.1) (2019-11-05)

**Note:** Version bump only for package babel-plugin-react-intl

# [5.1.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.0.0...babel-plugin-react-intl@5.1.0) (2019-11-01)

### Features

* **@formatjs/cli:** add --outFile & --idInterpolationPattern ([0c5e675](https://github.com/formatjs/formatjs/commit/0c5e675ed38f18987674a875fa6ed908ce907fc9))
* **babel-plugin-react-intl:** allow parsing from @formatjs/macro ([196dcc4](https://github.com/formatjs/formatjs/commit/196dcc44faec56637f3b74db4ed2c13d6842bc61))

## [5.0.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@5.0.0...babel-plugin-react-intl@5.0.1) (2019-10-31)

**Note:** Version bump only for package babel-plugin-react-intl

# [5.0.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.3.0...babel-plugin-react-intl@5.0.0) (2019-10-31)

### Features

* **babel-plugin-react-intl:** remove enforceDescription and enforceDefaultMessage ([72ff434](https://github.com/formatjs/formatjs/commit/72ff4345170f9b240f7331aa6fa36df96a8c823b))

### BREAKING CHANGES

* **babel-plugin-react-intl:** We want to move things like `enforceDescription` and
`enforceDefaultMessage` to the new eslint-plugin-formatjs instead of
using this babel plugin for linting.
feat(@formatjs/cli): Remove enforceDescription and enforceDefaultMessage

# [4.3.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.21...babel-plugin-react-intl@4.3.0) (2019-10-30)

### Features

* **@formatjs/cli:** A CLI for formatjs ([#234](https://github.com/formatjs/formatjs/issues/234)) ([1f57a0b](https://github.com/formatjs/formatjs/commit/1f57a0b0921e0228cf3fd4eff756b0cd17e28fb5))

# [4.2.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.21...babel-plugin-react-intl@4.2.0) (2019-10-30)

### Features

* **@formatjs/cli:** A CLI for formatjs ([#234](https://github.com/formatjs/formatjs/issues/234)) ([1f57a0b](https://github.com/formatjs/formatjs/commit/1f57a0b0921e0228cf3fd4eff756b0cd17e28fb5))

## [4.1.21](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.20...babel-plugin-react-intl@4.1.21) (2019-10-23)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.20](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.19...babel-plugin-react-intl@4.1.20) (2019-10-01)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.19](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.18...babel-plugin-react-intl@4.1.19) (2019-09-20)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.18](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.17...babel-plugin-react-intl@4.1.18) (2019-09-15)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.17](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.16...babel-plugin-react-intl@4.1.17) (2019-09-13)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.16](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.15...babel-plugin-react-intl@4.1.16) (2019-09-03)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.15](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.14...babel-plugin-react-intl@4.1.15) (2019-08-29)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.14](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.13...babel-plugin-react-intl@4.1.14) (2019-08-19)

### Bug Fixes

* **babel-plugin-react-intl:** return raw message without re-printing, fix [#160](https://github.com/formatjs/formatjs/issues/160) ([6897ca9](https://github.com/formatjs/formatjs/commit/6897ca9))

## [4.1.13](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.12...babel-plugin-react-intl@4.1.13) (2019-08-21)

### Bug Fixes

* **babel-plugin-react-intl:** dont trim ws ([f9f4e54](https://github.com/formatjs/formatjs/commit/f9f4e54)), closes [#158](https://github.com/formatjs/formatjs/issues/158)

## [4.1.12](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.11...babel-plugin-react-intl@4.1.12) (2019-08-12)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.11](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.10...babel-plugin-react-intl@4.1.11) (2019-08-11)

### Bug Fixes

* **babel-plugin-react-intl:** check if `descriptorPath.id` is present in JSX element ([#150](https://github.com/formatjs/formatjs/issues/150)) ([5e2dffa](https://github.com/formatjs/formatjs/commit/5e2dffa))

## [4.1.10](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.9...babel-plugin-react-intl@4.1.10) (2019-08-11)

### Bug Fixes

* generate lib instead of mjs ([05e63b3](https://github.com/formatjs/formatjs/commit/05e63b3))

## [4.1.9](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.8...babel-plugin-react-intl@4.1.9) (2019-08-10)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.8](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.7...babel-plugin-react-intl@4.1.8) (2019-08-08)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.7](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.6...babel-plugin-react-intl@4.1.7) (2019-08-07)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.6](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.5...babel-plugin-react-intl@4.1.6) (2019-08-06)

### Bug Fixes

* generate .mjs instead of lib ([0c34ee4](https://github.com/formatjs/formatjs/commit/0c34ee4))

## [4.1.5](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.4...babel-plugin-react-intl@4.1.5) (2019-07-29)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.4](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.3...babel-plugin-react-intl@4.1.4) (2019-07-29)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.3](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.2...babel-plugin-react-intl@4.1.3) (2019-07-25)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.2](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.1...babel-plugin-react-intl@4.1.2) (2019-07-23)

**Note:** Version bump only for package babel-plugin-react-intl

## [4.1.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.1.0...babel-plugin-react-intl@4.1.1) (2019-07-12)

**Note:** Version bump only for package babel-plugin-react-intl

# [4.1.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.0.1...babel-plugin-react-intl@4.1.0) (2019-07-12)

### Features

- **intl-messageformat-parser:** add printer to print AST to string ([ec0eaa2](https://github.com/formatjs/formatjs/commit/ec0eaa2))

## [4.0.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@4.0.0...babel-plugin-react-intl@4.0.1) (2019-07-09)

**Note:** Version bump only for package babel-plugin-react-intl

# [4.0.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@3.5.1...babel-plugin-react-intl@4.0.0) (2019-07-08)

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

## [3.5.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@3.5.0...babel-plugin-react-intl@3.5.1) (2019-06-28)

**Note:** Version bump only for package babel-plugin-react-intl

# [3.5.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@3.4.1...babel-plugin-react-intl@3.5.0) (2019-06-27)

### Features

- **intl-messageformat:** allow passing in formatters ([#107](https://github.com/formatjs/formatjs/issues/107)) ([3605693](https://github.com/formatjs/formatjs/commit/3605693))

## [3.4.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@3.4.0...babel-plugin-react-intl@3.4.1) (2019-06-26)

**Note:** Version bump only for package babel-plugin-react-intl

# [3.4.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@3.3.3...babel-plugin-react-intl@3.4.0) (2019-06-27)

### Features

- **intl-utils:** Add intl-utils ([#98](https://github.com/formatjs/formatjs/issues/98)) ([2329c57](https://github.com/formatjs/formatjs/commit/2329c57))

## [3.3.3](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@3.3.2...babel-plugin-react-intl@3.3.3) (2019-06-18)

### Bug Fixes

- **babel-plugin-react-intl:** add back messages to `metadata`, fixes [#92](https://github.com/formatjs/formatjs/issues/92) ([643f8e5](https://github.com/formatjs/formatjs/commit/643f8e5))

## [3.3.2](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@3.3.1...babel-plugin-react-intl@3.3.2) (2019-06-18)

**Note:** Version bump only for package babel-plugin-react-intl

## [3.3.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@3.3.0...babel-plugin-react-intl@3.3.1) (2019-06-18)

**Note:** Version bump only for package babel-plugin-react-intl

# [3.3.0](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@3.2.1...babel-plugin-react-intl@3.3.0) (2019-06-18)

### Features

- **babel-plugin-react-intl:** rewrite using new babel 7 APIs ([#89](https://github.com/formatjs/formatjs/issues/89)) ([5bc18b0](https://github.com/formatjs/formatjs/commit/5bc18b0))

## [3.2.1](https://github.com/formatjs/formatjs/compare/babel-plugin-react-intl@3.2.0...babel-plugin-react-intl@3.2.1) (2019-06-12)

**Note:** Version bump only for package babel-plugin-react-intl

# [3.2.0](https://github.com/formatjs/babel-plugin-react-intl/compare/babel-plugin-react-intl@3.1.3...babel-plugin-react-intl@3.2.0) (2019-06-05)

### Features

- **babel-plugin-react-intl:** Add enforceDefaultMessage ([#61](https://github.com/formatjs/babel-plugin-react-intl/issues/61)) ([8dbb1c3](https://github.com/formatjs/babel-plugin-react-intl/commit/8dbb1c3))

## [3.1.3](https://github.com/formatjs/babel-plugin-react-intl/compare/babel-plugin-react-intl@3.1.1...babel-plugin-react-intl@3.1.3) (2019-06-03)

**Note:** Version bump only for package babel-plugin-react-intl

## [3.1.2](https://github.com/formatjs/babel-plugin-react-intl/compare/babel-plugin-react-intl@3.1.1...babel-plugin-react-intl@3.1.2) (2019-06-03)

**Note:** Version bump only for package babel-plugin-react-intl

## [3.1.1](https://github.com/formatjs/babel-plugin-react-intl/compare/babel-plugin-react-intl@3.1.0...babel-plugin-react-intl@3.1.1) (2019-05-31)

**Note:** Version bump only for package babel-plugin-react-intl

# [3.1.0](https://github.com/formatjs/babel-plugin-react-intl/compare/babel-plugin-react-intl@3.0.2...babel-plugin-react-intl@3.1.0) (2019-05-28)

### Features

- **babel-plugin-react-intl:** add `extractFromFormatMessageCall` option to opt-in extracting from `intl.formatMessage`, fixes [#37](https://github.com/formatjs/babel-plugin-react-intl/issues/37) ([#39](https://github.com/formatjs/babel-plugin-react-intl/issues/39)) ([5d0bb43](https://github.com/formatjs/babel-plugin-react-intl/commit/5d0bb43))

## [3.0.2](https://github.com/formatjs/babel-plugin-react-intl/compare/babel-plugin-react-intl@3.0.2...babel-plugin-react-intl@3.0.2) (2019-05-28)

### Bug Fixes

- **relativePath:** path -> p ([a764377](https://github.com/formatjs/babel-plugin-react-intl/commit/a764377))

### Features

- **babel-plugin-react-intl:** add `extractFromFormatMessageCall` option to opt-in extracting from `intl.formatMessage`, fixes [#37](https://github.com/formatjs/babel-plugin-react-intl/issues/37) ([#39](https://github.com/formatjs/babel-plugin-react-intl/issues/39)) ([5d0bb43](https://github.com/formatjs/babel-plugin-react-intl/commit/5d0bb43))
- **test:** Add test suite. ([a7b611a](https://github.com/formatjs/babel-plugin-react-intl/commit/a7b611a))
