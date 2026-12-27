# Loreforge · Phase 06E stabilization

27 December 2026 · `design/prototype-sage` · **Hold release**

Only Phase 06E was performed. The input was the [bug log](BUG_LOG.md), checked against the [audit](TECHNICAL_AUDIT.md), [architectural risks](ARCHITECTURAL_RISKS.md), [visual verification](VISUAL_VERIFICATION.md), [visual findings](VISUAL_REGRESSIONS.md), [test plan](TEST_PLAN.md), [functional results](FUNCTIONAL_TEST_REPORT.md), [CSV](TEST_RESULTS.csv), [regression](REGRESSION_REPORT.md), [stress plan](STRESS_PLAN.md), [stress](STRESS_REPORT.md), [performance](PERF_REPORT.md), [endurance](ENDURANCE_REPORT.md) and handoff. The earlier performance record measures chronology only. The first nine incoming CSV results lacked a separate status column value. LF06-042 restores the omitted field from their explicit historical results. They contribute zero new passes here.

## Recovery before remediation

**LF06-040 · Critical.** The incoming 06D tree at `ea58a2e305ebda48d7790ec2375c2149c73124f6` contained nine files. Its 06C parent `00e4d1d9b7157239fcb2ed07af03d0ef1b824a8b` contained five. Each snapshot omitted its parent's other files, including the build inputs. This was a repository publication failure. There was no evidence of damage to user workspaces.

