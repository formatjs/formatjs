# Script Conventions

## CLI Script Pattern

All TypeScript CLI scripts in `tools/` and `packages/*/scripts/` follow a consistent pattern:

## Bazel Package Boundary

`packages/*/scripts/` should be its own Bazel package with a local `BUILD.bazel`.
Keep build-time parsers, generators, and their tests in that package instead of
adding script sources or parser tests to the parent package runtime/test target.

For example, `packages/intl-collator/scripts:parsers` owns the UCA and LDML
parser sources, and `packages/intl-collator/scripts:parsers_test` owns their
unit tests. The parent `//packages/intl-collator:intl-collator_test` target
should cover runtime package behavior and should not depend on script parser
sources just to make parser tests pass.

When a script parses XML, use a real XML parser such as `fast-xml-parser` as a
build-time/dev dependency. Do not parse XML with tag/attribute regexes. Regexes
that remain for non-XML grammars should be hoisted to module-level constants so
hot parser paths do not recreate them.

### 1. Typed Args Interface

Define an `Args` interface with typed fields for all CLI arguments:

```typescript
interface Args {
  out: string
  format?: string
  external?: string[] // --flag that can repeat
}
```

### 2. Main Function

Extract logic into a `main(args: Args)` function:

```typescript
function main(args: Args) {
  const {out, format} = args
  // ...
}
```

Use `async function main(args: Args)` if the script uses `await`.

### 3. Entry Point Guard

Use `import.meta.filename` to guard the entry point, and parse flags with
Node's built-in `parseArgs`:

```typescript
import {parseArgs} from 'node:util'

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      out: {type: 'string'},
      format: {type: 'string'},
      external: {type: 'string', multiple: true},
    },
  })
  main(values as Args)
}
```

`parseArgs` reads `process.argv.slice(2)` and is strict by default:

- Declare every flag that a `BUILD.bazel` or `.bzl` caller passes. Unknown flags
  and undeclared positionals throw.
- Use `type: 'boolean'` for flags without a value.
- Set `allowPositionals: true` and read `positionals` for positional arguments.
- String values are never coerced; convert numbers with `Number(...)`.
- `values as Args` does not check that required flags are present. Validate them
  in `main`.

### 4. Array Arguments

For CLI flags that can repeat (e.g., `--external foo --external bar`), set `multiple: true`, which always yields a `string[]`:

```typescript
const externals = args.external ?? []
```

### Example

See `tools/generate-supported-locales.ts` for the canonical minimal example, or `tools/rolldown-bundle.ts` for a more complex one.
