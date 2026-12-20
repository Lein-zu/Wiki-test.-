# Performance baseline • Phase 2

20 December 2026. Preserve this baseline before changing the application. The available evidence establishes a source-equivalent CI reference, historical core and renderer measurements and repeatable layout calculations. Native timing collection remains open. Do not treat it as a passed performance gate.

## Evidence chain

GitHub comparison [d70e376 → 5a13330](https://github.com/Lein-zu/Wiki-test.-/compare/d70e3760b0bba22acaaa852a6969cd575f3d0062...5a13330665326bba99057a63a44dd1f935af6aee) changes rust-app/AUDIT.md only. [5a13330 → b7b8045](https://github.com/Lein-zu/Wiki-test.-/compare/5a13330665326bba99057a63a44dd1f935af6aee...b7b8045a163a177901bb04a9aa8022173692ccf0) adds 25 design files. Thus the production application and lockfile match [desktop run 50549675516](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50549675516) at d70e3760b0bba22acaaa852a6969cd575f3d0062. Use b7b8045a163a177901bb04a9aa8022173692ccf0 as the original-interface checkout. Preserve the original binary when comparing platforms.

Rechecked the run, four successful jobs, installer artifact metadata and three job logs through GitHub. The current desktop execution environment disconnected. No new Cargo run, locally rendered browser session or native build occurred here. The checked-in Phase 2 probes are outside production and did not run in that earlier CI.

### Direct observations from matching CI

[Chronology release log](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50549675516/job/155975715349), ubuntu-22.04, Rust 1.100.1, locked release, one sample per row. Times in milliseconds. Queries return 80 rows each and dates resolve 500 active records each. The largest case first rejects a single oversized document and alternates between two indexes.

| Events / documents | Validate | Index | 1,000 queries total | 200 atlas dates total |
|---|---:|---:|---:|---:|
| 10,000 / 1 | 12.740 | 3.199 | 1.199 | 32.266 |
| 50,000 / 1 | 35.360 | 13.150 | 1.362 | 32.070 |
| 100,000 / 2 | 69.145 | 23.965 | 1.337 | 31.752 |

The 10k fixture opened in 83.635 ms, journaled one edit in 232.686 ms and saved in 457.200 ms. Release test process VmHWM reached 200,768 KiB. This process includes synthetic data and storage work. Keep debug numbers separate.

[Linux desktop log](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50549675516/job/155975715538) records all three browser smoke successes. Chromium 161.0.8219.4, 1280 × 920, release WASM with simulated IPC, 10,003 events, 20 key pans. Median/p95 dispatch to next animation callback was **16.6 / 18.4 ms**. The harness uses the two center samples for median and sample 19 for p95. No compositor trace. [Windows desktop log](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50549675516/job/155975715599) records a successful Windows build. Neither job exercises an installed native UI.

### Historical reference, separate runs

Source [rust-app/AUDIT.md](../../rust-app/AUDIT.md), sections on vector stabilization, integrated measurements and Atlas workloads. Do not combine rows across hosts or infer new regressions from them.

| Scope | Original evidence | Default redesign | Performance mode |
|---|---|---|---|
| Wiki release core, shared Xeon 8573C, 10k articles, 31 samples | FTS p50/p95 20.248/22.450 ms, completion 0.659/1.019 ms, backlinks 13.469/15.977 ms. Single profile reopen + index 1,197.45 ms | Pending | Pending |
| Atlas release core, Debian 13, median of three | 8192 × 6144 import 1.548 s, 21.3 MiB process peak. Multi-era open 18.7 ms, six moves 451 ms, recovery 79.1 ms | Pending | Pending |
| Atlas Chromium 156 mock, 3 × 20 pans | 3,000 labeled markers per era, median 98.7 ms to next callback, labels off 20.2 ms. Keep labels and scale identical in comparisons | Pending | Pending |
| B functional Rust API, Xeon, single sample | Parse 924 ms, index 203 ms, clone + move 726 ms, encode 852 ms, 227.0 MiB peak RSS | Pending | Pending |
| B native workspace service, same synthetic 30k semantic roads, 300k vertices, 12 layers | Open 1,245.99 ms, first durable edit 293.62 ms, 100 edits p50/p95/p99/max 67.90/152.33/337.93/409.75 ms, Save 1,935.68 ms, peak process RSS 254.4 MiB | Pending | Pending |
| Vector mock Chromium 158, 1120 × 760 | 30k decorative paths, zoomed pan callback p50/p95/p99 16.7/16.8/16.8 ms. 105 overlay previews, zero base path strokes | Pending | Pending |
| Installer files per audit, matching CI | NSIS 5,470,527 B, deb 7,834,324 B. GitHub archive metadata is 5,452,970 and 7,791,051 B respectively. Compare extracted installer bytes to installer bytes | Pending | Same binary |
| Installed executable, raw WASM, cold/warm launch, idle/peak tree memory, idle CPU, GPU activity | Unmeasured | Pending | Pending |
| Real input → presented frame, native Atlas/Vector/Chronology, search submit → visible result, idle hidden views and measured usable workspace | Unmeasured | Pending | Pending |
| Palette open → focus and query → results | Absent in original | Pending | Pending |

**Existing risk.** The service p95 already exceeds the B durable edit limit by 2.33 ms before IPC and rendering. Compaction around edit 65 is represented. Preserve the full distribution and report this independently from UI changes. Neither callback time nor core RSS proves compliance with presented-frame or total-process budgets.

## Geometry baseline and projection

[check.mjs](validation/check.mjs) ran here in V8. It tested 196,656 width/task/preference cases including a focus assertion per case and computed the table below. Independent JS model only. Rust parity tests await a compiler. CSS source [style.css](../../rust-app/style.css) uses 16 px rem, main 15rem nav at the modeled widths above 600, 40 px editor padding and a 16 px split gap. At ≤800 panes stack and at ≤600 the nav stacks. Wiki columns are gross pane widths before textarea padding or scrollbar. Current Atlas CSS height is max(320,min(0.62H,850)), which can exceed visible space. Chronology chart max is 58vh and usual Vector height max(460,70vh) outside focus.

The first column models a nominal client size at 100% divided by a scale factor, rounded down. Real OS decorations and display scaling require independent measurement. New columns report center bounds inclusive of internal padding before scrollbars or banners. Split shows combined width before the internal 8 px divider. Height charges 176 px for all sample rows. Modeled layouts are identical in opaque and default mode.

| Nominal width @ scale | CSS W × H | Old Wiki pane | Old Atlas H | New Wiki W | New map W | New split W | New H |
|---|---|---:|---:|---:|---:|---:|---:|
| 1120 @100% | 1120 × 760 | 412 | 471.2 | 586 | 850 | 850 | 584 |
| 1120 @125% | 896 × 608 | 300 | 377.0 | 626 | 848 | 848 | 432 |
| 1120 @150% | 746 × 506 | 466 | 320.0 | 698 | 698 | 698 (one) | 330 |
| 1120 @200% | 560 × 380 | 520 | 320.0 | 512 | 512 | 512 (one) | 204 |
| 1366 @100% | 1366 × 768 | 535 | 476.2 | 832 | 832 | 832 | 592 |
| 1366 @125% | 1092 × 614 | 398 | 380.7 | 822 | 822 | 822 | 438 |
| 1366 @150% | 910 × 512 | 307 | 320.0 | 640 | 640 | 862 | 336 |
| 1366 @200% | 683 × 384 | 403 | 320.0 | 635 | 635 | 635 (one) | 208 |
| 1920 @100% | 1920 × 1080 | 812 | 669.6 | 1312 | 1312 | 1312 | 904 |
| 1920 @125% | 1536 × 864 | 620 | 535.7 | 1002 | 1002 | 1002 | 688 |
| 1920 @150% | 1280 × 720 | 492 | 446.4 | 746 | 746 | 1010 | 544 |
| 1920 @200% | 960 × 540 | 332 | 334.8 | 690 | 690 | 912 | 364 |
| 2560 @100% | 2560 × 1440 | 1132 | 850.0 | 1904 | 1904 | 1904 | 1264 |
| 2560 @125% | 2048 × 1152 | 876 | 714.2 | 1440 | 1440 | 1440 | 976 |
| 2560 @150% | 1706 × 960 | 705 | 595.2 | 1098 | 1098 | 1098 | 784 |
| 2560 @200% | 1280 × 720 | 492 | 446.4 | 746 | 746 | 1010 | 544 |

At 1366 × 768 a single 832 px article stage with 24 px side insets leaves 784 px before the reading measure. Split with both docks yields 412 px each. Hide the inspector for 544 px per side. A full map stage is 832 × 592 before temporary obstructions. Wider content can use all available space while prose stays bounded. At 1120 × 760 the map inspector becomes temporary. On short windows scroll the temporary panel and condense the command strip. Check actual painted work area by intersecting textarea, preview, map viewport, vector canvas or chart bounding rectangles with the visible client and scrolling ancestors, subtracting the union of occluding overlays, borders, padding and scrollbars once. Record W, H and area separately, plus both halves in split mode. Record alerts and toolbars in each capture.

## Reproduction

Use a disposable original checkout and a separate app-data profile for every fixture. Match [.github/workflows/desktop.yml](../../.github/workflows/desktop.yml) and [build guide](../../rust-app/README.md). Rust 1.100.1, WASM target, Trunk 0.21.14, Tauri CLI 2.13.1, locked release. Run from rust-app in a POSIX shell. Separate process per invocation. Use the same browser/runtime versions where possible and record differences.

```sh
cargo test --locked --release -p loreforge-core --test integrated_scale audit_scale -- --ignored --nocapture
cargo test --locked --release -p loreforge-core --test atlas -- --ignored --nocapture --test-threads=1
cargo test --locked --release -p loreforge-core --test chronology chronology_scale -- --ignored --nocapture
cargo test --locked --release -p loreforge-core --test vector dense_semantic_roads -- --ignored --nocapture
PROFILE_N=30000 REPS=100 cargo test --locked --release -p loreforge-core --test vector desktop_route -- --ignored --nocapture
trunk build --release --locked
cargo build --locked -p loreforge-core --example vector_bridge
python3 tests/chronology_browser_smoke.py
python3 tests/atlas_browser_smoke.py
LOREFORGE_VECTOR_BENCH=1 python3 tests/vector_browser_smoke.py
```

Collect per-process Atlas peaks by running imports_8192_by_6144_raster and atlas_workload separately. Install Playwright and its Chromium runtime as in CI first. Browser harnesses exercise simulated bridges or temporary Rust services. Build the platform bundle with `cargo tauri build --bundles deb -- --locked` or nsis on Windows. Record installed executable and uncompressed WASM bytes separately. Never run benchmarks against private lore.

### Native collection before visual migration

1. For each platform independently record CPU/GPU, RAM, power, OS build, display and refresh, WebView2 or WebKitGTK version, build SHA, lockfile and fixture digest, cache policy and exact client size. Use empty, untouched Sere Basin (37 articles, two maps and chronology), integrated 1k/10k Wiki, Atlas raster and multi-era fixtures, chronology 10k/50k and [A/B/C/D](../../rust-app/docs/vector-editor/delivery.md). Keep mixed C, adversarial limits and real Git conflicts separate. Use disposable controlled data only.
2. Compare original, default and performance settings on matched hardware in alternating order. Include 1120 × 760 and the three display sizes at 100/125/150/200%, recording actual CSS dimensions. Run 20 cold opens with cache state documented and 20 warm relaunches. Time process launch through first responsive editor and first usable loaded content separately. Distinguish fresh profile, filesystem cache and renderer cache.
3. After 30 s settling, sample the app and child WebViews at 1 Hz over 60 s idle, then through the workload and 20 open/close cycles. Record private bytes, proportional memory where available, peak, retained growth, CPU time per wall second and GPU engine utilization. Use Windows process-tree counters and presentation traces or Linux process smaps_rollup and compositor traces. Avoid double-counting shared pages. Mark unavailable GPU counters missing.
4. After five warmups use ≥100 samples per interaction and three 60 s motion traces. Record event input, dispatch, mutex wait, service completion, IPC bytes, DOM-ready and presentation separately. Use the same text queries including empty, accented, common and absent terms. Test article edit and preview, rapid tab switches, split resize, map pan/zoom, vertex drag and durable Apply, timeline pan and dated selection. Inspect inactive draw and request counts after settling. Measure CSS glass off/on on static chrome. Never substitute requestAnimationFrame for presentation.
5. Keep raw rows keyed by run, fixture, variant, mode, scale and operation with monotonic timestamps, sample index, units, result and error. Report nearest rank sorted[ceil(p*n)-1] for p50/p95/p99, maximum, failures and dropped frames. Preserve earlier harness conventions in historical rows. Repeat surprising results under matched conditions.

Carry forward every threshold in vector delivery, including p95 warm interval ≤33.4 ms, p99 ≤66.7 ms, first preview ≤50 ms p95, durable node ≤150 ms p95, B/C incremental private memory ≤512 MiB, total ≤1 GiB, retention ≤32 MiB after 20 cycles, added compressed installer ≤3 MiB and added raw WASM ≤750 KiB. For new UI paths investigate a repeatable >10% median or p95 increase with absolute figures, even below release caps. No lost edits, stale writes, duplicate commits or hidden redraw loops are acceptable. Record a root cause and disposition before accepting regressions.
