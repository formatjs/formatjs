# Changelog

## [1.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_supportedvaluesof_v1.1.2...formatjs_intl_supportedvaluesof_v1.2.0) (2026-12-12)


### Features

* **@formatjs/intl-supportedvaluesof:** align timeZone enumeration with Dec 2026 ECMA-402 consensus ([#8439](https://github.com/formatjs/formatjs/issues/8439)) ([fd659a2](https://github.com/formatjs/formatjs/commit/fd659a23edb82caa2b08a9400ccb029d96aec9de))

## [1.1.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_supportedvaluesof_v1.1.1...formatjs_intl_supportedvaluesof_v1.1.2) (2026-12-07)


### Performance Improvements

* **intl_data_build:** shrink compiled packs, calendar/collator binaries, and PIC tables ([#8388](https://github.com/formatjs/formatjs/issues/8388)) ([4d1c5c6](https://github.com/formatjs/formatjs/commit/4d1c5c687d0f2e174d621ca524bd54d61945dc55))

## [1.1.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_supportedvaluesof_v1.1.0...formatjs_intl_supportedvaluesof_v1.1.1) (2026-11-26)


### Bug Fixes

* **@formatjs/intl-supportedvaluesof:** probe regional calendar support ([#8224](https://github.com/formatjs/formatjs/issues/8224)) ([42b5540](https://github.com/formatjs/formatjs/commit/42b5540ec1acde44fb200fac184f38ed4fb71234))
* **@formatjs/intl-supportedvaluesof:** retain required identifiers ([#8188](https://github.com/formatjs/formatjs/issues/8188)) ([2bc9e71](https://github.com/formatjs/formatjs/commit/2bc9e71c82795b85f313b07ce157acaef8254045))
* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))

## [1.1.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_supportedvaluesof_v1.0.0...formatjs_intl_supportedvaluesof_v1.1.0) (2026-11-17)


### Features

* **@formatjs/temporal:** add Temporal for TypeScript, Rust and Hermes ([#8016](https://github.com/formatjs/formatjs/issues/8016)) ([8d5f2a4](https://github.com/formatjs/formatjs/commit/8d5f2a4064cd0bb6e9310b9d91f4daf4f1399582))

## [1.0.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_supportedvaluesof_v0.2.0...formatjs_intl_supportedvaluesof_v1.0.0) (2026-10-31)


### ⚠ BREAKING CHANGES

* Locale-data exports follow CLDR 49: five locales added, 114 removed upstream.

### Features

* upgrade CLDR data to v49 ([#7827](https://github.com/formatjs/formatjs/issues/7827)) ([1618c29](https://github.com/formatjs/formatjs/commit/1618c29b7984ab04e56799284014e058e530b4bb))

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_supportedvaluesof_v0.1.0...formatjs_intl_supportedvaluesof_v0.2.0) (2026-10-30)


### Features

* **intl_supportedvaluesof:** add Rust polyfill and Hermes integration ([#7688](https://github.com/formatjs/formatjs/issues/7688)) ([193b196](https://github.com/formatjs/formatjs/commit/193b1961ab1935dc8ce7b618cfbbc9419bc471d8))


### Bug Fixes

* **intl_collator:** inherit root collation types and ordering rules ([#7766](https://github.com/formatjs/formatjs/issues/7766)) ([86cbca8](https://github.com/formatjs/formatjs/commit/86cbca8c58492f3018d442dca50f3ab302eb4c52))
* **intl_datetimeformat:** compile IANA zones for Hermes Test262 ([#7720](https://github.com/formatjs/formatjs/issues/7720)) ([7fc5699](https://github.com/formatjs/formatjs/commit/7fc5699f75795d88b4d5dd63bffd6aa172955b07))
* **intl_supportedvaluesof:** omit UTC aliases from time zones ([#7718](https://github.com/formatjs/formatjs/issues/7718)) ([cb6de07](https://github.com/formatjs/formatjs/commit/cb6de073e549113302ed78a0053b82d8d7600dee))
* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))
