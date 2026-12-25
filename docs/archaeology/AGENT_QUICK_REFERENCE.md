# Agent quick reference

**Audited snapshot:** main `5a13330665326bba99057a63a44dd1f935af6aee`; re-check before changes. The working app is `rust-app/`, not root `index.html` (legacy v0.1 reference; preserve it).

## Architecture in one minute

- `rust-app/src/`: Leptos CSR UI. `api.rs` wraps Tauri IPC. `ui.rs`, `atlas_ui*`, `chronology_ui*` hold presentation and drafts.
- `rust-app/src-tauri/`: Tauri host, native dialogs/window close guard, registered IPC in `src/main.rs`; handlers in `src/commands.rs`.
- `rust-app/core/`: Rust domain and persistence. UI disables default `storage`; desktop enables it.
- Durable source: Markdown articles and structured Atlas/chronology files/assets. SQLite is **in-memory derived index**, not project database.
- Normal IPC passes through one `Arc<Mutex<Desktop>>` and generation check, then blocking worker. Avoid stale workspace writes and account for broad serialization.

## Source owners

- Wiki/search/backlinks: `core/src/{store,markdown,links}.rs`; UI `src/ui.rs`.
- Metadata/tags: `core/src/metadata.rs`; `src/ui/metadata_panel.rs`.
- Git/history/sync: `core/src/git.rs`, `git/sync.rs`.
- Atlas maps/raster/storage: `core/src/atlas*`; UI `src/atlas_ui*`.
- Vector schema/edit/geometry/recovery: `core/src/atlas/vector/*`, Atlas storage; UI `src/atlas_ui/vector*`.
- Calendars/events: `core/src/chronology*`; UI `src/chronology_ui*`.
- Workspace orchestration: `core/src/workspace.rs`; Tauri state/commands in `src-tauri/src/commands.rs`.

## Constraints and caveats

- Command names are literal strings in UI and separately listed in Tauri `generate_handler!`; keep both aligned. Errors are often `String`.
- Atlas/chronology drafts, expected revisions, recovery receipts, workspace generations and explicit commit boundaries are correctness behavior. Preserve them in UI redesign.
- Git sync expects clean checkout and fast-forward; it does not merge divergent history.
- Vector editor is an engineering preview. Main audit reports 30k-road edit median 67.90 ms, p95 152.33 ms against 50 ms target; not a fresh benchmark.
- Six design branches are separate unmerged experiments, all forked at main `5a13330`. Sage/Mica and standalone prototype code are not in main.
- No tests were run for this archaeology. Historic CI report targets `d70e376`, not current audited main.

## Before editing

Read repo `AGENTS.md`, then [architecture map](ARCHITECTURE_MAP.md) or [reusability matrix](REUSABILITY_MATRIX.md) for the task. Use source and exact branch hashes as authority; docs/branch evidence is not proof of current runtime behavior. See [verification](VERIFICATION_STATUS.md) and [ledger](INVESTIGATION_LEDGER.md).
