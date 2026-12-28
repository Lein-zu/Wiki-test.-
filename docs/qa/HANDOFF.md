# Loreforge · Phase 06B handoff

**Functional CI and visual evidence reviewed · 26 December 2026 · experimental branch only**

| Field | Value |
|---|---|
| Branch | [Lein-zu/Wiki-test.- / design/prototype-sage](https://github.com/Lein-zu/Wiki-test.-/tree/design/prototype-sage) |
| Technical audit entry | [a0eada708b80b14fc5a0c88c378c30561f170006](https://github.com/Lein-zu/Wiki-test.-/commit/a0eada708b80b14fc5a0c88c378c30561f170006) |
| 06A documentation commit / 06B entry | [f659461db18aeb3491dfa9206ba129d8335aa68d](https://github.com/Lein-zu/Wiki-test.-/commit/f659461db18aeb3491dfa9206ba129d8335aa68d) |
| Tested application commit | [06c12336e12184c840e7c0e46efe98c82fcf7126](https://github.com/Lein-zu/Wiki-test.-/commit/06c12336e12184c840e7c0e46efe98c82fcf7126), one production weekday CSS override from 06B |
| Visual authority | [Master guide v2.0](https://docs.google.com/document/d/10nQac7ql4smlaP_EVzp34Ugh9ftJij84ec6vNV-xsmg/edit), [approved Sage prototype](../../design/prototype/index.html) unchanged |
| Deliverables | [functional report](FUNCTIONAL_TEST_REPORT.md), [regression report](REGRESSION_REPORT.md), [CSV results](TEST_RESULTS.csv), [visual verification](VISUAL_VERIFICATION.md), [visual regressions](VISUAL_REGRESSIONS.md), [bug log](BUG_LOG.md), [screenshots](screenshots/README.md) |
| Scope | Phase 06B only. No core/domain, persistence, renderer, dependencies, asset, workflow, prototype, installer or main changes. |

## Phase 06C result

The automated desktop workflow passed on Ubuntu 22.04 and Windows Server 2022. It ran repository wiki, Atlas, chronology and Git integration test targets, desktop IPC tests, lint and formatting, RustSec audit, chronology scale in debug/release, Linux Chromium browser smoke, and platform package/installer builds. Existing Phase 06B comparison and material workflows also passed. Detailed IDs and evidence are in [FUNCTIONAL_TEST_REPORT](FUNCTIONAL_TEST_REPORT.md), [REGRESSION_REPORT](REGRESSION_REPORT.md) and [TEST_RESULTS.csv](TEST_RESULTS.csv).

This is a partial functional test result. Several user-visible workspace, edit/recovery, import/export, accessibility, offline, interrupted and random-sequence cases remain **not executed**; native Windows 11 flows remain **blocked**. The local environment did not have Rust or a usable local Chromium binary. No claim of end-to-end app acceptance is made. The test report records 8 ignored selected integration cases and the exact scope of the successful suites.

## Decision for next phase

Retain the experimental branch. The application shell, paper and lavender/sage material hierarchy, Workspace, Settings and first Onboarding step are visually close. The eight module comparisons are genuine rendered evidence; all sampled geometry matches, but **the application is not approved as visually equivalent**. Atlas and Vector are the largest departures, particularly in compact/concentrated views. Timeline event readability/control density and Calendar navigation follow. Wiki inspector hierarchy remains materially different. Do not redesign the approved HTML to close differences.

LF06-007 was source-corrected and verified in a new release browser run: one token override, 29 unchanged states, four calendar states changed only in the weekday glyph row, unchanged prototype and geometry everywhere, no uncaught page errors in either matrix. Native forced-colors/scaling and generic visual state coverage are still unverified. No new High or Critical visual defect was established; 06A's High technical risks remain.

## Evidence and workflow state

- All 33 baseline rendered pairs: [run 51722899049, artifact 17824655329](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899049/artifacts/17824655329). Same production/prototype source as 06A; exact raw SHA-256 and per-pair metrics documented.
- All 33 fresh pairs: [run 51864271999](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271999), **completed successfully**. Release compile, existing browser integration checks and captures completed. [Artifact 17879193403](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271999/artifacts/17879193403) verified; four corrected Calendar pairs and crops in repo. No repeat manual broad test suite was started.
- [Desktop 51864271984](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271984) and [materials 51864272048](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864272048) automatically triggered by the CSS commit. The materials workflow completed successfully (both optical probes, paired build, browser and host). Fresh Windows host artifact 17878822618 also reported six opaque candidate launches, with the same onboarding and File pixels as the original Windows evidence. The desktop workflow remained in progress at documentation preparation. If the earlier fallback pixel-equivalence check flags the intended Calendar changes, retain the exact four-state delta evidence and record the exception; do not modify the verifier merely to make it green. No result asserted for unfinished jobs.
- Earlier Windows host [materials artifact](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/artifacts/17824830183) shows real Tauri WebView2 131 content on Windows Server 2022; all six candidates used opaque backdrop. Normal Win11 desktop frame, focus, wallpaper backdrop, scaling and system transitions cannot be rendered in the local Linux environment. Actual File menu translucency and isolated stripe optics were seen; these do not certify native Mica. Native approval is blocked until physical Windows 11 evidence.
- The 46 committed review images (33 baseline, five supplements, four post-correction and four enlarged crops) are navigable from [the screenshot catalogue](screenshots/README.md). The raw PNG archives stay linked with integrity digests. Preserve these references if CI artifacts later expire.

## Targeted next steps, only with further authorization

| Order | Objective | IDs / instruction |
|---|---|---|
| 1 | Protect authored work before changing interaction structure | 06A V1–V4, S1, D1; LF06-001/002/003/012/013/014. Keep disposable fixtures and data hashes. |
| 2 | Match Atlas and Vector state and then review hierarchy | LF06-031–034. Pin zoom, camera, layers, symbol, selection, grid, Select/Nodes and authored shapes. Use reference pairs and individual register acceptance criteria. Do not change core geometry. |
| 3 | Review chronology and Wiki hierarchy | LF06-030/035–037; V and U3 test cases; keep exact calendar math, metadata and virtualized event windows. LF06-007 ordinary browser check need not repeat source archaeology. |
| 4 | Actual interaction/focus and resizing | LF06-005/006/011/018/039; run U1–U3 and dynamic-state checks from visual register, including compact reveal, interrupt, focus and reduced motion. No camera-frame certificate from a still. |
| 5 | Native Win11 material/accessibility qualification | LF06-020/021/029; W then M1–M3 on target 8 GB/Windows 11 laptop, safe disposable workspace; record compositor and actual desktop screenshots at 100/125/150%. |
| 6 | Lower priority cosmetic and assurance work | LF06-038/010; preserve actual settings, add truthful specimens and explicit review gate after accepted diffs. |

Complex visual findings remain for 06E. Do not close any technical issue on screenshot evidence alone. Record severity, stable ID, SHA, fixture, OS/renderer/scale, steps, expected/actual, captured artifact, and status. Next unused ID LF06-040. No merge to main. Stop after committing 06B documentation and the isolated presentation correction.

---

## Phase 06A handoff (historical, preserved)

# Loreforge · Phase 06A handoff

**Audit complete · 25 December 2026 · experimental branch only**

| Field | Value |
|---|---|
| Repository and branch | [Lein-zu/Wiki-test.- · design/prototype-sage](https://github.com/Lein-zu/Wiki-test.-/tree/design/prototype-sage) |
| Audited source | [a0eada708b80b14fc5a0c88c378c30561f170006](https://github.com/Lein-zu/Wiki-test.-/commit/a0eada708b80b14fc5a0c88c378c30561f170006) |
| Paired pre-materials baseline | [f9326ea2a3401d18fa7d8c92b48496beb3a9a698](https://github.com/Lein-zu/Wiki-test.-/commit/f9326ea2a3401d18fa7d8c92b48496beb3a9a698) |
| Visual contract | [Master guide v2.0](https://docs.google.com/document/d/10nQac7ql4smlaP_EVzp34Ugh9ftJij84ec6vNV-xsmg/edit) and [approved Sage prototype](../../design/prototype/index.html) |
| Change scope | Five Markdown files under `docs/qa/`. No application, dependency, workflow, user data or installer changes. No merge. |
| Environment | Linux x86-64 static review, source and evidence checks. No local Rust build, product tests, usable browser executable, Windows compositor, WebView2 session or assistive technology run. |

## First decision

Keep evaluation open. Of **11 confirmed findings**, three affect core editing. LF06-001 rejects point undo during drawing, LF06-002 admits off-sheet gesture coordinates and LF06-003 can keep navigation blocked after a failed sketch read or write. The remaining eight concern command and keyboard behavior, calendars and verification coverage.

The **18 separate risks** include four High items. LF06-012 concerns early input while reading recovery data, LF06-013 concerns delivery of the close warning, LF06-014 concerns concurrent writers and interrupted publication, and LF06-020 concerns physical Windows 11 composition. No lost published lore or persistent memory leak was established.

## Where to start

1. [Technical audit](TECHNICAL_AUDIT.md) records the provenance, current architecture, evidence and limitations. The older Mica branch and archaeology branch have different implementations or snapshots.
2. [Bug log](BUG_LOG.md) contains the open, source-confirmed issues and their exact locations. [Architectural risks](ARCHITECTURAL_RISKS.md) lists conditional failure modes, existing controls and checks needed before closure.
3. [Test plan](TEST_PLAN.md) contains setup, standalone commands, fixtures, fault injection, native measurement, expected results and acceptance conditions. Start from the audited source in a separate checkout. Keep this documentation commit available for reference. Record any newer candidate separately.
4. Reuse the pinned [desktop](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899040), [presentation](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899049) and [materials](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042) runs where the evidence is sufficient. A documentation-only commit may have no new CI result. Archived IDs and checksums are in the audit in case artifacts expire.

## Test routing after separate authorization

| Order | Cases and fixtures | Findings | Evidence to keep |
|---|---|---|---|
| 1 | B2 or W, then V1–V4 with Practice and a tall empty sheet | LF06-001, LF06-002, LF06-003, LF06-012, LF06-015, LF06-016, LF06-017 | Point counts, bounds, pending status, delayed-read sequence, selected ID and restored document |
| 2 | W and F, then S1 and D1 before other destructive simulations | LF06-013, LF06-014, LF06-027 | Native prompt timing, external marker, before/after file hashes, partial count and rebuilt links |
| 3 | W on a local Windows 11 machine, M1–M3 | LF06-020, LF06-021, LF06-022 | DWM readback, controller and screen evidence, effect transitions, optical JSON and child-process memory |
| 4 | U1–U3 and Q1 with keyboard, Narrator and matched captures | LF06-004 through LF06-011, LF06-018, LF06-029 | Focus trace, splitter and day states, contrast, visual disposition and path-trigger coverage |
| 5 | D2, D3, S2 and B1 for missing checks | LF06-019, LF06-025, LF06-026, LF06-028 | Profile denial, sample isolation, chronology and map recovery, local Git scope, offline trace and dependency disposition |
| 6 | P1 and P2 with matched builds | LF06-023, LF06-024 | Separate native edit, animation, startup, module, indexing and memory measurements |

The 33 archived screenshot pairs agree on sampled geometry. Atlas and Vector still require visual review. All six archived Windows candidate launches used opaque fallback. A standalone WebView2 optical result cannot resolve the Mica gate. The paired browser memory increase was 7.70% for the tree and 14.64% for JS heap alone. Check retained resources before assigning causality.

## Tracking and stop point

Reuse IDs LF06-001 through LF06-029. The next free ID is LF06-030. Record confirmed reproduction or disproof against the original ID. For each result keep the SHA, environment, case, fixture, expected and actual behavior, artifacts, severity and status. If a safety check fails, preserve the affected disposable data before any retry. Missing hardware or tooling leaves the relevant case blocked.

Phase 06A ends with this documentation. Remediation, broad execution, visual acceptance, packaging and promotion to main remain outside this audit.

# Phase 06D · Performance and stress handoff

**Tested commit:** [06c12336e12184c840e7c0e46efe98c82fcf7126](https://github.com/Lein-zu/Wiki-test.-/commit/06c12336e12184c840e7c0e46efe98c82fcf7126)  
**Experimental branch only.** No performance or architecture changes.

## Result

The existing chronology scale benchmark was deliberately run in debug and release at 10,000, 50,000 and 100,000 events. All six workload points passed. Release validation/index at 100k was 51.15/23.48 ms in this synthetic core fixture. There is no demonstrated degradation threshold by 100k. The functional integration and desktop build suite run 51864271984 succeeded. This phase did not execute endurance testing or the 30k-entity vector workload. Do not interpret “green” as full stress-test acceptance.

Detailed evidence: [STRESS_REPORT.md](STRESS_REPORT.md), [PERF_REPORT.md](PERF_REPORT.md), [ENDURANCE_REPORT.md](ENDURANCE_REPORT.md), [test plan](STRESS_PLAN.md), exact six-row [CSV](perf-data/chronology.csv), [raw extracted benchmark lines](perf-data/chronology-raw.txt), reproducible [normalization script](../../tools/collect_chronology_ci.py). Existing original vector and browser baselines are compared with workload and host caveats in PERF_REPORT.

## Limits and next execution

The CI runner's precise CPU model and memory limit are absent from workflow logs. Current local container has Linux x86-64, Debian 13, 9 vCPUs and 9.7 GiB available memory, no swap, Python 3.12 and Chromium. Rust/Cargo and X server are unavailable. An extracted Linux Loreforge binary panics at GTK initialization in the headless session. We did not install the package or access user files. Therefore there is no local native app startup, GUI frame, WebView2 process tree, OS file picker or clean close measurement.

Follow STRESS_PLAN D1–D9, one isolated workload at a time. Highest priority is target Windows 11 paired CPU/resource baseline and 30k/300k/12 vector benchmark with the original fixture and captured hardware details. Next test repeated open/close resource slope and interrupted save before longer 30-minute/four-hour endurance. The original 2.40 s / 464 ms / 1.77 s / 228 MiB vector baseline lacks enough visible hardware provenance in the current workspace for a reliable paired comparison. Preserve that limitation until the source benchmark metadata is recovered. Keep each test tree disposable and record each commit and run separately.

No new finding was raised because the workload ended below its largest supported scale without instability and resource-intensive tests were not executed. Existing bug IDs stay open. No broad remediation occurred. Next new bug ID is LF06-040. Stop after reports and raw data are committed.

# Phase 06E · Stabilization complete

**27 December 2026. HOLD general release.** Application revision `5c6deedcab3b98f9d6e547a9c6526623c9dc4d69`, final regression revision `b16a5f53c12d0b3cac7fa19f29d045c5e8656086`. All desktop, presentation, paired material and targeted vector jobs passed (52094364897, 52095052467, 52094364922, 52094833466). LF06-040 recovered the complete branch tree. LF06-001 and other bounded interactions were corrected; remaining high-risk safety/device gates and unverified functionality are in [release readiness](RELEASE_READINESS.md) and the [updated backlog](BUG_LOG.md#phase-06e-disposition). Full causes, reproduction commands and results are in [remediation](REMEDIATION_REPORT.md). Six hosted Windows clean closes used opaque fallback. Do not label the laptop Mica, safety or endurance gates passed. Phase 06E stops before packaging. A separately authorized Phase 07 may produce an experimental installer for isolated manual acceptance only. Preserve main and existing workspace files.

# Phase 07 · Windows experimental packaging

Initial exact build source `4048f0f7e6b8a2bcad6e9aae222faf152e74bffd`; [Windows build 52172340171](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52172340171). Packaging only; no application implementation changes or merge. See [BUILD_REPORT](BUILD_REPORT.md), [RELEASE_NOTES](RELEASE_NOTES.md), [KNOWN_ISSUES](KNOWN_ISSUES.md), [MANUAL_ACCEPTANCE_CHECKLIST](MANUAL_ACCEPTANCE_CHECKLIST.md). At report preparation the pinned-tool installation was running. Await successful package, smoke, artifact and checksum verification. No real Windows 11 manual test has occurred. Do not promote or merge; obtain explicit acceptance on the actual laptop after the candidate is downloaded and tested with disposable data.

**Build retry.** Run 52172869167 generated an x64 package, but LF07-001 blocked publication during the installed-binary hash test. A diagnostic retry is in progress at `86fd33ac67ca6c9229d6d96a0e7e26686f9ff992`, run 52173767831. Do not give the withheld file hash as the final installer. See BUILD_REPORT for the first run evidence and exact validation criteria.

LF07-001 root cause identified. Tauri's normal marker patch and restoration invalidated the raw compiled-binary comparison. The exact patch-only verifier is committed at `c503d19dd2c57ff32c77e0882c8f66eb8ff55b4e`. Follow [run 52174783155](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52174783155) for the corrected release gate. No installer approved yet.

**Phase 07 completed — experimental artifact verified.** Final CI source `c503d19dd2c57ff32c77e0882c8f66eb8ff55b4e`, run 52174783155, job 161338081837, artifact 18001099513. [Download installer ZIP](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52174783155/artifacts/18001099513). Loreforge_0.2.0_x64-setup.exe, 5,697,076 bytes, SHA-256 `24fac6371d92099f2b38ca07f6cd7afd1bf1b1f722d7a3d007becb76bc56f74c`. Independently downloaded and hash-verified. Eight native hosted smoke records passed, including two install/start/save/read/close/uninstall cycles and exact preservation of three disposable files. LF07-001 resolved; Tauri's marker patch alone explains the mismatch. The hosted OS was Windows Server 2022, opaque fallback in both sessions. No laptop verification or general release approval. Follow [MANUAL_ACCEPTANCE_CHECKLIST](MANUAL_ACCEPTANCE_CHECKLIST.md), then wait for explicit approval. Main unchanged.

## Windows 11 acceptance feedback · targeted vector update

The user reported overlapping controls, missing map deletion and inability to edit prior vector drawings. Added LFMA-001–003 and targeted corrective implementation and tests. Read [MANUAL_ACCEPTANCE_FIXES](MANUAL_ACCEPTANCE_FIXES.md). Native installer smoke must pass the additional actual WebView2 interaction case before any replacement package is distributed. The old build is not the corrected candidate. No promotion to main or general release; physical laptop retest remains required.

The 52197019126 release candidate built, passed four native core deletion cases and verified installed shape selection/move/undo/redo/node changes, but installer publication was withheld when the script-dialog confirm did not complete deletion during hosted WebView2 smoke. An in-app confirmation and frame-atomic review layout test replace the prior fragile confirmation/test mechanism. A new CI candidate is required; do not give the previous failed package to the user. See LFMA-001–003 in the updated bug log. No production promotion.

Final corrective application commit: `dfaf1e6e2d6c1eced231fb7da4fd97fce24f2601`. [Phase 04 run 52198509352](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52198509352) passed the focused LFMA-001–003 and the entire existing browser suite. Direct [review screenshot](screenshots/manual-acceptance/browser-review.png). Follow [Windows run 52198509348](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52198509348) for final actual NSIS/installed WebView2 smoke and release artifact; no download from a failed run. Do not merge or promote main without physical-device approval.

**Replacement installer verified — ready for experimental manual retest.** Run 52198509348 passed native LFMA-001–003 and both complete installer cycles. Source `dfaf1e6e2d6c1eced231fb7da4fd97fce24f2601`; [download exact package artifact 18011027870](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52198509348/artifacts/18011027870). SHA-256 `dc10f49860cdbc4e974c57fcec6e111553e8c1c2cce19fd8d5bbd6870b30534d`, 5,697,157 bytes. Independently downloaded and validated. Raw manifests and native smoke in `docs/qa/evidence/manual-acceptance/`, screenshots in `docs/qa/screenshots/manual-acceptance/`. Do not use earlier installers to test these fixes. Main remains unchanged; wait for actual laptop acceptance and explicit approval.
