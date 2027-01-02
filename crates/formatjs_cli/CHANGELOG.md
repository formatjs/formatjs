# Changelog

## [2.1.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v2.0.0...formatjs_cli_v2.1.0) (2027-01-02)


### Features

* **@formatjs/cli:** compile catalogs in batch against a source catalog ([#8706](https://github.com/formatjs/formatjs/issues/8706)) ([415acd7](https://github.com/formatjs/formatjs/commit/415acd718b5c0a8344a3378da8f8f905784bd096))


### Bug Fixes

* **@formatjs/cli:** keep the other messages of a file when one can't be flattened ([#8726](https://github.com/formatjs/formatjs/issues/8726)) ([e6319d7](https://github.com/formatjs/formatjs/commit/e6319d777409dc297be4c2938a89a593ed56140b))
* **@formatjs/icu-skeleton-parser:** keep the hour of j skeletons in precompiled messages ([#8718](https://github.com/formatjs/formatjs/issues/8718)) ([e6d0932](https://github.com/formatjs/formatjs/commit/e6d09322fdafdfb2901fe0b4489997b1b5530551))
* **formatjs_cli:** don't enter ignored folders in extract and verify ([#8747](https://github.com/formatjs/formatjs/issues/8747)) ([e517d42](https://github.com/formatjs/formatjs/commit/e517d42e7f6dafb77419b003a63f289a7f3ed484))
* **formatjs_cli:** keep the case of variable names in verify errors ([#8741](https://github.com/formatjs/formatjs/issues/8741)) ([cd5350d](https://github.com/formatjs/formatjs/commit/cd5350d4461556153c405aa87d0d2ef05a4504cf))
* **formatjs_cli:** match globs without a folder in compile ([#8721](https://github.com/formatjs/formatjs/issues/8721)) ([42671db](https://github.com/formatjs/formatjs/commit/42671db750d41051b62496665659c9feeb05f04b))
* **formatjs_cli:** normalize whitespace in concatenated messages ([#8737](https://github.com/formatjs/formatjs/issues/8737)) ([e6f58d3](https://github.com/formatjs/formatjs/commit/e6f58d3f34ce52feeb4c69802c6b6ec377156045))
* **formatjs_cli:** read Vue and Svelte scripts up to their closing tag ([#8714](https://github.com/formatjs/formatjs/issues/8714)) ([d86ea3b](https://github.com/formatjs/formatjs/commit/d86ea3bae47ae4e68a015eb6c0d757c034ce0d82))
* **formatjs_cli:** report conflicting variable types in verify instead of aborting ([#8720](https://github.com/formatjs/formatjs/issues/8720)) ([e3eda02](https://github.com/formatjs/formatjs/commit/e3eda02dd97c786d965c8d106edd15a307da6565))
* make bazel test //... pass on macOS ([#8730](https://github.com/formatjs/formatjs/issues/8730)) ([dc594b1](https://github.com/formatjs/formatjs/commit/dc594b115b14e1aec8377e54b9a171a5a44b2ec4))
* standardize object description ID generation across extractors ([#8735](https://github.com/formatjs/formatjs/issues/8735)) ([73479f9](https://github.com/formatjs/formatjs/commit/73479f91a1454dde9b5432736955682ac15b110a))


### Performance Improvements

* **@formatjs/unplugin:** run the source transform in native code ([#8708](https://github.com/formatjs/formatjs/issues/8708)) ([2918172](https://github.com/formatjs/formatjs/commit/2918172bdf95db83da3c5f7bbb972f3ad9a6da26))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 2.0.3 to 2.0.4
    * formatjs_icu_skeleton_parser bumped from 0.2.0 to 0.2.1
    * formatjs_linter bumped from 1.0.0 to 1.0.1

## [2.0.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.20.2...formatjs_cli_v2.0.0) (2026-12-29)


### ⚠ BREAKING CHANGES

* HTML entities in JSX attributes, such as `defaultMessage="Fish &amp; chips"`, are now decoded the way JSX compilers decode them before message IDs are generated ([#8682](https://github.com/formatjs/formatjs/issues/8682)). Generated IDs change for messages with such entities. Upgrade `formatjs extract` (`@formatjs/cli`, `@formatjs/cli-lib` or `formatjs_cli`), `@formatjs/ts-transformer` and `@formatjs/unplugin` together, then extract messages again and update translation catalogs. The `enforce-id` rule in `formatjs_linter` expects the new IDs.

### Features

* **@formatjs/cli-lib:** support --no-follow-links in both CLIs ([#8666](https://github.com/formatjs/formatjs/issues/8666)) ([baca3c6](https://github.com/formatjs/formatjs/commit/baca3c641affd1185be08ff9832ea1b586af5555))


### Bug Fixes

* **@formatjs/ts-transformer:** decode entities in JSX attributes in all extractors ([#8682](https://github.com/formatjs/formatjs/issues/8682)) ([50dede0](https://github.com/formatjs/formatjs/commit/50dede02c241015ae751d624667803176d4a7182)), closes [#8671](https://github.com/formatjs/formatjs/issues/8671)
* **deps:** update ruff to v0.17.8 ([#8608](https://github.com/formatjs/formatjs/issues/8608)) ([d4c4056](https://github.com/formatjs/formatjs/commit/d4c4056734cc7d26748743a0b588cdb8a40bc7a1))
* **deps:** update rust crate walkdir to v3 ([#8464](https://github.com/formatjs/formatjs/issues/8464)) ([e632386](https://github.com/formatjs/formatjs/commit/e6323867c2d0c2320a6b80fd994841419396a4b7))


### Documentation

* add migration notes for JSX entity decoding in message IDs ([#8684](https://github.com/formatjs/formatjs/issues/8684)) ([eb39aaa](https://github.com/formatjs/formatjs/commit/eb39aaa130c6b3bebe1603a632da7188245614e2))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 2.0.1 to 2.0.3
    * formatjs_icu_skeleton_parser bumped from 0.1.3 to 0.2.0
    * formatjs_linter bumped from 0.8.1 to 1.0.0

## [1.20.2](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.20.1...formatjs_cli_v1.20.2) (2026-12-22)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.8.0 to 0.8.1

## [1.20.1](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.20.0...formatjs_cli_v1.20.1) (2026-12-22)


### Bug Fixes

* **formatjs_cli:** preserve type-aware disable directives during lint --fix ([#8568](https://github.com/formatjs/formatjs/issues/8568)) ([c250ac8](https://github.com/formatjs/formatjs/commit/c250ac885d361858e8de4f8d1f8922e83cef10a5))

## [1.20.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.19.0...formatjs_cli_v1.20.0) (2026-12-21)


### Features

* **formatjs_linter:** report and autofix unused formatjs-disable directives ([#8566](https://github.com/formatjs/formatjs/issues/8566)) ([6f11f7a](https://github.com/formatjs/formatjs/commit/6f11f7aaae786382ab458911b93e7522b1c7075c))


### Bug Fixes

* **deps:** update oxc to 0.163 ([#8563](https://github.com/formatjs/formatjs/issues/8563)) ([abcc078](https://github.com/formatjs/formatjs/commit/abcc078a379a2fb3191dc534c78cafda103ff918))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.7.0 to 0.8.0

## [1.19.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.18.0...formatjs_cli_v1.19.0) (2026-12-20)


### Features

* **formatjs_linter:** add no-hardcoded-locale and no-unlocalized-sort rules ([#8546](https://github.com/formatjs/formatjs/issues/8546)) ([27f12a2](https://github.com/formatjs/formatjs/commit/27f12a2814426080432277f837e50ffd9b027575))
* **formatjs_linter:** add no-manual-plural and no-hardcoded-currency rules ([#8551](https://github.com/formatjs/formatjs/issues/8551)) ([f4ef9b7](https://github.com/formatjs/formatjs/commit/f4ef9b7be292ed387b3313896212ec88c9d00ec1))
* **formatjs_linter:** add no-native-locale-format and no-message-concat rules ([#8541](https://github.com/formatjs/formatjs/issues/8541)) ([2826959](https://github.com/formatjs/formatjs/commit/28269595c8817bba28874d51ddba06ad48d94e5c))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.6.0 to 0.7.0

## [1.18.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.17.2...formatjs_cli_v1.18.0) (2026-12-20)


### Features

* **formatjs_linter:** support JSONC comments and trailing commas in linter config ([#8537](https://github.com/formatjs/formatjs/issues/8537)) ([09133aa](https://github.com/formatjs/formatjs/commit/09133aad3113a7d8547372c41fb7bd30bdae49dd))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.5.0 to 0.6.0

## [1.17.2](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.17.1...formatjs_cli_v1.17.2) (2026-12-20)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.4.1 to 0.5.0

## [1.17.1](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.17.0...formatjs_cli_v1.17.1) (2026-12-19)


### Bug Fixes

* **formatjs_linter:** eagerly initialize tsrs checker pool to prevent parallel deadlock ([#8530](https://github.com/formatjs/formatjs/issues/8530)) ([d693399](https://github.com/formatjs/formatjs/commit/d6933993f8e35afcb2d1b2fd9add2c7467872e14))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.4.0 to 0.4.1

## [1.17.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.16.0...formatjs_cli_v1.17.0) (2026-12-19)


### Features

* **formatjs_linter:** add default-on type-aware linting via tsrs ([#8528](https://github.com/formatjs/formatjs/issues/8528)) ([8ed8da8](https://github.com/formatjs/formatjs/commit/8ed8da808612c5e324b7996da628cef76a20f771))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.3.1 to 0.4.0

## [1.16.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.15.1...formatjs_cli_v1.16.0) (2026-12-18)


### Features

* **@formatjs/cli-lib:** wire verify, compileFolder, and extract native bindings ([#8504](https://github.com/formatjs/formatjs/issues/8504)) ([50f7c7e](https://github.com/formatjs/formatjs/commit/50f7c7e8bddcd37673ef61b932b4a4676f2de3d0))
* **formatjs_cli:** add native Rust extractors for vue, svelte, hbs, gts/gjs ([#8503](https://github.com/formatjs/formatjs/issues/8503)) ([e485d19](https://github.com/formatjs/formatjs/commit/e485d1913ca7c509b309a81d0e48d86747e32c32))


### Bug Fixes

* **deps:** update ruff to v0.17.7 ([#8507](https://github.com/formatjs/formatjs/issues/8507)) ([912d477](https://github.com/formatjs/formatjs/commit/912d47763c26bdb9ffd99627458e6531edb2a59d))

## [1.15.1](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.15.0...formatjs_cli_v1.15.1) (2026-12-16)


### Performance Improvements

* **formatjs_cli:** use mimalloc on non-Windows and fast-path enforce-message-types ([#8482](https://github.com/formatjs/formatjs/issues/8482)) ([746cf4a](https://github.com/formatjs/formatjs/commit/746cf4a7e8ba21cdb7f591c50d2cde7efc0e004d))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.3.0 to 0.3.1

## [1.15.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.14.1...formatjs_cli_v1.15.0) (2026-12-16)


### Features

* **formatjs_cli:** support generateTypes in lint command ([#8481](https://github.com/formatjs/formatjs/issues/8481)) ([190a9d5](https://github.com/formatjs/formatjs/commit/190a9d5a7e58ee5e16ed525ad2a6fffa07f217d5))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.2.1 to 0.3.0

## [1.14.1](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.14.0...formatjs_cli_v1.14.1) (2026-12-15)


### Bug Fixes

* **formatjs_linter:** cache compiled glob regexes and skip node_modules/.git ([#8475](https://github.com/formatjs/formatjs/issues/8475)) ([6c13327](https://github.com/formatjs/formatjs/commit/6c13327105c31bd2061ea2bf986e8e964203f9a7))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.2.0 to 0.2.1

## [1.14.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.13.3...formatjs_cli_v1.14.0) (2026-12-15)


### Features

* **formatjs_linter:** add native Rust linter crate and formatjs lint subcommand ([#8468](https://github.com/formatjs/formatjs/issues/8468)) ([453cd9a](https://github.com/formatjs/formatjs/commit/453cd9a2e15a110dd5124633604d0e4efe35d7f7))
* **formatjs_linter:** support oxlintrc overrides, ignorePatterns, and inline disable directives ([#8472](https://github.com/formatjs/formatjs/issues/8472)) ([85aeb60](https://github.com/formatjs/formatjs/commit/85aeb6081c0ba04dcbbbdea295ee712ae11d2c3d))


### Bug Fixes

* **deps:** update oxc to 0.162 ([#8458](https://github.com/formatjs/formatjs/issues/8458)) ([24e2eba](https://github.com/formatjs/formatjs/commit/24e2eba33b50e64e59080eb764ba5adedf3bb897))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_linter bumped from 0.1.0 to 0.2.0

## [1.13.3](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.13.2...formatjs_cli_v1.13.3) (2026-12-07)


### Bug Fixes

* **deps:** update oxc to 0.161 ([#8383](https://github.com/formatjs/formatjs/issues/8383)) ([db9fa6c](https://github.com/formatjs/formatjs/commit/db9fa6ce2ffdf80bf8910adac95f15c13e423fed))

## [1.13.2](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.13.1...formatjs_cli_v1.13.2) (2026-12-01)


### Bug Fixes

* **deps:** update oxc to 0.160 ([#8277](https://github.com/formatjs/formatjs/issues/8277)) ([090e8b1](https://github.com/formatjs/formatjs/commit/090e8b1b95f8e49a588dd01962f0d43c466082da))
* **deps:** update ruff to v0.17.6 ([#8252](https://github.com/formatjs/formatjs/issues/8252)) ([a977eb8](https://github.com/formatjs/formatjs/commit/a977eb87cb14c42f22007caf1e23d4c01978a99d))

## [1.13.1](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.13.0...formatjs_cli_v1.13.1) (2026-11-23)


### Bug Fixes

* **deps:** update oxc to 0.159 ([#8151](https://github.com/formatjs/formatjs/issues/8151)) ([72f0968](https://github.com/formatjs/formatjs/commit/72f09683b65fa1610d9e7f136ac81a7fd5bbc835))

## [1.13.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.12.0...formatjs_cli_v1.13.0) (2026-11-23)


### Features

* **formatjs_cli:** reject unused Android plural quantities ([#8139](https://github.com/formatjs/formatjs/issues/8139)) ([d30bfd2](https://github.com/formatjs/formatjs/commit/d30bfd2b7648ea687fc7e76d8eaad449c9de6f03))


### Bug Fixes

* **deps:** update ruff to v0.17.5 ([#8047](https://github.com/formatjs/formatjs/issues/8047)) ([a02bfab](https://github.com/formatjs/formatjs/commit/a02bfabd7657e54102ea1656620195685c752327))

## [1.12.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.11.1...formatjs_cli_v1.12.0) (2026-11-17)


### Features

* **formatjs_cli:** preserve Android entities in structural equality ([#8030](https://github.com/formatjs/formatjs/issues/8030)) ([bd69221](https://github.com/formatjs/formatjs/commit/bd692214ef6c565db67cc65efed4e92d5ae99884))
* **formatjs_cli:** verify Android markup and resource references ([#8031](https://github.com/formatjs/formatjs/issues/8031)) ([a3c1096](https://github.com/formatjs/formatjs/commit/a3c10961cd699ea321775e1ca1808d0a2416f285))
* **formatjs_cli:** verify native Android string resources ([#8028](https://github.com/formatjs/formatjs/issues/8028)) ([f621d2f](https://github.com/formatjs/formatjs/commit/f621d2fa45ee3b1c7c2c6d8f4760840b2d74a441))

## [1.11.1](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.11.0...formatjs_cli_v1.11.1) (2026-11-17)


### Bug Fixes

* **deps:** update oxc to 0.158 ([#8013](https://github.com/formatjs/formatjs/issues/8013)) ([974671e](https://github.com/formatjs/formatjs/commit/974671e26756f03036b53e64660652a955468dcf))
* **deps:** update ruff to v0.17.4 ([#7924](https://github.com/formatjs/formatjs/issues/7924)) ([895b6d8](https://github.com/formatjs/formatjs/commit/895b6d8f1bb6f3a3632e03d3570539d55c0d4bbe))

## [1.11.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.10.2...formatjs_cli_v1.11.0) (2026-11-12)


### Features

* **@formatjs/cli:** verify native Apple string resources ([#7922](https://github.com/formatjs/formatjs/issues/7922)) ([f747e83](https://github.com/formatjs/formatjs/commit/f747e8315af5a1835d04664f1e4ecb826ce30cbb))


### Bug Fixes

* **deps:** update oxc to 0.157 ([#7905](https://github.com/formatjs/formatjs/issues/7905)) ([ecf9930](https://github.com/formatjs/formatjs/commit/ecf99300cb4b89dcb6c463ff644886b8d80bd665))

## [1.10.2](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.10.1...formatjs_cli_v1.10.2) (2026-11-09)


### Bug Fixes

* **deps:** update oxc to 0.156 ([#7855](https://github.com/formatjs/formatjs/issues/7855)) ([07c8a0e](https://github.com/formatjs/formatjs/commit/07c8a0e50001649ddf01ae07b47c446652245b1c))

## [1.10.1](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.10.0...formatjs_cli_v1.10.1) (2026-11-08)


### Bug Fixes

* **@formatjs/icu-messageformat-parser:** preserve literal escapes with rawValue ([#7891](https://github.com/formatjs/formatjs/issues/7891)) ([2b4c635](https://github.com/formatjs/formatjs/commit/2b4c6354e7ab8f5b58415eb89bb0620a45d25701))
* **deps:** update ruff to v0.17.3 ([#7852](https://github.com/formatjs/formatjs/issues/7852)) ([43756f9](https://github.com/formatjs/formatjs/commit/43756f961c72e432a4ea6f27ba4978ce7ea549d3))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 2.0.0 to 2.0.1
    * formatjs_icu_skeleton_parser bumped from 0.1.2 to 0.1.3

## [1.10.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.9.0...formatjs_cli_v1.10.0) (2026-10-31)


### Features

* **@formatjs/cli-lib:** add Intel Mac and Windows ARM64 bindings ([#7843](https://github.com/formatjs/formatjs/issues/7843)) ([aafb8e0](https://github.com/formatjs/formatjs/commit/aafb8e0292223cf889e2cd75d4ae5a897c188da2))

## [1.9.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.8.3...formatjs_cli_v1.9.0) (2026-10-31)


### Features

* **@formatjs/cli:** validate Java printf and Xcode catalogs ([#7833](https://github.com/formatjs/formatjs/issues/7833)) ([89096b1](https://github.com/formatjs/formatjs/commit/89096b101c8f995945d17d826669722e4b12b06a))


### Bug Fixes

* **deps:** update oxc to 0.155 ([#7699](https://github.com/formatjs/formatjs/issues/7699)) ([4020f7b](https://github.com/formatjs/formatjs/commit/4020f7bb30329a10749a730d80e337d48f4180d3))
* **deps:** update ruff to v0.17.2 ([#7809](https://github.com/formatjs/formatjs/issues/7809)) ([32ee585](https://github.com/formatjs/formatjs/commit/32ee585634358e1772c78efe54ac2e7bea7f99c8))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 1.1.1 to 2.0.0
    * formatjs_apple_printf_parser bumped from 0.1.0 to 0.2.0
    * formatjs_java_printf_parser bumped from 0.1.0 to 0.2.0

## [1.8.3](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.8.2...formatjs_cli_v1.8.3) (2026-10-27)


### Bug Fixes

* **@formatjs/unplugin:** evaluate local message constants with OXC ([#7686](https://github.com/formatjs/formatjs/issues/7686)) ([e5b666b](https://github.com/formatjs/formatjs/commit/e5b666bd0084f52a3d687ea31670937b39d26e92))
* **deps:** update oxc to 0.154 ([#7659](https://github.com/formatjs/formatjs/issues/7659)) ([2accd15](https://github.com/formatjs/formatjs/commit/2accd1523af5a38bb23e5bde6bcd516bc265de56))
* **deps:** update ruff to v0.17.1 ([#7672](https://github.com/formatjs/formatjs/issues/7672)) ([21837f2](https://github.com/formatjs/formatjs/commit/21837f221053d432315748eb23d6d482169aeb31))

## [1.8.2](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.8.1...formatjs_cli_v1.8.2) (2026-10-19)


### Bug Fixes

* **deps:** update oxc to 0.153 ([#7608](https://github.com/formatjs/formatjs/issues/7608)) ([f6c95f8](https://github.com/formatjs/formatjs/commit/f6c95f8946f65e9834a3fa19fdd6c59b5e07c432))
* **deps:** update ruff to v0.17.0 ([#7629](https://github.com/formatjs/formatjs/issues/7629)) ([cb56c4b](https://github.com/formatjs/formatjs/commit/cb56c4bd8637338436970e7994d8a46c28aee195))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 1.1.0 to 1.1.1

## [1.8.1](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.8.0...formatjs_cli_v1.8.1) (2026-10-09)


### Bug Fixes

* **deps:** update ruff to v0.16.10 ([#7571](https://github.com/formatjs/formatjs/issues/7571)) ([d17a8bd](https://github.com/formatjs/formatjs/commit/d17a8bd3e70f25c722c704d26e5dceda27282bc4))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 1.0.0 to 1.1.0

## [1.8.0](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.7.5...formatjs_cli_v1.8.0) (2026-10-05)


### Features

* **@formatjs/ts-transformer:** support `[content]` in `idInterpolationPattern` ([#7530](https://github.com/formatjs/formatjs/issues/7530)) ([cb514c4](https://github.com/formatjs/formatjs/commit/cb514c466df26a4c5b05bd1dd6397ea445164e4d))


### Bug Fixes

* **deps:** update oxc to 0.151 ([#7524](https://github.com/formatjs/formatjs/issues/7524)) ([b20b90c](https://github.com/formatjs/formatjs/commit/b20b90c987093ef908bf9c1a0f0985ff4588d3d9))
* **deps:** update oxc to 0.152 ([#7548](https://github.com/formatjs/formatjs/issues/7548)) ([e35b510](https://github.com/formatjs/formatjs/commit/e35b5106830ba610b85bf602c58e1a8249ae29e6))
* **deps:** update ruff to v0.16.9 ([#7541](https://github.com/formatjs/formatjs/issues/7541)) ([b91479f](https://github.com/formatjs/formatjs/commit/b91479fbfadcc4449611e655e05760198e3f3623))

## [1.7.5](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.7.4...formatjs_cli_v1.7.5) (2026-09-24)


### Bug Fixes

* **@formatjs/cli:** prevent partial catalogs after read failures ([#7497](https://github.com/formatjs/formatjs/issues/7497)) ([a88ac15](https://github.com/formatjs/formatjs/commit/a88ac1530f308cb4ca11189f5f744228db9a0be1))
* **deps:** update oxc to 0.150 ([#7483](https://github.com/formatjs/formatjs/issues/7483)) ([25ba670](https://github.com/formatjs/formatjs/commit/25ba670ddc1c29f0c0079b261e772fdabfbb3dd3))
* **deps:** update ruff to v0.16.8 ([#7502](https://github.com/formatjs/formatjs/issues/7502)) ([0a41614](https://github.com/formatjs/formatjs/commit/0a41614f378ef3e37cf0ddf07213e5898e1d42a7))

## [1.7.4](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.7.3...formatjs_cli_v1.7.4) (2026-09-19)


### Bug Fixes

* **deps:** update Ruff crates together to 0.16.7 ([#7461](https://github.com/formatjs/formatjs/issues/7461)) ([d8725bb](https://github.com/formatjs/formatjs/commit/d8725bb7ed71086e075cffd513b2b65711867288))

## [1.7.3](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.7.2...formatjs_cli_v1.7.3) (2026-09-16)


### Bug Fixes

* **formatjs_cli:** unblock Rust crate publishing ([#7432](https://github.com/formatjs/formatjs/issues/7432)) ([ce4b403](https://github.com/formatjs/formatjs/commit/ce4b403b34807abb0244bc022818c69b6087712d))

## [1.7.2](https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.7.1...formatjs_cli_v1.7.2) (2026-09-15)


### Bug Fixes

* **deps:** update oxc to 0.149 ([#7397](https://github.com/formatjs/formatjs/issues/7397)) ([afc88cc](https://github.com/formatjs/formatjs/commit/afc88cc81969c03fba73d97e31dc81007c303cf2))

## 1.7.1 (2026-09-11)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* refactor(@formatjs/editor): consume built browser test inputs by @longlho in https://github.com/formatjs/formatjs/pull/7335
* fix(formatjs_intl): restrict verbatim text to domain sources by @longlho in https://github.com/formatjs/formatjs/pull/7349


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.7.0...formatjs_cli_v1.7.1

## 1.7.0 (2026-09-10)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.6.2...formatjs_cli_v1.7.0

## 1.6.2 (2026-09-10)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.6.1...formatjs_cli_v1.6.2

## 1.6.1 (2026-09-03)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* build(deps): update Bazel lockfiles for Renovate PRs by @longlho in https://github.com/formatjs/formatjs/pull/7135
* build(deps): publish dispatched Renovate check results by @longlho in https://github.com/formatjs/formatjs/pull/7136
* build(deps): publish Renovate required statuses by @longlho in https://github.com/formatjs/formatjs/pull/7137
* fix(eslint-plugin-formatjs): align message recognition across tools by @longlho in https://github.com/formatjs/formatjs/pull/7151
* fix(babel-plugin-formatjs): support transparent expression wrappers by @longlho in https://github.com/formatjs/formatjs/pull/7156


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.6.0...formatjs_cli_v1.6.1

## 1.6.0 (2026-08-31)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* build(deps): align Renovate Bazel lock command by @longlho in https://github.com/formatjs/formatjs/pull/7122
* build: cross-compile Python release wheels by @longlho in https://github.com/formatjs/formatjs/pull/7121
* fix: rename Python intl distribution by @longlho in https://github.com/formatjs/formatjs/pull/7123
* fix: validate released Python versions by @longlho in https://github.com/formatjs/formatjs/pull/7125
* feat(formatjs_cli): extract Python format_message calls by @longlho in https://github.com/formatjs/formatjs/pull/7129
* feat(formatjs_intl): align Python runtime fallback by @longlho in https://github.com/formatjs/formatjs/pull/7130


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.5.1...formatjs_cli_v1.6.0

## 1.5.1 (2026-08-30)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.5.0...formatjs_cli_v1.5.1

## 1.5.0 (2026-08-28)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* test: use neutral brands in skill evals by @longlho in https://github.com/formatjs/formatjs/pull/7090
* feat(formatjs_cli): extract messages from Python by @longlho in https://github.com/formatjs/formatjs/pull/7097
* fix: tighten formatted value placeholder guidance by @longlho in https://github.com/formatjs/formatjs/pull/7099
* fix: retain binary-only Cargo release candidates by @longlho in https://github.com/formatjs/formatjs/pull/7102


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.4.2...formatjs_cli_v1.5.0

## 1.4.2 (2026-08-23)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.4.1...formatjs_cli_v1.4.2

## 1.4.1 (2026-08-18)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* fix(@formatjs/cli-lib): use native extraction by @longlho in https://github.com/formatjs/formatjs/pull/7046
* fix: recover partial npm releases by @longlho in https://github.com/formatjs/formatjs/pull/7053


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.4.0...formatjs_cli_v1.4.1

## 1.4.0 (2026-08-16)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* feat(formatjs_intl): accept inline named values by @longlho in https://github.com/formatjs/formatjs/pull/7031
* chore(deps): exclude Renovate from release notes by @longlho in https://github.com/formatjs/formatjs/pull/7030
* feat(eslint-plugin-formatjs): detect glued placeholders by @longlho in https://github.com/formatjs/formatjs/pull/7036
* docs: cover units and calendar names in i18n skill by @longlho in https://github.com/formatjs/formatjs/pull/7042


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.3.0...formatjs_cli_v1.4.0

## 1.3.0 (2026-08-07)

## What's Changed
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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.2.1...formatjs_cli_v1.3.0

## 1.2.1 (2026-08-07)

## What's Changed
* Documented how to use ember-intl by @ijlee2 in https://github.com/formatjs/formatjs/pull/6946
* fix: support Rust 1.92 in new intl crates by @longlho in https://github.com/formatjs/formatjs/pull/6978
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6979
* fix: queue crate release workflows by @longlho in https://github.com/formatjs/formatjs/pull/6980
* docs: document Rust support by @longlho in https://github.com/formatjs/formatjs/pull/6981
* feat(formatjs_intl): add message fallbacks by @longlho in https://github.com/formatjs/formatjs/pull/6982
* chore(deps): update dependency @vitejs/plugin-react to v6.0.5 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6983
* chore(deps): update dependency @rspack/core to v2.1.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6986
* feat(formatjs_intl): support precompiled catalogs by @longlho in https://github.com/formatjs/formatjs/pull/6985

## New Contributors
* @ijlee2 made their first contribution in https://github.com/formatjs/formatjs/pull/6946

**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.2.0...formatjs_cli_v1.2.1


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 0.2.7 to 0.3.0

## 1.2.0 (2026-08-05)

## What's Changed
* docs: add internationalization best practices by @longlho in https://github.com/formatjs/formatjs/pull/6972
* docs: add i18n best practices skill by @longlho in https://github.com/formatjs/formatjs/pull/6973
* feat(formatjs_icu_messageformat): add Rust message formatter by @longlho in https://github.com/formatjs/formatjs/pull/6974
* feat(formatjs_intl): add Rust intl runtime by @longlho in https://github.com/formatjs/formatjs/pull/6975


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.22...formatjs_cli_v1.2.0

## 1.1.22 (2026-08-02)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.21...formatjs_cli_v1.1.22

## 1.1.21 (2026-07-30)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.20...formatjs_cli_v1.1.21


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 0.2.6 to 0.2.7

## 1.1.20 (2026-07-16)

## What's Changed
* fix(@formatjs/icu-skeleton-parser): map e/c weekday counts 4/5/6 to long/narrow/short by @spokodev in https://github.com/formatjs/formatjs/pull/6852
* fix(deps): materialize published package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6844
* feat(@formatjs/intl-datetimeformat): update IANA timezone database to 2026c by @longlho in https://github.com/formatjs/formatjs/pull/6854
* build(@formatjs/intl-datetimeformat): make tzdata generation hermetic by @longlho in https://github.com/formatjs/formatjs/pull/6855
* fix(deps): update package manifests in release PRs by @longlho in https://github.com/formatjs/formatjs/pull/6856
* docs: update upgrade guide to reflect relaxed React 18 support by @yslpn in https://github.com/formatjs/formatjs/pull/6818
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6857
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
* @yslpn made their first contribution in https://github.com/formatjs/formatjs/pull/6818
* @moduvoice made their first contribution in https://github.com/formatjs/formatjs/pull/6858

**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.19...formatjs_cli_v1.1.20


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 0.2.5 to 0.2.6

## 1.1.19 (2026-07-09)

## What's Changed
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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.18...formatjs_cli_v1.1.19


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * formatjs_icu_messageformat_parser bumped from 0.2.4 to 0.2.5
    * formatjs_icu_skeleton_parser bumped from 0.1.1 to 0.1.2

## 1.1.18 (2026-06-27)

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
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6804
* chore(deps): update rust crate regex to v1.12.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6813
* chore(deps): update rust crate napi to v3.9.3 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6812
* fix(deps): update dependency babel-plugin-formatjs to v11.3.13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6815
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.15 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6816
* fix(deps): update dependency react-intl to v10.1.13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6820
* fix(deps): update rust crate oxc_data_structures to 0.137 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6830
* chore(deps): fix pnpm install warnings by @longlho in https://github.com/formatjs/formatjs/pull/6833

## New Contributors
* @Amund211 made their first contribution in https://github.com/formatjs/formatjs/pull/6802

**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.17...formatjs_cli_v1.1.18

## 1.1.17 (2026-06-11)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.16...formatjs_cli_v1.1.17

## 1.1.16 (2026-06-07)

## What's Changed
* chore(deps): update dependency svelte to v5.56.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6741
* chore(deps): update commitlint monorepo to v21.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6748
* chore(deps): update dependency lefthook to v2.1.9 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6749
* fix(formatjs_cli_napi): build musl packages with bazel by @longlho in https://github.com/formatjs/formatjs/pull/6754
* fix(formatjs_cli_napi): package musl runtime library by @longlho in https://github.com/formatjs/formatjs/pull/6756
* ci(formatjs_cli): build release artifacts in opt mode by @longlho in https://github.com/formatjs/formatjs/pull/6757


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.15...formatjs_cli_v1.1.16

## 1.1.15 (2026-06-06)

## What's Changed
* ci: pass repository to release workflow dispatch by @longlho in https://github.com/formatjs/formatjs/pull/6740
* fix(formatjs_cli): build native packages in opt mode by @longlho in https://github.com/formatjs/formatjs/pull/6744
* fix(@formatjs/cli-lib): support Alpine native bindings by @longlho in https://github.com/formatjs/formatjs/pull/6743
* fix(deps): use Bazel graph for native release propagation by @longlho in https://github.com/formatjs/formatjs/pull/6747


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.14...formatjs_cli_v1.1.15

## 1.1.14 (2026-06-05)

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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.13...formatjs_cli_v1.1.14

## 1.1.13 (2026-06-03)

## What's Changed
* chore(deps): update dependency rolldown to v1.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6669
* chore(deps): update dependency svelte to v5.55.9 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6670
* chore(deps): update dependency @rspack/core to v2.0.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6671
* chore(deps): update dependency vitest to v4.1.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6672
* chore(deps): update pnpm to v11.2.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6674
* chore(deps): update dependency webpack to v5.107.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6673
* chore: add codescythe hook by @longlho in https://github.com/formatjs/formatjs/pull/6668
* chore(deps): update pnpm to v11.2.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6675
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6676
* build: dispatch release workflow for npm publishing by @longlho in https://github.com/formatjs/formatjs/pull/6677
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260521.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6679
* chore(deps): update dependency vite to v8.0.14 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6680
* chore(deps): update dependency ts-jest to v29.4.11 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6682
* chore(deps): update dependency webpack to v5.107.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6683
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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.12...formatjs_cli_v1.1.13

## 1.1.12 (2026-05-27)

## What's Changed
* fix(@formatjs/unplugin): decode JSX bull entity by @longlho in https://github.com/formatjs/formatjs/pull/6662
* fix(@formatjs/cli-lib): expose native extract binding by @longlho in https://github.com/formatjs/formatjs/pull/6663
* build: publish npm from release please by @longlho in https://github.com/formatjs/formatjs/pull/6664
* fix: align release-please package components by @longlho in https://github.com/formatjs/formatjs/pull/6665
* fix: preserve release-please workspace candidates by @longlho in https://github.com/formatjs/formatjs/pull/6667


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.11...formatjs_cli_v1.1.12

## 1.1.11 (2026-05-26)

## What's Changed
* chore(deps): update dependency lefthook to v2.1.8 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6651
* chore(deps): update dependency oxlint to v1.66.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6652
* ci(formatjs_cli): cross-compile release binaries on linux by @longlho in https://github.com/formatjs/formatjs/pull/6656
* ci: fix crates release dependency polling by @longlho in https://github.com/formatjs/formatjs/pull/6655
* fix(deps): update rust crate oxc to 0.132 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6639
* ci: use node24 crates auth action by @longlho in https://github.com/formatjs/formatjs/pull/6658
* build(deps): bump qs and express in /packages/react-intl/example-sandboxes/rescripts by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6623


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.10...formatjs_cli_v1.1.11

## 1.1.10 (2026-05-26)

## What's Changed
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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/formatjs_cli_v1.1.9...formatjs_cli_v1.1.10
