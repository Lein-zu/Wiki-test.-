# Loreforge codebase archaeology

**Audited main:** `5a13330665326bba99057a63a44dd1f935af6aee` (`main`, 2026-12-20). **Scope:** main plus six remote design branches through `2026-12-25`; see [verification status](VERIFICATION_STATUS.md) for exact refs and coverage. These documents describe evidence at that snapshot; re-check the audited hashes when applying them to later commits.

## Executive summary

Loreforge is a local-first Tauri 2 desktop shell around a Leptos/WASM UI and a Rust core library. The core owns file formats, validation, filesystem transactions, search/index services, Git operations, Atlas, and chronology. Tauri serializes desktop access through one mutex-managed workspace service and moves blocking work to a blocking pool. Markdown articles and structured sidecar documents are durable truth; SQLite is an in-memory, disposable index. The front end holds UI drafts and uses Tauri IPC for persisted operations.

Main includes a substantial but still preview-stage application: Markdown wiki and backlinks, metadata/tags, Git revision/commit/sync, raster and vector Atlas, fictional calendars and chronology, and sample onboarding. The root `index.html` is a distinct v0.1 prototype. Multiple extensive redesign and Mica/Sage efforts live on parallel branches and are not part of audited main. The standalone prototype records visual approval as pending and its QA does not certify native Windows behavior or WCAG conformance. Do not use experimental feature claims as evidence about main.

Highest architectural risks: a broad workspace mutex around expensive document work; Atlas vector operations and save/recovery still have document-size costs; global Tauri command surface and stringly encoded errors; main UI remains tightly coupled to IPC and its current state model; experimental presentation changes significantly expand surface area without merging into main. The recorded 30k-road interactive edit median is 67.90 ms (p95 152.33 ms) against a stated 50 ms target, and several native/install/runtime conditions remain unverified (`rust-app/AUDIT.md:3,52–80,103–114`).

## Selective navigation

| Need | Read |
|---|---|
| Understand runtime and data flow | [Architecture map](ARCHITECTURE_MAP.md) |
| Find a feature and source owner | [Function inventory](FUNCTION_INVENTORY.md) |
| Trace crate and module coupling | [Dependency map](DEPENDENCY_MAP.md) |
| Recover why choices were made | [Decision history](DECISION_HISTORY.md) |
| Compare design branch work | [Branch divergence](BRANCH_DIVERGENCE.md) |
| Plan a UI reconstruction | [Reusability matrix](REUSABILITY_MATRIX.md) |
| Evaluate weak points | [Technical debt](TECHNICAL_DEBT.md) |
| Check likely stale / duplicate code | [Dead code inventory](DEAD_CODE_INVENTORY.md) |
| Know test evidence and gaps | [Verification status](VERIFICATION_STATUS.md) |
| Orient a coding agent quickly | [Agent quick reference](AGENT_QUICK_REFERENCE.md) |
| Follow investigation provenance | [Investigation ledger](INVESTIGATION_LEDGER.md) |

Evidence labels in every document: **Verified** (direct source/history/CI evidence), **Inference** (supported interpretation), **Unverified** (not executed or proven), **Conflict** (evidence differs). Existing design/product docs are requirements or historical reports, not proof that runtime behavior currently works.
