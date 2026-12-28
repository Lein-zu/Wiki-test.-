# Loreforge 0.2.0 · experimental Windows x64 candidate

27 December 2026 · branch `design/prototype-sage` · **Manual acceptance only.**

Phase 06E stabilized the Sage redesign while preserving the Rust/Leptos/Tauri architecture, portable Markdown workspaces, offline assets and derived local index. This is not a new stable release or approval to use irreplaceable documents.

## Changes since the Phase 06 audit

- Restored a complete repository tree after a publication error (LF06-040) and preserved QA history.
- Vector editing now includes live point undo/redo, bounded gestures and edit validation, automatic selection and capture cancellation. Draft read/retry and preview route guards reduce recovery dead ends.
- Corrected menu toggling/search/focus, keyboard splitter guards, calendar visibility/day state and settings feedback. Shared layout geometry is covered by a 33-state rendered comparison.
- Improved Atlas and Wiki control placement, Vector tool/layer presentation, calendar navigation, Timeline captions and Settings material specimens without changing the approved prototype or data formats.
- Coalesced overlapping Liquid Glass encodes and explicitly disposed late and retained image tiles. Native Windows Mica uses DWM/WebView2 and an opaque fallback if unsupported. Hosted Windows checks verified fallback, not physical laptop Mica.
- Added service, browser, IPC, fault and lifecycle regressions. Passed targeted native vector workloads of 30,000 features, 300,000 vertices and 12 layers. This does not establish interactive laptop latency.

See [remediation evidence](REMEDIATION_REPORT.md) for exact changes and targeted verification, [known issues](KNOWN_ISSUES.md) for open high-risk cases and [manual checklist](MANUAL_ACCEPTANCE_CHECKLIST.md) for device acceptance. Keep backups, test only disposable copies, and do not use the experimental installer as a replacement for your only working application/workspace. No merge into main is authorized.

## Experimental installer

[Download the verified Windows x64 artifact](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52174783155/artifacts/18001099513). Extract the ZIP and verify SHA256SUMS.txt before starting. Source `c503d19dd2c57ff32c77e0882c8f66eb8ff55b4e`, build 52174783155, 5,697,076 bytes, SHA-256 `24fac6371d92099f2b38ca07f6cd7afd1bf1b1f722d7a3d007becb76bc56f74c`. Native Windows Server 2022 packaging/smoke passed twice, including file preservation through uninstallation and reinstallation. Both sessions used opaque fallback; Windows 11 hardware acceptance remains open. Artifact expires 26 January 2027.

## Experimental replacement · 27 December 2026 · build 52198509348

- LFMA-001: vector rail uses its own layout column; review controls remain accessible through resizing.
- LFMA-002: Delete map appears beside the map name. Explicit in-app confirmation/cancellation; clean revision, recovery, chronology and filesystem safeguards; retains raster assets and other maps.
- LFMA-003: ordinary decorative shapes move/scale/rotate as direct undoable operations; selection, saved node editing and reopen verified. Shared topology edits still require review.

[Download the verified replacement installer ZIP](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52198509348/artifacts/18011027870). Extract `Loreforge_0.2.0_x64-setup.exe` (5,697,157 bytes); SHA-256 `dc10f49860cdbc4e974c57fcec6e111553e8c1c2cce19fd8d5bbd6870b30534d`. Version 0.2.0 retained for experimental testing. Source `dfaf1e6e2d6c1eced231fb7da4fd97fce24f2601`. The full release browser and hosted Windows installer regression passed. Test the updated build on disposable workspace copies and complete the [manual acceptance checklist](MANUAL_ACCEPTANCE_CHECKLIST.md). General release remains HOLD.
