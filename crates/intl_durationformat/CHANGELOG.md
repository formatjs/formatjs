# Changelog

## [1.1.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_durationformat_v1.1.3...formatjs_intl_durationformat_v1.1.4) (2026-12-29)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.1.0 to 1.1.1
    * formatjs_intl_numberformat bumped from 0.3.5 to 0.3.6
    * formatjs_intl_listformat bumped from 1.0.5 to 1.0.6

## [1.1.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_durationformat_v1.1.2...formatjs_intl_durationformat_v1.1.3) (2026-12-12)


### Performance Improvements

* **intl_collator,intl_durationformat,intl_listformat:** optimize Collator and DurationFormat hot paths ([#8430](https://github.com/formatjs/formatjs/issues/8430)) ([6520942](https://github.com/formatjs/formatjs/commit/6520942d6711501227e698348de19c91ae302f06))
* **intl_datetimeformat,intl_collator,intl_durationformat,intl_segmenter:** cut 8-locale compiled RSS by 4.3 MiB (-25% delta) ([#8400](https://github.com/formatjs/formatjs/issues/8400)) ([1caa651](https://github.com/formatjs/formatjs/commit/1caa65181c2786c64a68c1d6e666d651eacdb6c9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 1.0.1 to 1.0.2
    * formatjs_intl_locale bumped from 1.0.2 to 1.1.0
    * formatjs_intl_numberformat bumped from 0.3.4 to 0.3.5
    * formatjs_intl_listformat bumped from 1.0.4 to 1.0.5

## [1.1.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_durationformat_v1.1.1...formatjs_intl_durationformat_v1.1.2) (2026-12-07)


### Performance Improvements

* **intl_hermes:** typed C ABI and packed JSI boundary for Collator, Segmenter, DurationFormat, Locale ([#8367](https://github.com/formatjs/formatjs/issues/8367)) ([6bc0a07](https://github.com/formatjs/formatjs/commit/6bc0a07236f9be266e52fbe9c5d0abe55f8c0d66))
* **intl_numberformat:** share compiled locale caches across Intl registries ([#8384](https://github.com/formatjs/formatjs/issues/8384)) ([1c76b74](https://github.com/formatjs/formatjs/commit/1c76b7443a3960fa486c05c46b6b7583c4c082a6))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.0.1 to 1.0.2
    * formatjs_intl_numberformat bumped from 0.3.3 to 0.3.4
    * formatjs_intl_listformat bumped from 1.0.3 to 1.0.4

## [1.1.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_durationformat_v1.1.0...formatjs_intl_durationformat_v1.1.1) (2026-12-05)


### Performance Improvements

* **intl_datetimeformat:** eliminate RawLocale double retention and lazy-load calendar providers ([#8340](https://github.com/formatjs/formatjs/issues/8340)) ([d396fe4](https://github.com/formatjs/formatjs/commit/d396fe489644d61f9fc6fe3c2f9d2c4aed8d932e))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_numberformat bumped from 0.3.2 to 0.3.3
    * formatjs_intl_listformat bumped from 1.0.2 to 1.0.3

## [1.1.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_durationformat_v1.0.3...formatjs_intl_durationformat_v1.1.0) (2026-12-03)


### Features

* **intl_python:** expose format_* methods from py_intl ([#8312](https://github.com/formatjs/formatjs/issues/8312)) ([ce4bbb1](https://github.com/formatjs/formatjs/commit/ce4bbb1dfc2d3925743262bc254c135f14813669))

## [1.0.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_durationformat_v1.0.2...formatjs_intl_durationformat_v1.0.3) (2026-12-03)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_numberformat bumped from 0.3.1 to 0.3.2
    * formatjs_intl_listformat bumped from 1.0.1 to 1.0.2

## [1.0.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_durationformat_v1.0.1...formatjs_intl_durationformat_v1.0.2) (2026-11-26)


### Bug Fixes

* **@formatjs/intl-durationformat:** retain formatter intrinsics ([#8165](https://github.com/formatjs/formatjs/issues/8165)) ([d4f92f2](https://github.com/formatjs/formatjs/commit/d4f92f21e8746380467c594c16b5d9c3536f155e))
* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 1.0.0 to 1.0.1
    * formatjs_intl_locale bumped from 1.0.0 to 1.0.1
    * formatjs_intl_numberformat bumped from 0.3.0 to 0.3.1
    * formatjs_intl_listformat bumped from 1.0.0 to 1.0.1

## [1.0.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_durationformat_v1.0.0...formatjs_intl_durationformat_v1.0.1) (2026-11-17)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_numberformat bumped from 0.2.1 to 0.3.0

## [1.0.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_durationformat_v0.2.0...formatjs_intl_durationformat_v1.0.0) (2026-10-31)


### ⚠ BREAKING CHANGES

* Locale-data exports follow CLDR 49: five locales added, 114 removed upstream.

### Features

* upgrade CLDR data to v49 ([#7827](https://github.com/formatjs/formatjs/issues/7827)) ([1618c29](https://github.com/formatjs/formatjs/commit/1618c29b7984ab04e56799284014e058e530b4bb))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 0.2.0 to 1.0.0
    * formatjs_intl_locale bumped from 0.2.0 to 1.0.0
    * formatjs_intl_numberformat bumped from 0.2.0 to 0.2.1
    * formatjs_intl_listformat bumped from 0.2.0 to 1.0.0

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_durationformat_v0.1.0...formatjs_intl_durationformat_v0.2.0) (2026-10-30)


### Features

* **intl_durationformat:** add Rust Hermes duration formatting ([#7707](https://github.com/formatjs/formatjs/issues/7707)) ([c7e5f35](https://github.com/formatjs/formatjs/commit/c7e5f35922fd5018f3ad73f32df29b1d43d01076))


### Bug Fixes

* **@formatjs/intl-localematcher:** align best fit with ICU defaults ([#7745](https://github.com/formatjs/formatjs/issues/7745)) ([9898211](https://github.com/formatjs/formatjs/commit/98982117414e6e658a141e71f837a0142894673f))
* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 0.1.0 to 0.2.0
    * formatjs_intl_locale bumped from 0.1.0 to 0.2.0
    * formatjs_intl_numberformat bumped from 0.1.0 to 0.2.0
    * formatjs_intl_listformat bumped from 0.1.0 to 0.2.0
