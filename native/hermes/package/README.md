# FormatJS Intl for Hermes

Twelve Rust-backed Intl APIs, installed before your app runs. Rust libraries and
locale data are prebuilt; your build compiles the C++ adapter against its own JSI
headers. No Rust toolchain needed to consume an SDK.

| Archive                                           | Rust libraries                                        | Locales                    |
| ------------------------------------------------- | ----------------------------------------------------- | -------------------------- |
| `formatjs-hermes-intl-desktop.tar.gz`             | Linux x86_64 GNU, macOS arm64/x86_64                  | Chromium UI (351, default) |
| `formatjs-hermes-intl-android.tar.gz`             | Android arm64-v8a, armeabi-v7a, x86, x86_64           | Chromium UI (351, default) |
| `formatjs-hermes-intl-apple.tar.gz`               | iOS arm64, simulator arm64/x86_64, macOS arm64/x86_64 | Chromium UI (351, default) |
| `formatjs-hermes-intl-desktop-all-locales.tar.gz` | Linux x86_64 GNU, macOS arm64/x86_64                  | All CLDR (657)             |
| `formatjs-hermes-intl-android-all-locales.tar.gz` | Android arm64-v8a, armeabi-v7a, x86, x86_64           | All CLDR (657)             |
| `formatjs-hermes-intl-apple-all-locales.tar.gz`   | iOS arm64, simulator arm64/x86_64, macOS arm64/x86_64 | All CLDR (657)             |

Windows SDKs are not included. For drop-in autolinked React Native integration
on Android and iOS, use `@formatjs/react-native-hermes-intl` (and
`@formatjs/react-native-hermes-temporal` for Temporal) instead of wiring these
archives by hand.

## Get the SDK

