# Performance baseline and Phase B isolation

## Phase B · Gallery build scope

[CI 50850945486](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50850945486) passed a locked release Trunk build and verified that the gallery title and component/gallery CSS files are not present in the production bundle. The isolated gallery's release WASM is 1,690,801 bytes, generated token CSS 8,974 bytes and control CSS 11,528 bytes. These are exact standalone artifact sizes, not incremental product overhead or process memory measurements. See [artifact record](phase-b/ci-record.json). No new runtime dependency was added. The branch's production entry, existing stylesheet, lockfile, native code and module sources remain byte-identical to Phase A. No new device-level CPU, RAM, GPU or frame-time measurements were made; retain the production baseline below for paired Phase C/D measurements.

## Phase A · Production baseline

The comparison uses existing CI evidence rechecked against GitHub job logs and archive digests. [Raw samples and SHA-256 digests](phase-a/ci-samples.json) preserve the measured values. [Previous build](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50787554462) was `edd85cf`. [Current build](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50794103815) was `d15020c`. Its direct child `3cb32ea` changed only four Markdown files. No app resources change in Phase A.

## Release WebAssembly with synthetic IPC

Headless Chromium 161.0.8219.4 on Ubuntu 22.04. See [probe](verification/measure_ui.py) and [workstation record](WORKSTATION_VERIFICATION.md). Each build measured seven default reloads until a nonempty path, five seconds of browser process CPU per mode and 20 palette opens to the next animation frame callback. Summed RSS counts shared pages multiple times. Timings include scheduling and exclude presentation. Performance mode was enabled after the reload samples.

| Metric | Previous | Phase A baseline |
|---|---:|---:|
| Warm reload median | 60.1 ms | 75.7 ms |
| Default idle CPU, single core scale | 0.6% | 0.6% |
| Default summed RSS | 493.4 MiB | 508.6 MiB |
| Default palette p50 / p95 | 4.75 / 7.3 ms | 11.2 / 16.9 ms |
| Performance mode CPU and RSS | 0.4%, 502.1 MiB | 0.2%, 464.9 MiB |
| Performance mode palette p50 / p95 | 5.25 / 7.2 ms | 4.7 / 5.3 ms |
| Timeline, 10,003 events, 20 pans p50 / p95 | 16.65 / 16.8 ms | 16.7 / 16.8 ms |

**Investigate the default palette first.** Its p95 increased by 9.6 ms with displacement off. At 60 Hz a frame interval is about 16.67 ms. This callback metric alone cannot establish a missed presentation. Profile the same keyboard and pointer sequence separately with animation, isolation, current-row scroll reads and shadow paint individually controlled. Keep result sets identical. Compare repeated runs before attributing the increase. Reload also rose 15.6 ms. Separate cache and runner variation from the effect of the UI.

## Independent CSS and optical probes

The fixture measured 26.7 ms median reload, 455.4 MiB summed RSS, 0.8% idle CPU and 6.25/16.7 ms default palette p50/p95. Its HTML bypasses the Rust view. Under forced backdrop repaint the off/on/on/off blocks consumed 470/510/520/410 ms of aggregate browser CPU per 60 frames. Average enabled cost increased from 440 to 515 ms, about 17%. Frame p95 stayed between 16.7 and 16.8 ms. This is a moving synthetic backdrop, not idle cost. Leave the lens opt-in.

## Size evidence

All four current archives matched the published digests. Inspected package listings without installing them.

| Item | Bytes | Meaning |
|---|---:|---|
| Windows artifact ZIP | 5,578,090 | Previous 5,552,354 |
| Windows x64 setup EXE | 5,595,598 | Installer. SHA-256 `5a07af8e645ddc7bac791d7fd431e81abc6455984e5a8a36481a4174f9c35264` |
| Linux artifact ZIP | 7,911,862 | Previous 7,887,998 |
| Debian package | 7,954,928 | Compressed package |
| Linux `usr/bin/loreforge` | 23,474,024 | Executable in the Debian file list |
| Optical PNG + notice | 1,359 + 1,064 | Source copy assets. CSS source is 64,115 bytes |

No new dependency, runtime JSON, CSS, WASM or desktop asset. Installed Windows executable, unpacked resource bundle and separate release WASM sizes are still to be measured.

## Paired profiling still required

Use the unchanged `d15020c` build and the candidate on the same 8 GB integrated-GPU Windows 11 laptop at 60 Hz. Use a disposable Sere Basin copy and a fixed large fixture, same viewport, DPI, power mode, OS and WebView2. Record dataset size and hardware. Alternate order, run normal, performance, Mica-only and optical-only variants. Retain raw samples and screen recordings with build SHA.

| Missing native measurement | Repeatable procedure |
|---|---|
| Cold and warm startup, bundle size | Record process start to first editable focused field, separating first start after reboot from warm launches. Record installed executable, resources and full Trunk output by file |
| CPU, GPU, peak and steady memory | Sample the app and WebView2 tree after settling for 60 s, under load and after 100 open/close cycles. Record private bytes, working set and GPU engine utilization separately |
| Module, panel and search latency | Repeat Wiki → Atlas → Vector → Timeline → Wiki with a safe draft, collapse/restore both sides, run identical hit and miss queries. Measure input to presented result and restored focus |
| Scrolling and input | Replay a fixed article scroll, typing with preview, and a long result list. Record event-to-presentation and frame intervals |
| Atlas, Vector and Timeline | Replay the same pan/zoom, bounded pen stroke, node drag, undo and 10,003-event window shift. Separate interaction time from save and indexing |

For interactive comparisons collect at least 30 operations per condition, report p50/p95, worst stalls and frame misses. Repeat any regression larger than run-to-run variation, inspect allocations and invalidation traces, isolate the responsible change and revert that slice if unresolved. No desktop speedup or absolute native budget is claimed.

## Phase C · Production material adoption

The same `measure_ui.py` probe and bounded 10,003-event timeline test are retained. Compare samples from CI with Phase A only as runner-level indicative data, not a paired device experiment. The initial migration release produced 5,076,816 bytes of WASM, 65,023 bytes of generated JS, 58,523 bytes of layout CSS, 8,993 bytes of generated token CSS and 12,090 bytes of control CSS. This was an intermediate build, not a final packaged executable. Its default reload median was 69.2 ms, palette p50/p95 4.4/16.1 ms, summed browser RSS 514.3 MiB (0.8% CPU); performance mode 4.5/12.5 ms, 466.5 MiB (0.6% CPU). Timeline pan callback p50/p95 was 16.6/16.7 ms. The initial run failed browser lifecycle checks and was not accepted. See [raw CI record](phase-c/ci-record.json) for exact samples; later results are reported below. No new runtime dependency or authored-data format changes were introduced. Keep the native performance comparison open.
