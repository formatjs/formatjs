# Headless editor and visual tests

`packages/editor/index.ts` exposes `useMessageEditor` and a render-prop `Editor`.
The core owns selection, scoped partial/exact general search, conjunctive
whitespace-token description search, and ICU parse
results. Message data is controlled;
consumers apply `onMessageChange` and own persistence, providers, markup, and styles.
`Message` exposes the full AST or parse error through a render function.

```mermaid
flowchart LR
  Catalog[Consumer catalog] --> Core[Headless editor]
  Core --> View[Consumer design system]
  View --> Change[onMessageChange]
  Change --> Catalog
  Core --> Parser[ICU parser]
```

`demo/demo.tsx` is a separate StyleX consumer with localized, labeled native controls.
`design-system/` owns theme tokens and reusable controls. Vite compiles StyleX
through `@stylexjs/unplugin` before the React plugin. Visual tests cover editing,
invalid ICU with keyboard focus, and a narrow RTL layout.
Reusable workflow behavior also includes guarded grid/list preference persistence,
all-selected/any-missing status helpers (undefined values remain missing), parser-backed structural-preview
eligibility, width-aware autosizing textarea bounds, renderable locale labels, and opt-in exact
copy controls for catalog and location metadata. Product design systems remain
adapters at these seams; fetching, debounce/cancellation, locale naming policy, and
storage/persistence backends remain consumer-owned.
General text scope is source, translation, or both. Exact mode compares the entire
selected text field case-insensitively. Partial mode also searches IDs and
consumer-supplied metadata; exact mode accepts complete metadata values plus long
ID fragments so generated suffixes remain discoverable without broadening short
text queries. Descriptions are searched only through their independent field. The
public pure matchers let server-backed consumers apply identical rules to a full
catalog and limit translation values to visible locales.
The core imports neither this view nor React Intl. Material UI and React 17 are
removed. `//packages/editor:unit_test` checks controlled updates, navigation,
invalid ICU, empty catalogs, and custom rendering without providers.

`//packages/editor/vrt:visual_test` exercises the example on React 19 with root
npm dependencies and current workspace React Intl/parser sources. There is no
separate npm workspace or lockfile. The root lock and `:playwright` version match the
Chromium archive in `MODULE.bazel`. Bazel workspace npm links supply current package builds; no published formatter
versions are duplicated in the VRT setup.

E2E, component interactions, and VRT use `:browser`, with Chromium 160.0.8195.19
pinned in `MODULE.bazel` for Playwright 1.66.0. Node comes from the versioned
`20260921` Linux amd64 preset; libraries and fonts use `noble_20260901`.
No host browser cache, FFmpeg download, apt setup, or container image is needed.
When running VM targets locally, the upstream worker supervisor verifies
its pinned actiond binary and KVM/vsock access, starts a private VM, supplies the
Bazel execution flags, and tears down owned processes afterward. Rules attach the
worker hash only to browser actions, preserving TypeScript/Vite cache keys. See
[browser setup](../packages/editor/vrt/README.md) for individual tests and updates.
The custom `server.ts` adapter serves built assets; `shell.tsx` owns the IntlProvider.
CI runs the standard VRT comparison with `matching.ts`; it captures screenshots
without applying them to source baselines. A separate capture/update validation
pass is not needed.

Run `.update` only for intentional visual changes, review the PNGs, then run
comparison. See `packages/editor/vrt/README.md` for exact commands.

VRT TypeScript settings come from `tools/tsconfig.bzl`; Bazel declares the source
inputs. Bazel generates a runtime-only `package.json` containing `{"type":"module"}`
so Node loads compiled specs, server code, and matching policy as ESM. It declares no dependencies.

