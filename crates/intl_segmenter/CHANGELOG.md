# Changelog

## [1.0.6](https://github.com/formatjs/formatjs/compare/formatjs_intl_segmenter_v1.0.5...formatjs_intl_segmenter_v1.0.6) (2027-01-02)


### Bug Fixes

* **intl_segmenter,intl_relativetimeformat:** declare the Cargo dependencies used by published crates ([#8709](https://github.com/formatjs/formatjs/issues/8709)) ([9f53b4a](https://github.com/formatjs/formatjs/commit/9f53b4a59b8054284a41557eeb44b83ae1132c47))

## [1.0.5](https://github.com/formatjs/formatjs/compare/formatjs_intl_segmenter_v1.0.4...formatjs_intl_segmenter_v1.0.5) (2026-12-29)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.1.0 to 1.1.1

## [1.0.4](https://github.com/formatjs/formatjs/compare/formatjs_intl_segmenter_v1.0.3...formatjs_intl_segmenter_v1.0.4) (2026-12-12)


### Performance Improvements

* **intl_collator,intl_segmenter,intl_data_build:** compress collation, cjdict, and pool data ([#8412](https://github.com/formatjs/formatjs/issues/8412)) ([b58e43a](https://github.com/formatjs/formatjs/commit/b58e43a19296147bb1ba2647a5eabd7c1100f369))
* **intl_datetimeformat,intl_collator,intl_durationformat,intl_segmenter:** cut 8-locale compiled RSS by 4.3 MiB (-25% delta) ([#8400](https://github.com/formatjs/formatjs/issues/8400)) ([1caa651](https://github.com/formatjs/formatjs/commit/1caa65181c2786c64a68c1d6e666d651eacdb6c9))
* **intl_segmenter:** lazily load complex-script word segmenter data ([#8424](https://github.com/formatjs/formatjs/issues/8424)) ([4ccdbd3](https://github.com/formatjs/formatjs/commit/4ccdbd32d6f0130a583b9ce26ce90fc58e7c2009))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 1.0.1 to 1.0.2
    * formatjs_intl_locale bumped from 1.0.2 to 1.1.0

## [1.0.3](https://github.com/formatjs/formatjs/compare/formatjs_intl_segmenter_v1.0.2...formatjs_intl_segmenter_v1.0.3) (2026-12-07)


### Performance Improvements

* **intl_data_build:** shrink compiled packs, calendar/collator binaries, and PIC tables ([#8388](https://github.com/formatjs/formatjs/issues/8388)) ([4d1c5c6](https://github.com/formatjs/formatjs/commit/4d1c5c687d0f2e174d621ca524bd54d61945dc55))
* **intl_hermes:** typed C ABI and packed JSI boundary for Collator, Segmenter, DurationFormat, Locale ([#8367](https://github.com/formatjs/formatjs/issues/8367)) ([6bc0a07](https://github.com/formatjs/formatjs/commit/6bc0a07236f9be266e52fbe9c5d0abe55f8c0d66))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_locale bumped from 1.0.1 to 1.0.2

## [1.0.2](https://github.com/formatjs/formatjs/compare/formatjs_intl_segmenter_v1.0.1...formatjs_intl_segmenter_v1.0.2) (2026-11-26)


### Bug Fixes

* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 1.0.0 to 1.0.1
    * formatjs_intl_locale bumped from 1.0.0 to 1.0.1

## [1.0.1](https://github.com/formatjs/formatjs/compare/formatjs_intl_segmenter_v1.0.0...formatjs_intl_segmenter_v1.0.1) (2026-11-23)


### Bug Fixes

* **@formatjs/intl-segmenter:** only suppress sentence breaks after whole-word abbreviations ([#8147](https://github.com/formatjs/formatjs/issues/8147)) ([04977c4](https://github.com/formatjs/formatjs/commit/04977c431cac3d930e095f2f8bf06ceea7df4e06))

## [1.0.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_segmenter_v0.2.0...formatjs_intl_segmenter_v1.0.0) (2026-10-31)


### ⚠ BREAKING CHANGES

* Locale-data exports follow CLDR 49: five locales added, 114 removed upstream.

### Features

* upgrade CLDR data to v49 ([#7827](https://github.com/formatjs/formatjs/issues/7827)) ([1618c29](https://github.com/formatjs/formatjs/commit/1618c29b7984ab04e56799284014e058e530b4bb))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 0.2.0 to 1.0.0
    * formatjs_intl_locale bumped from 0.2.0 to 1.0.0

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs_intl_segmenter_v0.1.0...formatjs_intl_segmenter_v0.2.0) (2026-10-30)


### Features

* **intl_segmenter:** port Intl.Segmenter to Rust with Hermes integration ([#7694](https://github.com/formatjs/formatjs/issues/7694)) ([d5d8512](https://github.com/formatjs/formatjs/commit/d5d8512ca7205354ec2caf1a6eac10396012d01a))


### Bug Fixes

* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Performance Improvements

* **intl_segmenter:** avoid JSON in Hermes hot path ([#7734](https://github.com/formatjs/formatjs/issues/7734)) ([f0a9397](https://github.com/formatjs/formatjs/commit/f0a93973afcab9a5ce37fe9dc31b020f97cba31e))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_intl_getcanonicallocales bumped from 0.1.0 to 0.2.0
    * formatjs_intl_locale bumped from 0.1.0 to 0.2.0
