# Phase 06C · Functional test report

**Tested commit:** 06c12336e12184c840e7c0e46efe98c82fcf7126  
**Branch:** `design/prototype-sage`  
**Environment:** GitHub Actions Windows Server 2022 and Ubuntu 22.04, Rust 1.100.1; installed Chromium on the Linux runner. Isolated temporary workspaces and synthetic fixture data used by repository test suites.  
**Result:** existing automated integration suites, release browser checks, Windows/Linux build checks, RustSec audit and chronology workload passed. This is not a certification of every user flow named in the request. Feature-level execution is recorded in [TEST_RESULTS.csv](TEST_RESULTS.csv). Failed tests: 0 reported. Ignored tests: 8 across the selected repository integration groups; see below.

## Run provenance

The audited commit 06c1233 contains the isolated Phase 06B weekday contrast fix. GitHub Actions run [51864271984](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271984) completed successfully across:

- RustSec dependency audit.
- Chronology debug and release workload.
- Desktop Windows Server 2022: format check; wiki, atlas, chronology and Git integration tests; native/WASM lint; desktop IPC tests; NSIS installer build.
- Desktop Ubuntu 22.04: the corresponding checks, IPC tests, Linux bundle build and release WebAssembly browser smoke.

The workflow checks out the run's triggering commit, which is 06c1233, and used separate GitHub hosted runner workspaces. Each test used application-generated temporary workspaces, not a user's lore folder. The downloaded test binaries/installers were not installed into a personal workspace.

The [presentation run 51864271999](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271999) also passed release build, 33 capture states, browser integration smoke checks and page-error checks. The [materials run 51864272048](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864272048) passed paired build, optical probes, browser and desktop material jobs. These runs are recorded as supporting regression evidence, not substitutes for exploratory functional tests.

## What passed

The cross-platform Rust suite covered existing core and module integration tests for Markdown/store/index and recovery behavior, Atlas storage and operations, chronology/calendar and timeline functions, Git integration and Tauri desktop IPC. The workflow log reported nonzero test runs succeeding with 0 failures. Some workload and synthetic stress cases are explicitly ignored by default; the dedicated chronology workflow separately executed its ignored scale test in debug and release, passing both runs. Do not describe ignored atlas/roads workloads as tested in this run.

Linux Chromium opened the release WASM client and ran existing Atlas, chronology and vector studio smoke tests. Reported behaviors included timeline bounds/links/validity/unplaced items/exact ticks/undo; Atlas binary SVG tiles, pan/zoom, draft recovery, marker selection/links, undo/redo, search and planar distance; and vector studio workflows. Phase 06B's capture suite had no uncaught page errors and matched outer geometry in the recorded 33 states.

## Failures, defects and blocked scope

No automated failure was reported by the referenced workflows. Passing tests do not close known Phase 06A issues; see [BUG_LOG.md](BUG_LOG.md). In particular, no test result in this run establishes correction of draft-history undo, canvas boundary clipping, recovery latch behavior, close-warning delivery, all keyboard focus behavior or physical Mica composition.

The shipped CI suite does not expose a manual end-user transcript for all requested cases. CSV rows distinguish targeted coverage evidenced by automated integration suites from **not executed** and **blocked** cases. No new randomized interaction generator or full CRUD UI walk-through was run. Local environment has no Rust compiler and no usable local Chromium binary, so local test commands could not run. Hosted Chromium and CI runners provide genuine remote render/test execution, but do not reproduce the user's laptop.

Windows CI is Server 2022, not Windows 11. It compiled the desktop installer and IPC tests, but the submitted audit does not claim installing, launching, and manually operating that installer. The separate material workflow's six candidate launch samples used opaque fallback. Actual Windows 11 Mica, OS-native picker/close flow, multiple monitors and DPI scaling remain blocked on hardware.

No broad source archaeology, functional remediation or component redesign occurred. Automated CI artifacts and linked run logs are the supporting evidence.

## Reproduction

Use a clean clone of the exact commit and disposable temporary workspace, then follow the exact pinned commands in [the workflow](../../.github/workflows/desktop.yml). From `rust-app/`, subject to the installed platform prerequisites and locked dependencies:

```sh
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

CI commands and platform build steps are authoritative because the workflow also runs selected package-specific suites, desktop IPC tests and release WASM. Use a fresh VM/runner or disposable user profile. Never point these commands or the desktop app at personal lore. The 06A [test plan](TEST_PLAN.md) gives the risk-driven manual steps for the still-open findings.

## Exit

Phase 06C reports functional execution from existing automated test infrastructure. A broad end-to-end acceptance is not achieved because a number of UI flows, interruption cases and native hardware checks remain unexecuted. The handoff assigns the next exact actions and evidence requirements. No merges or broad application changes.