`useTranslationEditor` composes `useMessageEditor` for multi-locale workflows.
Draft state and in-flight save guards use `[message ID, locale]` keys inside a
store owned by the active project. Every project change, including a controlled
change or return to an earlier project, creates a fresh store. Old save
completions and retained handlers cannot update it; pending requests still settle
for their callers. Completion
updates the submitted key and baseline, preserving newer edits and other selections.
Controlled catalog updates refresh clean drafts without overwriting dirty text.
Locale fallback and clamped pagination handle asynchronously changing inputs.
`validation.ts` compares recursive ICU contracts per branch; additional plural
categories inherit `other`, rather than multiplying a global placeholder count.

`core.tsx` owns the original headless API; `index.tsx` exports it alongside the
workflow and validation APIs. `demo/demo.tsx` shares an optional StyleX `EditorView`
with `demo/workflow-demo.tsx`. Workflow state has no dependency on either UI module.
VRT's `?workflow=1` fixture exercises controlled persistence, filters, saved-state
feedback, and desktop/narrow RTL screenshots. Existing demo baselines remain in
place to catch regressions in the shared view.

Gazelle maintains source and dependency lists in the headless, demo, and VRT
Bazel packages. The demo is a separate internal library. VRT maps generated
library and test rules to local `vrt_library` / `vrt_test` wrappers that preserve
raw sources for the bundle build, typecheck them, and emit JavaScript for the
server, matching policy, and specs. Vite runs only in the sandboxed `:bundle`
action; browser tests consume its static output.
No editor package disables Gazelle.

`@formatjs/editor` participates in the pnpm workspace, Bazel distribution
registry, and Release Please npm publishing. Its public `index.ts` bundles
headless APIs and declarations; React 19 is a peer dependency. Demo and VRT
packages are development-only and are excluded from the npm artifact.

The headless editor's initial release is `1.2.0`, configured with
`initial-version`. Until that release lands, its Release Please manifest entry
is `0.0.0` (unreleased). The manifest records released versions, not the next
target: setting it to `1.2.0` makes Release Please send the nonexistent
`@formatjs/editor@1.2.0` tag to GitHub's release-notes API as `previous_tag`.
Release Please updates the manifest after the release PR lands.

## Browser interaction tests

Write native Playwright `*.spec.ts` files in `packages/editor/vrt/`. The
runner supplies `baseURL`, so specs can use `page.goto('/')`,
accessible locators, clicks, and web-first assertions. Component VRT captures come from `.visual.tsx`; E2E VRT uses native
`toHaveScreenshot()` specs. All targets use the built application. E2E, component tests, and VRT use the same declared Linux runtime in actiond; provisioning is documented in the browser setup guide.

```sh
bazel test //packages/editor/vrt:local_browser_tests
```

E2E covers editing, search, selection, copy/clear, ICU error recovery, locale
drafts, and saving. It uses checksum-pinned Chromium and declared fixtures in a native Bazel test action on isolated Linux. Bazel retries and repeated runs launch Chromium again. See [browser setup](../packages/editor/vrt/README.md).
CI explicitly selects `e2e_test`, `component_test`, `visual_test`, and
`e2e_visual_test`. Failures retain
JUnit, screenshots, and Playwright traces in undeclared test outputs.

## Component browser tests

`component_test` runs Playwright 1.64 native `mount()` specs for the real editor. The typed
`editor.visual.tsx` uses the existing provider shell and demo; `gallery.tsx` owns
mount/update/unmount. The tests check provider updates without losing a draft,
clear, ICU validation, and isolation between mounts.

`component_browser_test` consumes the built gallery and compiled component specs.
E2E uses a compiled custom server adapter serving the same built app. The runtime
selects compiled `*.browser.spec.js` separately from E2E `*.spec.js` and generated
VRT captures. CI runs all four browser targets through the
`Editor browser tests` workflow. Component baselines belong to `visual_test`;
E2E baselines belong to `e2e_visual_test`.

