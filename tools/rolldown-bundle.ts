/**
 * Rolldown bundler script for Bazel.
 * Replaces esbuild for JS bundling with #packages/* workspace resolution.
 *
 * Usage: rolldown-bundle --input <entry.ts> --output <out.js> --format esm
 *        [--external pkg1 --external pkg2] [--target es2020]
 *        [--globalName Name] [--platform browser|node] [--entryFileNames name]
 *        [--globals '{"pkg":"Global"}'] [--jsx classic]
 */
import {rolldown} from 'rolldown'
import {dts} from 'rolldown-plugin-dts'
import path from 'node:path'
import {mkdtempSync, rmSync, writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {parseArgs} from 'node:util'

interface Args {
  input: string
  output?: string
  outDir?: string
  format?: string
  external?: string[]
  externalPaths?: string
  target?: string
  globalName?: string
  globals?: string
  jsx?: string
  platform?: string
  entryFileNames?: string
  define?: string[]
  dts?: boolean
}

function getWorkspaceRoot(): string {
  if (process.env.BUILD_WORKSPACE_DIRECTORY)
    return process.env.BUILD_WORKSPACE_DIRECTORY
  if (process.env.JS_BINARY__EXECROOT && process.env.BAZEL_BINDIR)
    return path.join(process.env.JS_BINARY__EXECROOT, process.env.BAZEL_BINDIR)
  if (process.env.JS_BINARY__RUNFILES && process.env.JS_BINARY__WORKSPACE)
    return path.join(
      process.env.JS_BINARY__RUNFILES,
      process.env.JS_BINARY__WORKSPACE
    )
  return process.cwd()
}

async function main(args: Args) {
  const {input, output, outDir, globalName, platform} = args
  const format: 'es' | 'cjs' | 'iife' =
    args.format === 'esm'
      ? 'es'
      : (args.format as 'es' | 'cjs' | 'iife') || 'es'
  const externals: string[] = args.external ?? []
  const externalPaths: Record<string, string> = JSON.parse(
    args.externalPaths || '{}'
  )
  // iife only: global variable to read each external from, e.g. react -> React
  const globals: Record<string, string> = JSON.parse(args.globals || '{}')
  const target: string = args.target || 'es2020'
  const defines: string[] = args.define ?? []

  if (!input || (!output && !outDir)) {
    throw new Error(
      'Usage: rolldown-bundle --input <entry> --output <out>|--outDir <dir> [--format esm] [--external pkg]'
    )
  }

  const workspaceRoot = getWorkspaceRoot()
  const sourcemapPathTransform = args.dts
    ? (source: string, sourcemapPath: string): string => {
        // Keep embedded sources inside the package when npm_package moves the bundle.
        const absolute = path.resolve(path.dirname(sourcemapPath), source)
        const binPrefix = process.env.BAZEL_BINDIR
          ? `${path.sep}${path.normalize(process.env.BAZEL_BINDIR)}${path.sep}`
          : undefined
        const relative = (
          binPrefix && absolute.includes(binPrefix)
            ? absolute.slice(absolute.lastIndexOf(binPrefix) + binPrefix.length)
            : path.relative(workspaceRoot, absolute)
        )
          .split(path.sep)
          .join('/')
        const dependency = relative.lastIndexOf('node_modules/')
        const logical = dependency >= 0 ? relative.slice(dependency) : relative
        if (logical.split('/').includes('..')) {
          throw new Error(`Sourcemap source outside workspace: ${source}`)
        }
        return `sources/${logical}`
      }
    : undefined

  // Parse --define key=value pairs
  const defineMap: Record<string, string> = {}
  for (const d of defines) {
    const eq = d.indexOf('=')
    if (eq > 0) defineMap[d.slice(0, eq)] = d.slice(eq + 1)
  }

  // Convert externals to regex patterns that match subpath imports.
  // For @types/* deps, also externalize the corresponding module specifier
  // (e.g. @types/estree-jsx -> estree-jsx, @types/babel__core -> @babel/core)
  // so rolldown-plugin-dts does not bundle augmented ambient type packages.
  const expandedExternals = new Set<string>(externals)
  for (const ext of externals) {
    if (ext.startsWith('@types/')) {
      const typedPkg = ext.slice('@types/'.length)
      const runtimeSpec = typedPkg.includes('__')
        ? `@${typedPkg.replace('__', '/')}`
        : typedPkg
      expandedExternals.add(runtimeSpec)
    }
  }
  const externalPatterns: Array<string | RegExp> = [...expandedExternals].map(
    ext => {
      const escaped = ext.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
      return new RegExp(`^${escaped}(\\/.*)?$`)
    }
  )

  for (const [specifier, destination] of Object.entries(externalPaths)) {
    if (typeof destination !== 'string')
      throw new TypeError('External paths must map to strings')
    externalPatterns.push(specifier)
  }

  const directory = mkdtempSync(path.join(tmpdir(), 'formatjs-rolldown-'))
  try {
    // Write a temp tsconfig so the oxc resolver can resolve #packages/* paths
    // with proper TypeScript extension mapping (.js -> .ts/.tsx)
    const tsconfigPath = path.join(directory, 'tsconfig.json')
    writeFileSync(
      tsconfigPath,
      JSON.stringify({
        compilerOptions: {
          baseUrl: workspaceRoot,
          paths: {
            '#packages/*': ['packages/*'],
          },
          ...(args.dts ? {isolatedDeclarations: true} : {}),
        },
      })
    )

    const bundle = await rolldown({
      input,
      external: externalPatterns,
      plugins: args.dts ? dts({tsconfig: tsconfigPath, generator: 'oxc'}) : [],
      platform:
        platform === 'node'
          ? 'node'
          : platform === 'browser'
            ? 'browser'
            : 'neutral',
      transform: {
        define: Object.keys(defineMap).length > 0 ? defineMap : undefined,
        // The automatic runtime imports react/jsx-runtime, which has no global
        // to read from in a script tag. Classic compiles to React.createElement.
        jsx: args.jsx === 'classic' ? 'react' : undefined,
      },
      resolve: {
        tsconfigFilename: tsconfigPath,
      },
    })

    // Polyfill CJS globals (__filename, __dirname) when bundling for Node.js ESM.
    // Required when bundled dependencies (e.g., TypeScript compiler) use these globals.
    const banner =
      platform === 'node' && format !== 'cjs'
        ? 'import{fileURLToPath as _furl}from"node:url";import{dirname as _dname}from"node:path";const __filename=_furl(import.meta.url);const __dirname=_dname(__filename);'
        : undefined

    if (outDir) {
      await bundle.write({
        dir: outDir,
        format,
        paths: externalPaths,
        sourcemap: true,
        sourcemapPathTransform,
        name: globalName,
        globals,
        target,
        banner,
        entryFileNames: args.entryFileNames,
      })
    } else if (output) {
      if (args.dts) {
        // dts plugin generates multiple chunks, requiring dir mode
        const dir = path.dirname(output)
        await bundle.write({
          dir: dir || '.',
          format,
          paths: externalPaths,
          sourcemap: true,
          sourcemapPathTransform,
          name: globalName,
          globals,
          target,
          banner,
        })
      } else {
        await bundle.write({
          file: output,
          format,
          paths: externalPaths,
          sourcemap: true,
          name: globalName,
          globals,
          target,
          banner,
        })
      }
    }
  } finally {
    rmSync(directory, {recursive: true, force: true})
  }
}

if (import.meta.filename === process.argv[1]) {
  const {values} = parseArgs({
    options: {
      input: {type: 'string'},
      output: {type: 'string'},
      outDir: {type: 'string'},
      format: {type: 'string'},
      external: {type: 'string', multiple: true},
      externalPaths: {type: 'string'},
      target: {type: 'string'},
      globalName: {type: 'string'},
      globals: {type: 'string'},
      jsx: {type: 'string'},
      platform: {type: 'string'},
      entryFileNames: {type: 'string'},
      define: {type: 'string', multiple: true},
      dts: {type: 'boolean'},
    },
  })
  main(values as Args)
}
