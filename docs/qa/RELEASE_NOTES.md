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
