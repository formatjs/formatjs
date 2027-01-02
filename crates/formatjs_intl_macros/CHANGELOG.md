# Changelog

## [1.1.6](https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v1.1.5...formatjs_intl_macros_v1.1.6) (2027-01-02)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 2.0.3 to 2.0.4

## [1.1.5](https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v1.1.4...formatjs_intl_macros_v1.1.5) (2026-12-29)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 2.0.2 to 2.0.3

## [1.1.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v1.1.3...formatjs_intl_macros_v1.1.4) (2026-11-26)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 2.0.1 to 2.0.2

## [1.1.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v1.1.2...formatjs_intl_macros_v1.1.3) (2026-11-08)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 2.0.0 to 2.0.1

## [1.1.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v1.1.1...formatjs_intl_macros_v1.1.2) (2026-10-31)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 1.1.1 to 2.0.0

## [1.1.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v1.1.0...formatjs_intl_macros_v1.1.1) (2026-10-19)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 1.1.0 to 1.1.1

## [1.1.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v1.0.0...formatjs_intl_macros_v1.1.0) (2026-10-09)


### Features

* **formatjs_intl:** support caller-provided ICU data ([#7573](https://github.com/formatjs/formatjs/issues/7573)) ([6270b59](https://github.com/formatjs/formatjs/commit/6270b59d5f820ff5edc7845a187566d7dcfc73d4))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 1.0.0 to 1.1.0

## [1.0.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v0.2.1...formatjs_intl_macros_v1.0.0) (2026-09-14)


### ⚠ BREAKING CHANGES

* **formatjs_intl:** formatjs_intl and formatjs_intl_macros require matching scalar types for inline values. Pass tag callbacks directly instead of Value::tag(...); pre-erased Value instances can use the dynamic map API.

### Features

* **formatjs_intl:** check inline ICU argument types ([#7392](https://github.com/formatjs/formatjs/issues/7392)) ([18fe6ec](https://github.com/formatjs/formatjs/commit/18fe6ec635d2325a25f20201390f732e043e22bb))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 0.3.1 to 1.0.0

## [0.2.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v0.2.0...formatjs_intl_macros_v0.2.1) (2026-09-12)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 0.3.0 to 0.3.1

## 0.2.0 (2026-08-16)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* feat(formatjs_intl): accept inline named values by @longlho in https://github.com/formatjs/formatjs/pull/7031
* chore(deps): exclude Renovate from release notes by @longlho in https://github.com/formatjs/formatjs/pull/7030
* feat(eslint-plugin-formatjs): detect glued placeholders by @longlho in https://github.com/formatjs/formatjs/pull/7036
* docs: cover units and calendar names in i18n skill by @longlho in https://github.com/formatjs/formatjs/pull/7042


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v0.1.2...formatjs_intl_macros_v0.2.0

## 0.1.2 (2026-08-07)

## What's Changed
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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v0.1.1...formatjs_intl_macros_v0.1.2

## 0.1.1 (2026-08-06)

## What's Changed
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6977
* Documented how to use ember-intl by @ijlee2 in https://github.com/formatjs/formatjs/pull/6946
* fix: support Rust 1.92 in new intl crates by @longlho in https://github.com/formatjs/formatjs/pull/6978

## New Contributors
* @ijlee2 made their first contribution in https://github.com/formatjs/formatjs/pull/6946

**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_intl_macros_v0.1.0...formatjs_intl_macros_v0.1.1
