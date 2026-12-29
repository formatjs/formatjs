# Change Log

All notable changes to this project will be documented in this file.
See [Conventional Commits](https://conventionalcommits.org) for commit guidelines.

## [11.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@11.0.0...@formatjs/intl-numberformat@11.0.1) (2026-12-29)


### Bug Fixes

* **@formatjs/intl-numberformat:** keep Japanese compact patterns above 10^14 ([0b59b41](https://github.com/formatjs/formatjs/commit/0b59b41b9051c6aeea95a33bd0f5fac01533a907))
* **@formatjs/intl-numberformat:** select currency name patterns by plural ([#8603](https://github.com/formatjs/formatjs/issues/8603)) ([ea38052](https://github.com/formatjs/formatjs/commit/ea38052a3d4b107879ac19321ad512a3bb666dfc))
* **@formatjs/intl-numberformat:** use CLDR's exact pattern for compact 1 ([#8602](https://github.com/formatjs/formatjs/issues/8602)) ([f9a587f](https://github.com/formatjs/formatjs/commit/f9a587f41cc73b97ef5d90fd796b22b723f14b71))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.13

## [11.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.2.2...@formatjs/intl-numberformat@11.0.0) (2026-12-19)


### ⚠ BREAKING CHANGES

* **@formatjs/ts-transformer:** `@formatjs/ts-transformer` now uses TypeScript 7.1's `typescript/ast`, `typescript/ast/factory`, and `typescript/sync` APIs as a standalone source-to-source `transform(sourceText, opts)` / `transformSourceFile(sf, opts)` transform instead of the removed TS <= 6 `TransformerFactory` API. The `ts-jest-integration` subpath export, `ts-jest`, `ts-loader`, and the `@typescript/typescript6` compatibility shim have been removed across the repository.

### Features

* **@formatjs/ts-transformer:** upgrade to TypeScript 7.1.2 and drop TS 6 ([#8527](https://github.com/formatjs/formatjs/issues/8527)) ([3b8872a](https://github.com/formatjs/formatjs/commit/3b8872a225a462aa028bfa85f54e3d0f873f3273))

## [10.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.2.1...@formatjs/intl-numberformat@10.2.2) (2026-12-18)


### Bug Fixes

* build .iife.js bundles as IIFEs ([#8499](https://github.com/formatjs/formatjs/issues/8499)) ([0886180](https://github.com/formatjs/formatjs/commit/0886180fe6e6790371086b6f1ee565cd8f10cc84))

## [10.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.2.0...@formatjs/intl-numberformat@10.2.1) (2026-12-04)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.10.4

## [10.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.1.2...@formatjs/intl-numberformat@10.2.0) (2026-12-03)


### Features

* opt-in stage3 check in shouldPolyfill ([#8318](https://github.com/formatjs/formatjs/issues/8318)) ([b6ce641](https://github.com/formatjs/formatjs/commit/b6ce641939b24c73f678bfaa5eb04fab672e9774))

## [10.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.1.1...@formatjs/intl-numberformat@10.1.2) (2026-11-26)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** retain NumberFormat intrinsic ([#8162](https://github.com/formatjs/formatjs/issues/8162)) ([4ce3292](https://github.com/formatjs/formatjs/commit/4ce3292b20519a9af8f9d4889dd8d0928b554357))
* **@formatjs/intl-numberformat:** detect missing range and parts methods ([#8198](https://github.com/formatjs/formatjs/issues/8198)) ([22710ca](https://github.com/formatjs/formatjs/commit/22710caa2d9fa3822cadc1a81a81dcc38ed6b1f5))
* **@formatjs/intl-relativetimeformat:** retain formatter intrinsics ([#8164](https://github.com/formatjs/formatjs/issues/8164)) ([e197991](https://github.com/formatjs/formatjs/commit/e197991165d91fd535803202dbf365fe59208df6))
* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))
* **deps:** fall back when Intl locale probes throw ([#8218](https://github.com/formatjs/formatjs/issues/8218)) ([f51237b](https://github.com/formatjs/formatjs/commit/f51237b150ba77eb57c5c53b32059605d9ff13b3))
* **deps:** guard Intl locale capability probes ([#8202](https://github.com/formatjs/formatjs/issues/8202)) ([d8d24de](https://github.com/formatjs/formatjs/commit/d8d24dea97025ca6bc631c0fb647164d0914a78d))
* **deps:** normalize Intl locale data keys without Unicode options ([#8222](https://github.com/formatjs/formatjs/issues/8222)) ([fcadd8e](https://github.com/formatjs/formatjs/commit/fcadd8e27906e570008627baf28ccb6084150a2e))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.12
    * @formatjs/intl-localematcher bumped to 0.10.3

## [10.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.1.0...@formatjs/intl-numberformat@10.1.1) (2026-11-23)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** capture private cache operations ([#8107](https://github.com/formatjs/formatjs/issues/8107)) ([0d4ede7](https://github.com/formatjs/formatjs/commit/0d4ede7e982af51cf1875700202b5e7194f64bc9))
* **@formatjs/temporal:** align fold probes and keep spec links inline ([d50198b](https://github.com/formatjs/formatjs/commit/d50198b52a506d527955b8f60dde0f0431217d8b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.11
    * @formatjs/intl-localematcher bumped to 0.10.2

## [10.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.0.4...@formatjs/intl-numberformat@10.1.0) (2026-11-17)


### Features

* **@formatjs/intl-numberformat:** keep trailing zeros ([#7934](https://github.com/formatjs/formatjs/issues/7934)) ([70a4b89](https://github.com/formatjs/formatjs/commit/70a4b89d0fdf8a67d23bed1d4e12010292343d29))
* **@formatjs/temporal:** add Temporal for TypeScript, Rust and Hermes ([#8016](https://github.com/formatjs/formatjs/issues/8016)) ([8d5f2a4](https://github.com/formatjs/formatjs/commit/8d5f2a4064cd0bb6e9310b9d91f4daf4f1399582))


### Bug Fixes

* **@formatjs/intl-numberformat:** preserve style and signs in compact notation ([#7940](https://github.com/formatjs/formatjs/issues/7940)) ([a904e24](https://github.com/formatjs/formatjs/commit/a904e2404aa186db1a3ccabd1e69cfc675fb457a))
* **@formatjs/intl-numberformat:** support legacy construction ([#7936](https://github.com/formatjs/formatjs/issues/7936)) ([584304a](https://github.com/formatjs/formatjs/commit/584304ac4e4e09927be78c34f425b7164e6d1e9a))

## [10.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.0.3...@formatjs/intl-numberformat@10.0.4) (2026-11-09)


### Bug Fixes

* deduplicate polyfill locale data ([#7897](https://github.com/formatjs/formatjs/issues/7897)) ([fc49531](https://github.com/formatjs/formatjs/commit/fc4953174d71fcab85cbe3d47d10edc5f2bf3733))

## [10.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.0.2...@formatjs/intl-numberformat@10.0.3) (2026-11-08)


### Bug Fixes

* declare sideEffects for the Intl polyfill packages ([#7869](https://github.com/formatjs/formatjs/issues/7869)) ([d2f7a6f](https://github.com/formatjs/formatjs/commit/d2f7a6fab5c33c9855c6ba32e062b0d05a721aa3))

## [10.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.0.1...@formatjs/intl-numberformat@10.0.2) (2026-11-01)


### Performance Improvements

* **@formatjs/bigdecimal:** shift power-of-ten division without padding ([#7840](https://github.com/formatjs/formatjs/issues/7840)) ([2d20e2d](https://github.com/formatjs/formatjs/commit/2d20e2df2a6208b70f19694b8d9014689ccc9471))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.10

## [10.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@10.0.0...@formatjs/intl-numberformat@10.0.1) (2026-10-31)


### Performance Improvements

* **@formatjs/intl-datetimeformat:** streamline numeric rendering ([cc09570](https://github.com/formatjs/formatjs/commit/cc09570af93673c056f2766cdf12d2951df5d949))
* **@formatjs/intl-localematcher:** reuse immutable matcher snapshots ([#7841](https://github.com/formatjs/formatjs/issues/7841)) ([025a5ca](https://github.com/formatjs/formatjs/commit/025a5cabcfe871a17b2cad4ec1b76e28e27e928e))
* **@formatjs/intl-numberformat:** key decimal powers by numeric exponent ([#7838](https://github.com/formatjs/formatjs/issues/7838)) ([b567ec8](https://github.com/formatjs/formatjs/commit/b567ec806fe3cbe70a01746f53093b89ce06c577))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.9
    * @formatjs/intl-localematcher bumped to 0.10.1

## [10.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.5.0...@formatjs/intl-numberformat@10.0.0) (2026-10-31)


### ⚠ BREAKING CHANGES

* Locale-data exports follow CLDR 49: five locales added, 114 removed upstream.

### Features

* upgrade CLDR data to v49 ([#7827](https://github.com/formatjs/formatjs/issues/7827)) ([1618c29](https://github.com/formatjs/formatjs/commit/1618c29b7984ab04e56799284014e058e530b4bb))


### Performance Improvements

* **@formatjs/bigdecimal:** normalize trailing zeros in chunks ([#7835](https://github.com/formatjs/formatjs/issues/7835)) ([31ea459](https://github.com/formatjs/formatjs/commit/31ea459d356d5b8806f94f21dd76676297fe8d13))
* **@formatjs/bigdecimal:** reuse small powers and parse integers directly ([#7837](https://github.com/formatjs/formatjs/issues/7837)) ([3f4eaf2](https://github.com/formatjs/formatjs/commit/3f4eaf28ee4e8c6e822914bae72083b5f5323ec0))
* **@formatjs/intl-numberformat:** precompile shared number pattern plans ([#7834](https://github.com/formatjs/formatjs/issues/7834)) ([39e4ba7](https://github.com/formatjs/formatjs/commit/39e4ba7b3f03fd1b90e1d5b61a0f9f35736276aa))
* **@formatjs/intl-numberformat:** reuse exponent preview rounding ([#7836](https://github.com/formatjs/formatjs/issues/7836)) ([448a46b](https://github.com/formatjs/formatjs/commit/448a46b5c66d41455342e9c5ed211576d6642bc0))
* **@formatjs/intl-numberformat:** reuse matching data and add ICU audit ([#7832](https://github.com/formatjs/formatjs/issues/7832)) ([6e26b50](https://github.com/formatjs/formatjs/commit/6e26b50cb70b5d07c8b2c4e54f2e8bec3bd23bc7))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.8

## [9.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.4.3...@formatjs/intl-numberformat@9.5.0) (2026-10-30)


### Features

* **intl_numberformat:** port NumberFormat to Rust and Hermes ([#7696](https://github.com/formatjs/formatjs/issues/7696)) ([9951dec](https://github.com/formatjs/formatjs/commit/9951dec91f7e153fd87e21ed20217d9b8eb805ee))


### Bug Fixes

* **@formatjs/intl-numberformat:** use latn compact currency patterns when a numbering system has none ([#7703](https://github.com/formatjs/formatjs/issues/7703)) ([dd0f9fe](https://github.com/formatjs/formatjs/commit/dd0f9fe5b4972a10202ac14276bb2877a1955fc2))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.10.0

## [9.4.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.4.2...@formatjs/intl-numberformat@9.4.3) (2026-09-15)


### Bug Fixes

* **deps:** validate committed snapshots in Bazel tests ([#7410](https://github.com/formatjs/formatjs/issues/7410)) ([2f4d794](https://github.com/formatjs/formatjs/commit/2f4d794414b10db4beb1c9c40f49276247a051b8))

## [9.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.4.1...@formatjs/intl-numberformat@9.4.2) (2026-09-12)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.9.0

## 9.4.1 (2026-09-10)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* fix(formatjs_cli): extract id-only messages by @longlho in https://github.com/formatjs/formatjs/pull/6962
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
* feat(formatjs_intl): support precompiled catalogs by @longlho in https://github.com/formatjs/formatjs/pull/6985
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6984
* build: remove root npmrc by @longlho in https://github.com/formatjs/formatjs/pull/6988
* fix: skip unpublished Rust crates by @longlho in https://github.com/formatjs/formatjs/pull/6992
* fix: handle Cargo publish and merge options by @longlho in https://github.com/formatjs/formatjs/pull/6993
* fix(formatjs_cli): fail on input resolution errors by @longlho in https://github.com/formatjs/formatjs/pull/7005
* feat(formatjs_intl): add extractable format_message macro by @longlho in https://github.com/formatjs/formatjs/pull/7018
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/6997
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
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7107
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
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7138
* fix(formatjs_cli): extract messages from tagged template literals by @vpontis in https://github.com/formatjs/formatjs/pull/7182
* docs: track ECMA-402 draft polyfill audit by @longlho in https://github.com/formatjs/formatjs/pull/7185
* docs: link ECMA-402 audit fixes and validation by @longlho in https://github.com/formatjs/formatjs/pull/7200
* codex/ecma402 coercion by @longlho in https://github.com/formatjs/formatjs/pull/7186
* fix(@formatjs/intl-supportedvaluesof): coerce keys before lookup by @longlho in https://github.com/formatjs/formatjs/pull/7187
* fix(@formatjs/intl-listformat): follow the string iterator protocol by @longlho in https://github.com/formatjs/formatjs/pull/7189
* fix(deps): negotiate well-formed numbering system options by @longlho in https://github.com/formatjs/formatjs/pull/7190
* fix(@formatjs/intl-collator): validate collation and comparison inputs by @longlho in https://github.com/formatjs/formatjs/pull/7191
* fix(@formatjs/intl-datetimeformat): reject offsets containing seconds by @longlho in https://github.com/formatjs/formatjs/pull/7192
* fix(@formatjs/intl-displaynames): validate and canonicalize display codes by @longlho in https://github.com/formatjs/formatjs/pull/7193
* fix(@formatjs/intl-durationformat): validate duration records exactly by @longlho in https://github.com/formatjs/formatjs/pull/7194
* fix(@formatjs/intl-locale): canonicalize weekday and numeric options by @longlho in https://github.com/formatjs/formatjs/pull/7195
* fix(@formatjs/intl-locale): align week info with ECMA-402 by @longlho in https://github.com/formatjs/formatjs/pull/7196
* fix(@formatjs/intl-pluralrules): align draft options and ranges by @longlho in https://github.com/formatjs/formatjs/pull/7197
* fix(@formatjs/intl-segmenter): preserve iterator progress and locale by @longlho in https://github.com/formatjs/formatjs/pull/7198
* fix(@formatjs/intl-getcanonicallocales): follow locale-list coercion by @longlho in https://github.com/formatjs/formatjs/pull/7199
* fix(@formatjs/intl-numberformat): accept callable option objects by @longlho in https://github.com/formatjs/formatjs/pull/7201
* fix(@formatjs/intl-segmenter): reject coerced BigInt indices by @longlho in https://github.com/formatjs/formatjs/pull/7202
* test(@formatjs/intl-numberformat): enforce Test262 result accounting by @longlho in https://github.com/formatjs/formatjs/pull/7209
* test(@formatjs/intl-numberformat): cover complete current Test262 suites by @longlho in https://github.com/formatjs/formatjs/pull/7210
* fix(@formatjs/intl-numberformat): omit NaN sign with exceptZero by @longlho in https://github.com/formatjs/formatjs/pull/7212
* test: use generated Test262 harness rules by @longlho in https://github.com/formatjs/formatjs/pull/7216
* fix(@formatjs/intl-numberformat): reject undefined range endpoints by @longlho in https://github.com/formatjs/formatjs/pull/7226
* fix(@formatjs/intl-numberformat): preserve Symbol coercion errors by @longlho in https://github.com/formatjs/formatjs/pull/7227
* codex/test262 numberformat option validation by @longlho in https://github.com/formatjs/formatjs/pull/7228
* fix(@formatjs/intl-listformat): preserve language data when loading root locale by @longlho in https://github.com/formatjs/formatjs/pull/7229
* fix(@formatjs/intl-locale): enforce internal receiver branding by @longlho in https://github.com/formatjs/formatjs/pull/7231
* fix(@formatjs/intl-collator): match built-in function descriptors by @longlho in https://github.com/formatjs/formatjs/pull/7232
* fix(@formatjs/intl-numberformat): make built-in methods non-constructible by @longlho in https://github.com/formatjs/formatjs/pull/7233
* fix(@formatjs/intl-numberformat): account for significant precision in rounding magnitude by @longlho in https://github.com/formatjs/formatjs/pull/7234
* fix(@formatjs/intl-numberformat): validate internal receiver branding by @longlho in https://github.com/formatjs/formatjs/pull/7235
* fix(@formatjs/intl-datetimeformat): truncate fractional timestamps toward zero by @longlho in https://github.com/formatjs/formatjs/pull/7236
* fix(@formatjs/intl-datetimeformat): match built-in method metadata by @longlho in https://github.com/formatjs/formatjs/pull/7238
* test(deps): run Test262 with stable Temporal support by @longlho in https://github.com/formatjs/formatjs/pull/7240
* fix(@formatjs/intl-durationformat): match built-in metadata and option order by @longlho in https://github.com/formatjs/formatjs/pull/7241
* fix(@formatjs/intl-durationformat): display the duration sign once by @longlho in https://github.com/formatjs/formatjs/pull/7242
* fix(@formatjs/intl-durationformat): preserve exact numeric duration formatting by @longlho in https://github.com/formatjs/formatjs/pull/7243
* fix(@formatjs/intl-durationformat): propagate numeric unit styles by @longlho in https://github.com/formatjs/formatjs/pull/7244
* fix(@formatjs/intl-durationformat): retain zero minutes between numeric fields by @longlho in https://github.com/formatjs/formatjs/pull/7245
* fix(@formatjs/intl-localematcher): preserve supported requested locale tags by @longlho in https://github.com/formatjs/formatjs/pull/7247
* fix(@formatjs/intl-supportedvaluesof): make the built-in non-constructible by @longlho in https://github.com/formatjs/formatjs/pull/7248
* fix(@formatjs/intl-numberformat): preserve resolved option property order by @longlho in https://github.com/formatjs/formatjs/pull/7249
* fix(@formatjs/intl-relativetimeformat): isolate internal formatter options by @longlho in https://github.com/formatjs/formatjs/pull/7250
* fix(@formatjs/intl-localematcher): isolate locale resolution records by @longlho in https://github.com/formatjs/formatjs/pull/7251
* fix(@formatjs/intl-locale): use standard locale tag coercion by @longlho in https://github.com/formatjs/formatjs/pull/7252
* fix(@formatjs/intl-locale): support the variants constructor option by @longlho in https://github.com/formatjs/formatjs/pull/7253
* fix(@formatjs/intl-locale): canonicalize before applying locale overrides by @longlho in https://github.com/formatjs/formatjs/pull/7254
* fix(@formatjs/intl-locale): minimize maximized locale components by @longlho in https://github.com/formatjs/formatjs/pull/7255
* feat(@formatjs/editor): add headless React 19 editor with StyleX UI by @longlho in https://github.com/formatjs/formatjs/pull/7223
* fix(@formatjs/intl-locale): honor region preference priority by @longlho in https://github.com/formatjs/formatjs/pull/7257
* fix(@formatjs/intl-locale): expose canonical option values by @longlho in https://github.com/formatjs/formatjs/pull/7258
* fix(@formatjs/intl-locale): follow likely-subtag lookup order by @longlho in https://github.com/formatjs/formatjs/pull/7259
* fix(@formatjs/intl-durationformat): resolve supported numbering systems by @longlho in https://github.com/formatjs/formatjs/pull/7260
* fix(@formatjs/intl-durationformat): accept Temporal duration inputs by @longlho in https://github.com/formatjs/formatjs/pull/7261
* fix(@formatjs/intl-displaynames): accept extended language subtags by @longlho in https://github.com/formatjs/formatjs/pull/7262
* fix(@formatjs/intl-supportedvaluesof): include fixed-offset time zones by @longlho in https://github.com/formatjs/formatjs/pull/7263
* fix(@formatjs/intl-collator): preserve locale punctuation defaults by @longlho in https://github.com/formatjs/formatjs/pull/7264
* fix(@formatjs/intl-collator): exclude root from locale negotiation by @longlho in https://github.com/formatjs/formatjs/pull/7265
* fix(@formatjs/intl-localematcher): respect Unicode extension boundaries by @longlho in https://github.com/formatjs/formatjs/pull/7266
* fix(@formatjs/intl-collator): resolve canonical collation types by @longlho in https://github.com/formatjs/formatjs/pull/7267
* fix(@formatjs/intl-collator): select search collation tailoring by @longlho in https://github.com/formatjs/formatjs/pull/7268
* feat(@formatjs/editor): add headless translation workflow by @pgonsolin in https://github.com/formatjs/formatjs/pull/7157
* fix(@formatjs/intl-supportedvaluesof): probe locale-specific collations by @longlho in https://github.com/formatjs/formatjs/pull/7269
* fix(@formatjs/intl-datetimeformat): handle exact date range boundaries by @longlho in https://github.com/formatjs/formatjs/pull/7270
* fix(@formatjs/intl-datetimeformat): validate receiver internal slots by @longlho in https://github.com/formatjs/formatjs/pull/7271
* fix(@formatjs/intl-datetimeformat): align option property metadata by @longlho in https://github.com/formatjs/formatjs/pull/7272
* fix(@formatjs/intl-datetimeformat): format year zero in the BC era by @longlho in https://github.com/formatjs/formatjs/pull/7273
* fix(@formatjs/intl-datetimeformat): normalize timezone inputs by @longlho in https://github.com/formatjs/formatjs/pull/7274
* fix(@formatjs/intl-datetimeformat): isolate option records by @longlho in https://github.com/formatjs/formatjs/pull/7275
* fix(@formatjs/intl-datetimeformat): support all hour-cycle options by @longlho in https://github.com/formatjs/formatjs/pull/7276
* fix(@formatjs/intl-datetimeformat): select independent hour12 preferences by @longlho in https://github.com/formatjs/formatjs/pull/7277
* fix(@formatjs/intl-getcanonicallocales): canonicalize locale extensions by @longlho in https://github.com/formatjs/formatjs/pull/7278
* fix(@formatjs/intl-getcanonicallocales): resolve subdivision aliases by @longlho in https://github.com/formatjs/formatjs/pull/7279
* fix(@formatjs/intl-getcanonicallocales): apply compound language aliases by @longlho in https://github.com/formatjs/formatjs/pull/7280
* fix(@formatjs/intl-getcanonicallocales): append list elements directly by @longlho in https://github.com/formatjs/formatjs/pull/7281
* codex/editor es2016 compatibility by @longlho in https://github.com/formatjs/formatjs/pull/7286
* test(deps): cover combined polyfill installation by @longlho in https://github.com/formatjs/formatjs/pull/7282
* test(deps): load required Test262 locale fixtures by @longlho in https://github.com/formatjs/formatjs/pull/7284
* fix(@formatjs/intl-getcanonicallocales): preserve RegExp statics by @longlho in https://github.com/formatjs/formatjs/pull/7287
* fix(@formatjs/intl-displaynames): use canonical calendar data keys by @longlho in https://github.com/formatjs/formatjs/pull/7288
* fix(@formatjs/intl-numberformat): isolate internal plural options by @longlho in https://github.com/formatjs/formatjs/pull/7290
* fix(@formatjs/intl-numberformat): honor locale grouping minimums by @longlho in https://github.com/formatjs/formatjs/pull/7291
* fix(@formatjs/intl-datetimeformat): reuse parsed pattern fields by @longlho in https://github.com/formatjs/formatjs/pull/7292
* fix(@formatjs/intl-datetimeformat): match hourless time requests by @longlho in https://github.com/formatjs/formatjs/pull/7293
* fix(@formatjs/intl-datetimeformat): support ISO calendar negotiation by @longlho in https://github.com/formatjs/formatjs/pull/7294
* fix(@formatjs/intl-pluralrules): generate compact exponent data by @longlho in https://github.com/formatjs/formatjs/pull/7295
* fix(formatjs_cli): preserve IDs for empty descriptions by @longlho in https://github.com/formatjs/formatjs/pull/7296
* fix(@formatjs/intl-datetimeformat): compare ranges at displayed precision by @longlho in https://github.com/formatjs/formatjs/pull/7297
* fix(@formatjs/intl-datetimeformat): format flexible day periods by @longlho in https://github.com/formatjs/formatjs/pull/7298
* fix(deps): preserve polyfill locale data during registration by @longlho in https://github.com/formatjs/formatjs/pull/7299
* fix(@formatjs/intl-segmenter): register CLDR locale coverage by @longlho in https://github.com/formatjs/formatjs/pull/7300
* fix(@formatjs/intl-numberformat): preserve range separators and affixes by @longlho in https://github.com/formatjs/formatjs/pull/7301
* fix(@formatjs/intl-numberformat): place approximate signs in locale patterns by @longlho in https://github.com/formatjs/formatjs/pull/7302
* fix(@formatjs/intl-numberformat): share signs with range unit suffixes by @longlho in https://github.com/formatjs/formatjs/pull/7303
* fix(@formatjs/intl-numberformat): repair benchmark entrypoints by @longlho in https://github.com/formatjs/formatjs/pull/7304
* fix(@formatjs/intl-numberformat): preserve supplementary digits when grouping by @longlho in https://github.com/formatjs/formatjs/pull/7305
* fix(@formatjs/intl-numberformat): generate complete CLDR digit mappings by @longlho in https://github.com/formatjs/formatjs/pull/7306
* feat(@formatjs/editor): publish headless editor package by @longlho in https://github.com/formatjs/formatjs/pull/7285
* fix(deps): consolidate polyfill conformance and performance fixes by @longlho in https://github.com/formatjs/formatjs/pull/7320
* fix(@formatjs/editor): bootstrap the headless editor release by @longlho in https://github.com/formatjs/formatjs/pull/7321

## New Contributors
* @ijlee2 made their first contribution in https://github.com/formatjs/formatjs/pull/6946
* @formatjsproject made their first contribution in https://github.com/formatjs/formatjs/pull/6997
* @pgonsolin made their first contribution in https://github.com/formatjs/formatjs/pull/7157

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.4.0...@formatjs/intl-numberformat@9.4.1


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.8.14

## 9.4.0 (2026-07-30)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.14...@formatjs/intl-numberformat@9.4.0

## 9.3.14 (2026-07-16)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.13...@formatjs/intl-numberformat@9.3.14


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.8.13

## 9.3.13 (2026-07-11)

## What's Changed
* fix(@formatjs/icu-skeleton-parser): map e/c weekday counts 4/5/6 to long/narrow/short by @spokodev in https://github.com/formatjs/formatjs/pull/6852
* fix(deps): materialize published package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6844
* feat(@formatjs/intl-datetimeformat): update IANA timezone database to 2026c by @longlho in https://github.com/formatjs/formatjs/pull/6854
* build(@formatjs/intl-datetimeformat): make tzdata generation hermetic by @longlho in https://github.com/formatjs/formatjs/pull/6855
* fix(deps): update package manifests in release PRs by @longlho in https://github.com/formatjs/formatjs/pull/6856
* docs: update upgrade guide to reflect relaxed React 18 support by @yslpn in https://github.com/formatjs/formatjs/pull/6818

## New Contributors
* @yslpn made their first contribution in https://github.com/formatjs/formatjs/pull/6818

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.12...@formatjs/intl-numberformat@9.3.13


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.7
    * @formatjs/intl-localematcher bumped to 0.8.12

## 9.3.12 (2026-07-09)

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
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6804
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
* @Amund211 made their first contribution in https://github.com/formatjs/formatjs/pull/6802
* @greymoth-jp made their first contribution in https://github.com/formatjs/formatjs/pull/6835
* @spokodev made their first contribution in https://github.com/formatjs/formatjs/pull/6837

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.11...@formatjs/intl-numberformat@9.3.12


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.8.11

## 9.3.11 (2026-06-03)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.10...@formatjs/intl-numberformat@9.3.11


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.6
    * @formatjs/intl-localematcher bumped to 0.8.10

## 9.3.10 (2026-05-27)

## What's Changed
* chore(deps): update pnpm to v11.1.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6587
* chore(deps): update dependency vike-react to v0.6.22 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6588
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260513.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6589
* chore(deps): update rust crate napi-derive to v3.5.6 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6592
* chore(deps): update dependency rolldown to v1.0.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6591
* chore(deps): update rust crate napi to v3.9.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6594
* chore(deps): update dependency tinybench to v6.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6595
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260514.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6596
* chore(deps): update dependency vite to v8.0.13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6597
* chore(deps): update pnpm to v11.1.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6598
* fix(@formatjs/unplugin): preserve escaped tag literals when flattening by @longlho in https://github.com/formatjs/formatjs/pull/6599
* chore(deps): update dependency lucide-react to v1.16.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6600
* chore(deps): update dependency rollup to v4.60.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6601
* chore(deps): update dependency @vitejs/plugin-react to v6.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6605
* fix(@formatjs/cli-lib): handle literal Windows compile paths by @longlho in https://github.com/formatjs/formatjs/pull/6607
* fix(@formatjs/unplugin): preserve JSX defaultMessage output by @longlho in https://github.com/formatjs/formatjs/pull/6608
* build(deps): bump js-cookie from 3.0.5 to 3.0.7 by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6604
* build(deps): bump ws from 7.5.10 to 8.20.1 by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6590
* docs: clarify cli native binding support by @longlho in https://github.com/formatjs/formatjs/pull/6609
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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.9...@formatjs/intl-numberformat@9.3.10


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.8.9
  * devDependencies
    * @formatjs/intl-pluralrules bumped to 6.3.9

## [9.3.9](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.8...@formatjs/intl-numberformat@9.3.9) (2026-05-19)

### Bug Fixes

* harden polyfill installation ([#6579](https://github.com/formatjs/formatjs/issues/6579)) ([a84e2f3](https://github.com/formatjs/formatjs/commit/a84e2f3f9f2872c5d0340b2781db703ba6393e03)) - by @longlho

## [9.3.8](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.7...@formatjs/intl-numberformat@9.3.8) (2026-05-15)

### Bug Fixes

* **@formatjs/intl-listformat:** add generated tok locale data ([#6572](https://github.com/formatjs/formatjs/issues/6572)) ([ec70b36](https://github.com/formatjs/formatjs/commit/ec70b36ef4cf9867fdcf74afd91996ed7ecf54fb)), closes [#6569](https://github.com/formatjs/formatjs/issues/6569) - by @longlho

## [9.3.7](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.6...@formatjs/intl-numberformat@9.3.7) (2026-05-14)

### Bug Fixes

* **@formatjs/intl-numberformat:** expose rounding resolved options ([#6545](https://github.com/formatjs/formatjs/issues/6545)) ([4296685](https://github.com/formatjs/formatjs/commit/4296685f1c5042b6cb39948f7463243dcdde33c7)) - by @longlho
* **@formatjs/intl-numberformat:** polyfill BigInt toLocaleString ([#6547](https://github.com/formatjs/formatjs/issues/6547)) ([98616e2](https://github.com/formatjs/formatjs/commit/98616e21af329358295dfb1773874cc2c18910dc)) - by @longlho

## [9.3.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.5...@formatjs/intl-numberformat@9.3.6) (2026-05-12)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.3.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.4...@formatjs/intl-numberformat@9.3.5) (2026-05-05)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.3.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.3...@formatjs/intl-numberformat@9.3.4) (2026-04-29)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.2...@formatjs/intl-numberformat@9.3.3) (2026-04-24)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.1...@formatjs/intl-numberformat@9.3.2) (2026-04-13)

### Reverts

* **deps:** revert gazelle migration phases 1-3 ([#6205](https://github.com/formatjs/formatjs/issues/6205)) ([4c04aa2](https://github.com/formatjs/formatjs/commit/4c04aa2726107ab1d0b9dab8a54a82fa62a73680)), closes [#6197](https://github.com/formatjs/formatjs/issues/6197) [#6198](https://github.com/formatjs/formatjs/issues/6198) [#6199](https://github.com/formatjs/formatjs/issues/6199) [#6195](https://github.com/formatjs/formatjs/issues/6195) [#6196](https://github.com/formatjs/formatjs/issues/6196) - by @longlho

## [9.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.3.0...@formatjs/intl-numberformat@9.3.1) (2026-03-19)

### Bug Fixes

* **deps:** update .bazeliskrc to Bazel 9.0.1 ([#6151](https://github.com/formatjs/formatjs/issues/6151)) ([92f9803](https://github.com/formatjs/formatjs/commit/92f9803232789835d97d97d336ddbbdefb753c6c)), closes [#6135](https://github.com/formatjs/formatjs/issues/6135) - by @longlho

# [9.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.2.4...@formatjs/intl-numberformat@9.3.0) (2026-03-17)

### Features

* **@formatjs/ecma402-abstract:** migrate from decimal.js to @formatjs/bigdecimal ([#6148](https://github.com/formatjs/formatjs/issues/6148)) ([93744d4](https://github.com/formatjs/formatjs/commit/93744d4732ab2dfdc93e7ddb2a73e80a6e461534)) - by @longlho
* buffer locale data for parallel polyfill + data loading ([#6145](https://github.com/formatjs/formatjs/issues/6145)) ([1b28e30](https://github.com/formatjs/formatjs/commit/1b28e30c26c264a039e1326a45c4fecb649e5d45)), closes [#4457](https://github.com/formatjs/formatjs/issues/4457) - by @longlho

## [9.2.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.2.3...@formatjs/intl-numberformat@9.2.4) (2026-03-16)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.2.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.2.2...@formatjs/intl-numberformat@9.2.3) (2026-03-09)

### Bug Fixes

* add locale-data directory export for variable dynamic imports ([#6063](https://github.com/formatjs/formatjs/issues/6063)) ([0492f8b](https://github.com/formatjs/formatjs/commit/0492f8bf5c7cefb561b2bc7b9f7363d218bd0641)), closes [#6060](https://github.com/formatjs/formatjs/issues/6060) - by @longlho

## [9.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.2.1...@formatjs/intl-numberformat@9.2.2) (2026-02-01)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.2.0...@formatjs/intl-numberformat@9.2.1) (2026-01-19)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [9.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.1.2...@formatjs/intl-numberformat@9.2.0) (2026-01-15)

### Features

* **@formatjs/intl-segmenter:** improve Unicode 17.0 Format/Extend transparency and upgrade deps ([#5862](https://github.com/formatjs/formatjs/issues/5862)) ([effeb9c](https://github.com/formatjs/formatjs/commit/effeb9cd9d26f8c43c1e3df64a84c42dc7b12043)), closes [#29](https://github.com/formatjs/formatjs/issues/29) - by @longlho
* **@formatjs/intl-supportedvaluesof:** update to latest spec ([#5918](https://github.com/formatjs/formatjs/issues/5918)) ([f6ed7eb](https://github.com/formatjs/formatjs/commit/f6ed7eb6cf075e893488960acb8320e1cb99ea05)) - by @longlho
* upgrade CLDR to 48.1.0 ([#5899](https://github.com/formatjs/formatjs/issues/5899)) ([3ffe1bd](https://github.com/formatjs/formatjs/commit/3ffe1bd77bbf1c7c7ea2a53afa210be06b036397)) - by @longlho

## [9.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.1.1...@formatjs/intl-numberformat@9.1.2) (2026-01-06)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.1.0...@formatjs/intl-numberformat@9.1.1) (2026-01-02)

### Bug Fixes

* **@formatjs/intl-numberformat:** handle massive numbers, fix [#4236](https://github.com/formatjs/formatjs/issues/4236) ([#5782](https://github.com/formatjs/formatjs/issues/5782)) ([3464284](https://github.com/formatjs/formatjs/commit/3464284d983070b9b0f307f5f1d1709be829f14c)) - by @longlho

# [9.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.0.7...@formatjs/intl-numberformat@9.1.0) (2025-12-26)

### Features

* upgrade cldr to v48 ([#5678](https://github.com/formatjs/formatjs/issues/5678)) ([54ef319](https://github.com/formatjs/formatjs/commit/54ef31940172467889be64907e9fbbf567ea3f4b)) - by @longlho

## [9.0.7](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.0.6...@formatjs/intl-numberformat@9.0.7) (2025-12-23)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.0.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.0.5...@formatjs/intl-numberformat@9.0.6) (2025-12-23)

### Bug Fixes

* **@formatjs/ecma402-abstract:** optimize ToRawPrecision ([#5663](https://github.com/formatjs/formatjs/issues/5663)) ([99fc228](https://github.com/formatjs/formatjs/commit/99fc228fa43b6b7fc5a488b39cbc5269c3231738)), closes [#5023](https://github.com/formatjs/formatjs/issues/5023) [#5023](https://github.com/formatjs/formatjs/issues/5023) - by @longlho
* **@formatjs/intl-numberformat:** optimize decimal, perf 10x, fix [#5023](https://github.com/formatjs/formatjs/issues/5023) ([51fcd21](https://github.com/formatjs/formatjs/commit/51fcd21fbe084b8bdb3fe54a23c9bd6f37b3f5e0)) - by @longlho

## [9.0.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.0.4...@formatjs/intl-numberformat@9.0.5) (2025-12-19)

### Bug Fixes

* **@formatjs/utils:** fix json ESM import ([#5594](https://github.com/formatjs/formatjs/issues/5594)) ([dfd79a2](https://github.com/formatjs/formatjs/commit/dfd79a2d9935e0b7d06c08555ff6625d3f1c884f)) - by @longlho

## [9.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.0.3...@formatjs/intl-numberformat@9.0.4) (2025-12-18)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.0.2...@formatjs/intl-numberformat@9.0.3) (2025-12-17)

### Bug Fixes

* **@formatjs/cli-lib:** fix fs-extra imports, fix [#5569](https://github.com/formatjs/formatjs/issues/5569) ([76c8793](https://github.com/formatjs/formatjs/commit/76c8793bf8a0744ad9a7c64ab3adbe5c1434898f)) - by @longlho

## [9.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.0.1...@formatjs/intl-numberformat@9.0.2) (2025-12-16)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@9.0.0...@formatjs/intl-numberformat@9.0.1) (2025-12-15)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [9.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.15.6...@formatjs/intl-numberformat@9.0.0) (2025-12-15)

### ⚠ BREAKING CHANGES

* **react-intl:** drop support for React 18 and below (#5485)
* **@formatjs/intl-getcanonicallocales:** convert to esm (#5457)
* **@formatjs/intl-pluralrules:** convert to esm (#5436)
* **@formatjs/intl-locale:** convert to esm (#5435)
* **@formatjs/intl-numberformat:** convert to ESM (#5431)

### Features

* **@formatjs/intl-getcanonicallocales:** convert to esm ([#5457](https://github.com/formatjs/formatjs/issues/5457)) ([e1a6d19](https://github.com/formatjs/formatjs/commit/e1a6d196404a25c67eba3bc149b9d5162715f0db)) - by @longlho
* **@formatjs/intl-locale:** convert to esm ([#5435](https://github.com/formatjs/formatjs/issues/5435)) ([fc9ae8e](https://github.com/formatjs/formatjs/commit/fc9ae8e20b556108b1b800fb930d70ffc5545041)) - by @longlho
* **@formatjs/intl-pluralrules:** convert to esm ([#5436](https://github.com/formatjs/formatjs/issues/5436)) ([0ed2ff9](https://github.com/formatjs/formatjs/commit/0ed2ff979aa24088265f953d205a1d0c0029a433)) - by @longlho
* **react-intl:** drop support for React 18 and below ([#5485](https://github.com/formatjs/formatjs/issues/5485)) ([2ea4b7e](https://github.com/formatjs/formatjs/commit/2ea4b7e4ffa7df0974632fdbeb632da6dc9c0f6c)) - by @longlho

### Bug Fixes

* **@formatjs/intl-numberformat:** convert to ESM ([#5431](https://github.com/formatjs/formatjs/issues/5431)) ([793ae5c](https://github.com/formatjs/formatjs/commit/793ae5c586cfa89e19d1a591f0c3d3c86d59ca23)) - by @longlho

## [8.15.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.15.5...@formatjs/intl-numberformat@8.15.6) (2025-10-09)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.15.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.15.4...@formatjs/intl-numberformat@8.15.5) (2025-10-03)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.15.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.15.3...@formatjs/intl-numberformat@8.15.4) (2025-03-23)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.15.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.15.2...@formatjs/intl-numberformat@8.15.3) (2025-02-09)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.15.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.15.1...@formatjs/intl-numberformat@8.15.2) (2025-01-02)

### Bug Fixes

* **@formatjs/intl-numberformat:** fix precision truncation, fix [#4771](https://github.com/formatjs/formatjs/issues/4771) ([9300845](https://github.com/formatjs/formatjs/commit/93008458a9b984b3b5bd1c5a8e021c6fb8e9d3d4)) - by @longlho
* **@formatjs/intl-numberformat:** use FormatNumeric in NF ([7b58924](https://github.com/formatjs/formatjs/commit/7b5892419604fdcc7e6c4b22b68bab968374a605)) - by @longlho

## [8.15.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.15.0...@formatjs/intl-numberformat@8.15.1) (2024-12-09)

### Bug Fixes

* **@formatjs/intl-numberformat:** better handling of useGrouping, fix [#4476](https://github.com/formatjs/formatjs/issues/4476) ([7743782](https://github.com/formatjs/formatjs/commit/7743782165f37c8665022d1d046948db4eb1bc52)) - by @longlho

# [8.15.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.14.6...@formatjs/intl-numberformat@8.15.0) (2024-12-09)

### Bug Fixes

* turn on isolatedDeclarations and specify explicit types everywhere ([4d855c2](https://github.com/formatjs/formatjs/commit/4d855c2324426633eb84c346c76a5fd1ac854780)) - by @longlho

### Features

* use Decimal in polyfills to fix floating point issues ([50bd498](https://github.com/formatjs/formatjs/commit/50bd498a45952ad69e62d19a55b19846f33d91e9)), closes [#4678](https://github.com/formatjs/formatjs/issues/4678) - by @longlho

## [8.14.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.14.5...@formatjs/intl-numberformat@8.14.6) (2024-12-08)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.14.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.14.4...@formatjs/intl-numberformat@8.14.5) (2024-11-18)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.14.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.14.3...@formatjs/intl-numberformat@8.14.4) (2024-11-05)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.14.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.14.2...@formatjs/intl-numberformat@8.14.3) (2024-11-04)

### Bug Fixes

* **@formatjs/intl-numberformat:** implement CollapseNumberRange using LDML, fix [#4521](https://github.com/formatjs/formatjs/issues/4521) ([fbe4128](https://github.com/formatjs/formatjs/commit/fbe41286cf7a128098657c1c8d313915332319b5)) - by @longlho

## [8.14.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.14.1...@formatjs/intl-numberformat@8.14.2) (2024-11-02)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.14.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.14.0...@formatjs/intl-numberformat@8.14.1) (2024-10-25)

### Bug Fixes

* relax tslib req to 2 instead of 2.7 ([930c3e8](https://github.com/formatjs/formatjs/commit/930c3e8ddcc160fde7466449575455f135f78ca6)) - by @longlho

# [8.14.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.13.0...@formatjs/intl-numberformat@8.14.0) (2024-10-25)

### Features

* upgrade cldr to v46 ([daafb44](https://github.com/formatjs/formatjs/commit/daafb449ba2fc4553f5a484b969affa1529752db)) - by @longlho

# [8.13.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.12.0...@formatjs/intl-numberformat@8.13.0) (2024-10-21)

### Features

* upgrade cldr to v45 ([#4620](https://github.com/formatjs/formatjs/issues/4620)) ([fbb2bbf](https://github.com/formatjs/formatjs/commit/fbb2bbf6e038d5833c1f2752b805002436480948)) - by @longlho

# [8.12.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.10.3...@formatjs/intl-numberformat@8.12.0) (2024-10-12)

### Features

* **@formatjs/intl-numberformat:** use memoized constructor creation for perf ([2283992](https://github.com/formatjs/formatjs/commit/2283992cc2c5a2e46582289ea99874754c16ddaf)) - by @longlho

# [8.11.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.10.3...@formatjs/intl-numberformat@8.11.0) (2024-10-09)

### Features

* **@formatjs/intl-numberformat:** use memoized constructor creation for perf ([2283992](https://github.com/formatjs/formatjs/commit/2283992cc2c5a2e46582289ea99874754c16ddaf)) - by @longlho

## [8.10.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.10.2...@formatjs/intl-numberformat@8.10.3) (2024-05-19)

### Bug Fixes

* **@formatjs/intl-numberformat:** use currencyDecimal when style is currency if possible, mainly for fr-CH ([4286b68](https://github.com/formatjs/formatjs/commit/4286b681ce1bfe7894ed6e32b5c4f21e91e6af91)) - by @longlho

## [8.10.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.10.1...@formatjs/intl-numberformat@8.10.2) (2024-05-18)

### Bug Fixes

* **@formatjs/intl-numberformat:** use currencyGroup when style is currency if possible, fix [#4422](https://github.com/formatjs/formatjs/issues/4422) ([6bc4bf1](https://github.com/formatjs/formatjs/commit/6bc4bf1ffeaa7eade5f84d4363819ef07d33221f)) - by @longlho

## [8.10.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.10.0...@formatjs/intl-numberformat@8.10.1) (2024-03-24)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [8.10.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.9.2...@formatjs/intl-numberformat@8.10.0) (2024-01-26)

### Bug Fixes

* **@formatjs/intl-numberformat:** add polyfill check for ES2023, fix [#4327](https://github.com/formatjs/formatjs/issues/4327) ([9ea1e94](https://github.com/formatjs/formatjs/commit/9ea1e94b715cf5ce15a42b939a47fcf05b523a05)) - by @longlho

### Features

* **@formatjs/icu-skeleton-parser:** add support for rounding-mode, fix [#3716](https://github.com/formatjs/formatjs/issues/3716) ([fc5050f](https://github.com/formatjs/formatjs/commit/fc5050f279e36adebb80ca8e75460276c066afa4)) - by @longlho

## [8.9.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.9.1...@formatjs/intl-numberformat@8.9.2) (2024-01-16)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.9.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.9.0...@formatjs/intl-numberformat@8.9.1) (2024-01-16)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [8.9.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.8.2...@formatjs/intl-numberformat@8.9.0) (2023-11-14)

### Bug Fixes

* **@formatjs/intl-durationformat:** add polyfill detector + docs ([d6d237a](https://github.com/formatjs/formatjs/commit/d6d237a2ffca73d5e3824df17bf5ebf7e7b135a8)) - by @

### Features

* **@formatjs/intl-durationformat:** implement stage-3 spec ([01bcfc7](https://github.com/formatjs/formatjs/commit/01bcfc7ac759ccd18fa8dd380e4bd33c34fa274f)), closes [#4257](https://github.com/formatjs/formatjs/issues/4257) - by @

## [8.8.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.8.1...@formatjs/intl-numberformat@8.8.2) (2023-11-12)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.8.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.8.0...@formatjs/intl-numberformat@8.8.1) (2023-11-06)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [8.8.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.7.2...@formatjs/intl-numberformat@8.8.0) (2023-10-16)

### Features

* **@formatjs/intl-numberformat:** update CLDR to v43 ([cb8d062](https://github.com/formatjs/formatjs/commit/cb8d062738b40173e801877570b8e565c97a0c1b))
* **eslint-plugin-formatjs:** upgrade typescript-eslint packages ([a3c7310](https://github.com/formatjs/formatjs/commit/a3c7310fa4e7a37c9a482b9060fb1937d37d8d96))

## [8.7.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.7.1...@formatjs/intl-numberformat@8.7.2) (2023-09-10)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.7.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.7.0...@formatjs/intl-numberformat@8.7.1) (2023-09-07)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [8.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.6.0...@formatjs/intl-numberformat@8.7.0) (2023-06-12)

### Features

* **@formatjs/intl,@formatjs/fast-memoize,@formatjs/icu-messageformat-parser,@formatjs/intl-displaynames,@formatjs/intl-listformat,intl-messageformat,@formatjs/ecma402-abstract,@formatjs/intl-numberformat,@formatjs/icu-skeleton-parser:** Revert esm conditional exports ([#4129](https://github.com/formatjs/formatjs/issues/4129)) ([78edf46](https://github.com/formatjs/formatjs/commit/78edf460a466a7021e3753be53fd9c6af00f2d96)), closes [#4128](https://github.com/formatjs/formatjs/issues/4128) [#4127](https://github.com/formatjs/formatjs/issues/4127) [#4126](https://github.com/formatjs/formatjs/issues/4126)

# [8.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.5.0...@formatjs/intl-numberformat@8.6.0) (2023-06-06)

### Features

* **@formatjs/intl,@formatjs/fast-memoize,@formatjs/icu-messageformat-parser,@formatjs/intl-displaynames,@formatjs/intl-listformat,intl-messageformat,@formatjs/ecma402-abstract,@formatjs/intl-numberformat,@formatjs/icu-skeleton-parser:** esm conditional exports ([#4109](https://github.com/formatjs/formatjs/issues/4109)) ([e0d593c](https://github.com/formatjs/formatjs/commit/e0d593cc3af3a317a6bd20c441191e5bbb136a93)), closes [#4013](https://github.com/formatjs/formatjs/issues/4013)

# [8.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.4.1...@formatjs/intl-numberformat@8.5.0) (2023-05-01)

### Features

* **@formatjs/intl-datetimeformat:** updated `tzdata` to `2023c` and fixed missing and changed TimeZone ([1b4856b](https://github.com/formatjs/formatjs/commit/1b4856b11c32c6ac99aa8795ee487c92b4d9d9c9))

## [8.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.4.0...@formatjs/intl-numberformat@8.4.1) (2023-04-19)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [8.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.3.5...@formatjs/intl-numberformat@8.4.0) (2023-04-17)

### Features

* upgrade TS support to v5 ([2c43dc1](https://github.com/formatjs/formatjs/commit/2c43dc1275d7ca940fae80419e3d6e4143bfbfef))

## [8.3.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.3.4...@formatjs/intl-numberformat@8.3.5) (2023-02-20)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.3.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.3.3...@formatjs/intl-numberformat@8.3.4) (2023-02-20)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.3.2...@formatjs/intl-numberformat@8.3.3) (2022-12-02)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.3.0...@formatjs/intl-numberformat@8.3.2) (2022-12-01)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.3.0...@formatjs/intl-numberformat@8.3.1) (2022-12-01)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [8.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.2.0...@formatjs/intl-numberformat@8.3.0) (2022-11-29)

### Features

* **@formatjs/intl-numberformat:** implemented formatNumericRange and formatNumericRangeToParts ([#3860](https://github.com/formatjs/formatjs/issues/3860)) ([113a169](https://github.com/formatjs/formatjs/commit/113a169e41830ff4ddb6ae0c797292b2297bdf1d))

# [8.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.1.3...@formatjs/intl-numberformat@8.2.0) (2022-10-13)

### Features

* **@formatjs/intl-numberformat:** initial NumberFormat v3 implementation ([#3853](https://github.com/formatjs/formatjs/issues/3853)) ([6cc06ec](https://github.com/formatjs/formatjs/commit/6cc06ece7f433dc8d586ac0f969e1d8b47790f1c))

## [8.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.1.2...@formatjs/intl-numberformat@8.1.3) (2022-08-27)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.1.1...@formatjs/intl-numberformat@8.1.2) (2022-08-21)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.1.0...@formatjs/intl-numberformat@8.1.1) (2022-08-21)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [8.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.0.4...@formatjs/intl-numberformat@8.1.0) (2022-08-18)

### Features

* **@formatjs/intl-datetimeformat:** upgrade tzdata to 2022c, fix [#3774](https://github.com/formatjs/formatjs/issues/3774) ([9db80e7](https://github.com/formatjs/formatjs/commit/9db80e7b02b0c572e5903054b64b237e8016ae45))

## [8.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.0.3...@formatjs/intl-numberformat@8.0.4) (2022-07-11)

### Bug Fixes

* **@formatjs/intl-enumerator:** fix intl-enumerator build ([a1d95e1](https://github.com/formatjs/formatjs/commit/a1d95e13e21fddf8f13475254daf13d86dd34b6a))

## [8.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.0.2...@formatjs/intl-numberformat@8.0.3) (2022-07-04)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.0.1...@formatjs/intl-numberformat@8.0.2) (2022-06-06)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [8.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@8.0.0...@formatjs/intl-numberformat@8.0.1) (2022-05-19)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [8.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.4.3...@formatjs/intl-numberformat@8.0.0) (2022-05-19)

### Bug Fixes

* **react-intl:** fix type issue with react18, fix [#3550](https://github.com/formatjs/formatjs/issues/3550) ([2567b93](https://github.com/formatjs/formatjs/commit/2567b932c5d18b097a43842563046c20ce0c49f1))

### Features

* **@formatjs/cli:** package CLI into a single file ([1760787](https://github.com/formatjs/formatjs/commit/176078792894d18b0af72ce1f413f25835f7eb44)), closes [#3547](https://github.com/formatjs/formatjs/issues/3547)

### BREAKING CHANGES

* **@formatjs/cli:** we push @vue/compiler-core out to `peerDependencies` so if u use vue u should pull this in manuallywip on packaging cli.

## [7.4.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.4.2...@formatjs/intl-numberformat@7.4.3) (2022-03-26)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [7.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.4.1...@formatjs/intl-numberformat@7.4.2) (2022-02-06)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [7.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.4.0...@formatjs/intl-numberformat@7.4.1) (2022-01-24)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [7.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.3.1...@formatjs/intl-numberformat@7.4.0) (2022-01-09)

### Features

* **@formatjs/intl-numberformat:** upgrade cldr to v40 ([843fa51](https://github.com/formatjs/formatjs/commit/843fa5174e523bffc4247623f1430bbe4ffeee06))

## [7.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.3.0...@formatjs/intl-numberformat@7.3.1) (2022-01-03)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [7.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.2.6...@formatjs/intl-numberformat@7.3.0) (2021-12-20)

### Features

* change should-polyfill return value to 1 of the supported locales of the polyfill, fix [#3255](https://github.com/formatjs/formatjs/issues/3255) ([eb589db](https://github.com/formatjs/formatjs/commit/eb589dbf048fd549d186e87a011a9c767ed94d98))

## [7.2.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.2.5...@formatjs/intl-numberformat@7.2.6) (2021-12-01)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [7.2.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.2.4...@formatjs/intl-numberformat@7.2.5) (2021-10-17)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [7.2.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.2.3...@formatjs/intl-numberformat@7.2.4) (2021-09-27)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [7.2.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.2.2...@formatjs/intl-numberformat@7.2.3) (2021-08-21)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [7.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.2.1...@formatjs/intl-numberformat@7.2.2) (2021-08-15)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [7.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.2.0...@formatjs/intl-numberformat@7.2.1) (2021-08-06)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [7.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.1.5...@formatjs/intl-numberformat@7.2.0) (2021-07-24)

### Features

* **@formatjs/intl-numberformat:** add supported locales check to should-polyfill, fix [#3066](https://github.com/formatjs/formatjs/issues/3066) ([cf7c48f](https://github.com/formatjs/formatjs/commit/cf7c48f993e11b08f51abdfb119bdbe627063a66))

## [7.1.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.1.4...@formatjs/intl-numberformat@7.1.5) (2021-06-26)

### Bug Fixes

* **@formatjs/intl-numberformat:** rm json import to be more ESM-friendly, fix [#2961](https://github.com/formatjs/formatjs/issues/2961) ([62ec0b3](https://github.com/formatjs/formatjs/commit/62ec0b3338dacc54340c559a11128a50e02d95a2))

## [7.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.1.3...@formatjs/intl-numberformat@7.1.4) (2021-06-05)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [7.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.1.2...@formatjs/intl-numberformat@7.1.3) (2021-06-01)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [7.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.1.1...@formatjs/intl-numberformat@7.1.2) (2021-05-23)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [7.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.1.0...@formatjs/intl-numberformat@7.1.1) (2021-05-20)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [7.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@7.0.0...@formatjs/intl-numberformat@7.1.0) (2021-05-17)

### Features

* **@formatjs/intl-numberformat:** upgrade unicode to v39 ([55aa4e3](https://github.com/formatjs/formatjs/commit/55aa4e387fa9a703be86a6866725ddeea93486a9))

# [7.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.10...@formatjs/intl-numberformat@7.0.0) (2021-05-14)

### Features

* **@formatjs/intl-numberformat:** stop aliasing en-US-POSIX to en-US ([a0a0ceb](https://github.com/formatjs/formatjs/commit/a0a0ceb0ba74bce4f052056158723d0b095e76c7)), closes [#2887](https://github.com/formatjs/formatjs/issues/2887)

### BREAKING CHANGES

* **@formatjs/intl-numberformat:** Before we call `en-US-POSIX` as `en-US` but it has subtle pattern differences so it's misleading. If you were importing `en-US` earlier, use `en` instead since they're the same.

## [6.2.10](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.9...@formatjs/intl-numberformat@6.2.10) (2021-05-10)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [6.2.9](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.8...@formatjs/intl-numberformat@6.2.9) (2021-05-02)

### Bug Fixes

* **@formatjs/intl-numberformat:** add d.ts for locale files, fix [#2850](https://github.com/formatjs/formatjs/issues/2850) ([121e4c6](https://github.com/formatjs/formatjs/commit/121e4c676bf67be2540c41971c732bba86fd806b))

## [6.2.8](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.7...@formatjs/intl-numberformat@6.2.8) (2021-04-26)

### Bug Fixes

* **@formatjs/intl-numberformat:** fix polyfilled detection ([#2851](https://github.com/formatjs/formatjs/issues/2851)) ([628f04a](https://github.com/formatjs/formatjs/commit/628f04a994928be74a4e559c4124d0969f2fb8d0))

## [6.2.7](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.6...@formatjs/intl-numberformat@6.2.7) (2021-04-26)

### Bug Fixes

* **@formatjs/intl-numberformat:** add node without ICU detection ([70ce128](https://github.com/formatjs/formatjs/commit/70ce12819771cf50f67b07ab96afd3d99acb1cb1))

## [6.2.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.5...@formatjs/intl-numberformat@6.2.6) (2021-04-12)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [6.2.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.4...@formatjs/intl-numberformat@6.2.5) (2021-03-26)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [6.2.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.3...@formatjs/intl-numberformat@6.2.4) (2021-03-18)

### Bug Fixes

* **@formatjs/intl-numberformat:** try cache name define, fix [#2724](https://github.com/formatjs/formatjs/issues/2724) ([910689c](https://github.com/formatjs/formatjs/commit/910689c7edd175b5ae46588070d72733dc12711f))

## [6.2.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.2...@formatjs/intl-numberformat@6.2.3) (2021-03-15)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [6.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.1...@formatjs/intl-numberformat@6.2.2) (2021-03-01)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [6.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.2.0...@formatjs/intl-numberformat@6.2.1) (2021-02-25)

### Bug Fixes

* bump tslib version dep ([37577d2](https://github.com/formatjs/formatjs/commit/37577d22bf28d23de1d8013ba0047cf221ad8840)), closes [#2645](https://github.com/formatjs/formatjs/issues/2645)

# [6.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.1.6...@formatjs/intl-numberformat@6.2.0) (2021-02-25)

### Bug Fixes

* **@formatjs/intl-numberformat:** switch instanceof to OrdinaryHasInstance per new spec ([c40fd87](https://github.com/formatjs/formatjs/commit/c40fd879508a678374203c1ef4efa842985dfc44))

### Features

* **@formatjs/intl-numberformat:** support TS4.2 ([ea86c52](https://github.com/formatjs/formatjs/commit/ea86c5211fbfff552aff644939afc94eccd1d806))

## [6.1.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.1.5...@formatjs/intl-numberformat@6.1.6) (2021-02-22)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [6.1.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.1.4...@formatjs/intl-numberformat@6.1.5) (2021-02-21)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [6.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.1.3...@formatjs/intl-numberformat@6.1.4) (2021-01-27)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [6.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.1.2...@formatjs/intl-numberformat@6.1.3) (2021-01-05)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [6.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.1.1...@formatjs/intl-numberformat@6.1.2) (2021-01-01)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [6.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.1.0...@formatjs/intl-numberformat@6.1.1) (2020-12-18)

### Bug Fixes

* **@formatjs/intl-numberformat:** fix webpack5 issue, fix [#2417](https://github.com/formatjs/formatjs/issues/2417) ([3cf812c](https://github.com/formatjs/formatjs/commit/3cf812cf9d17ec1ff01876e3c27dec43a9391a60))

# [6.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.0.1...@formatjs/intl-numberformat@6.1.0) (2020-12-16)

### Features

* **@formatjs/intl-numberformat:** add ability to add additional units data ([73c0460](https://github.com/formatjs/formatjs/commit/73c04608f3bf6cfa94c889cf012521b603342eab)), closes [#2398](https://github.com/formatjs/formatjs/issues/2398)

## [6.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@6.0.0...@formatjs/intl-numberformat@6.0.1) (2020-12-01)

### Bug Fixes

* **@formatjs/intl-numberformat:** add index file ([8ffb7a3](https://github.com/formatjs/formatjs/commit/8ffb7a3f236bc92cc3ab943f16de596b665cc3d6))

# [6.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.7.6...@formatjs/intl-numberformat@6.0.0) (2020-11-20)

### Features

* **@formatjs/ecma402-abstract:** remove unpackData ([18cd5ae](https://github.com/formatjs/formatjs/commit/18cd5aef07f83456a1ecc98beb86b96869b6cf93))
* **@formatjs/intl-numberformat:** enhance best fit locale negotiation ([08f9606](https://github.com/formatjs/formatjs/commit/08f960697116f85ada02f2bdf5fc3123029680b7))

### BREAKING CHANGES

* **@formatjs/intl-numberformat:** This polyfill now requires Intl.Locale, or
@formatjs/intl-locale polyfill

## [5.7.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.7.5...@formatjs/intl-numberformat@5.7.6) (2020-11-12)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.7.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.7.4...@formatjs/intl-numberformat@5.7.5) (2020-11-09)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.7.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.7.3...@formatjs/intl-numberformat@5.7.4) (2020-11-09)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.7.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.7.2...@formatjs/intl-numberformat@5.7.3) (2020-11-05)

### Bug Fixes

* **@formatjs/intl-numberformat:** fix legacy constructor handling ([8c561f8](https://github.com/formatjs/formatjs/commit/8c561f8a3671ffc516841ea411ad361f595d23d3))
* **@formatjs/intl-numberformat:** lock down monorepo dep version ([a440940](https://github.com/formatjs/formatjs/commit/a44094050b25d7948230efded3f3d9266c06c129))

## [5.7.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.7.1...@formatjs/intl-numberformat@5.7.2) (2020-11-04)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.7.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.7.0...@formatjs/intl-numberformat@5.7.1) (2020-10-26)

### Bug Fixes

* **@formatjs/intl-numberformat:** fix UMD bundle ([bc8f573](https://github.com/formatjs/formatjs/commit/bc8f573a8716f185f8111b2f8464ea901b166e56))

# [5.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.6.5...@formatjs/intl-numberformat@5.7.0) (2020-10-25)

### Features

* **@formatjs/intl-numberformat:** upgrade cldr to v37 ([3e6d0ce](https://github.com/formatjs/formatjs/commit/3e6d0ce7124401db07229758f738b927e4fcce35))

## [5.6.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.6.4...@formatjs/intl-numberformat@5.6.5) (2020-10-10)

### Bug Fixes

* **@formatjs/intl-numberformat:** fix err message for missing locale data, fix [#2203](https://github.com/formatjs/formatjs/issues/2203) ([f37b4ca](https://github.com/formatjs/formatjs/commit/f37b4ca369c2d3f91557c7c47b2188dfd2f6c001))

## [5.6.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.6.3...@formatjs/intl-numberformat@5.6.4) (2020-10-08)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.6.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.6.2...@formatjs/intl-numberformat@5.6.3) (2020-10-01)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.6.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.6.1...@formatjs/intl-numberformat@5.6.2) (2020-09-18)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.6.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.6.0...@formatjs/intl-numberformat@5.6.1) (2020-09-09)

### Bug Fixes

* **@formatjs/intl-numberformat:** determine plurality using rounded number value ([#2065](https://github.com/formatjs/formatjs/issues/2065)) ([4f7f791](https://github.com/formatjs/formatjs/commit/4f7f79131ab8e2868a93e614702a244e49ad6478))

# [5.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.5.6...@formatjs/intl-numberformat@5.6.0) (2020-08-30)

### Features

* **@formatjs/intl-numberformat:** TS to 4.0 ([d77b58d](https://github.com/formatjs/formatjs/commit/d77b58d2cd94debb3d77e38a6bae1430362a2dca))

## [5.5.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.5.5...@formatjs/intl-numberformat@5.5.6) (2020-08-28)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.5.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.5.4...@formatjs/intl-numberformat@5.5.5) (2020-08-25)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.5.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.5.3...@formatjs/intl-numberformat@5.5.4) (2020-08-22)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.5.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.5.2...@formatjs/intl-numberformat@5.5.3) (2020-08-21)

### Bug Fixes

* add back polyfill.umd, fix [#2013](https://github.com/formatjs/formatjs/issues/2013) ([b9cfbd2](https://github.com/formatjs/formatjs/commit/b9cfbd2eeead6a5165b0e4cbf1ef3edbfbeca8ce))

## [5.5.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.5.1...@formatjs/intl-numberformat@5.5.2) (2020-08-19)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.5.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.5.0...@formatjs/intl-numberformat@5.5.1) (2020-08-19)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [5.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.4.2...@formatjs/intl-numberformat@5.5.0) (2020-08-18)

### Features

* **@formatjs/intl-numberformat:** expose shouldPolyfill to detect if platform needs our polyfill ([f12bde6](https://github.com/formatjs/formatjs/commit/f12bde68d1c5b0c22d9bdff7aef309379ac76dfe))

## [5.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.4.1...@formatjs/intl-numberformat@5.4.2) (2020-08-17)

### Bug Fixes

* **@formatjs/intl-numberformat:** use grouping data from CLDR ([#1985](https://github.com/formatjs/formatjs/issues/1985)) ([8edc4ae](https://github.com/formatjs/formatjs/commit/8edc4ae45ed8032f5ca33989f4820bea5c2db030)), closes [#1949](https://github.com/formatjs/formatjs/issues/1949)

## [5.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.4.0...@formatjs/intl-numberformat@5.4.1) (2020-08-14)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [5.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.3.3...@formatjs/intl-numberformat@5.4.0) (2020-08-13)

### Features

* **@formatjs/cli:** switch from glob to fast-glob ([6fc7bfb](https://github.com/formatjs/formatjs/commit/6fc7bfb925b6a6374c11dba79629f95371c02bc8))

## [5.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.3.2...@formatjs/intl-numberformat@5.3.3) (2020-07-24)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.3.1...@formatjs/intl-numberformat@5.3.2) (2020-07-21)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.3.0...@formatjs/intl-numberformat@5.3.1) (2020-07-16)

### Reverts

* Revert "feat(@formatjs/intl-utils): remove custom LDMLPluralRuleType and use TS3.9 type" ([1a6eeac](https://github.com/formatjs/formatjs/commit/1a6eeac8c59184825968ffddc35374c83f3fe782))

# [5.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.2.0...@formatjs/intl-numberformat@5.3.0) (2020-07-14)

### Bug Fixes

* **react-intl:** fix rollup'ed type def file ([bddb88e](https://github.com/formatjs/formatjs/commit/bddb88e7435854b3152f2fbdc72b50054d9bad76))

### Features

* **@formatjs/intl-numberformat:** add new digit mapping per spec, fix [#1801](https://github.com/formatjs/formatjs/issues/1801) ([aab965d](https://github.com/formatjs/formatjs/commit/aab965dd7c3a31da920122bfbe4e3069ad907ab8))

## [5.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.2.0...@formatjs/intl-numberformat@5.2.1) (2020-07-14)

### Bug Fixes

* **react-intl:** fix rollup'ed type def file ([bddb88e](https://github.com/formatjs/formatjs/commit/bddb88e7435854b3152f2fbdc72b50054d9bad76))

# [5.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.1.0...@formatjs/intl-numberformat@5.2.0) (2020-07-14)

### Features

* **@formatjs/intl-utils:** remove custom LDMLPluralRuleType and use TS3.9 type ([8e433d5](https://github.com/formatjs/formatjs/commit/8e433d5afdbf64f7a952d6345e50cad29bbb7083))

# [5.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.0.2...@formatjs/intl-numberformat@5.1.0) (2020-07-14)

### Features

* publish ([b6e3465](https://github.com/formatjs/formatjs/commit/b6e3465ac95b3fa481f3c89f077a66ac004f7c27))

## [5.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.0.2...@formatjs/intl-numberformat@5.0.3) (2020-07-09)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.0.1...@formatjs/intl-numberformat@5.0.2) (2020-07-03)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [5.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@5.0.0...@formatjs/intl-numberformat@5.0.1) (2020-07-03)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [5.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.11...@formatjs/intl-numberformat@5.0.0) (2020-07-03)

### Bug Fixes

* add locale-data to package.json files ([52a1481](https://github.com/formatjs/formatjs/commit/52a148196585bf8b33b27b9b948d6333f49072e8))

### Features

* **@formatjs/intl-numberformat:** restructure locale-data output ([4086a49](https://github.com/formatjs/formatjs/commit/4086a49127e65f864fd8281220084e4e47509eeb))

### BREAKING CHANGES

* **@formatjs/intl-numberformat:** Remove ponyfill mechanism. Our polyfill mechanism also detects buggy native implementation so we can override.
* **@formatjs/intl-numberformat:** Move locale-data outside of `dist`. This means new locale-data path would be `@formatjs/intl-numberformat/locale-data` instead of `@formatjs/intl-numberformat/dist/locale-data`

## [4.2.11](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.10...@formatjs/intl-numberformat@4.2.11) (2020-07-01)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [4.2.10](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.9...@formatjs/intl-numberformat@4.2.10) (2020-06-26)

### Bug Fixes

* **@formatjs/intl-numberformat:** fix @[@to](https://github.com/to)StringTag to be spec compliant ([#1745](https://github.com/formatjs/formatjs/issues/1745)) ([58a4e28](https://github.com/formatjs/formatjs/commit/58a4e28ed4814e0dbb6fc5cc4bae255487440f08))
* **react-intl:** fix d.ts rollup ([#1741](https://github.com/formatjs/formatjs/issues/1741)) ([cb95b4a](https://github.com/formatjs/formatjs/commit/cb95b4ac230f3597fc3937e50aa5dea0107727b0))

## [4.2.9](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.8...@formatjs/intl-numberformat@4.2.9) (2020-06-23)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [4.2.8](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.7...@formatjs/intl-numberformat@4.2.8) (2020-06-23)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [4.2.7](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.6...@formatjs/intl-numberformat@4.2.7) (2020-06-20)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [4.2.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.5...@formatjs/intl-numberformat@4.2.6) (2020-06-06)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [4.2.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.4...@formatjs/intl-numberformat@4.2.5) (2020-06-06)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [4.2.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.3...@formatjs/intl-numberformat@4.2.4) (2020-06-04)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [4.2.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.2...@formatjs/intl-numberformat@4.2.3) (2020-06-04)

**Note:** Version bump only for package @formatjs/intl-numberformat

## [4.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.1...@formatjs/intl-numberformat@4.2.2) (2020-06-03)

### Bug Fixes

* **@formatjs/intl-utils:** fix toRawPrecision (round up) and toRawFixed (with huge numbers) ([#1696](https://github.com/formatjs/formatjs/issues/1696)) ([df68427](https://github.com/formatjs/formatjs/commit/df68427c06cd815231ff19b9d5cc493e6df444e2)), closes [#1692](https://github.com/formatjs/formatjs/issues/1692)

## [4.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.2.0...@formatjs/intl-numberformat@4.2.1) (2020-05-28)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [4.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.1.0...@formatjs/intl-numberformat@4.2.0) (2020-05-27)

### Bug Fixes

* **@formatjs/intl-numberformat:** fix defineProperty issue in older browsers, fix karma tests ([c3365e2](https://github.com/formatjs/formatjs/commit/c3365e297ab160bd8fba417252bbff9f7ad464cf))
* **website:** editorial fixes of Intl.NumberFormat links ([#1690](https://github.com/formatjs/formatjs/issues/1690)) ([1b4a248](https://github.com/formatjs/formatjs/commit/1b4a2482ea85c4f9d3754d46c8aadd67a0b17d93))

### Features

* **formatjs-extract-cldr-data:** rm this package ([62bdd32](https://github.com/formatjs/formatjs/commit/62bdd32aadef899228a5303e01865f69fd729fa3))

# [4.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.0.1...@formatjs/intl-numberformat@4.1.0) (2020-05-25)

### Features

* **@formatjs/intl-numberformat:** reduce asset size since we use Intl.getCanonicalLocales ([3ae64b2](https://github.com/formatjs/formatjs/commit/3ae64b2c8bee246bffcf6dd4165947217255f0d2))

## [4.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@4.0.0...@formatjs/intl-numberformat@4.0.1) (2020-05-23)

**Note:** Version bump only for package @formatjs/intl-numberformat

# [4.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-numberformat@3.3.8...@formatjs/intl-numberformat@4.0.0) (2020-05-23)

### Features

* **@formatjs/intl-numberformat:** Use native Intl.getCanonicalLocales ([54cea38](https://github.com/formatjs/formatjs/commit/54cea38396bdfbbc24b1fa12996a5347f44a61f7))

This is a rewrite of Intl.NumberFormat polyfill:
- Feature compatible with ES2020 spec.
- Pass most of Intl.NumberFormat test262 cases.
- New version is 3 to 4 times faster in the benchmark of instantiating NumberFormat object + formatting numbers in currency or unit styles. It is almost 2 times faster in the benchmark variant that reuses the NumberFormat object.
- Slightly reduce locale data JSON size.
- Support compound unit like `kilometer-per-second`, where `kilometer` and `second` can be any simple unit whitelisted in [IsSanctionedSimpleUnitIdentifier][].
- Polyfill for `NumberFormat.prototype.toLocaleString`.
- Drop `Unified` prefix from the type definitions.
- Reorganized source module structure.

### BREAKING CHANGES

* **@formatjs/intl-numberformat:** This requires @formatjs/intl-getcanonicallocales for
IE11 and below

## 3.3.8 (2020-05-21)

### Bug Fixes

* **@formatjs/intl-numberformat:** rename intl-unified-numberformat to intl-numberformat ([8f183d3](https://github.com/formatjs/formatjs/commit/8f183d314756d43b1f887af03727af349f6de731))

## [3.3.7](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.3.6...@formatjs/intl-unified-numberformat@3.3.7) (2020-05-16)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [3.3.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.3.5...@formatjs/intl-unified-numberformat@3.3.6) (2020-05-05)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## 3.3.5 (2020-04-28)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [3.3.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.3.3...@formatjs/intl-unified-numberformat@3.3.4) (2020-04-24)

### Bug Fixes

* **eslint-plugin-formatjs:** add missing dep ([776390e](https://github.com/formatjs/formatjs/commit/776390e9d6cb3bc1eef07b2e92057136cfe95b76))

## [3.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.3.2...@formatjs/intl-unified-numberformat@3.3.3) (2020-04-14)

### Bug Fixes

* clean up tsbuildinfo before full build ([c301ca0](https://github.com/formatjs/formatjs/commit/c301ca02e0c319a0eb03921533053f0334ae5df1))

## [3.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.3.1...@formatjs/intl-unified-numberformat@3.3.2) (2020-04-12)

### Bug Fixes

* **@formatjs/cli:** do not read from stdin if glob pattern is pr… ([#632](https://github.com/formatjs/formatjs/issues/632)) ([54a7aea](https://github.com/formatjs/formatjs/commit/54a7aea5f6afd5e2e656b040b4b8b7eff0566bb7))

## [3.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.3.0...@formatjs/intl-unified-numberformat@3.3.1) (2020-03-30)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

# [3.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.1.0...@formatjs/intl-unified-numberformat@3.3.0) (2020-03-18)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** reduce install size by dropping unicode-12.1.0 dependency ([#497](https://github.com/formatjs/formatjs/issues/497)) ([b84ddc2](https://github.com/formatjs/formatjs/commit/b84ddc2b4c464229540a2067df6a4bd92a0b9939))

### Features

* **@formatjs/intl-utils:** Add intl-unified-numberformat option types ([e6a32d6](https://github.com/formatjs/formatjs/commit/e6a32d6e6da5e10e4baad0ca02dffb8f56bb2c32))

# [3.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.1.0...@formatjs/intl-unified-numberformat@3.2.0) (2020-01-27)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** reduce install size by dropping unicode-12.1.0 dependency ([#497](https://github.com/formatjs/formatjs/issues/497)) ([b84ddc2](https://github.com/formatjs/formatjs/commit/b84ddc2b4c464229540a2067df6a4bd92a0b9939))

### Features

* **@formatjs/intl-utils:** Add intl-unified-numberformat option types ([e6a32d6](https://github.com/formatjs/formatjs/commit/e6a32d6e6da5e10e4baad0ca02dffb8f56bb2c32))

# [3.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.0.4...@formatjs/intl-unified-numberformat@3.1.0) (2020-01-22)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** fix moar test262 cases ([#464](https://github.com/formatjs/formatjs/issues/464)) ([c3bec6e](https://github.com/formatjs/formatjs/commit/c3bec6e9dda928a48c8ecda7a9e515da7790fde1))
* **@formatjs/intl-unified-numberformat:** fix some 262 test cases ([3e8e931](https://github.com/formatjs/formatjs/commit/3e8e931a9a7bc6901ac7c89f10f8bf19e9fa0fca))

### Features

* **@formatjs/intl-displaynames:** initial commit ([#469](https://github.com/formatjs/formatjs/issues/469)) ([137b994](https://github.com/formatjs/formatjs/commit/137b994846526b02de80b024c860b2771868f236))

## [3.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.0.3...@formatjs/intl-unified-numberformat@3.0.4) (2020-01-09)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** address min2 grouping strategy for compact ([fd1b22d](https://github.com/formatjs/formatjs/commit/fd1b22d072213b2eee21c19166da38f5cf68dc8f))
* **@formatjs/intl-unified-numberformat:** fix compact grouping regression ([9a02dcb](https://github.com/formatjs/formatjs/commit/9a02dcb1027f594a033301b043d1233bd6c381e1))
* **@formatjs/intl-utils:** fix setNumberFormatDigitOptions ([cb21c1f](https://github.com/formatjs/formatjs/commit/cb21c1f7abcb32040ffc5108c37734e2fd43c117))

## [3.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.0.2...@formatjs/intl-unified-numberformat@3.0.3) (2020-01-08)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [3.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.0.1...@formatjs/intl-unified-numberformat@3.0.2) (2020-01-06)

### Bug Fixes

* **@formatjs/intl-listformat:** don’t treat en-US-POSIX as en-US because they are different ([a37b091](https://github.com/formatjs/formatjs/commit/a37b091830ddc0ac9fd5771eb402f2b5c23c45f7))
* **@formatjs/intl-unified-numberformat:** account for DecimalFormatNum in internal slots ([dc26b43](https://github.com/formatjs/formatjs/commit/dc26b434eabb4f629a821f7c12d5ae7570bd8cab))
* **@formatjs/intl-unified-numberformat:** default to decimal symbol instead of currency ([9a99e91](https://github.com/formatjs/formatjs/commit/9a99e91f1a82a625aa499796d1817ce160233d8c))
* **@formatjs/intl-unified-numberformat:** fix apostrophe escape in ILD extraction ([de1eb0a](https://github.com/formatjs/formatjs/commit/de1eb0a8e191d0a8669d2503c13d8d2f50de028f))
* **@formatjs/intl-unified-numberformat:** fix cases where {number} or {0} is in the middle of the pattern ([3ca49d8](https://github.com/formatjs/formatjs/commit/3ca49d8f93a9acc1ea3908ffd9e367b21aa97248))
* **@formatjs/intl-unified-numberformat:** fix cases with compact for ko & zh ([eb3c3ac](https://github.com/formatjs/formatjs/commit/eb3c3ac3688957b5150acc081c2005542ea03e59))
* **@formatjs/intl-unified-numberformat:** fix currency compact form having special plural rules ([b0a6d4f](https://github.com/formatjs/formatjs/commit/b0a6d4f3120386a81ceb05fac09c56307b561e91))
* **@formatjs/intl-unified-numberformat:** fix decimal tests ([7cc56d0](https://github.com/formatjs/formatjs/commit/7cc56d05d1b70238d26016f943e7aa455883006e))
* **@formatjs/intl-unified-numberformat:** fix ILD lookup for currency name in compact mode ([76e8e5f](https://github.com/formatjs/formatjs/commit/76e8e5f8b71bccacfc430edf28d10f3ff9942c86))
* **@formatjs/intl-unified-numberformat:** initialize PluralRules with the same opts as NumberFormat ([cd8a67c](https://github.com/formatjs/formatjs/commit/cd8a67c4d9d4a8cd31f5d96bf8bde440619bacd4))
* **@formatjs/intl-unified-numberformat:** refactor + fix apostrophe-escaped issue in pattern ([e45bc89](https://github.com/formatjs/formatjs/commit/e45bc89e6db34a8e3d3dd63e41ee2893f0743035))
* **@formatjs/intl-utils:** fix getInternalSlot to prevent Object.prototype taint ([334441b](https://github.com/formatjs/formatjs/commit/334441b000c0206c77683f70a1f987d2793643cb))

## [3.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@3.0.0...@formatjs/intl-unified-numberformat@3.0.1) (2019-12-27)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

# [3.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.2.0...@formatjs/intl-unified-numberformat@3.0.0) (2019-12-26)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** add back unpackData so we get the correct locale hierarchy ([c778e19](https://github.com/formatjs/formatjs/commit/c778e19cc590dcbfed817a57501b6ef36c0c17cd))
* **@formatjs/intl-unified-numberformat:** add more tests ([5bb5924](https://github.com/formatjs/formatjs/commit/5bb592472fe216fecf7890b566f43ee489291f08))
* **@formatjs/intl-unified-numberformat:** add more tests ([5122cdc](https://github.com/formatjs/formatjs/commit/5122cdc340f2fcbf05c093075dd97c459cc5709c))
* **@formatjs/intl-unified-numberformat:** add more tests for compact notation ([0a5a180](https://github.com/formatjs/formatjs/commit/0a5a180db2813fc18f428113e6b7bc1165595868))
* **@formatjs/intl-unified-numberformat:** add some currency support, update test snapshots ([d603a3c](https://github.com/formatjs/formatjs/commit/d603a3c148412edc7d69257459a03485ae5db6e7))
* **@formatjs/intl-unified-numberformat:** bound format/formatToParts, fix test262 case ([a3a29e7](https://github.com/formatjs/formatjs/commit/a3a29e71405dd38ddf993693954335fceeea1735))
* **@formatjs/intl-unified-numberformat:** fix -0 case ([c9351c5](https://github.com/formatjs/formatjs/commit/c9351c54bd33f6e5c1869227a9a33802c56b1613))
* **@formatjs/intl-unified-numberformat:** fix [#376](https://github.com/formatjs/formatjs/issues/376) ([4b7e10a](https://github.com/formatjs/formatjs/commit/4b7e10a51ddf623fa0e7f52c8b4afc101b3c75da))
* **@formatjs/intl-unified-numberformat:** fix base log 10 and implement compact, fix [#370](https://github.com/formatjs/formatjs/issues/370) ([2a7f478](https://github.com/formatjs/formatjs/commit/2a7f4785456aaa5866675e28a4f208aa4e29bfd8))
* **@formatjs/intl-unified-numberformat:** fix currency digits ([b624d54](https://github.com/formatjs/formatjs/commit/b624d5439610254a8c95afa00dde18022344738d))
* **@formatjs/intl-unified-numberformat:** fix more test262 cases ([0da0657](https://github.com/formatjs/formatjs/commit/0da065707579e454386af9fdc427939cc0e2ceaf))
* **@formatjs/intl-unified-numberformat:** fix more things ([ad046f3](https://github.com/formatjs/formatjs/commit/ad046f3e6567a94bc5fbaee1f5b4901d613eede8))
* **@formatjs/intl-unified-numberformat:** fix more things for test262 ([35c3c5a](https://github.com/formatjs/formatjs/commit/35c3c5acbe6591a383b208cf193b57b1f3e03712))
* **@formatjs/intl-unified-numberformat:** fix resolvedOptions ([8b3af26](https://github.com/formatjs/formatjs/commit/8b3af267c5c669a9b2892d13f1c244d2ebc50c94))
* **@formatjs/intl-unified-numberformat:** fix scientific notation for numbers < 1 ([8c71872](https://github.com/formatjs/formatjs/commit/8c71872f3ff22edffb4c2543a9d9d45b0fcba05d))
* **@formatjs/intl-unified-numberformat:** fix scientific pattern for decimal ([a0edba5](https://github.com/formatjs/formatjs/commit/a0edba547e33c488ddc63025f67f3d5450a28279))
* **@formatjs/intl-unified-numberformat:** fix unit issue ([8feb8e7](https://github.com/formatjs/formatjs/commit/8feb8e702736bf6c33974d9ae69dd2ac09d4bc37))
* **@formatjs/intl-unified-numberformat:** more currency fixes for scientific notation ([6835bb4](https://github.com/formatjs/formatjs/commit/6835bb47931669f89218485d46109ac54218bdc2))
* **@formatjs/intl-unified-numberformat:** more work on currency formatting ([5a5b8e6](https://github.com/formatjs/formatjs/commit/5a5b8e63783d48c86a87a9836e45415e27e38b26))
* **@formatjs/intl-unified-numberformat:** more work on fixing currency pattern ([6cb0d67](https://github.com/formatjs/formatjs/commit/6cb0d6760404be8079361230537f1de1a4dd8c6e))
* **@formatjs/intl-unified-numberformat:** move currency processing to lazy ([6e1d621](https://github.com/formatjs/formatjs/commit/6e1d62189373dc4fdf71614c78a353f96e28c8ed))
* **@formatjs/intl-unified-numberformat:** pass tests for `unit` ([a9bbc74](https://github.com/formatjs/formatjs/commit/a9bbc74b2fc2fc8bce07cee5fa3b63dd995a7953))
* **@formatjs/intl-unified-numberformat:** update snapshots ([917aa7e](https://github.com/formatjs/formatjs/commit/917aa7e3039637ff315a54ea506f1836104050e8))
* **@formatjs/intl-unified-numberformat:** use CLDR symbol instead of ISO code for currencySymbol ([4db663d](https://github.com/formatjs/formatjs/commit/4db663dbcf6066923781413b90ee0ce56dfff69f))
* **@formatjs/intl-unified-numberformat:** validate currency code, fix [#371](https://github.com/formatjs/formatjs/issues/371) ([03f8ee6](https://github.com/formatjs/formatjs/commit/03f8ee6f73023a9c12bebd04b3958f40ed7bab47))
* **@formatjs/intl-unified-numberformat:** validate unit, fix [#372](https://github.com/formatjs/formatjs/issues/372) ([a93c324](https://github.com/formatjs/formatjs/commit/a93c3248800b9191b34d287264dcd9ccee2cbcfa))

### Features

* **@formatjs/intl-unified-numberformat:** add currency support and currency matching algo ([786858d](https://github.com/formatjs/formatjs/commit/786858dc07cf82c4c6d0be968b3192e50f189567))
* **@formatjs/intl-unified-numberformat:** add currency-digits extractions ([8261383](https://github.com/formatjs/formatjs/commit/82613832782e7dc7acf511fc911d910152d047e6))
* **@formatjs/intl-unified-numberformat:** initial work on currency narrowSymbol ([e379236](https://github.com/formatjs/formatjs/commit/e379236d8f06c2f520a981fce78e11a3f207384e))
* **@formatjs/intl-unified-numberformat:** more work on stage-3 APIs ([3f510ca](https://github.com/formatjs/formatjs/commit/3f510cac1906682db5a0fb721d62431e7ec0cb7d))
* **@formatjs/intl-unified-numberformat:** more work on stage-3 APIs ([2ebf471](https://github.com/formatjs/formatjs/commit/2ebf4716131122ce9f5370c7cf8064a481460c5a))
* **@formatjs/intl-unified-numberformat:** Update README with more examples, disable some tests ([35dd2f0](https://github.com/formatjs/formatjs/commit/35dd2f0b2d592198d973fb394c36d6c5538993d5))
* **formatjs-extract-cldr-data:** extract raw numbers ([6fa5f3f](https://github.com/formatjs/formatjs/commit/6fa5f3f68f61ad65f1a3c3b9c54f60da140fd802))

### BREAKING CHANGES

* **@formatjs/intl-unified-numberformat:** Although API remains the same, the CLDR distributed data has changed

# [2.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.1.8...@formatjs/intl-unified-numberformat@2.2.0) (2019-12-02)

### Features

* **@formatjs/intl-unified-numberformat:** add currencyDisplay… ([#332](https://github.com/formatjs/formatjs/issues/332)) ([0cf8629](https://github.com/formatjs/formatjs/commit/0cf862992cae62a162d6935797ffd7c0848cf3ea))

## [2.1.8](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.1.7...@formatjs/intl-unified-numberformat@2.1.8) (2019-12-01)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [2.1.7](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.1.6...@formatjs/intl-unified-numberformat@2.1.7) (2019-11-26)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [2.1.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.1.5...@formatjs/intl-unified-numberformat@2.1.6) (2019-11-25)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** fix crash in numberformat ([e3115e2](https://github.com/formatjs/formatjs/commit/e3115e2462cb282edc98d4dbe71ffbf7eb3da5c8)), closes [#293](https://github.com/formatjs/formatjs/issues/293)

## [2.1.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.1.4...@formatjs/intl-unified-numberformat@2.1.5) (2019-11-23)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [2.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.1.3...@formatjs/intl-unified-numberformat@2.1.4) (2019-11-21)

### Bug Fixes

* **@formatjs/intl-relativetimeformat:** use api-extractor to combine d.ts ([bd803dd](https://github.com/formatjs/formatjs/commit/bd803dd5fcd6f13994e686b8d08bd1b8be6a2e4b))
* **intl-messageformat:** use api-extractor to combine type definitions ([6c6af9d](https://github.com/formatjs/formatjs/commit/6c6af9d837d13938fa647cbbbaf2f417935908fd))

## [2.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.1.2...@formatjs/intl-unified-numberformat@2.1.3) (2019-11-20)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [2.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.1.1...@formatjs/intl-unified-numberformat@2.1.2) (2019-11-11)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [2.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.1.0...@formatjs/intl-unified-numberformat@2.1.1) (2019-11-10)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

# [2.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.0.1...@formatjs/intl-unified-numberformat@2.1.0) (2019-10-23)

### Features

* **@formatjs/intl-unified-numberformat:** add correct typings to UnifiedNumberFormatOptions ([70b8baa](https://github.com/formatjs/formatjs/commit/70b8baafb2bd57ec30ab8d273391bd2c1561cc74))

## [2.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@2.0.0...@formatjs/intl-unified-numberformat@2.0.1) (2019-10-23)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

# [2.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@1.0.1...@formatjs/intl-unified-numberformat@2.0.0) (2019-10-01)

### Features

* **@formatjs/intl-unified-numberformat:** rename __addUnitLocaleData to __addLocaleData ([d251733](https://github.com/formatjs/formatjs/commit/d251733))
* **@formatjs/intl-utils:** add IE11-safe getCanonicalLocales, ([b5f37c4](https://github.com/formatjs/formatjs/commit/b5f37c4)), closes [#200](https://github.com/formatjs/formatjs/issues/200)

### BREAKING CHANGES

* **@formatjs/intl-unified-numberformat:** rename __addUnitLocaleData to __addLocaleData for
consistency with other polyfills

## [1.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@1.0.0...@formatjs/intl-unified-numberformat@1.0.1) (2019-09-27)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

# [1.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.5.2...@formatjs/intl-unified-numberformat@1.0.0) (2019-09-20)

### Bug Fixes

* **@formatjs/intl-relativetimeformat:** add more side-effectful files ([03d2a10](https://github.com/formatjs/formatjs/commit/03d2a10))
* **@formatjs/intl-unified-numberformat:** rm side effects array due to build complication ([499df4f](https://github.com/formatjs/formatjs/commit/499df4f))

### Features

* **@formatjs/intl-unified-numberformat:** mark the package as side-effects free ([d05c293](https://github.com/formatjs/formatjs/commit/d05c293))

### BREAKING CHANGES

* **@formatjs/intl-unified-numberformat:** This package no longer comes with `en` by default

## [0.5.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.5.1...@formatjs/intl-unified-numberformat@0.5.2) (2019-09-17)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [0.5.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.5.0...@formatjs/intl-unified-numberformat@0.5.1) (2019-09-15)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

# [0.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.4.9...@formatjs/intl-unified-numberformat@0.5.0) (2019-09-13)

### Bug Fixes

* **@formatjs/intl-utils:** consolidate parent lookup ([bac2eae](https://github.com/formatjs/formatjs/commit/bac2eae))

### Features

* **formatjs-extract-cldr-data:** dedupe relative data, reduce relative time data by 40% ([db12bf3](https://github.com/formatjs/formatjs/commit/db12bf3))
* **formatjs-extract-cldr-data:** even smaller locale data ([66a0313](https://github.com/formatjs/formatjs/commit/66a0313))

## [0.4.9](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.4.8...@formatjs/intl-unified-numberformat@0.4.9) (2019-09-03)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [0.4.8](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.4.7...@formatjs/intl-unified-numberformat@0.4.8) (2019-09-03)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [0.4.7](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.4.6...@formatjs/intl-unified-numberformat@0.4.7) (2019-09-03)

### Bug Fixes

* **@formatjs/intl-relativetimeformat:** pass in raw locales to lookup ([9c2af2a](https://github.com/formatjs/formatjs/commit/9c2af2a))
* **@formatjs/intl-unified-numberformat:** memoize Intl.PluralRules ([429a7db](https://github.com/formatjs/formatjs/commit/429a7db))
* **@formatjs/intl-unified-numberformat:** pass in raw locales to lookup ([719c6f2](https://github.com/formatjs/formatjs/commit/719c6f2))
* **@formatjs/intl-unified-numberformat:** rely on Intl.PluralRules supported locales instead of both PL & NumberFormat ([8c8578d](https://github.com/formatjs/formatjs/commit/8c8578d))

## [0.4.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.4.5...@formatjs/intl-unified-numberformat@0.4.6) (2019-08-29)

**Note:** Version bump only for package @formatjs/intl-unified-numberformat

## [0.4.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.4.4...@formatjs/intl-unified-numberformat@0.4.5) (2019-08-30)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** fix cldr build ([3cb5dae](https://github.com/formatjs/formatjs/commit/3cb5dae))

## [0.4.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.4.3...@formatjs/intl-unified-numberformat@0.4.4) (2019-08-30)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** export types as well ([99b886b](https://github.com/formatjs/formatjs/commit/99b886b))

## [0.4.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.4.2...@formatjs/intl-unified-numberformat@0.4.3) (2019-08-29)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** fix package.json ([5940281](https://github.com/formatjs/formatjs/commit/5940281))

## [0.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.4.1...@formatjs/intl-unified-numberformat@0.4.2) (2019-08-29)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** add .npmignore ([3ebb117](https://github.com/formatjs/formatjs/commit/3ebb117))

## [0.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.4.0...@formatjs/intl-unified-numberformat@0.4.1) (2019-08-21)

### Bug Fixes

* **@formatjs/intl-unified-numberformat:** add DEFAULT_LOCALE in locale lookup ([1f25453](https://github.com/formatjs/formatjs/commit/1f25453))
* **@formatjs/intl-unified-numberformat:** dist polyfill with all locales ([f4c494a](https://github.com/formatjs/formatjs/commit/f4c494a))
* **@formatjs/intl-unified-numberformat:** use locale-lookup from intl-utils ([7f5eb9e](https://github.com/formatjs/formatjs/commit/7f5eb9e))
* **intl-unified-numberformat:** dist UMD ([f568cdc](https://github.com/formatjs/formatjs/commit/f568cdc)), closes [#159](https://github.com/formatjs/formatjs/issues/159)

# [0.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-unified-numberformat@0.2.0...@formatjs/intl-unified-numberformat@0.4.0) (2019-08-19)

### Bug Fixes

* **@formatjs/intl-utils:** change default quarter to false in selectUnit ([dadab10](https://github.com/formatjs/formatjs/commit/dadab10))

### Features

* **@formatjs/intl-unified-numberformat:** add polyfill option ([4c1d692](https://github.com/formatjs/formatjs/commit/4c1d692))
* **formatjs-extract-cldr-data:** fix unit extraction ([7e54a0b](https://github.com/formatjs/formatjs/commit/7e54a0b))

# 0.2.0 (2019-08-16)

### Features

* **formatjs-extract-cldr-data:** polyfill units ([e291eeb](https://github.com/formatjs/formatjs/commit/e291eeb))
