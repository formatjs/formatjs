# Changelog

## [0.2.9](https://github.com/formatjs/formatjs/compare/formatjs_intl_relativetimeformat_v0.2.8...formatjs_intl_relativetimeformat_v0.2.9) (2027-01-02)


### Bug Fixes

* **intl_segmenter,intl_relativetimeformat:** declare the Cargo dependencies used by published crates ([#8709](https://github.com/formatjs/formatjs/issues/8709)) ([9f53b4a](https://github.com/formatjs/formatjs/commit/9f53b4a59b8054284a41557eeb44b83ae1132c47))

## [0.2.8](https://github.com/formatjs/formatjs/compare/formatjs_intl_relativetimeformat_v0.2.7...formatjs_intl_relativetimeformat_v0.2.8) (2026-12-29)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.1.0 to 1.1.1
    * formatjs_intl_numberformat bumped from 0.3.5 to 0.3.6
    * formatjs_intl_pluralrules bumped from 0.3.5 to 0.3.6

## [0.2.7](https://github.com/formatjs/formatjs/compare/formatjs_intl_relativetimeformat_v0.2.6...formatjs_intl_relativetimeformat_v0.2.7) (2026-12-12)


### Performance Improvements

* **intl_collator,intl_numberformat:** cut 8-locale all-Intl RSS by 53% via lazy compiled data and compact Collator tables ([#8392](https://github.com/formatjs/formatjs/issues/8392)) ([007cd10](https://github.com/formatjs/formatjs/commit/007cd10dd7fae80688ecd6375abdf58df9642c4b))
* **intl_data:** trim 8-locale Intl RSS with CompactStrMap, CompactMap, and lazy compact decimals ([#8416](https://github.com/formatjs/formatjs/issues/8416)) ([f27a108](https://github.com/formatjs/formatjs/commit/f27a108dbb4cd8fda493bf27f5a4479ac69a0e6d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.4 to 0.2.5
    * formatjs_intl_getcanonicallocales bumped from 1.0.1 to 1.0.2
    * formatjs_intl_locale bumped from 1.0.2 to 1.1.0
    * formatjs_intl_numberformat bumped from 0.3.4 to 0.3.5
    * formatjs_intl_pluralrules bumped from 0.3.4 to 0.3.5

## [0.2.6](https://github.com/formatjs/formatjs/compare/formatjs_intl_relativetimeformat_v0.2.5...formatjs_intl_relativetimeformat_v0.2.6) (2026-12-07)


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
    * formatjs_intl_numberformat bumped from 0.3.3 to 0.3.4
    * formatjs_intl_pluralrules bumped from 0.3.3 to 0.3.4

## [0.2.5](https://github.com/formatjs/formatjs/compare/formatjs_intl_relativetimeformat_v0.2.4...formatjs_intl_relativetimeformat_v0.2.5) (2026-12-05)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.2 to 0.2.3
    * formatjs_intl_numberformat bumped from 0.3.2 to 0.3.3
    * formatjs_intl_pluralrules bumped from 0.3.2 to 0.3.3

## [0.2.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_relativetimeformat_v0.2.3...formatjs_intl_relativetimeformat_v0.2.4) (2026-12-03)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.1 to 0.2.2
    * formatjs_intl_numberformat bumped from 0.3.1 to 0.3.2
    * formatjs_intl_pluralrules bumped from 0.3.1 to 0.3.2

## [0.2.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_relativetimeformat_v0.2.2...formatjs_intl_relativetimeformat_v0.2.3) (2026-11-26)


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
    * formatjs_intl_numberformat bumped from 0.3.0 to 0.3.1
    * formatjs_intl_pluralrules bumped from 0.3.0 to 0.3.1

## [0.2.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_relativetimeformat_v0.2.1...formatjs_intl_relativetimeformat_v0.2.2) (2026-11-17)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_numberformat bumped from 0.2.1 to 0.3.0
    * formatjs_intl_pluralrules bumped from 0.2.1 to 0.3.0

## [0.2.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_relativetimeformat_v0.2.0...formatjs_intl_relativetimeformat_v0.2.1) (2026-10-31)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 0.2.0 to 1.0.0
    * formatjs_intl_locale bumped from 0.2.0 to 1.0.0
    * formatjs_intl_numberformat bumped from 0.2.0 to 0.2.1
    * formatjs_intl_pluralrules bumped from 0.2.0 to 0.2.1

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_relativetimeformat_v0.1.0...formatjs_intl_relativetimeformat_v0.2.0) (2026-10-30)


### Features

* **intl_datetimeformat:** port DateTimeFormat to Rust and Hermes ([#7698](https://github.com/formatjs/formatjs/issues/7698)) ([270aa61](https://github.com/formatjs/formatjs/commit/270aa61c835bfc96499843345242710508952777))
* **intl_relativetimeformat:** port RelativeTimeFormat to Rust and Hermes ([#7697](https://github.com/formatjs/formatjs/issues/7697)) ([e777afa](https://github.com/formatjs/formatjs/commit/e777afa74ebfb7062b953dee8a05698314a51b31))


### Bug Fixes

* **@formatjs/intl-localematcher:** align best fit with ICU defaults ([#7745](https://github.com/formatjs/formatjs/issues/7745)) ([9898211](https://github.com/formatjs/formatjs/commit/98982117414e6e658a141e71f837a0142894673f))
* **intl_locale:** prefer likely script for locale aliases ([#7744](https://github.com/formatjs/formatjs/issues/7744)) ([f6103eb](https://github.com/formatjs/formatjs/commit/f6103eb58f802295a1a14d779ae415bff25b5f64))
* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Performance Improvements

* **intl_locale:** retain prepared matchers in native registries ([#7768](https://github.com/formatjs/formatjs/issues/7768)) ([a395be7](https://github.com/formatjs/formatjs/commit/a395be797f2c05387045451e4e3b7420abf4b929))
* **intl_relativetimeformat:** pass numbers directly from Hermes ([#7786](https://github.com/formatjs/formatjs/issues/7786)) ([448bef3](https://github.com/formatjs/formatjs/commit/448bef30b57f57c41fcddcd81ebd60cdfa5f8f9f))
* **intl_relativetimeformat:** pass parts inputs without JSON ([#7776](https://github.com/formatjs/formatjs/issues/7776)) ([c91f0fc](https://github.com/formatjs/formatjs/commit/c91f0fc4a73809bf47a2a73fcdab5dd42bf484eb))
* **intl_relativetimeformat:** render strings through borrowed number pieces ([#7785](https://github.com/formatjs/formatjs/issues/7785)) ([fa48b30](https://github.com/formatjs/formatjs/commit/fa48b30e2f1a4faf8c67d128cc9b73021aacae07))
* **intl_relativetimeformat:** reuse decimal text buffers ([#7790](https://github.com/formatjs/formatjs/issues/7790)) ([776107a](https://github.com/formatjs/formatjs/commit/776107a1815358fd8e4e8cff270ac35f11f2467e))
* **intl_relativetimeformat:** reuse immutable number plans ([#7771](https://github.com/formatjs/formatjs/issues/7771)) ([1a778f1](https://github.com/formatjs/formatjs/commit/1a778f120c0bf2cfa2573ef7784d04cb9c84e11d))
* **intl_relativetimeformat:** reuse number part buffers ([#7775](https://github.com/formatjs/formatjs/issues/7775)) ([254ef50](https://github.com/formatjs/formatjs/commit/254ef505cd30647fb97104a92e018f21b33d0d5e))
* **intl_relativetimeformat:** share numeric rounding ([#7739](https://github.com/formatjs/formatjs/issues/7739)) ([b81a827](https://github.com/formatjs/formatjs/commit/b81a8275d6554d474b44a44df28f4d25abc25973))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.1.0 to 0.2.0
    * formatjs_intl_getcanonicallocales bumped from 0.1.0 to 0.2.0
    * formatjs_intl_locale bumped from 0.1.0 to 0.2.0
    * formatjs_intl_numberformat bumped from 0.1.0 to 0.2.0
    * formatjs_intl_pluralrules bumped from 0.1.0 to 0.2.0
