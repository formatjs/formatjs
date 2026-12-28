# @formatjs/intl-numberformat

**ECMA-402 Section 16** — `Intl.NumberFormat`

## Purpose

Private slot access captures WeakMap get/set/has. Number-pattern caches also
capture get/set and the constructor used by nested composition maps. Compact-magnitude indexes and
complete NumberFormat contracts retain separate audit status.

Full polyfill for `Intl.NumberFormat` supporting decimal, currency, percent, unit, and compact notation formatting across 657 locales.

Single-value parts use shared CreatePartsArray for ordered private-list projection
and own data properties. This implements the result-building steps of ECMA-402
§16.5.6 without iterator/push/index-setter hooks.

Installed Number and BigInt locale methods read their receiver slots before
constructing a formatter, per ECMA-402 §20.2.1 and §20.3.1.

The conditional installer falls back when the host locale query is missing or
throws.

## Dependencies

- `@formatjs/ecma402-abstract` — Core ECMA-402 operations
- `@formatjs/intl-localematcher` — Locale matching
- `@formatjs/bigdecimal` — Arbitrary precision arithmetic (required by spec for correct rounding)

## CLDR Data Pipeline

### Sources

| CLDR Package        | Data Used                                                           |
| ------------------- | ------------------------------------------------------------------- |
| `cldr-numbers-full` | Number format patterns, symbols, compact notation, currency display |
| `cldr-units-full`   | Unit format patterns (long/short/narrow with plural variants)       |
| `cldr-core`         | Available locales, numbering systems, currency digit metadata       |

CLDR common XML 49 supplies locale-specific symbols and patterns for all 78
numeric numbering systems. The resolver applies parent locales, root aliases,
and same-locale plural fallback; unconfirmed/provisional entries are excluded,
matching the CLDR JSON threshold. Identical systems share Latin data through
registration-time aliases without mutating the caller's data.
All styles share decimal compact tables inside their style/sign pattern.
Generation drops currency compact tables; legacy payloads still load.

`scripts/number-data/` is a Gazelle-managed Bazel package containing the LDML
resolver, numbering-system projection, shared plural helpers, and resolver tests.
Generator entrypoints in `scripts/` depend on this library. `number-data.ts`
handles LDML lookup; `numbering-system-data.ts` projects number patterns. Currency names and units still come from CLDR JSON. Northern Sami
(`se-FI`) compact 1000 uses its local `other` pattern before the parent's `one`
pattern, following LDML lateral inheritance.