[Recovery d781822](https://github.com/Lein-zu/Wiki-test.-/commit/d78182241643c5c8b386b61dcf258d0a65515f48) restored the complete [06B tree](https://github.com/Lein-zu/Wiki-test.-/tree/c420c4934d2c2f01afb8306ba9bbc7d5e2373788), retained the later reports and data, and preserved the successive bug log and handoff sections. The recovered tree contained 324 files. For each subsequent publication the complete recursive blob manifest was compared with the previous manifest plus the intended edits before a conditional, fast-forward ref update. The CI sentinel catches missing release inputs when invoked. It cannot protect a change that deletes the workflow itself.

The [workflow correction](https://github.com/Lein-zu/Wiki-test.-/commit/315ebf59cb9055b119e92a2305587f591deb7ad8) adds both shared kit dependencies to production triggers. Experimental push jobs run checks without invoking the installer tools. The separate production presentation workflow still builds and exercises release WASM. The materials workflow compiles unbundled Tauri binaries for paired measurements. No automatic release, installer or merge was requested.

## Corrections and retest map

Paths below start in `rust-app/` unless rooted in `design/`, `tools/` or `.github/`. Each entry gives the cause, change and the regression that exercises it. The [current dispositions](BUG_LOG.md#phase-06e-disposition) distinguish bounded results from remaining platform and measurement work.

### High impact and document safety

| ID | Cause and correction | Targeted verification |
|---|---|---|
| LF06-001 | Saved transaction history bypassed live knots. `src/atlas_ui/vector.rs` now routes toolbar and shortcuts through `can_step`, `step_point` and `history_vector`. Complete knots move between stacks. New input invalidates redo. | `tests/vector_browser_smoke.py` uses Polygon, Ctrl+Z to empty, Ctrl+Y, Back one point, Shift+Ctrl+Z and branching. It then resumes and finishes a separate pen sketch through the real Rust bridge. |
| LF06-002 | The canvas included margins and captured pointers could leave the sheet. `vector/tools.rs` bounds starts, handles and drag translations. `vector/render.rs` clips paint and gestures. `core/src/atlas/vector/edit.rs` checks changed geometry without tightening decoding of old documents. | Ctrl-click a fitted margin. Run `core/tests/vector.rs::path_edits_enforce_extent_without_breaking_legacy_files` and normal rectangle, pen, Bézier, nodes and history smoke. Physical edge drags at different DPI remain a device check. |
| LF06-003, LF06-012 | Failed I/O latched readiness off and a read in flight allowed early edits. `vector/recovery.rs::Restore` keys replies by session, map and era. It handles read retry separately from a failed conditional write. The latter keeps the previous digest and the live sketch. Editing gates include the dock, commands and pointer path. | Inject one pre-read and one pre-replace failure. Check the locked picker and controls, retry on the same identity and verify unlock. Delay a real saved sketch read, attempt early input, then resume and finish. An ambiguous post-commit response or a persistent external conflict still needs manual reconciliation. |
| LF06-013 | A cached clean IPC value could precede a dirty edit. `src-tauri/src/close.rs` and `close_probe.js` request current state at close, block fresh input during clean acknowledgement, accept one ticket and prompt on missing or late replies. No workspace lock is taken. | Rust ticket race test, Node page/IPC matrix, real vector preview pending attribute and a hosted clean-close check. The warning buttons and dirty-close race on the target device remain mandatory. |
| LF06-014 | Rename only revalidated the source after publishing the destination. `core/src/store.rs::finish_move` checks that the new copy still matches before deletion. Unix directory barriers protect publication ordering. Ordinary Markdown saves and moves report sync warnings. | `publication_tests` injects a changed original before publish and a missing or changed destination before cleanup. It checks bytes and temporary-file cleanup. External writes after the final check, actual power interruption and Windows filesystem durability remain open. |
| LF06-020 | A failed restoration of opacity could still report disabled. `src-tauri/src/materials.rs::apply` reports unavailable for failed solid restoration or a failed reset after successful installation. Preserve the opaque fallback for unsupported DWM. | Mock successful, unsupported, controller-error and rollback-error paths. Hosted Windows fallback and displacement are separate from Windows 11 Mica acceptance. |

The compatible sketch, gesture and picking mechanics and Rust tests were adapted from [Loreforge revision 64c5c3e](https://github.com/Lein-zu/Wiki-test.-/commit/64c5c3edb7880f6b12acebcab8d4ebf1dee94841). The Sage shell, existing portable documents, business services and approved prototype remain the reference. No document migration or cloud dependency was added.

### Interaction, lifecycle and CI

| ID | Cause and correction | Targeted verification |
|---|---|---|
| LF06-004 | The unfiltered concentration action remained eligible for Enter. `src/ui.rs::App` filters that action and renders a no-results message. | `design/phase04/stabilization.py` enters `zz_no_action_976`, presses Enter, checks the visible empty result and unchanged concentration state. |
| LF06-005 | Only command search received initial focus. `open_menu` captures the trigger and the dialog focuses search or its dismiss control. `cycle_menu` traverses only visible enabled commands. Restore the invoker after dismissal. | Keyboard entry, wrapping in both directions, Escape and return to the invoker in four menus plus command search. Added a same-trigger double activation check after the paired run exposed a toggle regression. |
| LF06-006 | A hidden panel could still consume arrow keys. `src/presentation.rs::Side` uses one availability predicate for keyboard, pointer and focus. It publishes current width, limits and disabled state. | Change each width by 10 px, reverse, collapse, send a synthetic arrow and compare the value. Check compact reveal and disabled state. |
| LF06-007 | Existing 06B weekday contrast adjustment retained. | Compare production calendar captures with the verified 06B treatment. Native high contrast and Narrator remain open. |
| LF06-008, LF06-011 | Almanac remount discarded the cursor and the day only had a CSS class. `ChronologyPanel` owns the cursor and selected calendar, with a workspace generation reset. `Almanac` restores the select and publishes pressed state. | Choose a day, advance one page, pick a new day, leave for Timeline and return. Verify heading and day state. This fixture contains one calendar. |
| LF06-009, LF06-010, LF06-040 | Missing trigger paths and a report-only geometry comparison could land untested code. Added `tools/check_release_tree.py` and `design/phase04/acceptance.py`. All expected states, dimensions and ten shared geometry samples must agree. | CI checks the tree and both shared Rust sources in all three trigger lists. Negative tests reject one pixel of displacement, a missing state and a page exception. The real reports contain 33 captures with ten boxes each. Matching absent boxes are included. This gate does not certify interior content. |
| LF06-015, LF06-016 | Outline-only picking made an unfilled region hard to reacquire. Drag state could outlive pointer capture. Separate `scene::pick` from paint hit testing, return to Select on creation and abort on loss of capture or blur. | Rust winding and open-contour test. Browser exercises selection, shared node edits, a blurred rectangle gesture with no undo record, restored sketch finish and automatic Select. |
| LF06-017, LF06-018 | Pending preview was omitted from the route lock and two independent focus flags could diverge. `AtlasState` mirrors preview state into the editor and guards empty-map selection too. `Studio` synchronizes the shared canvas flag, including dock exits. | Attempt a map or Wiki switch in preview and verify the controls unlock on Cancel. Inspect focus via the era validity action. Native receipt lifetime after cancellation remains a separate measurement. |
| LF06-021 | A bounded cache alone allowed overlapping encodes on resize. `assets/phase05/lens.js::attachLens` waits for the active encode per surface and drops superseded sizes before allocating another canvas. | Delay the encoder across 41 sizes. Require one blocked encode, two overall, last size active, then zero remaining lens URLs. Preserve the original 40-cycle reopen check. |
| LF06-022 | Eviction closed a tile, while a disposed owner or late reply could leave closure to garbage collection. `vector/render.rs` now closes cached, replaced and late bitmaps and skips inactive Atlas painting. | `bitmap_release` uses a real browser ImageBitmap per simulated tile, holds one completion through map teardown and checks one close before release and two total. This isolates ownership, not process memory slope. |
| LF06-026 | Storage errors were silent. `Layout` distinguishes absence from unreadable preferences, skips overwriting on initial read and surfaces write failures in Settings. | Inject quota denial, change typeface, assert warning, restore storage and verify a successful second write removes the warning. No draft keys are changed. |
| LF06-029 | Duplicate vertical offsets made timeline cascade order significant. `style.css` now defines a single base and instant offset. | The release build compares all five shared CSS assets to the approved originals. Compare rendered timeline states and the selected caption check. Other adapter overlap remains under review. |

### What the rendered comparison establishes

The 06E comparison used both the approved HTML and release WASM with isolated fixtures. The 1440×900, 1120×760 and 900×640 captures cover all eight routes, plus eight concentration views and Wiki Commands. I inspected paired renders, including compact views. The percentage is the fraction of viewport pixels with any differing RGB channel. A smaller number alone does not establish a better design. Fixture content, camera, selection, filtering and navigation state can all alter it.

| ID | Earlier → revised difference at 1440×900 | Observation and remaining review |
|---|---|---|
| LF06-030 | 13.64% → 13.02% | `WikiExplorer` puts the article list ahead of administrative tools. Rename is a disclosure in `ArticleEditor`. The sample still has a flatter list and a less detailed inspector than the reference. |
| LF06-031, LF06-032 | 48.01% → 46.27% | `MapSettings`, `FeatureInspector` and `Viewport` expose layer visibility, prioritize the selected place and combine the collapsed coordinate tools and ruler readout. The marker seals, zoom and label positions still differ. Verify identical raster, transform and symbol metadata before changing the renderer. |
| LF06-033, LF06-034 | 39.60% → 35.99% | `Studio` shares the breadcrumb toolbar with the actions. `Objects` exposes a paged list and layers in the explorer. The geometric inspector stays on the right. Labels on upper bounds, the selection rectangle and the off-by-default grid differ from the prototype's node state. Authored styling and snap behavior were preserved. |
| LF06-035, LF06-036 | 22.94% → 22.92% | Timeline captions gain a bordered background, selected outline and inward alignment near the right edge. Compact filters preserve access to exact tick ranges. Multiple rows still displace the chart, and the reference carries more date context. At 900 px the difference increased from 23.52% to 23.62%. Dense labels and track ordering remain open. |
| LF06-037 | 20.14% → 8.78% | Navigation now shares the month header. The weekday row and grid move up. At 900 px the difference fell from 19.78% to 5.73%. Inspect the calendar definition, observance placement and inspector separately. No date arithmetic changed. |
| LF06-038 | 6.69% → 5.89% | `SettingsScreen` restores a pressable raised specimen, an editable recessed sample, paper text and the material fallback explanation. The text describes actual product settings. |
| LF06-039 | Separate state captures | The capture harness writes `settings-hover.png`, `settings-pressed.png` and `wiki-reveal.png`. Rapid movement, interrupted transitions and platform compositing still require additional observation. |

The comparison starts with the [first editor correction](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52092667074) and ends with the [revised Atlas and shell run](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52093759398). Workspace and onboarding differences remained 10.39% and 2.24% at 1440 px. No prototype assets were edited.

## Failure history and evidence provenance

- [ede6270](https://github.com/Lein-zu/Wiki-test.-/commit/ede62702a34460feeda1d36273907fc622719387) passed the [initial Rust suite](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52092667076) and the vector fault-injection test. The earlier 06C/06D records are historical inputs only.
- [f32d7be](https://github.com/Lein-zu/Wiki-test.-/commit/f32d7beed9608fb9cd3fd3150602173f7d790aaa) exposed two problems. The [comparison test](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52093201090) matched both the Edit menu and the article Edit button. Scoping the locator to the menubar corrected the harness. [f5f35e3](https://github.com/Lein-zu/Wiki-test.-/commit/f5f35e3083883b9d63468a040d48a29c8bc46abf) passed the corrected comparison.
- **LF06-041** was a genuine regression introduced in the focus change. The [paired test](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52093201163) activated File 30 times programmatically. The opener now always set the name and left the modal scrim intercepting the next pointer click. It failed again on [f5f35e3](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52093759372). The corrected menu handler closes an already active menu. The independent two-click test in `stabilization.py` and the original 30-activation loop exercise that contract.
- **LF06-042** affected only the historical record. The [schema repair](https://github.com/Lein-zu/Wiki-test.-/commit/2497cf044c66b13a7815ce77e2a3d042e98f4a22) inserted exactly nine `Pass` fields for 06C-001 through 009. Each actual-result field explicitly said Passed. Removing those nine insertions reproduced the input bytes including CRLF. The other 18 rows stayed unchanged, five blocked and thirteen not executed. A locally faulted CSV failed validation at row 2. `tools/check_release_tree.py` checks all 27 IDs, evidence, status and field count.

## Final regression record

The application revision is [5c6deedcab3b98f9d6e547a9c6526623c9dc4d69](https://github.com/Lein-zu/Wiki-test.-/commit/5c6deedcab3b98f9d6e547a9c6526623c9dc4d69). Later test-only revisions use the same frontend, Rust core, desktop host, lockfile and production assets. No Rust toolchain or usable Chromium binary was present in the working shell. Rust and browser execution used isolated GitHub-hosted runners. Local checks used Python and Node. All service fixtures use synthetic or disposable data.

### Final suite completion

- [Desktop suite 52094364897](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52094364897): all four jobs passed, including the hosted Windows and Ubuntu desktop jobs, chronology and RustSec. The Linux job recorded 114 executed passing tests and nine ignored cases. The Windows job recorded 107 executed passing tests and nine ignored cases. Counts include all test invocations, not unique requirements. Format, locked native/WASM lint and desktop IPC passed. The RustSec pass retains the warning qualifications in LF06-028.
- [Presentation suite 52095052467](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52095052467) at `b16a5f53c12d0b3cac7fa19f29d045c5e8656086`: passed. The final test-only changes correct the layer-label locator, call the storage method with its proper receiver and use valid PNG fixture bytes for the delayed bitmap lifetime test. Its archived phase04-report.json records all 33 capture states and no page errors; Atlas, chronology, vector and stabilization smoke checks passed. These are bounded browser/bridge checks, not laptop acceptance.
- [Materials suite 52094364922](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52094364922): all five jobs passed. The actual hosted Windows Server 2022 record (`desktop-materials`, artifact 17969969739) contains six candidate launches, each using opaque fallback, WebView2/Edge 131, and six successful clean WM_CLOSE exits. Candidate first launch was 1067.62 ms; five warm observations had a median of 947.31 ms. This verifies the fallback and clean close under this host, not native Windows 11 Mica or dirty-close recovery. Browser optical/lifecycle checks and Windows/Linux displacement probes passed.
- The final source revision differs from the verified application revision only in tests and records. No installer was built in Phase 06E.

### Targeted performance observations

The [native vector job](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52094833466/job/161081877081) at `2497cf044c66b13a7815ce77e2a3d042e98f4a22` ran the existing release tests `dense_semantic_roads` and `desktop_route` separately. Each generated 30,000 ten-vertex features distributed across twelve layers. The runner reported Ubuntu 22.04, Linux 6.8.0-1077-azure x86-64, Xeon Platinum 8573C, four logical CPUs, 15,987 MiB memory and Rust 1.100.1.

| Observation | 06E result | Interpretation |
|---|---|---|
| Core parse, spatial index, one full semantic move | 431.53 ms, 89.84 ms, 194.77 ms | Historical 06D reference 2,400, 464 and 1,770 ms respectively. The hosts and build conditions differ. No speedup is attributed to these changes. |
| Core high-water RSS | 233,596 KiB, about 228.12 MiB | Similar magnitude to the reported 228 MiB. Process scope excludes the webview. |
| Workspace open and restart | 635.20 and 682.19 ms | Native service path with a temporary workspace. Restart token and reconstructed document matched. |
| Five sequential plan and Apply operations | 33.66 ms median, 280.04 ms maximum | First plan took 4.75 ms and first Apply 275.29 ms. Five samples cannot establish a stable tail percentile. |
| Undo, redo and save | 56.63 ms, 56.44 ms, 1,127.33 ms | Saved bytes exactly matched the reconstructed document. Peak workspace-test RSS 261,616 KiB. Follow up on first Apply and save latency under LF06-023. |
| Chronology at 100,000 events across two documents | 69.27 ms validation and 24.53 ms indexing | [Dedicated hosted job](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52094364897/job/161080337088) ran 10k, 50k and 100k in debug and release. Comparable 06D release values were 51.15 and 23.48 ms. Both remain below 500 ms. A single shared-runner measurement cannot establish a regression or its absence. |

The separate Chromium benchmark uses one layer and visual gestures. It does not exercise the above storage transaction. The [paired materials browser run](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52094364922/job/161081465636) compares to the pinned Phase 05 fixture at `f9326ea2a3401d18fa7d8c92b48496beb3a9a698`. Median process-tree PSS was 304,070 → 330,708 KiB (+8.76%), median reload 182.6 → 192.5 ms, menu p95 16.8 → 16.9 ms and switch p95 16.8 → 16.8 ms. The PSS change falls within the 10% paired budget for that fixture only. Callback intervals are not GPU frame times. The lifecycle test reported no page errors or unexpected requests, no opaque startup pixel change, zero additional encodes across 40 repeated menu cycles and exactly two encodes across 41 overlapping sizes.

### Reproduction

Use the [existing setup](TEST_PLAN.md#setup) with the new test revision in place of the audit pin. The Linux browser job installs Chromium through Playwright 1.52.0 and Pillow 11.2.1 and verifies wasm-bindgen 0.2.130 before building. Use the pinned Rust 1.100.1 toolchain, WASM target, native WebView dependencies and a clean local checkout. Run at repository root. No packaging command is required.

```bash
set -euo pipefail
export RUSTUP_TOOLCHAIN=1.100.1
python3 tools/check_release_tree.py
python3 design/phase04/acceptance.py
node rust-app/tests/close_probe.cjs
bash design/phase04/build.sh
(
  cd rust-app
  cargo fmt --all -- --check
  cargo test --locked -p loreforge-core
  cargo test --locked -p loreforge-core --no-default-features --lib
  cargo clippy --locked -p loreforge-core -p loreforge --all-targets -- -D warnings
  cargo clippy --locked -p loreforge-ui --target wasm32-unknown-unknown -- -D warnings
  cargo test --locked -p loreforge
  cargo build --locked -p loreforge-core --example vector_bridge
)
python3 design/phase04/compare.py
python3 rust-app/tests/chronology_browser_smoke.py
python3 rust-app/tests/atlas_browser_smoke.py
LOREFORGE_VECTOR_BENCH=1 python3 rust-app/tests/vector_browser_smoke.py
(
  cd rust-app
  cargo test --locked --release -p loreforge-core --test vector dense_semantic_roads -- --exact --ignored --nocapture --test-threads=1
  PROFILE_N=30000 REPS=5 cargo test --locked --release -p loreforge-core --test vector desktop_route -- --exact --ignored --nocapture --test-threads=1
)
```

Require the expected test names and nonzero counts for both ignored vector cases, complete captures, no script errors and preserved bytes after restart and save. The native measurement harness is restricted to disposable GitHub-hosted runners. Keep the archive of real test output distinct from manual acceptance. No extended endurance campaign was repeated.
