# Changelog

## [0.2.5](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_v0.2.4...formatjs_intl_data_v0.2.5) (2026-12-12)


### Performance Improvements

* **intl_data_build:** pool locale payloads, singleton sub-maps, and cross-locale deltas ([#8398](https://github.com/formatjs/formatjs/issues/8398)) ([06475a4](https://github.com/formatjs/formatjs/commit/06475a446c0a7254fc3f8c731dfce6ae531ff42e))
* **intl_data,intl_data_build:** compress large compiled locale pool chunks with LZMA1 ([#8408](https://github.com/formatjs/formatjs/issues/8408)) ([c09b47b](https://github.com/formatjs/formatjs/commit/c09b47b58d9099aea0725aa3f5690cc1508c4bd7))
* **intl_data:** trim 8-locale Intl RSS with CompactStrMap, CompactMap, and lazy compact decimals ([#8416](https://github.com/formatjs/formatjs/issues/8416)) ([f27a108](https://github.com/formatjs/formatjs/commit/f27a108dbb4cd8fda493bf27f5a4479ac69a0e6d))
* **intl_datetimeformat:** compress compiled timezone table and chunk-compress DTF pool ([#8394](https://github.com/formatjs/formatjs/issues/8394)) ([cae27c1](https://github.com/formatjs/formatjs/commit/cae27c13f0e1aa9e3f4584b2205b2635c09e9fe7))

## [0.2.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_v0.2.3...formatjs_intl_data_v0.2.4) (2026-12-07)


### Performance Improvements

* **intl_collator:** compact tailoring arenas and lazy DateTimeFormat/intl_data loading ([#8377](https://github.com/formatjs/formatjs/issues/8377)) ([aa35c28](https://github.com/formatjs/formatjs/commit/aa35c28da99080a9a1017a321a8edd18e2928016))
* **intl_datetimeformat:** lazily decode calendars, tz names, intervals, and numbers ([#8387](https://github.com/formatjs/formatjs/issues/8387)) ([1de4daa](https://github.com/formatjs/formatjs/commit/1de4daa1ea2e8b9743f1a80c1cbff8cce42ba5d3))

## [0.2.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_v0.2.2...formatjs_intl_data_v0.2.3) (2026-12-05)


### Performance Improvements

* **intl_datetimeformat:** eliminate RawLocale double retention and lazy-load calendar providers ([#8340](https://github.com/formatjs/formatjs/issues/8340)) ([d396fe4](https://github.com/formatjs/formatjs/commit/d396fe489644d61f9fc6fe3c2f9d2c4aed8d932e))
* **intl_datetimeformat:** lazy-decode locale sections and zlib-compress static data ([#8343](https://github.com/formatjs/formatjs/issues/8343)) ([b56e502](https://github.com/formatjs/formatjs/commit/b56e502c8cc3a3e0433b9f74188cab5d448ab986))

## [0.2.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_v0.2.1...formatjs_intl_data_v0.2.2) (2026-12-03)


### Performance Improvements

* **intl_data:** compress compiled locale data with parent diffs and shared pool ([#8304](https://github.com/formatjs/formatjs/issues/8304)) ([54ab4e5](https://github.com/formatjs/formatjs/commit/54ab4e568eaa536ea1f626e956f8354f8ae7fc5e))

## [0.2.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_v0.2.0...formatjs_intl_data_v0.2.1) (2026-11-26)


### Bug Fixes

* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))
* **deps:** preserve private-use subtags in Intl locale resolution ([#8220](https://github.com/formatjs/formatjs/issues/8220)) ([3042290](https://github.com/formatjs/formatjs/commit/3042290edda51c55abde90e14eb5f2d8bd5bf545))

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_v0.1.0...formatjs_intl_data_v0.2.0) (2026-10-30)


### Features

* **intl_pluralrules:** port Intl.PluralRules to Rust with Hermes integration ([#7691](https://github.com/formatjs/formatjs/issues/7691)) ([ef5451f](https://github.com/formatjs/formatjs/commit/ef5451fd646969e8b8b10464fd151d8b6c6cbd85))


### Bug Fixes

* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))
