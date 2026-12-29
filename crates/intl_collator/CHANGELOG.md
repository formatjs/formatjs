# Changelog

## [0.2.7](https://github.com/formatjs/formatjs/compare/formatjs_intl_collator_v0.2.6...formatjs_intl_collator_v0.2.7) (2026-12-29)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.1.0 to 1.1.1

## [0.2.6](https://github.com/formatjs/formatjs/compare/formatjs_intl_collator_v0.2.5...formatjs_intl_collator_v0.2.6) (2026-12-12)


### Performance Improvements

* **intl_collator,intl_durationformat,intl_listformat:** optimize Collator and DurationFormat hot paths ([#8430](https://github.com/formatjs/formatjs/issues/8430)) ([6520942](https://github.com/formatjs/formatjs/commit/6520942d6711501227e698348de19c91ae302f06))
* **intl_collator,intl_numberformat:** cut 8-locale all-Intl RSS by 53% via lazy compiled data and compact Collator tables ([#8392](https://github.com/formatjs/formatjs/issues/8392)) ([007cd10](https://github.com/formatjs/formatjs/commit/007cd10dd7fae80688ecd6375abdf58df9642c4b))
* **intl_collator,intl_segmenter,intl_data_build:** compress collation, cjdict, and pool data ([#8412](https://github.com/formatjs/formatjs/issues/8412)) ([b58e43a](https://github.com/formatjs/formatjs/commit/b58e43a19296147bb1ba2647a5eabd7c1100f369))
* **intl_datetimeformat,intl_collator,intl_durationformat,intl_segmenter:** cut 8-locale compiled RSS by 4.3 MiB (-25% delta) ([#8400](https://github.com/formatjs/formatjs/issues/8400)) ([1caa651](https://github.com/formatjs/formatjs/commit/1caa65181c2786c64a68c1d6e666d651eacdb6c9))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.4 to 0.2.5
    * formatjs_intl_getcanonicallocales bumped from 1.0.1 to 1.0.2
    * formatjs_intl_locale bumped from 1.0.2 to 1.1.0

## [0.2.5](https://github.com/formatjs/formatjs/compare/formatjs_intl_collator_v0.2.4...formatjs_intl_collator_v0.2.5) (2026-12-07)


### Performance Improvements

* **intl_collator:** compact binary collation data and lazy tailoring loading ([#8362](https://github.com/formatjs/formatjs/issues/8362)) ([2d416ed](https://github.com/formatjs/formatjs/commit/2d416ed7643df12a819c95277e7592ccce683df4))
* **intl_collator:** compact tailoring arenas and lazy DateTimeFormat/intl_data loading ([#8377](https://github.com/formatjs/formatjs/issues/8377)) ([aa35c28](https://github.com/formatjs/formatjs/commit/aa35c28da99080a9a1017a321a8edd18e2928016))
* **intl_data_build:** shrink compiled packs, calendar/collator binaries, and PIC tables ([#8388](https://github.com/formatjs/formatjs/issues/8388)) ([4d1c5c6](https://github.com/formatjs/formatjs/commit/4d1c5c687d0f2e174d621ca524bd54d61945dc55))
* **intl_hermes:** typed C ABI and packed JSI boundary for Collator, Segmenter, DurationFormat, Locale ([#8367](https://github.com/formatjs/formatjs/issues/8367)) ([6bc0a07](https://github.com/formatjs/formatjs/commit/6bc0a07236f9be266e52fbe9c5d0abe55f8c0d66))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.0.1 to 1.0.2

## [0.2.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_collator_v0.2.3...formatjs_intl_collator_v0.2.4) (2026-12-05)


### Performance Improvements

* **intl_datetimeformat:** lazy-decode locale sections and zlib-compress static data ([#8343](https://github.com/formatjs/formatjs/issues/8343)) ([b56e502](https://github.com/formatjs/formatjs/commit/b56e502c8cc3a3e0433b9f74188cab5d448ab986))

## [0.2.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_collator_v0.2.2...formatjs_intl_collator_v0.2.3) (2026-11-26)


### Bug Fixes

* **@formatjs/intl-collator:** use resolved locale option defaults ([#8223](https://github.com/formatjs/formatjs/issues/8223)) ([2a6c029](https://github.com/formatjs/formatjs/commit/2a6c029d79081a44a2bf9f36dffcfd5d2a5f02ea))
* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))
* **deps:** preserve private-use subtags in Intl locale resolution ([#8220](https://github.com/formatjs/formatjs/issues/8220)) ([3042290](https://github.com/formatjs/formatjs/commit/3042290edda51c55abde90e14eb5f2d8bd5bf545))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 1.0.0 to 1.0.1
    * formatjs_intl_locale bumped from 1.0.0 to 1.0.1

## [0.2.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_collator_v0.2.1...formatjs_intl_collator_v0.2.2) (2026-10-31)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 0.2.0 to 1.0.0
    * formatjs_intl_locale bumped from 0.2.0 to 1.0.0

## [0.2.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_collator_v0.2.0...formatjs_intl_collator_v0.2.1) (2026-10-30)


### Performance Improvements

* **intl_collator:** compare borrowed UTF-16 without JSON ([c41b617](https://github.com/formatjs/formatjs/commit/c41b6171e12e91904a32536c941c43e22f6dfe14))

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_collator_v0.1.0...formatjs_intl_collator_v0.2.0) (2026-10-30)


### Features

* **intl_collator:** add Rust Hermes Collator extension ([#7695](https://github.com/formatjs/formatjs/issues/7695)) ([d51402b](https://github.com/formatjs/formatjs/commit/d51402bcd5108550a3b6533a7d89bfdcd322b62a))


### Bug Fixes

* **@formatjs/intl-localematcher:** align best fit with ICU defaults ([#7745](https://github.com/formatjs/formatjs/issues/7745)) ([9898211](https://github.com/formatjs/formatjs/commit/98982117414e6e658a141e71f837a0142894673f))
* **intl_collator:** inherit root collation types and ordering rules ([#7766](https://github.com/formatjs/formatjs/issues/7766)) ([86cbca8](https://github.com/formatjs/formatjs/commit/86cbca8c58492f3018d442dca50f3ab302eb4c52))
* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 0.1.0 to 0.2.0
    * formatjs_intl_locale bumped from 0.1.0 to 0.2.0
