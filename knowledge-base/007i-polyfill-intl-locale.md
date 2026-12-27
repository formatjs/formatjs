# @formatjs/intl-locale

**ECMA-402 Section 15** — `Intl.Locale`

## Purpose

Polyfill for `Intl.Locale` — provides locale information and manipulation, including calendar, hour cycle, numbering system, and week data preferences.

Numeric collation uses the shared pure SameValue helper. Replacing Object.is
after loading no longer interrupts construction of en-u-kn-false locales.

## Dependencies

- `@formatjs/ecma402-abstract`, `@formatjs/intl-getcanonicallocales`, `@formatjs/intl-supportedvaluesof`

## CLDR Data Pipeline

This package has seven extraction scripts for its CLDR preference data.

### Sources

| CLDR Package            | Data Used                                                                                                       |
| ----------------------- | --------------------------------------------------------------------------------------------------------------- |
| `cldr-core`             | calendarPreferenceData.json, territoryInfo.json, weekData.json, timeData.json, aliases.json, likelySubtags.json |
| `cldr-localenames-full` | Character order data (collation)                                                                                |
| `cldr-numbers-full`     | Default numbering systems per locale                                                                            |
| `cldr-common`           | properties/scriptMetadata.txt (script direction)                                                                |
| `cldr-bcp47`            | timezone.json (territory → timezone mapping)                                                                    |

### Extraction Scripts (`scripts/`)

| Script                 | CLDR Source                        | Generated Output                                                                    |
| ---------------------- | ---------------------------------- | ----------------------------------------------------------------------------------- |
| `calendars.ts`         | calendarPreferenceData.json        | `calendars.generated.ts` — Region → preferred calendar list                         |
| `week-data.ts`         | territoryInfo.json + weekData.json | `week-data.generated.ts` — Territory → {firstDay, weekendStart/End, minimalDays}    |
| `hour-cycles.ts`       | timeData.json                      | `hour-cycles.generated.ts` — Territory → hour cycle preference (h11/h12/h23/h24)    |
| `timezones.ts`         | cldr-bcp47 timezone.json           | `timezones.generated.ts` — Territory → timezone list by CLDR region (deduplicated)  |
| `character-orders.ts`  | cldr-localenames-full (glob)       | `character-orders.generated.ts` — Locale → character order                          |
| `numbering-systems.ts` | cldr-numbers-full (all locales)    | `numbering-systems.generated.ts` — Locale → default + alternative numbering systems |

### Build Pipeline

Seven `generate_package_file` targets produce data in the generated CLDR locale package:

```
calendars.ts          → calendars.generated.ts
week-data.ts          → week-data.generated.ts
hour-cycles.ts        → hour-cycles.generated.ts
timezones.ts          → timezones.generated.ts
character-orders.ts   → character-orders.generated.ts
numbering-systems.ts  → numbering-systems.generated.ts
script-directions.ts → script-directions.ts
```

### Runtime Loading

- **No dynamic locale loading** — all preference data compiled into the bundle
- Static lookups via helper functions: `getCalendarPreferenceDataForRegion()`, `getWeekDataForRegion()`, `getHourCyclesPreferenceDataForLocaleOrRegion()`, `getTimeZonePreferenceForRegion()`
- Region is resolved from the locale tag (e.g., `en-US` → `US`)

## Time zone regions

`timezones.ts` takes a zone's region from `_region`, or from the first two
letters of a five-letter ID. It skips deprecated IDs: `umjon` prefers `ushnl`,
which would put `Pacific/Honolulu` in `UM`. Region `001` maps to `UTC`.

`//conformance-tests/icu4j:locale_time_zone_fixtures` lists ICU 79's
`CANONICAL_LOCATION` zones for every `AA`-`ZZ` and `000`-`999` region.
TypeScript, Rust and ICU4C are all checked against it. `001` is the only
exception, because ICU has no location zones for the world.

