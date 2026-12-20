# Editor browser tests

The editor uses the monorepo's React 19, workspace React Intl/parser packages,
and root npm lockfile. Its Bazel build typechecks and compiles specs, then
builds the gallery with Vite/StyleX before any browser test starts.

## Isolated browser tests

E2E, component interactions, E2E VRT, and component VRT all run in actiond Linux amd64 actions using
`@web_browser//:browser`. The versioned `20260921` preset pins Chromium, Node,
libraries, and fonts together. No host browser cache or apt-installed
libraries are needed. Fixture servers and browsers share action-local loopback
networking; external services must be replaced with declared fixtures.

E2E and component targets are native Bazel tests: failures return nonzero, reports
use standard test outputs, and retries, `--runs_per_test`, and
`--nocache_test_results` launch Chromium again. Bazel’s wrapper uses actiond’s
pinned static Bash plus declared, checksum-pinned utilities. VRT comparison and
capture remain artifact-producing build actions.

Upgrades align Playwright npm packages, the `:playwright` version, and the Chromium
archive in `MODULE.bazel`. Playwright 1.66.0 uses Chromium 160.0.8195.19; the runner
checks the actual browser version. Re-run CI and review intentional screenshot changes.

For VM execution or intentional baseline updates on Linux x64 with writable
`/dev/kvm` and `/dev/vhost-vsock`, materialize the launcher once, then invoke it
outside `bazel run`:

```sh
mkdir -p .web-e2e
bazel run --script_path="$PWD/.web-e2e/run" @rules_web_e2e//worker:runner
.web-e2e/run doctor
.web-e2e/run test //packages/editor/vrt:browser_tests
.web-e2e/run test //packages/editor/vrt:component_test
.web-e2e/run run //packages/editor/vrt:visual_test.update
.web-e2e/run run //packages/editor/vrt:e2e_visual_test.update
```

The upstream supervisor verifies the pinned actiond worker and device access,
starts a private 6 GiB VM, supplies the remote-execution configuration, and stops
the worker when the tests finish. `visual_test` and `e2e_visual_test` compare
committed baselines without updating them. Worker hashes separate browser results
across worker/kernel changes without changing cache keys for TypeScript and Vite
prerequisites.

Regenerate the launcher after dependency upgrades. Each invocation owns a fresh
worker and VM state. Local logs remain in `.web-e2e/logs/`. `doctor` checks
prerequisites; a test run validates VM execution. The supervisor does not change
host permissions. This preset requires Linux x64; macOS developers need a Linux
runner. There is no host-browser fallback. `.update` applies only successful
captures; review intentional pixel changes.

## Test coverage

CI explicitly runs all four public test rules:

| Target            | Rule                     | Coverage                                                                                   |
| ----------------- | ------------------------ | ------------------------------------------------------------------------------------------ |
| `e2e_test`        | `web_e2e_test`           | Clicks, search, copy/clear, locale drafts, saving, clipboard and ICU recovery              |
| `component_test`  | `component_browser_test` | Mount/update/unmount, provider changes, isolation, keyboard focus and narrow RTL           |
| `visual_test`     | `component_visual_test`  | Twelve gallery captures, including projects/sources, tools, editing, errors and narrow RTL |
| `e2e_visual_test` | `visual_test`            | Four screenshots after page navigation, invalid input, recovery and saving                 |

Project/source cases use the public workflow and view with the existing StyleX
adapter plus native project/source controls. They cover both source badges,
metadata copy controls, repository links, source filtering, project changes that
reset filters, and a 390px RTL layout. Component interactions also verify that
unsaved drafts block a project change until reset.

Component VRT owns `__screenshots__/`; E2E VRT owns `__e2e_screenshots__/`.
The initial E2E references match the existing component states. Each suite updates
only its own directory. E2E screenshot specs use native Playwright interactions
against the served app, independently of gallery capture hooks.

## Host interaction tests and Playwright UI

macOS and Linux developers can run E2E/component tests with matching host Chromium.
Install through the declared Playwright CLI, then use the same browser directory:

```sh
export PLAYWRIGHT_BROWSERS_PATH="$PWD/.web-e2e/browsers"
bazel run //packages/editor/vrt:install_browsers
bazel test //packages/editor/vrt:host_browser_tests
bazel run //packages/editor/vrt:e2e_ui
# Discovery without opening UI:
bazel run //packages/editor/vrt:e2e_ui -- --list
# Serve UI for port forwarding from a headless Linux machine:
bazel run //packages/editor/vrt:e2e_ui -- --ui-host=127.0.0.1 --ui-port=8080
```

