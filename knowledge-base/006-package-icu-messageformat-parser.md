# @formatjs/icu-messageformat-parser

## Purpose

Hand-written recursive descent parser for ICU MessageFormat syntax. Core parsing engine used by `intl-messageformat`, all framework integrations, and all build tools.

Rust cursor advancement and string searches use UTF-8 byte offsets. Captured
locations retain character offsets. Quoted argument styles and Unicode argument
names must preserve this distinction, including unterminated quoted styles.

## Design Decisions

### Hand-Written Parser (Not PEG/Yacc)

Chosen for performance — 6-10x faster than the previous PEG-based `intl-messageformat-parser`. The parser is a single-pass recursive descent parser with lookahead.

### Identifier Compatibility

Probe Unicode property escapes once at module initialization. Engines without
working `White_Space` / `Pattern_Syntax` matching use an equivalent generated
Unicode range regex. Both paths reuse `lastIndex`; parsing adds no feature checks.
The generator uses `White_Space`, not `Pattern_White_Space`, for identifiers.

### MicrosoftAjax Compatibility

Match parser tokens with `slice()` at the current offset. MicrosoftAjax replaces
`String.prototype.startsWith` with a version that ignores the position argument,
which breaks rich-text tags and ICU arguments. Avoid position-dependent
`startsWith()` calls, regardless of script load order.

### AST Node Types

- `LiteralElement` — Plain text
- Optional `rawValue` strings preserve original ICU spelling when parsing with
  `captureEscapes` (`capture_escapes` in Rust). Runtimes continue formatting decoded
  `value`, with no new AST node kind.
- `ArgumentElement` — `{var}`
- `NumberElement` — `{var, number, ::skeleton}`
- `DateElement` / `TimeElement` — `{var, date/time, ::skeleton}`
- `PluralElement` / `SelectElement` — `{var, plural/select, ...}`
- `SelectOrdinalElement` — `{var, selectordinal, ...}`
- `PoundElement` — `#` placeholder in plural clauses
- `TagElement` — XML-like tags `<b>text</b>`

### Multiple Entry Points

- `index.ts` — Full parser with all features
- `no-parser.ts` — AST types, guards, and structural comparison with a throwing `parse` stub. Alias the package root to `@formatjs/icu-messageformat-parser/no-parser.js` after precompiling messages and defaults; AST input alone does not remove the parser dependency.
- `printer.ts` — AST back to ICU MessageFormat string
- `manipulator.ts` — AST transforms: `hoistSelectors` (flatten nested selects), `isStructurallySame`

### Escape preservation

Build tools enable escape capture before flattening. Literals store decoded
`value` and original ICU source in `rawValue` (`raw_value` in Rust).
Both implementations serialize the optional field as `rawValue`. Default parsing
omits it, preserving compact runtime ASTs and existing JSON consumers.

Printers validate raw spelling against the current decoded value and destination
context before reuse. Stale spelling or text that would become syntax falls back
to canonical escaping. EOF-terminated quotes close before inserted syntax.
Uncaptured literals also escape apostrophes exactly once.
Capture preserves escape spellings, not whole-message whitespace or selector
ordering. The Python binding exposes the same Rust option as `capture_escapes`.

Selector hoisting tracks the original plural owner of `#`, including through
rich-text tags. Moving a zero-offset pound under another selector emits an
explicit number argument. Nested selectors keep their own pounds. Nonzero
offset pounds retain their plural scope, so flattening can leave some selectors
inside sentence fragments rather than change the number being printed.
Option maps and their deep copies preserve legal keys such as `__proto__`.
Oracle tests include negative and fractional counts; rich-text tests also check
object output, input immutability, and repeated flattening.

### Skeleton Integration

Delegates number/datetime skeleton parsing to `@formatjs/icu-skeleton-parser`. Skeletons are the `::` syntax in ICU MessageFormat (e.g., `{amount, number, ::currency/USD}`).

Number skeletons preserve core identifiers after `unit/`, including hyphenated
names such as `fluid-ounce` and `kilometer-per-hour`. Only `measure-unit/` strips
the legacy type prefix, such as `volume-` in `volume-fluid-ounce`. TypeScript and
Rust share this distinction; ICU4J/ICU4C check the corresponding formatted outputs.

Date skeleton `j` resolution prefers an explicit locale `hourCycle`, then `getHourCycles()`, then the legacy `hourCycles` property. Generated CLDR time data remains the fallback when neither API supplies a cycle. Both parsers prefer language-region entries over region defaults and use only the hour symbol from CLDR patterns. Without a `locale` option (precompiled ASTs), `j` parses to an hour with no `hourCycle`, so `Intl` picks the cycle when the message is formatted.

### Rust Mirror + WASM

A parallel Rust implementation exists in `crates/icu_messageformat_parser/`
that is 2.3-3.5x faster on the checked-in parser benchmark. Both the
TypeScript and Rust parsers short-circuit plain top-level messages without ICU
syntax; the Rust fast path applies when location capture is disabled.

## Generated Data

- `regex.generated.ts` — Unicode space separator patterns
- `time-data.generated.ts` — CLDR time data for skeleton parsing

## Dependencies

`@formatjs/ecma402-abstract`, `@formatjs/icu-skeleton-parser`

## Test Strategy

- Vitest unit tests with real-world message samples
- Escape conformance uses pinned ICU4J 78.1 fixtures, independently checked by
  ICU4C 78.1. TypeScript and Rust compare decoded AST and printed-message output
  with capture enabled and disabled; ICU4J also formats both printers' output.
  The corpus covers apostrophe runs, quoted braces, EOF quotes, plural `#`,
  offsets, ordinals, nested selectors, Unicode, and malformed patterns. It includes
  regressions from upstream [MessagePatternUtilTest](https://github.com/unicode-org/icu/blob/release-78.1/icu4j/main/core/src/test/java/com/ibm/icu/dev/test/format/MessagePatternUtilTest.java),
  [MessageRegressionTest](https://github.com/unicode-org/icu/blob/release-78.1/icu4j/main/core/src/test/java/com/ibm/icu/dev/test/format/MessageRegressionTest.java),
  and [tmsgfmt.cpp](https://github.com/unicode-org/icu/blob/release-78.1/icu4c/source/test/intltest/tmsgfmt.cpp).
  Rich-text tag quoting is a FormatJS extension, covered by local tests rather
  than ICU comparisons.
- Integration tests comparing TypeScript and Rust parser output, including locale-default hour cycles and `u-hc` overrides. Checked-in expectations are verified by both the TypeScript generation diff tests and the Rust integration runner.
- The same fixture corpus runs under `withIdentifierFallbackForTesting` from
  `parser.ts`. This internal synchronous harness restores the previous matcher
  in `finally` and is not exported by the public package entry point.
- `//packages/intl:no_parser_bundle_test` bundles published packages with the alias, checks parser exclusion, and exercises AST formatting and string rejection.

Run `bazel run //packages/icu-messageformat-parser/benchmark:benchmark` for native
matching, or append `-- --fallback` to measure engines without property escapes.