```bash
bazel test //packages/intl-locale:icu_time_zones_test \
  //crates/intl_locale:intl_locale_test \
  //conformance-tests/icu4c:locale_time_zones_conformance_test
```

## Weekday and numeric options

`firstDayOfWeek` accepts Unicode type identifiers such as `mon`. Numeric strings
`0` and `7` both become `sun`; `1` through `6` become `mon` through `sat`.
The empty Unicode numeric keyword in `en-u-kn` sets `numeric` to `true`.

## Week info compatibility

`getWeekInfo()` follows the current ECMA-402 draft: `{firstDay, weekend}` with
ISO weekday numbers (Monday = 1, Sunday = 7) and a fresh weekend array per call.
**Breaking change:** the earlier proposal's `minimalDays` property is removed.
Consumers that calculate local week numbers must obtain that value separately.
Week data honors available `rg` region overrides, `sd` subdivision preferences
when no region is explicit, and recognized `fw` first-day overrides. The
`iso8601` calendar starts the week on Monday unless `fw` or `rg` says otherwise.

`//conformance-tests/icu4j:locale_week_info_fixtures` lists ICU 79's first day
and weekend for every `AA`-`ZZ` region, alone, with `ca-iso8601` and as `rg`, and
for combinations of `ca`, `fw`, `rg` and `sd`. TypeScript, Rust and ICU4C are all
checked against it. `packages/intl-locale/tests/icu-week-info.test.ts` lists the
intentional differences from ICU:

- An unusable `fw` or `rg`, such as `fw-xyz` or `rg-qqzzzz`, does not cancel the
  `iso8601` Monday. UTS #35 only gives valid values priority over the calendar.
- Replaced region codes use the data of their replacement, such as `MM` for `BU`,
  because ECMA-402 canonicalizes them. This includes numeric codes such as `840`.
- `rg-001zzzz` and `rg-zzzzzz` use the world's data, because the CLDR table has
  those regions. ICU ignores both.

```bash
bazel test //packages/intl-locale:icu_week_info_test \
  //conformance-tests/icu4c:locale_week_info_conformance_test
```

### Receiver validation

Locale getters and methods require a genuine initialized Locale instance.
Objects inheriting from `Locale.prototype` and proxies around Locale instances
throw `TypeError`. Failed calls do not give the receiver a Locale brand.

Object locale tags use standard string coercion, including `Symbol.toPrimitive`
with the string hint and the ordinary `valueOf` fallback. Callable objects are
accepted; primitive values other than strings are rejected.

The `variants` constructor option replaces existing variant subtags while
preserving extensions. Empty, malformed, and duplicate variants throw `RangeError`.

Locale tags are canonicalized before constructor overrides are applied, so
alias resolution uses the original language and script context.

`minimize()` tests reductions of the maximized locale, preserving variants and
extensions. For example, `und-Thai` minimizes to `th` and `zh-Hant` to `zh-TW`.

Calendar and hour-cycle preferences honor available `rg` override data, then the
explicit region, `sd` subdivision, likely region, and world fallback. An override
without data falls back to the ordinary preferred region.

Locale option getters expose canonical Unicode values, consistent with the
serialized tag. For example, calendar option `islamicc` resolves to `islamic-civil`.

`maximize()` preserves supplied components and leaves unmatched tags unchanged.
It only searches likely-subtag candidates for the requested language.

`getCollations()` filters global candidates through the requested locale. An
explicit `co` extension returns that value; an unmatched locale returns
`emoji` and `eor`.

## Information semantics

`getTextInfo()` uses the explicit script, otherwise the likely script. Unrelated
extensions cannot change direction. Unknown or unoriented scripts produce an
own `direction: undefined` property; its return type reflects this possibility.
The direction table comes from the pinned CLDR common archive's
`common/properties/scriptMetadata.txt` through `scripts/script-directions.ts`.

