# Change Log

All notable changes to this project will be documented in this file.
See [Conventional Commits](https://conventionalcommits.org) for commit guidelines.

## [11.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@11.0.0...@formatjs/cli-lib@11.1.0) (2027-01-02)


### Features

* **@formatjs/cli:** compile catalogs in batch against a source catalog ([#8706](https://github.com/formatjs/formatjs/issues/8706)) ([415acd7](https://github.com/formatjs/formatjs/commit/415acd718b5c0a8344a3378da8f8f905784bd096))


### Bug Fixes

* standardize object description ID generation across extractors ([#8735](https://github.com/formatjs/formatjs/issues/8735)) ([73479f9](https://github.com/formatjs/formatjs/commit/73479f91a1454dde9b5432736955682ac15b110a))


### Performance Improvements

* **@formatjs/unplugin:** run the source transform in native code ([#8708](https://github.com/formatjs/formatjs/issues/8708)) ([2918172](https://github.com/formatjs/formatjs/commit/2918172bdf95db83da3c5f7bbb972f3ad9a6da26))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.57
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.25
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.57
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.1.9
    * @formatjs/cli-native-linux-x64 bumped to 1.1.57
    * @formatjs/cli-native-linux-x64-musl bumped to 1.1.9
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.25
    * @formatjs/cli-native-win32-x64 bumped to 1.1.58

## [11.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.7.8...@formatjs/cli-lib@11.0.0) (2026-12-29)


### ⚠ BREAKING CHANGES

* HTML entities in JSX attributes, such as `defaultMessage="Fish &amp; chips"`, are now decoded the way JSX compilers decode them before message IDs are generated ([#8682](https://github.com/formatjs/formatjs/issues/8682)). Generated IDs change for messages with such entities. Upgrade `formatjs extract` (`@formatjs/cli`, `@formatjs/cli-lib` or `formatjs_cli`), `@formatjs/ts-transformer` and `@formatjs/unplugin` together, then extract messages again and update translation catalogs. The `enforce-id` rule in `formatjs_linter` expects the new IDs.

### Features

* **@formatjs/cli-lib:** support --no-follow-links in both CLIs ([#8666](https://github.com/formatjs/formatjs/issues/8666)) ([baca3c6](https://github.com/formatjs/formatjs/commit/baca3c641affd1185be08ff9832ea1b586af5555))


### Documentation

* add migration notes for JSX entity decoding in message IDs ([#8684](https://github.com/formatjs/formatjs/issues/8684)) ([eb39aaa](https://github.com/formatjs/formatjs/commit/eb39aaa130c6b3bebe1603a632da7188245614e2))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.56
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.24
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.56
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.1.8
    * @formatjs/cli-native-linux-x64 bumped to 1.1.56
    * @formatjs/cli-native-linux-x64-musl bumped to 1.1.8
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.24
    * @formatjs/cli-native-win32-x64 bumped to 1.1.57

## [10.7.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.7.7...@formatjs/cli-lib@10.7.8) (2026-12-22)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.55
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.23
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.55
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.1.7
    * @formatjs/cli-native-linux-x64 bumped to 1.1.55
    * @formatjs/cli-native-linux-x64-musl bumped to 1.1.7
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.23
    * @formatjs/cli-native-win32-x64 bumped to 1.1.56

## [10.7.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.7.6...@formatjs/cli-lib@10.7.7) (2026-12-22)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.54
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.22
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.54
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.1.6
    * @formatjs/cli-native-linux-x64 bumped to 1.1.54
    * @formatjs/cli-native-linux-x64-musl bumped to 1.1.6
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.22
    * @formatjs/cli-native-win32-x64 bumped to 1.1.55

## [10.7.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.7.5...@formatjs/cli-lib@10.7.6) (2026-12-21)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.53
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.21
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.53
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.1.5
    * @formatjs/cli-native-linux-x64 bumped to 1.1.53
    * @formatjs/cli-native-linux-x64-musl bumped to 1.1.5
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.21
    * @formatjs/cli-native-win32-x64 bumped to 1.1.54

## [10.7.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.7.4...@formatjs/cli-lib@10.7.5) (2026-12-20)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.52
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.20
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.13
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.52
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.1.4
    * @formatjs/cli-native-linux-x64 bumped to 1.1.52
    * @formatjs/cli-native-linux-x64-musl bumped to 1.1.4
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.20
    * @formatjs/cli-native-win32-x64 bumped to 1.1.53

## [10.7.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.7.3...@formatjs/cli-lib@10.7.4) (2026-12-20)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.51
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.19
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.12
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.51
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.1.3
    * @formatjs/cli-native-linux-x64 bumped to 1.1.51
    * @formatjs/cli-native-linux-x64-musl bumped to 1.1.3
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.19
    * @formatjs/cli-native-win32-x64 bumped to 1.1.52

## [10.7.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.7.2...@formatjs/cli-lib@10.7.3) (2026-12-20)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.50
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.18
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.11
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.50
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.1.2
    * @formatjs/cli-native-linux-x64 bumped to 1.1.50
    * @formatjs/cli-native-linux-x64-musl bumped to 1.1.2
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.18
    * @formatjs/cli-native-win32-x64 bumped to 1.1.51

## [10.7.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.7.1...@formatjs/cli-lib@10.7.2) (2026-12-19)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.49
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.17
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.10
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.49
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.1.1
    * @formatjs/cli-native-linux-x64 bumped to 1.1.49
    * @formatjs/cli-native-linux-x64-musl bumped to 1.1.1
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.17
    * @formatjs/cli-native-win32-x64 bumped to 1.1.50

## [10.7.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.7.0...@formatjs/cli-lib@10.7.1) (2026-12-19)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.48
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.16
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.9
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.48
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.1.0
    * @formatjs/cli-native-linux-x64 bumped to 1.1.48
    * @formatjs/cli-native-linux-x64-musl bumped to 1.1.0
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.16
    * @formatjs/cli-native-win32-x64 bumped to 1.1.49

## [10.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.6.8...@formatjs/cli-lib@10.7.0) (2026-12-18)


### Features

* **@formatjs/cli-lib:** route template extractors through native Rust binding ([#8505](https://github.com/formatjs/formatjs/issues/8505)) ([3e02b66](https://github.com/formatjs/formatjs/commit/3e02b662a50139aca2c5cf1e980e4f854d881ef0))
* **@formatjs/cli-lib:** wire verify, compileFolder, and extract native bindings ([#8504](https://github.com/formatjs/formatjs/issues/8504)) ([50f7c7e](https://github.com/formatjs/formatjs/commit/50f7c7e8bddcd37673ef61b932b4a4676f2de3d0))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.47
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.15
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.8
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.47
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.45
    * @formatjs/cli-native-linux-x64 bumped to 1.1.47
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.45
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.15
    * @formatjs/cli-native-win32-x64 bumped to 1.1.48

## [10.6.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.6.7...@formatjs/cli-lib@10.6.8) (2026-12-16)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.46
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.14
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.7
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.46
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.44
    * @formatjs/cli-native-linux-x64 bumped to 1.1.46
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.44
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.14
    * @formatjs/cli-native-win32-x64 bumped to 1.1.47

## [10.6.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.6.6...@formatjs/cli-lib@10.6.7) (2026-12-16)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.45
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.13
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.6
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.45
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.43
    * @formatjs/cli-native-linux-x64 bumped to 1.1.45
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.43
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.13
    * @formatjs/cli-native-win32-x64 bumped to 1.1.46

## [10.6.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.6.5...@formatjs/cli-lib@10.6.6) (2026-12-15)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.44
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.12
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.5
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.44
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.42
    * @formatjs/cli-native-linux-x64 bumped to 1.1.44
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.42
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.12
    * @formatjs/cli-native-win32-x64 bumped to 1.1.45

## [10.6.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.6.4...@formatjs/cli-lib@10.6.5) (2026-12-15)


### Bug Fixes

* **deps:** update @emnapi/core, @emnapi/runtime, and emnapi_wasi to 2.0.0-beta.6 ([#8449](https://github.com/formatjs/formatjs/issues/8449)) ([679b770](https://github.com/formatjs/formatjs/commit/679b7707d45636734f1f682247de21e9cccd8ffe))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.43
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.11
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.4
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.43
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.41
    * @formatjs/cli-native-linux-x64 bumped to 1.1.43
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.41
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.11
    * @formatjs/cli-native-win32-x64 bumped to 1.1.44

## [10.6.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.6.3...@formatjs/cli-lib@10.6.4) (2026-12-12)


### Bug Fixes

* **deps:** update dependency @emnapi/core to v2.0.0-beta.4 ([#8302](https://github.com/formatjs/formatjs/issues/8302)) ([90a1546](https://github.com/formatjs/formatjs/commit/90a154653317cd16c0f9ce6f2d5f224976d345bb))

## [10.6.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.6.2...@formatjs/cli-lib@10.6.3) (2026-12-07)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.42
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.10
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.3
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.42
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.40
    * @formatjs/cli-native-linux-x64 bumped to 1.1.42
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.40
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.10
    * @formatjs/cli-native-win32-x64 bumped to 1.1.43

## [10.6.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.6.1...@formatjs/cli-lib@10.6.2) (2026-12-01)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.41
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.9
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.2
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.41
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.39
    * @formatjs/cli-native-linux-x64 bumped to 1.1.41
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.39
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.9
    * @formatjs/cli-native-win32-x64 bumped to 1.1.42

## [10.6.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.6.0...@formatjs/cli-lib@10.6.1) (2026-11-26)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.40
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.8
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.1
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.40
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.38
    * @formatjs/cli-native-linux-x64 bumped to 1.1.40
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.38
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.8
    * @formatjs/cli-native-win32-x64 bumped to 1.1.41

## [10.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.5.0...@formatjs/cli-lib@10.6.0) (2026-11-23)


### Features

* **@formatjs/cli:** add WASI fallback for CLI bindings ([#8154](https://github.com/formatjs/formatjs/issues/8154)) ([3351d16](https://github.com/formatjs/formatjs/commit/3351d160e617ddbb91092144955e8584d105d880))

## [10.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.4.1...@formatjs/cli-lib@10.5.0) (2026-11-23)


### Features

* **@formatjs/cli-lib:** ship a FreeBSD x64 native binding ([#8150](https://github.com/formatjs/formatjs/issues/8150)) ([8f4c01a](https://github.com/formatjs/formatjs/commit/8f4c01a398ca636d8f2d74698d043abb73d0503b))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.39
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.7
    * @formatjs/cli-native-freebsd-x64 bumped to 1.1.0
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.39
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.37
    * @formatjs/cli-native-linux-x64 bumped to 1.1.39
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.37
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.7
    * @formatjs/cli-native-win32-x64 bumped to 1.1.40

## [10.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.4.0...@formatjs/cli-lib@10.4.1) (2026-11-23)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.38
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.6
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.38
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.36
    * @formatjs/cli-native-linux-x64 bumped to 1.1.38
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.36
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.6
    * @formatjs/cli-native-win32-x64 bumped to 1.1.39

## [10.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.3.1...@formatjs/cli-lib@10.4.0) (2026-11-17)


### Features

* **formatjs_cli:** verify native Android string resources ([#8028](https://github.com/formatjs/formatjs/issues/8028)) ([f621d2f](https://github.com/formatjs/formatjs/commit/f621d2fa45ee3b1c7c2c6d8f4760840b2d74a441))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.37
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.5
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.37
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.35
    * @formatjs/cli-native-linux-x64 bumped to 1.1.37
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.35
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.5
    * @formatjs/cli-native-win32-x64 bumped to 1.1.38

## [10.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.3.0...@formatjs/cli-lib@10.3.1) (2026-11-17)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.36
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.4
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.36
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.34
    * @formatjs/cli-native-linux-x64 bumped to 1.1.36
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.34
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.4
    * @formatjs/cli-native-win32-x64 bumped to 1.1.37

## [10.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.2.2...@formatjs/cli-lib@10.3.0) (2026-11-12)


### Features

* **@formatjs/cli:** verify native Apple string resources ([#7922](https://github.com/formatjs/formatjs/issues/7922)) ([f747e83](https://github.com/formatjs/formatjs/commit/f747e8315af5a1835d04664f1e4ecb826ce30cbb))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.35
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.3
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.35
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.33
    * @formatjs/cli-native-linux-x64 bumped to 1.1.35
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.33
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.3
    * @formatjs/cli-native-win32-x64 bumped to 1.1.36

## [10.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.2.1...@formatjs/cli-lib@10.2.2) (2026-11-09)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.34
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.2
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.34
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.32
    * @formatjs/cli-native-linux-x64 bumped to 1.1.34
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.32
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.2
    * @formatjs/cli-native-win32-x64 bumped to 1.1.35

## [10.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.2.0...@formatjs/cli-lib@10.2.1) (2026-11-08)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.23
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.33
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.1
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.33
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.31
    * @formatjs/cli-native-linux-x64 bumped to 1.1.33
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.31
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.1
    * @formatjs/cli-native-win32-x64 bumped to 1.1.34

## [10.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.1.0...@formatjs/cli-lib@10.2.0) (2026-10-31)


### Features

* **@formatjs/cli-lib:** add Intel Mac and Windows ARM64 bindings ([#7843](https://github.com/formatjs/formatjs/issues/7843)) ([aafb8e0](https://github.com/formatjs/formatjs/commit/aafb8e0292223cf889e2cd75d4ae5a897c188da2))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.32
    * @formatjs/cli-native-darwin-x64 bumped to 1.1.0
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.32
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.30
    * @formatjs/cli-native-linux-x64 bumped to 1.1.32
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.30
    * @formatjs/cli-native-win32-arm64 bumped to 1.1.0
    * @formatjs/cli-native-win32-x64 bumped to 1.1.33

## [10.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.12...@formatjs/cli-lib@10.1.0) (2026-10-31)


### Features

* **@formatjs/cli:** validate Java printf and Xcode catalogs ([#7833](https://github.com/formatjs/formatjs/issues/7833)) ([89096b1](https://github.com/formatjs/formatjs/commit/89096b101c8f995945d17d826669722e4b12b06a))


### Bug Fixes

* **deps:** update @glimmer/syntax to v0.97.0 ([#7721](https://github.com/formatjs/formatjs/issues/7721)) ([b79ceed](https://github.com/formatjs/formatjs/commit/b79ceedec637036384c84326d3a0896ae562d5ce))
* **deps:** update dependency node to v26 ([#7724](https://github.com/formatjs/formatjs/issues/7724)) ([5d09be2](https://github.com/formatjs/formatjs/commit/5d09be28a817d3967213c01ba3c090c52db6afcc))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.31
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.31
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.29
    * @formatjs/cli-native-linux-x64 bumped to 1.1.31
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.29
    * @formatjs/cli-native-win32-x64 bumped to 1.1.32

## [10.0.12](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.11...@formatjs/cli-lib@10.0.12) (2026-10-27)


### Bug Fixes

* **@formatjs/unplugin:** evaluate local message constants with OXC ([#7686](https://github.com/formatjs/formatjs/issues/7686)) ([e5b666b](https://github.com/formatjs/formatjs/commit/e5b666bd0084f52a3d687ea31670937b39d26e92))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.30
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.30
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.28
    * @formatjs/cli-native-linux-x64 bumped to 1.1.30
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.28
    * @formatjs/cli-native-win32-x64 bumped to 1.1.31

## [10.0.11](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.10...@formatjs/cli-lib@10.0.11) (2026-10-19)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.22
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.29
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.29
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.27
    * @formatjs/cli-native-linux-x64 bumped to 1.1.29
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.27
    * @formatjs/cli-native-win32-x64 bumped to 1.1.30

## [10.0.10](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.9...@formatjs/cli-lib@10.0.10) (2026-10-09)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.28
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.28
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.26
    * @formatjs/cli-native-linux-x64 bumped to 1.1.28
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.26
    * @formatjs/cli-native-win32-x64 bumped to 1.1.29

## [10.0.9](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.8...@formatjs/cli-lib@10.0.9) (2026-10-05)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.21
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.27
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.27
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.25
    * @formatjs/cli-native-linux-x64 bumped to 1.1.27
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.25
    * @formatjs/cli-native-win32-x64 bumped to 1.1.28

## [10.0.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.7...@formatjs/cli-lib@10.0.8) (2026-09-24)


### Bug Fixes

* **@formatjs/cli:** prevent partial catalogs after read failures ([#7497](https://github.com/formatjs/formatjs/issues/7497)) ([a88ac15](https://github.com/formatjs/formatjs/commit/a88ac1530f308cb4ca11189f5f744228db9a0be1))


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.26
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.26
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.24
    * @formatjs/cli-native-linux-x64 bumped to 1.1.26
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.24
    * @formatjs/cli-native-win32-x64 bumped to 1.1.27

## [10.0.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.6...@formatjs/cli-lib@10.0.7) (2026-09-19)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.20
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.25
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.25
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.23
    * @formatjs/cli-native-linux-x64 bumped to 1.1.25
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.23
    * @formatjs/cli-native-win32-x64 bumped to 1.1.26

## [10.0.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.5...@formatjs/cli-lib@10.0.6) (2026-09-16)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.24
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.24
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.22
    * @formatjs/cli-native-linux-x64 bumped to 1.1.24
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.22
    * @formatjs/cli-native-win32-x64 bumped to 1.1.25

## [10.0.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.4...@formatjs/cli-lib@10.0.5) (2026-09-15)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.19
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.23
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.23
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.21
    * @formatjs/cli-native-linux-x64 bumped to 1.1.23
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.21
    * @formatjs/cli-native-win32-x64 bumped to 1.1.24

## [10.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.3...@formatjs/cli-lib@10.0.4) (2026-09-14)


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.22
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.22
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.20
    * @formatjs/cli-native-linux-x64 bumped to 1.1.22
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.20
    * @formatjs/cli-native-win32-x64 bumped to 1.1.23

## [10.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.2...@formatjs/cli-lib@10.0.3) (2026-09-12)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.18
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.21
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.21
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.19
    * @formatjs/cli-native-linux-x64 bumped to 1.1.21
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.19
    * @formatjs/cli-native-win32-x64 bumped to 1.1.22

## 10.0.2 (2026-09-11)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* refactor(@formatjs/editor): consume built browser test inputs by @longlho in https://github.com/formatjs/formatjs/pull/7335
* fix(formatjs_intl): restrict verbatim text to domain sources by @longlho in https://github.com/formatjs/formatjs/pull/7349


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.1...@formatjs/cli-lib@10.0.2


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.20
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.20
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.18
    * @formatjs/cli-native-linux-x64 bumped to 1.1.20
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.18
    * @formatjs/cli-native-win32-x64 bumped to 1.1.21

## 10.0.1 (2026-09-10)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* feat(@formatjs/editor): support shared locale drafts and typed save results by @longlho in https://github.com/formatjs/formatjs/pull/7325
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7327
* feat(@formatjs/editor): add browser tests and shared visual modules by @longlho in https://github.com/formatjs/formatjs/pull/7323
* feat(@formatjs/editor): add editor UI with design-system context by @longlho in https://github.com/formatjs/formatjs/pull/7329
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7331
* feat(@formatjs/intl): add duration formatting APIs by @longlho in https://github.com/formatjs/formatjs/pull/7332
* feat(react-intl): add duration components and bindings by @longlho in https://github.com/formatjs/formatjs/pull/7333
* feat(@formatjs/editor): extend composed views with typed content slots by @longlho in https://github.com/formatjs/formatjs/pull/7336
* feat(@formatjs/editor): add reusable translation tools by @longlho in https://github.com/formatjs/formatjs/pull/7340
* feat(formatjs_intl): add checked FormattedMessage output by @longlho in https://github.com/formatjs/formatjs/pull/7343


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@10.0.0...@formatjs/cli-lib@10.0.1


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.19
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.19
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.17
    * @formatjs/cli-native-linux-x64 bumped to 1.1.19
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.17
    * @formatjs/cli-native-win32-x64 bumped to 1.1.20

## 10.0.0 (2026-09-10)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* fix(formatjs_cli): extract messages from tagged template literals by @vpontis in https://github.com/formatjs/formatjs/pull/7182
* docs: track ECMA-402 draft polyfill audit by @longlho in https://github.com/formatjs/formatjs/pull/7185
* docs: link ECMA-402 audit fixes and validation by @longlho in https://github.com/formatjs/formatjs/pull/7200
* codex/ecma402 coercion by @longlho in https://github.com/formatjs/formatjs/pull/7186
* fix(@formatjs/intl-supportedvaluesof): coerce keys before lookup by @longlho in https://github.com/formatjs/formatjs/pull/7187
* fix(@formatjs/intl-listformat): follow the string iterator protocol by @longlho in https://github.com/formatjs/formatjs/pull/7189
* fix(deps): negotiate well-formed numbering system options by @longlho in https://github.com/formatjs/formatjs/pull/7190
* fix(@formatjs/intl-collator): validate collation and comparison inputs by @longlho in https://github.com/formatjs/formatjs/pull/7191
* fix(@formatjs/intl-datetimeformat): reject offsets containing seconds by @longlho in https://github.com/formatjs/formatjs/pull/7192
* fix(@formatjs/intl-displaynames): validate and canonicalize display codes by @longlho in https://github.com/formatjs/formatjs/pull/7193
* fix(@formatjs/intl-durationformat): validate duration records exactly by @longlho in https://github.com/formatjs/formatjs/pull/7194
* fix(@formatjs/intl-locale): canonicalize weekday and numeric options by @longlho in https://github.com/formatjs/formatjs/pull/7195
* fix(@formatjs/intl-locale): align week info with ECMA-402 by @longlho in https://github.com/formatjs/formatjs/pull/7196
* fix(@formatjs/intl-pluralrules): align draft options and ranges by @longlho in https://github.com/formatjs/formatjs/pull/7197
* fix(@formatjs/intl-segmenter): preserve iterator progress and locale by @longlho in https://github.com/formatjs/formatjs/pull/7198
* fix(@formatjs/intl-getcanonicallocales): follow locale-list coercion by @longlho in https://github.com/formatjs/formatjs/pull/7199
* fix(@formatjs/intl-numberformat): accept callable option objects by @longlho in https://github.com/formatjs/formatjs/pull/7201
* fix(@formatjs/intl-segmenter): reject coerced BigInt indices by @longlho in https://github.com/formatjs/formatjs/pull/7202
* test(@formatjs/intl-numberformat): enforce Test262 result accounting by @longlho in https://github.com/formatjs/formatjs/pull/7209
* test(@formatjs/intl-numberformat): cover complete current Test262 suites by @longlho in https://github.com/formatjs/formatjs/pull/7210
* fix(@formatjs/intl-numberformat): omit NaN sign with exceptZero by @longlho in https://github.com/formatjs/formatjs/pull/7212
* test: use generated Test262 harness rules by @longlho in https://github.com/formatjs/formatjs/pull/7216
* fix(@formatjs/intl-numberformat): reject undefined range endpoints by @longlho in https://github.com/formatjs/formatjs/pull/7226
* fix(@formatjs/intl-numberformat): preserve Symbol coercion errors by @longlho in https://github.com/formatjs/formatjs/pull/7227
* codex/test262 numberformat option validation by @longlho in https://github.com/formatjs/formatjs/pull/7228
* fix(@formatjs/intl-listformat): preserve language data when loading root locale by @longlho in https://github.com/formatjs/formatjs/pull/7229
* fix(@formatjs/intl-locale): enforce internal receiver branding by @longlho in https://github.com/formatjs/formatjs/pull/7231
* fix(@formatjs/intl-collator): match built-in function descriptors by @longlho in https://github.com/formatjs/formatjs/pull/7232
* fix(@formatjs/intl-numberformat): make built-in methods non-constructible by @longlho in https://github.com/formatjs/formatjs/pull/7233
* fix(@formatjs/intl-numberformat): account for significant precision in rounding magnitude by @longlho in https://github.com/formatjs/formatjs/pull/7234
* fix(@formatjs/intl-numberformat): validate internal receiver branding by @longlho in https://github.com/formatjs/formatjs/pull/7235
* fix(@formatjs/intl-datetimeformat): truncate fractional timestamps toward zero by @longlho in https://github.com/formatjs/formatjs/pull/7236
* fix(@formatjs/intl-datetimeformat): match built-in method metadata by @longlho in https://github.com/formatjs/formatjs/pull/7238
* test(deps): run Test262 with stable Temporal support by @longlho in https://github.com/formatjs/formatjs/pull/7240
* fix(@formatjs/intl-durationformat): match built-in metadata and option order by @longlho in https://github.com/formatjs/formatjs/pull/7241
* fix(@formatjs/intl-durationformat): display the duration sign once by @longlho in https://github.com/formatjs/formatjs/pull/7242
* fix(@formatjs/intl-durationformat): preserve exact numeric duration formatting by @longlho in https://github.com/formatjs/formatjs/pull/7243
* fix(@formatjs/intl-durationformat): propagate numeric unit styles by @longlho in https://github.com/formatjs/formatjs/pull/7244
* fix(@formatjs/intl-durationformat): retain zero minutes between numeric fields by @longlho in https://github.com/formatjs/formatjs/pull/7245
* fix(@formatjs/intl-localematcher): preserve supported requested locale tags by @longlho in https://github.com/formatjs/formatjs/pull/7247
* fix(@formatjs/intl-supportedvaluesof): make the built-in non-constructible by @longlho in https://github.com/formatjs/formatjs/pull/7248
* fix(@formatjs/intl-numberformat): preserve resolved option property order by @longlho in https://github.com/formatjs/formatjs/pull/7249
* fix(@formatjs/intl-relativetimeformat): isolate internal formatter options by @longlho in https://github.com/formatjs/formatjs/pull/7250
* fix(@formatjs/intl-localematcher): isolate locale resolution records by @longlho in https://github.com/formatjs/formatjs/pull/7251
* fix(@formatjs/intl-locale): use standard locale tag coercion by @longlho in https://github.com/formatjs/formatjs/pull/7252
* fix(@formatjs/intl-locale): support the variants constructor option by @longlho in https://github.com/formatjs/formatjs/pull/7253
* fix(@formatjs/intl-locale): canonicalize before applying locale overrides by @longlho in https://github.com/formatjs/formatjs/pull/7254
* fix(@formatjs/intl-locale): minimize maximized locale components by @longlho in https://github.com/formatjs/formatjs/pull/7255
* feat(@formatjs/editor): add headless React 19 editor with StyleX UI by @longlho in https://github.com/formatjs/formatjs/pull/7223
* fix(@formatjs/intl-locale): honor region preference priority by @longlho in https://github.com/formatjs/formatjs/pull/7257
* fix(@formatjs/intl-locale): expose canonical option values by @longlho in https://github.com/formatjs/formatjs/pull/7258
* fix(@formatjs/intl-locale): follow likely-subtag lookup order by @longlho in https://github.com/formatjs/formatjs/pull/7259
* fix(@formatjs/intl-durationformat): resolve supported numbering systems by @longlho in https://github.com/formatjs/formatjs/pull/7260
* fix(@formatjs/intl-durationformat): accept Temporal duration inputs by @longlho in https://github.com/formatjs/formatjs/pull/7261
* fix(@formatjs/intl-displaynames): accept extended language subtags by @longlho in https://github.com/formatjs/formatjs/pull/7262
* fix(@formatjs/intl-supportedvaluesof): include fixed-offset time zones by @longlho in https://github.com/formatjs/formatjs/pull/7263
* fix(@formatjs/intl-collator): preserve locale punctuation defaults by @longlho in https://github.com/formatjs/formatjs/pull/7264
* fix(@formatjs/intl-collator): exclude root from locale negotiation by @longlho in https://github.com/formatjs/formatjs/pull/7265
* fix(@formatjs/intl-localematcher): respect Unicode extension boundaries by @longlho in https://github.com/formatjs/formatjs/pull/7266
* fix(@formatjs/intl-collator): resolve canonical collation types by @longlho in https://github.com/formatjs/formatjs/pull/7267
* fix(@formatjs/intl-collator): select search collation tailoring by @longlho in https://github.com/formatjs/formatjs/pull/7268
* feat(@formatjs/editor): add headless translation workflow by @pgonsolin in https://github.com/formatjs/formatjs/pull/7157
* fix(@formatjs/intl-supportedvaluesof): probe locale-specific collations by @longlho in https://github.com/formatjs/formatjs/pull/7269
* fix(@formatjs/intl-datetimeformat): handle exact date range boundaries by @longlho in https://github.com/formatjs/formatjs/pull/7270
* fix(@formatjs/intl-datetimeformat): validate receiver internal slots by @longlho in https://github.com/formatjs/formatjs/pull/7271
* fix(@formatjs/intl-datetimeformat): align option property metadata by @longlho in https://github.com/formatjs/formatjs/pull/7272
* fix(@formatjs/intl-datetimeformat): format year zero in the BC era by @longlho in https://github.com/formatjs/formatjs/pull/7273
* fix(@formatjs/intl-datetimeformat): normalize timezone inputs by @longlho in https://github.com/formatjs/formatjs/pull/7274
* fix(@formatjs/intl-datetimeformat): isolate option records by @longlho in https://github.com/formatjs/formatjs/pull/7275
* fix(@formatjs/intl-datetimeformat): support all hour-cycle options by @longlho in https://github.com/formatjs/formatjs/pull/7276
* fix(@formatjs/intl-datetimeformat): select independent hour12 preferences by @longlho in https://github.com/formatjs/formatjs/pull/7277
* fix(@formatjs/intl-getcanonicallocales): canonicalize locale extensions by @longlho in https://github.com/formatjs/formatjs/pull/7278
* fix(@formatjs/intl-getcanonicallocales): resolve subdivision aliases by @longlho in https://github.com/formatjs/formatjs/pull/7279
* fix(@formatjs/intl-getcanonicallocales): apply compound language aliases by @longlho in https://github.com/formatjs/formatjs/pull/7280
* fix(@formatjs/intl-getcanonicallocales): append list elements directly by @longlho in https://github.com/formatjs/formatjs/pull/7281
* codex/editor es2016 compatibility by @longlho in https://github.com/formatjs/formatjs/pull/7286
* test(deps): cover combined polyfill installation by @longlho in https://github.com/formatjs/formatjs/pull/7282
* test(deps): load required Test262 locale fixtures by @longlho in https://github.com/formatjs/formatjs/pull/7284
* fix(@formatjs/intl-getcanonicallocales): preserve RegExp statics by @longlho in https://github.com/formatjs/formatjs/pull/7287
* fix(@formatjs/intl-displaynames): use canonical calendar data keys by @longlho in https://github.com/formatjs/formatjs/pull/7288
* fix(@formatjs/intl-numberformat): isolate internal plural options by @longlho in https://github.com/formatjs/formatjs/pull/7290
* fix(@formatjs/intl-numberformat): honor locale grouping minimums by @longlho in https://github.com/formatjs/formatjs/pull/7291
* fix(@formatjs/intl-datetimeformat): reuse parsed pattern fields by @longlho in https://github.com/formatjs/formatjs/pull/7292
* fix(@formatjs/intl-datetimeformat): match hourless time requests by @longlho in https://github.com/formatjs/formatjs/pull/7293
* fix(@formatjs/intl-datetimeformat): support ISO calendar negotiation by @longlho in https://github.com/formatjs/formatjs/pull/7294
* fix(@formatjs/intl-pluralrules): generate compact exponent data by @longlho in https://github.com/formatjs/formatjs/pull/7295
* fix(formatjs_cli): preserve IDs for empty descriptions by @longlho in https://github.com/formatjs/formatjs/pull/7296
* fix(@formatjs/intl-datetimeformat): compare ranges at displayed precision by @longlho in https://github.com/formatjs/formatjs/pull/7297
* fix(@formatjs/intl-datetimeformat): format flexible day periods by @longlho in https://github.com/formatjs/formatjs/pull/7298
* fix(deps): preserve polyfill locale data during registration by @longlho in https://github.com/formatjs/formatjs/pull/7299
* fix(@formatjs/intl-segmenter): register CLDR locale coverage by @longlho in https://github.com/formatjs/formatjs/pull/7300
* fix(@formatjs/intl-numberformat): preserve range separators and affixes by @longlho in https://github.com/formatjs/formatjs/pull/7301
* fix(@formatjs/intl-numberformat): place approximate signs in locale patterns by @longlho in https://github.com/formatjs/formatjs/pull/7302
* fix(@formatjs/intl-numberformat): share signs with range unit suffixes by @longlho in https://github.com/formatjs/formatjs/pull/7303
* fix(@formatjs/intl-numberformat): repair benchmark entrypoints by @longlho in https://github.com/formatjs/formatjs/pull/7304
* fix(@formatjs/intl-numberformat): preserve supplementary digits when grouping by @longlho in https://github.com/formatjs/formatjs/pull/7305
* fix(@formatjs/intl-numberformat): generate complete CLDR digit mappings by @longlho in https://github.com/formatjs/formatjs/pull/7306
* feat(@formatjs/editor): publish headless editor package by @longlho in https://github.com/formatjs/formatjs/pull/7285
* fix(deps): consolidate polyfill conformance and performance fixes by @longlho in https://github.com/formatjs/formatjs/pull/7320
* fix(@formatjs/editor): bootstrap the headless editor release by @longlho in https://github.com/formatjs/formatjs/pull/7321

## New Contributors
* @pgonsolin made their first contribution in https://github.com/formatjs/formatjs/pull/7157

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@9.0.9...@formatjs/cli-lib@10.0.0


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.18
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.18
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.16
    * @formatjs/cli-native-linux-x64 bumped to 1.1.18
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.16
    * @formatjs/cli-native-win32-x64 bumped to 1.1.19

## 9.0.9 (2026-09-03)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* build(deps): align Renovate Bazel lock command by @longlho in https://github.com/formatjs/formatjs/pull/7122
* build: cross-compile Python release wheels by @longlho in https://github.com/formatjs/formatjs/pull/7121
* fix: rename Python intl distribution by @longlho in https://github.com/formatjs/formatjs/pull/7123
* fix: validate released Python versions by @longlho in https://github.com/formatjs/formatjs/pull/7125
* feat(formatjs_cli): extract Python format_message calls by @longlho in https://github.com/formatjs/formatjs/pull/7129
* feat(formatjs_intl): align Python runtime fallback by @longlho in https://github.com/formatjs/formatjs/pull/7130
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7133
* build(deps): update Bazel lockfiles for Renovate PRs by @longlho in https://github.com/formatjs/formatjs/pull/7135
* build(deps): publish dispatched Renovate check results by @longlho in https://github.com/formatjs/formatjs/pull/7136
* build(deps): publish Renovate required statuses by @longlho in https://github.com/formatjs/formatjs/pull/7137
* fix(eslint-plugin-formatjs): align message recognition across tools by @longlho in https://github.com/formatjs/formatjs/pull/7151
* fix(babel-plugin-formatjs): support transparent expression wrappers by @longlho in https://github.com/formatjs/formatjs/pull/7156


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@9.0.8...@formatjs/cli-lib@9.0.9


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.17
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.17
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.15
    * @formatjs/cli-native-linux-x64 bumped to 1.1.17
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.15
    * @formatjs/cli-native-win32-x64 bumped to 1.1.18

## 9.0.8 (2026-08-30)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* fix: enable Git long paths for Windows release by @longlho in https://github.com/formatjs/formatjs/pull/7105
* build: cross-compile release artifacts on Linux by @longlho in https://github.com/formatjs/formatjs/pull/7106
* build: add Python native wheel scaffolding by @longlho in https://github.com/formatjs/formatjs/pull/7108
* build: migrate to bazel_lib by @longlho in https://github.com/formatjs/formatjs/pull/7109
* feat: add Python bindings for Rust intl packages by @longlho in https://github.com/formatjs/formatjs/pull/7111
* fix: configure Python Release Please strategy by @longlho in https://github.com/formatjs/formatjs/pull/7114
* fix: bootstrap Python package versions by @longlho in https://github.com/formatjs/formatjs/pull/7117
* build(deps): regenerate Bazel lockfile in Renovate updates by @longlho in https://github.com/formatjs/formatjs/pull/7119


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@9.0.7...@formatjs/cli-lib@9.0.8


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.16
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.16
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.14
    * @formatjs/cli-native-linux-x64 bumped to 1.1.16
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.14
    * @formatjs/cli-native-win32-x64 bumped to 1.1.17

## 9.0.7 (2026-08-28)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* test: use neutral brands in skill evals by @longlho in https://github.com/formatjs/formatjs/pull/7090
* feat(formatjs_cli): extract messages from Python by @longlho in https://github.com/formatjs/formatjs/pull/7097
* fix: tighten formatted value placeholder guidance by @longlho in https://github.com/formatjs/formatjs/pull/7099
* fix: retain binary-only Cargo release candidates by @longlho in https://github.com/formatjs/formatjs/pull/7102


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@9.0.6...@formatjs/cli-lib@9.0.7


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.15
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.15
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.13
    * @formatjs/cli-native-linux-x64 bumped to 1.1.15
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.13
    * @formatjs/cli-native-win32-x64 bumped to 1.1.16

## 9.0.6 (2026-08-23)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* docs: sync i18n best practices skill and guide by @longlho in https://github.com/formatjs/formatjs/pull/7062
* feat: add localization review and translation skills by @longlho in https://github.com/formatjs/formatjs/pull/7065
* docs: add top-level skills section by @longlho in https://github.com/formatjs/formatjs/pull/7066
* refactor: replace Vike with static Vite docs by @longlho in https://github.com/formatjs/formatjs/pull/7068
* docs: add agent skills overview by @longlho in https://github.com/formatjs/formatjs/pull/7069
* docs: document native date range formatting by @longlho in https://github.com/formatjs/formatjs/pull/7070
* test: add local Codex skill evals by @longlho in https://github.com/formatjs/formatjs/pull/7071
* feat(eslint-plugin-formatjs): allow conditional ICU element blocklists by @longlho in https://github.com/formatjs/formatjs/pull/7073


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@9.0.5...@formatjs/cli-lib@9.0.6


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.14
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.14
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.12
    * @formatjs/cli-native-linux-x64 bumped to 1.1.14
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.12
    * @formatjs/cli-native-win32-x64 bumped to 1.1.15

## 9.0.5 (2026-08-18)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* fix(@formatjs/cli-lib): use native extraction by @longlho in https://github.com/formatjs/formatjs/pull/7046
* fix: recover partial npm releases by @longlho in https://github.com/formatjs/formatjs/pull/7053


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@9.0.4...@formatjs/cli-lib@9.0.5


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.13
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.13
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.11
    * @formatjs/cli-native-linux-x64 bumped to 1.1.13
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.11
    * @formatjs/cli-native-win32-x64 bumped to 1.1.14

## 9.0.4 (2026-08-16)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* feat(formatjs_intl): accept inline named values by @longlho in https://github.com/formatjs/formatjs/pull/7031
* chore(deps): exclude Renovate from release notes by @longlho in https://github.com/formatjs/formatjs/pull/7030
* feat(eslint-plugin-formatjs): detect glued placeholders by @longlho in https://github.com/formatjs/formatjs/pull/7036
* docs: cover units and calendar names in i18n skill by @longlho in https://github.com/formatjs/formatjs/pull/7042


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@9.0.3...@formatjs/cli-lib@9.0.4


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.12
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.12
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.10
    * @formatjs/cli-native-linux-x64 bumped to 1.1.12
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.10
    * @formatjs/cli-native-win32-x64 bumped to 1.1.13

## 9.0.3 (2026-08-07)

## What's Changed
* docs: add internationalization best practices by @longlho in https://github.com/formatjs/formatjs/pull/6972
* docs: add i18n best practices skill by @longlho in https://github.com/formatjs/formatjs/pull/6973
* feat(formatjs_icu_messageformat): add Rust message formatter by @longlho in https://github.com/formatjs/formatjs/pull/6974
* feat(formatjs_intl): add Rust intl runtime by @longlho in https://github.com/formatjs/formatjs/pull/6975
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6977
* Documented how to use ember-intl by @ijlee2 in https://github.com/formatjs/formatjs/pull/6946
* fix: support Rust 1.92 in new intl crates by @longlho in https://github.com/formatjs/formatjs/pull/6978
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6979
* fix: queue crate release workflows by @longlho in https://github.com/formatjs/formatjs/pull/6980
* docs: document Rust support by @longlho in https://github.com/formatjs/formatjs/pull/6981
* feat(formatjs_intl): add message fallbacks by @longlho in https://github.com/formatjs/formatjs/pull/6982
* chore(deps): update dependency @vitejs/plugin-react to v6.0.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6983
* chore(deps): update dependency @rspack/core to v2.1.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6986
* feat(formatjs_intl): support precompiled catalogs by @longlho in https://github.com/formatjs/formatjs/pull/6985
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6984
* chore(deps): update dependency webpack to v5.109.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6987
* build: remove root npmrc by @longlho in https://github.com/formatjs/formatjs/pull/6988
* fix: skip unpublished Rust crates by @longlho in https://github.com/formatjs/formatjs/pull/6992
* chore(deps): update rust crate serde_json to v1.0.151 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6945
* chore(deps): update rust crate serde to v1.0.229 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6944
* chore(deps): update rust crate anyhow to v1.0.104 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6943
* fix(deps): update rust crate base64 to 0.23 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6971
* chore(deps): update rust crate fast-glob to v1.1.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6969
* chore(deps): update rust crate proc-macro2 to v1.0.107 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6990
* fix: handle Cargo publish and merge options by @longlho in https://github.com/formatjs/formatjs/pull/6993
* chore(deps): update pnpm to v11.18.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6968
* chore(deps): update rust crate quote to v1.0.47 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6995
* chore(deps): update rust crate syn to v2.0.119 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6996
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6999
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.20 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6998
* chore(deps): update dependency rolldown to v1.2.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6965
* chore(deps): update dependency eslint to v10.8.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6957
* fix(deps): update react monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6956
* chore(deps): update dependency lucide-react to v1.28.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7001
* chore(deps): update dependency codescythe to ^0.10.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7000
* chore(deps): update dependency oxlint to v1.76.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7003
* chore(deps): update dependency vite to v8.2.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7007
* fix(formatjs_cli): fail on input resolution errors by @longlho in https://github.com/formatjs/formatjs/pull/7005
* feat(formatjs_intl): add extractable format_message macro by @longlho in https://github.com/formatjs/formatjs/pull/7018
* fix(deps): update rust crate syn to v3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7017
* fix(deps): update dependency babel-plugin-formatjs to v13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7014
* chore(deps): update actions/stale action to v11 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/7011

## New Contributors
* @ijlee2 made their first contribution in https://github.com/formatjs/formatjs/pull/6946

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@9.0.2...@formatjs/cli-lib@9.0.3


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.17
    * @formatjs/ts-transformer bumped to 4.4.19
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.11
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.11
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.9
    * @formatjs/cli-native-linux-x64 bumped to 1.1.11
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.9
    * @formatjs/cli-native-win32-x64 bumped to 1.1.12

## 9.0.2 (2026-08-02)

## What's Changed
* chore(deps): update dependency svelte to v5.56.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6940
* chore(deps): update dependency ts-jest to v29.4.12 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6941
* chore(deps): update radix-ui-primitives monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6942
* chore(deps): update dependency rolldown-plugin-dts to v0.27.14 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6947
* chore(deps): update radix-ui-primitives monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6948
* chore(deps): update tailwindcss monorepo to v4.3.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6949
* chore(deps): update vue monorepo to v3.5.40 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6950
* chore(deps): update dependency svelte to v5.56.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6951
* chore(deps): update radix-ui-primitives monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6952
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.19 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6953
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6954
* chore(deps): update dependency fs-extra to v11.4.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6959
* chore(deps): update dependency happy-dom to v20.11.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6960
* chore(deps): update dependency lucide-react to v1.27.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6963
* chore(deps): update dependency oxlint to v1.75.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6964
* fix(formatjs_cli): extract id-only messages by @longlho in https://github.com/formatjs/formatjs/pull/6962
* chore(deps): update dependency tinybench to v6.1.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6966
* chore(deps): update dependency webpack to v5.109.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6967
* chore(deps): update dependency rollup to v4.62.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6970


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@9.0.1...@formatjs/cli-lib@9.0.2


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.10
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.10
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.8
    * @formatjs/cli-native-linux-x64 bumped to 1.1.10
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.8
    * @formatjs/cli-native-win32-x64 bumped to 1.1.11

## 9.0.1 (2026-07-30)

## What's Changed
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.17 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6885
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6886
* chore(deps): update dependency vite to v8.1.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6887
* chore(deps): update dependency @babel/types to v8.0.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6888
* chore(deps): update dependency lucide-react to v1.24.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6889
* fix(@formatjs/intl-datetimeformat): apply Date method defaults by @longlho in https://github.com/formatjs/formatjs/pull/6893
* chore(deps): update rust crate regex to v1.13.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6890
* chore(deps): update pnpm to v11.11.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6892
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6894
* fix(@formatjs/unplugin): parse module ids with queries by @longlho in https://github.com/formatjs/formatjs/pull/6896
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.18 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6900
* fix(deps): update dependency babel-plugin-formatjs to v11.3.16 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6899
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6898
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6901
* chore(deps): update dependency fast-xml-parser to v5.10.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6902
* chore(deps): update dependency rolldown-plugin-dts to v0.27.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6904
* chore(deps): update dependency rolldown-plugin-dts to v0.27.9 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6905
* chore(deps): update dependency oxlint to v1.74.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6911
* chore(deps): update dependency svelte to v5.56.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6914
* chore(deps): update dependency @rspack/core to v2.1.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6913
* chore(deps): update dependency fast-xml-parser to v5.10.1 [security] by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6920
* chore(deps): update dependency rolldown-plugin-dts to v0.27.11 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6922
* chore(deps): update dependency svelte to v5.56.6 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6923
* chore(deps): update dependency vite to v8.1.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6924
* fix: repair corrupted `patches/typescript@7.0.2.patch` by @andersk in https://github.com/formatjs/formatjs/pull/6929
* fix(babel-plugin-formatjs): stop enabling JSX syntax implicitly by @andersk in https://github.com/formatjs/formatjs/pull/6930
* test(@formatjs/intl-datetimeformat): cover ar-EG locale data by @longlho in https://github.com/formatjs/formatjs/pull/6933
* feat: upgrade CLDR to 48.2.0 by @longlho in https://github.com/formatjs/formatjs/pull/6934
* fix(@formatjs/intl): include context in missing id errors by @longlho in https://github.com/formatjs/formatjs/pull/6935
* fix(deps): make native release deps host-independent by @longlho in https://github.com/formatjs/formatjs/pull/6936
* fix(icu-messageformat-parser): preserve plural context in tags by @eoinest in https://github.com/formatjs/formatjs/pull/6908
* chore(deps): update rust crate regex to v1.13.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6926
* chore(deps): update rust crate clap to v4.6.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6925
* chore(deps): update dependency oxfmt to ^0.60.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6910
* chore(deps): update dependency bazel to v9.2.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6906
* chore(deps): update napi-rs by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6903
* fix(deps): update dependency typescript to v7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6882
* chore(deps): update actions/setup-node action to v7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6909
* chore(deps): update dependency eslint to v10.7.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6897
* chore(deps): update dependency @rspack/core to v2.1.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6937
* fix(deps): update oxc to 0.141 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6915
* chore(deps): update dependency rolldown-plugin-dts to v0.27.13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6939
* chore(deps): update dependency @vitejs/plugin-react to v6.0.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6938

## New Contributors
* @eoinest made their first contribution in https://github.com/formatjs/formatjs/pull/6908

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@9.0.0...@formatjs/cli-lib@9.0.1


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.16
    * @formatjs/ts-transformer bumped to 4.4.18
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.9
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.9
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.7
    * @formatjs/cli-native-linux-x64 bumped to 1.1.9
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.7
    * @formatjs/cli-native-win32-x64 bumped to 1.1.10

## 9.0.0 (2026-07-16)

## What's Changed
* docs: add Korean (ko-KR) to homepage live demo by @moduvoice in https://github.com/formatjs/formatjs/pull/6858
* chore(deps): update OXC packages to 0.138 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6826
* chore(deps): update dependency oxfmt to ^0.57.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6824
* chore(deps): update dependency eslint to v10.6.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6821
* chore(deps): update rust crate anyhow to v1.0.103 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6861
* fix(deps): align NAPI runtime and derive by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6862
* fix(deps): update dependency babel-plugin-formatjs to v11.3.14 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6863
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.16 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6864
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6865
* chore(deps): update actions/checkout action to v7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6867
* chore(deps): update jest monorepo to v30 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6868
* fix(deps): restore Jest 29 compatibility by @longlho in https://github.com/formatjs/formatjs/pull/6872
* chore(deps): update dependency rolldown to v1.1.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6860
* fix(deps): update oxc to 0.139 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6870
* feat(babel-plugin-formatjs): require Babel 8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6869
* chore(deps): adopt TypeScript 7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6819
* chore(deps): update dependency oxfmt to ^0.58.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6875
* chore(deps): update dependency rolldown-plugin-dts to ^0.27.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6825
* chore(deps): update pnpm to v11.10.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6866
* chore(deps): update dependency rolldown to v1.1.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6878
* fix(deps): update example TypeScript to v7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6881
* fix(icu_messageformat_parser): dedupe structural variables by @longlho in https://github.com/formatjs/formatjs/pull/6883
* fix(deps): update dependency babel-plugin-formatjs to v11.3.15 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6884

## New Contributors
* @moduvoice made their first contribution in https://github.com/formatjs/formatjs/pull/6858

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.13...@formatjs/cli-lib@9.0.0


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.15
    * @formatjs/ts-transformer bumped to 4.4.17
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.8
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.8
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.6
    * @formatjs/cli-native-linux-x64 bumped to 1.1.8
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.6
    * @formatjs/cli-native-win32-x64 bumped to 1.1.9

## 8.7.13 (2026-07-11)

## What's Changed
* fix(@formatjs/icu-skeleton-parser): map e/c weekday counts 4/5/6 to long/narrow/short by @spokodev in https://github.com/formatjs/formatjs/pull/6852
* fix(deps): materialize published package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6844
* feat(@formatjs/intl-datetimeformat): update IANA timezone database to 2026c by @longlho in https://github.com/formatjs/formatjs/pull/6854
* build(@formatjs/intl-datetimeformat): make tzdata generation hermetic by @longlho in https://github.com/formatjs/formatjs/pull/6855
* fix(deps): update package manifests in release PRs by @longlho in https://github.com/formatjs/formatjs/pull/6856
* docs: update upgrade guide to reflect relaxed React 18 support by @yslpn in https://github.com/formatjs/formatjs/pull/6818

## New Contributors
* @yslpn made their first contribution in https://github.com/formatjs/formatjs/pull/6818

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.12...@formatjs/cli-lib@8.7.13


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.14
    * @formatjs/ts-transformer bumped to 4.4.16
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.7
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.7
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.5
    * @formatjs/cli-native-linux-x64 bumped to 1.1.7
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.5
    * @formatjs/cli-native-win32-x64 bumped to 1.1.8

## 8.7.12 (2026-07-09)

## What's Changed
* chore(deps): update rust crate regex to v1.12.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6813
* chore(deps): update rust crate napi to v3.9.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6812
* fix(deps): update dependency babel-plugin-formatjs to v11.3.13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6815
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.15 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6816
* fix(deps): update dependency react-intl to v10.1.13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6820
* fix(deps): update rust crate oxc_data_structures to 0.137 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6830
* chore(deps): fix pnpm install warnings by @longlho in https://github.com/formatjs/formatjs/pull/6833
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6831
* feat(@formatjs/unplugin): add rsbuild adapter by @longlho in https://github.com/formatjs/formatjs/pull/6838
* fix(@formatjs/intl-relativetimeformat): honor numberingSystem option by @greymoth-jp in https://github.com/formatjs/formatjs/pull/6835
* fix(@formatjs/icu-messageformat-parser): coalesce adjacent syntax chars when escaping by @spokodev in https://github.com/formatjs/formatjs/pull/6837
* chore: apply pre-commit cleanup by @longlho in https://github.com/formatjs/formatjs/pull/6841
* fix(@formatjs/cli-lib): handle fast-glob esm import by @longlho in https://github.com/formatjs/formatjs/pull/6845
* fix(@formatjs/intl-datetimeformat): honor hour12 with timeStyle by @longlho in https://github.com/formatjs/formatjs/pull/6846
* fix(formatjs_cli): parse JSX in JavaScript extract inputs by @longlho in https://github.com/formatjs/formatjs/pull/6850

## New Contributors
* @greymoth-jp made their first contribution in https://github.com/formatjs/formatjs/pull/6835
* @spokodev made their first contribution in https://github.com/formatjs/formatjs/pull/6837

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.11...@formatjs/cli-lib@8.7.12


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.13
    * @formatjs/ts-transformer bumped to 4.4.15
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.6
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.6
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.4
    * @formatjs/cli-native-linux-x64 bumped to 1.1.6
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.4
    * @formatjs/cli-native-win32-x64 bumped to 1.1.7

## 8.7.11 (2026-06-25)

## What's Changed
* fix(@formatjs/intl-durationformat): respect numberingSystem option by @longlho in https://github.com/formatjs/formatjs/pull/6795
* fix(babel-plugin-formatjs): respect throws false for extraction errors by @longlho in https://github.com/formatjs/formatjs/pull/6798
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6797
* fix(react-intl): support react 18 peer range by @longlho in https://github.com/formatjs/formatjs/pull/6800
* test(react-intl): add React 17 typecheck fixture by @longlho in https://github.com/formatjs/formatjs/pull/6805
* test(react-intl): add React 16.8 typecheck fixture by @longlho in https://github.com/formatjs/formatjs/pull/6806
* fix(react-intl): support React 18+ consumers by @longlho in https://github.com/formatjs/formatjs/pull/6807
* fix(@formatjs/icu-messageformat-parser): print plural/select branches in canonical order by @Amund211 in https://github.com/formatjs/formatjs/pull/6802
* chore(deps): update dependency esbuild to v0.28.1 [security] by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6793
* chore(deps): update dependency oxlint to v1.70.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6786
* chore(deps): update dependency happy-dom to v20.10.6 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6784
* chore(deps): update pnpm to v11.8.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6790
* chore(deps): update dependency semver to v7.8.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6788
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260618.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6783
* chore(deps): update dependency lucide-react to v1.21.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6785
* chore(deps): update dependency @vue/test-utils to v2.4.11 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6787
* chore(deps): update dependency ts-loader to v9.6.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6781
* chore(deps): update dependency svelte to v5.56.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6789
* chore(deps): update dependency @rspack/core to v2.0.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6808
* build(deps): bump vite from 8.0.0 to 8.1.0 by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6803
* build(deps): bump esbuild from 0.28.0 to 0.28.1 by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6792
* chore(deps): update react monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6811
* chore(deps): update dependency rolldown to v1.1.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6810

## New Contributors
* @Amund211 made their first contribution in https://github.com/formatjs/formatjs/pull/6802

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.10...@formatjs/cli-lib@8.7.11


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.12
    * @formatjs/ts-transformer bumped to 4.4.14

## 8.7.10 (2026-06-11)

## What's Changed
* chore(deps): update dependency rolldown-plugin-dts to v0.25.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6750
* chore(deps): update eslint monorepo to v10.4.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6751
* chore(deps): update vue monorepo to v3.5.35 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6753
* chore(deps): update rspack monorepo to v2.0.6 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6752
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260603.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6765
* chore(deps): update dependency svelte to v5.56.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6766
* chore(deps): update dependency vue-eslint-parser to v10.4.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6769
* chore(deps): update dependency vite to v8.0.16 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6768
* chore(deps): update oxc dependencies to 0.134 by @longlho in https://github.com/formatjs/formatjs/pull/6764
* chore(deps): update dependency bazel to v9.1.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6773
* fix(@formatjs/intl-datetimeformat): honor numberingSystem option by @longlho in https://github.com/formatjs/formatjs/pull/6775
* fix(deps): update react monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6774
* chore(deps): update dependency oxfmt to ^0.53.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6777
* chore(deps): update vitest monorepo to v4.1.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6772
* chore(deps): update typescript-eslint monorepo to v8.61.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6771
* chore(deps): update dependency oxc-parser to ^0.134.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6776
* chore(deps): update dependency rolldown to v1.1.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6779
* chore(deps): update react monorepo to v19.2.16 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6778
* chore(deps): remove unused root dependencies by @longlho in https://github.com/formatjs/formatjs/pull/6782


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.9...@formatjs/cli-lib@8.7.10


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.5
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.5
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.3
    * @formatjs/cli-native-linux-x64 bumped to 1.1.5
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.3
    * @formatjs/cli-native-win32-x64 bumped to 1.1.6

## 8.7.9 (2026-06-07)

## What's Changed
* chore(deps): update dependency svelte to v5.56.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6741
* chore(deps): update commitlint monorepo to v21.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6748
* chore(deps): update dependency lefthook to v2.1.9 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6749
* fix(formatjs_cli_napi): build musl packages with bazel by @longlho in https://github.com/formatjs/formatjs/pull/6754
* fix(formatjs_cli_napi): package musl runtime library by @longlho in https://github.com/formatjs/formatjs/pull/6756
* ci(formatjs_cli): build release artifacts in opt mode by @longlho in https://github.com/formatjs/formatjs/pull/6757


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.8...@formatjs/cli-lib@8.7.9


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.4
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.4
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.2
    * @formatjs/cli-native-linux-x64 bumped to 1.1.4
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.2
    * @formatjs/cli-native-win32-x64 bumped to 1.1.5

## 8.7.8 (2026-06-06)

## What's Changed
* ci: pass repository to release workflow dispatch by @longlho in https://github.com/formatjs/formatjs/pull/6740
* fix(formatjs_cli): build native packages in opt mode by @longlho in https://github.com/formatjs/formatjs/pull/6744
* fix(@formatjs/cli-lib): support Alpine native bindings by @longlho in https://github.com/formatjs/formatjs/pull/6743
* fix(deps): use Bazel graph for native release propagation by @longlho in https://github.com/formatjs/formatjs/pull/6747


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.7...@formatjs/cli-lib@8.7.8


### Dependencies

* The following workspace dependencies were updated
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.3
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.3
    * @formatjs/cli-native-linux-arm64-musl bumped to 1.0.1
    * @formatjs/cli-native-linux-x64 bumped to 1.1.3
    * @formatjs/cli-native-linux-x64-musl bumped to 1.0.1
    * @formatjs/cli-native-win32-x64 bumped to 1.1.4

## 8.7.7 (2026-06-05)

## What's Changed
* build: fix release-please multiline outputs by @longlho in https://github.com/formatjs/formatjs/pull/6726
* chore(deps): update pnpm to v11.4.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6727
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260527.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6729
* build: remove checked-in package intradeps by @longlho in https://github.com/formatjs/formatjs/pull/6728
* fix(formatjs_cli): support loader-utils id templates by @longlho in https://github.com/formatjs/formatjs/pull/6731
* fix(@formatjs/cli-lib): extract Svelte FormattedMessage components by @longlho in https://github.com/formatjs/formatjs/pull/6732
* fix(deps): publish generated workspace packages by @longlho in https://github.com/formatjs/formatjs/pull/6734
* chore(deps): isolate React Intl example workspaces by @longlho in https://github.com/formatjs/formatjs/pull/6737
* fix: normalize Unicode whitespace for generated ids by @longlho in https://github.com/formatjs/formatjs/pull/6736


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.6...@formatjs/cli-lib@8.7.7


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/ts-transformer bumped to 4.4.13

## 8.7.6 (2026-06-03)

## What's Changed
* chore(deps): update pnpm to v11.2.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6685
* chore(deps): update rust crate serde_json to v1.0.150 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6686
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260522.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6687
* chore: keep gazelle idempotent by @longlho in https://github.com/formatjs/formatjs/pull/6689
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260523.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6690
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260524.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6691
* chore(deps): update pnpm to v11.3.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6692
* chore(deps): update codescythe to 0.6.1 by @longlho in https://github.com/formatjs/formatjs/pull/6693
* fix(formatjs_cli): support id interpolation hash algorithms by @longlho in https://github.com/formatjs/formatjs/pull/6695
* chore(deps): update babel monorepo to v7.29.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6696
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260526.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6697
* chore(deps): update dependency oxc-transform to ^0.133.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6699
* chore(deps): update dependency webpack to v5.107.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6698
* chore(deps): update dependency oxfmt to ^0.52.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6702
* chore(deps): update dependency oxlint to v1.67.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6703
* chore(deps): update typescript-eslint monorepo to v8.60.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6704
* fix(deps): update dependency oxc-parser to ^0.133.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6705
* fix(formatjs_cli): speed up skipped message diagnostics by @longlho in https://github.com/formatjs/formatjs/pull/6709
* fix(deps): update rust crate oxc_data_structures to 0.133 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6713
* fix(deps): update rust OXC crates to 0.133 by @longlho in https://github.com/formatjs/formatjs/pull/6714
* build: verify generated package manifests from bazel deps by @longlho in https://github.com/formatjs/formatjs/pull/6701
* build: generate package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6718
* chore(deps): update dependency @rescripts/cli to v0.0.16 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6716
* chore(deps): update dependency react-scripts to v5.0.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6719
* build: align release-please with generated package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6720
* chore(deps): update dependency @rescripts/rescript-env to v0.0.14 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6717
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260527.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6724
* build: add bazel release-please workspace plugin by @longlho in https://github.com/formatjs/formatjs/pull/6723
* chore(deps): update dependency rolldown to v1.0.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6725


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.5...@formatjs/cli-lib@8.7.6


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/icu-messageformat-parser bumped to 3.5.11
    * @formatjs/ts-transformer bumped to 4.4.12
  * optionalDependencies
    * @formatjs/cli-native-darwin-arm64 bumped to 1.1.2
    * @formatjs/cli-native-linux-arm64 bumped to 1.2.2
    * @formatjs/cli-native-linux-x64 bumped to 1.1.2
    * @formatjs/cli-native-win32-x64 bumped to 1.1.3

## 8.7.4 (2026-05-27)

## What's Changed
* chore(deps): update dependency rolldown to v1.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6669
* chore(deps): update dependency svelte to v5.55.9 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6670
* chore(deps): update dependency @rspack/core to v2.0.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6671
* chore(deps): update dependency vitest to v4.1.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6672
* chore(deps): update pnpm to v11.2.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6674
* chore(deps): update dependency webpack to v5.107.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6673
* chore: add codescythe hook by @longlho in https://github.com/formatjs/formatjs/pull/6668
* chore(deps): update pnpm to v11.2.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6675


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.3...@formatjs/cli-lib@8.7.4


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/ts-transformer bumped to 4.4.11

## 8.7.3 (2026-05-27)

## What's Changed
* fix(deps): update dependency eslint to v10.4.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6612
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260515.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6610
* perf(formatjs_cli): parallelize file processing by @longlho in https://github.com/formatjs/formatjs/pull/6611
* docs(formatjs_cli): document rayon thread cap by @longlho in https://github.com/formatjs/formatjs/pull/6616
* perf(formatjs_cli): reduce parser and extract allocations by @longlho in https://github.com/formatjs/formatjs/pull/6617
* chore(deps): update dependency vike-react to v0.6.23 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6619
* chore(deps): update dependency rolldown-plugin-dts to v0.25.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6618
* bench(formatjs_cli): add OSS React Intl corpora by @longlho in https://github.com/formatjs/formatjs/pull/6621
* fix(@formatjs/unplugin): expose transform hook filters by @longlho in https://github.com/formatjs/formatjs/pull/6622
* chore(deps): update dependency oxc-transform to ^0.131.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6624
* chore(deps): update dependency oxfmt to ^0.50.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6625
* docs(formatjs_cli): document prerelease before tag by @longlho in https://github.com/formatjs/formatjs/pull/6626
* fix(deps): update oxc rust crates to 0.131 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6613
* chore(deps): update dependency oxlint to v1.65.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6627
* fix(deps): update dependency oxc-parser to ^0.131.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6628
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260516.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6629
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260517.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6630
* chore(deps): update dependency syncpack to v15.2.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6631
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260518.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6632
* chore(deps): update dependency oxc-transform to ^0.132.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6633
* chore(deps): update dependency svelte to v5.55.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6634
* chore(deps): update pnpm to v11.1.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6635
* chore(deps): update typescript-eslint monorepo to v8.59.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6636
* chore(deps): update dependency syncpack to v15.3.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6637
* fix(deps): update dependency oxc-parser to ^0.132.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6638
* perf(formatjs_cli): parallelize catalog parsing by @longlho in https://github.com/formatjs/formatjs/pull/6642
* ci: add crates trusted publishing workflow by @longlho in https://github.com/formatjs/formatjs/pull/6645
* build: add release-please pilot by @longlho in https://github.com/formatjs/formatjs/pull/6582
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260519.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6647
* chore(deps): update dependency syncpack to v15.3.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6648
* chore(deps): update dependency ts-jest to v29.4.10 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6649
* chore(deps): update dependency oxfmt to ^0.51.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6650
* chore(deps): update googleapis/release-please-action action to v5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6646
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6654
* chore(deps): update dependency lefthook to v2.1.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6651
* chore(deps): update dependency oxlint to v1.66.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6652
* ci(formatjs_cli): cross-compile release binaries on linux by @longlho in https://github.com/formatjs/formatjs/pull/6656
* ci: fix crates release dependency polling by @longlho in https://github.com/formatjs/formatjs/pull/6655
* fix(deps): update rust crate oxc to 0.132 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6639
* ci: use node24 crates auth action by @longlho in https://github.com/formatjs/formatjs/pull/6658
* build(deps): bump qs and express in /packages/react-intl/example-sandboxes/rescripts by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6623
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6657
* fix(@formatjs/unplugin): decode JSX bull entity by @longlho in https://github.com/formatjs/formatjs/pull/6662
* fix(@formatjs/cli-lib): expose native extract binding by @longlho in https://github.com/formatjs/formatjs/pull/6663
* build: publish npm from release please by @longlho in https://github.com/formatjs/formatjs/pull/6664
* fix: align release-please package components by @longlho in https://github.com/formatjs/formatjs/pull/6665
* fix: preserve release-please workspace candidates by @longlho in https://github.com/formatjs/formatjs/pull/6667


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.2...@formatjs/cli-lib@8.7.3

## [8.7.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.1...@formatjs/cli-lib@8.7.2) (2026-05-22)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.7.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.7.0...@formatjs/cli-lib@8.7.1) (2026-05-19)

### Bug Fixes

* **@formatjs/cli-native-win32-x64:** add native package ([#6586](https://github.com/formatjs/formatjs/issues/6586)) ([445b435](https://github.com/formatjs/formatjs/commit/445b4352c5bb9558823bdb1dee64869a7c4c9307)) - by @longlho

# [8.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.6.0...@formatjs/cli-lib@8.7.0) (2026-05-15)

### Features

* **@formatjs/cli-native-linux-arm64:** add native package ([#6571](https://github.com/formatjs/formatjs/issues/6571)) ([6449d23](https://github.com/formatjs/formatjs/commit/6449d23add9a10bebd321c31b8d34c414fe9bdab)) - by @longlho

# [8.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.5.5...@formatjs/cli-lib@8.6.0) (2026-05-12)

### Features

* **@formatjs/cli-lib:** prefer native compile and deprecate custom --format files ([#6519](https://github.com/formatjs/formatjs/issues/6519)) ([bde3730](https://github.com/formatjs/formatjs/commit/bde37308bc80316a3a15244b4b176de11ca78092)) - by @longlho

## [8.5.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.5.4...@formatjs/cli-lib@8.5.5) (2026-05-05)

### Bug Fixes

* **formatjs:** support TS assertions in message extraction ([#6475](https://github.com/formatjs/formatjs/issues/6475)) ([06e7cf6](https://github.com/formatjs/formatjs/commit/06e7cf6c25b83012cb023fb7882cdffd9f370012)), closes [#6474](https://github.com/formatjs/formatjs/issues/6474) - by @longlho

## [8.5.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.5.3...@formatjs/cli-lib@8.5.4) (2026-04-29)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.5.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.5.2...@formatjs/cli-lib@8.5.3) (2026-04-24)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.5.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.5.1...@formatjs/cli-lib@8.5.2) (2026-04-13)

### Bug Fixes

* **@formatjs/cli-lib:** add missing EOF newline in compile-folder output ([#6244](https://github.com/formatjs/formatjs/issues/6244)) ([a411c23](https://github.com/formatjs/formatjs/commit/a411c23d937af6c21a22b93bbba8a88fd1aaf7bc)), closes [#6225](https://github.com/formatjs/formatjs/issues/6225) [#4539](https://github.com/formatjs/formatjs/issues/4539) [#2803](https://github.com/formatjs/formatjs/issues/2803) - by @longlho

### Reverts

* **deps:** revert gazelle migration phases 1-3 ([#6205](https://github.com/formatjs/formatjs/issues/6205)) ([4c04aa2](https://github.com/formatjs/formatjs/commit/4c04aa2726107ab1d0b9dab8a54a82fa62a73680)), closes [#6197](https://github.com/formatjs/formatjs/issues/6197) [#6198](https://github.com/formatjs/formatjs/issues/6198) [#6199](https://github.com/formatjs/formatjs/issues/6199) [#6195](https://github.com/formatjs/formatjs/issues/6195) [#6196](https://github.com/formatjs/formatjs/issues/6196) - by @longlho

## [8.5.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.5.0...@formatjs/cli-lib@8.5.1) (2026-03-27)

**Note:** Version bump only for package @formatjs/cli-lib

# [8.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.4.1...@formatjs/cli-lib@8.5.0) (2026-03-20)

### Features

* **@formatjs/cli:** add --follow-links flag for symlink traversal in glob patterns ([#6174](https://github.com/formatjs/formatjs/issues/6174)) ([4d15497](https://github.com/formatjs/formatjs/commit/4d1549757383959d41f21bdd360d87dcf09271a0)) - by @longlho

## [8.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.4.0...@formatjs/cli-lib@8.4.1) (2026-03-17)

**Note:** Version bump only for package @formatjs/cli-lib

# [8.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.3.2...@formatjs/cli-lib@8.4.0) (2026-03-17)

### Features

* **@formatjs/cli-lib:** add AbortSignal support to extract() and compile() ([#6131](https://github.com/formatjs/formatjs/issues/6131)) ([19fd7e0](https://github.com/formatjs/formatjs/commit/19fd7e07049d44a5f3b282d3930616690d9fb3e6)), closes [#6067](https://github.com/formatjs/formatjs/issues/6067) - by @longlho
* **@formatjs/svelte-intl:** add runtime package, CLI extraction, and docs for .svelte files ([#6122](https://github.com/formatjs/formatjs/issues/6122)) ([fc35630](https://github.com/formatjs/formatjs/commit/fc356309a0324c22b54adaa18413ddec7cfcce12)) - by @longlho

## [8.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.3.1...@formatjs/cli-lib@8.3.2) (2026-03-16)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.3.0...@formatjs/cli-lib@8.3.1) (2026-03-09)

### Bug Fixes

* use vue ^3.5.0 range in peer dependencies ([#6064](https://github.com/formatjs/formatjs/issues/6064)) ([022ccbf](https://github.com/formatjs/formatjs/commit/022ccbf7c1244bf6ab9f3c13165098be6f83e43a)), closes [#6062](https://github.com/formatjs/formatjs/issues/6062) - by @longlho

# [8.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.2.3...@formatjs/cli-lib@8.3.0) (2026-02-19)

### Features

* **@formatjs/cli-lib:** migrate from chalk to native Node styleText, bump min Node version to 20.12.0 ([49bd2ad](https://github.com/formatjs/formatjs/commit/49bd2ad2c4f2625bcab467a0d4d193ebbe002587)) - by @longlho

## [8.2.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.2.2...@formatjs/cli-lib@8.2.3) (2026-02-03)

### Bug Fixes

* **@formatjs/cli-lib:** respect throws flag in extract() function ([#6011](https://github.com/formatjs/formatjs/issues/6011)) ([41cbafc](https://github.com/formatjs/formatjs/commit/41cbafc0b382329794be61fbc5c60d480beb7f50)), closes [#5994](https://github.com/formatjs/formatjs/issues/5994) - by @longlho

## [8.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.2.1...@formatjs/cli-lib@8.2.2) (2026-02-01)

### Bug Fixes

* **@formatjs/cli-lib:** respect throws:false flag in extract() function ([#6002](https://github.com/formatjs/formatjs/issues/6002)) ([968b211](https://github.com/formatjs/formatjs/commit/968b211768715367b5f857a2deaf3c0efb38fdb1)), closes [#5994](https://github.com/formatjs/formatjs/issues/5994) - by @longlho

## [8.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.2.0...@formatjs/cli-lib@8.2.1) (2026-01-19)

### Bug Fixes

* **@formatjs/cli-lib:** add missing options to compile-folder command, fix [#4200](https://github.com/formatjs/formatjs/issues/4200) ([97ad11d](https://github.com/formatjs/formatjs/commit/97ad11df5d34ce6029f7a1d5d3c65fc9dd695215)) - by @longlho
* **@formatjs/cli-lib:** remove ember-template-recast dep ([#5952](https://github.com/formatjs/formatjs/issues/5952)) ([d5dce1a](https://github.com/formatjs/formatjs/commit/d5dce1aabb3589e3fc240d25947cd46a7c6141d6)) - by @longlho

# [8.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.1.1...@formatjs/cli-lib@8.2.0) (2026-01-15)

### Features

* **@formatjs/intl-segmenter:** improve Unicode 17.0 Format/Extend transparency and upgrade deps ([#5862](https://github.com/formatjs/formatjs/issues/5862)) ([effeb9c](https://github.com/formatjs/formatjs/commit/effeb9cd9d26f8c43c1e3df64a84c42dc7b12043)), closes [#29](https://github.com/formatjs/formatjs/issues/29) - by @longlho

## [8.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.1.0...@formatjs/cli-lib@8.1.1) (2026-01-06)

**Note:** Version bump only for package @formatjs/cli-lib

# [8.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.0.8...@formatjs/cli-lib@8.1.0) (2026-01-02)

### Bug Fixes

* **deps:** update dependency commander to v14 ([#5705](https://github.com/formatjs/formatjs/issues/5705)) ([7e9aab2](https://github.com/formatjs/formatjs/commit/7e9aab26705d26e3bc9c96029b39ba59fbe584cc)) - by @renovate[bot]

### Features

* **@formatjs/ts-transformer:** flatten before id generation, fix [#3537](https://github.com/formatjs/formatjs/issues/3537) ([#5790](https://github.com/formatjs/formatjs/issues/5790)) ([ea3a9d7](https://github.com/formatjs/formatjs/commit/ea3a9d7ba811a7f24ac1495295a07ae2db653f99)) - by @longlho

## [8.0.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.0.7...@formatjs/cli-lib@8.0.8) (2025-12-28)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.0.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.0.6...@formatjs/cli-lib@8.0.7) (2025-12-26)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.0.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.0.5...@formatjs/cli-lib@8.0.6) (2025-12-23)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.0.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.0.4...@formatjs/cli-lib@8.0.5) (2025-12-23)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.0.3...@formatjs/cli-lib@8.0.4) (2025-12-19)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.0.2...@formatjs/cli-lib@8.0.3) (2025-12-18)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.0.1...@formatjs/cli-lib@8.0.2) (2025-12-17)

### Bug Fixes

* **@formatjs/cli-lib:** fix fs-extra imports, fix [#5569](https://github.com/formatjs/formatjs/issues/5569) ([76c8793](https://github.com/formatjs/formatjs/commit/76c8793bf8a0744ad9a7c64ab3adbe5c1434898f)) - by @longlho

## [8.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@8.0.0...@formatjs/cli-lib@8.0.1) (2025-12-15)

**Note:** Version bump only for package @formatjs/cli-lib

## [8.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.4.4...@formatjs/cli-lib@8.0.0) (2025-12-15)

### ⚠ BREAKING CHANGES

* **@formatjs/icu-messageformat-parser:** convert to esm (#5464)
* **@formatjs/cli-lib:** convert to ESM only (#5204)
* **babel-plugin-formatjs:** convert to ESM only (breaking change) (#5202)

### Features

* **@formatjs/cli-lib:** convert to ESM only ([#5204](https://github.com/formatjs/formatjs/issues/5204)) ([2944a84](https://github.com/formatjs/formatjs/commit/2944a84f22907cffe8a2200d9bb282fbdf557f9a)), closes [#5152](https://github.com/formatjs/formatjs/issues/5152) [#4764](https://github.com/formatjs/formatjs/issues/4764) - by @longlho
* **@formatjs/icu-messageformat-parser:** convert to esm ([#5464](https://github.com/formatjs/formatjs/issues/5464)) ([32a751b](https://github.com/formatjs/formatjs/commit/32a751bbfd7056383839be1412cdaeef6a56334b)) - by @longlho
* **babel-plugin-formatjs:** convert to ESM only (breaking change) ([#5202](https://github.com/formatjs/formatjs/issues/5202)) ([7e13d3a](https://github.com/formatjs/formatjs/commit/7e13d3a82810badce3390f03b46d5e502c9cf538)) - by @longlho
* **eslint-plugin-formatjs:** add --extra-keys option to verify command ([#5160](https://github.com/formatjs/formatjs/issues/5160)) ([ea126f3](https://github.com/formatjs/formatjs/commit/ea126f3fa85dea4eec63afa1a31a28d7a9894c6e)), closes [/#diff-47c0f7d5edffe7c1402eb3f46954c530852808cb1d30aff6c4d377feef7395e8R4-R17](https://github.com/formatjs///issues/diff-47c0f7d5edffe7c1402eb3f46954c530852808cb1d30aff6c4d377feef7395e8R4-R17) [/#diff-47c0f7d5edffe7c1402eb3f46954c530852808cb1d30aff6c4d377feef7395e8R41-R47](https://github.com/formatjs///issues/diff-47c0f7d5edffe7c1402eb3f46954c530852808cb1d30aff6c4d377feef7395e8R41-R47) [/#diff-813b7398f751f0aa8ca2d019bd3e3b92d3c129bbef931e32ae5ca612997e2cbdR62-R77](https://github.com/formatjs///issues/diff-813b7398f751f0aa8ca2d019bd3e3b92d3c129bbef931e32ae5ca612997e2cbdR62-R77) [/#diff-3ff79296dd3ff364525d2c8ccfa7c2c0bbafc6e2d848abc5ab41f8332d874a3cR1-R3](https://github.com/formatjs///issues/diff-3ff79296dd3ff364525d2c8ccfa7c2c0bbafc6e2d848abc5ab41f8332d874a3cR1-R3) [/#diff-34fefbfca205e2add569021f7a47ca1491b5a0f07b4640bc438fd1df2bde307aR1-R3](https://github.com/formatjs///issues/diff-34fefbfca205e2add569021f7a47ca1491b5a0f07b4640bc438fd1df2bde307aR1-R3) [/#diff-d3081b5949345e0ca8c2afff4813eb2b104c327e43946fe086f8798bd5b8c70eR1-R4](https://github.com/formatjs///issues/diff-d3081b5949345e0ca8c2afff4813eb2b104c327e43946fe086f8798bd5b8c70eR1-R4) - by @msobiecki

## [7.4.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.4.3...@formatjs/cli-lib@7.4.4) (2025-10-09)

**Note:** Version bump only for package @formatjs/cli-lib

## [7.4.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.4.2...@formatjs/cli-lib@7.4.3) (2025-10-03)

**Note:** Version bump only for package @formatjs/cli-lib

## [7.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.4.1...@formatjs/cli-lib@7.4.2) (2025-06-15)

**Note:** Version bump only for package @formatjs/cli-lib

## [7.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.4.0...@formatjs/cli-lib@7.4.1) (2025-05-05)

### Bug Fixes

* **@formatjs/cli:** support space for in-file ([23f89da](https://github.com/formatjs/formatjs/commit/23f89da8e482760f6df8df1e6bebf5e0943e3424)) - by @longlho

# [7.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.3.4...@formatjs/cli-lib@7.4.0) (2025-05-05)

### Features

* **@formatjs/cli:** allow extract to take in --in-file ([bbfaef6](https://github.com/formatjs/formatjs/commit/bbfaef62fa7de54cc4646e292d491419f1b28fd6)) - by @longlho

## [7.3.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.3.3...@formatjs/cli-lib@7.3.4) (2025-04-19)

### Bug Fixes

* **@formatjs/cli-lib:** remove type module and fix main ([acdda0c](https://github.com/formatjs/formatjs/commit/acdda0c1d4f5bfbdac8afd5c0a308fb36a29b589)) - by @longlho

## [7.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.3.2...@formatjs/cli-lib@7.3.3) (2025-03-26)

### Bug Fixes

* drop TS reqs, fix [#4917](https://github.com/formatjs/formatjs/issues/4917) ([f28e20d](https://github.com/formatjs/formatjs/commit/f28e20db2759a4345cb58054a324de6a9ffb5e63)) - by @longlho

## [7.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.3.1...@formatjs/cli-lib@7.3.2) (2025-03-23)

### Bug Fixes

* **@formatjs/cli:** update dependency commander to v13 ([ce27fdb](https://github.com/formatjs/formatjs/commit/ce27fdb4fa827f1c7ada789c43a8e544bb54a7ac)) - by @renovate[bot]

## [7.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.3.0...@formatjs/cli-lib@7.3.1) (2025-02-09)

**Note:** Version bump only for package @formatjs/cli-lib

# [7.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.2.1...@formatjs/cli-lib@7.3.0) (2025-02-04)

### Bug Fixes

* **@formatjs/cli-lib:** fix [#4800](https://github.com/formatjs/formatjs/issues/4800), rename crowdin json type ([e94c5a6](https://github.com/formatjs/formatjs/commit/e94c5a6cf857c79513cf2ee45bb016e3e1a4d499)) - by @longlho
* **@formatjs/cli-lib:** remove removeDefaultMessage option since it doesnt do anything, fix [#4798](https://github.com/formatjs/formatjs/issues/4798) ([3629347](https://github.com/formatjs/formatjs/commit/362934726433bd20c828bbf98789eb6ad91cf0b5)) - by @longlho

### Features

* **@formatjs/cli:** add option to ignore file during verification ([676c34a](https://github.com/formatjs/formatjs/commit/676c34aaa642e18e4a832cd7d928d681ada196f2)) - by @longlho

## [7.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.2.0...@formatjs/cli-lib@7.2.1) (2025-01-20)

**Note:** Version bump only for package @formatjs/cli-lib

# [7.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.1.3...@formatjs/cli-lib@7.2.0) (2025-01-20)

### Features

* **@formatjs/icu-messageformat-parser:** return error containing structural differences ([24a6145](https://github.com/formatjs/formatjs/commit/24a61456bb4adc0afbbc0b932de5b7826301e892)) - by @longlho

## [7.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.1.2...@formatjs/cli-lib@7.1.3) (2025-01-20)

**Note:** Version bump only for package @formatjs/cli-lib

## [7.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.1.1...@formatjs/cli-lib@7.1.2) (2025-01-17)

### Bug Fixes

* **@formatjs/cli-lib:** fix flatten during structural equality check ([144453a](https://github.com/formatjs/formatjs/commit/144453a7a91af42678cb3c5b57d31673ef72b9cc)) - by @longlho

## [7.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.1.0...@formatjs/cli-lib@7.1.1) (2025-01-17)

### Bug Fixes

* **@formatjs/cli-lib:** handle parsing error during verification ([ddca2c2](https://github.com/formatjs/formatjs/commit/ddca2c22899ce698f945927a35df6126c8cdbc48)) - by @longlho

# [7.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.0.3...@formatjs/cli-lib@7.1.0) (2025-01-17)

### Features

* **@formatjs/cli-lib:** add new capability to formatjs CLI: verify ([552815e](https://github.com/formatjs/formatjs/commit/552815ede979e473800b5cb1a5e733d9bc548951)) - by @longlho

## [7.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.0.2...@formatjs/cli-lib@7.0.3) (2025-01-02)

**Note:** Version bump only for package @formatjs/cli-lib

## [7.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.0.1...@formatjs/cli-lib@7.0.2) (2024-12-09)

**Note:** Version bump only for package @formatjs/cli-lib

## [7.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@7.0.0...@formatjs/cli-lib@7.0.1) (2024-12-09)

### Bug Fixes

* turn on isolatedDeclarations and specify explicit types everywhere ([4d855c2](https://github.com/formatjs/formatjs/commit/4d855c2324426633eb84c346c76a5fd1ac854780)) - by @longlho

# [7.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.6.6...@formatjs/cli-lib@7.0.0) (2024-12-08)

### Bug Fixes

* **@formatjs/cli-lib:** allow passing any formatter ([#4724](https://github.com/formatjs/formatjs/issues/4724)) ([28c0385](https://github.com/formatjs/formatjs/commit/28c038550083d523021a501fb19b71319570b7a9)) - by @pablobirukov

### Features

* **@formatjs/cli-lib:** change main entry point to esm ([bda0d1f](https://github.com/formatjs/formatjs/commit/bda0d1fdbadfb54abf3c1be2396e4c5120f0b781)) - by @longlho

### BREAKING CHANGES

* **@formatjs/cli-lib:** Due to downstream deps changes in Vue we have to change main
entry point to esm esnext.

## [6.6.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.6.5...@formatjs/cli-lib@6.6.6) (2024-11-18)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.6.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.6.4...@formatjs/cli-lib@6.6.5) (2024-11-18)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.6.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.6.3...@formatjs/cli-lib@6.6.4) (2024-11-17)

### Bug Fixes

* **@formatjs/cli-lib:** instantiate FormatFn with unknown in Formatter definition ([#4700](https://github.com/formatjs/formatjs/issues/4700)) ([ab8e6ee](https://github.com/formatjs/formatjs/commit/ab8e6eebdf41dee62bb8b5fb046850f5fbbf914e)) - by @pablobirukov

## [6.6.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.6.2...@formatjs/cli-lib@6.6.3) (2024-11-04)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.6.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.6.1...@formatjs/cli-lib@6.6.2) (2024-11-02)

### Bug Fixes

* **deps:** update dependency @types/node to v22 ([#4658](https://github.com/formatjs/formatjs/issues/4658)) ([97233ea](https://github.com/formatjs/formatjs/commit/97233ea8c77e4d5e544d65c5dd181ab724b29c59)) - by @renovate[bot]

## [6.6.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.6.0...@formatjs/cli-lib@6.6.1) (2024-10-25)

### Bug Fixes

* relax tslib req to 2 instead of 2.7 ([930c3e8](https://github.com/formatjs/formatjs/commit/930c3e8ddcc160fde7466449575455f135f78ca6)) - by @longlho

# [6.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.5.3...@formatjs/cli-lib@6.6.0) (2024-10-25)

### Features

* upgrade cldr to v46 ([daafb44](https://github.com/formatjs/formatjs/commit/daafb449ba2fc4553f5a484b969affa1529752db)) - by @longlho

## [6.5.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.5.2...@formatjs/cli-lib@6.5.3) (2024-10-25)

### Bug Fixes

* **@formatjs/cli-lib:** bump down chalk to v4 ([5fb690f](https://github.com/formatjs/formatjs/commit/5fb690f62e1a42b0626b506a9c756b6c624a394e)) - by @longlho

## [6.5.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.5.1...@formatjs/cli-lib@6.5.2) (2024-10-24)

### Bug Fixes

* **@formatjs/cli-lib:** restore fs-extra dep range ([babff2f](https://github.com/formatjs/formatjs/commit/babff2fa5cbd14ad3eed4154e12dd1c1ef9d438e)) - by @longlho
* **deps:** update dependency commander to v12 ([#4621](https://github.com/formatjs/formatjs/issues/4621)) ([3c1d046](https://github.com/formatjs/formatjs/commit/3c1d0463e708b2b0bd4ff1b36a83479276b62e8f)) - by @renovate[bot]
* **deps:** update dependency fs-extra to v11 ([#4622](https://github.com/formatjs/formatjs/issues/4622)) ([5d798af](https://github.com/formatjs/formatjs/commit/5d798afb48bf640e86adeb1d36d46e90880fa2a6)) - by @renovate[bot]

## [6.5.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.5.0...@formatjs/cli-lib@6.5.1) (2024-10-21)

### Bug Fixes

* **deps:** update dependency @types/node to v20 ([#4617](https://github.com/formatjs/formatjs/issues/4617)) ([80f8055](https://github.com/formatjs/formatjs/commit/80f80559989b7f4549f20ad9ebfa90e838c8b2ac)) - by @renovate[bot]

# [6.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.4.5...@formatjs/cli-lib@6.5.0) (2024-10-18)

### Features

* **@formatjs/cli-lib:** add ignoreTag parser option to the compile command ([#4578](https://github.com/formatjs/formatjs/issues/4578)) ([14012c7](https://github.com/formatjs/formatjs/commit/14012c729aa243e22b45c1d74b2e72e589b14801)) - by @BlueCutOfficial

## [6.4.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.4.3...@formatjs/cli-lib@6.4.5) (2024-10-12)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.4.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.4.3...@formatjs/cli-lib@6.4.4) (2024-10-09)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.4.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.4.2...@formatjs/cli-lib@6.4.3) (2024-10-08)

### Bug Fixes

* **@formatjs/cli-lib:** add newline to compiled file, fix [#4539](https://github.com/formatjs/formatjs/issues/4539) ([2f81a2e](https://github.com/formatjs/formatjs/commit/2f81a2eb7023d80e39cbd6fe3e711c5867d31966)) - by @

## [6.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.4.1...@formatjs/cli-lib@6.4.2) (2024-05-19)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.4.0...@formatjs/cli-lib@6.4.1) (2024-05-18)

**Note:** Version bump only for package @formatjs/cli-lib

# [6.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.3.8...@formatjs/cli-lib@6.4.0) (2024-05-05)

### Bug Fixes

* **@formatjs/cli-lib:** fix [#4404](https://github.com/formatjs/formatjs/issues/4404) ([2195fc0](https://github.com/formatjs/formatjs/commit/2195fc0bd37bce263752d8d497a2d5865a4f373a)) - by @longlho
* **@formatjs/cli-lib:** make glimmer stuff external ([cc4432d](https://github.com/formatjs/formatjs/commit/cc4432dfa5c305590bce51253c4e2ee1c301ca95)) - by @longlho

### Features

* **@formatjs/cli-lib:** add support for gts, gjs and hbs files. ([1693515](https://github.com/formatjs/formatjs/commit/1693515a03278a3cfff5a16a9c7ca708c8a0e54e)) - by @kiwiupover

## [6.3.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.3.7...@formatjs/cli-lib@6.3.8) (2024-03-27)

### Bug Fixes

* **@formatjs/cli-lib:** fix issue with vue 3.4 ([56dd02c](https://github.com/formatjs/formatjs/commit/56dd02c0d52b3869386bc23a1a31b4c629ae327c)), closes [#4379](https://github.com/formatjs/formatjs/issues/4379) - by @longlho

## [6.3.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.3.6...@formatjs/cli-lib@6.3.7) (2024-03-24)

### Bug Fixes

* **@formatjs/cli-lib:** onMsgExtracted / onMetaExtracted not getting called ([#4345](https://github.com/formatjs/formatjs/issues/4345)) ([837b2d3](https://github.com/formatjs/formatjs/commit/837b2d37cfee01e404f565376a41c442b60f5b98)) - by @adbl

## [6.3.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.3.5...@formatjs/cli-lib@6.3.6) (2024-01-26)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.3.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.3.4...@formatjs/cli-lib@6.3.5) (2024-01-16)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.3.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.3.3...@formatjs/cli-lib@6.3.4) (2024-01-16)

### Bug Fixes

* **@formatjs/cli-lib:** make `serialize` optional in Formatter ([4f10339](https://github.com/formatjs/formatjs/commit/4f103395cd2d7225840b3844169a0cc65b1a7c3a)) - by @longlho

## [6.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.3.2...@formatjs/cli-lib@6.3.3) (2023-11-14)

### Bug Fixes

* **@formatjs/intl-durationformat:** add polyfill detector + docs ([d6d237a](https://github.com/formatjs/formatjs/commit/d6d237a2ffca73d5e3824df17bf5ebf7e7b135a8)) - by @

## [6.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.3.1...@formatjs/cli-lib@6.3.2) (2023-11-12)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.3.0...@formatjs/cli-lib@6.3.1) (2023-11-06)

**Note:** Version bump only for package @formatjs/cli-lib

# [6.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.2.0...@formatjs/cli-lib@6.3.0) (2023-10-16)

### Features

* **eslint-plugin-formatjs:** upgrade typescript-eslint packages ([a3c7310](https://github.com/formatjs/formatjs/commit/a3c7310fa4e7a37c9a482b9060fb1937d37d8d96))

# [6.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.1.5...@formatjs/cli-lib@6.2.0) (2023-09-18)

### Bug Fixes

* **@formatjs/cli-lib:** try catch vue script parsing, fix [#4136](https://github.com/formatjs/formatjs/issues/4136) ([7a8fc8d](https://github.com/formatjs/formatjs/commit/7a8fc8d3808e727094f0333172a2c7c7161921cb))
* **@formatjs/cli:** upgrade vue deps ([166d7ba](https://github.com/formatjs/formatjs/commit/166d7baf62d494bd879293e0cb8ce94d8cc0c90f))

### Features

* **@formatjs/cli:** allow formatter to provide custom serialization fn, fix [#4149](https://github.com/formatjs/formatjs/issues/4149) ([6331408](https://github.com/formatjs/formatjs/commit/6331408bae53d09245b9bc91824aa5bb8bccfe44))

## [6.1.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.1.4...@formatjs/cli-lib@6.1.5) (2023-09-10)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.1.3...@formatjs/cli-lib@6.1.4) (2023-09-07)

### Bug Fixes

* **deps:** update dependency @types/estree to v1 ([#4091](https://github.com/formatjs/formatjs/issues/4091)) ([d5efee4](https://github.com/formatjs/formatjs/commit/d5efee4c23df51daa0db47b6f6ee624550d9f8d5))

## [6.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.1.2...@formatjs/cli-lib@6.1.3) (2023-06-12)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.1.1...@formatjs/cli-lib@6.1.2) (2023-06-06)

**Note:** Version bump only for package @formatjs/cli-lib

## [6.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.1.0...@formatjs/cli-lib@6.1.1) (2023-05-01)

**Note:** Version bump only for package @formatjs/cli-lib

# [6.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.0.3...@formatjs/cli-lib@6.1.0) (2023-04-17)

### Features

* upgrade TS support to v5 ([2c43dc1](https://github.com/formatjs/formatjs/commit/2c43dc1275d7ca940fae80419e3d6e4143bfbfef))

## [6.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.0.2...@formatjs/cli-lib@6.0.3) (2023-02-25)

### Bug Fixes

* **@formatjs/cli-lib:** fix typos in the message compilation conflict error message ([2d7bd51](https://github.com/formatjs/formatjs/commit/2d7bd516d7e6fc85d3e208bac390d81396d43d17))

## [6.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.0.1...@formatjs/cli-lib@6.0.2) (2023-02-20)

### Bug Fixes

* **@formatjs/cli:** drop node requirement to 16 ([447dee8](https://github.com/formatjs/formatjs/commit/447dee816f343634b7573e91ddf94d17206fec1e))

## [6.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@6.0.0...@formatjs/cli-lib@6.0.1) (2023-02-20)

**Note:** Version bump only for package @formatjs/cli-lib

# [6.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.13...@formatjs/cli-lib@6.0.0) (2023-01-31)

* feat!(@formatjs/cli-lib): repurpose en-XB for bidi pseudo locale (#3978) ([32628df](https://github.com/formatjs/formatjs/commit/32628df8bdadc65c0417880fa923c2c0e9efe39e)), closes [#3978](https://github.com/formatjs/formatjs/issues/3978)

### BREAKING CHANGES

* `en-XA` is a pseudo locale for accented and lengthned English with markers, and `en-XB` is now a bidi pseudo locale.

## [5.1.13](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.12...@formatjs/cli-lib@5.1.13) (2023-01-30)

**Note:** Version bump only for package @formatjs/cli-lib

## [5.1.12](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.11...@formatjs/cli-lib@5.1.12) (2022-12-20)

### Bug Fixes

* **@formatjs/cli-lib:** actually fix incorrect xx-HA generation ([#3945](https://github.com/formatjs/formatjs/issues/3945)) ([10f4799](https://github.com/formatjs/formatjs/commit/10f4799c913444651687cc7b6d16aec9f7d5a1ad))

## [5.1.11](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.10...@formatjs/cli-lib@5.1.11) (2022-12-19)

### Bug Fixes

* **@formatjs/cli-lib:** fix incorrect xx-HA generation ([#3944](https://github.com/formatjs/formatjs/issues/3944)) ([884bf45](https://github.com/formatjs/formatjs/commit/884bf45cece7d7fd4c6141267dfb07775f1fbe24))

## [5.1.10](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.8...@formatjs/cli-lib@5.1.10) (2022-12-15)

**Note:** Version bump only for package @formatjs/cli-lib

## [5.1.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.7...@formatjs/cli-lib@5.1.8) (2022-12-15)

### Bug Fixes

* **@formatjs/cli-lib:** fix incorrect en-LS generation that may drop the last chunk ([#3935](https://github.com/formatjs/formatjs/issues/3935)) ([ba78f91](https://github.com/formatjs/formatjs/commit/ba78f91bdaa84da7863b4b9169b11ca276e85d64))

## [5.1.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.6...@formatjs/cli-lib@5.1.7) (2022-12-02)

**Note:** Version bump only for package @formatjs/cli-lib

## [5.1.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.4...@formatjs/cli-lib@5.1.6) (2022-12-01)

**Note:** Version bump only for package @formatjs/cli-lib

## [5.1.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.4...@formatjs/cli-lib@5.1.5) (2022-12-01)

**Note:** Version bump only for package @formatjs/cli-lib

## [5.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.3...@formatjs/cli-lib@5.1.4) (2022-11-29)

**Note:** Version bump only for package @formatjs/cli-lib

## [5.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.2...@formatjs/cli-lib@5.1.3) (2022-10-17)

**Note:** Version bump only for package @formatjs/cli-lib

## [5.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.1...@formatjs/cli-lib@5.1.2) (2022-10-13)

**Note:** Version bump only for package @formatjs/cli-lib

## [5.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.1.0...@formatjs/cli-lib@5.1.1) (2022-09-28)

### Reverts

* Revert "chore(deps): bump chalk from 4.1.2 to 5.0.1 (#3794)" ([f1af8b1](https://github.com/formatjs/formatjs/commit/f1af8b13433d1d98ed55addf5450dcafa4b8bdae)), closes [#3794](https://github.com/formatjs/formatjs/issues/3794)

# [5.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.0.8...@formatjs/cli-lib@5.1.0) (2022-08-27)

### Features

* **@formatjs/ts-transformer:** support TypeScript 4.7 syntax ([#3764](https://github.com/formatjs/formatjs/issues/3764)) ([1b3388e](https://github.com/formatjs/formatjs/commit/1b3388e9344de3a948068f5cf449341c1eb597a8))

### Reverts

* Revert "chore(deps-dev): bump commander from 8.3.0 to 9.4.0 (#3772)" ([f45a2f7](https://github.com/formatjs/formatjs/commit/f45a2f743f84dc83b44ebc12d6e15959c9d70ab0)), closes [#3772](https://github.com/formatjs/formatjs/issues/3772)

## [5.0.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.0.7...@formatjs/cli-lib@5.0.8) (2022-08-21)

**Note:** Version bump only for package @formatjs/cli-lib

## [5.0.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.0.6...@formatjs/cli-lib@5.0.7) (2022-08-18)

**Note:** Version bump only for package @formatjs/cli-lib

## [5.0.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.0.5...@formatjs/cli-lib@5.0.6) (2022-08-08)

### Bug Fixes

* **@formatjs/cli-lib:** formatter path on Windows ([#3741](https://github.com/formatjs/formatjs/issues/3741)) ([2ce952c](https://github.com/formatjs/formatjs/commit/2ce952c29cdc2ab5a913243ef89af7885463d8ad))

## [5.0.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.0.4...@formatjs/cli-lib@5.0.5) (2022-07-19)

### Bug Fixes

* **@formatjs/cli-lib:** only compare stringified descriptions ([b99a9dc](https://github.com/formatjs/formatjs/commit/b99a9dc4be8ff786ccb4e91e830203437d60083d))

## [5.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli-lib@5.0.3...@formatjs/cli-lib@5.0.4) (2022-07-16)

### Bug Fixes

* **@formatjs/cli:** fix publishing issue ([f110227](https://github.com/formatjs/formatjs/commit/f110227c7bb1c34d150d91a3a52513cf59c6f494))

## 5.0.3 (2022-07-16)

### Bug Fixes

* **@formatjs/cli-lib:** introduce @formatjs/cli-lib as @formatjs/cli Node API ([7c4ebef](https://github.com/formatjs/formatjs/commit/7c4ebef00a6ac2a197b5007e328306bc8e00b445)), closes [#3625](https://github.com/formatjs/formatjs/issues/3625)

## [5.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@5.0.1...@formatjs/cli@5.0.2) (2022-06-06)

**Note:** Version bump only for package @formatjs/cli

## [5.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@5.0.0...@formatjs/cli@5.0.1) (2022-05-20)

### Bug Fixes

* **@formatjs/cli:** fix description obj serialization, fix [#3575](https://github.com/formatjs/formatjs/issues/3575) ([248c962](https://github.com/formatjs/formatjs/commit/248c962bd5a07864163c203361df830ff36babc2))

# [5.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.8.4...@formatjs/cli@5.0.0) (2022-05-19)

### Bug Fixes

* **react-intl:** fix type issue with react18, fix [#3550](https://github.com/formatjs/formatjs/issues/3550) ([2567b93](https://github.com/formatjs/formatjs/commit/2567b932c5d18b097a43842563046c20ce0c49f1))

### Features

* **@formatjs/cli:** package CLI into a single file ([1760787](https://github.com/formatjs/formatjs/commit/176078792894d18b0af72ce1f413f25835f7eb44)), closes [#3547](https://github.com/formatjs/formatjs/issues/3547)
* **@formatjs/cli:** set minimum node version to 16.5 ([8397a67](https://github.com/formatjs/formatjs/commit/8397a67d1d67c8c1ab73020f434562ed3cb88643)), closes [#3602](https://github.com/formatjs/formatjs/issues/3602)

### BREAKING CHANGES

* **@formatjs/cli:** we push @vue/compiler-core out to `peerDependencies` so if u use vue u should pull this in manuallywip on packaging cli.
* **@formatjs/cli:** set minimum node version to 16.5

## [4.8.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.8.3...@formatjs/cli@4.8.4) (2022-04-27)

**Note:** Version bump only for package @formatjs/cli

## [4.8.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.8.2...@formatjs/cli@4.8.3) (2022-03-26)

**Note:** Version bump only for package @formatjs/cli

## [4.8.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.8.1...@formatjs/cli@4.8.2) (2022-02-06)

**Note:** Version bump only for package @formatjs/cli

## [4.8.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.8.0...@formatjs/cli@4.8.1) (2022-01-24)

**Note:** Version bump only for package @formatjs/cli

# [4.8.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.7.1...@formatjs/cli@4.8.0) (2022-01-20)

### Features

* **@formatjs/cli:** extract object-type description from message, fix [#3373](https://github.com/formatjs/formatjs/issues/3373) ([d463673](https://github.com/formatjs/formatjs/commit/d463673ac28ae1b63de7854fd03febe65da3ec35))

## [4.7.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.7.0...@formatjs/cli@4.7.1) (2022-01-09)

**Note:** Version bump only for package @formatjs/cli

# [4.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.6.1...@formatjs/cli@4.7.0) (2022-01-03)

### Features

* **@formatjs/cli:** support multiple files compilation, fix [#3327](https://github.com/formatjs/formatjs/issues/3327) ([fed426b](https://github.com/formatjs/formatjs/commit/fed426b645af3e06b877298b08b0333b54e9f485))

## [4.6.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.6.0...@formatjs/cli@4.6.1) (2022-01-03)

### Bug Fixes

* **@formatjs/cli:** add vue to dependencies ([4bbdbbd](https://github.com/formatjs/formatjs/commit/4bbdbbdc3891e94a396fd9e648e1f5d944a1a620)), closes [#3324](https://github.com/formatjs/formatjs/issues/3324)

# [4.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.5.1...@formatjs/cli@4.6.0) (2022-01-03)

### Features

* **@formatjs/cli:** use vue/compiler-src instead of separate @vue/compiler-sfc ([e9d526f](https://github.com/formatjs/formatjs/commit/e9d526f7e6aaa3036b4236afdb6e4d573fa895d0))

## [4.5.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.5.0...@formatjs/cli@4.5.1) (2022-01-03)

**Note:** Version bump only for package @formatjs/cli

# [4.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.4.0...@formatjs/cli@4.5.0) (2021-12-01)

### Features

* support TS 4.5, fix [#3276](https://github.com/formatjs/formatjs/issues/3276) ([31e0699](https://github.com/formatjs/formatjs/commit/31e069972aa16e14532531b9e597cff73a3f4897))

# [4.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.3.2...@formatjs/cli@4.4.0) (2021-10-22)

### Features

* **@formatjs/cli:** upgrade to TS 4.4 ([4fec415](https://github.com/formatjs/formatjs/commit/4fec41533617c3e62101512fa06850cf56c43358))

## [4.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.3.1...@formatjs/cli@4.3.2) (2021-10-17)

### Bug Fixes

* **@formatjs/cli:** fix help text for --additional-component-names, fix [#3208](https://github.com/formatjs/formatjs/issues/3208) ([ed6cb55](https://github.com/formatjs/formatjs/commit/ed6cb558eac05f0606d8807b48d31aec815abab0))

## [4.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.3.0...@formatjs/cli@4.3.1) (2021-09-27)

**Note:** Version bump only for package @formatjs/cli

# [4.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.33...@formatjs/cli@4.3.0) (2021-09-26)

### Features

* **@formatjs/cli:** upgrade vue libs, handle script setup, fix [#3181](https://github.com/formatjs/formatjs/issues/3181) ([a7b2960](https://github.com/formatjs/formatjs/commit/a7b296088367d1eeea3b142f0651920ffc2bc505))

## [4.2.33](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.32...@formatjs/cli@4.2.33) (2021-08-24)

**Note:** Version bump only for package @formatjs/cli

## [4.2.32](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.31...@formatjs/cli@4.2.32) (2021-08-21)

### Bug Fixes

* **@formatjs/cli:** fix async process.stderr issue, close [#3125](https://github.com/formatjs/formatjs/issues/3125) ([4f4633e](https://github.com/formatjs/formatjs/commit/4f4633e1e87a4b90dfbcf688b8657dc0c6498a61))
* **@formatjs/ts-transformer:** use console.error to avoid async process.stderr issue ([b7886a9](https://github.com/formatjs/formatjs/commit/b7886a9552c62b1c4e311cf74960fbec6ccb3a05))

## [4.2.31](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.30...@formatjs/cli@4.2.31) (2021-08-15)

**Note:** Version bump only for package @formatjs/cli

## [4.2.30](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.29...@formatjs/cli@4.2.30) (2021-08-06)

**Note:** Version bump only for package @formatjs/cli

## [4.2.29](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.28...@formatjs/cli@4.2.29) (2021-07-24)

**Note:** Version bump only for package @formatjs/cli

## [4.2.28](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.27...@formatjs/cli@4.2.28) (2021-07-23)

### Bug Fixes

* **@formatjs/cli:** bump fast-glob to 3.2.7 ([#3060](https://github.com/formatjs/formatjs/issues/3060)) ([9cba510](https://github.com/formatjs/formatjs/commit/9cba5106abe747c6c60ab19c4ba23858d8992b60))

## [4.2.27](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.26...@formatjs/cli@4.2.27) (2021-07-06)

### Bug Fixes

* **@formatjs/cli:** force @formatjs/ts-transformer to use CLI TS version, fix [#3022](https://github.com/formatjs/formatjs/issues/3022) ([5294e5b](https://github.com/formatjs/formatjs/commit/5294e5ba1142c48a7961dd2ce25d059469c36205))

## [4.2.26](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.25...@formatjs/cli@4.2.26) (2021-07-06)

### Bug Fixes

* **@formatjs/cli:** stringify opts when log debug msg ([243cac8](https://github.com/formatjs/formatjs/commit/243cac8839afab27007d00c97c690f2a5cb98dd3))

## [4.2.25](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.24...@formatjs/cli@4.2.25) (2021-07-04)

### Bug Fixes

* **@formatjs/cli:** add more debugging stmts throughout ([f95e54e](https://github.com/formatjs/formatjs/commit/f95e54e1be77b02be929040a76bb327565d928dd))

## [4.2.24](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.23...@formatjs/cli@4.2.24) (2021-06-30)

### Bug Fixes

* **@formatjs/cli:** fix vue attr parsing, fix [#3018](https://github.com/formatjs/formatjs/issues/3018) ([413c855](https://github.com/formatjs/formatjs/commit/413c8557adce878eeda926d5346000ab32b36e3a))

## [4.2.23](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.22...@formatjs/cli@4.2.23) (2021-06-27)

### Bug Fixes

* **@formatjs/cli:** extract from vue directive as well, fix [#3003](https://github.com/formatjs/formatjs/issues/3003) ([f5577cd](https://github.com/formatjs/formatjs/commit/f5577cdb01d67196d275797a2208fd3212fd91a5))

## [4.2.22](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.21...@formatjs/cli@4.2.22) (2021-06-26)

**Note:** Version bump only for package @formatjs/cli

## [4.2.21](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.20...@formatjs/cli@4.2.21) (2021-06-21)

**Note:** Version bump only for package @formatjs/cli

## [4.2.20](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.19...@formatjs/cli@4.2.20) (2021-06-09)

**Note:** Version bump only for package @formatjs/cli

## [4.2.19](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.18...@formatjs/cli@4.2.19) (2021-06-05)

**Note:** Version bump only for package @formatjs/cli

## [4.2.18](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.17...@formatjs/cli@4.2.18) (2021-06-04)

**Note:** Version bump only for package @formatjs/cli

## [4.2.17](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.16...@formatjs/cli@4.2.17) (2021-06-01)

**Note:** Version bump only for package @formatjs/cli

## [4.2.16](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.15...@formatjs/cli@4.2.16) (2021-05-23)

**Note:** Version bump only for package @formatjs/cli

## [4.2.15](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.14...@formatjs/cli@4.2.15) (2021-05-20)

**Note:** Version bump only for package @formatjs/cli

## [4.2.14](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.13...@formatjs/cli@4.2.14) (2021-05-17)

**Note:** Version bump only for package @formatjs/cli

## [4.2.13](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.12...@formatjs/cli@4.2.13) (2021-05-14)

### Bug Fixes

* **@formatjs/cli:** add newline to extracted file, fix [#2803](https://github.com/formatjs/formatjs/issues/2803) ([9fbf2af](https://github.com/formatjs/formatjs/commit/9fbf2af73d1c6a8765f66403758e583365720e2a))

## [4.2.12](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.11...@formatjs/cli@4.2.12) (2021-05-10)

**Note:** Version bump only for package @formatjs/cli

## [4.2.11](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.10...@formatjs/cli@4.2.11) (2021-05-02)

**Note:** Version bump only for package @formatjs/cli

## [4.2.10](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.9...@formatjs/cli@4.2.10) (2021-04-26)

**Note:** Version bump only for package @formatjs/cli

## [4.2.9](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.8...@formatjs/cli@4.2.9) (2021-04-26)

**Note:** Version bump only for package @formatjs/cli

## [4.2.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.7...@formatjs/cli@4.2.8) (2021-04-21)

**Note:** Version bump only for package @formatjs/cli

## [4.2.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.6...@formatjs/cli@4.2.7) (2021-04-12)

**Note:** Version bump only for package @formatjs/cli

## [4.2.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.5...@formatjs/cli@4.2.6) (2021-04-04)

**Note:** Version bump only for package @formatjs/cli

## [4.2.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.4...@formatjs/cli@4.2.5) (2021-04-03)

**Note:** Version bump only for package @formatjs/cli

## [4.2.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.3...@formatjs/cli@4.2.4) (2021-03-30)

### Bug Fixes

* **@formatjs/cli:** remove unnecessary type definition ([#2776](https://github.com/formatjs/formatjs/issues/2776)) ([32b8ebc](https://github.com/formatjs/formatjs/commit/32b8ebca5d989b7683b3b6b2e06aefff31959e29))

## [4.2.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.2...@formatjs/cli@4.2.3) (2021-03-30)

**Note:** Version bump only for package @formatjs/cli

## [4.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.1...@formatjs/cli@4.2.2) (2021-03-28)

**Note:** Version bump only for package @formatjs/cli

## [4.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.2.0...@formatjs/cli@4.2.1) (2021-03-28)

**Note:** Version bump only for package @formatjs/cli

# [4.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.1.1...@formatjs/cli@4.2.0) (2021-03-28)

### Features

* **@formatjs/cli:** add --flatten option ([9b4efd8](https://github.com/formatjs/formatjs/commit/9b4efd864ad65824dca4b0633d3ba9f495442e71))

## [4.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.1.0...@formatjs/cli@4.1.1) (2021-03-27)

### Bug Fixes

* **@formatjs/cli:** fix missing dep ([498fa5e](https://github.com/formatjs/formatjs/commit/498fa5e9b6f161b46019543eb0c07866f3c46cf0))

# [4.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@4.0.0...@formatjs/cli@4.1.0) (2021-03-27)

### Features

* **@formatjs/cli:** switch parser to @formatjs/icu-messageformat-parser (6x faster) ([5e1da21](https://github.com/formatjs/formatjs/commit/5e1da211d005a3ef667eb5ee5348b9f84ab57cad))

# [4.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.2.0...@formatjs/cli@4.0.0) (2021-03-26)

### Bug Fixes

* **@formatjs/cli:** fix pseudo locale compilation for tag element, fix [#2744](https://github.com/formatjs/formatjs/issues/2744) ([0f42927](https://github.com/formatjs/formatjs/commit/0f42927e6cbd32fa46a54462113cf916cb7d9636))

### Features

* **@formatjs/cli:** change default value for idInterpolationPattern to [sha512:contenthash:base64:6] in order to avoid hash collisions happening with [contenthash:5] ([d8d361c](https://github.com/formatjs/formatjs/commit/d8d361ca5844d99020d11ef83c6d93aa6423f69f))

### BREAKING CHANGES

* **@formatjs/cli:** If you do not set the id pattern explicitly this will generate new IDs in your language files

# [3.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.1.6...@formatjs/cli@3.2.0) (2021-03-15)

### Features

* **@formatjs/cli:** add `--skip-errors` to skip messages with errors when compiling ([#2704](https://github.com/formatjs/formatjs/issues/2704)) ([8962e78](https://github.com/formatjs/formatjs/commit/8962e78fbf6fd5e8628b60eeecb813f61ad524ed))
* **cli:** add new pseudo locale en-XB ([#2708](https://github.com/formatjs/formatjs/issues/2708)) ([18bd4d7](https://github.com/formatjs/formatjs/commit/18bd4d76cf2c41854eaac3a4ef3e9e11e63182d0))

## [3.1.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.1.5...@formatjs/cli@3.1.6) (2021-03-01)

**Note:** Version bump only for package @formatjs/cli

## [3.1.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.1.4...@formatjs/cli@3.1.5) (2021-02-25)

### Bug Fixes

* bump tslib version dep ([37577d2](https://github.com/formatjs/formatjs/commit/37577d22bf28d23de1d8013ba0047cf221ad8840)), closes [#2645](https://github.com/formatjs/formatjs/issues/2645)

## [3.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.1.3...@formatjs/cli@3.1.4) (2021-02-25)

**Note:** Version bump only for package @formatjs/cli

## [3.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.1.2...@formatjs/cli@3.1.3) (2021-02-22)

**Note:** Version bump only for package @formatjs/cli

## [3.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.1.1...@formatjs/cli@3.1.2) (2021-02-21)

**Note:** Version bump only for package @formatjs/cli

## [3.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.1.0...@formatjs/cli@3.1.1) (2021-02-21)

**Note:** Version bump only for package @formatjs/cli

# [3.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.0.5...@formatjs/cli@3.1.0) (2021-02-13)

### Features

* **@formatjs/cli:** support preserving whitespace and newlines ([a1b31bd](https://github.com/formatjs/formatjs/commit/a1b31bdd5ab203db463a101dbb3ae06a76cac7a3))

## [3.0.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.0.4...@formatjs/cli@3.0.5) (2021-01-27)

**Note:** Version bump only for package @formatjs/cli

## [3.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.0.3...@formatjs/cli@3.0.4) (2021-01-26)

**Note:** Version bump only for package @formatjs/cli

## [3.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.0.2...@formatjs/cli@3.0.3) (2021-01-25)

**Note:** Version bump only for package @formatjs/cli

## [3.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.0.1...@formatjs/cli@3.0.2) (2021-01-22)

### Bug Fixes

* **@formatjs/cli:** add string_format:icu config to smartling formatter ([#2528](https://github.com/formatjs/formatjs/issues/2528)) ([eec1c6f](https://github.com/formatjs/formatjs/commit/eec1c6faa406fc28257976f1ef2c10b75e6b4d19)), closes [#2526](https://github.com/formatjs/formatjs/issues/2526)

## [3.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@3.0.0...@formatjs/cli@3.0.1) (2021-01-05)

**Note:** Version bump only for package @formatjs/cli

# [3.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.15.0...@formatjs/cli@3.0.0) (2021-01-04)

### Features

* **@formatjs/cli:** remove --extract-from-format-message-call ([0c12d18](https://github.com/formatjs/formatjs/commit/0c12d183c7a69c713fbfe59804668c88da9012f6))

### BREAKING CHANGES

* **@formatjs/cli:** This has been on by default for a while. We're removing
it and making it permanent.

# [2.15.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.14.0...@formatjs/cli@2.15.0) (2021-01-04)

### Features

* **babel-plugin-formatjs:** rename babel-plugin-react-intl to babel-plugin-formatjs ([c9357b7](https://github.com/formatjs/formatjs/commit/c9357b7968c3c7e5c9335ff0058e47da0cb5c6c7))

# [2.14.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.18...@formatjs/cli@2.14.0) (2021-01-04)

### Features

* **@formatjs/cli:** support .vue SFC files ([24d6d1b](https://github.com/formatjs/formatjs/commit/24d6d1bb7a770d9298675d74a365b14147a2f229))

## [2.13.18](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.17...@formatjs/cli@2.13.18) (2021-01-02)

**Note:** Version bump only for package @formatjs/cli

## [2.13.17](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.16...@formatjs/cli@2.13.17) (2021-01-01)

**Note:** Version bump only for package @formatjs/cli

## [2.13.16](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.15...@formatjs/cli@2.13.16) (2020-12-17)

**Note:** Version bump only for package @formatjs/cli

## [2.13.15](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.14...@formatjs/cli@2.13.15) (2020-11-27)

**Note:** Version bump only for package @formatjs/cli

## [2.13.14](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.13...@formatjs/cli@2.13.14) (2020-11-26)

**Note:** Version bump only for package @formatjs/cli

## [2.13.13](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.12...@formatjs/cli@2.13.13) (2020-11-20)

**Note:** Version bump only for package @formatjs/cli

## [2.13.12](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.11...@formatjs/cli@2.13.12) (2020-11-12)

**Note:** Version bump only for package @formatjs/cli

## [2.13.11](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.10...@formatjs/cli@2.13.11) (2020-11-10)

**Note:** Version bump only for package @formatjs/cli

## [2.13.10](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.9...@formatjs/cli@2.13.10) (2020-11-09)

**Note:** Version bump only for package @formatjs/cli

## [2.13.9](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.8...@formatjs/cli@2.13.9) (2020-11-09)

### Bug Fixes

* **@formatjs/cli:** fix help link ([ac15a3f](https://github.com/formatjs/formatjs/commit/ac15a3f955ececfaa0adff4198718eba7e8dc1b0))

## [2.13.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.7...@formatjs/cli@2.13.8) (2020-11-05)

**Note:** Version bump only for package @formatjs/cli

## [2.13.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.6...@formatjs/cli@2.13.7) (2020-11-05)

### Bug Fixes

* **@formatjs/cli:** lock down monorepo dep version ([3bed9c1](https://github.com/formatjs/formatjs/commit/3bed9c12c8b5dfc05b05808b91f3b8a55b23f3e8))

## [2.13.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.5...@formatjs/cli@2.13.6) (2020-11-04)

**Note:** Version bump only for package @formatjs/cli

## [2.13.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.4...@formatjs/cli@2.13.5) (2020-10-28)

**Note:** Version bump only for package @formatjs/cli

## [2.13.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.3...@formatjs/cli@2.13.4) (2020-10-27)

**Note:** Version bump only for package @formatjs/cli

## [2.13.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.2...@formatjs/cli@2.13.3) (2020-10-25)

**Note:** Version bump only for package @formatjs/cli

## [2.13.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.1...@formatjs/cli@2.13.2) (2020-10-10)

**Note:** Version bump only for package @formatjs/cli

## [2.13.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.13.0...@formatjs/cli@2.13.1) (2020-10-08)

**Note:** Version bump only for package @formatjs/cli

# [2.13.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.12.0...@formatjs/cli@2.13.0) (2020-10-01)

### Features

* **@formatjs/cli:** add support for pseudo-locales, fix [#2165](https://github.com/formatjs/formatjs/issues/2165) ([015bbdb](https://github.com/formatjs/formatjs/commit/015bbdb53c1e9661fb9a5df9e31a74dde9a7ecfb))

# [2.12.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.11.3...@formatjs/cli@2.12.0) (2020-09-25)

### Features

* **@formatjs/cli:** allow custom Formatter with Node API ([#2143](https://github.com/formatjs/formatjs/issues/2143)) ([c9886ab](https://github.com/formatjs/formatjs/commit/c9886abb1b79ad6fb5cb74c36db377030ca058b0))

## [2.11.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.11.2...@formatjs/cli@2.11.3) (2020-09-18)

**Note:** Version bump only for package @formatjs/cli

## [2.11.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.11.1...@formatjs/cli@2.11.2) (2020-09-12)

**Note:** Version bump only for package @formatjs/cli

## [2.11.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.11.0...@formatjs/cli@2.11.1) (2020-09-11)

### Bug Fixes

* **@formatjs/cli:** fix calling extract programmatically without idInterpolationPattern ([#2084](https://github.com/formatjs/formatjs/issues/2084)) ([cb904cf](https://github.com/formatjs/formatjs/commit/cb904cfbefa27db778313a39fb14b9cdf147d58b))

# [2.11.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.10.0...@formatjs/cli@2.11.0) (2020-09-09)

### Features

* **@formatjs/cli:** catch issue w/ TS transpilation, fix [#2044](https://github.com/formatjs/formatjs/issues/2044) ([ceb0bf8](https://github.com/formatjs/formatjs/commit/ceb0bf8a58c13fe6811bc35191018ee1c431484a))

# [2.10.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.9.0...@formatjs/cli@2.10.0) (2020-09-09)

### Features

* **@formatjs/cli:** add meta to messages, fix [#2074](https://github.com/formatjs/formatjs/issues/2074) ([585bc66](https://github.com/formatjs/formatjs/commit/585bc66c9ad182a10680466e148fdc4e7e388319))

# [2.9.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.8.0...@formatjs/cli@2.9.0) (2020-09-03)

### Features

* **@formatjs/cli:** support template literal, trim trailing/leading spaces, newlines & ([8a52eb5](https://github.com/formatjs/formatjs/commit/8a52eb567a5f83d36f33bb0dac4961a69cf341b5)), closes [#2028](https://github.com/formatjs/formatjs/issues/2028)

# [2.8.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.13...@formatjs/cli@2.8.0) (2020-08-30)

### Features

* **@formatjs/cli:** add more debugging info to extraction, fix [#2044](https://github.com/formatjs/formatjs/issues/2044) ([20b832e](https://github.com/formatjs/formatjs/commit/20b832e9e778aa4d115c4bcb154dd7bb412a6b7d))
* **@formatjs/cli:** upgrade TS to 4.0 ([ec0bd47](https://github.com/formatjs/formatjs/commit/ec0bd47f13ad3c1c38b3f7e72b9fca8ee784f591))

## [2.7.13](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.12...@formatjs/cli@2.7.13) (2020-08-28)

### Bug Fixes

* **@formatjs/cli:** add more debug info when message validation errors out, fix [#2029](https://github.com/formatjs/formatjs/issues/2029) ([5b31bab](https://github.com/formatjs/formatjs/commit/5b31babf5a873dec7232a1640a83e64dfa8d3bee))

## [2.7.12](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.11...@formatjs/cli@2.7.12) (2020-08-25)

**Note:** Version bump only for package @formatjs/cli

## [2.7.11](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.10...@formatjs/cli@2.7.11) (2020-08-22)

**Note:** Version bump only for package @formatjs/cli

## [2.7.10](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.9...@formatjs/cli@2.7.10) (2020-08-21)

**Note:** Version bump only for package @formatjs/cli

## [2.7.9](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.8...@formatjs/cli@2.7.9) (2020-08-20)

### Bug Fixes

* **@formatjs/cli:** fix fast-glob path join, fix [#2009](https://github.com/formatjs/formatjs/issues/2009) ([fca70be](https://github.com/formatjs/formatjs/commit/fca70bec380569bf92553d884e226aa26a610267))

## [2.7.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.7...@formatjs/cli@2.7.8) (2020-08-20)

### Bug Fixes

* bump intl-messageformat-parser ([8bbfa04](https://github.com/formatjs/formatjs/commit/8bbfa047da159662700b7e500879da20e54c0f0b))

## [2.7.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.6...@formatjs/cli@2.7.7) (2020-08-19)

**Note:** Version bump only for package @formatjs/cli

## [2.7.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.5...@formatjs/cli@2.7.6) (2020-08-19)

**Note:** Version bump only for package @formatjs/cli

## [2.7.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.4...@formatjs/cli@2.7.5) (2020-08-18)

**Note:** Version bump only for package @formatjs/cli

## [2.7.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.3...@formatjs/cli@2.7.4) (2020-08-17)

**Note:** Version bump only for package @formatjs/cli

## [2.7.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.2...@formatjs/cli@2.7.3) (2020-08-14)

### Bug Fixes

* **@formatjs/cli:** fix formatter path resolution, fix [#1969](https://github.com/formatjs/formatjs/issues/1969) ([d6ec6ca](https://github.com/formatjs/formatjs/commit/d6ec6ca48f4401bbc071556e5debe14dca7f5775))

## [2.7.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.1...@formatjs/cli@2.7.2) (2020-08-14)

**Note:** Version bump only for package @formatjs/cli

## [2.7.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.7.0...@formatjs/cli@2.7.1) (2020-08-14)

**Note:** Version bump only for package @formatjs/cli

# [2.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.6.0...@formatjs/cli@2.7.0) (2020-08-13)

### Features

* **@formatjs/cli:** switch from glob to fast-glob ([6fc7bfb](https://github.com/formatjs/formatjs/commit/6fc7bfb925b6a6374c11dba79629f95371c02bc8))

# [2.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.5.0...@formatjs/cli@2.6.0) (2020-08-09)

### Features

* **@formatjs/cli:** add compile-folder command, fix [#1938](https://github.com/formatjs/formatjs/issues/1938) ([46b21bb](https://github.com/formatjs/formatjs/commit/46b21bb9bb58bf06ecb7692338a5a9e7f29fc9ae))

# [2.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.4.0...@formatjs/cli@2.5.0) (2020-08-09)

### Features

* **@formatjs/cli:** add extract & compile to public API, fix [#1939](https://github.com/formatjs/formatjs/issues/1939) ([ca4aa5a](https://github.com/formatjs/formatjs/commit/ca4aa5aa4df807013c38f38079513f53b879e870))

# [2.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.3.2...@formatjs/cli@2.4.0) (2020-08-08)

### Features

* **@formatjs/cli:** allow compile to take in a glob pattern also ([cb36802](https://github.com/formatjs/formatjs/commit/cb36802d143353f8ce9765e11adb163fc0eeec01))

## [2.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.3.1...@formatjs/cli@2.3.2) (2020-08-07)

**Note:** Version bump only for package @formatjs/cli

## [2.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.3.0...@formatjs/cli@2.3.1) (2020-08-06)

**Note:** Version bump only for package @formatjs/cli

# [2.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.2.0...@formatjs/cli@2.3.0) (2020-08-02)

### Features

* **@formatjs/cli:** add builtin formatter for smartling ([cd36f27](https://github.com/formatjs/formatjs/commit/cd36f277aa2728c4bea0a1fa8d751f2ef5792708))
* **@formatjs/cli:** add builtin formatter for transifex ([db3955e](https://github.com/formatjs/formatjs/commit/db3955ec43e748d3702943c241a6aa4fc6274335))
* **@formatjs/cli:** add lokalise, crowdin, lingohub, phrase formatter ([ebada90](https://github.com/formatjs/formatjs/commit/ebada90d8078561244cd3cab326336c358a3e366))

# [2.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.1.1...@formatjs/cli@2.2.0) (2020-08-01)

### Features

* **@formatjs/cli:** Add --format option to control JSON output shape, ([1d984e6](https://github.com/formatjs/formatjs/commit/1d984e6aee7848b1a1c95d70e21279d3f049a086)), closes [#1907](https://github.com/formatjs/formatjs/issues/1907)

## [2.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.1.0...@formatjs/cli@2.1.1) (2020-07-30)

### Bug Fixes

* **@formatjs/cli:** remove mention of --messages-dir from help message, fix [#1899](https://github.com/formatjs/formatjs/issues/1899) ([0e40dab](https://github.com/formatjs/formatjs/commit/0e40dab9ceafc428a144a6ef70acb85110571645))

# [2.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.0.1...@formatjs/cli@2.1.0) (2020-07-30)

### Bug Fixes

* **@formatjs/cli:** use `readJSONSync` instead of `require` ([#1895](https://github.com/formatjs/formatjs/issues/1895)) ([5eed1e5](https://github.com/formatjs/formatjs/commit/5eed1e5a5ad14156b409b29cd621ff3e27933049)), closes [#1896](https://github.com/formatjs/formatjs/issues/1896)

### Features

* **@formatjs/cli:** add `line`/`col` to extracted messages, fix [#1897](https://github.com/formatjs/formatjs/issues/1897) ([bf9d694](https://github.com/formatjs/formatjs/commit/bf9d6947e0863516e52c1ba8e27709607d1967a8))
* **@formatjs/cli:** rm dead --output-empty-json option ([d1760dd](https://github.com/formatjs/formatjs/commit/d1760dd8d810867d48077f0623d7cb7f30698c5f))

## [2.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@2.0.0...@formatjs/cli@2.0.1) (2020-07-29)

**Note:** Version bump only for package @formatjs/cli

# [2.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.11.0...@formatjs/cli@2.0.0) (2020-07-25)

### Features

* **@formatjs/cli:** add `compile` command ([0ecf8b1](https://github.com/formatjs/formatjs/commit/0ecf8b12f875b224f292c3a40e05d8f4e6521024))
* **@formatjs/cli:** modify output JSON schema ([457d30b](https://github.com/formatjs/formatjs/commit/457d30b509c13a1fc6ea3c55e92c381676bcc281))
* **@formatjs/cli:** revamp underlying extraction ([0b0c810](https://github.com/formatjs/formatjs/commit/0b0c8108573ba4a0f74fdac1abe78c9f36f0e3db))

### BREAKING CHANGES

* **@formatjs/cli:** The old output JSON messages used to be a
`MessageDescriptor[]`. This format isn't friendly to translation vendors
so we've changed it to `Record<string, Omit<MessageDescriptor, 'id'>>`.
For example:
```json
{
  "fjk13": {
    "defaultMessage": "a message",
    "description": "a description",
    "start": 0,
    "end": 20
  }
}
```
* **@formatjs/cli:** Remove `--messages-dir` option. This was primarily used
to eagerly write out output in the babel plugin since we don't know when
the execution will be done. This is not the case with the CLI.
`--out-file` should be used instead.
* **@formatjs/cli:** Remove `--module-source-name` option. This is not used.

# [1.11.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.10.7...@formatjs/cli@1.11.0) (2020-07-24)

### Features

* **@formatjs/cli:** default --extract-from-format-message-call to true ([1340e03](https://github.com/formatjs/formatjs/commit/1340e034ac25949af6bf65b498d9f5dd4327fb9b))

## [1.10.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.10.6...@formatjs/cli@1.10.7) (2020-07-21)

**Note:** Version bump only for package @formatjs/cli

## [1.10.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.10.5...@formatjs/cli@1.10.6) (2020-07-17)

**Note:** Version bump only for package @formatjs/cli

## [1.10.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.10.4...@formatjs/cli@1.10.5) (2020-07-16)

**Note:** Version bump only for package @formatjs/cli

## [1.10.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.10.3...@formatjs/cli@1.10.4) (2020-07-15)

**Note:** Version bump only for package @formatjs/cli

## [1.10.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.10.1...@formatjs/cli@1.10.3) (2020-07-14)

**Note:** Version bump only for package @formatjs/cli

## [1.10.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.10.1...@formatjs/cli@1.10.2) (2020-07-14)

**Note:** Version bump only for package @formatjs/cli

## [1.10.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.10.0...@formatjs/cli@1.10.1) (2020-07-14)

**Note:** Version bump only for package @formatjs/cli

# [1.10.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.9.3...@formatjs/cli@1.10.0) (2020-07-14)

### Features

* publish ([b6e3465](https://github.com/formatjs/formatjs/commit/b6e3465ac95b3fa481f3c89f077a66ac004f7c27))

## [1.9.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.9.3...@formatjs/cli@1.9.4) (2020-07-09)

**Note:** Version bump only for package @formatjs/cli

## [1.9.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.9.2...@formatjs/cli@1.9.3) (2020-07-03)

**Note:** Version bump only for package @formatjs/cli

## [1.9.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.9.1...@formatjs/cli@1.9.2) (2020-07-03)

**Note:** Version bump only for package @formatjs/cli

## [1.9.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.9.0...@formatjs/cli@1.9.1) (2020-07-03)

**Note:** Version bump only for package @formatjs/cli

# [1.9.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.8.3...@formatjs/cli@1.9.0) (2020-07-01)

### Features

* **@formatjs/ts-transformer:** move interpolate-name here ([232d190](https://github.com/formatjs/formatjs/commit/232d190df037b81a88c6b0147a82b586b5ed7fb3))

## [1.8.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.8.2...@formatjs/cli@1.8.3) (2020-06-26)

**Note:** Version bump only for package @formatjs/cli

## [1.8.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.8.1...@formatjs/cli@1.8.2) (2020-06-23)

**Note:** Version bump only for package @formatjs/cli

## [1.8.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.8.0...@formatjs/cli@1.8.1) (2020-06-23)

**Note:** Version bump only for package @formatjs/cli

# [1.8.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.7.5...@formatjs/cli@1.8.0) (2020-06-20)

### Features

* **@formatjs/cli:** add a check for duplicated keys in different files ([#1711](https://github.com/formatjs/formatjs/issues/1711)) ([b6c720e](https://github.com/formatjs/formatjs/commit/b6c720eafaf4799f04768965280c018611e2f258))

## [1.7.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.7.4...@formatjs/cli@1.7.5) (2020-06-06)

**Note:** Version bump only for package @formatjs/cli

## [1.7.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.7.3...@formatjs/cli@1.7.4) (2020-06-06)

**Note:** Version bump only for package @formatjs/cli

## [1.7.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.7.2...@formatjs/cli@1.7.3) (2020-06-04)

### Bug Fixes

* **@formatjs/intl-utils:** don't export interpolateName from index ([72f1566](https://github.com/formatjs/formatjs/commit/72f15662b321046fd3092bb917934790eb6803a6)), closes [#1700](https://github.com/formatjs/formatjs/issues/1700)

## [1.7.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.7.1...@formatjs/cli@1.7.2) (2020-06-04)

### Bug Fixes

* **@formatjs/ts-transformer:** remove loader-utils dep ([927b3bc](https://github.com/formatjs/formatjs/commit/927b3bc79eea2ea6f0adb7e7008587f9d630a7de))

## [1.7.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.7.0...@formatjs/cli@1.7.1) (2020-06-04)

### Bug Fixes

* **@formatjs/cli:** fix ID gen issue when description is undefined ([547d5b9](https://github.com/formatjs/formatjs/commit/547d5b90381c6b8690fd03d69c8c52de2eb859d4))

# [1.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.22...@formatjs/cli@1.7.0) (2020-06-04)

### Bug Fixes

* **@formatjs/cli:** Change default hashing to a longer & stronger hash ([0bb8358](https://github.com/formatjs/formatjs/commit/0bb835804c75c8124c3fdf5921ccdf0dfdb4af8f))

### Features

* **@formatjs/intl-utils:** Add interpolateName ([4d09912](https://github.com/formatjs/formatjs/commit/4d09912e55c79a5246f18fe69c3646b7deb04f1b))

## [1.6.22](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.21...@formatjs/cli@1.6.22) (2020-06-03)

**Note:** Version bump only for package @formatjs/cli

## [1.6.21](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.20...@formatjs/cli@1.6.21) (2020-05-28)

**Note:** Version bump only for package @formatjs/cli

## [1.6.20](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.19...@formatjs/cli@1.6.20) (2020-05-27)

**Note:** Version bump only for package @formatjs/cli

## [1.6.19](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.18...@formatjs/cli@1.6.19) (2020-05-25)

**Note:** Version bump only for package @formatjs/cli

## [1.6.18](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.17...@formatjs/cli@1.6.18) (2020-05-23)

**Note:** Version bump only for package @formatjs/cli

## [1.6.17](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.16...@formatjs/cli@1.6.17) (2020-05-23)

**Note:** Version bump only for package @formatjs/cli

## [1.6.16](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.15...@formatjs/cli@1.6.16) (2020-05-21)

**Note:** Version bump only for package @formatjs/cli

## [1.6.15](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.14...@formatjs/cli@1.6.15) (2020-05-21)

**Note:** Version bump only for package @formatjs/cli

## [1.6.14](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.13...@formatjs/cli@1.6.14) (2020-05-16)

### Bug Fixes

* **@formatjs/cli:** add chalk as a dep ([#1676](https://github.com/formatjs/formatjs/issues/1676)) ([61799ee](https://github.com/formatjs/formatjs/commit/61799eeff25731af924bd6246d95f03db1943507)), closes [#1673](https://github.com/formatjs/formatjs/issues/1673)

## [1.6.13](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.12...@formatjs/cli@1.6.13) (2020-05-08)

**Note:** Version bump only for package @formatjs/cli

## [1.6.12](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.11...@formatjs/cli@1.6.12) (2020-05-07)

### Bug Fixes

* **@formatjs/cli:** add @babel/core as a peer dep ([#1659](https://github.com/formatjs/formatjs/issues/1659)) ([758996d](https://github.com/formatjs/formatjs/commit/758996dc130e731a5b5d2a8aed6c40d36cb2ac1b))

## [1.6.11](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.10...@formatjs/cli@1.6.11) (2020-05-06)

**Note:** Version bump only for package @formatjs/cli

## [1.6.10](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.9...@formatjs/cli@1.6.10) (2020-05-05)

**Note:** Version bump only for package @formatjs/cli

## 1.6.9 (2020-04-28)

**Note:** Version bump only for package @formatjs/cli

## [1.6.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.7...@formatjs/cli@1.6.8) (2020-04-25)

### Bug Fixes

* **@formatjs/cli:** fix `throws` option not being passed to main method ([#665](https://github.com/formatjs/formatjs/issues/665)) ([04023b2](https://github.com/formatjs/formatjs/commit/04023b223ece9414e5f635e0f12e62ba3b8aa968))

## [1.6.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.6...@formatjs/cli@1.6.7) (2020-04-24)

### Bug Fixes

* **eslint-plugin-formatjs:** add missing dep ([776390e](https://github.com/formatjs/formatjs/commit/776390e9d6cb3bc1eef07b2e92057136cfe95b76))

## [1.6.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.5...@formatjs/cli@1.6.6) (2020-04-20)

**Note:** Version bump only for package @formatjs/cli

## [1.6.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.4...@formatjs/cli@1.6.5) (2020-04-15)

### Bug Fixes

* **@formatjs/cli:** fix ID generation when description is undefined ([a31c2f2](https://github.com/formatjs/formatjs/commit/a31c2f2c20fd76d72ec77e987d666706be52fe6c))

## [1.6.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.3...@formatjs/cli@1.6.4) (2020-04-14)

### Bug Fixes

* clean up tsbuildinfo before full build ([c301ca0](https://github.com/formatjs/formatjs/commit/c301ca02e0c319a0eb03921533053f0334ae5df1))

## [1.6.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.2...@formatjs/cli@1.6.3) (2020-04-13)

**Note:** Version bump only for package @formatjs/cli

## [1.6.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.1...@formatjs/cli@1.6.2) (2020-04-12)

### Bug Fixes

* **@formatjs/cli:** do not read from stdin if glob pattern is pr… ([#632](https://github.com/formatjs/formatjs/issues/632)) ([54a7aea](https://github.com/formatjs/formatjs/commit/54a7aea5f6afd5e2e656b040b4b8b7eff0566bb7))
* **@formatjs/cli:** ignore configFile, fix [#631](https://github.com/formatjs/formatjs/issues/631) ([ff09a5f](https://github.com/formatjs/formatjs/commit/ff09a5f9290c054badd4fbdd03c7ee8af5681bd0))

## [1.6.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.6.0...@formatjs/cli@1.6.1) (2020-04-12)

**Note:** Version bump only for package @formatjs/cli

# [1.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.5.0...@formatjs/cli@1.6.0) (2020-04-11)

### Features

* **@formatjs/cli:** add support for pragma ([b6c8352](https://github.com/formatjs/formatjs/commit/b6c8352f5181bcb1adbb520cca01191527bc20bb))

# [1.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.4.2...@formatjs/cli@1.5.0) (2020-04-11)

### Features

* **@formatjs/cli:** add --throws option to prevent throwing on a single file ([7539936](https://github.com/formatjs/formatjs/commit/75399368f6ddd591b3fbe9c3ed6d9a30bea3586f))

## [1.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.4.1...@formatjs/cli@1.4.2) (2020-04-11)

### Bug Fixes

* **@formatjs/cli:** export raw extraction method that returns all messages ([45fc546](https://github.com/formatjs/formatjs/commit/45fc5464e05a30071d4f058a66de35f5f0a08e43))

## [1.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.4.0...@formatjs/cli@1.4.1) (2020-04-11)

### Bug Fixes

* **@formatjs/cli:** fix main entry point in package.json ([884bf89](https://github.com/formatjs/formatjs/commit/884bf8901b4673542cfa5bcb42c60457cb42715f))

# [1.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.3.3...@formatjs/cli@1.4.0) (2020-04-11)

### Features

* **@formatjs/cli:** export extracting API ([08db726](https://github.com/formatjs/formatjs/commit/08db7261721137a1a275fd2c29a0633c19034fd3))

## [1.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.3.2...@formatjs/cli@1.3.3) (2020-03-30)

**Note:** Version bump only for package @formatjs/cli

## [1.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.3.1...@formatjs/cli@1.3.2) (2020-03-29)

**Note:** Version bump only for package @formatjs/cli

## [1.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.3.0...@formatjs/cli@1.3.1) (2020-03-22)

**Note:** Version bump only for package @formatjs/cli

# [1.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.2.0...@formatjs/cli@1.3.0) (2020-03-18)

### Features

* **@formatjs/cli:** add --output-empty-json option ([3106618](https://github.com/formatjs/formatjs/commit/3106618cbcb14eb7b1c63084b47b16a80737092d))

# [1.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.22...@formatjs/cli@1.2.0) (2020-03-18)

### Features

* **@formatjs/cli:** Add option to ignore a glob of files ([#564](https://github.com/formatjs/formatjs/issues/564)) ([843d82b](https://github.com/formatjs/formatjs/commit/843d82b2190458deab2f4393cb854cc4d36f6dfc))

## [1.1.22](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.21...@formatjs/cli@1.1.22) (2020-03-05)

**Note:** Version bump only for package @formatjs/cli

## [1.1.21](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.19...@formatjs/cli@1.1.21) (2020-03-04)

**Note:** Version bump only for package @formatjs/cli

## [1.1.20](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.19...@formatjs/cli@1.1.20) (2020-01-27)

**Note:** Version bump only for package @formatjs/cli

## [1.1.19](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.18...@formatjs/cli@1.1.19) (2020-01-22)

**Note:** Version bump only for package @formatjs/cli

## [1.1.18](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.17...@formatjs/cli@1.1.18) (2020-01-09)

**Note:** Version bump only for package @formatjs/cli

## [1.1.17](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.16...@formatjs/cli@1.1.17) (2020-01-08)

**Note:** Version bump only for package @formatjs/cli

## [1.1.16](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.15...@formatjs/cli@1.1.16) (2020-01-06)

**Note:** Version bump only for package @formatjs/cli

## [1.1.15](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.14...@formatjs/cli@1.1.15) (2019-12-27)

### Bug Fixes

* **@formatjs/cli:** allow optionalChaining parser, fix [#404](https://github.com/formatjs/formatjs/issues/404) ([1af4607](https://github.com/formatjs/formatjs/commit/1af460783db71bfc7bf0e3f935a020473fcb093d))

## [1.1.14](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.13...@formatjs/cli@1.1.14) (2019-12-27)

### Bug Fixes

* **@formatjs/cli:** glob files instead of relying on shell, fix [#383](https://github.com/formatjs/formatjs/issues/383) ([c7e1a6a](https://github.com/formatjs/formatjs/commit/c7e1a6af5f6334c6fdf18fd3cd29b81c411cbfd2))

## [1.1.13](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.12...@formatjs/cli@1.1.13) (2019-12-26)

**Note:** Version bump only for package @formatjs/cli

## [1.1.12](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.11...@formatjs/cli@1.1.12) (2019-12-04)

**Note:** Version bump only for package @formatjs/cli

## [1.1.11](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.10...@formatjs/cli@1.1.11) (2019-12-02)

**Note:** Version bump only for package @formatjs/cli

## [1.1.10](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.9...@formatjs/cli@1.1.10) (2019-12-01)

**Note:** Version bump only for package @formatjs/cli

## [1.1.9](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.8...@formatjs/cli@1.1.9) (2019-11-26)

**Note:** Version bump only for package @formatjs/cli

## [1.1.8](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.7...@formatjs/cli@1.1.8) (2019-11-25)

**Note:** Version bump only for package @formatjs/cli

## [1.1.7](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.6...@formatjs/cli@1.1.7) (2019-11-25)

**Note:** Version bump only for package @formatjs/cli

## [1.1.6](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.5...@formatjs/cli@1.1.6) (2019-11-23)

**Note:** Version bump only for package @formatjs/cli

## [1.1.5](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.4...@formatjs/cli@1.1.5) (2019-11-21)

**Note:** Version bump only for package @formatjs/cli

## [1.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.3...@formatjs/cli@1.1.4) (2019-11-20)

### Bug Fixes

* **lint:** fix lint config and rerun ([041eb99](https://github.com/formatjs/formatjs/commit/041eb99706164048b5b8ce7079955897ce27ed70))

## [1.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.2...@formatjs/cli@1.1.3) (2019-11-11)

### Bug Fixes

* **@formatjs/cli:** remove Node engines restrictions ([e55efe9](https://github.com/formatjs/formatjs/commit/e55efe90edc8859b89978b2b8bd99c41c17c291f))

## [1.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.1...@formatjs/cli@1.1.2) (2019-11-10)

**Note:** Version bump only for package @formatjs/cli

## [1.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.1.0...@formatjs/cli@1.1.1) (2019-11-05)

**Note:** Version bump only for package @formatjs/cli

# [1.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.0.1...@formatjs/cli@1.1.0) (2019-11-01)

### Bug Fixes

* **@formatjs/cli:** Add support for parsing class properties ([1714bf9](https://github.com/formatjs/formatjs/commit/1714bf9d9abfc31458222e0922ef57baa1f38787))

### Features

* **@formatjs/cli:** add --outFile & --idInterpolationPattern ([0c5e675](https://github.com/formatjs/formatjs/commit/0c5e675ed38f18987674a875fa6ed908ce907fc9))

## [1.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.0.1...@formatjs/cli@1.0.2) (2019-10-31)

### Bug Fixes

* **@formatjs/cli:** Add support for parsing class properties ([1714bf9](https://github.com/formatjs/formatjs/commit/1714bf9d9abfc31458222e0922ef57baa1f38787))

## [1.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/cli@1.0.0...@formatjs/cli@1.0.1) (2019-10-31)

### Bug Fixes

* **@formatjs/cli:** add preset-env so we can parse latest syntax ([6495011](https://github.com/formatjs/formatjs/commit/64950113027da769a83d2e43e71ceccac1af2184))

# [1.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/cli@0.1.2...@formatjs/cli@1.0.0) (2019-10-31)

### Features

* **babel-plugin-react-intl:** remove enforceDescription and enforceDefaultMessage ([72ff434](https://github.com/formatjs/formatjs/commit/72ff4345170f9b240f7331aa6fa36df96a8c823b))

### BREAKING CHANGES

* **babel-plugin-react-intl:** We want to move things like `enforceDescription` and
`enforceDefaultMessage` to the new eslint-plugin-formatjs instead of
using this babel plugin for linting.
feat(@formatjs/cli): Remove enforceDescription and enforceDefaultMessage

## 0.1.2 (2019-10-30)

**Note:** Version bump only for package @formatjs/cli

## 0.1.1 (2019-10-30)

**Note:** Version bump only for package @formatjs/cli
