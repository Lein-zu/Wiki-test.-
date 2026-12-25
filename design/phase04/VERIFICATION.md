# Phase 04 verification and handoff

The owner-selected Sage prototype remains authoritative. The six production CSS links must be loaded as stylesheets (the normal Trunk build handles this; the standalone test build explicitly converts the Trunk directives). The first harness captures lacked styles because this conversion was absent. Those captures were invalid and were not used for acceptance.

## Measured browser baseline, 36bd045

[Successful browser run](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51714274457) · [Archived screenshots and report](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51714274457/artifacts/17820698076) · [Geometry baseline](geometry-baseline-36bd045.json). Artifact SHA-256: f16ee09066022da7cf3fce1209938768eabe873c234da2d85fa46ef0234ea091 (verified after download).

The release WASM compiled. Chromium compared normal views of all eight modules at 1440×900, 1120×760 and 900×640, concentrated views at 1440×900 and the Wiki command palette: 33 paired reference/production captures, with a difference image for each. No uncaught page errors. The nine shared chrome, workbench, panel, status and first-toolbar geometry measurements matched for all 33 pairs. The editing stage matched for Vector, Workspace, Settings and Onboarding at each normal viewport. Exact pixel equivalence did not hold; the source record contents differed and production has additional genuine controls.

All three existing browser regression suites passed on this revision:

- Chronology: 10,003 events, 20 pans; median 16.65 ms, p95 16.80 ms. Verified bounded event DOM, article links, atlas validity, exact ticks and undo.
- Atlas: binary SVG raster tile, viewport navigation, persistent sketch recovery, marker selection, links, history, search and planar distance.
- Vector studio: disposable native workspace bridge, including selection, editing and history.

[Desktop run](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51714274472): RustSec audit and chronology workloads passed; Windows and Linux jobs stopped at formatting. Native desktop rendering and end-to-end packaging were therefore not established on this revision.

## Visual review of the measured baseline

| Module | Remaining departure from prototype in this run |
|---|---|
| Wiki | No open-manuscript tab strip; slug-focused explorer and sparse synthetic article; editing actions consumed reading space. |
| Atlas | Extra permanent map tool and validity rows; synthetic blank raster, generic feature inspector. |
| Vector | Real practice document differs from prototype territories, real canvas geometry and inspector differ. |
| Timeline | Real virtualized chart remained intact, but filter controls and track label placement differed. |
| Calendars | Calendar had a different period and weekday definition; header and selected-date inspector differed. |
| Workspace | Only current workspace folder card; auxiliary operations in main stage. |
| Settings | Shared palette, typography, spacing and geometry largely match; genuine settings differ from prototype-only demonstration controls. |
| Onboarding | Detailed tutorial rather than prototype welcome sequence. |

Subsequent commits address the tab strip, real archive actions, four-step welcome, floating Atlas instruments, translated comparison fixtures, selected-date inspector, dynamic module headings and reduced chrome. Re-run the workflow on those commits; do not treat the 36bd045 baseline as acceptance of later changes.

The prototype's fictional workspaces and purely simulated edits are not production actions. A production screenshot may legitimately differ in available records, metadata and enabled controls; such differences must be distinguished from actual CSS/layout defects rather than masked. Final visual acceptance requires inspecting the updated captures and the native desktop, including compact panels and interrupted or missing-data states. Phase 05 remains out of scope.

## Record-aligned visual review, d9047db

[Browser run](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51714990684) · [Archived captures](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51714990684/artifacts/17821271875) · [Raw geometry and capture errors](geometry-content-d9047db.json). Artifact SHA-256: 6074abbbb96231f33dd578fa17231d482d5e15fe60d7f7c77b93214a7185a08e (verified after download).

