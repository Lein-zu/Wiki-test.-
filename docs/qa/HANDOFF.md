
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
