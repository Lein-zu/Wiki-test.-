# Phase 06C · Regression report

**Tested application commit:** 06c12336e12184c840e7c0e46efe98c82fcf7126  
**Test execution date:** 25 December 2026 (UTC in GitHub logs)  
**Branch:** experimental `design/prototype-sage`

## Regression run matrix

| Run | Environment | Result | Supporting result |
|---|---|---|---|
| [51864271984](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271984) | Ubuntu 22.04 and Windows Server 2022; Rust 1.100.1 | Passed | RustSec; chronology workloads; package integration tests; native IPC; lint/format; Linux browser; installer/package builds |
| [51864271999](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271999) | Ubuntu 22.04; release WASM in Chromium | Passed | Browser smoke and 33 visual states, no uncaught page errors |
| [51864272048](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864272048) | Ubuntu 22.04 and Windows Server 2022 | Passed | Paired material build, Chromium and WebView2 optical tests, browser and desktop checks |

Windows Server results support Windows compilation, IPC tests and installer creation. They do not certify Windows 11 desktop operation or Mica.

## CI assertions and regressions

The all-suite workflow completed format validation; Rust wiki, Atlas, chronology, Git and IPC tests; native/WASM lint; Linux release WebAssembly Chromium smoke; desktop package builds; RustSec dependency audit; and chronology workload measurements. Each executed test target reported zero failed tests. Eight selected integration/workload cases were explicitly ignored by the default selected test binaries. The dedicated ignored chronology scale test separately passed in debug and release. See the linked logs and [test results CSV](TEST_RESULTS.csv).

The Phase 06B stylesheet patch was included in the triggering SHA. Fresh presentation render comparison confirmed:

- 33/33 reference screenshot PNGs remained identical to baseline.
- 33/33 measured shell/layout geometry entries remained unchanged.
- 29/33 production capture PNGs were identical before versus after correction.
- Only four Calendar states changed, solely within the weekday glyph row.
- No uncaught browser errors.

No application business logic changed in the target SHA. The browser and visual results therefore establish a narrowly scoped Calendar color adjustment with no detected module/layout regression in the capture matrix. The automated desktop/package run confirms build/test behavior, not every runtime flow.

No automated regression failure was recorded. Existing known bugs remain open; green CI is not evidence they were all reproduced or fixed. Specifically, earlier issue IDs LF06-001 through LF06-006 and LF06-008 through LF06-011 remain open except that the ordinary-browser visual portion of LF06-007 is corrected and verified. Conditional risks LF06-012 through LF06-029 retain their Phase 06A status.

## Uncovered regressions and skipped validation

- No exhaustive CRUD workflow through the native UI, workspace deletion sequence, crash/restart recovery sequence, or destructive import/export run was executed by a tester in this pass.
- No randomized/monkey interaction sequence was run. No newly authored fuzz harness was added.
- No actual Windows 11 machine, target laptop, assistive technology, focus narration, native file picker, remote session, DPI matrix or multiple monitor test was available.
- Network egress restriction in the local workspace and unavailable local Rust toolchain prevented a local offline trace and locally repeated commands. “Offline-first” behavior was not manually demonstrated here.
- Renderer and calendar tests are finite fixtures; not proof for extreme geometry, large files, every irregular calendar, every filesystem race or power interruption.
- Previous ignored atlas and roads workloads remain ignored. The dedicated chronology test is not an Atlas stress run.
- No new repeated open/close leak profile or long-duration stability run was conducted.

These gaps are marked Not executed or Blocked in CSV; do not infer pass. The exact next tests route through the existing 06A plan and the 06C handoff. Preserve original IDs when a finding is reproduced.

**Regression status:** CI suites passed for the tested commit. Feature acceptance remains incomplete.
