# Phase 06D · Performance report

**Tested commit:** 06c12336e12184c840e7c0e46efe98c82fcf7126  
**Performance runs:** GitHub Actions 51864271984 and prior Phase 05 observations explicitly identified below.  
**Disposition:** one core chronology scaling workload re-executed, all 6 scale/profile points passed. Full product performance qualification is incomplete.

## Budget comparison

| Metric | Master-guide target / established prior observation | Phase 06D result | Assessment |
|---|---|---|---|
| Cold start | ≤3 s | Not measured | No app desktop session in target conditions |
| Warm start | ≤1.5 s | Not measured | No app desktop session |
| Module switch | ≤200 ms; Phase 05 browser p95 16.9 ms | Not remeasured | Historical browser callback result only |
| Chronology indexing | Guide indexing budget ≤500 ms | 23.479 ms for synthetic 100k-event release fixture | Within budget for this core case only |
| Timeline query responsiveness | Frame goal ~16.67 ms; Phase 05 10,003-event p95 16.8 ms | Aggregate 1,000 queries in 1.146 ms at 100k in release | Different metric. Not per-frame rendering |
| Vector full workload | Baseline: 30k entities, 300k vertices, 12 layers; load 2.40 s, index 464 ms, one vertex move 1.77 s, core peak 228 MiB | Not rerun | Do not infer from prior Phase 05 workload |
| Sustained render | ~16.67 ms/frame budget | Not measured in 06D | No UI frame trace |
| Memory increase | Paired target ≤10% against same-host baseline | Not measured in 06D | No comparable process samples |

The guide's threshold is a performance goal and still applies to like-for-like target-device runs. The one 100k event result cannot represent all indexes or frontend rendering. The earlier 10k UI timeline browser test and vector synthetic workload had different host/client/workload semantics. All comparative claims need identical commit-independent fixtures, binaries, run order, machine, scale and metric source.

## Host and duration

CI ran the Rust 1.100.1 chronology workload on GitHub-hosted Ubuntu 22.04.5. Logs identify 9 vCPUs in the independent scratch host but do not report the workload runner's CPU model, memory limit or effective cgroup constraints. Reported timings are single sequential observations at each event count, not medians. The dedicated workload test took 9.10 s debug and 1.26 s release after release compilation; compile took about 60 s. The whole desktop workflow took about 27 minutes including setup and platform jobs. This was the longest measured session available for this run, but it is not a Loreforge endurance session. Current local execution environment has no Rust compiler or display server. The Linux package artifact fails to initialize GTK in this headless container.

## Performance evidence

Exact validation, indexing, 1,000-query and 200 Atlas-date-check values for 10k/50k/100k are in [STRESS_REPORT.md](STRESS_REPORT.md) and [CSV](perf-data/chronology.csv). The linear trend from the workload's generated sizes shows no threshold breach by 100k in release. The highest tested scale is a stopping boundary, not a point of degradation. Workload ends at 100k because that's the committed benchmark's maximum; larger scale remains untested.

No Phase 06D measurement supports startup, save, document/index rebuild, search, window switching, idle/active CPU, compositor frame pacing, repeated open/close leaks, database I/O, WebView2 process resource costs or 30k vector benchmark. No throughput extrapolation to an 8 GB Windows 11 laptop is made.

## Interpretation

For this benchmark only, release chronology validation and index remain beneath the guide's 500 ms target through 100k events. The dedicated result is a useful regression reference. It does not certify memory use, visual timeline smoothness, or startup. Scaling beyond this workload or modifying algorithms based on these figures alone would be unjustified. See the stress plan for a controlled next sweep and required resource sampling.
