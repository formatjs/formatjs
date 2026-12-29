# Changelog

## [0.3.6](https://github.com/formatjs/formatjs/compare/formatjs_intl_numberformat_v0.3.5...formatjs_intl_numberformat_v0.3.6) (2026-12-29)


### Bug Fixes

* **@formatjs/intl-numberformat:** keep Japanese compact patterns above 10^14 ([0b59b41](https://github.com/formatjs/formatjs/commit/0b59b41b9051c6aeea95a33bd0f5fac01533a907))
* **@formatjs/intl-numberformat:** select currency name patterns by plural ([#8603](https://github.com/formatjs/formatjs/issues/8603)) ([ea38052](https://github.com/formatjs/formatjs/commit/ea38052a3d4b107879ac19321ad512a3bb666dfc))
* **@formatjs/intl-numberformat:** use CLDR's exact pattern for compact 1 ([#8602](https://github.com/formatjs/formatjs/issues/8602)) ([f9a587f](https://github.com/formatjs/formatjs/commit/f9a587f41cc73b97ef5d90fd796b22b723f14b71))
* close skeleton and display name gaps found by ICU oracles ([#8606](https://github.com/formatjs/formatjs/issues/8606)) ([2574447](https://github.com/formatjs/formatjs/commit/25744475ef4e5bced15bfc737eade04498c331bb))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.1.0 to 1.1.1
    * formatjs_intl_pluralrules bumped from 0.3.5 to 0.3.6

## [0.3.5](https://github.com/formatjs/formatjs/compare/formatjs_intl_numberformat_v0.3.4...formatjs_intl_numberformat_v0.3.5) (2026-12-12)


### Performance Improvements

* **intl_collator,intl_numberformat:** cut 8-locale all-Intl RSS by 53% via lazy compiled data and compact Collator tables ([#8392](https://github.com/formatjs/formatjs/issues/8392)) ([007cd10](https://github.com/formatjs/formatjs/commit/007cd10dd7fae80688ecd6375abdf58df9642c4b))
* **intl_data:** trim 8-locale Intl RSS with CompactStrMap, CompactMap, and lazy compact decimals ([#8416](https://github.com/formatjs/formatjs/issues/8416)) ([f27a108](https://github.com/formatjs/formatjs/commit/f27a108dbb4cd8fda493bf27f5a4479ac69a0e6d))
* **intl_numberformat:** optimize NumberFormat constructor, format, and resolvedOptions on Hermes ([#8406](https://github.com/formatjs/formatjs/issues/8406)) ([6b6d34f](https://github.com/formatjs/formatjs/commit/6b6d34fcde8a8d6ae414a56295b21daeed0837e5))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.4 to 0.2.5
    * formatjs_intl_getcanonicallocales bumped from 1.0.1 to 1.0.2
    * formatjs_intl_locale bumped from 1.0.2 to 1.1.0
    * formatjs_intl_pluralrules bumped from 0.3.4 to 0.3.5

## [0.3.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_numberformat_v0.3.3...formatjs_intl_numberformat_v0.3.4) (2026-12-07)


### Performance Improvements

* **intl_datetimeformat,intl_numberformat:** eliminate warm-path allocations in format() ([#8380](https://github.com/formatjs/formatjs/issues/8380)) ([5ec14a0](https://github.com/formatjs/formatjs/commit/5ec14a0895af4a9da5850d8b9005f2031663f74f))
* **intl_hermes:** eliminate runtime JS eval and lazily initialize compiled registries at startup ([#8379](https://github.com/formatjs/formatjs/issues/8379)) ([bdb0704](https://github.com/formatjs/formatjs/commit/bdb070490ab6f243b9a0ff28c8f01140ade92102))
* **intl_hermes:** typed C ABI resolvedOptions, supportedLocalesOf, and NumberFormat formatRange ([#8368](https://github.com/formatjs/formatjs/issues/8368)) ([f3df17f](https://github.com/formatjs/formatjs/commit/f3df17fd3defe4829bcb668dc59fbaa610c35bcd))
* **intl_numberformat:** remove regex dependency from NumberFormat ([#8369](https://github.com/formatjs/formatjs/issues/8369)) ([864e715](https://github.com/formatjs/formatjs/commit/864e715d2b775cbff51b1656235fa81e154fadde))
* **intl_numberformat:** share compiled locale caches across Intl registries ([#8384](https://github.com/formatjs/formatjs/issues/8384)) ([1c76b74](https://github.com/formatjs/formatjs/commit/1c76b7443a3960fa486c05c46b6b7583c4c082a6))
* **intl_numberformat:** typed C ABI constructor and packed JSI formatToParts ([#8364](https://github.com/formatjs/formatjs/issues/8364)) ([821e0e4](https://github.com/formatjs/formatjs/commit/821e0e452fbe2ec26ba2fc0a7514408ee65d600b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.3 to 0.2.4
    * formatjs_intl_locale bumped from 1.0.1 to 1.0.2
    * formatjs_intl_pluralrules bumped from 0.3.3 to 0.3.4

## [0.3.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_numberformat_v0.3.2...formatjs_intl_numberformat_v0.3.3) (2026-12-05)


### Performance Improvements

* **intl_hermes:** direct numeric FFI fast paths and prototype formatter caches ([#8341](https://github.com/formatjs/formatjs/issues/8341)) ([5d0b2d4](https://github.com/formatjs/formatjs/commit/5d0b2d48351414ebd4cc84ccb7ac4e1e0b007e90))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.2 to 0.2.3
    * formatjs_intl_pluralrules bumped from 0.3.2 to 0.3.3

## [0.3.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_numberformat_v0.3.1...formatjs_intl_numberformat_v0.3.2) (2026-12-03)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.1 to 0.2.2
    * formatjs_intl_pluralrules bumped from 0.3.1 to 0.3.2

## [0.3.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_numberformat_v0.3.0...formatjs_intl_numberformat_v0.3.1) (2026-11-26)


### Bug Fixes

* **@formatjs/intl-numberformat:** respect Unicode range separator whitespace ([#8212](https://github.com/formatjs/formatjs/issues/8212)) ([3b23853](https://github.com/formatjs/formatjs/commit/3b23853a52ed0b27039ec5eb651dda71d077d11b))
* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))
* **deps:** normalize Intl locale data keys without Unicode options ([#8222](https://github.com/formatjs/formatjs/issues/8222)) ([fcadd8e](https://github.com/formatjs/formatjs/commit/fcadd8e27906e570008627baf28ccb6084150a2e))
* **deps:** preserve private-use subtags in Intl locale resolution ([#8220](https://github.com/formatjs/formatjs/issues/8220)) ([3042290](https://github.com/formatjs/formatjs/commit/3042290edda51c55abde90e14eb5f2d8bd5bf545))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.0 to 0.2.1
    * formatjs_intl_getcanonicallocales bumped from 1.0.0 to 1.0.1
    * formatjs_intl_locale bumped from 1.0.0 to 1.0.1
    * formatjs_intl_pluralrules bumped from 0.3.0 to 0.3.1

## [0.3.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_numberformat_v0.2.1...formatjs_intl_numberformat_v0.3.0) (2026-11-17)


### Features

* **@formatjs/intl-numberformat:** keep trailing zeros ([#7934](https://github.com/formatjs/formatjs/issues/7934)) ([70a4b89](https://github.com/formatjs/formatjs/commit/70a4b89d0fdf8a67d23bed1d4e12010292343d29))


### Bug Fixes

* **@formatjs/intl-numberformat:** preserve style and signs in compact notation ([#7940](https://github.com/formatjs/formatjs/issues/7940)) ([a904e24](https://github.com/formatjs/formatjs/commit/a904e2404aa186db1a3ccabd1e69cfc675fb457a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_pluralrules bumped from 0.2.1 to 0.3.0

## [0.2.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_numberformat_v0.2.0...formatjs_intl_numberformat_v0.2.1) (2026-10-31)


### Performance Improvements

* **@formatjs/intl-numberformat:** precompile shared number pattern plans ([#7834](https://github.com/formatjs/formatjs/issues/7834)) ([39e4ba7](https://github.com/formatjs/formatjs/commit/39e4ba7b3f03fd1b90e1d5b61a0f9f35736276aa))
* **@formatjs/intl-numberformat:** reuse exponent preview rounding ([#7836](https://github.com/formatjs/formatjs/issues/7836)) ([448a46b](https://github.com/formatjs/formatjs/commit/448a46b5c66d41455342e9c5ed211576d6642bc0))
* **@formatjs/intl-numberformat:** reuse matching data and add ICU audit ([#7832](https://github.com/formatjs/formatjs/issues/7832)) ([6e26b50](https://github.com/formatjs/formatjs/commit/6e26b50cb70b5d07c8b2c4e54f2e8bec3bd23bc7))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 0.2.0 to 1.0.0
    * formatjs_intl_locale bumped from 0.2.0 to 1.0.0
    * formatjs_intl_pluralrules bumped from 0.2.0 to 0.2.1

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_numberformat_v0.1.0...formatjs_intl_numberformat_v0.2.0) (2026-10-30)


### Features

* **intl_datetimeformat:** port DateTimeFormat to Rust and Hermes ([#7698](https://github.com/formatjs/formatjs/issues/7698)) ([270aa61](https://github.com/formatjs/formatjs/commit/270aa61c835bfc96499843345242710508952777))
* **intl_numberformat:** port NumberFormat to Rust and Hermes ([#7696](https://github.com/formatjs/formatjs/issues/7696)) ([9951dec](https://github.com/formatjs/formatjs/commit/9951dec91f7e153fd87e21ed20217d9b8eb805ee))


### Bug Fixes

* **@formatjs/intl-localematcher:** align best fit with ICU defaults ([#7745](https://github.com/formatjs/formatjs/issues/7745)) ([9898211](https://github.com/formatjs/formatjs/commit/98982117414e6e658a141e71f837a0142894673f))
* **@formatjs/intl-numberformat:** use latn compact currency patterns when a numbering system has none ([#7703](https://github.com/formatjs/formatjs/issues/7703)) ([dd0f9fe](https://github.com/formatjs/formatjs/commit/dd0f9fe5b4972a10202ac14276bb2877a1955fc2))
* **intl_locale:** prefer likely script for locale aliases ([#7744](https://github.com/formatjs/formatjs/issues/7744)) ([f6103eb](https://github.com/formatjs/formatjs/commit/f6103eb58f802295a1a14d779ae415bff25b5f64))
* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Performance Improvements

* **intl_locale:** retain prepared matchers in native registries ([#7768](https://github.com/formatjs/formatjs/issues/7768)) ([a395be7](https://github.com/formatjs/formatjs/commit/a395be797f2c05387045451e4e3b7420abf4b929))
* **intl_numberformat:** skip simple decimal pattern parsing ([#7737](https://github.com/formatjs/formatjs/issues/7737)) ([9406ed1](https://github.com/formatjs/formatjs/commit/9406ed197fa3b7416a9f6d7bf1a6aed7496fae7c))
* **intl_numberformat:** skip standard exponent preview ([#7738](https://github.com/formatjs/formatjs/issues/7738)) ([a4d5a67](https://github.com/formatjs/formatjs/commit/a4d5a67206942b685585bb949de51a38cfe7ab7d))
* **intl_numberformat:** stream grouping without temporary vectors ([#7784](https://github.com/formatjs/formatjs/issues/7784)) ([b472423](https://github.com/formatjs/formatjs/commit/b4724233fe65bfe773fa81367f82eec020213ca3))
* **intl_pluralrules:** reuse canonical decimal text ([#7778](https://github.com/formatjs/formatjs/issues/7778)) ([9892a41](https://github.com/formatjs/formatjs/commit/9892a4109c68270fd4017be55cfad25ba1ff6adb))
* **intl_relativetimeformat:** render strings through borrowed number pieces ([#7785](https://github.com/formatjs/formatjs/issues/7785)) ([fa48b30](https://github.com/formatjs/formatjs/commit/fa48b30e2f1a4faf8c67d128cc9b73021aacae07))
* **intl_relativetimeformat:** reuse decimal text buffers ([#7790](https://github.com/formatjs/formatjs/issues/7790)) ([776107a](https://github.com/formatjs/formatjs/commit/776107a1815358fd8e4e8cff270ac35f11f2467e))
* **intl_relativetimeformat:** reuse number part buffers ([#7775](https://github.com/formatjs/formatjs/issues/7775)) ([254ef50](https://github.com/formatjs/formatjs/commit/254ef505cd30647fb97104a92e018f21b33d0d5e))
* **intl_relativetimeformat:** share numeric rounding ([#7739](https://github.com/formatjs/formatjs/issues/7739)) ([b81a827](https://github.com/formatjs/formatjs/commit/b81a8275d6554d474b44a44df28f4d25abc25973))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.1.0 to 0.2.0
    * formatjs_intl_getcanonicallocales bumped from 0.1.0 to 0.2.0
    * formatjs_intl_locale bumped from 0.1.0 to 0.2.0
    * formatjs_intl_pluralrules bumped from 0.1.0 to 0.2.0
