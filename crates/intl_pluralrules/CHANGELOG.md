# Changelog

## [0.3.6](https://github.com/formatjs/formatjs/compare/formatjs_intl_pluralrules_v0.3.5...formatjs_intl_pluralrules_v0.3.6) (2026-12-29)


### Bug Fixes

* **@formatjs/intl-pluralrules:** round compact values before plural selection ([#8620](https://github.com/formatjs/formatjs/issues/8620)) ([0ced968](https://github.com/formatjs/formatjs/commit/0ced968ca76f3f0ccacabc046c9e94331bd3e042))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.1.0 to 1.1.1

## [0.3.5](https://github.com/formatjs/formatjs/compare/formatjs_intl_pluralrules_v0.3.4...formatjs_intl_pluralrules_v0.3.5) (2026-12-12)


### Performance Improvements

* **intl_data:** trim 8-locale Intl RSS with CompactStrMap, CompactMap, and lazy compact decimals ([#8416](https://github.com/formatjs/formatjs/issues/8416)) ([f27a108](https://github.com/formatjs/formatjs/commit/f27a108dbb4cd8fda493bf27f5a4479ac69a0e6d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.4 to 0.2.5
    * formatjs_intl_locale bumped from 1.0.2 to 1.1.0

## [0.3.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_pluralrules_v0.3.3...formatjs_intl_pluralrules_v0.3.4) (2026-12-07)


### Performance Improvements

* **intl_hermes:** eliminate runtime JS eval and lazily initialize compiled registries at startup ([#8379](https://github.com/formatjs/formatjs/issues/8379)) ([bdb0704](https://github.com/formatjs/formatjs/commit/bdb070490ab6f243b9a0ff28c8f01140ade92102))
* **intl_hermes:** typed C ABI constructors and packed JSI parts for remaining Intl bridges ([#8366](https://github.com/formatjs/formatjs/issues/8366)) ([00d6dcf](https://github.com/formatjs/formatjs/commit/00d6dcf324febcf8011d97d7b228ba965af785d4))
* **intl_hermes:** typed C ABI resolvedOptions and supportedLocalesOf for 4 Intl bridges ([#8371](https://github.com/formatjs/formatjs/issues/8371)) ([5e2916f](https://github.com/formatjs/formatjs/commit/5e2916f7063c9380a04f3462a3dd5b5f039fdf8d))
* **intl_hermes:** typed C ABI resolvedOptions, supportedLocalesOf, and NumberFormat formatRange ([#8368](https://github.com/formatjs/formatjs/issues/8368)) ([f3df17f](https://github.com/formatjs/formatjs/commit/f3df17fd3defe4829bcb668dc59fbaa610c35bcd))
* **intl_numberformat:** share compiled locale caches across Intl registries ([#8384](https://github.com/formatjs/formatjs/issues/8384)) ([1c76b74](https://github.com/formatjs/formatjs/commit/1c76b7443a3960fa486c05c46b6b7583c4c082a6))
* **intl_numberformat:** typed C ABI constructor and packed JSI formatToParts ([#8364](https://github.com/formatjs/formatjs/issues/8364)) ([821e0e4](https://github.com/formatjs/formatjs/commit/821e0e452fbe2ec26ba2fc0a7514408ee65d600b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.3 to 0.2.4
    * formatjs_intl_locale bumped from 1.0.1 to 1.0.2

## [0.3.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_pluralrules_v0.3.2...formatjs_intl_pluralrules_v0.3.3) (2026-12-05)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.2 to 0.2.3

## [0.3.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_pluralrules_v0.3.1...formatjs_intl_pluralrules_v0.3.2) (2026-12-03)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.1 to 0.2.2

## [0.3.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_pluralrules_v0.3.0...formatjs_intl_pluralrules_v0.3.1) (2026-11-26)


### Bug Fixes

* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))
* **deps:** normalize Intl locale data keys without Unicode options ([#8222](https://github.com/formatjs/formatjs/issues/8222)) ([fcadd8e](https://github.com/formatjs/formatjs/commit/fcadd8e27906e570008627baf28ccb6084150a2e))
* **deps:** preserve private-use subtags in Intl locale resolution ([#8220](https://github.com/formatjs/formatjs/issues/8220)) ([3042290](https://github.com/formatjs/formatjs/commit/3042290edda51c55abde90e14eb5f2d8bd5bf545))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.0 to 0.2.1
    * formatjs_intl_locale bumped from 1.0.0 to 1.0.1

## [0.3.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_pluralrules_v0.2.1...formatjs_intl_pluralrules_v0.3.0) (2026-11-17)


### Features

* **@formatjs/intl-numberformat:** keep trailing zeros ([#7934](https://github.com/formatjs/formatjs/issues/7934)) ([70a4b89](https://github.com/formatjs/formatjs/commit/70a4b89d0fdf8a67d23bed1d4e12010292343d29))

## [0.2.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_pluralrules_v0.2.0...formatjs_intl_pluralrules_v0.2.1) (2026-10-31)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 0.2.0 to 1.0.0
    * formatjs_intl_locale bumped from 0.2.0 to 1.0.0

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_pluralrules_v0.1.0...formatjs_intl_pluralrules_v0.2.0) (2026-10-30)


### Features

* **intl_datetimeformat:** port DateTimeFormat to Rust and Hermes ([#7698](https://github.com/formatjs/formatjs/issues/7698)) ([270aa61](https://github.com/formatjs/formatjs/commit/270aa61c835bfc96499843345242710508952777))
* **intl_numberformat:** port NumberFormat to Rust and Hermes ([#7696](https://github.com/formatjs/formatjs/issues/7696)) ([9951dec](https://github.com/formatjs/formatjs/commit/9951dec91f7e153fd87e21ed20217d9b8eb805ee))
* **intl_pluralrules:** port Intl.PluralRules to Rust with Hermes integration ([#7691](https://github.com/formatjs/formatjs/issues/7691)) ([ef5451f](https://github.com/formatjs/formatjs/commit/ef5451fd646969e8b8b10464fd151d8b6c6cbd85))


### Bug Fixes

* **intl_locale:** prefer likely script for locale aliases ([#7744](https://github.com/formatjs/formatjs/issues/7744)) ([f6103eb](https://github.com/formatjs/formatjs/commit/f6103eb58f802295a1a14d779ae415bff25b5f64))
* **intl_pluralrules:** keep Chinese rules and cross-check ICU4C/J/X ([#7756](https://github.com/formatjs/formatjs/issues/7756)) ([2b28e39](https://github.com/formatjs/formatjs/commit/2b28e39b9e53b2b673977ae2b9d3586287fe977d))
* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Performance Improvements

* **intl_locale:** retain prepared matchers in native registries ([#7768](https://github.com/formatjs/formatjs/issues/7768)) ([a395be7](https://github.com/formatjs/formatjs/commit/a395be797f2c05387045451e4e3b7420abf4b929))
* **intl_pluralrules:** pass range inputs without JSON ([#7777](https://github.com/formatjs/formatjs/issues/7777)) ([cf80587](https://github.com/formatjs/formatjs/commit/cf805872b1b588d2bd20bb65ffee83c1cda3a47a))
* **intl_pluralrules:** retain already formatted decimal text ([#7791](https://github.com/formatjs/formatjs/issues/7791)) ([34257e6](https://github.com/formatjs/formatjs/commit/34257e63b87775549aa82ed2d2c41e04f25dd161))
* **intl_pluralrules:** reuse canonical decimal text ([#7778](https://github.com/formatjs/formatjs/issues/7778)) ([9892a41](https://github.com/formatjs/formatjs/commit/9892a4109c68270fd4017be55cfad25ba1ff6adb))
* **intl_pluralrules:** select without JSON bridge ([#7736](https://github.com/formatjs/formatjs/issues/7736)) ([efaa2e2](https://github.com/formatjs/formatjs/commit/efaa2e251f521a12ecf465b5d222147d3fb1b15e))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.1.0 to 0.2.0
    * formatjs_intl_getcanonicallocales bumped from 0.1.0 to 0.2.0
    * formatjs_intl_locale bumped from 0.1.0 to 0.2.0