The release build and all three existing browser integration suites passed again. Production received the reference Wiki's article text and the reference Atlas map raster as actual test bridge records. The welcome sequence and workspace folder layouts were rendered in all three viewports. There were no uncaught browser errors; the Timeline comparison was incomplete because the initial translated timeline fixture omitted the category registry required by the chronology engine. The three Timeline normal captures timed out waiting for River Accord; the production integration smoke tests independently passed. The fixture has been corrected to supply category records. The Calendar showed the correct month grid, but auto-scrolling to select the day clipped the heading; comparison capture now restores equivalent stage scroll position.

The reviewed screenshots showed much closer manuscript, map, archive and onboarding surfaces. Atlas marker appearances and management controls, vector practice content and inspector, chronology control placement and calendar inspector content still depart from the reference. None of those differences has been marked as accepted visual equivalence.

## Browser performance and final-stage layout, ff3e0a5

[Browser run](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51715546956) · [Archive](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51715546956/artifacts/17820374030), checksum verified (SHA-256 3ce6d44a83fdf30078bfdf0d69b7ee81dd67aed18df40dbb28877f232f67862d).

All three integration suites passed, including the optional dense vector workload: 30,000 objects / 300,000 vertices, load 574 ms; p50/p95 fit, zoom and drag callback intervals 16.7 ms; zero path stroke calls during drag, 105 preview updates. Renderer PSS was 340,971 kB in Chromium on the hosted runner (not a native desktop memory measurement). Chronology 10,003 events, twenty pans: 16.7 ms p50/p95. Native RustSec, chronology workloads and core integration test stages passed. The desktop job's strict Clippy stage stopped on formatting warnings in the new view macros, corrected in subsequent commits.

The record-aligned screenshot review on this build had no browser exceptions. Stage geometry matched at 1440×900 for Atlas, Vector, Calendars, Workspace, Settings and Onboarding; Wiki was 1 px shorter in the tab strip (subsequently corrected). Timeline still used the invalid test fixture described above, subsequently corrected. The visual gaps remained material: at 1440×900 the raw changed-pixel fractions were approximately 42% Wiki, 48% Atlas, 54% Vector, 48% Calendars, 10% Workspace, 7% Settings, and 2% Onboarding. These include content and control-state differences; no percentage is an acceptance threshold. A test-only vector fixture now translates the reference geometry into actual native transactions rather than comparing the unrelated canal practice map.

## Successful complete comparison, 1e55f57

[Passing release, screenshot and regression workflow](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51715872883) · [33 paired screenshots, differences and report](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51715872883/artifacts/17821072425) · [Committed geometry and pixel metrics](geometry-1e55f57.json). Verified archive SHA-256: 0b66505d0da89c3129e969b74c2eb291962b1a38b8a852d22c110f4218291d31.

All 33 requested comparison captures in the normal/concentrated/command-palette matrix completed with zero uncaught page errors. All ten recorded shared shell/stage rectangles matched at desktop width in all eight normal module states. Every module was reviewed using the actual raster captures. At 1440×900:

| Module | Changed pixels | Visual review / outstanding differences |
|---|---:|---|
| Wiki | 14.3% | Manuscript geometry, heading, divider, quote and ribbon align closely; explorer organization, metadata fields and navigation affordances differ. |
| Atlas | 48.0% | Approved raster now rendered as actual tiles; preserves aspect and coordinate transformations. Marker styling, legend, layer hierarchy and inspector density still differ. |
| Vector | 51.8% | Genuine canal-practice source was still different at this revision; instruments, rulers and stage align, but hierarchy and viewport/selection visuals need more work. |
| Timeline | 22.9% | Corrected fixture yielded actual reference events, track labels and chronological dates. Filter/range controls and event treatments differ; real uncertain-date behavior is preserved. |
| Calendars | 20.1% | Reference month and event names rendered from the calendar engine, selected day is real. Calendar filtering/definition, date conversion and controls differ from the sample. |
| Workspace | 10.4% | Real current/default/practice folder actions use the approved folder-object styles; available records and operations differ. |
| Settings | 6.7% | Approved material palette and settings layout, with honest real settings rather than demo controls. |
| Onboarding | 2.2% | Welcome sequence and art closely align; real navigation, content and practice guidance replace demo-only shortcuts. |

