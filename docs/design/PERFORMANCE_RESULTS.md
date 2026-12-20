# Phase 3 — performance and verification results

Date: 2026-12-20 (America/Bogota). Baseline: [PERFORMANCE_BASELINE.md](PERFORMANCE_BASELINE.md), original production revision 5a13330665326bba99057a63a44dd1f935af6aee (historical evidence); Phase 2 handoff e7e5d1dc4e7e9102318eaf35fd7fb0fd1afd032b (same production source).

## Executed locally

| Test | Actual result | Scope |
|---|---|---|
| Node docs/design/validation/check.mjs | PASS, 196,656 policy cases; 15 color ratios | Phase 2 **independent model**, not production layout measurements |
| Python py_compile rust-app/tests/*browser*.py docs/design/verification/check_css.py | PASS | Python syntax only; not test execution |
| Original upstream logo svg_audit.py, svglib.py and stats.json fetched at 9e92d677c1c4b971c13f492d62d81a3de7d27442, inspected then executed | 100/100 heuristic, 28 anchors, 0 findings, 2 flat colors, 0 gradients; [raw JSON](verification/logo-audit.json) | SVG structure and geometry; not legal clearance |
| PNG and ICO decode with Pillow, manual size-sheet inspection | 32/128/256 PNG RGBA; 16/24/32/48/64/128/256 ICO; [size sheet](verification/icon-size-check.png) | Local logo pixels, not native taskbar capture |
| Playwright production CSS fixture invocation | BLOCKED: missing /tmp, then with TMPDIR in workspace Chromium launcher reported /usr/lib/chromium/chromium not found | No browser measurements/screenshots from this invocation |
| cargo / rustc / trunk discovery | Unavailable locally | Build, fmt, clippy, core/native tests, packaging and release-WASM tests remain unexecuted here |

The browser fixture is explicitly synthetic HTML exercising production CSS against representative structures. CI also captures live Leptos/WASM DOM with simulated IPC. Both are distinct from native WebView rendering.

## Benchmark matrix

Original figures below are historical, drawn from the baseline and its documented conditions. No equivalent Phase 3 paired measurements were possible. Do **not** interpret these as an improvement, regression, or pass against thresholds.

| Metric | Original | Redesign default | Performance mode |
|---|---|---|---|
| Wiki 10k FTS core p50/p95 | 20.248/22.450 ms | Not measured | Not measured |
| Atlas 3000 labels, mock pan median | 98.7 ms; labels off 20.2 ms | Not measured | Not measured |
| Vector 30k/300k service durable edit p95 | 152.33 ms (over prior 150 ms threshold) | Not measured | Not measured |
| Vector mock pan p50/p95/p99 | 16.7/16.8/16.8 ms | Not measured | Not measured |
| Chronology mock pan median/p95 | 16.6/18.4 ms | Not measured | Not measured |
| Core peak RSS, vector service | 254.4 MiB | Not measured | Not measured |
| NSIS and Debian installer bytes | 5,470,527 / 7,834,324 | Not measured | Same binary once built |
| Cold/warm startup, idle/peak app/WebView memory, idle CPU/GPU | Original unmeasured | Not measured | Not measured |
| Actual input-to-present, search result latency, command palette | Original native unmeasured, palette absent | Not measured | Not measured |
| Effective workspace area | Static original estimate, see baseline | CSS fixture pending CI; native unmeasured | Native unmeasured |

No new Cargo dependencies or native services. No file I/O per palette query; bounded lookup against loaded records. No blur filters on live content. Performance mode removes flyout shadows and selection drop-shadow, and animations. Guarded vector frame/gesture effects avoid drawing while Atlas is hidden; retained index logic, path caching and camera transform. Unsampled effects: inactive chronology/raster subscriptions, the cost of layout ResizeObserver, CSS restyle on appearance changes, repeated query scan of large loaded datasets, localStorage writes during width slider motion. The prior p95 exceedance is not resolved by shell changes.

## Reproduce

Run the existing locked desktop workflow (Ubuntu 22.04 and Windows 2022) as-is, with Rust 1.100.1, Trunk 0.21.14 and Tauri CLI 2.13.1. The new independent design-css job runs the existing policy model and production CSS fixture at 1366×768, 1920×1080, 2560×1440, 1092×614 and 683×384 CSS-pixel viewports. It uploads screenshots and actual visible rectangle JSON when successful. Release WASM harnesses capture Wiki, Atlas, Vector and Chronology screenshots to their own artifact on Linux. None of these is a native WebView2/GTK measurement.

Use baseline steps with identical data and hardware for original/default/performance. Track exact OS/display scaling, cold and warm timing, memory process tree, GPU, direct input presentation, screen area and installer sizes. Preserve the vector benchmarks and service thresholds. Native Mica remains disabled until isolated testing proves supported host alpha, composed contrast and acceptable costs. Follow-up must inspect actual CI results and evaluate the desktop on the user's Windows machine. No invented measurements or completion claim.

## GitHub Actions observation (first implementation commit)

Commit [e2d3ecb31d8083da6d780487122898e28a9e8ba2](https://github.com/Lein-zu/Wiki-test.-/commit/e2d3ecb31d8083da6d780487122898e28a9e8ba2) triggered [desktop workflow run 50625535035](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50625535035), run number 23. It returned completed/failure. All five jobs (CSS fixture, Ubuntu desktop, Windows desktop, chronology workloads, RustSec) reported failure with **zero available step summaries**. Job log requests for the CSS, Ubuntu and Windows jobs returned HTTP 404 BlobNotFound. Artifact listing returned empty. Therefore neither a compile failure nor an infrastructure/billing cause can be established from the retrieved evidence. No successful test or rendered browser screenshot can be inferred. Repository readback verified all 25 implementation tree entries against the written content/blob SHAs.

Follow-up implementation commit [e680b29eb21f0288ce73c0e7c97a17084c0afef2](https://github.com/Lein-zu/Wiki-test.-/commit/e680b29eb21f0288ce73c0e7c97a17084c0afef2) triggered [run 50625807196](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50625807196), workflow run number 24. Again all five jobs completed/failure, CSS job steps empty, CSS job logs 404 BlobNotFound, artifacts empty. Verified all seven follow-up file contents by pinned GitHub readback. The second run supplies no build, layout or benchmark results, and the underlying failure reason is still unknown. Phase 3 remains unverified; no Phase 4 was started.

## Phase 4 evidence · 2026-12-20

Compared Phase 3 handoff 09f4841 to [32696c5](https://github.com/Lein-zu/Wiki-test.-/commit/32696c51b98dd08892acf1fdc96ee9cddee242d8). [Run 25](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50629123866) failed. All five job step lists were empty, each log request returned HTTP 404 BlobNotFound and the artifact list was empty. There is no measured build, UI latency or installer result from that run.

| Comparable observation | Handoff | Phase 4 default | Phase 4 performance |
|---|---:|---:|---:|
| Raw production style.css bytes | 33,987 | 34,924 | Same file |
| CSS gzip bytes, Python gzip.compress with mtime=0 | 7,551 | 7,737 | Same file |
| Opaque dark secondary on selection | 4.40:1 | 4.55:1 | 4.55:1 |
| Close-warning IPC concurrency by source inspection | No explicit limit | One in flight | One in flight |
| Hidden raster detail tile enumeration | Remains subscribed | Early return | Early return |
| Collapsed Wiki mentions | Resolves prose | Early return | Early return |

File sizes describe source only. The two modes share all source code. No runtime or binary cost follows directly from the CSS delta. Measure both hidden idle and reactivation. Removing hidden tile nodes can increase return-to-Atlas requests. Visible drawing, tile caps, gesture overlays, spatial refit and native receipts keep their existing paths. Timeline suppresses hidden visible-row evaluation but retains document state. Other reactive subscriptions may still execute. Measure drag, return to tab and large text input in addition to first load.

The independent Phase 2 Node model ran 196,656 cases. Its 1366 × 768 default Wiki example budgets 832 px across the center versus the legacy 535 px per split pane. This is an arithmetic example with different arrangements. No gain in actual visible surface is established. Production can stack Split below 808 px of article body while preserving manually revealed panels. The model instead prioritizes reserving horizontal Split. Record real scroll owners, headers and clipped rectangles with the CSS fixture and production WASM before estimating usable area.

The original/default/performance runtime matrix above remains open for both OS hosts. Follow [baseline conditions](PERFORMANCE_BASELINE.md) with a clean empty workspace, fresh sample and matched Wiki, Atlas, vector and chronology stress workloads. Keep the pre-existing 152.33 ms service p95 overrun separate. Include CPU/GPU, process-tree memory, startup, input-to-present, search and palette, installer and executable size. No production timing, native material cost or hardware regression verdict is available.

## CI retry · run 27

[Run 27](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50636174744) completed the Linux desktop job successfully at 5d30348. The Debian bundle reported 7.54 MiB. The Chromium chronology smoke reported 10,003 events and 20 pans, median 16.65 ms and p95 16.8 ms callback intervals. Atlas and vector smoke passed. These are synthetic browser measurements. No paired native latency or memory comparison is available. Windows packaging passed in [run 26](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50634036626) at the same production code revision. The earlier failed runs remain in the historical record.
