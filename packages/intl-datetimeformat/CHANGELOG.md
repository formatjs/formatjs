# Change Log

All notable changes to this project will be documented in this file.
See [Conventional Commits](https://conventionalcommits.org) for commit guidelines.

## [9.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@9.0.2...@formatjs/intl-datetimeformat@9.0.3) (2027-01-02)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** keep the requested date widths in ranges with a time ([#8704](https://github.com/formatjs/formatjs/issues/8704)) ([b21faea](https://github.com/formatjs/formatjs/commit/b21faeae1156e079eaa3046ce34f2f951efad57a))


### Performance Improvements

* **@formatjs/intl-datetimeformat:** expand range patterns when a locale first formats ([#8732](https://github.com/formatjs/formatjs/issues/8732)) ([8b7065d](https://github.com/formatjs/formatjs/commit/8b7065d9a0a21bc51add59ba2ab75d8e1a8b6ab5))

## [9.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@9.0.1...@formatjs/intl-datetimeformat@9.0.2) (2026-12-29)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** keep a 2-digit hour with a day period on 24-hour clocks ([#8646](https://github.com/formatjs/formatjs/issues/8646)) ([182e55d](https://github.com/formatjs/formatjs/commit/182e55d4d9b63bf31ae9efa84219b19844b875d5))
* **@formatjs/intl-datetimeformat:** keep date padding with timeZoneName ([#8584](https://github.com/formatjs/formatjs/issues/8584)) ([2f92c1b](https://github.com/formatjs/formatjs/commit/2f92c1be1469ebd16a5be215ed892445463bf9a5))
* **@formatjs/intl-datetimeformat:** keep the long weekday pattern with a long month ([#8598](https://github.com/formatjs/formatjs/issues/8598)) ([9a4da10](https://github.com/formatjs/formatjs/commit/9a4da101e381fdb1a7769253cd98d2e6a4633eed))
* **@formatjs/intl-datetimeformat:** preserve timezone punctuation and template precedence ([#8617](https://github.com/formatjs/formatjs/issues/8617)) ([84bbe12](https://github.com/formatjs/formatjs/commit/84bbe1213633003c35236e0255b4dee3209a2ebc))
* **@formatjs/intl-datetimeformat:** show the date once in same-day ranges with seconds ([#8647](https://github.com/formatjs/formatjs/issues/8647)) ([2e0cd3f](https://github.com/formatjs/formatjs/commit/2e0cd3fdb3d354b4f89ae37c0c323e675bdc7362))
* **@formatjs/intl-datetimeformat:** show the year in month and day ranges across years ([9bd27da](https://github.com/formatjs/formatjs/commit/9bd27da36664c1c2a073e058d14379c5c3dd6368))

## [9.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@9.0.0...@formatjs/intl-datetimeformat@9.0.1) (2026-12-21)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** respect 2-digit year in formatRange ([#8556](https://github.com/formatjs/formatjs/issues/8556)) ([16742f9](https://github.com/formatjs/formatjs/commit/16742f927d014c83def2cd5a95a69bcf259a706d))

## [9.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@8.2.4...@formatjs/intl-datetimeformat@9.0.0) (2026-12-19)


### ⚠ BREAKING CHANGES

* **@formatjs/ts-transformer:** `@formatjs/ts-transformer` now uses TypeScript 7.1's `typescript/ast`, `typescript/ast/factory`, and `typescript/sync` APIs as a standalone source-to-source `transform(sourceText, opts)` / `transformSourceFile(sf, opts)` transform instead of the removed TS <= 6 `TransformerFactory` API. The `ts-jest-integration` subpath export, `ts-jest`, `ts-loader`, and the `@typescript/typescript6` compatibility shim have been removed across the repository.

### Features

* **@formatjs/ts-transformer:** upgrade to TypeScript 7.1.2 and drop TS 6 ([#8527](https://github.com/formatjs/formatjs/issues/8527)) ([3b8872a](https://github.com/formatjs/formatjs/commit/3b8872a225a462aa028bfa85f54e3d0f873f3273))


### Bug Fixes

* **@formatjs/intl-datetimeformat:** apply CLDR metazone DST overrides for permanent and negative DST time zones ([#8523](https://github.com/formatjs/formatjs/issues/8523)) ([3287fd0](https://github.com/formatjs/formatjs/commit/3287fd0c726ef27ee95625f9ef9b7e7739e43127))

## [8.2.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@8.2.3...@formatjs/intl-datetimeformat@8.2.4) (2026-12-18)


### Bug Fixes

* build .iife.js bundles as IIFEs ([#8499](https://github.com/formatjs/formatjs/issues/8499)) ([0886180](https://github.com/formatjs/formatjs/commit/0886180fe6e6790371086b6f1ee565cd8f10cc84))

## [8.2.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@8.2.2...@formatjs/intl-datetimeformat@8.2.3) (2026-12-04)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.10.4

## [8.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@8.2.1...@formatjs/intl-datetimeformat@8.2.2) (2026-11-26)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** accept native timezone canonicalization ([#8236](https://github.com/formatjs/formatjs/issues/8236)) ([f278846](https://github.com/formatjs/formatjs/commit/f278846fbe6617d2fc9dffa6a655b10e3a665ba9))
* **@formatjs/intl-datetimeformat:** check native numeric time zone offsets ([#8219](https://github.com/formatjs/formatjs/issues/8219)) ([c001514](https://github.com/formatjs/formatjs/commit/c0015148b035ff513b9fd408e6844e218564b200))
* **@formatjs/intl-datetimeformat:** defer unused range fallback ([#8193](https://github.com/formatjs/formatjs/issues/8193)) ([385e6cd](https://github.com/formatjs/formatjs/commit/385e6cd05d298e536ba6a5c080b97c7c0b129a5e))
* **@formatjs/intl-datetimeformat:** detect missing range parts support ([#8197](https://github.com/formatjs/formatjs/issues/8197)) ([3ac024e](https://github.com/formatjs/formatjs/commit/3ac024e78bedcf9efcd0b75e2c047f581cf17235))
* **@formatjs/intl-datetimeformat:** fall back when host probes throw ([#8217](https://github.com/formatjs/formatjs/issues/8217)) ([ee5befa](https://github.com/formatjs/formatjs/commit/ee5befa5f4907677e209dc0d8a0fb4a02c8b3113))
* **@formatjs/intl-datetimeformat:** guard host time zone probe installation ([#8187](https://github.com/formatjs/formatjs/issues/8187)) ([e20408f](https://github.com/formatjs/formatjs/commit/e20408f9da04464ac504d50cacd817b97e14f980))
* **@formatjs/intl-datetimeformat:** isolate calendar locale records ([#8205](https://github.com/formatjs/formatjs/issues/8205)) ([aa778a7](https://github.com/formatjs/formatjs/commit/aa778a7446a12660779edaf36865ab2b066d46b7))
* **@formatjs/intl-datetimeformat:** isolate optional interval data ([#8206](https://github.com/formatjs/formatjs/issues/8206)) ([dc98908](https://github.com/formatjs/formatjs/commit/dc98908b341f256d0dc841ef4c898f30283315ee))
* **@formatjs/intl-datetimeformat:** keep calendar names in their own records ([#8210](https://github.com/formatjs/formatjs/issues/8210)) ([33d1083](https://github.com/formatjs/formatjs/commit/33d10838aefc1b7ab52907d9b58f63e7301bfd25))
* **@formatjs/intl-datetimeformat:** keep legacy style connectors private ([#8204](https://github.com/formatjs/formatjs/issues/8204)) ([bfb4dfc](https://github.com/formatjs/formatjs/commit/bfb4dfce0d77b3a96138ed745ea6d2efee69842b))
* **@formatjs/intl-datetimeformat:** require callable host methods ([#8200](https://github.com/formatjs/formatjs/issues/8200)) ([c8b1743](https://github.com/formatjs/formatjs/commit/c8b174395c2d0f262c1469885f0d3eb9fa05d7bf))
* **@formatjs/intl-datetimeformat:** retain cold calendar style operations ([#8186](https://github.com/formatjs/formatjs/issues/8186)) ([86a0322](https://github.com/formatjs/formatjs/commit/86a03223fda07c68e49aeed39eaf33e6d154f11f))
* **@formatjs/intl-datetimeformat:** retain lazy interval preparation operations ([#8182](https://github.com/formatjs/formatjs/issues/8182)) ([2b3c481](https://github.com/formatjs/formatjs/commit/2b3c481e4537cf237bc3fe84b85867cdeff5cf77))
* **@formatjs/intl-datetimeformat:** retain NumberFormat intrinsic ([#8162](https://github.com/formatjs/formatjs/issues/8162)) ([4ce3292](https://github.com/formatjs/formatjs/commit/4ce3292b20519a9af8f9d4889dd8d0928b554357))
* **@formatjs/intl-datetimeformat:** substitute time pattern fields literally ([#8168](https://github.com/formatjs/formatjs/issues/8168)) ([882c359](https://github.com/formatjs/formatjs/commit/882c359a75c18b252055d5197366308c16e39168))
* align Intl polyfills with ECMA-402 ([#8160](https://github.com/formatjs/formatjs/issues/8160)) ([23504c1](https://github.com/formatjs/formatjs/commit/23504c1a13b096ea8890fdfb5cc65b5603e59f8a))
* **deps:** normalize Intl locale data keys without Unicode options ([#8222](https://github.com/formatjs/formatjs/issues/8222)) ([fcadd8e](https://github.com/formatjs/formatjs/commit/fcadd8e27906e570008627baf28ccb6084150a2e))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.10.3

## [8.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@8.2.0...@formatjs/intl-datetimeformat@8.2.1) (2026-11-23)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** capture private cache operations ([#8107](https://github.com/formatjs/formatjs/issues/8107)) ([0d4ede7](https://github.com/formatjs/formatjs/commit/0d4ede7e982af51cf1875700202b5e7194f64bc9))
* **@formatjs/intl-datetimeformat:** correct Temporal gap bounds and range records ([8c97864](https://github.com/formatjs/formatjs/commit/8c978647f34c270b0f0890f849c94b8705be5e85))
* **@formatjs/intl-datetimeformat:** isolate private Temporal range traversal ([9bff74e](https://github.com/formatjs/formatjs/commit/9bff74e7e3fd1f0219eff6f105c075c6d12ce2e4))
* **@formatjs/intl-datetimeformat:** keep alternate style records private ([ffa4be5](https://github.com/formatjs/formatjs/commit/ffa4be5aeffc482a2739cbc4518f3e2929f3aa89))
* **@formatjs/intl-datetimeformat:** keep combined style construction private ([8a165b4](https://github.com/formatjs/formatjs/commit/8a165b48e296f5a0dc5a2af6525df5dc881567ac))
* **@formatjs/intl-datetimeformat:** keep owned bound formatter state private ([f3daf56](https://github.com/formatjs/formatjs/commit/f3daf56f1030160fd796d1e34e013ef3febc98bd))
* **@formatjs/intl-datetimeformat:** keep range precision lookup private ([d36aef0](https://github.com/formatjs/formatjs/commit/d36aef0519b901d5be6590e5d33ce2fb8399a775))
* **@formatjs/intl-datetimeformat:** keep timestamp clipping on Numbers ([#8096](https://github.com/formatjs/formatjs/issues/8096)) ([8f68859](https://github.com/formatjs/formatjs/commit/8f688596db2aa01c22c03a0932639a85307f7bf7))
* **@formatjs/intl-datetimeformat:** keep timezone lookup private ([cea6701](https://github.com/formatjs/formatjs/commit/cea6701a698f3411f3231c25a573f651a690a77e))
* **@formatjs/intl-datetimeformat:** normalize nonpositive display years ([#8106](https://github.com/formatjs/formatjs/issues/8106)) ([fe9fe72](https://github.com/formatjs/formatjs/commit/fe9fe722948a67ab1a4e0eecf719efed02c53241))
* **@formatjs/intl-datetimeformat:** preserve date pattern records ([#8104](https://github.com/formatjs/formatjs/issues/8104)) ([b14a361](https://github.com/formatjs/formatjs/commit/b14a3612991269d167984fee01025a4c9780e42a))
* **@formatjs/intl-datetimeformat:** preserve signed local-time years ([#8110](https://github.com/formatjs/formatjs/issues/8110)) ([0030a91](https://github.com/formatjs/formatjs/commit/0030a91feca676990ef7a826dcffd0427493afd1))
* **@formatjs/intl-datetimeformat:** protect Temporal local-time conversions ([#8112](https://github.com/formatjs/formatjs/issues/8112)) ([ffdc7b7](https://github.com/formatjs/formatjs/commit/ffdc7b77b009a3ca2a5d715cfcca145fcdebde84))
* **@formatjs/intl-datetimeformat:** share UTC offset scanner with Temporal ([#8111](https://github.com/formatjs/formatjs/issues/8111)) ([0f3ce0a](https://github.com/formatjs/formatjs/commit/0f3ce0a4fb57788223c3e18f8949dff3c1b77c36))
* **@formatjs/intl-datetimeformat:** throw intrinsic errors for missing range endpoints ([c1451d1](https://github.com/formatjs/formatjs/commit/c1451d161abf931e4e4bdc1a7472e94f10301891))
* **@formatjs/intl-datetimeformat:** use canonical rows for Temporal aliases ([fd2887b](https://github.com/formatjs/formatjs/commit/fd2887b1e7b633fdea0495aba561de5572127737))
* **@formatjs/intl-datetimeformat:** use intrinsic receiver errors ([ebc26bb](https://github.com/formatjs/formatjs/commit/ebc26bb4f0db5a0b048f03c56b4232824f383d7b))
* **@formatjs/intl-datetimeformat:** use intrinsics for Temporal formatter setup ([c6144f0](https://github.com/formatjs/formatjs/commit/c6144f0a173fb85648149271d969291417ea0047))
* **@formatjs/temporal:** align fold probes and keep spec links inline ([d50198b](https://github.com/formatjs/formatjs/commit/d50198b52a506d527955b8f60dde0f0431217d8b))
* **@formatjs/temporal:** correct borrowed date windows and range equality ([0023097](https://github.com/formatjs/formatjs/commit/0023097ebb6ef33e793ba10a2ac6708cc06b62f9))
* **@formatjs/temporal:** enumerate exact owned Intl timezone candidates ([65e1aea](https://github.com/formatjs/formatjs/commit/65e1aea0642133fceb195259c0152ee940214da8))
* **@formatjs/temporal:** fix array allocation and value comparison ([#8101](https://github.com/formatjs/formatjs/issues/8101)) ([2dcd6d9](https://github.com/formatjs/formatjs/commit/2dcd6d94993b81e4127d0f9289449fce040e3c03))
* **@formatjs/temporal:** guard date probes and formatter records ([828dab6](https://github.com/formatjs/formatjs/commit/828dab6a7d6d92261e460816792c0b765daa39a8))
* **@formatjs/temporal:** isolate private defaults from prototypes ([#8080](https://github.com/formatjs/formatjs/issues/8080)) ([0104ced](https://github.com/formatjs/formatjs/commit/0104ced29bff188e5be3b37ef431e6eb0c595390))
* **@formatjs/temporal:** isolate timezone and Intl internal operations ([43f4e2c](https://github.com/formatjs/formatjs/commit/43f4e2c08d5cbd10e9d38410b98ebb332ab7e4d6))
* **@formatjs/temporal:** preserve private locale and interval operations ([63a94b0](https://github.com/formatjs/formatjs/commit/63a94b021ce97afe8b414f7e4301777ff59e9ac5))
* **@formatjs/temporal:** preserve private reader and calendar operations ([24fd91a](https://github.com/formatjs/formatjs/commit/24fd91a558f8e44f8cf1b726c7f4e964cf6a2647))
* **@formatjs/temporal:** protect private formatter record copies ([#8088](https://github.com/formatjs/formatjs/issues/8088)) ([e889cf1](https://github.com/formatjs/formatjs/commit/e889cf185143814df2fdcce8c6a68ecfc34cf204))
* **@formatjs/temporal:** read exact owned timezone transitions ([f8ac7b5](https://github.com/formatjs/formatjs/commit/f8ac7b5f7d3eb14dca8dd3c6a90c6ce647f2792f))
* **@formatjs/temporal:** refresh host caches after timezone reload ([756082c](https://github.com/formatjs/formatjs/commit/756082c302fa74cd50e5fa93cdc23add40d95168))
* **@formatjs/temporal:** resolve clipped gaps and extended footer offsets ([61de01b](https://github.com/formatjs/formatjs/commit/61de01b8de753f803058395f6e78910eb5e8f40a))
* **@formatjs/temporal:** resolve day starts across the minimum Instant ([01a22c5](https://github.com/formatjs/formatjs/commit/01a22c56f0946b30b335b2e26a13135edee83885))
* **@formatjs/temporal:** resolve overlapping timezone boundaries ([2780423](https://github.com/formatjs/formatjs/commit/2780423b2c9bbe296d1ce7c79176eb49a2d6f184))
* **@formatjs/temporal:** resolve owned Intl gaps from exact boundaries ([07ae87c](https://github.com/formatjs/formatjs/commit/07ae87c16ec39cc1af21cecd26f203b381891e93))
* **@formatjs/temporal:** retain finite future timezone transitions ([0469dcc](https://github.com/formatjs/formatjs/commit/0469dcc1cb32350ba8dadf5ea297b3a40aa0c43f))
* **@formatjs/temporal:** retain intrinsic array predicates ([#8076](https://github.com/formatjs/formatjs/issues/8076)) ([0274516](https://github.com/formatjs/formatjs/commit/02745160c469d642d24600188ca7d1cc8e644157))
* **@formatjs/temporal:** retain private Intl invocation operations ([b8c46f7](https://github.com/formatjs/formatjs/commit/b8c46f7054bb7278b4db67404177ba5c9006f7cf))
* **@formatjs/temporal:** retain private list search intrinsics ([#8083](https://github.com/formatjs/formatjs/issues/8083)) ([8e1640b](https://github.com/formatjs/formatjs/commit/8e1640bff229a5eef33f797c3a4318fb471cddd8))
* **@formatjs/temporal:** use intrinsic constructor instance checks ([#8098](https://github.com/formatjs/formatjs/issues/8098)) ([f40473d](https://github.com/formatjs/formatjs/commit/f40473d9acb6f83a0ff7996f1bd87eefccb61f48))
* **@formatjs/temporal:** validate owned Intl candidates at Instant limits ([555ea7b](https://github.com/formatjs/formatjs/commit/555ea7b26cca0633d8c1c3633ed1766ea462b224))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.10.2

## [8.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@8.1.0...@formatjs/intl-datetimeformat@8.2.0) (2026-11-18)


### Features

* **react-intl:** support Temporal formatting inputs ([ea82872](https://github.com/formatjs/formatjs/commit/ea8287271110d35123c3228af03d9b9d84caaf21))

## [8.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@8.0.3...@formatjs/intl-datetimeformat@8.1.0) (2026-11-17)


### Features

* **@formatjs/temporal:** add Temporal for TypeScript, Rust and Hermes ([#8016](https://github.com/formatjs/formatjs/issues/8016)) ([8d5f2a4](https://github.com/formatjs/formatjs/commit/8d5f2a4064cd0bb6e9310b9d91f4daf4f1399582))
* **@formatjs/temporal:** document release and share owned calendars ([#8026](https://github.com/formatjs/formatjs/issues/8026)) ([9da6995](https://github.com/formatjs/formatjs/commit/9da69951b1b35811a971fec9f4ddd802fdba6cfb))


### Bug Fixes

* **@formatjs/intl-datetimeformat:** preserve future timezone rules ([#7941](https://github.com/formatjs/formatjs/issues/7941)) ([be1683e](https://github.com/formatjs/formatjs/commit/be1683ed9d0b2661e2ac4f31f18de8de1e325f66))
* **@formatjs/intl-datetimeformat:** preserve timezone identifiers ([#7928](https://github.com/formatjs/formatjs/issues/7928)) ([62d33d9](https://github.com/formatjs/formatjs/commit/62d33d93a6e916d4dc81bd80f2d274c9c8f93014))

## [8.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@8.0.2...@formatjs/intl-datetimeformat@8.0.3) (2026-11-08)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** align range formatting with ECMA-402 and CLDR ([#7872](https://github.com/formatjs/formatjs/issues/7872)) ([136d91b](https://github.com/formatjs/formatjs/commit/136d91b26f94d64bafd048196f4c84734ed1e7c7))
* declare sideEffects for the Intl polyfill packages ([#7869](https://github.com/formatjs/formatjs/issues/7869)) ([d2f7a6f](https://github.com/formatjs/formatjs/commit/d2f7a6fab5c33c9855c6ba32e062b0d05a721aa3))

## [8.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@8.0.1...@formatjs/intl-datetimeformat@8.0.2) (2026-11-01)


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.10

## [8.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@8.0.0...@formatjs/intl-datetimeformat@8.0.1) (2026-10-31)


### Performance Improvements

* **@formatjs/intl-datetimeformat:** streamline numeric rendering ([cc09570](https://github.com/formatjs/formatjs/commit/cc09570af93673c056f2766cdf12d2951df5d949))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.9
    * @formatjs/intl-localematcher bumped to 0.10.1

## [8.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.9.0...@formatjs/intl-datetimeformat@8.0.0) (2026-10-31)


### ⚠ BREAKING CHANGES

* Locale-data exports follow CLDR 49: five locales added, 114 removed upstream.

### Features

* upgrade CLDR data to v49 ([#7827](https://github.com/formatjs/formatjs/issues/7827)) ([1618c29](https://github.com/formatjs/formatjs/commit/1618c29b7984ab04e56799284014e058e530b4bb))


### Performance Improvements

* load Test262 preludes from declared files ([#7826](https://github.com/formatjs/formatjs/issues/7826)) ([35bcbe9](https://github.com/formatjs/formatjs/commit/35bcbe95c77a4e0a2e5b950f216112836c002408))
* trim combined Test262 prelude data ([#7818](https://github.com/formatjs/formatjs/issues/7818)) ([598c24a](https://github.com/formatjs/formatjs/commit/598c24ab2afe580a8ccb3676a1f786797ffd3a11))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.8

## [7.9.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.8.2...@formatjs/intl-datetimeformat@7.9.0) (2026-10-30)


### Features

* **intl_datetimeformat:** port DateTimeFormat to Rust and Hermes ([#7698](https://github.com/formatjs/formatjs/issues/7698)) ([270aa61](https://github.com/formatjs/formatjs/commit/270aa61c835bfc96499843345242710508952777))


### Bug Fixes

* **@formatjs/intl-datetimeformat:** update IANA timezone database to 2026f ([#7748](https://github.com/formatjs/formatjs/issues/7748)) ([a45f09f](https://github.com/formatjs/formatjs/commit/a45f09f4dd5b01f82d8dfdf1c88e91cfcaf3bf98))
* **intl_datetimeformat:** compile IANA zones for Hermes Test262 ([#7720](https://github.com/formatjs/formatjs/issues/7720)) ([7fc5699](https://github.com/formatjs/formatjs/commit/7fc5699f75795d88b4d5dd63bffd6aa172955b07))
* release Intl crates through Bazel and shared workflow ([#7727](https://github.com/formatjs/formatjs/issues/7727)) ([53de4af](https://github.com/formatjs/formatjs/commit/53de4af2e5a1b0c9c56a6fde05304274b43f188b))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.10.0

## [7.8.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.8.1...@formatjs/intl-datetimeformat@7.8.2) (2026-10-19)


### Bug Fixes

* align stand-alone weekday names across TypeScript and Rust ([#7634](https://github.com/formatjs/formatjs/issues/7634)) ([54ab77d](https://github.com/formatjs/formatjs/commit/54ab77d889572e8f253d4b7e22b6e26bebca65fe))

## [7.8.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.8.0...@formatjs/intl-datetimeformat@7.8.1) (2026-10-05)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** update IANA timezone database to 2026e ([#7547](https://github.com/formatjs/formatjs/issues/7547)) ([ba169ba](https://github.com/formatjs/formatjs/commit/ba169ba75360cbed2ce5f9ad1f1f88c1e874334e))

## [7.8.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.7.1...@formatjs/intl-datetimeformat@7.8.0) (2026-09-18)


### Features

* **@formatjs/intl-datetimeformat:** split optional calendar locales ([#7447](https://github.com/formatjs/formatjs/issues/7447)) ([82f05a4](https://github.com/formatjs/formatjs/commit/82f05a4c7e1c18ce6361f289b6bdb3b0f9b3d2a0))

## [7.7.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.7.0...@formatjs/intl-datetimeformat@7.7.1) (2026-09-14)


### Bug Fixes

* **@formatjs/intl-datetimeformat:** update IANA timezone database to 2026d ([#7395](https://github.com/formatjs/formatjs/issues/7395)) ([9ddf1cd](https://github.com/formatjs/formatjs/commit/9ddf1cdd92d3a1c8c558ce53391e269720d9ebdc))

## [7.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.6.2...@formatjs/intl-datetimeformat@7.7.0) (2026-09-12)


### Features

* **@formatjs/intl-datetimeformat:** support optional CLDR calendars ([#7356](https://github.com/formatjs/formatjs/issues/7356)) ([abdfe7e](https://github.com/formatjs/formatjs/commit/abdfe7e7a0563290224092410ab5953d6b18f57d))
* **@formatjs/intl-datetimeformat:** support Temporal inputs ([#7355](https://github.com/formatjs/formatjs/issues/7355)) ([669d2d7](https://github.com/formatjs/formatjs/commit/669d2d7c68ad1eafea2c78748c99a95e44746201))


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.9.0

## 7.6.2 (2026-09-10)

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
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7138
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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.6.1...@formatjs/intl-datetimeformat@7.6.2


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.8.14

## 7.6.1 (2026-08-30)

<!-- Release notes generated using configuration in .github/release.yml at main -->

## What's Changed
* fix(formatjs_cli): extract id-only messages by @longlho in https://github.com/formatjs/formatjs/pull/6962
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6955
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
* feat(formatjs_intl): support precompiled catalogs by @longlho in https://github.com/formatjs/formatjs/pull/6985
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6984
* build: remove root npmrc by @longlho in https://github.com/formatjs/formatjs/pull/6988
* fix: skip unpublished Rust crates by @longlho in https://github.com/formatjs/formatjs/pull/6992
* fix: handle Cargo publish and merge options by @longlho in https://github.com/formatjs/formatjs/pull/6993
* fix(formatjs_cli): fail on input resolution errors by @longlho in https://github.com/formatjs/formatjs/pull/7005
* feat(formatjs_intl): add extractable format_message macro by @longlho in https://github.com/formatjs/formatjs/pull/7018
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/6997
* feat(formatjs_intl): accept inline named values by @longlho in https://github.com/formatjs/formatjs/pull/7031
* chore(deps): exclude Renovate from release notes by @longlho in https://github.com/formatjs/formatjs/pull/7030
* feat(eslint-plugin-formatjs): detect glued placeholders by @longlho in https://github.com/formatjs/formatjs/pull/7036
* docs: cover units and calendar names in i18n skill by @longlho in https://github.com/formatjs/formatjs/pull/7042
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7037
* fix(@formatjs/cli-lib): use native extraction by @longlho in https://github.com/formatjs/formatjs/pull/7046
* fix: recover partial npm releases by @longlho in https://github.com/formatjs/formatjs/pull/7053
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7047
* docs: sync i18n best practices skill and guide by @longlho in https://github.com/formatjs/formatjs/pull/7062
* feat: add localization review and translation skills by @longlho in https://github.com/formatjs/formatjs/pull/7065
* docs: add top-level skills section by @longlho in https://github.com/formatjs/formatjs/pull/7066
* refactor: replace Vike with static Vite docs by @longlho in https://github.com/formatjs/formatjs/pull/7068
* docs: add agent skills overview by @longlho in https://github.com/formatjs/formatjs/pull/7069
* docs: document native date range formatting by @longlho in https://github.com/formatjs/formatjs/pull/7070
* test: add local Codex skill evals by @longlho in https://github.com/formatjs/formatjs/pull/7071
* feat(eslint-plugin-formatjs): allow conditional ICU element blocklists by @longlho in https://github.com/formatjs/formatjs/pull/7073
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7064
* test: use neutral brands in skill evals by @longlho in https://github.com/formatjs/formatjs/pull/7090
* feat(formatjs_cli): extract messages from Python by @longlho in https://github.com/formatjs/formatjs/pull/7097
* fix: tighten formatted value placeholder guidance by @longlho in https://github.com/formatjs/formatjs/pull/7099
* fix: retain binary-only Cargo release candidates by @longlho in https://github.com/formatjs/formatjs/pull/7102
* chore: release main by @formatjsproject in https://github.com/formatjs/formatjs/pull/7079
* fix: enable Git long paths for Windows release by @longlho in https://github.com/formatjs/formatjs/pull/7105
* build: cross-compile release artifacts on Linux by @longlho in https://github.com/formatjs/formatjs/pull/7106
* build: add Python native wheel scaffolding by @longlho in https://github.com/formatjs/formatjs/pull/7108
* build: migrate to bazel_lib by @longlho in https://github.com/formatjs/formatjs/pull/7109
* feat: add Python bindings for Rust intl packages by @longlho in https://github.com/formatjs/formatjs/pull/7111
* fix: configure Python Release Please strategy by @longlho in https://github.com/formatjs/formatjs/pull/7114
* fix: bootstrap Python package versions by @longlho in https://github.com/formatjs/formatjs/pull/7117
* build(deps): regenerate Bazel lockfile in Renovate updates by @longlho in https://github.com/formatjs/formatjs/pull/7119

## New Contributors
* @ijlee2 made their first contribution in https://github.com/formatjs/formatjs/pull/6946
* @formatjsproject made their first contribution in https://github.com/formatjs/formatjs/pull/6997

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.6.0...@formatjs/intl-datetimeformat@7.6.1

## 7.6.0 (2026-07-30)

## What's Changed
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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.5.2...@formatjs/intl-datetimeformat@7.6.0

## 7.5.2 (2026-07-17)

## What's Changed
* fix(deps): update dependency eslint-plugin-formatjs to v6.4.17 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6885
* fix(deps): update formatjs monorepo by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6886
* chore(deps): update dependency vite to v8.1.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6887
* chore(deps): update dependency @babel/types to v8.0.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6888
* chore(deps): update dependency lucide-react to v1.24.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6889
* fix(@formatjs/intl-datetimeformat): apply Date method defaults by @longlho in https://github.com/formatjs/formatjs/pull/6893
* chore(deps): update rust crate regex to v1.13.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6890
* chore(deps): update pnpm to v11.11.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6892


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.5.1...@formatjs/intl-datetimeformat@7.5.2

## 7.5.1 (2026-07-16)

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

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.5.0...@formatjs/intl-datetimeformat@7.5.1


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.8.13

## 7.5.0 (2026-07-11)

## What's Changed
* fix(@formatjs/icu-skeleton-parser): map e/c weekday counts 4/5/6 to long/narrow/short by @spokodev in https://github.com/formatjs/formatjs/pull/6852
* fix(deps): materialize published package manifests by @longlho in https://github.com/formatjs/formatjs/pull/6844
* feat(@formatjs/intl-datetimeformat): update IANA timezone database to 2026c by @longlho in https://github.com/formatjs/formatjs/pull/6854
* build(@formatjs/intl-datetimeformat): make tzdata generation hermetic by @longlho in https://github.com/formatjs/formatjs/pull/6855
* fix(deps): update package manifests in release PRs by @longlho in https://github.com/formatjs/formatjs/pull/6856
* docs: update upgrade guide to reflect relaxed React 18 support by @yslpn in https://github.com/formatjs/formatjs/pull/6818

## New Contributors
* @yslpn made their first contribution in https://github.com/formatjs/formatjs/pull/6818

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.10...@formatjs/intl-datetimeformat@7.5.0


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.7
    * @formatjs/intl-localematcher bumped to 0.8.12

## 7.4.10 (2026-07-09)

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
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6831
* feat(@formatjs/unplugin): add rsbuild adapter by @longlho in https://github.com/formatjs/formatjs/pull/6838
* fix(@formatjs/intl-relativetimeformat): honor numberingSystem option by @greymoth-jp in https://github.com/formatjs/formatjs/pull/6835
* fix(@formatjs/icu-messageformat-parser): coalesce adjacent syntax chars when escaping by @spokodev in https://github.com/formatjs/formatjs/pull/6837
* chore: apply pre-commit cleanup by @longlho in https://github.com/formatjs/formatjs/pull/6841
* fix(@formatjs/cli-lib): handle fast-glob esm import by @longlho in https://github.com/formatjs/formatjs/pull/6845
* fix(@formatjs/intl-datetimeformat): honor hour12 with timeStyle by @longlho in https://github.com/formatjs/formatjs/pull/6846
* fix(formatjs_cli): parse JSX in JavaScript extract inputs by @longlho in https://github.com/formatjs/formatjs/pull/6850

## New Contributors
* @Amund211 made their first contribution in https://github.com/formatjs/formatjs/pull/6802
* @greymoth-jp made their first contribution in https://github.com/formatjs/formatjs/pull/6835
* @spokodev made their first contribution in https://github.com/formatjs/formatjs/pull/6837

**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.9...@formatjs/intl-datetimeformat@7.4.10


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.8.11

## 7.4.9 (2026-06-11)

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
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6733
* ci: pass repository to release workflow dispatch by @longlho in https://github.com/formatjs/formatjs/pull/6740
* fix(formatjs_cli): build native packages in opt mode by @longlho in https://github.com/formatjs/formatjs/pull/6744
* fix(@formatjs/cli-lib): support Alpine native bindings by @longlho in https://github.com/formatjs/formatjs/pull/6743
* fix(deps): use Bazel graph for native release propagation by @longlho in https://github.com/formatjs/formatjs/pull/6747
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6745
* chore(deps): update dependency svelte to v5.56.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6741
* chore(deps): update commitlint monorepo to v21.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6748
* chore(deps): update dependency lefthook to v2.1.9 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6749
* fix(formatjs_cli_napi): build musl packages with bazel by @longlho in https://github.com/formatjs/formatjs/pull/6754
* fix(formatjs_cli_napi): package musl runtime library by @longlho in https://github.com/formatjs/formatjs/pull/6756
* ci(formatjs_cli): build release artifacts in opt mode by @longlho in https://github.com/formatjs/formatjs/pull/6757
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6755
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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.8...@formatjs/intl-datetimeformat@7.4.9

## 7.4.8 (2026-06-03)

## What's Changed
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


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.7...@formatjs/intl-datetimeformat@7.4.8


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/bigdecimal bumped to 0.2.6
    * @formatjs/intl-localematcher bumped to 0.8.10

## 7.4.7 (2026-05-27)

## What's Changed
* chore(deps): update pnpm to v11.1.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6587
* chore(deps): update dependency vike-react to v0.6.22 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6588
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260513.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6589
* chore(deps): update rust crate napi-derive to v3.5.6 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6592
* chore(deps): update dependency rolldown to v1.0.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6591
* chore(deps): update rust crate napi to v3.9.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6594
* chore(deps): update dependency tinybench to v6.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6595
* chore(deps): update dependency @typescript/native-preview to v7.0.0-dev.20260514.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6596
* chore(deps): update dependency vite to v8.0.13 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6597
* chore(deps): update pnpm to v11.1.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6598
* fix(@formatjs/unplugin): preserve escaped tag literals when flattening by @longlho in https://github.com/formatjs/formatjs/pull/6599
* chore(deps): update dependency lucide-react to v1.16.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6600
* chore(deps): update dependency rollup to v4.60.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6601
* chore(deps): update dependency @vitejs/plugin-react to v6.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6605
* fix(@formatjs/cli-lib): handle literal Windows compile paths by @longlho in https://github.com/formatjs/formatjs/pull/6607
* fix(@formatjs/unplugin): preserve JSX defaultMessage output by @longlho in https://github.com/formatjs/formatjs/pull/6608
* build(deps): bump js-cookie from 3.0.5 to 3.0.7 by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6604
* build(deps): bump ws from 7.5.10 to 8.20.1 by @dependabot[bot] in https://github.com/formatjs/formatjs/pull/6590
* docs: clarify cli native binding support by @longlho in https://github.com/formatjs/formatjs/pull/6609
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
* chore: release main by @longlho in https://github.com/formatjs/formatjs/pull/6666
* chore(deps): update dependency rolldown to v1.0.2 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6669
* chore(deps): update dependency svelte to v5.55.9 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6670
* chore(deps): update dependency @rspack/core to v2.0.4 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6671
* chore(deps): update dependency vitest to v4.1.7 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6672
* chore(deps): update pnpm to v11.2.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6674
* chore(deps): update dependency webpack to v5.107.0 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6673
* chore: add codescythe hook by @longlho in https://github.com/formatjs/formatjs/pull/6668
* chore(deps): update pnpm to v11.2.1 by @renovate[bot] in https://github.com/formatjs/formatjs/pull/6675


**Full Changelog**: https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.6...@formatjs/intl-datetimeformat@7.4.7


### Dependencies

* The following workspace dependencies were updated
  * dependencies
    * @formatjs/intl-localematcher bumped to 0.8.9

## [7.4.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.5...@formatjs/intl-datetimeformat@7.4.6) (2026-05-19)

### Bug Fixes

* harden polyfill installation ([#6579](https://github.com/formatjs/formatjs/issues/6579)) ([a84e2f3](https://github.com/formatjs/formatjs/commit/a84e2f3f9f2872c5d0340b2781db703ba6393e03)) - by @longlho

## [7.4.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.4...@formatjs/intl-datetimeformat@7.4.5) (2026-05-15)

### Bug Fixes

* **@formatjs/intl-listformat:** add generated tok locale data ([#6572](https://github.com/formatjs/formatjs/issues/6572)) ([ec70b36](https://github.com/formatjs/formatjs/commit/ec70b36ef4cf9867fdcf74afd91996ed7ecf54fb)), closes [#6569](https://github.com/formatjs/formatjs/issues/6569) - by @longlho

## [7.4.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.3...@formatjs/intl-datetimeformat@7.4.4) (2026-05-14)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** align current ECMA-402 options ([#6548](https://github.com/formatjs/formatjs/issues/6548)) ([ce1a5d2](https://github.com/formatjs/formatjs/commit/ce1a5d2912819038ccc962c9914018da34d73af2)) - by @longlho

## [7.4.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.2...@formatjs/intl-datetimeformat@7.4.3) (2026-05-12)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [7.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.1...@formatjs/intl-datetimeformat@7.4.2) (2026-05-05)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [7.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.4.0...@formatjs/intl-datetimeformat@7.4.1) (2026-04-29)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [7.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.3.2...@formatjs/intl-datetimeformat@7.4.0) (2026-04-24)

### Features

* **@formatjs/intl-datetimeformat:** update IANA timezone database to 2026b ([#6436](https://github.com/formatjs/formatjs/issues/6436)) ([dc8fd2c](https://github.com/formatjs/formatjs/commit/dc8fd2c48beebf0abc2ab9c575f64dcac350f222)), closes [#6434](https://github.com/formatjs/formatjs/issues/6434) - by @longlho

## [7.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.3.1...@formatjs/intl-datetimeformat@7.3.2) (2026-04-13)

### Reverts

* **deps:** revert gazelle migration phases 1-3 ([#6205](https://github.com/formatjs/formatjs/issues/6205)) ([4c04aa2](https://github.com/formatjs/formatjs/commit/4c04aa2726107ab1d0b9dab8a54a82fa62a73680)), closes [#6197](https://github.com/formatjs/formatjs/issues/6197) [#6198](https://github.com/formatjs/formatjs/issues/6198) [#6199](https://github.com/formatjs/formatjs/issues/6199) [#6195](https://github.com/formatjs/formatjs/issues/6195) [#6196](https://github.com/formatjs/formatjs/issues/6196) - by @longlho

## [7.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.3.0...@formatjs/intl-datetimeformat@7.3.1) (2026-03-19)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [7.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.2.6...@formatjs/intl-datetimeformat@7.3.0) (2026-03-17)

### Features

* **@formatjs/ecma402-abstract:** migrate from decimal.js to @formatjs/bigdecimal ([#6148](https://github.com/formatjs/formatjs/issues/6148)) ([93744d4](https://github.com/formatjs/formatjs/commit/93744d4732ab2dfdc93e7ddb2a73e80a6e461534)) - by @longlho
* buffer locale data for parallel polyfill + data loading ([#6145](https://github.com/formatjs/formatjs/issues/6145)) ([1b28e30](https://github.com/formatjs/formatjs/commit/1b28e30c26c264a039e1326a45c4fecb649e5d45)), closes [#4457](https://github.com/formatjs/formatjs/issues/4457) - by @longlho

## [7.2.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.2.5...@formatjs/intl-datetimeformat@7.2.6) (2026-03-16)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [7.2.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.2.4...@formatjs/intl-datetimeformat@7.2.5) (2026-03-09)

### Bug Fixes

* add locale-data directory export for variable dynamic imports ([#6063](https://github.com/formatjs/formatjs/issues/6063)) ([0492f8b](https://github.com/formatjs/formatjs/commit/0492f8bf5c7cefb561b2bc7b9f7363d218bd0641)), closes [#6060](https://github.com/formatjs/formatjs/issues/6060) - by @longlho

## [7.2.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.2.3...@formatjs/intl-datetimeformat@7.2.4) (2026-03-03)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** ensure all locales support both 12h and 24h hour cycles ([#6052](https://github.com/formatjs/formatjs/issues/6052)) ([f6f0b69](https://github.com/formatjs/formatjs/commit/f6f0b696b943059b01f91ac097ddfd6a482ee57e)), closes [#6020](https://github.com/formatjs/formatjs/issues/6020) - by @longlho
* **@formatjs/intl-datetimeformat:** fix formatRange date duplication with hour12 and 2-digit hour ([#6053](https://github.com/formatjs/formatjs/issues/6053)) ([eb68a6b](https://github.com/formatjs/formatjs/commit/eb68a6b89bf81306b6c91954ad03fa774f8c9e9e)), closes [#4535](https://github.com/formatjs/formatjs/issues/4535) - by @longlho

## [7.2.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.2.2...@formatjs/intl-datetimeformat@7.2.3) (2026-03-03)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [7.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.2.1...@formatjs/intl-datetimeformat@7.2.2) (2026-02-19)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix formatRange h24 midnight and hour12 duplication ([#6026](https://github.com/formatjs/formatjs/issues/6026)) ([3d03ab1](https://github.com/formatjs/formatjs/commit/3d03ab11c66ea493b6f88ee949a17d4727d84a04)), closes [#4535](https://github.com/formatjs/formatjs/issues/4535) - by @longlho

## [7.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.2.0...@formatjs/intl-datetimeformat@7.2.1) (2026-02-01)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix formatRange date duplication and h24 midnight issues ([#6001](https://github.com/formatjs/formatjs/issues/6001)) ([c92c30b](https://github.com/formatjs/formatjs/commit/c92c30b4deca16110e21dc8aad2607d943d960a6)), closes [#4535](https://github.com/formatjs/formatjs/issues/4535) - by @longlho

# [7.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.1.2...@formatjs/intl-datetimeformat@7.2.0) (2026-01-15)

### Features

* **@formatjs/intl-segmenter:** improve Unicode 17.0 Format/Extend transparency and upgrade deps ([#5862](https://github.com/formatjs/formatjs/issues/5862)) ([effeb9c](https://github.com/formatjs/formatjs/commit/effeb9cd9d26f8c43c1e3df64a84c42dc7b12043)), closes [#29](https://github.com/formatjs/formatjs/issues/29) - by @longlho
* upgrade CLDR to 48.1.0 ([#5899](https://github.com/formatjs/formatjs/issues/5899)) ([3ffe1bd](https://github.com/formatjs/formatjs/commit/3ffe1bd77bbf1c7c7ea2a53afa210be06b036397)) - by @longlho

## [7.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.1.1...@formatjs/intl-datetimeformat@7.1.2) (2026-01-06)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [7.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.1.0...@formatjs/intl-datetimeformat@7.1.1) (2026-01-02)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** add America/Coyhaique, fix [#5111](https://github.com/formatjs/formatjs/issues/5111) ([#5741](https://github.com/formatjs/formatjs/issues/5741)) ([edd2f94](https://github.com/formatjs/formatjs/commit/edd2f94ab780e82702a1017e3ca38d41bde325ed)) - by @longlho
* **@formatjs/intl-datetimeformat:** add support for offset tz, fix [#4804](https://github.com/formatjs/formatjs/issues/4804) ([#5735](https://github.com/formatjs/formatjs/issues/5735)) ([0e835b0](https://github.com/formatjs/formatjs/commit/0e835b016068e1d3ffd22070be0ad9493eab5323)) - by @longlho
* **@formatjs/intl-datetimeformat:** fix DST bug for Welsh, fix [#5114](https://github.com/formatjs/formatjs/issues/5114) ([#5739](https://github.com/formatjs/formatjs/issues/5739)) ([cf8cc43](https://github.com/formatjs/formatjs/commit/cf8cc43d201d4108a800a3929ee7816e2d994d24)) - by @longlho

# [7.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.0.6...@formatjs/intl-datetimeformat@7.1.0) (2025-12-26)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** add synthetic range, fix [#4535](https://github.com/formatjs/formatjs/issues/4535) ([#5682](https://github.com/formatjs/formatjs/issues/5682)) ([3d3c57a](https://github.com/formatjs/formatjs/commit/3d3c57ae2c8acb6826006573dfd5abcff9c00b19)) - by @longlho
* **@formatjs/intl-datetimeformat:** extract tz mapping from metazoneInfo, fix [#4456](https://github.com/formatjs/formatjs/issues/4456) ([#5684](https://github.com/formatjs/formatjs/issues/5684)) ([ba0e281](https://github.com/formatjs/formatjs/commit/ba0e281919dc5d78d790d2b85bbc489f8e745128)) - by @longlho
* **@formatjs/intl-datetimeformat:** handle interval format fallback, fix [#4168](https://github.com/formatjs/formatjs/issues/4168) ([#5685](https://github.com/formatjs/formatjs/issues/5685)) ([55cb0f6](https://github.com/formatjs/formatjs/commit/55cb0f61a85f7bf6cddd1949cb9ce0c049b43817)) - by @longlho

### Features

* upgrade cldr to v48 ([#5678](https://github.com/formatjs/formatjs/issues/5678)) ([54ef319](https://github.com/formatjs/formatjs/commit/54ef31940172467889be64907e9fbbf567ea3f4b)) - by @longlho

## [7.0.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.0.5...@formatjs/intl-datetimeformat@7.0.6) (2025-12-23)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [7.0.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.0.4...@formatjs/intl-datetimeformat@7.0.5) (2025-12-23)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** export add-golden-tz.js from package.json ([#5662](https://github.com/formatjs/formatjs/issues/5662)) ([351928e](https://github.com/formatjs/formatjs/commit/351928ece629ea0758c28cc465b40ca2b2483061)) - by @Magicpig55

## [7.0.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.0.3...@formatjs/intl-datetimeformat@7.0.4) (2025-12-19)

### Bug Fixes

* **@formatjs/utils:** fix json ESM import ([#5594](https://github.com/formatjs/formatjs/issues/5594)) ([dfd79a2](https://github.com/formatjs/formatjs/commit/dfd79a2d9935e0b7d06c08555ff6625d3f1c884f)) - by @longlho

## [7.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.0.2...@formatjs/intl-datetimeformat@7.0.3) (2025-12-18)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** support standalone months, fix [#5134](https://github.com/formatjs/formatjs/issues/5134) ([#5583](https://github.com/formatjs/formatjs/issues/5583)) ([3c7dd24](https://github.com/formatjs/formatjs/commit/3c7dd24854c42a3ff9034ef511fa2aff8efde78f)) - by @longlho

## [7.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.0.1...@formatjs/intl-datetimeformat@7.0.2) (2025-12-17)

### Bug Fixes

* **@formatjs/cli-lib:** fix fs-extra imports, fix [#5569](https://github.com/formatjs/formatjs/issues/5569) ([76c8793](https://github.com/formatjs/formatjs/commit/76c8793bf8a0744ad9a7c64ab3adbe5c1434898f)) - by @longlho

## [7.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@7.0.0...@formatjs/intl-datetimeformat@7.0.1) (2025-12-15)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [7.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.18.2...@formatjs/intl-datetimeformat@7.0.0) (2025-12-15)

### ⚠ BREAKING CHANGES

* **react-intl:** drop support for React 18 and below (#5485)
* **@formatjs/intl-getcanonicallocales:** convert to esm (#5457)
* **@formatjs/intl-locale:** convert to esm (#5435)
* **@formatjs/intl-datetimeformat:** convert to ESM (#5429)

### Features

* **@formatjs/intl-datetimeformat:** convert to ESM ([#5429](https://github.com/formatjs/formatjs/issues/5429)) ([c717c1a](https://github.com/formatjs/formatjs/commit/c717c1adee58ad9d7604c74a4bafca2628e2a0a8)) - by @longlho
* **@formatjs/intl-getcanonicallocales:** convert to esm ([#5457](https://github.com/formatjs/formatjs/issues/5457)) ([e1a6d19](https://github.com/formatjs/formatjs/commit/e1a6d196404a25c67eba3bc149b9d5162715f0db)) - by @longlho
* **@formatjs/intl-locale:** convert to esm ([#5435](https://github.com/formatjs/formatjs/issues/5435)) ([fc9ae8e](https://github.com/formatjs/formatjs/commit/fc9ae8e20b556108b1b800fb930d70ffc5545041)) - by @longlho
* **react-intl:** drop support for React 18 and below ([#5485](https://github.com/formatjs/formatjs/issues/5485)) ([2ea4b7e](https://github.com/formatjs/formatjs/commit/2ea4b7e4ffa7df0974632fdbeb632da6dc9c0f6c)) - by @longlho

## [6.18.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.18.1...@formatjs/intl-datetimeformat@6.18.2) (2025-10-09)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.18.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.18.0...@formatjs/intl-datetimeformat@6.18.1) (2025-10-03)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [6.18.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.17.4...@formatjs/intl-datetimeformat@6.18.0) (2025-03-26)

### Features

* **@formatjs/intl-datetimeformat:** tz data to 2025b, fix [#4873](https://github.com/formatjs/formatjs/issues/4873) ([bd451c1](https://github.com/formatjs/formatjs/commit/bd451c194cc79ffba4ebb11e07c349cb948015dc)) - by @longlho

## [6.17.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.17.3...@formatjs/intl-datetimeformat@6.17.4) (2025-03-23)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** consistent polyfill with polyfill-force ([22a4be4](https://github.com/formatjs/formatjs/commit/22a4be46b8c9ca144fcc01c96d6bcb6b89462aeb)) - by @longlho

## [6.17.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.17.2...@formatjs/intl-datetimeformat@6.17.3) (2025-02-09)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.17.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.17.1...@formatjs/intl-datetimeformat@6.17.2) (2025-01-02)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix floating point issue in fractionalSecond ([b47b4f4](https://github.com/formatjs/formatjs/commit/b47b4f416292967d29540ffc8cf9dccd07c671ad)) - by @longlho
* **@formatjs/intl-numberformat:** fix precision truncation, fix [#4771](https://github.com/formatjs/formatjs/issues/4771) ([9300845](https://github.com/formatjs/formatjs/commit/93008458a9b984b3b5bd1c5a8e021c6fb8e9d3d4)) - by @longlho

## [6.17.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.17.0...@formatjs/intl-datetimeformat@6.17.1) (2024-12-09)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [6.17.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.16.6...@formatjs/intl-datetimeformat@6.17.0) (2024-12-09)

### Bug Fixes

* turn on isolatedDeclarations and specify explicit types everywhere ([4d855c2](https://github.com/formatjs/formatjs/commit/4d855c2324426633eb84c346c76a5fd1ac854780)) - by @longlho

### Features

* use Decimal in polyfills to fix floating point issues ([50bd498](https://github.com/formatjs/formatjs/commit/50bd498a45952ad69e62d19a55b19846f33d91e9)), closes [#4678](https://github.com/formatjs/formatjs/issues/4678) - by @longlho

## [6.16.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.16.5...@formatjs/intl-datetimeformat@6.16.6) (2024-12-08)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.16.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.16.4...@formatjs/intl-datetimeformat@6.16.5) (2024-11-18)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.16.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.16.3...@formatjs/intl-datetimeformat@6.16.4) (2024-11-05)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.16.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.16.2...@formatjs/intl-datetimeformat@6.16.3) (2024-11-04)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.16.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.16.1...@formatjs/intl-datetimeformat@6.16.2) (2024-11-02)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.16.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.16.0...@formatjs/intl-datetimeformat@6.16.1) (2024-10-25)

### Bug Fixes

* relax tslib req to 2 instead of 2.7 ([930c3e8](https://github.com/formatjs/formatjs/commit/930c3e8ddcc160fde7466449575455f135f78ca6)) - by @longlho

# [6.16.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.15.0...@formatjs/intl-datetimeformat@6.16.0) (2024-10-25)

### Features

* upgrade cldr to v46 ([daafb44](https://github.com/formatjs/formatjs/commit/daafb449ba2fc4553f5a484b969affa1529752db)) - by @longlho

# [6.15.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.14.0...@formatjs/intl-datetimeformat@6.15.0) (2024-10-21)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** set proper toLocaleString/toLocalDateString/toLocaleTimeString default value, fix [#4589](https://github.com/formatjs/formatjs/issues/4589) ([0103425](https://github.com/formatjs/formatjs/commit/01034254682993a63551a09b4a771ff41a3975b8)) - by @longlho

### Features

* upgrade cldr to v45 ([#4620](https://github.com/formatjs/formatjs/issues/4620)) ([fbb2bbf](https://github.com/formatjs/formatjs/commit/fbb2bbf6e038d5833c1f2752b805002436480948)) - by @longlho

# [6.14.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.12.6...@formatjs/intl-datetimeformat@6.14.0) (2024-10-12)

### Features

* **@formatjs/intl-datetimeformat:** update tzdata, fix tooling to generate tzdata ([c50a60c](https://github.com/formatjs/formatjs/commit/c50a60c8603aeaa387b7b444f35dfd340822f268)) - by @longlho
* **@formatjs/intl-datetimeformat:** use memoized constructor creation for perf ([cd55fef](https://github.com/formatjs/formatjs/commit/cd55fefb7539eba6efd74271dfcde17802e66001)) - by @longlho

# [6.13.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.12.6...@formatjs/intl-datetimeformat@6.13.0) (2024-10-09)

### Features

* **@formatjs/intl-datetimeformat:** use memoized constructor creation for perf ([cd55fef](https://github.com/formatjs/formatjs/commit/cd55fefb7539eba6efd74271dfcde17802e66001)) - by @longlho

## [6.12.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.12.5...@formatjs/intl-datetimeformat@6.12.6) (2024-10-08)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** methods return "Invalid Date" instead of throwing in polyfill-force ([9673883](https://github.com/formatjs/formatjs/commit/96738832b48deec2f914f7a5e1b4b02148b5f8e7)) - by @antsgar

## [6.12.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.12.4...@formatjs/intl-datetimeformat@6.12.5) (2024-05-19)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.12.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.12.3...@formatjs/intl-datetimeformat@6.12.4) (2024-05-18)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.12.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.12.2...@formatjs/intl-datetimeformat@6.12.3) (2024-03-24)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.12.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.12.1...@formatjs/intl-datetimeformat@6.12.2) (2024-01-16)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.12.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.12.0...@formatjs/intl-datetimeformat@6.12.1) (2024-01-16)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [6.12.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.11.3...@formatjs/intl-datetimeformat@6.12.0) (2023-11-14)

### Bug Fixes

* **@formatjs/intl-durationformat:** add polyfill detector + docs ([d6d237a](https://github.com/formatjs/formatjs/commit/d6d237a2ffca73d5e3824df17bf5ebf7e7b135a8)) - by @

### Features

* **@formatjs/intl-durationformat:** implement stage-3 spec ([01bcfc7](https://github.com/formatjs/formatjs/commit/01bcfc7ac759ccd18fa8dd380e4bd33c34fa274f)), closes [#4257](https://github.com/formatjs/formatjs/issues/4257) - by @

## [6.11.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.11.2...@formatjs/intl-datetimeformat@6.11.3) (2023-11-12)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.11.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.11.1...@formatjs/intl-datetimeformat@6.11.2) (2023-11-06)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.11.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.11.0...@formatjs/intl-datetimeformat@6.11.1) (2023-10-23)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [6.11.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.10.3...@formatjs/intl-datetimeformat@6.11.0) (2023-10-16)

### Features

* **@formatjs/intl-datetimeformat:** update CLDR to v43 ([55863a8](https://github.com/formatjs/formatjs/commit/55863a83b42365e8c2005c92fbf88ac8c4fab39f))

## [6.10.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.10.2...@formatjs/intl-datetimeformat@6.10.3) (2023-09-18)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.10.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.10.1...@formatjs/intl-datetimeformat@6.10.2) (2023-09-10)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.10.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.10.0...@formatjs/intl-datetimeformat@6.10.1) (2023-09-07)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [6.10.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.9.0...@formatjs/intl-datetimeformat@6.10.0) (2023-06-12)

### Features

* **@formatjs/intl,@formatjs/fast-memoize,@formatjs/icu-messageformat-parser,@formatjs/intl-displaynames,@formatjs/intl-listformat,intl-messageformat,@formatjs/ecma402-abstract,@formatjs/intl-numberformat,@formatjs/icu-skeleton-parser:** Revert esm conditional exports ([#4129](https://github.com/formatjs/formatjs/issues/4129)) ([78edf46](https://github.com/formatjs/formatjs/commit/78edf460a466a7021e3753be53fd9c6af00f2d96)), closes [#4128](https://github.com/formatjs/formatjs/issues/4128) [#4127](https://github.com/formatjs/formatjs/issues/4127) [#4126](https://github.com/formatjs/formatjs/issues/4126)

# [6.9.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.8.0...@formatjs/intl-datetimeformat@6.9.0) (2023-06-06)

### Features

* **@formatjs/intl,@formatjs/fast-memoize,@formatjs/icu-messageformat-parser,@formatjs/intl-displaynames,@formatjs/intl-listformat,intl-messageformat,@formatjs/ecma402-abstract,@formatjs/intl-numberformat,@formatjs/icu-skeleton-parser:** esm conditional exports ([#4109](https://github.com/formatjs/formatjs/issues/4109)) ([e0d593c](https://github.com/formatjs/formatjs/commit/e0d593cc3af3a317a6bd20c441191e5bbb136a93)), closes [#4013](https://github.com/formatjs/formatjs/issues/4013)

# [6.8.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.7.0...@formatjs/intl-datetimeformat@6.8.0) (2023-05-01)

### Features

* **@formatjs/intl-datetimeformat:** updated `tzdata` to `2023c` and fixed missing and changed TimeZone ([1b4856b](https://github.com/formatjs/formatjs/commit/1b4856b11c32c6ac99aa8795ee487c92b4d9d9c9))

# [6.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.6.0...@formatjs/intl-datetimeformat@6.7.0) (2023-04-19)

### Features

* **@formatjs/intl-datetimeformat:** update tzdata to 2022g ([f06575e](https://github.com/formatjs/formatjs/commit/f06575e9af4437dc71e0a10346598a04d3a1c95f))

# [6.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.5.1...@formatjs/intl-datetimeformat@6.6.0) (2023-04-17)

### Features

* upgrade TS support to v5 ([2c43dc1](https://github.com/formatjs/formatjs/commit/2c43dc1275d7ca940fae80419e3d6e4143bfbfef))

## [6.5.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.5.0...@formatjs/intl-datetimeformat@6.5.1) (2023-02-20)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [6.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.4.3...@formatjs/intl-datetimeformat@6.5.0) (2023-02-20)

### Features

* **@formatjs/intl-locale:** implement new proposal features for Intl.Locale ([#3955](https://github.com/formatjs/formatjs/issues/3955)) ([984f923](https://github.com/formatjs/formatjs/commit/984f923f298c578d7c138ca5ad9f12965d73a7d0))

## [6.4.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.4.2...@formatjs/intl-datetimeformat@6.4.3) (2022-12-02)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.4.0...@formatjs/intl-datetimeformat@6.4.2) (2022-12-01)

### Bug Fixes

* **@formatjs/intl:** update monorepo to use TypeScript 4.9 and actually fix the type issue ([#3919](https://github.com/formatjs/formatjs/issues/3919)) ([051527b](https://github.com/formatjs/formatjs/commit/051527b6391c8f4548254ab20630173789d555cd))

## [6.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.4.0...@formatjs/intl-datetimeformat@6.4.1) (2022-12-01)

### Bug Fixes

* **@formatjs/intl:** update monorepo to use TypeScript 4.9 and actually fix the type issue ([#3919](https://github.com/formatjs/formatjs/issues/3919)) ([051527b](https://github.com/formatjs/formatjs/commit/051527b6391c8f4548254ab20630173789d555cd))

# [6.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.3.1...@formatjs/intl-datetimeformat@6.4.0) (2022-11-29)

### Features

* **@formatjs/intl-datetimeformat:** upgrade tzdata to 2022f, fix [#3898](https://github.com/formatjs/formatjs/issues/3898) ([aab9f05](https://github.com/formatjs/formatjs/commit/aab9f05b954ac4c91cb1660eebe82b1be4bd5c6d))

## [6.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.3.0...@formatjs/intl-datetimeformat@6.3.1) (2022-10-17)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [6.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.2.0...@formatjs/intl-datetimeformat@6.3.0) (2022-10-13)

### Features

* **@formatjs/intl-datetimeformat:** implemented extend timeZoneName ([#3861](https://github.com/formatjs/formatjs/issues/3861)) ([4fa0204](https://github.com/formatjs/formatjs/commit/4fa0204c049c77f05dd37ddd8109b98be67de7da))

# [6.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.1.1...@formatjs/intl-datetimeformat@6.2.0) (2022-08-27)

### Features

* **@formatjs/ts-transformer:** support TypeScript 4.7 syntax ([#3764](https://github.com/formatjs/formatjs/issues/3764)) ([1b3388e](https://github.com/formatjs/formatjs/commit/1b3388e9344de3a948068f5cf449341c1eb597a8))

## [6.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.1.0...@formatjs/intl-datetimeformat@6.1.1) (2022-08-21)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [6.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.0.3...@formatjs/intl-datetimeformat@6.1.0) (2022-08-18)

### Features

* **@formatjs/intl-datetimeformat:** upgrade tzdata to 2022c, fix [#3774](https://github.com/formatjs/formatjs/issues/3774) ([9db80e7](https://github.com/formatjs/formatjs/commit/9db80e7b02b0c572e5903054b64b237e8016ae45))

## [6.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.0.2...@formatjs/intl-datetimeformat@6.0.3) (2022-07-04)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.0.1...@formatjs/intl-datetimeformat@6.0.2) (2022-06-06)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [6.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@6.0.0...@formatjs/intl-datetimeformat@6.0.1) (2022-05-19)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [6.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@5.0.2...@formatjs/intl-datetimeformat@6.0.0) (2022-05-19)

### Bug Fixes

* **react-intl:** fix type issue with react18, fix [#3550](https://github.com/formatjs/formatjs/issues/3550) ([2567b93](https://github.com/formatjs/formatjs/commit/2567b932c5d18b097a43842563046c20ce0c49f1))

### Features

* **@formatjs/cli:** package CLI into a single file ([1760787](https://github.com/formatjs/formatjs/commit/176078792894d18b0af72ce1f413f25835f7eb44)), closes [#3547](https://github.com/formatjs/formatjs/issues/3547)

### BREAKING CHANGES

* **@formatjs/cli:** we push @vue/compiler-core out to `peerDependencies` so if u use vue u should pull this in manuallywip on packaging cli.

## [5.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@5.0.1...@formatjs/intl-datetimeformat@5.0.2) (2022-04-27)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** methods return "Invalid Date" instead of throwing ([1439660](https://github.com/formatjs/formatjs/commit/1439660231110b71ee2f2c5c7a190c1467d81cd0)), closes [#3508](https://github.com/formatjs/formatjs/issues/3508)

## [5.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@5.0.0...@formatjs/intl-datetimeformat@5.0.1) (2022-03-26)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [5.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.5.2...@formatjs/intl-datetimeformat@5.0.0) (2022-02-06)

### Features

* **eslint-plugin-formatjs:** rename `blacklist` to `blocklist`, fix [#3399](https://github.com/formatjs/formatjs/issues/3399) ([d363881](https://github.com/formatjs/formatjs/commit/d363881c87e6d792c4e933cd0167d1b3faa0897a))

### BREAKING CHANGES

* **eslint-plugin-formatjs:** This changes the rule name from `blacklist-elements` to `blocklist-elements`

## [4.5.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.5.1...@formatjs/intl-datetimeformat@4.5.2) (2022-02-06)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [4.5.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.5.0...@formatjs/intl-datetimeformat@4.5.1) (2022-01-24)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [4.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.4.1...@formatjs/intl-datetimeformat@4.5.0) (2022-01-09)

### Features

* **@formatjs/intl-datetimeformat:** upgrade cldr to v40 ([30d6a0b](https://github.com/formatjs/formatjs/commit/30d6a0b5bc651454b676c1b79bb1426e8c592159))

## [4.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.4.0...@formatjs/intl-datetimeformat@4.4.1) (2022-01-03)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [4.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.3.0...@formatjs/intl-datetimeformat@4.4.0) (2022-01-01)

### Features

* **@formatjs/intl-datetimeformat:** fix Y2038 issue, package tz data in a docker ([a8e782f](https://github.com/formatjs/formatjs/commit/a8e782fdc7cafe13be8012e518187c59fa51c116))
* **@formatjs/intl-datetimeformat:** upgrade iana db to 2021e ([3129289](https://github.com/formatjs/formatjs/commit/3129289c4569cf0741a81430dbf5740d52af4125))

# [4.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.2.6...@formatjs/intl-datetimeformat@4.3.0) (2021-12-20)

### Features

* change should-polyfill return value to 1 of the supported locales of the polyfill, fix [#3255](https://github.com/formatjs/formatjs/issues/3255) ([eb589db](https://github.com/formatjs/formatjs/commit/eb589dbf048fd549d186e87a011a9c767ed94d98))

## [4.2.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.2.5...@formatjs/intl-datetimeformat@4.2.6) (2021-12-01)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [4.2.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.2.4...@formatjs/intl-datetimeformat@4.2.5) (2021-10-17)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [4.2.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.2.3...@formatjs/intl-datetimeformat@4.2.4) (2021-09-27)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [4.2.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.2.2...@formatjs/intl-datetimeformat@4.2.3) (2021-08-21)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** use native DateTimeFormatOptions instead of custom one ([eb1d49b](https://github.com/formatjs/formatjs/commit/eb1d49b983ffd4006d9500168e978aeb7a5d8c1c))

## [4.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.2.1...@formatjs/intl-datetimeformat@4.2.2) (2021-08-15)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [4.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.2.0...@formatjs/intl-datetimeformat@4.2.1) (2021-08-06)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [4.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.1.6...@formatjs/intl-datetimeformat@4.2.0) (2021-07-24)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** refactor ([029f7fd](https://github.com/formatjs/formatjs/commit/029f7fdc0bb12a98382b424658e3cc049c271eeb))

### Features

* **@formatjs/intl-datetimeformat:** add supported locales check to should-polyfill, fix [#3066](https://github.com/formatjs/formatjs/issues/3066) ([59d297e](https://github.com/formatjs/formatjs/commit/59d297e806a453edcb607cd681b623d833136bab))

## [4.1.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.1.5...@formatjs/intl-datetimeformat@4.1.6) (2021-06-26)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [4.1.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.1.4...@formatjs/intl-datetimeformat@4.1.5) (2021-06-05)

### Bug Fixes

* **@formatjs/ecma402-abstract:** fix IsValidTimeZoneName to include target zone from backward, fix [#2951](https://github.com/formatjs/formatjs/issues/2951) ([c18ee8b](https://github.com/formatjs/formatjs/commit/c18ee8b8d8aac6aa8718432a39e187321110239f))

## [4.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.1.3...@formatjs/intl-datetimeformat@4.1.4) (2021-06-02)

### Bug Fixes

* **react-intl:** make React external to react-intl, fix [#2939](https://github.com/formatjs/formatjs/issues/2939) ([f744ccc](https://github.com/formatjs/formatjs/commit/f744ccc39bc7925a8d9764ef3e644333b28ee4e7))

## [4.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.1.2...@formatjs/intl-datetimeformat@4.1.3) (2021-06-01)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [4.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.1.1...@formatjs/intl-datetimeformat@4.1.2) (2021-05-23)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix crash in [#2909](https://github.com/formatjs/formatjs/issues/2909) ([495d1b8](https://github.com/formatjs/formatjs/commit/495d1b82eb971f0d2421114c34038357085e1693))

## [4.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.1.0...@formatjs/intl-datetimeformat@4.1.1) (2021-05-20)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [4.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@4.0.0...@formatjs/intl-datetimeformat@4.1.0) (2021-05-17)

### Features

* **@formatjs/intl-datetimeformat:** upgrade unicode to v39 ([d0625c3](https://github.com/formatjs/formatjs/commit/d0625c340a6aecd6961be85c7dff056bac3f7674))

# [4.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.3.5...@formatjs/intl-datetimeformat@4.0.0) (2021-05-14)

### Features

* **@formatjs/intl-datetimeformat:** stop aliasing en-US-POSIX to en-US ([c26406f](https://github.com/formatjs/formatjs/commit/c26406fc94378e47106f79eff177ed57d0fbabc7))

### BREAKING CHANGES

* **@formatjs/intl-datetimeformat:** Before we call `en-US-POSIX` as `en-US` but it has subtle pattern differences so it's misleading. If you were importing `en-US` earlier, use `en` instead since they're the same.

## [3.3.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.3.4...@formatjs/intl-datetimeformat@3.3.5) (2021-05-10)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [3.3.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.3.3...@formatjs/intl-datetimeformat@3.3.4) (2021-05-02)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** add d.ts for locale files, fix [#2850](https://github.com/formatjs/formatjs/issues/2850) ([c9e56b8](https://github.com/formatjs/formatjs/commit/c9e56b89c1c087df48444ae9fd6ea4e5afd07d51))

## [3.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.3.2...@formatjs/intl-datetimeformat@3.3.3) (2021-04-26)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [3.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.3.1...@formatjs/intl-datetimeformat@3.3.2) (2021-04-12)

### Bug Fixes

* **vue-intl:** export the same stuff as react-intl ([9123574](https://github.com/formatjs/formatjs/commit/9123574129641eef69795147a265c9c291d87da5))

## [3.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.3.0...@formatjs/intl-datetimeformat@3.3.1) (2021-03-26)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [3.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.13...@formatjs/intl-datetimeformat@3.3.0) (2021-03-18)

### Features

* **@formatjs/intl-datetimeformat:** update tzdata to 2021a ([60ba524](https://github.com/formatjs/formatjs/commit/60ba5248c418fbea4f99dd1f5e6c0b385a7ec0b0))

## [3.2.13](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.12...@formatjs/intl-datetimeformat@3.2.13) (2021-03-15)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [3.2.12](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.11...@formatjs/intl-datetimeformat@3.2.12) (2021-03-01)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [3.2.11](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.10...@formatjs/intl-datetimeformat@3.2.11) (2021-02-25)

### Bug Fixes

* bump tslib version dep ([37577d2](https://github.com/formatjs/formatjs/commit/37577d22bf28d23de1d8013ba0047cf221ad8840)), closes [#2645](https://github.com/formatjs/formatjs/issues/2645)

## [3.2.10](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.9...@formatjs/intl-datetimeformat@3.2.10) (2021-02-25)

### Bug Fixes

* **@formatjs/intl-numberformat:** switch instanceof to OrdinaryHasInstance per new spec ([c40fd87](https://github.com/formatjs/formatjs/commit/c40fd879508a678374203c1ef4efa842985dfc44))

## [3.2.9](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.8...@formatjs/intl-datetimeformat@3.2.9) (2021-02-22)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [3.2.8](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.7...@formatjs/intl-datetimeformat@3.2.8) (2021-02-21)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** handle Etc/GMT[+-]X, fix [#2609](https://github.com/formatjs/formatjs/issues/2609) ([7ddc417](https://github.com/formatjs/formatjs/commit/7ddc417be7831a4329770a8563138574eaf53350))

## [3.2.7](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.5...@formatjs/intl-datetimeformat@3.2.7) (2021-02-02)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [3.2.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.5...@formatjs/intl-datetimeformat@3.2.6) (2021-01-29)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [3.2.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.4...@formatjs/intl-datetimeformat@3.2.5) (2021-01-27)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [3.2.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.3...@formatjs/intl-datetimeformat@3.2.4) (2021-01-08)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix should-polyfill check when DTF has not loaded any locale data ([be8d901](https://github.com/formatjs/formatjs/commit/be8d9016e852fb802d9485571d93225f0133935a)), closes [#2489](https://github.com/formatjs/formatjs/issues/2489)

## [3.2.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.2...@formatjs/intl-datetimeformat@3.2.3) (2021-01-05)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix default range pattern fallback, fix [#2474](https://github.com/formatjs/formatjs/issues/2474) ([2a618a1](https://github.com/formatjs/formatjs/commit/2a618a1ebf853a377c43da131573e5b78e35bd99))

## [3.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.1...@formatjs/intl-datetimeformat@3.2.2) (2021-01-01)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** ignore alt-variant, fix [#2462](https://github.com/formatjs/formatjs/issues/2462) ([4abc5ae](https://github.com/formatjs/formatjs/commit/4abc5aea1e2d363abd39cc5f4067452fa72ff6fe))

## [3.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.2.0...@formatjs/intl-datetimeformat@3.2.1) (2020-12-18)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** Add missing formatRange feature detection ([#2418](https://github.com/formatjs/formatjs/issues/2418)) ([911f869](https://github.com/formatjs/formatjs/commit/911f8698ef53288a4a86f875091180796fe09d07))

# [3.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.1.0...@formatjs/intl-datetimeformat@3.2.0) (2020-12-16)

### Bug Fixes

* **@formatjs/intl:** don't set default hour/minute when ([ccd7c90](https://github.com/formatjs/formatjs/commit/ccd7c90cf0456f884b2af1e6655163abdcb6dd77)), closes [#2410](https://github.com/formatjs/formatjs/issues/2410)

### Features

* **@formatjs/intl-datetimeformat:** add dateStyle bug detection to should-polyfill ([1a87835](https://github.com/formatjs/formatjs/commit/1a87835e5793c94d42980975ef9e992e9942fe35)), closes [#2410](https://github.com/formatjs/formatjs/issues/2410)

# [3.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@3.0.0...@formatjs/intl-datetimeformat@3.1.0) (2020-11-27)

### Features

* **@formatjs/intl-datetimeformat:** update tzdata to 2020d ([e59e01c](https://github.com/formatjs/formatjs/commit/e59e01ca9be8ff70174cfd00d54e6765a0505936))

# [3.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.8.4...@formatjs/intl-datetimeformat@3.0.0) (2020-11-20)

### Features

* **@formatjs/ecma402-abstract:** remove unpackData ([18cd5ae](https://github.com/formatjs/formatjs/commit/18cd5aef07f83456a1ecc98beb86b96869b6cf93))
* **@formatjs/intl-datetimeformat:** enhance best fit locale negotiation ([3dac938](https://github.com/formatjs/formatjs/commit/3dac938b188a5ef39e1453beb4225beaa920c92a))

### BREAKING CHANGES

* **@formatjs/intl-datetimeformat:** This polyfill now requires Intl.Locale, or
@formatjs/intl-locale polyfill

## [2.8.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.8.3...@formatjs/intl-datetimeformat@2.8.4) (2020-11-12)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [2.8.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.8.2...@formatjs/intl-datetimeformat@2.8.3) (2020-11-09)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix hourCycle setting, fix [#2291](https://github.com/formatjs/formatjs/issues/2291) ([1915595](https://github.com/formatjs/formatjs/commit/1915595e69e0f24be9c1c9af6a0986ecc82e485a))

## [2.8.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.8.1...@formatjs/intl-datetimeformat@2.8.2) (2020-11-09)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [2.8.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.8.0...@formatjs/intl-datetimeformat@2.8.1) (2020-11-05)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** lock down monorepo dep version ([8981e91](https://github.com/formatjs/formatjs/commit/8981e91406f6edad551be3cdc9c8cb3c7e92aae2))

# [2.8.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.7.1...@formatjs/intl-datetimeformat@2.8.0) (2020-11-04)

### Features

* **@formatjs/intl-datetimeformat:** add Intl.DateTimeFormat.formatRange, fix [#2129](https://github.com/formatjs/formatjs/issues/2129) ([#2281](https://github.com/formatjs/formatjs/issues/2281)) ([a5290ad](https://github.com/formatjs/formatjs/commit/a5290ad276ef66bf66c8e33f040f5b94f6556620))

## [2.7.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.7.0...@formatjs/intl-datetimeformat@2.7.1) (2020-10-26)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix UMD bundle ([e0c85a3](https://github.com/formatjs/formatjs/commit/e0c85a330c0394f59395ee3acb6b0a608c305871))

# [2.7.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.10...@formatjs/intl-datetimeformat@2.7.0) (2020-10-25)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix h/K pattern, fix [#2236](https://github.com/formatjs/formatjs/issues/2236) ([23257c6](https://github.com/formatjs/formatjs/commit/23257c6eade39cb0d158f6dea94cfeafd890e8f0))

### Features

* **@formatjs/intl-datetimeformat:** upgrade cldr to v37 ([9a3dedc](https://github.com/formatjs/formatjs/commit/9a3dedca298eaae93062c3f3950e390c1bc07b3a))
* **@formatjs/intl-datetimeformat:** upgrade CLDR to v37 ([d1b0514](https://github.com/formatjs/formatjs/commit/d1b0514dcc7312d84112bdb29557d712c871b6f0))

## [2.6.10](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.9...@formatjs/intl-datetimeformat@2.6.10) (2020-10-10)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [2.6.9](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.8...@formatjs/intl-datetimeformat@2.6.9) (2020-10-08)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix zdump data processor, fix [#2192](https://github.com/formatjs/formatjs/issues/2192) ([3aa4c1e](https://github.com/formatjs/formatjs/commit/3aa4c1e8a305f8390a0af5f83bf07b7cdd8c84d9))

## [2.6.8](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.7...@formatjs/intl-datetimeformat@2.6.8) (2020-10-01)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** throw err when calendar is not gregory, part of [#2145](https://github.com/formatjs/formatjs/issues/2145) ([1b75c10](https://github.com/formatjs/formatjs/commit/1b75c10e23b705462b504713320a7b602abce497))

## [2.6.7](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.6...@formatjs/intl-datetimeformat@2.6.7) (2020-09-18)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix am/pm logic, fix [#2106](https://github.com/formatjs/formatjs/issues/2106) ([a36567b](https://github.com/formatjs/formatjs/commit/a36567b9d42adfb6391278c332c91eb94a35833b))

## [2.6.6](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.5...@formatjs/intl-datetimeformat@2.6.6) (2020-09-09)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [2.6.5](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.4...@formatjs/intl-datetimeformat@2.6.5) (2020-08-28)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [2.6.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.3...@formatjs/intl-datetimeformat@2.6.4) (2020-08-25)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [2.6.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.2...@formatjs/intl-datetimeformat@2.6.3) (2020-08-21)

### Bug Fixes

* add back polyfill.umd, fix [#2013](https://github.com/formatjs/formatjs/issues/2013) ([b9cfbd2](https://github.com/formatjs/formatjs/commit/b9cfbd2eeead6a5165b0e4cbf1ef3edbfbeca8ce))

## [2.6.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.1...@formatjs/intl-datetimeformat@2.6.2) (2020-08-19)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [2.6.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.6.0...@formatjs/intl-datetimeformat@2.6.1) (2020-08-19)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [2.6.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.5.0...@formatjs/intl-datetimeformat@2.6.0) (2020-08-18)

### Features

* **@formatjs/intl-datetimeformat:** expose shouldPolyfill to detect if platform needs our polyfill ([d9b3914](https://github.com/formatjs/formatjs/commit/d9b391425b55e34075ba12951a26d74cc2811e29))

# [2.5.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.4.3...@formatjs/intl-datetimeformat@2.5.0) (2020-08-17)

### Features

* **@formatjs/intl-datetimeformat:** add __setDefaultTimeZone to DateTimeFormat, fix [#1989](https://github.com/formatjs/formatjs/issues/1989) ([6a56b13](https://github.com/formatjs/formatjs/commit/6a56b131fd8468202a7f9586418d7b79f9c14752))

## [2.4.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.4.2...@formatjs/intl-datetimeformat@2.4.3) (2020-08-15)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix zoneData lookup, fix [#1915](https://github.com/formatjs/formatjs/issues/1915) ([da24efe](https://github.com/formatjs/formatjs/commit/da24efe91b4db3de08b319eeeefe068a700663ef))

## [2.4.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.4.1...@formatjs/intl-datetimeformat@2.4.2) (2020-08-14)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix core file path import in polyfill ([#1968](https://github.com/formatjs/formatjs/issues/1968)) ([cf43f17](https://github.com/formatjs/formatjs/commit/cf43f17e36e23288d73bc7a556d02ae65528c61d))

## [2.4.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.4.0...@formatjs/intl-datetimeformat@2.4.1) (2020-08-14)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix numeric/alphabetic pattern expansion, part of [#1915](https://github.com/formatjs/formatjs/issues/1915) ([0fe7030](https://github.com/formatjs/formatjs/commit/0fe7030245ef6cd12f7661661f2db67281c87606))

# [2.4.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.3.1...@formatjs/intl-datetimeformat@2.4.0) (2020-08-13)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix best fit matching algo, fix [#1951](https://github.com/formatjs/formatjs/issues/1951) ([f567a09](https://github.com/formatjs/formatjs/commit/f567a09ad6111aa89749a1e3eb4ff622f5fd4654))

### Features

* **@formatjs/cli:** switch from glob to fast-glob ([6fc7bfb](https://github.com/formatjs/formatjs/commit/6fc7bfb925b6a6374c11dba79629f95371c02bc8))

## [2.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.3.0...@formatjs/intl-datetimeformat@2.3.1) (2020-08-11)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix standalone month, remove week of year pattern, part of [#1915](https://github.com/formatjs/formatjs/issues/1915) ([d0d7a06](https://github.com/formatjs/formatjs/commit/d0d7a06e3eb55013e4a033bf997fd5db3cb6a382))

# [2.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.2.1...@formatjs/intl-datetimeformat@2.3.0) (2020-07-30)

### Features

* **@formatjs/intl-datetimeformat:** add polyfill for Date.prototype.toLocaleDateString ([#1889](https://github.com/formatjs/formatjs/issues/1889)) ([4ed11da](https://github.com/formatjs/formatjs/commit/4ed11da5e1396134dc4d481e1eadb39c9860b5ef)), closes [#1756](https://github.com/formatjs/formatjs/issues/1756)

## [2.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.2.0...@formatjs/intl-datetimeformat@2.2.1) (2020-07-24)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [2.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.1.4...@formatjs/intl-datetimeformat@2.2.0) (2020-07-21)

### Features

* **@formatjs/intl-datetimeformat:** adding implementation of tc39/proposal-intl-datetime-style ([#1859](https://github.com/formatjs/formatjs/issues/1859)) ([e3c329e](https://github.com/formatjs/formatjs/commit/e3c329e755aa615a9de542778626d0350487c253)), closes [#1847](https://github.com/formatjs/formatjs/issues/1847)

## [2.1.4](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.1.3...@formatjs/intl-datetimeformat@2.1.4) (2020-07-16)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [2.1.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.1.1...@formatjs/intl-datetimeformat@2.1.3) (2020-07-14)

### Bug Fixes

* **react-intl:** fix rollup'ed type def file ([bddb88e](https://github.com/formatjs/formatjs/commit/bddb88e7435854b3152f2fbdc72b50054d9bad76))

## [2.1.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.1.1...@formatjs/intl-datetimeformat@2.1.2) (2020-07-14)

### Bug Fixes

* **react-intl:** fix rollup'ed type def file ([bddb88e](https://github.com/formatjs/formatjs/commit/bddb88e7435854b3152f2fbdc72b50054d9bad76))

## [2.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.1.0...@formatjs/intl-datetimeformat@2.1.1) (2020-07-14)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [2.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.0.2...@formatjs/intl-datetimeformat@2.1.0) (2020-07-14)

### Features

* publish ([b6e3465](https://github.com/formatjs/formatjs/commit/b6e3465ac95b3fa481f3c89f077a66ac004f7c27))

## [2.0.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.0.2...@formatjs/intl-datetimeformat@2.0.3) (2020-07-09)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [2.0.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.0.1...@formatjs/intl-datetimeformat@2.0.2) (2020-07-03)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

## [2.0.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@2.0.0...@formatjs/intl-datetimeformat@2.0.1) (2020-07-03)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [2.0.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@1.3.3...@formatjs/intl-datetimeformat@2.0.0) (2020-07-03)

### Features

* **@formatjs/intl-datetimeformat:** restructure locale-data output ([1af51d6](https://github.com/formatjs/formatjs/commit/1af51d62b772a4dab188445b437c01c739b815a1))

### BREAKING CHANGES

* **@formatjs/intl-datetimeformat:** Remove ponyfill mechanism. Our polyfill mechanism also detects buggy native implementation so we can override.
* **@formatjs/intl-datetimeformat:** Move locale-data outside of `dist`. This means new locale-data path would be `@formatjs/intl-datetimeformat/locale-data` instead of `@formatjs/intl-datetimeformat/dist/locale-data`.

## [1.3.3](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@1.3.2...@formatjs/intl-datetimeformat@1.3.3) (2020-07-01)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix modulo operation, close [#1757](https://github.com/formatjs/formatjs/issues/1757) ([09e1a88](https://github.com/formatjs/formatjs/commit/09e1a88b4c6568be4f3aeb7dbc5fac1692e5c320))

## [1.3.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@1.3.1...@formatjs/intl-datetimeformat@1.3.2) (2020-06-26)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** trigger polyfill if chrome has the 71- bug ([a925df8](https://github.com/formatjs/formatjs/commit/a925df80b8de0b20b28d1947d43e8f7e618baec2))

## [1.3.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@1.3.0...@formatjs/intl-datetimeformat@1.3.1) (2020-06-26)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** fix polyfill check since dateStyle is not stage-4 yet ([a212b42](https://github.com/formatjs/formatjs/commit/a212b42a4f44f9c2be53de9928cb450c4e14c7ea))

# [1.3.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@1.2.2...@formatjs/intl-datetimeformat@1.3.0) (2020-06-26)

### Features

* **@formatjs/intl-datetimeformat:** Add polyfill for Date.prototype.toLocaleString ([a5eef6d](https://github.com/formatjs/formatjs/commit/a5eef6d9d2842ecb71577fd3b754178ed09a1d99))
* **@formatjs/intl-datetimeformat:** Add polyfill for Date.prototype.toLocaleTimeString ([649e83d](https://github.com/formatjs/formatjs/commit/649e83da3933db5a6bdae5ec65f7c47f5d6a1beb))

## [1.2.2](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@1.2.1...@formatjs/intl-datetimeformat@1.2.2) (2020-06-23)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** add allowlist of files to package.json so yarn works ([778378c](https://github.com/formatjs/formatjs/commit/778378c0495e5bd0c74d265a294189777e31028e))

## [1.2.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@1.2.0...@formatjs/intl-datetimeformat@1.2.1) (2020-06-23)

**Note:** Version bump only for package @formatjs/intl-datetimeformat

# [1.2.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@1.1.1...@formatjs/intl-datetimeformat@1.2.0) (2020-06-23)

### Features

* **@formatjs/intl-datetimeformat:** generate rolluped d.ts ([c6c9b19](https://github.com/formatjs/formatjs/commit/c6c9b19c1f2703203f341c93df46f28175456a6e)), closes [#1739](https://github.com/formatjs/formatjs/issues/1739)

## [1.1.1](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@1.1.0...@formatjs/intl-datetimeformat@1.1.1) (2020-06-20)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** Add README.md ([52796cb](https://github.com/formatjs/formatjs/commit/52796cb5b9e85d1ac55431deabbaf61e4ee5323c))

# [1.1.0](https://github.com/formatjs/formatjs/compare/@formatjs/intl-datetimeformat@0.2.0...@formatjs/intl-datetimeformat@1.1.0) (2020-06-20)

### Bug Fixes

* **@formatjs/intl-datetimeformat:** add zdump data ([fdb8af4](https://github.com/formatjs/formatjs/commit/fdb8af4f31596c4c1631db96fc0cadfc3121ff7a))
* **@formatjs/intl-datetimeformat:** fix data.zdump ([940fbd6](https://github.com/formatjs/formatjs/commit/940fbd60438ea1bb035bfac8827330a86becf241))
* **@formatjs/intl-datetimeformat:** fix month calc ([d65abb1](https://github.com/formatjs/formatjs/commit/d65abb1835aff2c58cd3e2093938a1a58ae6812c))
* **@formatjs/intl-datetimeformat:** fix mutability issue ([3bf6ec6](https://github.com/formatjs/formatjs/commit/3bf6ec65b5f53f86c92ae2b77c149abdf29de880))
* **@formatjs/intl-datetimeformat:** fix node 14 cldr build ([62eab99](https://github.com/formatjs/formatjs/commit/62eab994e401590925735b4905f7e3b14f2198a8))
* **@formatjs/intl-datetimeformat:** fix timeData processing with region ([689db86](https://github.com/formatjs/formatjs/commit/689db86b9a51c062e559c76c61306484a576ebfd))
* **@formatjs/intl-datetimeformat:** fix timezone name algo ([8a996c8](https://github.com/formatjs/formatjs/commit/8a996c8b004a3125e1913cf5a29c2f630184fe7c))
* **@formatjs/intl-datetimeformat:** fix timeZoneName CLDR & lookup, add best fit lookup ([2570022](https://github.com/formatjs/formatjs/commit/2570022d9fcece1265e726745b7f93aef6b00a76))
* **@formatjs/intl-datetimeformat:** tweak best fit format matcher ([f994502](https://github.com/formatjs/formatjs/commit/f994502c64ae38eb23259851e600a2cec28ed382))

### Features

* **@formatjs/intl-datetimeformat:** start the polyfill ([#1702](https://github.com/formatjs/formatjs/issues/1702)) ([53f8149](https://github.com/formatjs/formatjs/commit/53f81495edcc9fa2475c1f7863f8dd7d962f2f61))

# 0.2.0 (2020-06-06)

### Features

* **@formatjs/intl-datetimeformat:** initial commit ([d83c188](https://github.com/formatjs/formatjs/commit/d83c18877afa58fc861955c50f1d020c3451ec9e))