Regression tests passed: Chronology (10,003 events, p50 16.65 ms, p95 16.90 ms); Atlas smoke; real native vector bridge. Dense vector workload loaded in 703.7 ms, fit/zoom/drag p95 16.7–16.8 ms, zero strokes during drag and 105 preview updates. These results are hosted Chromium measurements, not a claim about installed WebView2 performance. No visual acceptance is inferred from these regression outcomes.

Narrow 900×640 and middle 1120×760 review confirmed all ten shell/stage rectangles matched in all eight normal states. That review also identified history reference strings (for example slug:…) appearing as duplicate manuscript tabs; the tab list now resolves history through the existing catalog resolver and deduplicates canonical article IDs, and the Atlas/Wiki browser integration test verifies actual tab navigation.

## Final implementation revision, 68bf9ed

[Successful release build, comparisons and regression workflow](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51716570773) · [33 paired captures and pixel differences](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51716570773/artifacts/17822195508) · [Final raw geometry/pixel metrics](geometry-68bf9ed.json). Artifact SHA-256: 62e9b8ef8ff647b4d7555bd58f7e0169df90ddfdd7f4dfa3b2d54a755ba29b82, verified after download.

All 33 comparisons completed, with zero uncaught page errors. All ten measured geometry rectangles matched for all 24 normal states (eight modules at three viewports). Compared actual rendered output and reviewed the corrected manuscript and native vector document captures at 1440×900, 1120×760 and 900×640. The native fixture created the reference's four territory paths and equivalent quadratic river path through validated New, Plan, Apply and Save operations in the disposable native vector workspace. The corrected tabs use the article resolver, display one tab per canonical ID, and pass the new tab-navigation regression.

| Module | Changed pixel fraction, 1440×900 | Acceptance finding |
|---|---:|---|
| Wiki | 13.6% | Correct tabs, original paper/tokens, real article controls. Explorer and inspector remain visually different. |
| Atlas | 48.0% | Same approved map image, real coordinate-preserving fit. Map markers, scale treatment, layer/control hierarchy and inspector remain different. |
| Vector | 39.6% | Same native path shapes, stroke/fill, and approved ruler styling. Grid, label anchors, selection handles, toolbar and inspector still need visual work. |
| Timeline | 22.9% | Same fictional events, real chronology engine. Timeline controls and event-card layout are not equivalent. |
| Calendars | 20.1% | Same month/day and event data. Controls, calendar definition and inspector are not equivalent. |
| Workspace | 10.4% | Real current/sample/default workspaces using the approved folder material; available records differ. |
| Settings | 6.7% | Approved layout and palette, genuine preferences. Preview/details differ. |
| Onboarding | 2.2% | Original art and four-step welcome reproduced closely, not pixel-identical. |

Latest browser regression metrics: 10,003 chronology events, 20 pans, median 16.65 ms / p95 17.0 ms; dense vector workload (30,000 objects / 300,000 vertices), load 906.9 ms, fit/zoom/drag p95 16.7–16.8 ms, zero strokes during drag, 105 previews. All tests passed. Host renderer PSS 339,197 kB; native desktop memory and latency remain unmeasured. The load varied across hosted runs; these measurements establish observed behavior rather than a guaranteed speedup.

[Native desktop workflow](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51716570715): the Linux formatting, core tests, strict Clippy, and native desktop IPC tests completed successfully at time of handoff, together with the RustSec and chronology workload jobs. Windows verification and packaging were still in progress. Installed Windows/WebView2 visual inspection was not performed.

**Status: Phase 04 implementation committed; visual acceptance remains open.** The differences above must be resolved and verified before moving to Phase 05. The 33-state browser matrix does not cover every production loading/error/empty condition or the native desktop compositor. No advanced material integration or change to main was performed.
