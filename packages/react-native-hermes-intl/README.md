# @formatjs/react-native-hermes-intl

Drop-in native Rust-backed `Intl` for React Native Hermes (New Architecture).

Installs all twelve ECMA-402 APIs backed by FormatJS Rust crates via a C++ TurboModule with full compiled IANA timezone and calendar data.

## Requirements

- React Native 0.76+ with New Architecture and Hermes enabled
- Android minSdk 24 (`arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64`)
- iOS 15.1+ (`arm64` device, `arm64`/`x86_64` simulator)

## Install

```sh
npm install @formatjs/react-native-hermes-intl
cd ios && pod install
```

Import once at the top of your app entry point (`index.js` / `index.ts`), before importing app code that uses `Intl`:

```ts
import '@formatjs/react-native-hermes-intl'
```

On non-Hermes runtimes (web, JSC, V8, Jest), the import is a no-op.

## Using with Temporal

To also install Rust-backed `Temporal` (`globalThis.Temporal` and `Date.prototype.toTemporalInstant`), install `@formatjs/react-native-hermes-temporal` alongside this package and import Intl first:

```sh
npm install @formatjs/react-native-hermes-intl @formatjs/react-native-hermes-temporal
cd ios && pod install
```

```ts
import '@formatjs/react-native-hermes-intl'
import '@formatjs/react-native-hermes-temporal'
```

## How prebuilt SDK archives work

During native builds, Gradle (`android/CMakeLists.txt`) and CocoaPods (`FormatjsHermesIntl.podspec`) automatically download, SHA-256 verify against `checksums.txt`, and cache the matching `formatjs-hermes-intl_v<version>` release archive for the active platform.

Default archives compile Chromium desktop's UI language set (351 locales) with lossless parent-locale diffing, shared sub-map deduplication, and deflate compression. To use the prebuilt archive with all 657 CLDR locales, set `FORMATJS_HERMES_SDK_LOCALES=all`:

```sh
FORMATJS_HERMES_SDK_LOCALES=all pod install
```

### Binary size

Total linked binary footprint per ABI is larger than the compiled locale packs alone because the static archive also embeds IANA timezone transitions, calendar data, collation/segmenter/ICU4X tables, and native Rust/C++ code:

| Variant                           | Compiled locale packs (per ABI) | Total linked binary (per ABI)             | Compressed download / store impact (per ABI) |
| --------------------------------- | ------------------------------- | ----------------------------------------- | -------------------------------------------- |
| `chromium` (default, 351 locales) | ~8.55 MB                        | ~30 MB (Android `.so`) / ~31 MB installed | ~15 MB compressed                            |
| `all` (657 CLDR locales)          | ~19.95 MB                       | ~41 MB (Android `.so`) / ~42 MB installed | ~26 MB compressed                            |

What makes up the default (~30 MB) linked binary per ABI:

- Compiled locale packs (~8.55 MB for 351 Chromium locales, decompressed on demand per locale)
- Static IANA timezone tables and non-Gregorian calendar data
- Collation, segmenter, and ICU4X Unicode tables
- Compiled Rust and C++ JSI bridge code

The JS wrapper factories are shipped in `src/extensions.js` so Metro compiles them to Hermes bytecode at build time, avoiding runtime JS source compilation during `install()`.

To ship a smaller custom locale subset or local SDK build instead of downloading, set `FORMATJS_HERMES_SDK` to the extracted SDK directory:

```sh
FORMATJS_HERMES_SDK=/path/to/formatjs-intl-sdk pod install
```

Optional environment variables:

- `FORMATJS_HERMES_SDK`: path to a local extracted SDK directory (skips download)
- `FORMATJS_HERMES_SDK_LOCALES`: prebuilt locale variant to download: `chromium` (default, 351 locales, ~8.55 MB locale packs / ~30 MB linked per ABI) or `all` (all 657 CLDR locales, ~19.95 MB locale packs / ~41 MB linked per ABI)
- `FORMATJS_HERMES_SDK_VERSION`: override the release version from `package.json`
- `FORMATJS_HERMES_SDK_CACHE`: override the local SDK cache directory. By default, downloaded SDKs are cached outside `node_modules` in the OS user cache directory (`~/Library/Caches/formatjs-hermes-sdk` on macOS, `%LOCALAPPDATA%\formatjs-hermes-sdk` on Windows, `$XDG_CACHE_HOME/formatjs-hermes-sdk` or `~/.cache/formatjs-hermes-sdk` on Linux) so clean installs reuse the archive. In CI, set `FORMATJS_HERMES_SDK_CACHE` to a persisted cache path (or cache the default directory) to avoid re-downloading on every run.
- `FORMATJS_HERMES_SDK_BASE_URL`: override the release download base URL (for mirrors)
