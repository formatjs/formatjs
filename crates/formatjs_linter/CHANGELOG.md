# Changelog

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
