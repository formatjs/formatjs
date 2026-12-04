# @formatjs/react-native-hermes-temporal

Drop-in native Rust-backed `Temporal` for React Native Hermes (New Architecture).

Installs `globalThis.Temporal` and `Date.prototype.toTemporalInstant` backed by FormatJS Rust crates via a C++ TurboModule, with compiled IANA timezone and calendar data and live device timezone lookup (`CFTimeZoneCopySystem` on iOS/macOS, `persist.sys.timezone` on Android).

## Requirements

- React Native 0.76+ with New Architecture and Hermes enabled
- Android minSdk 24 (`arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64`)
- iOS 15.1+ (`arm64` device, `arm64`/`x86_64` simulator)

## Install

```sh
npm install @formatjs/react-native-hermes-intl @formatjs/react-native-hermes-temporal
cd ios && pod install
```

Import once at the top of your app entry point (`index.js` / `index.ts`), with `react-native-hermes-intl` first so `Temporal.*.toLocaleString()`, `Intl.DateTimeFormat`, and `Intl.DurationFormat` share the native Rust locale bridge:

```ts
import '@formatjs/react-native-hermes-intl'
import '@formatjs/react-native-hermes-temporal'
```

You can also install `@formatjs/react-native-hermes-temporal` standalone if you do not need `@formatjs/react-native-hermes-intl`. On non-Hermes runtimes (web, JSC, V8, Jest), the import is a no-op.

## How prebuilt SDK archives work

During native builds, Gradle (`android/CMakeLists.txt`) and CocoaPods (`FormatjsHermesTemporal.podspec`) automatically download, SHA-256 verify against `checksums.txt`, and cache the matching `formatjs-hermes-intl_v<version>` release archive for the active platform. The shared Rust archive uses compressed compiled locale packs (~8.55 MB for the default Chromium 351-locale variant, or ~19.95 MB with `FORMATJS_HERMES_SDK_LOCALES=all` for all 657 CLDR locales, per ABI) alongside static IANA timezone and calendar tables.

To use a local SDK build instead of downloading, set `FORMATJS_HERMES_SDK` to the extracted SDK directory:

```sh
FORMATJS_HERMES_SDK=/path/to/formatjs-intl-sdk pod install
```

Optional environment variables:

- `FORMATJS_HERMES_SDK`: path to a local extracted SDK directory (skips download)
- `FORMATJS_HERMES_SDK_LOCALES`: prebuilt locale variant to download: `chromium` (default, 351 locales, ~8.55 MB) or `all` (all 657 CLDR locales, ~19.95 MB)
- `FORMATJS_HERMES_SDK_VERSION`: override the release version from `package.json`
- `FORMATJS_HERMES_SDK_CACHE`: override the local SDK cache directory. By default, downloaded SDKs are cached outside `node_modules` in the OS user cache directory (`~/Library/Caches/formatjs-hermes-sdk` on macOS, `%LOCALAPPDATA%\formatjs-hermes-sdk` on Windows, `$XDG_CACHE_HOME/formatjs-hermes-sdk` or `~/.cache/formatjs-hermes-sdk` on Linux) so clean installs reuse the archive. In CI, set `FORMATJS_HERMES_SDK_CACHE` to a persisted cache path (or cache the default directory) to avoid re-downloading on every run.
- `FORMATJS_HERMES_SDK_BASE_URL`: override the release download base URL (for mirrors)
