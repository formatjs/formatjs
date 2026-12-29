# Changelog

## [0.2.8](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_build_v0.2.7...formatjs_intl_data_build_v0.2.8) (2026-12-29)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.1.0 to 1.1.1

## [0.2.7](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_build_v0.2.6...formatjs_intl_data_build_v0.2.7) (2026-12-12)


### Performance Improvements

* **intl_collator,intl_segmenter,intl_data_build:** compress collation, cjdict, and pool data ([#8412](https://github.com/formatjs/formatjs/issues/8412)) ([b58e43a](https://github.com/formatjs/formatjs/commit/b58e43a19296147bb1ba2647a5eabd7c1100f369))
* **intl_data_build:** pool locale payloads, singleton sub-maps, and cross-locale deltas ([#8398](https://github.com/formatjs/formatjs/issues/8398)) ([06475a4](https://github.com/formatjs/formatjs/commit/06475a446c0a7254fc3f8c731dfce6ae531ff42e))
* **intl_data,intl_data_build:** compress large compiled locale pool chunks with LZMA1 ([#8408](https://github.com/formatjs/formatjs/issues/8408)) ([c09b47b](https://github.com/formatjs/formatjs/commit/c09b47b58d9099aea0725aa3f5690cc1508c4bd7))
* **intl_datetimeformat,intl_data_build:** factor compiled formats, dedup numbers, compress tz ([#8426](https://github.com/formatjs/formatjs/issues/8426)) ([d191fe2](https://github.com/formatjs/formatjs/commit/d191fe27692d88f1442982f2590b66fd97f480cd))
* **intl_datetimeformat:** compress compiled timezone table and chunk-compress DTF pool ([#8394](https://github.com/formatjs/formatjs/issues/8394)) ([cae27c1](https://github.com/formatjs/formatjs/commit/cae27c13f0e1aa9e3f4584b2205b2635c09e9fe7))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.0.2 to 1.1.0
    * formatjs_intl_getcanonicallocales bumped from 1.0.1 to 1.0.2
    * formatjs_intl_data bumped from 0.2.4 to 0.2.5

## [0.2.6](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_build_v0.2.5...formatjs_intl_data_build_v0.2.6) (2026-12-07)


### Performance Improvements

* **intl_data_build:** shrink compiled packs, calendar/collator binaries, and PIC tables ([#8388](https://github.com/formatjs/formatjs/issues/8388)) ([4d1c5c6](https://github.com/formatjs/formatjs/commit/4d1c5c687d0f2e174d621ca524bd54d61945dc55))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.0.1 to 1.0.2
    * formatjs_intl_data bumped from 0.2.3 to 0.2.4

## [0.2.5](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_build_v0.2.4...formatjs_intl_data_build_v0.2.5) (2026-12-05)


### Performance Improvements

* **intl_datetimeformat:** lazy-decode locale sections and zlib-compress static data ([#8343](https://github.com/formatjs/formatjs/issues/8343)) ([b56e502](https://github.com/formatjs/formatjs/commit/b56e502c8cc3a3e0433b9f74188cab5d448ab986))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.2 to 0.2.3

## [0.2.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_build_v0.2.3...formatjs_intl_data_build_v0.2.4) (2026-12-03)


### Performance Improvements

* **intl_data_build:** reduce peak memory when compiling locale data ([#8324](https://github.com/formatjs/formatjs/issues/8324)) ([c5d12fe](https://github.com/formatjs/formatjs/commit/c5d12fee67d6bfdb9172f06788fe2737ee2d625e))

## [0.2.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_build_v0.2.2...formatjs_intl_data_build_v0.2.3) (2026-12-03)


### Performance Improvements

* **intl_data:** compress compiled locale data with parent diffs and shared pool ([#8304](https://github.com/formatjs/formatjs/issues/8304)) ([54ab4e5](https://github.com/formatjs/formatjs/commit/54ab4e568eaa536ea1f626e956f8354f8ae7fc5e))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.1 to 0.2.2

## [0.2.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_build_v0.2.1...formatjs_intl_data_build_v0.2.2) (2026-11-26)


### Bug Fixes

* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.0.0 to 1.0.1
    * formatjs_intl_getcanonicallocales bumped from 1.0.0 to 1.0.1
    * formatjs_intl_data bumped from 0.2.0 to 0.2.1

## [0.2.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_build_v0.2.0...formatjs_intl_data_build_v0.2.1) (2026-10-31)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 0.2.0 to 1.0.0
    * formatjs_intl_getcanonicallocales bumped from 0.2.0 to 1.0.0

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_data_build_v0.1.0...formatjs_intl_data_build_v0.2.0) (2026-10-30)


### Features

* **intl_pluralrules:** port Intl.PluralRules to Rust with Hermes integration ([#7691](https://github.com/formatjs/formatjs/issues/7691)) ([ef5451f](https://github.com/formatjs/formatjs/commit/ef5451fd646969e8b8b10464fd151d8b6c6cbd85))


### Bug Fixes

* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 0.1.0 to 0.2.0
    * formatjs_intl_getcanonicallocales bumped from 0.1.0 to 0.2.0
    * formatjs_intl_data bumped from 0.1.0 to 0.2.0