The default export of `editor.visual.tsx` is a `ComponentVisualModule`: it declares
renderable cases, browser-side capture hooks, and VRT options. The gallery registers
that module with `installVisualGallery`. The shared runtime generates all twelve component
screenshot tests. `editor.visual.spec.ts` separately captures the served page
after navigation, invalid input, recovery, and saving through native Playwright
interactions. It uses `visual_test` from `@rules_web_e2e//vrt:defs.bzl` and owns
`__e2e_screenshots__/`, so its `.update` cannot remove component baselines. Interaction tests stay
in `editor.browser.spec.tsx`, and the existing PNG names remain explicit in the
visual declarations.

## Built browser input interface

The rules' `browser_shell` describes `:bundle` plus `gallery.html`.
`component_test` and `visual_test` consume that shell. `e2e_test` and
`e2e_visual_test` consume
`:editor_server`, whose compiled adapter serves the built assets. The shared
`:playwright` target groups client packages and browser pin. `:vrt_matching`
sets screenshot comparison independently from the visual modules' render options.

The build action owns Vite and StyleX configuration, uses declared workspace
package links, disables dotenv discovery, and depends on strict typechecks.
The browser runtime never transpiles source or starts a bundler. See
`packages/editor/vrt/README.md` for commands and migration details.

`rules_web_e2e` 3.9.0 executes caller packages unchanged. The compiled graph owns
all dependencies and ESM markers; the runtime does not repair npm links or rewrite
executables. The explicit Playwright runtime references the same root packages as
the specs. Browser actions request the worker's glibc 2.39 and Bash.

Bazel's native test-launcher utilities are built from pinned sources with hermetic
LLVM and musl by rules_web_e2e; they require no Ubuntu test-tools package bundle.

## Browser execution modes

`rules_web_e2e` 3.9.0 supplies VM, local Linux namespace, host interaction, and
aggregate Playwright UI execution. Chromium 160.0.8195.19 and Playwright
1.66.0 remain pinned. `browser_tests` groups the existing actiond E2E/component/VRT
lane; `local_browser_tests` reuses those inputs with `execution = "local"`.
The latter needs Linux x64 user/mount/PID/network namespaces, not KVM. Both compare
the committed PNGs; baseline updates remain VM-owned.

`host_browser_tests` groups `e2e_tests` and host component interactions. Provision
Chromium with `:install_browsers` and an absolute `PLAYWRIGHT_BROWSERS_PATH`.
Host targets explicitly allow local network/process execution, disable Bazel
sandboxing, and disable caching for the externally installed browser.

`e2e_ui` consumes the same explicit `e2e_tests` suite and a compiled `ui.config.ts`.
Declared Node/Playwright run emitted specs; declared `http-server` serves the built
assets on loopback port 4173. No development bundler runs. Component and visual
suites are excluded because upstream UI supports managed E2E suites only.
Rebuild/relaunch after source edits; `--list` checks aggregate discovery.

`local_browser_tests` (`local_e2e_test`, `local_component_test`,
`local_visual_test`, and `local_e2e_visual_test`) are non-manual so BuildBuddy
`Test all targets` runs Linux namespace browser and VRT tests on every PR with
BuildBuddy remote caching. `actiond` (`browser_tests`, which requires `glibc2.39`
and `actiond-worker-sha256` workers) and host (`host_browser_tests`,
`install_browsers`, `e2e_ui`) targets carry `manual` tags. The GitHub Actions
browser workflow covers macOS host interactions and UI discovery.
See the browser README for commands and prerequisites.

## Projects and sources

`ProjectsFixture` in `editor.visual.tsx` composes `useTranslationEditor`,
`TranslationEditorView`, and `MessageContext`. It binds controlled projects to
independent message sets, maps visible IDs back to source metadata for row
badges, and resolves repository/revision links with `resolveSourceLocationHref`.
Four captures cover desktop metadata, source filtering, a switched project, and
narrow RTL. Browser interactions verify filter reset and unsaved-draft blocking.

The Linux namespace CI job preloads libcap 2.27 from kernel.org into a Bazel
`--distdir`. Its BCR mirrors can time out or return empty files; Bazel still
checks the registry's pinned integrity before using the upstream archive.
