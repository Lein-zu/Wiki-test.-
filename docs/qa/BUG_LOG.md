# Loreforge · Phase 06 bug log

[Current Phase 06E dispositions](#phase-06e-disposition) supersede the historical states below. [Evidence and root causes](REMEDIATION_REPORT.md) · [Release gates](RELEASE_READINESS.md)

**Loreforge · design/prototype-sage · 2026-12-25**

Audited source [a0eada708b80b14fc5a0c88c378c30561f170006](https://github.com/Lein-zu/Wiki-test.-/tree/a0eada708b80b14fc5a0c88c378c30561f170006). Line numbers refer to that tree. Paths beginning with `src/`, `src-tauri/`, `core/`, `tests/`, `materials/` or `assets/` start in `rust-app/`. Other paths start at the repository root.

At the Phase 06A baseline all entries were **open**. See the dated Phase 06B update below for current status. Confirmed means a reachable branch, missing contract or measurable property is established from source. Reproduction steps are for the next tester. No new desktop reproductions, fixes or retests occurred in Phase 06A. [Risk register](ARCHITECTURAL_RISKS.md) holds conditional outcomes and evidence gaps. [Test plan](TEST_PLAN.md) defines the fixtures and pass conditions.

| ID | Severity | Confirmed observation | Test |
|---|---|---|---|
| LF06-001 | High | Sketch undo and redo bypass point history | V1 |
| LF06-002 | High | Gesture coordinates escape map extent | V2 |
| LF06-003 | High | Protection error can latch workspace navigation off | V3 |
| LF06-004 | Medium | Unmatched command runs concentration | U1 |
| LF06-005 | Medium | Modal focus contract incomplete | U1 |
| LF06-006 | Medium | Splitters lack value semantics and inconsistent input guards | U2 |
| LF06-007 | Medium | Weekday labels fail normal-text contrast — corrected and browser-rendered retest passed in 06B | U3 (native remaining) |
| LF06-008 | Medium | Reopening Calendars resets the selected calendar and page | U3 |
| LF06-009 | Medium | Production builds can miss a change to their shared Rust kit | Q1 |
| LF06-010 | Medium | Screenshot comparison can succeed with layout drift | Q1 |
| LF06-011 | Medium | Calendar day selection is conveyed only visually on the control | U3 |

Severity measures impact. High affects central editing, access to work or recovery. Medium impairs a workflow or assurance control. Low denotes limited exposure or maintenance debt. Critical is reserved for demonstrated severe loss or compromise. This review established no Critical issue. Preserve these IDs across branches and retests. New entries start after the highest ID in **both** registers. Append date, build, environment, evidence link, status and retest result to the affected record. Never reuse an ID.

## Editing and protection

### LF06-001 · High · Draft history

- In a practice map place three Polygon points, focus the board and press Ctrl+Z, then Ctrl+Y. Compare with Back one point.
- `src/atlas_ui/vector/tools.rs:505-538` routes both shortcuts to `history_vector`. `src/atlas_ui/vector.rs:362-382` returns “Finish or cancel this sketch first” for nonempty knots. `Studio` at `src/atlas_ui/vector.rs:461-462` enables history from the saved view. Lines 474–479 only pop a point. There is no matching draft redo stack. `design/prototype/modules/vector.js:14-16` implements point history.
- Expected one-point undo and redo before applying a transaction. Committed history must remain untouched. `tests/vector_browser_smoke.py:97-145` exercises applied operations and cannot close this entry.

### LF06-002 · High · Drawing bounds

- Fit an aspect-mismatched board. With Ctrl held, start in a margin or drag a rectangle from the map through its edge. Try Bézier handles and freehand points as well.
- `src/atlas_ui/viewport.rs:44-92` centers the map. `pointer` in `src/atlas_ui/vector/tools.rs:281-311` converts the entire canvas to world coordinates and can return raw coordinates. Lines 313–377 take capture, 392–414 update the gesture and 469–501 construct contours, knots and reflected handles without an extent check. `src/atlas_ui/vector/render.rs:384-430` paints the sheet and lines 501–550 draw the overlay without a map clip.
- Expected the gesture and recoverable draft to stay on the sheet. Core validation in `core/src/atlas/vector/validate.rs:306-340` checks anchors separately from control coordinates. `core/src/atlas/storage/session.rs:771-795` accepts sketch data under its own limits. This establishes an input and preview defect. It does **not** establish that an invalid anchor can be published.

### LF06-003 · High · Failed protection has no same-map retry

- Fail one initial sketch Read or one subsequent Replace, restore the service and cancel or finish the sketch. Try Wiki and Reload map list.
- `Restore` in `src/atlas_ui/vector/recovery.rs:15-45` sets risk on read error while readiness remains false. Lines 46–69 require readiness to reach the branch that clears risk. Lines 81–105 raise risk before writing and disable readiness on failure. Its initializer tracks map and era. Lines 107–115 offer no retry. `State::cancel` in `src/atlas_ui/vector.rs:77-82` clears local state only.
- `Editor::locked` and the navigation predicates in `src/ui.rs:99-104`, `src/ui.rs:593-624` and `src/ui.rs:652-657` honor this flag. Refreshing the list in `src/atlas_ui.rs:289-299` does not reinitialize the same identity. The warning to finish can therefore persist after the suggested action. Expected an explicit safe retry or acknowledged discard that verifies protection before unlocking. No disk loss was observed.

## Shell and accessibility

### LF06-004 · Medium · No-match Enter has a side effect

Type `zz_no_action_976` after Ctrl+K and press Enter. `App` in `src/ui.rs:714-741` clicks the first visible enabled command. Module, Save and New buttons filter by query. Toggle concentration at line 740 ignores the query and remains eligible. `src/presentation.rs:103-106` changes layout. Expected an empty result with no action, panel or route change.

### LF06-005 · Medium · Modal focus ownership

Open File, Edit, View and Help from the keyboard, then Commands. `App` in `src/ui.rs:636-669`, `src/ui.rs:681-684` and `src/ui.rs:712-723` makes the background inert and focuses the search input for Commands. It lacks entry focus for the other menus, first/last Tab cycling and a saved trigger for focus restoration. Escape handling is on the app container. The observed gap is in the handlers. The WebView2 focus destination requires U1. Expected all three guarantees in `design/phase03/CONTRACTS.md:14-18` and the reference adapter `design/phase03/host.js:18-25`.

### LF06-006 · Medium · Splitter semantics and keyboard behavior

Tab to each resize handle expanded, collapsed and compact. `Layout::resize` in `src/presentation.rs:150-166` clamps widths. The separator at `src/presentation.rs:193-220` declares orientation, name and `tabindex=0` without current, minimum or maximum value. Arrow keys suppress default behavior even in compact mode and omit the pointer path's closed check. `materials/components.css:9` positions the grip. Expected accessible width and range with equivalent keyboard and pointer availability. Hidden widths should not move.

### LF06-007 · Medium · Weekday contrast

Open a calendar with named weekdays. `Almanac` at `src/chronology_ui/almanac.rs:163-166` and `src/chronology_ui/almanac.rs:178-186` uses `.calendar-week` on paper. `materials/modules.css:6` and `materials/modules.css:10` set small labels, 10 px and 8 px at the narrow breakpoint. `materials/materials.css:1-8` and `materials/tokens.css:2` supply the surface. Linearized sRGB gives **4.16:1** for `#88775e` on `#fcfaf7` and at most **4.33:1** even on white. The guide requires 4.5:1. This is a source color calculation, independent of screenshot antialiasing. Confirm the effective cascade with U3.

### LF06-008 · Medium · Calendar context reset

Choose a second calendar, advance a page, switch to Timeline and return. `ChronologyPanel` in `src/chronology_ui.rs:439-444` conditionally mounts `Almanac`. Its initialization effect at `src/chronology_ui/almanac.rs:124-131` clears the passed selection and local cursor even for the same workspace generation. Lines 169–173 show the controls. Expected continuity within a workspace and reset on workspace change. Calendar records themselves are unaffected.

### LF06-011 · Medium · Selected calendar day

Choose a day using Space. `Almanac` at `src/chronology_ui/almanac.rs:188-196` sets `class:chosen` and footer text but exposes no selected or pressed state on the day button. Expected a screen reader to report selection when returning to that day without searching for the footer.

## Verification infrastructure

### LF06-009 · Medium · Production dependency outside trigger paths

`src/presentation.rs:7-11` imports `design/phase03/lab/kit.rs:4-8` by path, including its icon dependency. Compare a kit-only change against `.github/workflows/desktop.yml:3-8`, `.github/workflows/phase04.yml:3-6` and `.github/workflows/phase05.yml:3-6`. None schedules the production desktop, comparison or materials pipeline for that path alone. `.github/workflows/phase03.yml:3-5` covers the lab. A consumer compile and interaction check should cover changes to the shared kit. No workflow was modified or dispatched.

### LF06-010 · Medium · Comparison status is insufficient

`design/phase04/compare.py:32-54` defines the sampled geometry. Lines 167–246 produce comparisons and lines 254–258 govern completion. Page errors can fail the run. Geometry differences and changed pixels are reported without an acceptance gate. The pinned run contains substantial differences even where all sampled boxes agree. Expected an explicit review decision or approved layout tolerance before declaring parity. A raw difference percentage alone cannot distinguish fixture content from a broken control.


## Phase 06B visual update · 25 December 2026

[Visual verification](VISUAL_VERIFICATION.md) and [visual regression register](VISUAL_REGRESSIONS.md) describe the direct comparison of 33 rendered screenshot pairs for a0eada708b80b14fc5a0c88c378c30561f170006 (identical application/prototype blobs to the 06A documentation head). The comparison uses the release Leptos WASM, not a surrogate screenshot. Fresh CI after the isolated correction is linked below. Existing IDs LF06-001–006 and LF06-008–011 remain open. The 18 separate risks LF06-012–029 are unchanged. LF06-005/006/010/011, LF06-020/021/029 remain relevant for visual and accessibility qualification. None of the previously reported High editing/protection bugs was remediated.

### LF06-007 · Medium · Ordinary browser contrast corrected, native qualification remains

- Correction commit [06c12336e12184c840e7c0e46efe98c82fcf7126](https://github.com/Lein-zu/Wiki-test.-/commit/06c12336e12184c840e7c0e46efe98c82fcf7126), `rust-app/style.css:137-138`: production-only `.calendar-week { color:var(--subtle); }`. Retains the prototype and all business logic.
- Fresh [release browser run 51864271999](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271999) passed. 29 of 33 production images are pixel-identical; only the four weekday glyph rows changed by 976 or 1002 pixels. Reference images and geometry all unchanged. [Desktop crop](screenshots/calendar-1440-weekday-retest.png) and [compact crop](screenshots/calendar-900-weekday-retest.png) show darker text. Approved #776B79 calculates 4.841:1 on nominal paper and ~4.80–4.83:1 on dominant sampled textured paper colors. Glyph foreground matches token in rendered pixels.
- Status: **resolved for captured ordinary Chromium states**. Retain the ID and finish U3 native/forced-color, scale and semantic checks after separate authorization. The original contrast diagnosis remains historical evidence; no need to repeat source investigation.

### New visual findings

These are documented visual departures or gaps, not claims that every associated feature fails. The conditional items require a fully matched tool/data state first. The register gives sources, reproduction and acceptance for each, avoiding duplicate IDs for earlier defects.

| ID | Severity | Finding | Status / next action |
|---|---|---|---|
| [LF06-030](VISUAL_REGRESSIONS.md#acceptance-and-routing-by-id) | Medium | Wiki sidebar and inspector hierarchy differ materially | Open, 06E |
| LF06-031 | Medium | Atlas controls and instrumentation consume map space | Open, 06E |
| LF06-032 | Medium | Atlas marker labels, selected seal and fit differ | Conditional, matched-camera/feature retest before 06E |
| LF06-033 | Medium | Vector extra toolbar and form hierarchy shrink editing space | Open, 06E |
| LF06-034 | Medium | Vector label placement and overlay/selection/grid appearance differ | Conditional, matched-grid/tool retest before 06E |
| LF06-035 | Medium | Timeline event labels and cards have reduced presence | Open, 06E, preserve virtual chart/math |
| LF06-036 | Medium | Timeline controls and track/date hierarchy displace chart | Open, 06E |
| LF06-037 | Medium | Calendar navigation and inspector displace grid | Open, 06E |
| LF06-038 | Low | Settings material specimen and explanation reduced | Open, 06E |
| LF06-039 | Medium | Hover/pressed/transition/reveal states unverified | Coverage gap, targeted retest |

**After 06B:** 10 confirmed 06A entries still open; one corrected in the ordinary browser. Nine new visible departures (seven confirmed and two conditional; eight Medium, one Low), plus one Medium verification gap. No critical visual defect or loss of data observed. Phase 06B does not approve Windows 11 Mica or close the installation/visual acceptance gate. Next unused ID **LF06-040**. Preserve all IDs when adding retest details.

## Phase 06C regression status · 26 December 2026

Functional suite evidence was collected against **06c12336e12184c840e7c0e46efe98c82fcf7126**. Runs 51864271984/71999/72048 passed their recorded CI jobs. This updates test status only. It does not close LF06-001–006, LF06-008–011, or any conditional risk from Phase 06A. The narrowed, ordinary Chromium rendering fix for LF06-007 remains verified as documented in Phase 06B. All existing finding severity and scope remain unchanged pending the specific repro cases in the audit plan.

## Phase 06D · Performance and endurance status · 26 December 2026

Commit tested: `06c12336e12184c840e7c0e46efe98c82fcf7126`. Run 51864271984 passed the dedicated chronology scale workload in debug and release at 10k, 50k, 100k. Six observations, one run each, recorded in `docs/qa/perf-data/chronology.csv`; raw measurement lines and extraction script are preserved. This found no threshold breach in that core workload through 100k. It did not run 30k vector, device startup, UI load/save, resource slope, endurance, WebView2 resource accounting or Windows 11. It establishes no new bug resolution and no absence of leaks. All earlier issue IDs remain at their existing state. Use LF06-040 onward only for independently evidenced findings, not unmeasured concerns.

## Phase 06E disposition

27 December 2026 · `design/prototype-sage` · application `5c6deedcab3b98f9d6e547a9c6526623c9dc4d69` · final regression revision `b16a5f53c12d0b3cac7fa19f29d045c5e8656086`. **Hold release.** Each row supersedes its earlier status only in the scope described. A partial correction, conditional issue or open risk remains in the backlog. All original severities are retained. See the [remediation and evidence map](REMEDIATION_REPORT.md) for files, tests, run links, failures and retests, and [manual acceptance](RELEASE_READINESS.md) for outstanding gates.

| ID | Severity | Current status and evidence |
|---|---|---|
| LF06-040 | Critical | Resolved on the experimental ref. Complete tree and QA history restored with a forward commit. Manifest checked before publication. CI now exercises the recovered sources. |
| LF06-001 | High | Verified in Chromium with Rust bridge. Undo to zero, redo, back one point, branching and committed history pass. |
| LF06-002 | High | Verified for the Ctrl-margin case and core extent checks. Full V2 capture, edge, zoom and high-DPI combinations remain open. |
| LF06-003 | High | Verified for transient pre-read and pre-replace errors. Same-map retry unlocks navigation. Persistent failure or lost acknowledgement still requires reconciliation. |
| LF06-012 | High | Delayed read guarded and retested. Early pen input cannot replace the recoverable sketch. Retain native slow-storage check. |
| LF06-013 | High | Mitigated. Fresh request, stale-ticket rejection and missing IPC fallback tested. Keep open for dirty native close, delayed delivery and Keep working. |
| LF06-014 | High | Mitigated. Interrupted publish and destination-change tests preserve the original. External writer after final check, power loss and platform-specific durability open. |
| LF06-020 | High | Partial. Rollback failure test passes. Windows 11 DWM and actual background restoration require hardware verification. |
| LF06-004 | Medium | Verified in Chromium. No-match Enter leaves the palette and concentration state unchanged. |
| LF06-005 | Medium | Verified in Chromium for File, Edit, View, Help and Commands. Check native focus and assistive technology separately. |
| LF06-006 | Medium | Verified keyboard widths, collapsed guards and compact accessibility state. Pointer and touch at scaled desktop sizes remain in U2. |
| LF06-007 | Medium | Retain verified ordinary-browser contrast from 06B. Native scale and forced-color acceptance pending. |
| LF06-008 | Medium | Page persistence verified in Chromium across Timeline and Calendars. Retest a non-default selection in a multi-calendar workspace. |
| LF06-009 | Medium | Resolved at workflow configuration level. Verified kit and icons in every desktop, presentation and material path list. No synthetic kit-only change pushed. |
| LF06-010 | Medium | Resolved for shared geometry. Full 33-state matrix passes. Three negative controls fail as required. Inner appearance remains a separate human decision. |
| LF06-011 | Medium | Selected day exposes pressed state through navigation. Verified in DOM. Narrator announcement pending. |
| LF06-015 | Medium | Verified automatic selection and picker behavior for tested paths, holes and open contours. Check overlapping shapes with real input. |
| LF06-016 | Medium | Blur cancellation verified. Forced native capture loss, pen and Alt+Tab remain open. |
| LF06-017 | Medium | Preview locks navigation and map replacement until disposition. Verified with Cancel and Apply. Bounded native receipt retention remains open. |
| LF06-018 | Medium | Focus state now derives from the studio flag. Rendered inspector exit and explorer recovery passed in suite 52095052467; native keyboard behavior remains open. |
| LF06-019 | Medium | Open. Core workspace isolation and scoped Git tests pass. Verify both Workspace entry paths and the file set presented to users. |
| LF06-021 | Medium | Per-surface encoding coalesced. Browser resize test and hosted optical probes cover bounded cases. GPU and unsupported runtime matrix open. |
| LF06-022 | Medium | Explicit cleanup added for evicted, late and retained tiles. Delayed bitmap teardown check passed in 52095052467. Native graphics memory and inactive module retention still need profiling. |
| LF06-023 | Medium | Open. Dense pointer benchmark exercises visual preview. Native core 30k/300k/12 fixture passed in run 52094833466, including Apply, undo, redo and byte-identical save/restart. Interactive WebView2 cost and laptop performance remain unqualified. |
| LF06-024 | Medium | Open. No confirmed queue freeze isolated. Measure blocked I/O, large Markdown and dropped submissions before changing scheduling. |
| LF06-025 | Medium | Open. Git validation tests cover controlled local fixtures. A total subprocess deadline and safe process-tree cancellation remain unverified. |
| LF06-026 | Low | Partial. Settings indicates failed persistence and preserves unreadable preferences on initial mount. Test WebView2 profile denial and restoration. |
| LF06-027 | Medium | Open. Bulk preflight and stale-index recovery tests pass. Failure after a partial successful prefix still needs injected I/O evidence. |
| LF06-028 | Low | Monitor. RustSec job status does not remove maintenance advisories or future-compatibility warnings. |
| LF06-029 | Medium | Partial. Consolidated timeline offsets and gated shell geometry. Broader cascade drift and visual acceptance remain open. |
| LF06-030 | Medium | Partial. Article list promoted and rename grouped. Category tree and inspector hierarchy still differ. |
| LF06-031 | Medium | Partial. Selected feature, layer checkboxes and compact instrument bar verified. Remaining symbols and full place/scale hierarchy need review. |
| LF06-032 | Medium | Conditional. Match camera, symbol and scale before judging marker seals, labels and fit. |
| LF06-033 | Medium | Partial. Unified toolbar and left-side layer/object controls. Confirm narrow-width scrolling and all geometry inspector actions. |
| LF06-034 | Medium | Conditional. Match tool, snap grid, selection and authored paint. Do not overwrite document defaults to imitate a different fixture. |
| LF06-035 | Medium | Partial. Event captions and selected state improved. Long overlapping records, directional alignment and date context still need review. |
| LF06-036 | Medium | Partial. Filters compacted. The chart still begins below the reference and track order differs. |
| LF06-037 | Medium | Partial. Month navigation shares the header. Inspector and observance alignment remain open. |
| LF06-038 | Low | Verified in Chromium. Restored interactive raised and recessed specimens and paper/native material explanation. |
| LF06-039 | Medium | Partial coverage. Hover, pressed and compact reveal captured. Interrupted transitions and real platform behavior remain open. |
| LF06-041 | Medium | Introduced during 06E. Repeat menu activation left the scrim mounted, breaking the paired materials benchmark. Resolved in bounded tests. Restored the trigger toggle; paired materials run 52094364922 and independent two-click regression 52095052467 passed. |
| LF06-042 | Low | Resolved. Nine historical CSV records omitted a status field, shifting their evidence. Restored the explicit historical result from each row's actual text. The schema guard rejects the original malformed record. |

Reserve **LF06-043** for the next independent finding. No risk is closed by an unrelated suite pass.

## Phase 07 build observations

| ID | Severity | State | Evidence / procedure |
|---|---|---|---|
| LF07-001 | High | Resolved (verification-harness defect), 52174783155 passed | Windows packaging job 52172869167 completed NSIS, then the installed application hash differed from the compiled executable expectation. Smoke halted before launch, artifact withheld. Retry 52173767831 reproduced the mismatch before installation. Upstream Tauri patches exactly the first bundle-type marker during NSIS bundling and restores the compiled image afterward. The corrected contract models only that documented patch, rejects every other difference, and requires exact installed/extracted equality. Local positive and four negative controls passed. Run 52174783155 passed exact patch-only verification, extracted and installed hashes, two installs, two launches, two clean closes and two uninstall/preservation cycles. See final build report. See BUILD_REPORT. |

## Windows 11 manual acceptance · 27 December 2026

| ID | Severity | User report / confirmed cause | Status |
|---|---|---|---|
| LFMA-001 | Medium | User screenshot: fixed-position vector instrument rail overlaps review banner and buttons at installed app viewport; real rail width can exceed reserved padding. | Correction implemented; rendered regression and native smoke pending. |
| LFMA-002 | Medium | Map deletion absent in vector mode, and v1-only backend delete incompatible with v2. | Correction implemented; native data-safety and confirmation regression pending. |
| LFMA-003 | High | User cannot edit existing drawings. Screenshot reveals outstanding proposal; source confirms all transforms entered the locked preview workflow regardless of semantic/topology impact. Other possible real-device selection failures remain unqualified. | Correction implemented; actual reopen/selection/move/node/undo/redo regression pending. |

See [manual acceptance fixes](MANUAL_ACCEPTANCE_FIXES.md) for root causes, safety rules and executable targeted tests. Retain underlying LF06-002/015–018/033–034 and other manual verification requirements.

### LFMA verification update

- LFMA-001: ordinary measured narrow/wide render evidence shows the rail contained; focused preview test reached review but sampled moving rectangles on separate animation frames. Corrected to atomic frame-by-frame overlap measurement and actionable hit targets; retest pending. Do not claim every animated state verified.
- LFMA-002: four targeted native core data-safety regressions and the complete Linux/Windows desktop suites passed. Browser confirmed cancellation and deletion after correcting the mock's null response handling. Installed WebView2 smoke did not complete the script-dialog confirmation; package withheld. Replaced it with revision-scoped in-app Confirm/Cancel. Installed regression pending.
- LFMA-003: directly verified actual saved shape selection on reopen, direct drag, undo/redo and vertex editing in release Chromium and installed Windows WebView2. Shared semantic transform still shows a review; preview hit-target retest and actual Windows 11 laptop acceptance remain pending.

See [manual acceptance fixes](MANUAL_ACCEPTANCE_FIXES.md) for exact CI evidence and the limitations.

**Final release browser checkpoint — `dfaf1e6e`.** [Run 52198509352](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52198509352) passed LFMA-001, LFMA-002 and LFMA-003, plus the pre-existing vector/chronology/raster smoke and dense vector browser workload. The clean in-app confirm/cancel, same-frame non-overlap of the preview controls with the instrument, and stored geometry after reopen/drag/undo/redo/node edits are verified on this release WASM. Hosted native retest is still gated on [Windows run 52198509348](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52198509348); the user's laptop acceptance remains open.

**Final LFMA disposition:** LFMA-001, LFMA-002 and LFMA-003 are **corrected and verified in release browser and hosted native WebView2**. The independent native CI smoke, source `dfaf1e6e2d6c1eced231fb7da4fd97fce24f2601`, [run 52198509348](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52198509348), recorded `07-VECTOR-ACCEPTANCE` PASS and nine successful smoke records. See [manual acceptance fixes](MANUAL_ACCEPTANCE_FIXES.md). The actual user's Windows 11 device, display scaling, pen and native Mica remain open manual gates; no earlier LF06 unresolved finding is implicitly closed.
