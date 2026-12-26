# Phase 06D · Reproducible stress plan

Tested source is 06c12336e12184c840e7c0e46efe98c82fcf7126 on experimental branch `design/prototype-sage`. This is a test-only phase. Do not change application behavior here.

## Safety, prerequisites and stop rules

- Use a fresh CI runner or disposable VM and a generated workspace under its temp directory. Never open the user's real lore, synced folder, existing Git checkout or production workspace.
- Pin commit, Rust 1.100.1, Cargo.lock, OS image, CPU/memory limit, build profile, browser and WebView2 version. Record energy/power mode and device scale. Run small stages first and preserve each workspace snapshot and SHA-256.
- Establish an idle baseline after UI and fonts are settled. Keep logs, raw samples and process-tree data outside tested workspaces.
- Stop at any unexplained data hash change, recovery ambiguity, crash, runaway memory, repeated UI hang over 5 s, >90% CPU for >30 s during nominal idle, or a workload's configured time/memory cap. Record last completed scale, never clean evidence before hashes are saved.
- Repeat baseline + candidate pair on the same host, one workload at a time. At least 3 repetitions per scale; report median, p95, max and spread. Never compare different CI runners as if they are paired.

## Established baseline and budgets

See [Phase 03 baseline](../../design/phase03/baseline.json), [Phase 04 verification](../../design/phase04/VERIFICATION.md), [Phase 05 verification](../../design/phase05/VERIFICATION.md), and 06B reports. Master guide targets: warm start ≤1.5 s, cold start ≤3 s, module switch ≤200 ms, indexing ≤500 ms, sustained interaction ~16.67 ms/frame and no >10% resource increase against paired release baseline. Treat these as gates to investigate, not evidence from one noisy sample. Prior observations: 10,003 timeline events, 20 pans median/p95 16.65/17.0 ms (Phase 05); vector 30,000 entities, 300,000 vertices, 12 layers: load 2.40 s, spatial index 464 ms, one vertex move 1.77 s, peak core memory 228 MiB (original reported baseline, original host details must be recovered before paired claim). Later hosted WASM vector load 688.6–906.9 ms and renderer PSS ~341,010 KiB are different workloads/metric contexts and cannot be substituted for that baseline. UI navigation warm reload 137.7 ms and browser tree PSS 328,055 KiB were measured in a separate Chromium host. Do not call any hosted number a user's Windows laptop result.

## Workloads

| ID | Steps and scale sequence | Capture / pass rule |
|---|---|---|
| D1 Startup/shutdown | Fresh app-data profile, cold OS cache after reboot only when controlled, then 5 warm launches, 10 clean exits. | Stopwatch or ETW from process start to usable first module; p50/p95/max; logs and exit codes. Compare budget and paired baseline. |
| D2 Documents/search/index | Generate 100, 1k, 5k, 10k Markdown docs with fixed-seed links/tags and 10 KiB, 100 KiB, 1 MiB specimens. At each size index/search 100 representative queries, save/reopen 100 files. | File count/hash, SQLite page/WAL bytes, index/search/save durations, RSS/PSS/CPU; all content and backlinks match. |
| D3 Vector | Scale 1k/10k/30k entities; 10k/100k/300k vertices; layers 1/4/12. Measure load, index, fit, single vertex move, selection, 100 undo-redo pairs and autosave. | Save benchmark JSON; p95 interactive operation, peak process-tree memory, frame timing; no lost/duplicated geometry. Exact 30k/300k/12 target must be run where supported. |
| D4 Maps | 1/4/12 layers, 1k/10k features, 4/16/64 MiB raster assets. Pan/zoom/visibility/edit/serialize cycles. | Tile/asset bytes, render frame percentiles, load/save latency, process-tree memory; raster and feature hashes round trip. |
| D5 Chronology/calendar | 10k/50k/100k/250k events; 1/10/100 calendars, 1/10/1000 years per calendar; 1000 search/range queries and 200 cross-module date checks. | Validation/index/query/date timing, memory and exact arithmetic invariants. Escalate beyond 100k only if prior stage passes and time cap permits. |
| D6 Endurance | 30 min minimum; 4 h target if environment allows. Every 10 s sample CPU/RSS/PSS/handles, every 60 s do 10 module switches + document search; every 5 min open/close workspace and save a generated file. | Samples and event log; idle CPU and retained resources stabilize; no monotonic memory growth after cleanup; all hashes match. |
| D7 Randomized | Seeded 1k actions across navigation, search, panel changes, edits, undo, vector tools and calendar. Save seed/action trace. | Re-run same seed exactly; no panic, invariant break, unbounded memory, unexpected external path, or data hash loss. |
| D8 Interruptions | On disposable copies kill worker/process during save at temp-write, fsync, replace and index update; repeat 20 times each. | Before/after hashes and recovery UI; old or new complete file accepted, no silent partial publish or unrelated deletion. |
| D9 WebView2/native | Target Windows 11 machine; record WebView2/runtime/GPU and 100/125/150% scale. Sample full process tree and compositor while idle, active, closed, reopened. | ETW/Performance Monitor CSV, frame trace, native screenshot, per-process private bytes and handle counts. Do not infer from Windows Server. |

## Commands and scripts

Current CI reproduction for the executed chronology scale test (run from `rust-app/`, fresh checkout):

```sh
cargo test --locked -p loreforge-core --test chronology chronology_scale -- --ignored --nocapture
cargo test --locked --release -p loreforge-core --test chronology chronology_scale -- --ignored --nocapture
```

Capture full stdout/stderr with UTC timestamps. Parse the six supported workload rows into normalized CSV with:

```sh
python tools/collect_chronology_ci.py chronology-job.log docs/qa/perf-data/chronology.csv
```

For suite and browser smoke run the exact commands in `.github/workflows/desktop.yml`; for production capture and existing dense-vector workloads use `.github/workflows/phase04.yml` and its committed test scripts. These workflows check out a clean copy and create disposable synthetic records. Preserve logs and returned artifacts. Do not silently convert a synthetic WASM bridge test into a native app claim.

Other D1–D9 workloads are a plan, not represented as completed here. Add a checked-in generator/runner only with recorded seed, schema, commands, caps and cleanup trap. Never introduce random seeds without saving them. No reliability test should edit real files or sleep-loop without a bounded duration.
