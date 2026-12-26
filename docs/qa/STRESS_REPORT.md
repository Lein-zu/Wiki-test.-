# Phase 06D · Stress test report

**Target commit:** 06c12336e12184c840e7c0e46efe98c82fcf7126  
**Branch:** `design/prototype-sage`  
**Run:** GitHub Actions 51864271984, 25 Dec 2026 UTC. Executed workload time for dedicated chronology scale case: debug 9.10 s and release 1.26 s, plus release compile 60.0 s. These are test process times from runner logs, not app cold/warm startup. Full desktop workflow spans about 27 minutes from runner timestamps, including build, dependency setup, tests and package jobs.  
**Host:** GitHub hosted Ubuntu 22.04.5, 9 allocated vCPUs, machine memory not recorded in workflow log. Independent current scratch container reports Linux x86-64, 9 vCPUs, 9.7 GiB available, no swap and Debian 13, but it lacks the Rust compiler and GUI display. Do not combine its specs with CI measurement. No Windows 11 user laptop measurement.  
**Result:** reproducible chronology scale workload passed at 10k, 50k and 100k events in debug and release. Larger stress/endurance/native app workloads were not run. Stability failure/degradation threshold not reached because planned workloads were not run beyond 100k.

## Raw measurements

Values below are exact log values from [Chronology workloads job in run 51864271984](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271984). The run used the commit listed above and a synthetic chronology fixture. The raw log is retrievable from the linked job. A checked-in extracted CSV and parser are included.

| Profile | Events | Documents | Validation | Index | 1,000 queries | 200 Atlas date checks |
|---|---:|---:|---:|---:|---:|---:|
| Debug | 10,000 | 1 | 53.331 ms | 10.939 ms | 5.578 ms | 112.516 ms |
| Debug | 50,000 | 1 | 177.369 ms | 58.261 ms | 5.979 ms | 112.689 ms |
| Debug | 100,000 | 2 | 318.572 ms | 112.819 ms | 6.335 ms | 113.327 ms |
| Release | 10,000 | 1 | 10.060 ms | 2.813 ms | 0.911 ms | 22.216 ms |
| Release | 50,000 | 1 | 26.687 ms | 12.461 ms | 1.074 ms | 21.176 ms |
| Release | 100,000 | 2 | 51.150 ms | 23.479 ms | 1.146 ms | 21.163 ms |

One sample per scale/profile; not a p95, confidence interval or long-run saturation curve. Query operation timing is aggregate per 1,000 queries. The app stores the scale specimen in two documents at 100k. Timings are the test's isolated core workload; no WebView rendering, real disk contention, multiple app instances or background indexing occurred.

Measured release index 23.48 ms at 100k is below the guide's 500 ms indexing goal for this synthetic chronology case. This is not equivalent to Wiki full text indexing or the separate vector spatial index. Query and validation timings rise with scale but do not demonstrate a failure threshold. Atlas date-check aggregate is roughly flat here. No claim about concurrent users or laptop speed.

## Existing test evidence

Cross-platform integration and IPC suites, timeline/Atlas/vector browser smoke, package build, security audit and 10,003-event timeline workload are recorded in [06C functional report](FUNCTIONAL_TEST_REPORT.md) and [06C regression report](REGRESSION_REPORT.md). These are not a four-hour endurance run. Existing Phase 05 vector synthetic profile records 30k entities/300k vertices/12 layers, 688.6 ms document load, 16.7–16.8 ms p95 render callbacks, 341,010 KiB renderer PSS in that run; earlier baseline says 2.40 s load, 464 ms index, 1.77 s vertex move and 228 MiB core peak. Workload and host differ. This phase did not re-run the vector workload or verify equivalent hardware. Do not claim a 71% speedup by comparing them.

## Resource/endurance status

The dedicated job did not emit process-tree memory, WebView2 child private bytes, CPU idle/active samples, frame-time distribution, startup/shutdown, module switch, save latency, allocator tracking, handles, workspace cleanup, repeated open/close slope, filesystem fault injection, or random seed/action traces. There is no raw evidence for those metrics. No instability or failure was observed in the bounded chronology test. Absence of failures in this run says nothing about unexecuted stress workloads.

The existing Phase 05 browser report recorded a separate 5-second idle CPU sample of 0.01 CPU s; browser tree PSS 328,055 KiB; JS heap 4,964,456 B; UI-switch p95 16.9 ms; warm reload 137.7 ms; and 10,003 event median/p95 16.7/16.8 ms. The independent environment and instrumentation differ and those historical results are not refreshed Phase 06D measurements. Phase 05 Windows Server material candidate launches selected opaque fallback. Mica and WebView2 process consumption on Windows 11 are unknown.

## Raw evidence and reproduction

- [Chronology raw normalized CSV](perf-data/chronology.csv)
- [Parser](../../tools/collect_chronology_ci.py)
- [Run and job](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271984)
- [Established baselines and limits](PERF_REPORT.md)
- [Workload plan](STRESS_PLAN.md)

Reproduction commands are in STRESS_PLAN. Preserve the CI log, toolchain, host image and all six measurements. For further workload steps, use temporary generated trees and stop caps. Do not target real user data. No broad remediation occurred.
