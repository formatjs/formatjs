# Changelog

## [3.0.1](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v3.0.0...formatjs-hermes-intl_v3.0.1) (2026-12-29)


### Bug Fixes

* **@formatjs/intl-locale:** return text direction for script variants ([#8632](https://github.com/formatjs/formatjs/issues/8632)) ([975710c](https://github.com/formatjs/formatjs/commit/975710c976daf3fe902c6774020a4505c02b030a))
* **@formatjs/intl-pluralrules:** round compact values before plural selection ([#8620](https://github.com/formatjs/formatjs/issues/8620)) ([0ced968](https://github.com/formatjs/formatjs/commit/0ced968ca76f3f0ccacabc046c9e94331bd3e042))

## [3.0.0](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v2.3.3...formatjs-hermes-intl_v3.0.0) (2026-12-19)


### ⚠ BREAKING CHANGES

* **@formatjs/ts-transformer:** `@formatjs/ts-transformer` now uses TypeScript 7.1's `typescript/ast`, `typescript/ast/factory`, and `typescript/sync` APIs as a standalone source-to-source `transform(sourceText, opts)` / `transformSourceFile(sf, opts)` transform instead of the removed TS <= 6 `TransformerFactory` API. The `ts-jest-integration` subpath export, `ts-jest`, `ts-loader`, and the `@typescript/typescript6` compatibility shim have been removed across the repository.

### Features

* **@formatjs/ts-transformer:** upgrade to TypeScript 7.1.2 and drop TS 6 ([#8527](https://github.com/formatjs/formatjs/issues/8527)) ([3b8872a](https://github.com/formatjs/formatjs/commit/3b8872a225a462aa028bfa85f54e3d0f873f3273))

## [2.3.3](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v2.3.2...formatjs-hermes-intl_v2.3.3) (2026-12-12)


### Performance Improvements

* **intl_collator,intl_durationformat,intl_listformat:** optimize Collator and DurationFormat hot paths ([#8430](https://github.com/formatjs/formatjs/issues/8430)) ([6520942](https://github.com/formatjs/formatjs/commit/6520942d6711501227e698348de19c91ae302f06))
* **intl_datetimeformat:** speed up constructor, resolvedOptions, and formatRange ([#8405](https://github.com/formatjs/formatjs/issues/8405)) ([363d8d3](https://github.com/formatjs/formatjs/commit/363d8d32233dc2f9da33680cf90d32e79cdb0875))
* **intl_hermes:** deduplicate JS wrappers and add DisplayNames/Segmenter/DurationFormat fast paths ([#8425](https://github.com/formatjs/formatjs/issues/8425)) ([16129cb](https://github.com/formatjs/formatjs/commit/16129cb5f9ecf55a9d8a55e757825cd669c214e7))
* **intl_hermes:** pack DateTimeFormat construction, bind native format host function, and trim extension bundle ([#8393](https://github.com/formatjs/formatjs/issues/8393)) ([7a160e5](https://github.com/formatjs/formatjs/commit/7a160e5cc6747e9e32d3777d6965bc3272b20a90))
* **intl_hermes:** speed up NumberFormat.resolvedOptions and Intl constructors on Hermes ([#8415](https://github.com/formatjs/formatjs/issues/8415)) ([7eacc42](https://github.com/formatjs/formatjs/commit/7eacc421d9803bb13a08adddabacbed8d66de43c))
* **intl_numberformat:** optimize NumberFormat constructor, format, and resolvedOptions on Hermes ([#8406](https://github.com/formatjs/formatjs/issues/8406)) ([6b6d34f](https://github.com/formatjs/formatjs/commit/6b6d34fcde8a8d6ae414a56295b21daeed0837e5))

## [2.3.2](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v2.3.1...formatjs-hermes-intl_v2.3.2) (2026-12-07)


### Performance Improvements

* **deps:** reduce Hermes Intl release binary size by 4.34 MiB ([#8378](https://github.com/formatjs/formatjs/issues/8378)) ([f9eae63](https://github.com/formatjs/formatjs/commit/f9eae63ee8363df2e03fa98498cfccf5a9ff10ed))
* **intl_datetimeformat:** typed C ABI constructor and packed JSI parts ([#8365](https://github.com/formatjs/formatjs/issues/8365)) ([95d61dd](https://github.com/formatjs/formatjs/commit/95d61dd292cad52167a0ef8aacccf3cc70f667c8))
* **intl_hermes:** defer NumberFormat metadata init and trim JS/JSI hot paths ([#8385](https://github.com/formatjs/formatjs/issues/8385)) ([73d1776](https://github.com/formatjs/formatjs/commit/73d17769eb56ec411c28580c9e8e16cc5f2977e2))
* **intl_hermes:** eliminate runtime JS eval and lazily initialize compiled registries at startup ([#8379](https://github.com/formatjs/formatjs/issues/8379)) ([bdb0704](https://github.com/formatjs/formatjs/commit/bdb070490ab6f243b9a0ff28c8f01140ade92102))
* **intl_hermes:** typed C ABI and packed JSI boundary for Collator, Segmenter, DurationFormat, Locale ([#8367](https://github.com/formatjs/formatjs/issues/8367)) ([6bc0a07](https://github.com/formatjs/formatjs/commit/6bc0a07236f9be266e52fbe9c5d0abe55f8c0d66))
* **intl_hermes:** typed C ABI constructors and packed JSI parts for remaining Intl bridges ([#8366](https://github.com/formatjs/formatjs/issues/8366)) ([00d6dcf](https://github.com/formatjs/formatjs/commit/00d6dcf324febcf8011d97d7b228ba965af785d4))
* **intl_hermes:** typed C ABI resolvedOptions and supportedLocalesOf for 4 Intl bridges ([#8371](https://github.com/formatjs/formatjs/issues/8371)) ([5e2916f](https://github.com/formatjs/formatjs/commit/5e2916f7063c9380a04f3462a3dd5b5f039fdf8d))
* **intl_hermes:** typed C ABI resolvedOptions, supportedLocalesOf, and NumberFormat formatRange ([#8368](https://github.com/formatjs/formatjs/issues/8368)) ([f3df17f](https://github.com/formatjs/formatjs/commit/f3df17fd3defe4829bcb668dc59fbaa610c35bcd))
* **intl_numberformat:** typed C ABI constructor and packed JSI formatToParts ([#8364](https://github.com/formatjs/formatjs/issues/8364)) ([821e0e4](https://github.com/formatjs/formatjs/commit/821e0e452fbe2ec26ba2fc0a7514408ee65d600b))

## [2.3.1](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v2.3.0...formatjs-hermes-intl_v2.3.1) (2026-12-05)


### Performance Improvements

* **intl_hermes:** bundle precompiled extensions and document linked binary sizes ([#8342](https://github.com/formatjs/formatjs/issues/8342)) ([5782832](https://github.com/formatjs/formatjs/commit/57828325e389849028b9d93b2a6775e7483fe7a4))
* **intl_hermes:** direct numeric FFI fast paths and prototype formatter caches ([#8341](https://github.com/formatjs/formatjs/issues/8341)) ([5d0b2d4](https://github.com/formatjs/formatjs/commit/5d0b2d48351414ebd4cc84ccb7ac4e1e0b007e90))
* **intl_hermes:** expose native Temporal time zone query on DateTimeFormat ([#8350](https://github.com/formatjs/formatjs/issues/8350)) ([c33bbb9](https://github.com/formatjs/formatjs/commit/c33bbb9a7b80ca5370ed34947e3cc32c803133ed))

## [2.3.0](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v2.2.1...formatjs-hermes-intl_v2.3.0) (2026-12-03)


### Features

* **intl_hermes:** add prebuilt all-locales SDK variant ([#8325](https://github.com/formatjs/formatjs/issues/8325)) ([b010f54](https://github.com/formatjs/formatjs/commit/b010f547e5f91d6080fc2dedff0e65ccf2e6cb37))

## [2.2.1](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v2.2.0...formatjs-hermes-intl_v2.2.1) (2026-12-03)


### Performance Improvements

* **intl_hermes:** ship compressed locale data in Hermes SDK and RN wrappers ([#8311](https://github.com/formatjs/formatjs/issues/8311)) ([95b3672](https://github.com/formatjs/formatjs/commit/95b367264a3d5e697a34e0527587e6d5200401f2))

## [2.2.0](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v2.1.0...formatjs-hermes-intl_v2.2.0) (2026-12-02)


### Features

* **intl_hermes:** add Android armeabi-v7a and x86 ABI support ([#8300](https://github.com/formatjs/formatjs/issues/8300)) ([e81e150](https://github.com/formatjs/formatjs/commit/e81e150e768d90c1335b4828f4a367d90916a839))

## [2.1.0](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v2.0.2...formatjs-hermes-intl_v2.1.0) (2026-12-01)


### Features

* **intl_hermes:** add autolinked RN Temporal wrapper and update docs ([#8279](https://github.com/formatjs/formatjs/issues/8279)) ([6f102ce](https://github.com/formatjs/formatjs/commit/6f102cec8b94b601284d4a5f510dbc62ba8d3971))
* **intl_hermes:** add autolinked RN wrapper and update Hermes docs ([#8275](https://github.com/formatjs/formatjs/issues/8275)) ([b2add62](https://github.com/formatjs/formatjs/commit/b2add620954610605e42eb0b0834eeb29a062c83))

## [2.0.2](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v2.0.1...formatjs-hermes-intl_v2.0.2) (2026-11-26)


### Bug Fixes

* **@formatjs/bigdecimal:** retain internal parsing and rendering operations ([#8178](https://github.com/formatjs/formatjs/issues/8178)) ([3f85014](https://github.com/formatjs/formatjs/commit/3f85014b1d1712b6372006ebc7bd35716e0cc669))
* **@formatjs/bigdecimal:** retain numeric helpers for Intl rounding ([#8177](https://github.com/formatjs/formatjs/issues/8177)) ([36af037](https://github.com/formatjs/formatjs/commit/36af037da4d1bfc7d3f18be606e75f1a11072d82))
* **@formatjs/intl-datetimeformat:** call intrinsic Date.now directly in Hermes ([#8172](https://github.com/formatjs/formatjs/issues/8172)) ([5aa449f](https://github.com/formatjs/formatjs/commit/5aa449f6ecc563def588e757489f58902f648216))
* **@formatjs/intl-datetimeformat:** guard host time zone probe installation ([#8187](https://github.com/formatjs/formatjs/issues/8187)) ([e20408f](https://github.com/formatjs/formatjs/commit/e20408f9da04464ac504d50cacd817b97e14f980))
* **@formatjs/intl-datetimeformat:** keep interval order metadata private ([#8228](https://github.com/formatjs/formatjs/issues/8228)) ([ebafb6d](https://github.com/formatjs/formatjs/commit/ebafb6da8822e9eabd020576d4c0e1c738c12d87))
* **@formatjs/intl-datetimeformat:** preserve literal interval templates ([#8184](https://github.com/formatjs/formatjs/issues/8184)) ([ffbdc53](https://github.com/formatjs/formatjs/commit/ffbdc5317147bd25f1232297047698b29a74d1ad))
* **@formatjs/intl-datetimeformat:** reject Symbol time zones in Hermes ([#8171](https://github.com/formatjs/formatjs/issues/8171)) ([2df84d0](https://github.com/formatjs/formatjs/commit/2df84d072136dfae7d89195be9177ad05087b733))
* **@formatjs/intl-datetimeformat:** retain cold calendar style operations ([#8186](https://github.com/formatjs/formatjs/issues/8186)) ([86a0322](https://github.com/formatjs/formatjs/commit/86a03223fda07c68e49aeed39eaf33e6d154f11f))
* **@formatjs/intl-datetimeformat:** retain lazy interval preparation operations ([#8182](https://github.com/formatjs/formatjs/issues/8182)) ([2b3c481](https://github.com/formatjs/formatjs/commit/2b3c481e4537cf237bc3fe84b85867cdeff5cf77))
* **@formatjs/intl-datetimeformat:** retain NumberFormat intrinsic ([#8162](https://github.com/formatjs/formatjs/issues/8162)) ([4ce3292](https://github.com/formatjs/formatjs/commit/4ce3292b20519a9af8f9d4889dd8d0928b554357))
* **@formatjs/intl-durationformat:** retain formatter intrinsics ([#8165](https://github.com/formatjs/formatjs/issues/8165)) ([d4f92f2](https://github.com/formatjs/formatjs/commit/d4f92f21e8746380467c594c16b5d9c3536f155e))
* **@formatjs/intl-numberformat:** keep compound unit patterns private ([#8230](https://github.com/formatjs/formatjs/issues/8230)) ([b9f4aeb](https://github.com/formatjs/formatjs/commit/b9f4aebe59e8cbf3e6d73842e7d41f994a42ca52))
* **@formatjs/intl-numberformat:** retain digit and rounding math helpers ([#8176](https://github.com/formatjs/formatjs/issues/8176)) ([a9ac6b4](https://github.com/formatjs/formatjs/commit/a9ac6b4031d6392e854dc4a045b0dab3f50b2b06))
* **@formatjs/intl-numberformat:** retain rounding string operations ([#8180](https://github.com/formatjs/formatjs/issues/8180)) ([8f4a991](https://github.com/formatjs/formatjs/commit/8f4a9917bc4d0aae1aa48a10b070a3fd8f143438))
* **@formatjs/intl-relativetimeformat:** retain formatter intrinsics ([#8164](https://github.com/formatjs/formatjs/issues/8164)) ([e197991](https://github.com/formatjs/formatjs/commit/e197991165d91fd535803202dbf365fe59208df6))
* **@formatjs/intl-segmenter:** preserve boundaries around lone surrogates ([#8169](https://github.com/formatjs/formatjs/issues/8169)) ([4d5d3bd](https://github.com/formatjs/formatjs/commit/4d5d3bd813e296cd73275bb06df62b7a7ec8ff5a))
* **@formatjs/intl-segmenter:** use the intrinsic iterator prototype ([#8194](https://github.com/formatjs/formatjs/issues/8194)) ([4260c6c](https://github.com/formatjs/formatjs/commit/4260c6ca494cac7ecd4c6383dc454a531472e80e))
* **@formatjs/intl-supportedvaluesof:** probe regional calendar support ([#8224](https://github.com/formatjs/formatjs/issues/8224)) ([42b5540](https://github.com/formatjs/formatjs/commit/42b5540ec1acde44fb200fac184f38ed4fb71234))
* **@formatjs/intl-supportedvaluesof:** retain required identifiers ([#8188](https://github.com/formatjs/formatjs/issues/8188)) ([2bc9e71](https://github.com/formatjs/formatjs/commit/2bc9e71c82795b85f313b07ce157acaef8254045))
* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))
* **deps:** match Intl DisplayNames arity and Locale getter shape ([#8226](https://github.com/formatjs/formatjs/issues/8226)) ([7c0c62c](https://github.com/formatjs/formatjs/commit/7c0c62c12d56fe71319800d08b54afbc818b9c48))
* **deps:** retain Intl private slot allocation intrinsic ([#8179](https://github.com/formatjs/formatjs/issues/8179)) ([a22127f](https://github.com/formatjs/formatjs/commit/a22127f495938e00f9d50497f2181a42e1583641))

## [2.0.1](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v2.0.0...formatjs-hermes-intl_v2.0.1) (2026-11-23)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** capture private cache operations ([#8107](https://github.com/formatjs/formatjs/issues/8107)) ([0d4ede7](https://github.com/formatjs/formatjs/commit/0d4ede7e982af51cf1875700202b5e7194f64bc9))
* **@formatjs/intl-datetimeformat:** keep timestamp clipping on Numbers ([#8096](https://github.com/formatjs/formatjs/issues/8096)) ([8f68859](https://github.com/formatjs/formatjs/commit/8f688596db2aa01c22c03a0932639a85307f7bf7))
* **@formatjs/intl-durationformat:** keep field conversion primitive ([#8100](https://github.com/formatjs/formatjs/issues/8100)) ([75c9128](https://github.com/formatjs/formatjs/commit/75c9128d18ea6a3f72ac106eaaab3f587345a1da))
* **@formatjs/intl-segmenter:** only suppress sentence breaks after whole-word abbreviations ([#8147](https://github.com/formatjs/formatjs/issues/8147)) ([04977c4](https://github.com/formatjs/formatjs/commit/04977c431cac3d930e095f2f8bf06ceea7df4e06))
* **@formatjs/temporal:** capture floor for date and calendar arithmetic ([#8073](https://github.com/formatjs/formatjs/issues/8073)) ([6c1006e](https://github.com/formatjs/formatjs/commit/6c1006e52b5c234afab6ed1d4e08e537f179044f))
* **@formatjs/temporal:** capture intrinsic object allocation ([#8067](https://github.com/formatjs/formatjs/issues/8067)) ([0c865cc](https://github.com/formatjs/formatjs/commit/0c865cc7c48ff4f2fe707f32b47cbf89f900cc32))
* **@formatjs/temporal:** defer zoned string range checks until after options ([#8077](https://github.com/formatjs/formatjs/issues/8077)) ([4f11936](https://github.com/formatjs/formatjs/commit/4f11936c7ad16bd53b0cc70525bfc367f6d127ad))
* **@formatjs/temporal:** fall back when host clock lookups fail ([a6099a3](https://github.com/formatjs/formatjs/commit/a6099a3f28a8db4008eda56a87ef762e30edd752))
* **@formatjs/temporal:** fix array allocation and value comparison ([#8101](https://github.com/formatjs/formatjs/issues/8101)) ([2dcd6d9](https://github.com/formatjs/formatjs/commit/2dcd6d94993b81e4127d0f9289449fce040e3c03))
* **@formatjs/temporal:** isolate private clock field lists ([#8082](https://github.com/formatjs/formatjs/issues/8082)) ([ee972cb](https://github.com/formatjs/formatjs/commit/ee972cbef290ed34134cc6f2e3b8eb832fe77c1c))
* **@formatjs/temporal:** isolate private defaults from prototypes ([#8080](https://github.com/formatjs/formatjs/issues/8080)) ([0104ced](https://github.com/formatjs/formatjs/commit/0104ced29bff188e5be3b37ef431e6eb0c595390))
* **@formatjs/temporal:** isolate string unit options ([#8087](https://github.com/formatjs/formatjs/issues/8087)) ([9cfca22](https://github.com/formatjs/formatjs/commit/9cfca2258e7e5160831fdd30850a8dc855e6316e))
* **@formatjs/temporal:** keep fractional formatting intrinsic ([#8092](https://github.com/formatjs/formatjs/issues/8092)) ([3161aff](https://github.com/formatjs/formatjs/commit/3161affe85a90ced091f5d0f21630e38efbbfdf5))
* **@formatjs/temporal:** keep parsed fraction padding private ([#8093](https://github.com/formatjs/formatjs/issues/8093)) ([0274332](https://github.com/formatjs/formatjs/commit/02743321b2711923a9cb53dd13b45c1be6c1872a))
* **@formatjs/temporal:** match unit names without string hooks ([#8090](https://github.com/formatjs/formatjs/issues/8090)) ([f07d31a](https://github.com/formatjs/formatjs/commit/f07d31a05be0a344134ec026f80841a32887e94e))
* **@formatjs/temporal:** never throw from Temporal.Now.timeZoneId() ([#8050](https://github.com/formatjs/formatjs/issues/8050)) ([d52bef4](https://github.com/formatjs/formatjs/commit/d52bef495ad4d76b722f47b41680e053694f9631))
* **@formatjs/temporal:** parse calendar strings without date bounds ([#8066](https://github.com/formatjs/formatjs/issues/8066)) ([f6cc871](https://github.com/formatjs/formatjs/commit/f6cc8719f11b9ffcb4062cbe91e94e923937d06e))
* **@formatjs/temporal:** parse UTC offsets without mutable hooks ([#8094](https://github.com/formatjs/formatjs/issues/8094)) ([65a04ca](https://github.com/formatjs/formatjs/commit/65a04cad69c7bd7222f2e1f2c909a2e276f920a1))
* **@formatjs/temporal:** preserve intrinsic primitive coercion ([#8069](https://github.com/formatjs/formatjs/issues/8069)) ([4f43003](https://github.com/formatjs/formatjs/commit/4f43003eff18088d08c6b40143d55ef42dce616b))
* **@formatjs/temporal:** read date string options before range checks ([#8065](https://github.com/formatjs/formatjs/issues/8065)) ([7df2163](https://github.com/formatjs/formatjs/commit/7df21634cf780fa6f7ad712fcf033cd9e3d9a1e0))
* **@formatjs/temporal:** read short-date options before range checks ([#8064](https://github.com/formatjs/formatjs/issues/8064)) ([f1f3f0c](https://github.com/formatjs/formatjs/commit/f1f3f0c835b27750558b84cbcefc1aa9da4c54f8))
* **@formatjs/temporal:** retain intrinsic array predicates ([#8076](https://github.com/formatjs/formatjs/issues/8076)) ([0274516](https://github.com/formatjs/formatjs/commit/02745160c469d642d24600188ca7d1cc8e644157))
* **@formatjs/temporal:** retain numeric intrinsics during arithmetic ([#8074](https://github.com/formatjs/formatjs/issues/8074)) ([0c6c76e](https://github.com/formatjs/formatjs/commit/0c6c76ed6e61150bf9773cdea46cafdb7ce15d62))
* **@formatjs/temporal:** retain private list search intrinsics ([#8083](https://github.com/formatjs/formatjs/issues/8083)) ([8e1640b](https://github.com/formatjs/formatjs/commit/8e1640bff229a5eef33f797c3a4318fb471cddd8))
* **@formatjs/temporal:** use direct internal property reads ([#8068](https://github.com/formatjs/formatjs/issues/8068)) ([5474af0](https://github.com/formatjs/formatjs/commit/5474af056b895d241f3599ee45514766d27cb3b8))
* **@formatjs/temporal:** use internal date-time slots for relativeTo ([#8061](https://github.com/formatjs/formatjs/issues/8061)) ([b6464cc](https://github.com/formatjs/formatjs/commit/b6464cca51869baf272d0133d693d32773e223a4))
* **@formatjs/temporal:** use intrinsic constructor instance checks ([#8098](https://github.com/formatjs/formatjs/issues/8098)) ([f40473d](https://github.com/formatjs/formatjs/commit/f40473d9acb6f83a0ff7996f1bd87eefccb61f48))
* **@formatjs/temporal:** validate calendar total window bounds ([#8063](https://github.com/formatjs/formatjs/issues/8063)) ([41f5d27](https://github.com/formatjs/formatjs/commit/41f5d278805e59acb56501abfd43065a09408b4d))

## [2.0.0](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v1.1.0...formatjs-hermes-intl_v2.0.0) (2026-11-19)


### ⚠ BREAKING CHANGES

* **@formatjs/temporal:** removes @formatjs/temporal/wasm.js, wasm-native.js, temporal-backend.wasm, and Rust's WASM binary module.

### Performance Improvements

* **@formatjs/temporal:** drop WASM and speed up Rust and TS ([1e56b50](https://github.com/formatjs/formatjs/commit/1e56b50d533d08c1c2d6a05e909d4414c2562eaa))

## [1.1.0](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v1.0.1...formatjs-hermes-intl_v1.1.0) (2026-11-17)


### Features

* **@formatjs/intl-numberformat:** keep trailing zeros ([#7934](https://github.com/formatjs/formatjs/issues/7934)) ([70a4b89](https://github.com/formatjs/formatjs/commit/70a4b89d0fdf8a67d23bed1d4e12010292343d29))
* **@formatjs/temporal:** add Temporal for TypeScript, Rust and Hermes ([#8016](https://github.com/formatjs/formatjs/issues/8016)) ([8d5f2a4](https://github.com/formatjs/formatjs/commit/8d5f2a4064cd0bb6e9310b9d91f4daf4f1399582))


### Bug Fixes

* **@formatjs/intl-numberformat:** support legacy construction ([#7936](https://github.com/formatjs/formatjs/issues/7936)) ([584304a](https://github.com/formatjs/formatjs/commit/584304ac4e4e09927be78c34f425b7164e6d1e9a))

## [1.0.1](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v1.0.0...formatjs-hermes-intl_v1.0.1) (2026-11-08)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** align range formatting with ECMA-402 and CLDR ([#7872](https://github.com/formatjs/formatjs/issues/7872)) ([136d91b](https://github.com/formatjs/formatjs/commit/136d91b26f94d64bafd048196f4c84734ed1e7c7))

## [1.0.0](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v0.2.0...formatjs-hermes-intl_v1.0.0) (2026-10-31)


### ⚠ BREAKING CHANGES

* Locale-data exports follow CLDR 49: five locales added, 114 removed upstream.

### Features

* upgrade CLDR data to v49 ([#7827](https://github.com/formatjs/formatjs/issues/7827)) ([1618c29](https://github.com/formatjs/formatjs/commit/1618c29b7984ab04e56799284014e058e530b4bb))


### Bug Fixes

* build Hermes SDK releases with BuildBuddy RBE ([#7811](https://github.com/formatjs/formatjs/issues/7811)) ([f7f2540](https://github.com/formatjs/formatjs/commit/f7f25405e5805a1072f3cf7e4303266ba36112ad))

## [0.2.0](https://github.com/formatjs/formatjs/compare/formatjs-hermes-intl_v0.1.0...formatjs-hermes-intl_v0.2.0) (2026-10-30)


### Features

* distribute Hermes Intl SDK with one-call installation ([f5ed01b](https://github.com/formatjs/formatjs/commit/f5ed01b13718c5ad03419d1c2ee2ecadb9200d32))
* **intl_collator:** add Rust Hermes Collator extension ([#7695](https://github.com/formatjs/formatjs/issues/7695)) ([d51402b](https://github.com/formatjs/formatjs/commit/d51402bcd5108550a3b6533a7d89bfdcd322b62a))
* **intl_datetimeformat:** compile calendars into Hermes runtime ([#7716](https://github.com/formatjs/formatjs/issues/7716)) ([0e547ec](https://github.com/formatjs/formatjs/commit/0e547ec8b34561d6f1f2278110faa6e355d87724))
* **intl_datetimeformat:** port DateTimeFormat to Rust and Hermes ([#7698](https://github.com/formatjs/formatjs/issues/7698)) ([270aa61](https://github.com/formatjs/formatjs/commit/270aa61c835bfc96499843345242710508952777))
* **intl_displaynames:** port Intl.DisplayNames to Rust with Hermes integration ([#7693](https://github.com/formatjs/formatjs/issues/7693)) ([517f0c2](https://github.com/formatjs/formatjs/commit/517f0c247c9ef4973c4d41f7ae46ae6f3e49bf31))
* **intl_durationformat:** add Rust Hermes duration formatting ([#7707](https://github.com/formatjs/formatjs/issues/7707)) ([c7e5f35](https://github.com/formatjs/formatjs/commit/c7e5f35922fd5018f3ad73f32df29b1d43d01076))
* **intl_getcanonicallocales:** add Rust polyfill and Hermes SDK ([#7687](https://github.com/formatjs/formatjs/issues/7687)) ([9e91be2](https://github.com/formatjs/formatjs/commit/9e91be2686383ab389c90d1e6294de446aa0e6d0))
* **intl_listformat:** port Intl.ListFormat to Rust with Hermes integration ([#7692](https://github.com/formatjs/formatjs/issues/7692)) ([864b212](https://github.com/formatjs/formatjs/commit/864b2129998daf005f1d98e0c8a139fa9696c6b5))
* **intl_locale:** port Locale to Rust with Hermes extension ([#7689](https://github.com/formatjs/formatjs/issues/7689)) ([bb2c829](https://github.com/formatjs/formatjs/commit/bb2c8297af744191d7842497d23c15389135c550))
* **intl_numberformat:** port NumberFormat to Rust and Hermes ([#7696](https://github.com/formatjs/formatjs/issues/7696)) ([9951dec](https://github.com/formatjs/formatjs/commit/9951dec91f7e153fd87e21ed20217d9b8eb805ee))
* **intl_pluralrules:** port Intl.PluralRules to Rust with Hermes integration ([#7691](https://github.com/formatjs/formatjs/issues/7691)) ([ef5451f](https://github.com/formatjs/formatjs/commit/ef5451fd646969e8b8b10464fd151d8b6c6cbd85))
* **intl_relativetimeformat:** port RelativeTimeFormat to Rust and Hermes ([#7697](https://github.com/formatjs/formatjs/issues/7697)) ([e777afa](https://github.com/formatjs/formatjs/commit/e777afa74ebfb7062b953dee8a05698314a51b31))
* **intl_segmenter:** port Intl.Segmenter to Rust with Hermes integration ([#7694](https://github.com/formatjs/formatjs/issues/7694)) ([d5d8512](https://github.com/formatjs/formatjs/commit/d5d8512ca7205354ec2caf1a6eac10396012d01a))
* **intl_supportedvaluesof:** add Rust polyfill and Hermes integration ([#7688](https://github.com/formatjs/formatjs/issues/7688)) ([193b196](https://github.com/formatjs/formatjs/commit/193b1961ab1935dc8ce7b618cfbbc9419bc471d8))
* package Hermes Intl for iOS and macOS ([#7804](https://github.com/formatjs/formatjs/issues/7804)) ([430684e](https://github.com/formatjs/formatjs/commit/430684ec337cc7129898cafb0ec9798d90a30033))


### Bug Fixes

* **@formatjs/intl-listformat:** match ICU contextual joins ([#7751](https://github.com/formatjs/formatjs/issues/7751)) ([e0eec27](https://github.com/formatjs/formatjs/commit/e0eec27559d1a0d59316cf241fdd419867d7dd33))
* **@formatjs/intl-segmenter:** align word flags and segment records ([#7800](https://github.com/formatjs/formatjs/issues/7800)) ([af8fffc](https://github.com/formatjs/formatjs/commit/af8fffcb6746bb51973b5312361a84f5ef07bca0))
* **intl_collator:** inherit root collation types and ordering rules ([#7766](https://github.com/formatjs/formatjs/issues/7766)) ([86cbca8](https://github.com/formatjs/formatjs/commit/86cbca8c58492f3018d442dca50f3ab302eb4c52))
* **intl_datetimeformat:** compile IANA zones for Hermes Test262 ([#7720](https://github.com/formatjs/formatjs/issues/7720)) ([7fc5699](https://github.com/formatjs/formatjs/commit/7fc5699f75795d88b4d5dd63bffd6aa172955b07))
* **intl_datetimeformat:** delegate Date locale methods ([#7719](https://github.com/formatjs/formatjs/issues/7719)) ([b84b214](https://github.com/formatjs/formatjs/commit/b84b214e735f0779905a0fa0a64c317f7e8393c9))
* **intl_datetimeformat:** expose nonconstructible format getter ([#7722](https://github.com/formatjs/formatjs/issues/7722)) ([b55298e](https://github.com/formatjs/formatjs/commit/b55298e5c6b8e9edbf815297aa6115d28b7c2096))
* **intl_hermes:** capture collation enumeration during contrib setup ([#7763](https://github.com/formatjs/formatjs/issues/7763)) ([a4fca8d](https://github.com/formatjs/formatjs/commit/a4fca8d8276b81d0d17c91e1c548de4520c6b4e5))
* **intl_locale:** prefer likely script for locale aliases ([#7744](https://github.com/formatjs/formatjs/issues/7744)) ([f6103eb](https://github.com/formatjs/formatjs/commit/f6103eb58f802295a1a14d779ae415bff25b5f64))
* **intl_pluralrules:** keep Chinese rules and cross-check ICU4C/J/X ([#7756](https://github.com/formatjs/formatjs/issues/7756)) ([2b28e39](https://github.com/formatjs/formatjs/commit/2b28e39b9e53b2b673977ae2b9d3586287fe977d))
* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Performance Improvements

* **@formatjs/intl-getcanonicallocales:** reduce Hermes canonicalization overhead ([#7773](https://github.com/formatjs/formatjs/issues/7773)) ([ae083ba](https://github.com/formatjs/formatjs/commit/ae083baa41c5e751363ac0b8216e9f2a61f68734))
* **@formatjs/intl-getcanonicallocales:** skip array Locale brand errors ([#7770](https://github.com/formatjs/formatjs/issues/7770)) ([aac6320](https://github.com/formatjs/formatjs/commit/aac632083e89d82b366057e1524e6a2f1c62868e))
* **intl_collator:** compare borrowed UTF-16 without JSON ([c41b617](https://github.com/formatjs/formatjs/commit/c41b6171e12e91904a32536c941c43e22f6dfe14))
* **intl_hermes:** enable ThinLTO for release SDK archives ([#7788](https://github.com/formatjs/formatjs/issues/7788)) ([89a4a3f](https://github.com/formatjs/formatjs/commit/89a4a3fa54a8586b2a427652ac8a23447e47bded))
* **intl_listformat:** append private inputs without descriptors ([#7780](https://github.com/formatjs/formatjs/issues/7780)) ([a675d0b](https://github.com/formatjs/formatjs/commit/a675d0be9a156c659f6fdb78d36b9d6e2ae3c3a0))
* **intl_listformat:** authorize fixed string joins in Rust ([#7796](https://github.com/formatjs/formatjs/issues/7796)) ([d6a9b7d](https://github.com/formatjs/formatjs/commit/d6a9b7d7d606186add24eba0ac523679e1d5eba8))
* **intl_listformat:** avoid argument arrays in parts decoder ([e484c1b](https://github.com/formatjs/formatjs/commit/e484c1ba8172ae45ad407d32c254350d743bdeed))
* **intl_listformat:** build safe parts records directly ([#7752](https://github.com/formatjs/formatjs/issues/7752)) ([11c95b6](https://github.com/formatjs/formatjs/commit/11c95b6a0fd9b576c961bd531b2292c0d3ced42d))
* **intl_listformat:** fuse default Hermes construction ([#7769](https://github.com/formatjs/formatjs/issues/7769)) ([c443d60](https://github.com/formatjs/formatjs/commit/c443d6071ec97ac136fa671bdb34d43192ce7a49))
* **intl_listformat:** keep short list inputs on stack ([#7787](https://github.com/formatjs/formatjs/issues/7787)) ([9be86f8](https://github.com/formatjs/formatjs/commit/9be86f80c27b2eb4a67d7455b11bd5c128392dc9))
* **intl_listformat:** pass short lists as native arguments ([#7793](https://github.com/formatjs/formatjs/issues/7793)) ([b03d4b3](https://github.com/formatjs/formatjs/commit/b03d4b34a91e55ed4c2b347b9ede6d3312e7c01b))
* **intl_listformat:** reuse private Hermes constructor values ([#7782](https://github.com/formatjs/formatjs/issues/7782)) ([3d73897](https://github.com/formatjs/formatjs/commit/3d7389793afdd3dae4cd0f38e6eaaf28e79df472))
* **intl_locale:** compact records and fix private-use updates ([#7794](https://github.com/formatjs/formatjs/issues/7794)) ([0ceaf91](https://github.com/formatjs/formatjs/commit/0ceaf91aa8c21158ec78355434cf02c2386ea5fa))
* **intl_locale:** defer Hermes scalar snapshots and fuse default construction ([#7762](https://github.com/formatjs/formatjs/issues/7762)) ([06dac6c](https://github.com/formatjs/formatjs/commit/06dac6c20db2f4fd214ae5225847a561a22d02ae))
* **intl_locale:** retain prepared matchers in native registries ([#7768](https://github.com/formatjs/formatjs/issues/7768)) ([a395be7](https://github.com/formatjs/formatjs/commit/a395be797f2c05387045451e4e3b7420abf4b929))
* **intl_locale:** reuse immutable Hermes locale models ([#7767](https://github.com/formatjs/formatjs/issues/7767)) ([427eb62](https://github.com/formatjs/formatjs/commit/427eb62d9d9668d0b9eeb97b5a02b1422fffa1fc))
* **intl_pluralrules:** pass range inputs without JSON ([#7777](https://github.com/formatjs/formatjs/issues/7777)) ([cf80587](https://github.com/formatjs/formatjs/commit/cf805872b1b588d2bd20bb65ffee83c1cda3a47a))
* **intl_pluralrules:** reuse constructor tables and serialize options directly ([#7779](https://github.com/formatjs/formatjs/issues/7779)) ([fb690de](https://github.com/formatjs/formatjs/commit/fb690dea024543cac825f275ebd821a08b8b1cc3))
* **intl_pluralrules:** reuse validated constructor records ([#7795](https://github.com/formatjs/formatjs/issues/7795)) ([bb20238](https://github.com/formatjs/formatjs/commit/bb20238a4e05de0213ff3539cdb1b368ff13a89b))
* **intl_pluralrules:** select without JSON bridge ([#7736](https://github.com/formatjs/formatjs/issues/7736)) ([efaa2e2](https://github.com/formatjs/formatjs/commit/efaa2e251f521a12ecf465b5d222147d3fb1b15e))
* **intl_pluralrules:** streamline Hermes construction and selection ([#7758](https://github.com/formatjs/formatjs/issues/7758)) ([08db5df](https://github.com/formatjs/formatjs/commit/08db5df5e86bf9b07df55fea8127bdfa46a72cb5))
* **intl_relativetimeformat:** avoid reflective intrinsic calls ([#7774](https://github.com/formatjs/formatjs/issues/7774)) ([004ea36](https://github.com/formatjs/formatjs/commit/004ea36eb1208e5176b350df8797ef1ce0643170))
* **intl_relativetimeformat:** pass numbers directly from Hermes ([#7786](https://github.com/formatjs/formatjs/issues/7786)) ([448bef3](https://github.com/formatjs/formatjs/commit/448bef30b57f57c41fcddcd81ebd60cdfa5f8f9f))
* **intl_relativetimeformat:** pass parts inputs without JSON ([#7776](https://github.com/formatjs/formatjs/issues/7776)) ([c91f0fc](https://github.com/formatjs/formatjs/commit/c91f0fc4a73809bf47a2a73fcdab5dd42bf484eb))
* **intl_relativetimeformat:** serialize validated Hermes options directly ([#7772](https://github.com/formatjs/formatjs/issues/7772)) ([a93e8cf](https://github.com/formatjs/formatjs/commit/a93e8cf54529582047f41ff1dfb4ed0c01098a14))
* **intl_segmenter:** avoid JSON in Hermes hot path ([#7734](https://github.com/formatjs/formatjs/issues/7734)) ([f0a9397](https://github.com/formatjs/formatjs/commit/f0a93973afcab9a5ce37fe9dc31b020f97cba31e))
