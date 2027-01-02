# Changelog

## [1.2.8](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.2.7...formatjs_intl_datetimeformat_v1.2.8) (2027-01-02)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** keep the requested date widths in ranges with a time ([#8704](https://github.com/formatjs/formatjs/issues/8704)) ([b21faea](https://github.com/formatjs/formatjs/commit/b21faeae1156e079eaa3046ce34f2f951efad57a))

## [1.2.7](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.2.6...formatjs_intl_datetimeformat_v1.2.7) (2026-12-29)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** keep a 2-digit hour with a day period on 24-hour clocks ([#8646](https://github.com/formatjs/formatjs/issues/8646)) ([182e55d](https://github.com/formatjs/formatjs/commit/182e55d4d9b63bf31ae9efa84219b19844b875d5))
* **@formatjs/intl-datetimeformat:** keep date padding with timeZoneName ([#8584](https://github.com/formatjs/formatjs/issues/8584)) ([2f92c1b](https://github.com/formatjs/formatjs/commit/2f92c1be1469ebd16a5be215ed892445463bf9a5))
* **@formatjs/intl-datetimeformat:** keep the long weekday pattern with a long month ([#8598](https://github.com/formatjs/formatjs/issues/8598)) ([9a4da10](https://github.com/formatjs/formatjs/commit/9a4da101e381fdb1a7769253cd98d2e6a4633eed))
* **@formatjs/intl-datetimeformat:** preserve timezone punctuation and template precedence ([#8617](https://github.com/formatjs/formatjs/issues/8617)) ([84bbe12](https://github.com/formatjs/formatjs/commit/84bbe1213633003c35236e0255b4dee3209a2ebc))
* **@formatjs/intl-datetimeformat:** show the date once in same-day ranges with seconds ([#8647](https://github.com/formatjs/formatjs/issues/8647)) ([2e0cd3f](https://github.com/formatjs/formatjs/commit/2e0cd3fdb3d354b4f89ae37c0c323e675bdc7362))
* **@formatjs/intl-datetimeformat:** show the year in month and day ranges across years ([9bd27da](https://github.com/formatjs/formatjs/commit/9bd27da36664c1c2a073e058d14379c5c3dd6368))
* close skeleton and display name gaps found by ICU oracles ([#8606](https://github.com/formatjs/formatjs/issues/8606)) ([2574447](https://github.com/formatjs/formatjs/commit/25744475ef4e5bced15bfc737eade04498c331bb))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_numberformat bumped from 0.3.5 to 0.3.6
    * formatjs_intl_locale bumped from 1.1.0 to 1.1.1

## [1.2.6](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.2.5...formatjs_intl_datetimeformat_v1.2.6) (2026-12-21)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** respect 2-digit year in formatRange ([#8556](https://github.com/formatjs/formatjs/issues/8556)) ([16742f9](https://github.com/formatjs/formatjs/commit/16742f927d014c83def2cd5a95a69bcf259a706d))

## [1.2.5](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.2.4...formatjs_intl_datetimeformat_v1.2.5) (2026-12-19)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** apply CLDR metazone DST overrides for permanent and negative DST time zones ([#8523](https://github.com/formatjs/formatjs/issues/8523)) ([3287fd0](https://github.com/formatjs/formatjs/commit/3287fd0c726ef27ee95625f9ef9b7e7739e43127))

## [1.2.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.2.3...formatjs_intl_datetimeformat_v1.2.4) (2026-12-12)


### Performance Improvements

* **intl_datetimeformat,intl_collator,intl_durationformat,intl_segmenter:** cut 8-locale compiled RSS by 4.3 MiB (-25% delta) ([#8400](https://github.com/formatjs/formatjs/issues/8400)) ([1caa651](https://github.com/formatjs/formatjs/commit/1caa65181c2786c64a68c1d6e666d651eacdb6c9))
* **intl_datetimeformat,intl_data_build:** factor compiled formats, dedup numbers, compress tz ([#8426](https://github.com/formatjs/formatjs/issues/8426)) ([d191fe2](https://github.com/formatjs/formatjs/commit/d191fe27692d88f1442982f2590b66fd97f480cd))
* **intl_datetimeformat:** compress compiled timezone table and chunk-compress DTF pool ([#8394](https://github.com/formatjs/formatjs/issues/8394)) ([cae27c1](https://github.com/formatjs/formatjs/commit/cae27c13f0e1aa9e3f4584b2205b2635c09e9fe7))
* **intl_datetimeformat:** precompile patterns and optimize format hot path ([#8399](https://github.com/formatjs/formatjs/issues/8399)) ([f78dfbb](https://github.com/formatjs/formatjs/commit/f78dfbb53463555985ace0212fb8447d731cb590))
* **intl_datetimeformat:** speed up constructor, resolvedOptions, and formatRange ([#8405](https://github.com/formatjs/formatjs/issues/8405)) ([363d8d3](https://github.com/formatjs/formatjs/commit/363d8d32233dc2f9da33680cf90d32e79cdb0875))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.4 to 0.2.5
    * formatjs_intl_numberformat bumped from 0.3.4 to 0.3.5
    * formatjs_intl_getcanonicallocales bumped from 1.0.1 to 1.0.2
    * formatjs_intl_locale bumped from 1.0.2 to 1.1.0

## [1.2.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.2.2...formatjs_intl_datetimeformat_v1.2.3) (2026-12-07)


### Performance Improvements

* **intl_collator:** compact tailoring arenas and lazy DateTimeFormat/intl_data loading ([#8377](https://github.com/formatjs/formatjs/issues/8377)) ([aa35c28](https://github.com/formatjs/formatjs/commit/aa35c28da99080a9a1017a321a8edd18e2928016))
* **intl_datetimeformat,intl_numberformat:** eliminate warm-path allocations in format() ([#8380](https://github.com/formatjs/formatjs/issues/8380)) ([5ec14a0](https://github.com/formatjs/formatjs/commit/5ec14a0895af4a9da5850d8b9005f2031663f74f))
* **intl_datetimeformat:** cache skeleton matching and trim constructor clones ([#8363](https://github.com/formatjs/formatjs/issues/8363)) ([5c7e290](https://github.com/formatjs/formatjs/commit/5c7e29041ae78c6772fa4f6cdde4a0795f067bd8))
* **intl_datetimeformat:** lazily decode calendars, tz names, intervals, and numbers ([#8387](https://github.com/formatjs/formatjs/issues/8387)) ([1de4daa](https://github.com/formatjs/formatjs/commit/1de4daa1ea2e8b9743f1a80c1cbff8cce42ba5d3))
* **intl_datetimeformat:** lazy skeleton matching and range hydration ([#8351](https://github.com/formatjs/formatjs/issues/8351)) ([c8427ab](https://github.com/formatjs/formatjs/commit/c8427ab8a0644a3edba52ba65dd2a593cc5ef078))
* **intl_datetimeformat:** typed C ABI constructor and packed JSI parts ([#8365](https://github.com/formatjs/formatjs/issues/8365)) ([95d61dd](https://github.com/formatjs/formatjs/commit/95d61dd292cad52167a0ef8aacccf3cc70f667c8))
* **intl_hermes:** eliminate runtime JS eval and lazily initialize compiled registries at startup ([#8379](https://github.com/formatjs/formatjs/issues/8379)) ([bdb0704](https://github.com/formatjs/formatjs/commit/bdb070490ab6f243b9a0ff28c8f01140ade92102))
* **intl_hermes:** typed C ABI resolvedOptions, supportedLocalesOf, and NumberFormat formatRange ([#8368](https://github.com/formatjs/formatjs/issues/8368)) ([f3df17f](https://github.com/formatjs/formatjs/commit/f3df17fd3defe4829bcb668dc59fbaa610c35bcd))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.3 to 0.2.4
    * formatjs_intl_numberformat bumped from 0.3.3 to 0.3.4
    * formatjs_intl_locale bumped from 1.0.1 to 1.0.2

## [1.2.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.2.1...formatjs_intl_datetimeformat_v1.2.2) (2026-12-05)


### Performance Improvements

* **intl_datetimeformat:** eliminate RawLocale double retention and lazy-load calendar providers ([#8340](https://github.com/formatjs/formatjs/issues/8340)) ([d396fe4](https://github.com/formatjs/formatjs/commit/d396fe489644d61f9fc6fe3c2f9d2c4aed8d932e))
* **intl_datetimeformat:** lazy-decode locale sections and zlib-compress static data ([#8343](https://github.com/formatjs/formatjs/issues/8343)) ([b56e502](https://github.com/formatjs/formatjs/commit/b56e502c8cc3a3e0433b9f74188cab5d448ab986))
* **intl_hermes:** direct numeric FFI fast paths and prototype formatter caches ([#8341](https://github.com/formatjs/formatjs/issues/8341)) ([5d0b2d4](https://github.com/formatjs/formatjs/commit/5d0b2d48351414ebd4cc84ccb7ac4e1e0b007e90))
* **intl_hermes:** expose native Temporal time zone query on DateTimeFormat ([#8350](https://github.com/formatjs/formatjs/issues/8350)) ([c33bbb9](https://github.com/formatjs/formatjs/commit/c33bbb9a7b80ca5370ed34947e3cc32c803133ed))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.2 to 0.2.3
    * formatjs_intl_numberformat bumped from 0.3.2 to 0.3.3

## [1.2.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.2.0...formatjs_intl_datetimeformat_v1.2.1) (2026-12-03)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.1 to 0.2.2
    * formatjs_intl_numberformat bumped from 0.3.1 to 0.3.2

## [1.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.1.2...formatjs_intl_datetimeformat_v1.2.0) (2026-12-01)


### Features

* **intl_datetimeformat:** compile static IANA timezone tables ([#8274](https://github.com/formatjs/formatjs/issues/8274)) ([894ec2b](https://github.com/formatjs/formatjs/commit/894ec2bd403ead237bda42e4b2086d8afd2b24c1))

## [1.1.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.1.1...formatjs_intl_datetimeformat_v1.1.2) (2026-11-26)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** defer unused range fallback ([#8193](https://github.com/formatjs/formatjs/issues/8193)) ([385e6cd](https://github.com/formatjs/formatjs/commit/385e6cd05d298e536ba6a5c080b97c7c0b129a5e))
* **@formatjs/intl-datetimeformat:** fall back for missing cyclic year names ([#8208](https://github.com/formatjs/formatjs/issues/8208)) ([bbe6c06](https://github.com/formatjs/formatjs/commit/bbe6c063549371313d9139a526c81b01a3cdef7e))
* **@formatjs/intl-datetimeformat:** keep calendar names in their own records ([#8210](https://github.com/formatjs/formatjs/issues/8210)) ([33d1083](https://github.com/formatjs/formatjs/commit/33d10838aefc1b7ab52907d9b58f63e7301bfd25))
* **@formatjs/intl-datetimeformat:** preserve fallback range endpoint sources ([#8211](https://github.com/formatjs/formatjs/issues/8211)) ([8e9d7cc](https://github.com/formatjs/formatjs/commit/8e9d7ccf643af985aaae2a18e6e7bb596f899770))
* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))
* **deps:** normalize Intl locale data keys without Unicode options ([#8222](https://github.com/formatjs/formatjs/issues/8222)) ([fcadd8e](https://github.com/formatjs/formatjs/commit/fcadd8e27906e570008627baf28ccb6084150a2e))
* **deps:** preserve private-use subtags in Intl locale resolution ([#8220](https://github.com/formatjs/formatjs/issues/8220)) ([3042290](https://github.com/formatjs/formatjs/commit/3042290edda51c55abde90e14eb5f2d8bd5bf545))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.2.0 to 0.2.1
    * formatjs_intl_numberformat bumped from 0.3.0 to 0.3.1
    * formatjs_intl_getcanonicallocales bumped from 1.0.0 to 1.0.1
    * formatjs_intl_locale bumped from 1.0.0 to 1.0.1

## [1.1.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.1.0...formatjs_intl_datetimeformat_v1.1.1) (2026-11-23)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** keep timestamp clipping on Numbers ([#8096](https://github.com/formatjs/formatjs/issues/8096)) ([8f68859](https://github.com/formatjs/formatjs/commit/8f688596db2aa01c22c03a0932639a85307f7bf7))
* **@formatjs/intl-datetimeformat:** normalize nonpositive display years ([#8106](https://github.com/formatjs/formatjs/issues/8106)) ([fe9fe72](https://github.com/formatjs/formatjs/commit/fe9fe722948a67ab1a4e0eecf719efed02c53241))
* **@formatjs/intl-datetimeformat:** preserve date pattern records ([#8104](https://github.com/formatjs/formatjs/issues/8104)) ([b14a361](https://github.com/formatjs/formatjs/commit/b14a3612991269d167984fee01025a4c9780e42a))
* **@formatjs/intl-datetimeformat:** preserve signed local-time years ([#8110](https://github.com/formatjs/formatjs/issues/8110)) ([0030a91](https://github.com/formatjs/formatjs/commit/0030a91feca676990ef7a826dcffd0427493afd1))

## [1.1.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.0.2...formatjs_intl_datetimeformat_v1.1.0) (2026-11-17)


### Features

* **@formatjs/temporal:** add Temporal for TypeScript, Rust and Hermes ([#8016](https://github.com/formatjs/formatjs/issues/8016)) ([8d5f2a4](https://github.com/formatjs/formatjs/commit/8d5f2a4064cd0bb6e9310b9d91f4daf4f1399582))


### Bug Fixes

* **@formatjs/intl-datetimeformat:** preserve future timezone rules ([#7941](https://github.com/formatjs/formatjs/issues/7941)) ([be1683e](https://github.com/formatjs/formatjs/commit/be1683ed9d0b2661e2ac4f31f18de8de1e325f66))
* **@formatjs/intl-datetimeformat:** preserve timezone identifiers ([#7928](https://github.com/formatjs/formatjs/issues/7928)) ([62d33d9](https://github.com/formatjs/formatjs/commit/62d33d93a6e916d4dc81bd80f2d274c9c8f93014))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_numberformat bumped from 0.2.1 to 0.3.0

## [1.0.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.0.1...formatjs_intl_datetimeformat_v1.0.2) (2026-11-08)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** align range formatting with ECMA-402 and CLDR ([#7872](https://github.com/formatjs/formatjs/issues/7872)) ([136d91b](https://github.com/formatjs/formatjs/commit/136d91b26f94d64bafd048196f4c84734ed1e7c7))

## [1.0.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v1.0.0...formatjs_intl_datetimeformat_v1.0.1) (2026-10-31)


### Performance Improvements

* **@formatjs/intl-datetimeformat:** streamline numeric rendering ([cc09570](https://github.com/formatjs/formatjs/commit/cc09570af93673c056f2766cdf12d2951df5d949))

## [1.0.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v0.2.0...formatjs_intl_datetimeformat_v1.0.0) (2026-10-31)


### ⚠ BREAKING CHANGES

* Locale-data exports follow CLDR 49: five locales added, 114 removed upstream.

### Features

* upgrade CLDR data to v49 ([#7827](https://github.com/formatjs/formatjs/issues/7827)) ([1618c29](https://github.com/formatjs/formatjs/commit/1618c29b7984ab04e56799284014e058e530b4bb))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_numberformat bumped from 0.2.0 to 0.2.1
    * formatjs_intl_getcanonicallocales bumped from 0.2.0 to 1.0.0
    * formatjs_intl_locale bumped from 0.2.0 to 1.0.0

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_datetimeformat_v0.1.0...formatjs_intl_datetimeformat_v0.2.0) (2026-10-30)


### Features

* **intl_datetimeformat:** port DateTimeFormat to Rust and Hermes ([#7698](https://github.com/formatjs/formatjs/issues/7698)) ([270aa61](https://github.com/formatjs/formatjs/commit/270aa61c835bfc96499843345242710508952777))


### Bug Fixes

* **@formatjs/intl-localematcher:** align best fit with ICU defaults ([#7745](https://github.com/formatjs/formatjs/issues/7745)) ([9898211](https://github.com/formatjs/formatjs/commit/98982117414e6e658a141e71f837a0142894673f))
* **intl_datetimeformat:** compile IANA zones for Hermes Test262 ([#7720](https://github.com/formatjs/formatjs/issues/7720)) ([7fc5699](https://github.com/formatjs/formatjs/commit/7fc5699f75795d88b4d5dd63bffd6aa172955b07))
* **intl_locale:** prefer likely script for locale aliases ([#7744](https://github.com/formatjs/formatjs/issues/7744)) ([f6103eb](https://github.com/formatjs/formatjs/commit/f6103eb58f802295a1a14d779ae415bff25b5f64))
* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Performance Improvements

* **intl_locale:** retain prepared matchers in native registries ([#7768](https://github.com/formatjs/formatjs/issues/7768)) ([a395be7](https://github.com/formatjs/formatjs/commit/a395be797f2c05387045451e4e3b7420abf4b929))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_data bumped from 0.1.0 to 0.2.0
    * formatjs_intl_numberformat bumped from 0.1.0 to 0.2.0
    * formatjs_intl_getcanonicallocales bumped from 0.1.0 to 0.2.0
    * formatjs_intl_locale bumped from 0.1.0 to 0.2.0