Compact patterns keep CLDR's explicit `count="1"` form under the key `'1'` when it
differs from the plural forms. It applies only to a rounded value of exactly 1 and
precedes the plural categories, so French long 1000 is `mille`, while 1400 is
`1,4 millier`. See [Explicit 0 and 1 rules](https://unicode.org/reports/tr35/tr35-numbers.html#Explicit_0_1_rules).

Compact thresholds run from 10^3 to 10^14 in every locale. Japanese goes on to 10^19
for its next unit, `京` (10^16). Both extraction paths share `COMPACT_THRESHOLDS` and
skip the thresholds a locale does not have.

`unitPattern` joins an amount and a currency name. It is always CLDR's `other` pattern.
Locales whose patterns differ by plural category also have a `unitPatterns` map, which
takes precedence. Only Romanian needs it: `19 euro`, but `20 de euro`.

### Extraction Scripts (`scripts/`)

| Script                  | Input                           | Output                                                                              |
| ----------------------- | ------------------------------- | ----------------------------------------------------------------------------------- |
| `extract-numbers.ts`    | cldr-numbers-full               | Numbering systems, decimal/percent/currency patterns, symbols, compact notation     |
| `extract-currencies.ts` | cldr-numbers-full + cldr-core   | Currency display names (plural forms), symbols, narrow symbols                      |
| `extract-units.ts`      | cldr-units-full                 | Unit patterns per style (long/short/narrow) with plural variants, compound patterns |
| `currency-digits.ts`    | cldr-core currencyData.json     | Currency code → decimal digit count (e.g., USD→2, JPY→0)                            |
| `numbering-systems.ts`  | cldr-core numberingSystems.json | List of 99 numbering system names                                                   |

### Build Pipeline (BUILD.bazel)

```
Stage 1: cldr-raw (ts_run_binary)
  Input: extract-numbers.ts + extract-currencies.ts + extract-units.ts
  Output: cldr-raw/{locale}.json (657 files)
  Merges numbers + currencies + units into single JSON per locale

Stage 2: locale-data (ts_run_binary)
  Input: cldr-raw/*.json
  Output: locale-data/{locale}.js + locale-data/{locale}.d.ts (1314 files)
  Wraps in __addLocaleData() registration pattern

Stage 3: Metadata generation (generate_src_file)
  → src/currency-digits.generated.ts (170+ currency codes)
  → src/numbering-systems.generated.ts (99 systems)
  → supported-locales.generated.ts (657 locales)
```

### Locale Data Structure

```json
{
  "locale": "en",
  "data": {
    "currencies": {
      "USD": {"displayName": {"one": "US dollar", "other": "US dollars"}, "symbol": "$", "narrow": "$"}
    },
    "numbers": {
      "nu": ["latn"],
      "symbols": {"latn": {"decimal": ".", "group": ",", "percentSign": "%", ...}},
      "decimal": {"latn": {"standard": "#,##0.###", "long": {...}, "short": {...}}},
      "currency": {"latn": {"standard": "¤#,##0.##", "accounting": "¤#,##0.##;(¤#,##0.##)", ...}},
      "percent": {"latn": "#,##0%"}
    },
    "units": {
      "simple": {"length-meter": {"long": {"one": "{0} meter", "other": "{0} meters"}, ...}},
      "compound": {"per": {"long": "{0}/{1}", ...}}
    }
  }
}
```

### Runtime Loading

- `NumberFormat.__addLocaleData()` registers locale data
- Buffered via `globalThis.__FORMATJS_NUMBERFORMAT_DATA__` if polyfill not yet loaded
- `currencyDigitsData` and `numberingSystemNames` are statically imported at build time

## Key Design Decisions

- **BigDecimal for precision**: ECMA-402 requires correct rounding for all digit options; JavaScript's IEEE 754 doubles are insufficient
- **Plural rule integration**: Compact notation and unit patterns use plural categories from CLDR; collapses single-value plural rules if same as "other"
- **657 locales**: Full CLDR coverage with tree-shakeable per-locale imports

## Numbering system validation

A well-formed but unsupported `numberingSystem` option falls back to the locale's
supported numbering system. Only malformed Unicode type identifiers throw `RangeError`.

## NaN sign display

`signDisplay: "exceptZero"` uses the unsigned pattern for NaN.
GetNumberFormatPattern classifies NaN as positive-zero (step 11.a), then selects
the zero pattern for exceptZero (step 18.a.i). `always` still emits a plus sign.
See [ECMA-402 §16.5.11](https://tc39.es/ecma402/#sec-getnumberformatpattern).

## Range endpoints

`shouldPolyfill` checks that the host exposes the range and parts methods.

`formatRange` and `formatRangeToParts` reject missing or undefined endpoints with
`TypeError` before coercing either argument. NaN endpoints still throw `RangeError`.
See [ECMA-402 §16.3.4, step 3](https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrange)
and [§16.3.5, step 3](https://tc39.es/ecma402/#sec-intl.numberformat.prototype.formatrangetoparts).

## Symbol arguments

Formatting methods reject Symbol primitives with `TypeError`, including Symbols
returned by object coercion. ToIntlMathematicalValue step 4.a propagates ToNumber
errors; only invalid numeric strings use the NaN fallback.

### Option validation

Unit identifiers are case-sensitive: `mile` is valid, `MILE` throws `RangeError`,
even when the selected style does not display units. Unsupported rounding
increments also throw `RangeError`.

`microsecond` and `nanosecond` are supported units, including in compound units
and the `Intl.supportedValuesOf("unit")` list.

`resolvedOptions()` returns properties in specification order, including
`roundingPriority` before `trailingZeroDisplay`.

Internal plural selection uses options with a null prototype, preventing inherited
option getters from affecting NumberFormat or its RelativeTimeFormat consumers.

`useGrouping: "auto"` respects CLDR minimum grouping digits. Polish four-digit
numbers remain ungrouped; `"always"` still requests grouping.

Range formatting preserves complete CLDR separators, including surrounding spaces.
Only matching affixes collapse; retained affixes have `source: "shared"`.
Different signs and scientific or compact notation remain separate.

Approximate ranges place the approximately sign in the locale's minus-sign position
for unsigned values, or before an existing plus/minus sign. Currency prefixes,
suffix signs, bidi literals, and unit wrappers use the same number pattern.

Matching sign prefixes can be shared alongside a shared currency or unit suffix.
Mixed signs remain attached to their endpoints.

## Rust and Hermes port

`crates/intl_numberformat` owns formatting, parts, ranges, option/locale resolution,
and per-locale number/plural records. Generated packs reuse TS CLDR extraction and
canonical plural-locale matching. Registration preserves existing records,
explicit aliases and parent fallbacks; invalid aliases reject atomically.
Rounding reuses PluralRules digit handling with currency/percent defaults.
Conformance compares every generated locale and all advertised numbering systems
with TS. The owned C ABI snapshots locale resolution before later option getters can
replace registered data. Reconfiguration uses that snapshot; handles survive
registry destruction. Primitive-text queries share PluralRules mathematical
parsing, including radix strings, exact BigInts and Number clamps. Status 4
preserves TypeError separately from RangeError. Hermes source/bytecode factories implement constructor/prototype semantics,
ordered getter/coercion paths, WeakMap brands, cached format functions and fresh
resolved options. Both modes compare over 7,600 cases against TS, including all digit
systems. Locale resolution stays fixed when later getters replace registry data.
SDK `:numberformat` packages the adapter, `38-IntlNumberFormat.js`, and on-demand
number/plural packs; an independent typed consumer embeds English/French only.

Tiny compact values never receive a suffix from a lexical comparison against an
exponent-formatted magnitude. Sparse translated currency-name maps fall back to
the currency code. Both fixes have TS/Rust coverage; tiny values also match native
Intl formatting and parts.

The standard decimal fast path retains its numeric part buffer and inserts any
sign before it. RelativeTimeFormat shares this path, avoiding a second vector
without changing sign order or nonfinite-number handling.

## Benchmarks

Run `bazel run //packages/intl-numberformat/benchmark:benchmark` for formatting
benchmarks, or `:profile` in the same package for repeated formatting. These
targets declare their generated ESM manifest and load `en.json` relative to the
entrypoint; root `#packages/*` imports do not cross the benchmark package boundary.

### Digit grouping

Grouping uses decimal digit counts and preserves supplementary-plane digits
such as Adlam as complete code points. BMP digits retain the string-slicing path.
Locale numbering-system availability remains a separate data concern.

The shared digit mapping is generated from pinned CLDR `numberingSystems.json`
numeric entries. It includes all 78 systems in the current ECMA-402 digit table;
Latin digits use the unchanged ASCII path. Algorithmic numbering systems are not
digit substitutions. Locale availability still comes from number locale data.

Scientific exponent digits use numbering-system substitution without mantissa
rounding increments. Native Intl regressions cover both BMP and supplementary
digit systems; Rust/TS parity includes scientific and engineering increments.

### Native compiled provider

The Hermes SDK now embeds build-selected locale records in Rust rather than
shipping locale JSON for application registration. Rust validates the existing
CLDR data and compiles plural rules at build time; calendar locale patches merge
into DateTimeFormat records. Per-registry lazy caches isolate mutable overrides.
The explicit-registration targets retain custom-provider and TS conformance use.
See [native data setup](../native/hermes/README.md#compiled-locale-data).

Native mathematical normalization returns canonical plain decimals up to 308
bytes directly. Such text cannot overflow or underflow Number; a single output
allocation replaces temporary digit strings and floating-point parsing. Validation
still rejects non-digits, leading integer zeros and trailing fraction zeros from
this path. General normalization handles exponents, radix literals and other
forms; BigInt retains its separate arbitrary-length handling.

Number grouping reads primary/secondary intervals with a reverse split iterator,
then emits integer chunks from the leading group forward. No pattern-group or
chunk vectors are needed. Minimum-grouping policy, digit mapping and symbols
still use the common formatting path. Keep primary/secondary boundaries and
exact parts intact when changing this traversal.

The borrowed number-piece visitor serves both owned parts and decimal text with
plural selection. Latin digits use immutable global identity mapping; locale
symbols are borrowed and other digit systems keep owned mapping. The plain
`#,##0.###` string path shares rendered rounding/category state with parts;
other decimal patterns retain the general fallback.

## Specification, ICU audit, and matching performance

Rust/TS parity and tracked Test262 baselines remain separate evidence.
`//crates/intl_numberformat/tests:icu4j_conformance_snapshot_test` checks both
implementations' text and parts against ICU4J. The Linux-only
`:icu4c_conformance_snapshot_test` checks both against independent ICU4C text.
Checked-in snapshots record current differences, including open correctness bugs;
added, removed, or changed differences fail. Fixture hashes guard the case matrix
and pinned oracle output.
Romanian currency names cover the plural-dependent `de` joiner. ICU4J puts `de` in
the `currency` part; FormatJS keeps it in the `literal` part with the same text.
The `icu_audit` executable also supports inventory output and strict comparisons.

The approximation audit checks that TypeScript and Rust add one sign while
preserving the endpoint parts. ICU omits the sign for some Arabic unit-only
outputs and removes the currency space in some Swiss German ranges. The
snapshots record these differences. [ECMA-402 §16.5.19](https://tc39.es/ecma402/#sec-formatapproximately)

NumberFormat passes its available-locale Set directly to ResolveLocale, retaining
stable matcher state while the matcher checks for registry mutations. Compact
thresholds use lazily compiled numeric magnitude/exponent indexes, shared across
numbering-system aliases. Re-register changed compact data through
`__addLocaleData` to invalidate those indexes. Serialized locale data stays
unchanged. Standard notation skips exponent-preview rounding because its exponent
is always zero.

## Compiled number patterns

The CLDR generator adds optional `numbers.patternPlans` (schema version 1) to
both JS locale data and Rust packs. It compiles standard, percent, currency,
accounting, and compact number templates. Each raw template selects six plan
IDs: unsigned, negative, positive, then their approximate variants. A plan is a flat array
`[primaryGroupSize, secondaryGroupSize, ...tokenIDs]`. Tokens and complete plans are
interned per locale, including identical numbering-system patterns.

```mermaid
flowchart LR
  CLDR[Resolved CLDR patterns] --> Compiler[Pattern compiler]
  Compiler --> Pool[Token pool + sign-plan IDs]
  Pool --> JS[JS locale module]
  Pool --> Pack[Rust locale pack]
  JS --> Render[Select plan and render parts]
  Pack --> Render
```

Runtime formatting selects an existing plan rather than splitting CLDR patterns,
inferring grouping, or rewriting signs. Currency labels and spacing remain dynamic.
Range collapse keeps negative endpoint signs and accounting pairs. TS caches
composed plans; Rust binds style plan IDs at construction and streams notation
into the number slot. The style plan supplies grouping.

The field is optional: TS lazily compiles missing raw templates into a WeakMap
cache; Rust caches its raw-template fallback per immutable locale record. Neither adapter changes the input
payload. Changed templates absent from generated metadata use the fallback, even
when the same locale object is registered again. Rust validates plan/token indices,
variant counts, token kinds, grouping intervals, and schema version on load.
Existing formatVersion 1 native readers can ignore the additional metadata.

ICU4J/ICU4C snapshots guard outputs independently for TS and Rust. Compatibility
tests compare generated and legacy packs, including signs, accounting, approximate
ranges, nonfinite values, custom grouping, and locale re-registration.

## Decimal normalization profile

BigDecimal strips
trailing zeros in eight-digit chunks, retaining the single-digit tail and unsafe
exponent fallback. NumberFormat benchmarks now distinguish host and polyfilled
PluralRules with `--polyfill-plurals`. ICU snapshots remain unchanged.

TS and Rust reuse positive exponent-preview rounding when final scaling stays
unchanged. Negative directed rounding and exponent rollover retain their final
pass. No data payload changes.

Shared TS BigDecimal arithmetic retains bounded small powers of ten and constructs
safe integer Numbers without string parsing. Fractional/unsafe Numbers preserve
the existing decimal-string path.

Decimal power lookup uses canonical Number exponent keys instead of serializing
Decimal objects. At most 649 common integer scales remain cached; other scales
compute without retention. Unscaled integer coefficients convert directly to
Number.

Fixed rounding skips candidate arithmetic for integers with rounding increment
one, retaining minimum fraction padding and the original rounding magnitude.
Other increments still round normally.

BigDecimal division by powers of ten skips precision padding and zero stripping
when exponent arithmetic stays safe. Default rounding increment `1` shares this
path; general divisors retain fixed division precision.

## Keep trailing zeros

`ToIntlMathematicalValue` returns a Decimal plus source digit/fraction counts.
Only decimal String primitives contribute counts. Coercion runs once with number
hint; Number/BigInt, radix strings, empty input and non-numeric input use zero
counts. Finite underflow retains source precision; overflow clears digit count.
Counts describe the source before percent or notation scaling.
Notation thresholds use the decimal mantissa's digit count and exponent to compute magnitude exactly.

The shared rounding primitives preserve source precision up to their existing
maxima; zero uses fraction width. `stripToMinimum` clears both counts before
rounding. Exponent previews use zero counts and can be reused only when source
counts are zero. Ranges retain both records when partitioning and comparing text.

Rust shares `MathematicalValue::from_input` and the digit engine from PluralRules.
NumberFormat's `format_value` / `format_range_values` families accept records;
existing decimal-text methods retain zero-count behavior for internal numeric
callers. The Hermes JSON boundary sends the original primitive kind with text.

`//conformance-tests/precision:all` independently checks TS/Rust count handling
and ICU4C/ICU4J rounding with explicit precision skeletons. ICU does not implement
the draft's automatic source-count inference. Public TS/Rust and Hermes source/
bytecode conformance cover strings, Number/BigInt, coercion, ranges and strip modes.

## Legacy constructor calls

TS and Hermes implement ECMA-402's optional ChainNumberFormat and
UnwrapNumberFormat behavior. A call without `new` creates a fresh formatter,
then checks the receiver with OrdinaryHasInstance, after option reads finish.
A matching receiver gets a non-writable, non-enumerable, non-configurable
`IntlLegacyConstructedSymbol` property holding the new formatter.

Only `format` and `resolvedOptions` unwrap unbranded receivers through an ordinary
property Get. Parts/range methods retain direct brand checks. Calling a branded
formatter adds the fallback property without replacing its original slots or bound
format function. Repeated legacy calls throw when redefining the fallback property.
A Proxy construction trap reads `newTarget.prototype` once before locale/options,
preserving unrelated subclass prototypes and the same-realm intrinsic fallback.
Foreign-realm intrinsic fallback remains a documented JavaScript limitation.
The Rust formatting backend is unchanged; Hermes owns JS receiver semantics.
