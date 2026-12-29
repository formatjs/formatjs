# Changelog

## [0.2.8](https://github.com/formatjs/formatjs/compare/formatjs_intl_displaynames_v0.2.7...formatjs_intl_displaynames_v0.2.8) (2026-12-29)


### Bug Fixes

* **@formatjs/intl-displaynames:** use short names when narrow ones are missing ([#8585](https://github.com/formatjs/formatjs/issues/8585)) ([5727cb6](https://github.com/formatjs/formatjs/commit/5727cb6a9327970b4a86d3691ecad6f2c2bc98f7))
* close skeleton and display name gaps found by ICU oracles ([#8606](https://github.com/formatjs/formatjs/issues/8606)) ([2574447](https://github.com/formatjs/formatjs/commit/25744475ef4e5bced15bfc737eade04498c331bb))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.1.0 to 1.1.1

## [0.2.7](https://github.com/formatjs/formatjs/compare/formatjs_intl_displaynames_v0.2.6...formatjs_intl_displaynames_v0.2.7) (2026-12-12)


### Performance Improvements

* **intl_collator,intl_numberformat:** cut 8-locale all-Intl RSS by 53% via lazy compiled data and compact Collator tables ([#8392](https://github.com/formatjs/formatjs/issues/8392)) ([007cd10](https://github.com/formatjs/formatjs/commit/007cd10dd7fae80688ecd6375abdf58df9642c4b))
* **intl_data:** trim 8-locale Intl RSS with CompactStrMap, CompactMap, and lazy compact decimals ([#8416](https://github.com/formatjs/formatjs/issues/8416)) ([f27a108](https://github.com/formatjs/formatjs/commit/f27a108dbb4cd8fda493bf27f5a4479ac69a0e6d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.4 to 0.2.5
    * formatjs_intl_getcanonicallocales bumped from 1.0.1 to 1.0.2
    * formatjs_intl_locale bumped from 1.0.2 to 1.1.0

## [0.2.6](https://github.com/formatjs/formatjs/compare/formatjs_intl_displaynames_v0.2.5...formatjs_intl_displaynames_v0.2.6) (2026-12-07)


### Performance Improvements

* **intl_hermes:** eliminate runtime JS eval and lazily initialize compiled registries at startup ([#8379](https://github.com/formatjs/formatjs/issues/8379)) ([bdb0704](https://github.com/formatjs/formatjs/commit/bdb070490ab6f243b9a0ff28c8f01140ade92102))
* **intl_hermes:** typed C ABI constructors and packed JSI parts for remaining Intl bridges ([#8366](https://github.com/formatjs/formatjs/issues/8366)) ([00d6dcf](https://github.com/formatjs/formatjs/commit/00d6dcf324febcf8011d97d7b228ba965af785d4))
* **intl_hermes:** typed C ABI resolvedOptions and supportedLocalesOf for 4 Intl bridges ([#8371](https://github.com/formatjs/formatjs/issues/8371)) ([5e2916f](https://github.com/formatjs/formatjs/commit/5e2916f7063c9380a04f3462a3dd5b5f039fdf8d))
* **intl_numberformat:** share compiled locale caches across Intl registries ([#8384](https://github.com/formatjs/formatjs/issues/8384)) ([1c76b74](https://github.com/formatjs/formatjs/commit/1c76b7443a3960fa486c05c46b6b7583c4c082a6))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.3 to 0.2.4
    * formatjs_intl_locale bumped from 1.0.1 to 1.0.2

## [0.2.5](https://github.com/formatjs/formatjs/compare/formatjs_intl_displaynames_v0.2.4...formatjs_intl_displaynames_v0.2.5) (2026-12-05)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.2 to 0.2.3

## [0.2.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_displaynames_v0.2.3...formatjs_intl_displaynames_v0.2.4) (2026-12-03)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.1 to 0.2.2

## [0.2.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_displaynames_v0.2.2...formatjs_intl_displaynames_v0.2.3) (2026-11-26)


### Bug Fixes

* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))
* **deps:** normalize Intl locale data keys without Unicode options ([#8222](https://github.com/formatjs/formatjs/issues/8222)) ([fcadd8e](https://github.com/formatjs/formatjs/commit/fcadd8e27906e570008627baf28ccb6084150a2e))
* **deps:** preserve private-use subtags in Intl locale resolution ([#8220](https://github.com/formatjs/formatjs/issues/8220)) ([3042290](https://github.com/formatjs/formatjs/commit/3042290edda51c55abde90e14eb5f2d8bd5bf545))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.0 to 0.2.1
    * formatjs_intl_getcanonicallocales bumped from 1.0.0 to 1.0.1
    * formatjs_intl_locale bumped from 1.0.0 to 1.0.1

## [0.2.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_displaynames_v0.2.1...formatjs_intl_displaynames_v0.2.2) (2026-11-08)


### Bug Fixes

* **@formatjs/intl-displaynames:** compose language script names ([#7895](https://github.com/formatjs/formatjs/issues/7895)) ([507fe27](https://github.com/formatjs/formatjs/commit/507fe27c3f328482664ffd20454bc6083d3be40f))

## [0.2.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_displaynames_v0.2.0...formatjs_intl_displaynames_v0.2.1) (2026-10-31)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 0.2.0 to 1.0.0
    * formatjs_intl_locale bumped from 0.2.0 to 1.0.0

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_displaynames_v0.1.0...formatjs_intl_displaynames_v0.2.0) (2026-10-30)


### Features

* **intl_datetimeformat:** port DateTimeFormat to Rust and Hermes ([#7698](https://github.com/formatjs/formatjs/issues/7698)) ([270aa61](https://github.com/formatjs/formatjs/commit/270aa61c835bfc96499843345242710508952777))
* **intl_displaynames:** port Intl.DisplayNames to Rust with Hermes integration ([#7693](https://github.com/formatjs/formatjs/issues/7693)) ([517f0c2](https://github.com/formatjs/formatjs/commit/517f0c247c9ef4973c4d41f7ae46ae6f3e49bf31))


### Bug Fixes

* **intl_locale:** prefer likely script for locale aliases ([#7744](https://github.com/formatjs/formatjs/issues/7744)) ([f6103eb](https://github.com/formatjs/formatjs/commit/f6103eb58f802295a1a14d779ae415bff25b5f64))
* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Performance Improvements

* **intl_locale:** retain prepared matchers in native registries ([#7768](https://github.com/formatjs/formatjs/issues/7768)) ([a395be7](https://github.com/formatjs/formatjs/commit/a395be797f2c05387045451e4e3b7420abf4b929))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.1.0 to 0.2.0
    * formatjs_intl_getcanonicallocales bumped from 0.1.0 to 0.2.0
    * formatjs_intl_locale bumped from 0.1.0 to 0.2.0
