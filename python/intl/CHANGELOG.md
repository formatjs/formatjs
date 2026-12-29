# Changelog

## [1.1.0](https://github.com/formatjs/formatjs/compare/py_intl@1.0.0...py_intl@1.1.0) (2026-12-29)


### Features

* **intl_python:** format message arguments like the standalone formatters ([#8641](https://github.com/formatjs/formatjs/issues/8641)) ([1c5a609](https://github.com/formatjs/formatjs/commit/1c5a609e129ad366dddf1ce1ec96c303ba499fdf))


### Bug Fixes

* **@formatjs/intl-pluralrules:** round compact values before plural selection ([#8620](https://github.com/formatjs/formatjs/issues/8620)) ([0ced968](https://github.com/formatjs/formatjs/commit/0ced968ca76f3f0ccacabc046c9e94331bd3e042))
* **intl_python:** format plain times and floor aware microseconds ([#8637](https://github.com/formatjs/formatjs/issues/8637)) ([849049a](https://github.com/formatjs/formatjs/commit/849049a8ddd0116e86c2aded7347d7aca583e2c5))
* **intl_python:** keep Decimal digits and Unicode locale keywords ([#8638](https://github.com/formatjs/formatjs/issues/8638)) ([3aea512](https://github.com/formatjs/formatjs/commit/3aea512a8f8b55cc6fdddb49df1c3e7ca692738b))
* **intl_python:** let threads share one Intl instance ([#8639](https://github.com/formatjs/formatjs/issues/8639)) ([f10b94c](https://github.com/formatjs/formatjs/commit/f10b94cf816f447ea1fac11e47ac766a082ec569))

## [1.0.0](https://github.com/formatjs/formatjs/compare/py_intl@0.8.0...py_intl@1.0.0) (2026-12-05)


### ⚠ BREAKING CHANGES

* **intl_python:** `intl.utils.currency_minor_units` is removed, and `intl.utils.currency_minor_scale` now uses CLDR `currencyData` fraction digits (e.g. `IDR`/`HUF`/`COP` return `1` instead of `100`) instead of ISO 4217 minor units.

### Features

* **intl_python:** use CLDR currencyData for currency_minor_scale and drop ISO 4217 ([#8352](https://github.com/formatjs/formatjs/issues/8352)) ([a584b9e](https://github.com/formatjs/formatjs/commit/a584b9ed10588e72a57c18eb6a12bc6c4ec020f9))

## [0.8.0](https://github.com/formatjs/formatjs/compare/py_intl@0.7.0...py_intl@0.8.0) (2026-12-05)


### Features

* **intl_python:** add intl.utils for currency digits, ISO 4217 minor units, and territory currencies ([#8347](https://github.com/formatjs/formatjs/issues/8347)) ([e919923](https://github.com/formatjs/formatjs/commit/e91992397afc537737f46e716159b356e489ae05))

## [0.7.0](https://github.com/formatjs/formatjs/compare/py_intl@0.6.1...py_intl@0.7.0) (2026-12-04)


### Features

* **intl_python:** bundle all CLDR locales in py_intl release wheels ([#8335](https://github.com/formatjs/formatjs/issues/8335)) ([fe6de07](https://github.com/formatjs/formatjs/commit/fe6de071ddccd8c240fe0887874e87028fb57234))

## [0.6.1](https://github.com/formatjs/formatjs/compare/py_intl@0.6.0...py_intl@0.6.1) (2026-12-04)


### Bug Fixes

* **intl_python:** negotiate locales in format_plural, format_list, and format_display_name ([#8331](https://github.com/formatjs/formatjs/issues/8331)) ([858bdc2](https://github.com/formatjs/formatjs/commit/858bdc2aa83f33a0bed78cf51128346b67a0179d))

## [0.6.0](https://github.com/formatjs/formatjs/compare/py_intl@0.5.0...py_intl@0.6.0) (2026-12-03)


### Features

* **intl_python:** expose format_* methods from py_intl ([#8312](https://github.com/formatjs/formatjs/issues/8312)) ([ce4bbb1](https://github.com/formatjs/formatjs/commit/ce4bbb1dfc2d3925743262bc254c135f14813669))

## [0.5.0](https://github.com/formatjs/formatjs/compare/py_intl@0.4.0...py_intl@0.5.0) (2026-11-17)


### Features

* add Windows x64 Python wheels ([#8009](https://github.com/formatjs/formatjs/issues/8009)) ([61ae487](https://github.com/formatjs/formatjs/commit/61ae487d58f1eddf1fed3e09fc4741ffc80e9052))

## [0.4.0](https://github.com/formatjs/formatjs/compare/py_intl@0.3.0...py_intl@0.4.0) (2026-10-19)


### Features

* **intl_python:** add reusable message catalogs ([#7645](https://github.com/formatjs/formatjs/issues/7645)) ([75fd5b9](https://github.com/formatjs/formatjs/commit/75fd5b93f27b41ea4d9ed120bec310530f188135))


### Bug Fixes

* align stand-alone weekday names across TypeScript and Rust ([#7634](https://github.com/formatjs/formatjs/issues/7634)) ([54ab77d](https://github.com/formatjs/formatjs/commit/54ab77d889572e8f253d4b7e22b6e26bebca65fe))

## [0.3.0](https://github.com/formatjs/formatjs/compare/py_intl@0.2.0...py_intl@0.3.0) (2026-09-14)


### Features

* **intl_python:** generate readonly Python message contracts ([#7393](https://github.com/formatjs/formatjs/issues/7393)) ([8ebd235](https://github.com/formatjs/formatjs/commit/8ebd23581f0c3721fb7b480d9e7a039d94c0d304))

## [0.2.0](https://github.com/formatjs/formatjs/compare/py_intl@0.1.0...py_intl@0.2.0) (2026-08-31)


### Features

* **formatjs_cli:** extract Python format_message calls ([#7129](https://github.com/formatjs/formatjs/issues/7129)) ([9028918](https://github.com/formatjs/formatjs/commit/902891810ccdb92829aa2726b36e02b1d2f58b62))
* **formatjs_intl:** align Python runtime fallback ([#7130](https://github.com/formatjs/formatjs/issues/7130)) ([c42d897](https://github.com/formatjs/formatjs/commit/c42d8972a8861c3d1c0e5e9738f65672169ad6d9))

## 0.1.0 (2026-08-30)


### Features

* add Python bindings for Rust intl packages ([#7111](https://github.com/formatjs/formatjs/issues/7111)) ([6d80502](https://github.com/formatjs/formatjs/commit/6d80502a415acdce87cf1689f4de43524bd685f0))
