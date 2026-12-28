# Phase 07 · Known issues and verification boundaries

**Experimental only.** General release remains HOLD. This list complements the persistent [bug log](BUG_LOG.md#phase-06e-disposition); it does not close or renumber findings.

| Severity / IDs | Outstanding condition | Safe testing advice |
|---|---|---|
| High · LF06-003/012/013/014 | Durable recovery during persistent I/O failure, dropped/late IPC, crash, competing file writers and dirty native shutdown remain unqualified. | Back up, use disposable copies, avoid concurrent writers and force quit with unsaved edits. Report conflicts, verify original bytes. |
| High · LF06-002 | Canvas extent fixes cover specific gestures and core edits; real pointer capture, zoom/pan, pen and scaled display boundaries need acceptance. | Test small disposable maps first. |
| High · LF06-020 | Native Windows 11 Mica remains device-unverified. Hosted Windows Server fallback is supported evidence, not proof of a physical Win11 compositor. | Test OS build 22621+ with transparency, high contrast and accessibility modes; use opaque fallback if needed. |
| Medium · LF06-015–018, 033–034 | Complete vector selection, interruption, preview receipts, focus, narrow inspector interaction and matched visual states remain open. | Exercise V1–V4 and compare identical state. |
| Medium · LF06-021–024 | Lens/bitmap cleanup is bounded in browser tests. Native graphics resources, expanded workload latency, large documents and actual long endurance remain unverified. | Measure process-tree, use progressive disposable workloads. |
| Medium · LF06-019/025/027 | Both Git entry points, stalled subprocess recovery and partial bulk writes require verification. | Do not connect real lore remotes; use local fixtures. |
| Medium / Low · LF06-004–008/011/026/029–039 | Narrator, forced-color/DPI and non-default calendar cases; profile denial, visual interior differences across modules and interrupted animations remain incompletely covered. | Use U1–U3/Q1; report matched captures and inaccessible controls. |
| Low · LF06-028 | Maintenance and future compatibility warnings retained despite passing RustSec job. | Monitor advisory disposition. |

Markdown drafts may exist only in RAM until Save. A forced termination or crash can lose those edits. Open a copied workspace for testing. The SQLite index is derived, not the authoritative document; do not delete workspace files to troubleshoot. A historically passed browser or core case is not an OS acceptance case. No Windows 11 laptop, offline runtime installation, mixed-DPI/pen, assistive technology or multi-hour endurance claim is made.

## Distribution limitations

Unsigned per-user NSIS test package, not Microsoft Store distributed. Windows may show an unsigned-installer warning. Do not bypass enterprise policy or disable security software. The application bundle uses local WASM, CSS, SVG and material assets. The Windows runtime prerequisite is Evergreen WebView2, already present on many Windows 11 installations; the explicitly configured download-bootstrapper path needs network if WebView2 is absent. A completely disconnected installation on a machine missing WebView2 is not provided. Dependency lockfiles and pinned CLI versions make the build repeatable; the externally serviced WebView2 runtime, hosted image and unsigned NSIS metadata do not imply bit-for-bit reproducibility. No production signing credentials were supplied.

LF07-001 is resolved in the packaging verification harness. The upstream NSIS marker patch is verified exactly, all other executable bytes match, and both installed copies match the extracted payload. Hosted smoke passed twice and preserved all three synthetic authored files. The manual Windows 11 acceptance limitations above remain unchanged; general release is still HOLD.

### Manual acceptance feedback LFMA-001–003

The corrected release browser passed the rail/preview resize, safe in-app map deletion, and existing shape selection/edit/node/undo/redo regressions at commit `dfaf1e6e`. Hosted final installed smoke and laptop acceptance remain explicit gates; old failed packaging attempts must not be treated as downloadable fixes. All other limitations above remain applicable. See [manual acceptance fixes](MANUAL_ACCEPTANCE_FIXES.md).

**Superseding LFMA gate:** final hosted installed-WebView2 smoke passed all three corrections in run 52198509348. No further known confirmed defect in the targeted three synthetic interactions, but acceptance on the physical Windows 11 laptop (scaling, pointer/pen, Mica, real-world maps and previously unverified functionality) is still required. Other listed limitations remain unchanged.