CLDR has no direction for ISO 15924 variants such as `Aran` or `Latf`, so the
script gives them the direction of their base script. `Brai` stays `undefined`:
CLDR marks it `UNKNOWN` and Test262 requires that, but ICU returns `ltr`.
ICU has no properties for the variants either: `isRightToLeft` returns
its default `false`, even for `Aran`. The oracle records a direction only when
ICU's sample character is strongly directional, and
`packages/intl-locale/tests/icu-text-info.test.ts` lists the variants that ICU
cannot check. That test covers TypeScript and Rust.

```bash
bazel test //packages/intl-locale:icu_text_info_test \
  //conformance-tests/icu4c:locale_text_info_conformance_test
```

`getNumberingSystems()` returns an explicit `nu` restriction, otherwise only the
matched NumberFormat locale's default system. Missing support falls back to
`latn`. It no longer returns every CLDR alternative numbering system.

`getTimeZones()` removes duplicate canonical identifiers. Canonicalization
tries language likely subtags when a language-script entry is absent while
resolving deprecated territories; `hye-Latn-SU` becomes `hy-Latn-AM`.

## Rust port

`crates/intl_locale` shares generated CLDR preference data and ICU4X-backed
canonicalization with the canonical-locale leaf crate. Likely-subtag trials
preserve variants/extensions and leave unmatched languages unchanged.

`//packages/intl-locale:rust_conformance_test` compares complete Rust records
with TypeScript, using real NumberFormat/Collator observations. Native builds
and tests run on Linux. `native/hermes/locale.ts` supplies JS brands, coercion,
prototype fallback and descriptors; its C++ HostObject owns an opaque Rust handle.

Rust canonicalizes the input once, repeating only after language or Unicode
options change it. ABI queries serialize typed values directly, avoiding an
intermediate JSON tree when Hermes reads Locale properties.

Hermes retains up to 64 constructor backend records for tag/options keys no
longer than 128 code units, plus 64 transform sources with at most two results
each. Every public constructor or transform result is still a fresh ordinary
object. Only backend handles and their immutable scalar snapshots are shared;
option getters still run before lookup. Eviction cannot invalidate live instances.

Rust stores each extension payload as one canonical string, avoiding an allocation
for every private-use subtag. Unicode edits split and rebuild only that payload.

Hermes snapshots scalar properties on first access and retains them with the
immutable Rust handle. Constructor validation stays eager. Omitted options use
one Rust construction call; explicit options still canonicalize before reading
their getters. Formatter capability queries remain per-call, so loading data
after construction still affects numbering systems and collations.

`//native/hermes/tests:locale_conformance_test` compares the installed Rust API
against TS over full records and observable constructor/method behavior. It loads
Bengali NumberFormat data after creating a Locale, verifying per-call capability
queries. `//native/hermes/package:sdk` exports the `:locale` adapter and
`32-IntlLocale.js`; the independent consumer exercises precompiled setup on
Linux and is cross-built there for macOS smoke-only execution.

Install canonicalization, trusted formatter backends, supportedValuesOf, Locale,
then reinstall canonicalization to capture the new Locale brand. No global
formatter capability cache is retained.

The contrib installer prepares supported-value enumeration before Locale and
finishes observing formatter loaders after installing the remaining APIs. Locale
retains that enumerator; loader observation must finish before application code
can retain methods that mutate locale data.

Native Rust records store language/script/region in bounded ASCII fields
(8/4/3 bytes) and extension singletons as one ASCII byte. Validation still uses
shared canonicalization and the same option checks; 5–8-letter languages remain
supported. Public snapshots keep owned strings. Temporary subtag lists and
variable-length variants/extensions retain their existing containers.

Unicode option updates preserve unrelated extensions and private use. The TS
path inserts a new Unicode extension before private use; Rust sorts private use
last when rebuilding. Pinned ICU4C/J/X fixtures cover numeric/calendar updates
with digit and v/y/z extensions, existing Unicode attributes and private payloads.

Canonical Rust Locale parsing borrows subtag slices from the validated tag.
Language and extension boundaries stream without temporary subtag vectors;
private-use suffixes remain opaque and Unicode boolean keys retain empty types.