SDK releases use `formatjs-hermes-intl_v<version>` in
[FormatJS releases](https://github.com/formatjs/formatjs/releases?q=formatjs-hermes-intl).
Each release includes both Chromium-default and `all-locales` archives for
desktop, Android, and Apple, plus `version.txt` and `checksums.txt`. For custom
locale subsets, build from source below.

Download your archive and `checksums.txt` from the same release, then:

```sh
sha256sum --ignore-missing -c checksums.txt
mkdir formatjs-intl-sdk
tar -xmzf formatjs-hermes-intl-android.tar.gz -C formatjs-intl-sdk
export FORMATJS_HERMES_SDK="$PWD/formatjs-intl-sdk"
```

On macOS, check the downloaded desktop archive with
`grep 'formatjs-hermes-intl-desktop.tar.gz$' checksums.txt | shasum -a 256 -c -`.
Keep the archive's headers, C++, JS, and Rust library together. `tar -m` refreshes
file timestamps so replacing an SDK triggers native rebuilds.

## Add it to your build

For an existing CMake target with access to your runtime's JSI headers:

```cmake
include("$ENV{FORMATJS_HERMES_SDK}/cmake/FormatJSIntl.cmake")
formatjs_intl(appmodules)
```

The helper selects the target ABI, compiles the adapter, and links Rust. CMake
3.17+ and a C++17 compiler with exceptions are required. Use your runtime's JSI
headers and C++ settings; the SDK does not supply a second Hermes runtime.

On the JavaScript thread, before application scripts:

```cpp
#include <formatjs/hermes/intl.h>

formatjs::installIntl(runtime);
```

This installs all twelve APIs, handles their load order, and retains native
state until runtime teardown. Repeated calls on the same runtime do nothing.
It replaces existing Intl implementations, including methods on String, Number,
and Date prototypes where the individual polyfills provide them.

React Native's synchronous TurboModule calls this installer. See the
[Android example](https://github.com/formatjs/hermes-intl) for the complete app,
rendered-screen assertions, and screenshot comparison.

### Temporal

The SDK also provides experimental Rust-backed Temporal. Install Intl first, then
Temporal, before application scripts:

```cpp
#include <formatjs/hermes/intl.h>
#include <formatjs/hermes/temporal.h>

formatjs::installIntl(runtime);
formatjs::installTemporal(runtime, {
    [] { return "America/New_York"; },
    {},
});
```

Replace the fixed example with your platform's current IANA timezone identifier.
The callback runs for each operation using the default timezone, so device timezone
changes take effect. Temporal's clock defaults to system wall time with millisecond
precision. The optional second callback returns decimal epoch nanoseconds, useful
for deterministic hosts. Both callbacks run on the JavaScript thread.

Repeated installation on one runtime does nothing. Providers remain alive until
runtime teardown; separate runtimes keep separate providers. The installer replaces
global Temporal and installs `Date.prototype.toTemporalInstant`. Existing native
DateTimeFormat/DurationFormat instances accept the newly installed namespace.
Bazel consumers link the SDK's `:temporal` target alongside `:intl`. CMake consumers
opt in after the existing helper:

```cmake
formatjs_intl(appmodules)
formatjs_temporal(appmodules)
```

The existing unified Rust archive supplies the ABI; no second Rust archive is
needed. Intl-only consumers do not compile the Temporal adapter or embed its JS.

Temporal locale formatting uses exact nanoseconds and kind-specific Rust patterns,
including extended plain dates and YearMonth/MonthDay styles. The SDK locale bridge
matches 768 independent ICU cases in Hermes source and bytecode. Full Intl Test262
diagnostics retain four executions with pinned IANA/CLDR expectation differences.
Temporal remains incomplete; the completion audit and full-backend artifact
comparisons remain tracked in the repository's Temporal implementation notes.

### iOS and macOS

Extract the Apple archive. Use the same CMake helper and installer with your
runtime's JSI headers. For iOS, configure CMake with `-DCMAKE_SYSTEM_NAME=iOS`,
`-DCMAKE_OSX_SYSROOT=iphoneos` or `iphonesimulator`, and one architecture in
`CMAKE_OSX_ARCHITECTURES` (`arm64` or simulator `x86_64`). For macOS, use `arm64`
or `x86_64`. Build each architecture separately; these are thin static libraries.
The SDK does not register a CocoaPod or provide a second Hermes runtime.

iOS requires 15.1+; macOS arm64 requires 11.0+. Keep deployment targets at least
as high as those used by your runtime.

### Building Apple archives

Linux BuildBuddy workers cross-compile all five Apple Rust libraries:

```sh
bazel build --config=bb-cross-build --remote_download_toplevel //native/hermes/package:apple_sdk
```

No iOS SDK is needed for archive production. CI then uses Xcode on macOS to link
all five slices from the extracted SDK and run the host-macOS smoke executable.
The standalone consumer is `examples/hermes-apple-sdk`; its `:link_smoke` target
uses the SDK's `:c_api` headers/library without rebuilding Rust.

### Hermes contrib extensions

Follow [contrib/README.md](contrib/README.md) to register the SDK with Hermes'
core/contrib extension system. Hermes embeds the JS setup as bytecode and calls
the same installer before user scripts.

### Bytecode-only startup

Compile `js/extensions.js` with the runtime's exact `hermesc` version. Evaluate
that bytecode to obtain a setup object, then:

```cpp
auto extensions = runtime.evaluateJavaScript(bytecode, "extensions.hbc")
                      .asObject(runtime);
formatjs::installIntl(runtime, extensions);
```

The overload does not evaluate setup source. Linking the library alone does not
install the polyfills. The contrib path already provides the setup object.

### Bazel consumers

Copy the SDK's module name and version from `MODULE.bazel` into a `bazel_dep`
in your root module, override it with the extracted SDK directory, and link
`@formatjs_intl_getcanonicallocales_hermes//:intl`. This module is not in BCR;
its original module name remains for existing consumers. Individual formatter
targets and installers remain available.

The [standalone consumer](https://github.com/formatjs/formatjs/tree/main/examples/hermes-intl)
runs real Hermes without compiling Rust.

## Locale data

The default archive includes locales selected by Chromium desktop's full-data
UI language filter (351 locales, including available region/script variants).
Compiled locale packs use lossless parent-locale diffing, shared sub-map
deduplication, and deflate compression (~8.55 MB compiled packs across all six
formatters per ABI, vs ~19.95 MB for the prebuilt `all-locales` archives
covering all 657 CLDR locales) and decompress on demand per locale without
runtime JSON parsing. Including static IANA timezone tables, calendar data,
collation/segmenter/ICU4X tables, and native Rust/C++ code, the total linked
binary footprint is ~30 MB per ABI on Android (~31 MB installed / ~15 MB
compressed download) for the default Chromium variant and ~41 MB per ABI for
`all-locales`. Applications do not load locale JSON at startup.

Use the prebuilt `*-all-locales.tar.gz` archives (or build `:sdk_all_locales`,
`:android_sdk_all_locales`, `:apple_sdk_all_locales`) when you need all CLDR
locales. Choose a smaller custom set when building an SDK:

```sh
bazel build -c opt --//crates/intl_data:locales=en,fr //native/hermes/package:sdk
```

Use the same flag with `:android_sdk`. Use `--//crates/intl_data:locales=\*` for
all CLDR locales. Adding a locale requires a new SDK build, not an application
runtime download. This setting filters locale records for PluralRules,
ListFormat, DisplayNames, NumberFormat, RelativeTimeFormat, and DateTimeFormat;
Segmenter models and Collator/Locale data remain static.

DateTimeFormat defaults to Gregorian/ISO 8601 and UTC. Optional calendar tables
and timezone transitions are packaged under `calendar-data/` and `timezone-data/`;
load those resources explicitly when needed. Locale names/patterns are compiled.

Read the selected files as UTF-8 text, then register them before construction:

```js
Intl.DateTimeFormat.__addCalendarData(hebrewTableJsonText)
Intl.DateTimeFormat.__addTZData(goldenTimeZoneJsonText)
```

These native hooks load calendar arithmetic and timezone transitions, not locale
names. See `examples/datetimeformat-smoke.ts` in the archive for a complete check.

## Build from source

From a FormatJS checkout on Linux, with Bazel:

```sh
bazel build -c opt //native/hermes/package:sdk
archive=$(bazel cquery -c opt --output=files //native/hermes/package:sdk)
sdk_dir="$PWD/examples/hermes-intl/.cache/sdk"
mkdir -p "$sdk_dir"
tar -xmzf "$archive" -C "$sdk_dir"
```

For Android, install NDK `27.1.12297006`, set `ANDROID_NDK_HOME`, then:

```sh
bazel build -c opt --extra_toolchains=@androidndk//:all --spawn_strategy=local \
  //native/hermes/package:android_sdk
archive=$(bazel cquery -c opt --extra_toolchains=@androidndk//:all \
  --output=files //native/hermes/package:android_sdk)
sdk_dir="$PWD/.cache/formatjs-intl-android-sdk"
mkdir -p "$sdk_dir"
tar -xmzf "$archive" -C "$sdk_dir"
```

For iOS and macOS, cross-compile on Linux through BuildBuddy:

```sh
bazel build --config=bb-cross-build --remote_download_toplevel //native/hermes/package:apple_sdk
archive=$(bazel cquery --config=bb-cross-build --output=files \
  //native/hermes/package:apple_sdk)
```

The Apple archive includes iOS device arm64, simulator arm64/x86_64, and macOS
arm64/x86_64. The same locale filter applies to `:apple_sdk`.

All builds use optimized Rust with ThinLTO. Build custom locales with the flag
above. SDK releases are versioned separately from crates.io packages; Release
Please updates `native/hermes/version.txt`, and the SDK release workflow builds
these same Bazel targets and uploads checksums.

For the standalone Hermes engine, use the pinned
[Hermes overlay](https://github.com/formatjs/hermes/tree/338ff13ff1e996934ae615952d174f8c621844d9),
including its Proxy constructor patch. React Native uses its bundled Hermes;
run the example against your React Native version when upgrading.

## Release builds

Desktop, Android, and Apple release archives build on Linux through BuildBuddy
RBE. The workflow requires `BUILDBUDDY_ORG_API_KEY`; it downloads only finished
archives to GitHub Actions. Xcode links and validates prebuilt Apple slices on
macOS.

To retry an existing release using the current workflow, dispatch it from `main`
with `release_tag` set to `formatjs-hermes-intl_v<version>`. All jobs check out
that tag. Leave `dry_run` enabled to validate without uploading release assets.

`apple_run_id` can reuse a successful Apple archive from an earlier SDK workflow
run. Its source commit must match the selected tag. Leave it empty to validate
the newly built Apple archive. Publishing waits for the Linux build and either
the Apple link checks or the verified reused archive.

The Temporal SDK facade omits TS calendar and IANA tables. Its Rust archive owns
those records; failed native operations propagate without a TS data retry.
