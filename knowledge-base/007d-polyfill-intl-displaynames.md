# @formatjs/intl-displaynames

**ECMA-402 Section 12** — `Intl.DisplayNames`

## Purpose

Polyfill for `Intl.DisplayNames` — provides localized display names for languages, regions, scripts, currencies, calendars, and date/time fields across 643 locales.

A throwing host probe still lets `shouldPolyfill` return a matching locale pack.

## Dependencies

- `@formatjs/ecma402-abstract`, `@formatjs/intl-localematcher`

## CLDR Data Pipeline

### Sources

| CLDR Package            | Data Used                                                               |
| ----------------------- | ----------------------------------------------------------------------- |
| `cldr-localenames-full` | languages.json, territories.json, scripts.json, localeDisplayNames.json |
| `cldr-numbers-full`     | currencies.json (currency display names)                                |
| `cldr-dates-full`       | dateFields.json (date/time field names)                                 |
| `cldr-core`             | availableLocales.json                                                   |

### Extraction Script (`scripts/extract-displaynames.ts`)

Loads all CLDR locale data via dynamic imports and extracts:

- **Language names**: Display names for language codes with style variants (standard, long, short, narrow)
- **Region names**: Display names for territory/country codes
- **Script names**: Display names for script codes (Latn, Cyrl, etc.)
- **Currency names**: CLDR display names, with missing entries left to fallback
- **Calendar names**: Calendar system display names
- **Date/time field names**: Field labels (year, month, day, etc.) with width variants
  and ECMA-402 field keys such as `dayPeriod`

### Build Pipeline

```
Stage 1: cldr-raw (ts_run_binary)
  Output: cldr-raw/{locale}.json (643 files)

Stage 2: locale-data (ts_run_binary)
  Output: locale-data/{locale}.js + d.ts (1286 files)

Stage 3: supported-locales.generated.ts
```

### Runtime Loading

- Dynamic per-locale loading via `DisplayNames.__addLocaleData()`
- Buffered via `globalThis.__FORMATJS_DISPLAYNAMES_DATA__`
- Tree-shakeable: `import '@formatjs/intl-displaynames/locale-data/en'`

## Code validation and fallback

`of()` and `resolvedOptions()` require initialized instance slots. Per
[ECMA-402 §12.3.2](https://tc39.es/ecma402/#sec-Intl.DisplayNames.prototype.resolvedOptions),
the options result includes `languageDisplay` only for `type: 'language'`.

Calendar codes use hyphen-separated Unicode type identifiers; underscore forms
throw `RangeError`. When `fallback: 'code'` applies, `of` returns the canonical
code, such as `ZZZ` for an unknown currency supplied as `zzz`.

Language display-name codes accept Unicode language subtags of two, three, or
five to eight ASCII letters, with optional script, region, and variant subtags.

Language names use CLDR longest-match lookup for dialect names, then compose
remaining script, region, and variant names with `patterns.locale` and
`patterns.separator`. Standard names start with the base language. The optional
separator defaults to `{0}, {1}` for older locale packs. Missing qualifiers use
the configured fallback. Nested parentheses use CLDR bracket replacements; a
matched dialect name keeps its own parentheses, as in ICU.

A missing narrow name uses the short name and then the long name. A missing
short name uses the long name.

ECMA-402 leaves locale data implementation-defined; the composition follows the
[CLDR locale display-name algorithm](https://unicode.org/reports/tr35/tr35-general.html#locale_display_name_algorithm).
The TS and Rust suites check 560 cases against pinned ICU4J/ICU4C 79.1, matching
the implementation's CLDR 49 data. Exact differences are recorded in
`conformance-tests/icu4j/displaynames-script-icu-differences.tsv`; changed,
unknown, or unused rows fail. No cases are skipped.

The 30 ICU disagreements have two source-level explanations: ICU4C's
[dialect lookup reuses its candidate buffer](https://github.com/unicode-org/icu/blob/release-79.1/icu4c/source/common/locdspnm.cpp#L559),
while ICU4J [ignores a short region name equal to its code](https://github.com/unicode-org/icu/blob/release-79.1/icu4j/main/core/src/main/java/com/ibm/icu/impl/LocaleDisplayNamesImpl.java#L564),
such as `US`. Preferred outputs follow CLDR longest-match lookup and short-name
data. Test262 retains the two existing cross-realm constructor baseline failures.

`conformance-tests/icu4c/displaynames.cc` checks every type and style in TS and
Rust. ICU has no narrow locale names, so narrow language, region, script, and
calendar names must match its short names. Language rows cover both
`languageDisplay` modes with regional, script, and single-variant codes. ICU looks
up a variant list as one key, so multi-variant codes have no oracle.

Calendar display names use BCP 47 identifiers such as `gregory` and `ethioaa`.
Well-formed CLDR calendar aliases with their own labels, such as
`ethiopic-amete-alem`, also resolve.

## Rust port

`crates/intl_displaynames` validates and canonicalizes codes, looks up CLDR
names and composes localized language/region names. Versioned JSON packs reuse
the TS extraction and carry default-content aliases. Registry replacement is
atomic; existing instances retain their data. The differential suite compares
all locale/type/style/fallback combinations with TS using lookup negotiation.
The owned C ABI validates UTF-16 codes and separates invalid-code RangeError
from malformed ABI input. Handles own their data; successful result buffers
belong to the caller. The Hermes facade handles required options, observable coercion and private
receiver brands. Public native conformance compares source/optimized-bytecode
installers with TS, including sparse locales and tampered intrinsics. SDK
consumers link `:displaynames` and load selected per-locale JSON text. Independent
consumer smoke covers English/French loading and Afar's code/undefined fallback.

Code validation consumes the entire input, including trailing line terminators.

CLDR may omit language, territory or script name files for sparse locales. Those
categories use empty maps so code/undefined fallback still works. Other extraction
errors fail generation; they must not produce locale-only packs without data.

### Native compiled provider

The Hermes SDK now embeds build-selected locale records in Rust rather than
shipping locale JSON for application registration. Rust validates the existing
CLDR data and compiles plural rules at build time; calendar locale patches merge
into DateTimeFormat records. Per-registry lazy caches isolate mutable overrides.
The explicit-registration targets retain custom-provider and TS conformance use.
See [native data setup](../native/hermes/README.md#compiled-locale-data).
