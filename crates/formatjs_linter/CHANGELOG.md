# Changelog

## [1.0.1](https://github.com/formatjs/formatjs/compare/formatjs_linter_v1.0.0...formatjs_linter_v1.0.1) (2027-01-02)


### Bug Fixes

* **eslint-plugin-formatjs:** check every kind of argument in no-camel-case ([#8739](https://github.com/formatjs/formatjs/issues/8739)) ([df30bb6](https://github.com/formatjs/formatjs/commit/df30bb6ba1eb0ccf62f3824e7c7060d257d27ee1))
* **eslint-plugin-formatjs:** don't write # inside a nested select when autofixing ([#8707](https://github.com/formatjs/formatjs/issues/8707)) ([8499de4](https://github.com/formatjs/formatjs/commit/8499de497b12213f1f6d5bcd27d491ee1dc7a5ef))
* **eslint-plugin-formatjs:** report literal strings in JSX fragments ([#8738](https://github.com/formatjs/formatjs/issues/8738)) ([5b9bd61](https://github.com/formatjs/formatjs/commit/5b9bd616d0288648df9706bbee523f2af949437b))
* standardize object description ID generation across extractors ([#8735](https://github.com/formatjs/formatjs/issues/8735)) ([73479f9](https://github.com/formatjs/formatjs/commit/73479f91a1454dde9b5432736955682ac15b110a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 2.0.3 to 2.0.4

## [1.0.0](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.8.1...formatjs_linter_v1.0.0) (2026-12-29)


### ⚠ BREAKING CHANGES

* HTML entities in JSX attributes, such as `defaultMessage="Fish &amp; chips"`, are now decoded the way JSX compilers decode them before message IDs are generated ([#8682](https://github.com/formatjs/formatjs/issues/8682)). Generated IDs change for messages with such entities. Upgrade `formatjs extract` (`@formatjs/cli`, `@formatjs/cli-lib` or `formatjs_cli`), `@formatjs/ts-transformer` and `@formatjs/unplugin` together, then extract messages again and update translation catalogs. The `enforce-id` rule in `formatjs_linter` expects the new IDs.

### Bug Fixes

* **@formatjs/ts-transformer:** decode entities in JSX attributes in all extractors ([#8682](https://github.com/formatjs/formatjs/issues/8682)) ([50dede0](https://github.com/formatjs/formatjs/commit/50dede02c241015ae751d624667803176d4a7182)), closes [#8671](https://github.com/formatjs/formatjs/issues/8671)
* **eslint-plugin-formatjs:** check plurals inside select and tags in no-offset and enforce-plural-rules ([#8663](https://github.com/formatjs/formatjs/issues/8663)) ([2ddf5f6](https://github.com/formatjs/formatjs/commit/2ddf5f6e3d95fc0be0f18720358c6818d99f8335))
* **eslint-plugin-formatjs:** check text after a tag in no-multiple-whitespaces ([#8662](https://github.com/formatjs/formatjs/issues/8662)) ([4759259](https://github.com/formatjs/formatjs/commit/4759259a7b08bb1a98c8104ecc39e07e77d45712))
* **eslint-plugin-formatjs:** ignore plurals with an offset in prefer-pound-in-plural ([#8659](https://github.com/formatjs/formatjs/issues/8659)) ([35c8bc2](https://github.com/formatjs/formatjs/commit/35c8bc2983b2294e58495f1921c92b6acf84de06))
* **eslint-plugin-formatjs:** replace the right 1 in no-missing-icu-plural-one-placeholders ([#8670](https://github.com/formatjs/formatjs/issues/8670)) ([8a0c774](https://github.com/formatjs/formatjs/commit/8a0c7741b0104f3b1edf1e52b1776f819345025a))


### Documentation

* add migration notes for JSX entity decoding in message IDs ([#8684](https://github.com/formatjs/formatjs/issues/8684)) ([eb39aaa](https://github.com/formatjs/formatjs/commit/eb39aaa130c6b3bebe1603a632da7188245614e2))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 2.0.1 to 2.0.3

## [0.8.1](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.8.0...formatjs_linter_v0.8.1) (2026-12-22)


### Bug Fixes

* **formatjs_linter:** check toLocale*String and allow locale unions in no-hardcoded-locale ([#8572](https://github.com/formatjs/formatjs/issues/8572)) ([9512d9c](https://github.com/formatjs/formatjs/commit/9512d9cd07a8c47a387747fd75e0a1878b0534a3))

## [0.8.0](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.7.0...formatjs_linter_v0.8.0) (2026-12-21)


### Features

* **formatjs_linter:** report and autofix unused formatjs-disable directives ([#8566](https://github.com/formatjs/formatjs/issues/8566)) ([6f11f7a](https://github.com/formatjs/formatjs/commit/6f11f7aaae786382ab458911b93e7522b1c7075c))

## [0.7.0](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.6.0...formatjs_linter_v0.7.0) (2026-12-20)


### Features

* **formatjs_linter:** add no-hardcoded-locale and no-unlocalized-sort rules ([#8546](https://github.com/formatjs/formatjs/issues/8546)) ([27f12a2](https://github.com/formatjs/formatjs/commit/27f12a2814426080432277f837e50ffd9b027575))
* **formatjs_linter:** add no-manual-plural and no-hardcoded-currency rules ([#8551](https://github.com/formatjs/formatjs/issues/8551)) ([f4ef9b7](https://github.com/formatjs/formatjs/commit/f4ef9b7be292ed387b3313896212ec88c9d00ec1))
* **formatjs_linter:** add no-native-locale-format and no-message-concat rules ([#8541](https://github.com/formatjs/formatjs/issues/8541)) ([2826959](https://github.com/formatjs/formatjs/commit/28269595c8817bba28874d51ddba06ad48d94e5c))
* **formatjs_linter:** add type-aware checks to existing linter rules ([#8542](https://github.com/formatjs/formatjs/issues/8542)) ([883b001](https://github.com/formatjs/formatjs/commit/883b00159ef330d8170e961d957e0e6cdfb2dab6))
* **formatjs_linter:** resolve referenced message descriptors with tsrs ([#8545](https://github.com/formatjs/formatjs/issues/8545)) ([8885266](https://github.com/formatjs/formatjs/commit/8885266483b8dafa53056bb6921b1816dd883053))
* **formatjs_linter:** strengthen enforce-message-types for select and rich-text tags ([#8550](https://github.com/formatjs/formatjs/issues/8550)) ([518a570](https://github.com/formatjs/formatjs/commit/518a570a2214600bee65ff8bbd83664b67169ac5))

## [0.6.0](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.5.0...formatjs_linter_v0.6.0) (2026-12-20)


### Features

* **formatjs_linter:** support JSONC comments and trailing commas in linter config ([#8537](https://github.com/formatjs/formatjs/issues/8537)) ([09133aa](https://github.com/formatjs/formatjs/commit/09133aad3113a7d8547372c41fb7bd30bdae49dd))

## [0.5.0](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.4.1...formatjs_linter_v0.5.0) (2026-12-20)


### Features

* **formatjs_linter:** add values.exclude regex option to no-literal-string-in-jsx ([#8532](https://github.com/formatjs/formatjs/issues/8532)) ([ad75373](https://github.com/formatjs/formatjs/commit/ad75373a6e27f3333dee8da407e2aada9d2aad85))

## [0.4.1](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.4.0...formatjs_linter_v0.4.1) (2026-12-19)


### Bug Fixes

* **formatjs_linter:** eagerly initialize tsrs checker pool to prevent parallel deadlock ([#8530](https://github.com/formatjs/formatjs/issues/8530)) ([d693399](https://github.com/formatjs/formatjs/commit/d6933993f8e35afcb2d1b2fd9add2c7467872e14))

## [0.4.0](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.3.1...formatjs_linter_v0.4.0) (2026-12-19)


### Features

* **formatjs_linter:** add default-on type-aware linting via tsrs ([#8528](https://github.com/formatjs/formatjs/issues/8528)) ([8ed8da8](https://github.com/formatjs/formatjs/commit/8ed8da808612c5e324b7996da628cef76a20f771))

## [0.3.1](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.3.0...formatjs_linter_v0.3.1) (2026-12-16)


### Performance Improvements

* **formatjs_cli:** use mimalloc on non-Windows and fast-path enforce-message-types ([#8482](https://github.com/formatjs/formatjs/issues/8482)) ([746cf4a](https://github.com/formatjs/formatjs/commit/746cf4a7e8ba21cdb7f591c50d2cde7efc0e004d))

## [0.3.0](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.2.1...formatjs_linter_v0.3.0) (2026-12-16)


### Features

* **formatjs_linter:** support generateTypes in enforce-message-types ([#8478](https://github.com/formatjs/formatjs/issues/8478)) ([3b92324](https://github.com/formatjs/formatjs/commit/3b9232453e8212838532ea1e606e86cb2d65b418))

## [0.2.1](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.2.0...formatjs_linter_v0.2.1) (2026-12-15)


### Bug Fixes

* **formatjs_linter:** cache compiled glob regexes and skip node_modules/.git ([#8475](https://github.com/formatjs/formatjs/issues/8475)) ([6c13327](https://github.com/formatjs/formatjs/commit/6c13327105c31bd2061ea2bf986e8e964203f9a7))
* **formatjs_linter:** declare oxc ast_visit and oxc_data_structures rope features ([#8473](https://github.com/formatjs/formatjs/issues/8473)) ([a854a57](https://github.com/formatjs/formatjs/commit/a854a577604224e59d42bc2134717d6eedfd8939))

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_linter_v0.1.0...formatjs_linter_v0.2.0) (2026-12-15)


### Features

* **formatjs_linter:** add native Rust linter crate and formatjs lint subcommand ([#8468](https://github.com/formatjs/formatjs/issues/8468)) ([453cd9a](https://github.com/formatjs/formatjs/commit/453cd9a2e15a110dd5124633604d0e4efe35d7f7))
* **formatjs_linter:** support oxlintrc overrides, ignorePatterns, and inline disable directives ([#8472](https://github.com/formatjs/formatjs/issues/8472)) ([85aeb60](https://github.com/formatjs/formatjs/commit/85aeb6081c0ba04dcbbbdea295ee712ae11d2c3d))
