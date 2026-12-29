# @formatjs/unplugin

Universal build plugin for FormatJS AST transformations. Supports Vite, Webpack, Rollup, esbuild, Rspack, and Rsbuild with one codebase.

Replicates the functionality of `babel-plugin-formatjs` and `@formatjs/ts-transformer` using `oxc-parser` + `magic-string` for fast, compiler-agnostic builds.

## Installation

```bash
npm install @formatjs/unplugin --save-dev
```

## Usage

### Vite

```ts
// vite.config.ts
import {defineConfig} from 'vite'
import formatjs from '@formatjs/unplugin/vite'

export default defineConfig({
  plugins: [
    formatjs({
      idInterpolationPattern: '[sha512:contenthash:base64:6]',
      ast: true,
    }),
  ],
})
```

### Webpack

```js
// webpack.config.js
const formatjs = require('@formatjs/unplugin/webpack').default

module.exports = {
  plugins: [
    formatjs({
      idInterpolationPattern: '[sha512:contenthash:base64:6]',
      ast: true,
    }),
  ],
}
```

### Rollup

```js
// rollup.config.js
import formatjs from '@formatjs/unplugin/rollup'

export default {
  plugins: [
    formatjs({
      idInterpolationPattern: '[sha512:contenthash:base64:6]',
      ast: true,
    }),
  ],
}
```

### esbuild

```js
import esbuild from 'esbuild'
import formatjs from '@formatjs/unplugin/esbuild'

esbuild.build({
  plugins: [
    formatjs({
      idInterpolationPattern: '[sha512:contenthash:base64:6]',
      ast: true,
    }),
  ],
})
```

### Rspack

```js
// rspack.config.js
const formatjs = require('@formatjs/unplugin/rspack').default

module.exports = {
  plugins: [
    formatjs({
      idInterpolationPattern: '[sha512:contenthash:base64:6]',
      ast: true,
    }),
  ],
}
```

### Rsbuild

```ts
// rsbuild.config.ts
import {defineConfig} from '@rsbuild/core'
import formatjs from '@formatjs/unplugin/rsbuild'

export default defineConfig({
  plugins: [
    formatjs({
      idInterpolationPattern: '[sha512:contenthash:base64:6]',
      ast: true,
    }),
  ],
})
```

## Static message values

Message fields can reference local `const` strings, including aliases, templates,
string concatenations, and constant conditionals. OXC performs native scope analysis and static evaluation through
`@formatjs/cli-lib`. Constants must be initialized before the reference. Lexical scope
and shadowing are respected for JSX and message descriptors.

```tsx
function Greeting() {
  const greeting = 'Hello'
  return <FormattedMessage defaultMessage={greeting} />
}
```

Imported values, mutable bindings, destructured bindings, and runtime expressions
remain unresolved. Keep those message fields inline when they need generated IDs
or precompiled ASTs.

Native expression evaluation supports macOS arm64, Linux x64/arm64 (glibc and
musl), and Windows x64.

## Options

| Option                     | Type         | Default                         | Description                                                |
| -------------------------- | ------------ | ------------------------------- | ---------------------------------------------------------- |
| `idInterpolationPattern`   | `string`     | `[sha512:contenthash:base64:6]` | Pattern for generating message IDs                         |
| `overrideIdFn`             | `function`   | —                               | Custom function to generate message IDs                    |
| `removeDefaultMessage`     | `boolean`    | `false`                         | Remove `defaultMessage` from output                        |
| `additionalComponentNames` | `string[]`   | `[]`                            | Extra JSX component names to process                       |
| `additionalFunctionNames`  | `string[]`   | `[]`                            | Extra function names to process                            |
| `ast`                      | `boolean`    | `false`                         | Pre-parse `defaultMessage` into AST                        |
| `preserveWhitespace`       | `boolean`    | `false`                         | Keep original whitespace in messages                       |
| `flatten`                  | `boolean`    | `false`                         | Hoist selectors and flatten sentences before ID generation |
| `filter`                   | `HookFilter` | JS/TS outside `node_modules`    | Filter modules before transformation                       |
| `sourceMap`                | `boolean`    | `true`                          | Generate source maps for transformed files                 |

### Transform Hook Filters

`filter` is forwarded to unplugin's `transform.filter` hook. Passing a custom filter replaces the default module policy, which matches JavaScript and TypeScript module IDs outside `node_modules`.

```ts
import formatjs from '@formatjs/unplugin/vite'

formatjs({
  filter: {
    id: /^(?!.*\/node_modules\/).*\.tsx?$|\/node_modules\/@my-org\/learning-block\/.*\.tsx?$/,
    code: /FormattedMessage|defineMessages?|formatMessage|defaultMessage/,
  },
})
```

## Migrating from v1 to v2

`flatten` now defaults to `false` to match `formatjs extract`, `babel-plugin-formatjs`, and `@formatjs/ts-transformer`. If you extract messages with `formatjs extract --flatten`, pass `flatten: true` explicitly:

```ts
formatjs({flatten: true})
```

## Migrating from v2 to v3

JSX attributes now decode only the entities that JSX compilers decode, instead of
all HTML5 entities. For example, `&amp;` and `&nbsp;` are still decoded, but the
HTML5-only `&check;` is kept as written, and `&lang;` and `&rang;` decode to the
characters JSX uses (U+2329 and U+232A). The generated IDs of messages with these
entities change.

Upgrade `@formatjs/cli` at the same time, then extract your messages again and
update the IDs in your translation catalogs.