Linux host mode also needs Chromium's OS libraries. Host targets explicitly run
locally without Bazel sandboxing and disable result caching because the browser
installation is an external input. Host runs do not compare VRT baselines.

`e2e_ui` aggregates the same explicit `e2e_tests` suite used by host CI. It runs
compiled specs with declared Playwright/Node and a static fixture server on
`127.0.0.1:4173`; that port must be free. Component/visual suites have different
runtime contracts and stay outside the aggregate UI. Rebuild/relaunch after
TypeScript edits. UI artifacts land in `test-results/`.

## Local Linux isolation

Linux x64 can run the pinned browser without KVM using unprivileged user, mount,
PID, and network namespaces:

```sh
bazel test //packages/editor/vrt:local_browser_tests
bazel test //packages/editor/vrt:local_e2e_test --test_arg=--grep=translation
```

These targets use `execution = "local"` and the same built fixtures, matching
policy, and committed PNGs as VM tests. Bubblewrap keeps networking on loopback
and Chromium's sandbox enabled. Namespace restrictions must permit the launcher;
there is no host fallback. CI enables user namespaces on disposable Ubuntu runners.
The host kernel remains part of the rendering environment; investigate pixel
differences before changing baselines. Intentional baseline updates still use
VM `visual_test.update` to keep the established rendering environment.

`local_browser_tests` (`local_e2e_test`, `local_component_test`,
`local_visual_test`, and `local_e2e_visual_test`) are non-manual so `bazel test
//...` and BuildBuddy `Test all targets` run Linux namespace browser and VRT
tests on every PR (with prerequisites built on RBE and test results cached in
BuildBuddy's remote cache). `actiond` (`browser_tests`) and host
(`host_browser_tests`, `install_browsers`, `e2e_ui`) targets carry `manual`
tags; the GitHub Actions browser workflow covers macOS host interactions and UI
discovery.

## Built inputs

| Target                                             | Inputs and behavior                                                                 |
| -------------------------------------------------- | ----------------------------------------------------------------------------------- |
| `bundle`                                           | Builds checked application, providers, visual registry, HTML and CSS into `assets/` |
| `editor_shell`                                     | Selects the built `gallery.html` entry point                                        |
| `editor_server`                                    | Compiled custom server adapter serving the built app for E2E                        |
| `e2e_specs`, `e2e_visual_specs`, `component_specs` | Compiled native Playwright specs and dependencies                                   |
| `playwright`                                       | Reusable matching Playwright client packages                                        |
| `vrt_matching`                                     | Compiled comparison policy with a zero-pixel mismatch budget                        |

`e2e_test` and `e2e_visual_test` use the compiled server; component targets use
the built shell. No bundler, raw source list, or npm runner directories appear on test
call sites. `server.ts` composes the rules' `serveDirectory` helper; it does not
start Vite. `shell.tsx` retains the application's IntlProvider and document
settings. The ESM marker belongs to the compiled module graph.

The runtime executes compiled packages unchanged. Declare the full dependency
graph; the runner does not repair npm links or rewrite executables. The explicit
`playwright` target must use the same packages resolved by the specs.

## Specs and visual cases

Write `*.spec.ts` for navigation, editing, search, validation, and saving.
Write `*.browser.spec.tsx` for native `mount()` and component updates.
Write `*.visual.spec.ts` for E2E `toHaveScreenshot()` assertions. Bazel
compiles both before execution. Declare subsets as separate Bazel targets or
set target `args` (for example `["--grep=translation"]`). Ordinary tests also
accept `--test_arg=--grep=translation`; Bazel includes selection in the test action.

`editor.visual.tsx` declares shared renderable cases, browser-side readiness
hooks, and VRT options. `gallery.tsx` installs the registry and supplies renderer
mount/update/unmount behavior. The runtime generates all twelve screenshot cases;
E2E screenshots live separately in `editor.visual.spec.ts`. Existing PNG names stay
explicit in the visual declarations.

`matching.ts` controls pixel comparison independently of render settings.
Comparison never changes source baselines. Run `.update` only for intentional
visual changes and review the resulting PNG diff before committing.

The browser preset and worker supervisor come from the released `rules_web_e2e`
3.9.0 module in Bazel Central Registry.

Bazel's native test-launcher utilities are built from pinned sources with hermetic
LLVM and musl by rules_web_e2e; they require no Ubuntu test-tools package bundle.
