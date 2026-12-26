# Phase 06D · Endurance and resource cleanup report

**Target commit:** 06c12336e12184c840e7c0e46efe98c82fcf7126  
**Status:** endurance and resource lifecycle testing not executed.

## What was actually observed

One hosted CI job ran the isolated chronology scale test. It completed 10k, 50k and 100k events in both debug and release and exited successfully. Individual test process duration was 9.10 seconds in debug and 1.26 seconds in release, with roughly 60 seconds release compile time. It ran from a disposable hosted workspace, not an interactive desktop session. See [raw normalized benchmark](perf-data/chronology.csv) and [run 51864271984](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271984).

Other successful 06C jobs exercised finite automated integration and browser smoke suites. Their recorded test results do not include long-lived app sessions or memory profiles. A prior Phase 05 browser run recorded 0.01 CPU seconds during a five-second idle browser sample and a 328,055 KiB browser tree PSS, but this is a historical sample on a different host and is not a 06D endurance result.

## Unmeasured

No test in this phase sampled WebView2 child processes, Rust/native process private bytes, RSS/PSS slope, working set, heap, handles, file descriptors, GPU memory, idle CPU or active CPU. No repeated module/workspace open-close cycle, 30-minute or four-hour session, high-frequency navigation loop, memory cleanup after workspace close, native window close/relaunch, database churn, interrupted save, filesystem fault injection or random interactions were performed.

The local scratch environment is headless Linux. It provides a Chromium binary but no Rust toolchain or X server; the extracted Loreforge desktop binary cannot initialize GTK. This prevented interactive local endurance testing. Server 2022 CI is not the user's Windows 11 machine, and no physical laptop session is available in this phase.

Therefore no leak was demonstrated or ruled out, no resource-stability threshold was reached, and no cleanup claim is made. No observed test crash or instability is not evidence of endurance.

## Reproduction when an interactive runner is available

Follow D6 and D9 in [STRESS_PLAN.md](STRESS_PLAN.md) in a fresh VM or Windows 11 test profile. For each run preserve the exact commit, start/stop times, event logs, sample interval, CPU model, memory limit, OS build, GPU, WebView2 version, display scale and power mode. Capture process-tree values every 10 seconds and app event counts every minute for at least 30 minutes. Run an isolated four-hour pass when possible. Compare a warmed idle sample before and after each module/workspace cycle. Require stable post-GC/post-close plateau within paired-run noise, no growing handles/descriptors, no retained stale documents/workspaces, responsive 16.67 ms target frames and hashes unchanged outside the fixture. Keep all test files disposable. Do not use measurements from hosted runners as laptop evidence.

A future failure should become a stable ID in BUG_LOG with raw samples, exact phase/operation, slope, recovery behavior and artifact. No fixes were made in this phase.
