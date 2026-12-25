# Architecture map

## Runtime topology

```mermaid
flowchart TD
  A[Leptos CSR UI / WASM] -->|typed Rust wrapper, invoke(command, JSON)| B[Tauri command layer]
  B -->|generation check, mutex, spawn_blocking| C[Workspaces service]
  C --> D[Core domain modules]
  D --> E[Markdown + JSON/PNG files]
  D --> F[In-memory SQLite index]
  C --> G[Installed Git executable]
  B --> H[Native dialogs / window lifecycle]
```

**Verified:** `rust-app/src/main.rs:1–8` mounts `ui::App`; `src/api.rs:1–26` serializes arguments and deserializes results; `src-tauri/src/main.rs:18–105` initializes Tauri, close guard, workspace and production invoke list; `src-tauri/src/commands.rs:15–36` owns blocking work wrapper. The root browser prototype at `index.html` is separate from `rust-app/index.html` and the desktop build (`README.md:5`, `AGENTS.md`).

## Module boundaries

- **UI / adapter:** `rust-app/src/ui.rs` provides shared editor signals and article workflow; `ui/metadata_panel.rs`, `ui/tutorials.rs` split metadata/onboarding. `atlas_ui*` handles Atlas interaction/rendering; `chronology_ui*` handles chronology/calendar views. `api.rs` is the generic IPC edge. UI code imports core data types, but persistence goes through command strings.
- **Desktop host:** `src-tauri/src/main.rs` initializes `Workspaces`, serializes access in `Arc<Mutex<Desktop>>`, manages close confirmation and dialog plugin. `commands.rs` is the IPC adapter; filesystem and Git are not intentionally performed in the browser thread.
- **Core:** `core/src/lib.rs` exports `atlas`, `chronology`, `links`, `markdown`, `metadata`; gates `git`, `sample`, `store`, `workspace` behind `storage`. It owns serializable API/domain types (`Article`, `Revision`, `WorkspaceInfo`, `Outcome`). `workspace.rs` coordinates services; `store.rs` owns Markdown filesystem safety and a disposable SQLite catalog/index.
- **Atlas:** `core/src/atlas.rs` legacy/shared map types and validation; `atlas/document.rs` catalog and map-version abstraction; `atlas/storage.rs` checked file operations, snapshots/journal/session; `atlas/vector/*` MapV2 schema, geometry, validation, edit, hit-testing, exchange. Frontend parts under `src/atlas_ui/` implement canvas and input.
- **Chronology:** `core/src/chronology.rs` domain/types; `calendar.rs` exact tick/moment/calendar arithmetic; `events.rs` validation and queries; `storage.rs` persisted chronology and draft recovery. `chronology_ui` is its front end.
- **Git:** `core/src/git.rs` invokes installed Git for commits/history; `git/sync.rs` implements guarded fast-forward transfer.

## Data flows

1. **Read article:** UI `api::call` → `open_article` → generation-checked `Workspaces::article` → `Store::article` reads authoritative Markdown. Search/backlinks/catalog use the SQLite derived index; index errors do not make SQLite authoritative (`README.md:49–59`).
2. **Save article:** UI draft stays in Leptos state → `save_article(article, expected)` → workspace/store checks expected content and regular-file safety → atomic file mutation → index update/rebuild warning returned as `Outcome`. Rename and metadata bulk operations similarly cross command boundary.
3. **Atlas edit:** UI submits typed edit/action and expected document state → `Workspaces`/Atlas checked storage validates plan, revisions and dependencies → recovery/session state and portable map files → explicit `commit_atlas` publishes staged state. Tile reads are returned as binary Tauri `Response` (`commands.rs:389–402`).
4. **Chronology edit:** open document/draft → typed `ChronologyEdit` or `ChronologyAction` → service validates/saves recovery draft → explicit commit writes canonical document. Timeline-protected references are checked against Atlas (`core/src/chronology/storage.rs`; `workspace.rs`).
5. **Sync:** UI direction → `sync` IPC → core checks clean worktree/branch, fetches advertised object, validates incoming relevant files, and only fast-forwards. It does not merge conflicts; see `README.md:43` and `core/src/git/sync.rs`.

## IPC and events

Production commands are registered in `src-tauri/src/main.rs:62–104`; their implementations and signatures are in `commands.rs`. API groups: workspace/sample/refresh; article/search/links/metadata; history/commit/sync; Atlas maps/vector/targets/import/edit/action/delete/tile/link/article binding/commit; chronology open/edit/action/commit; plus `editor_pending`. `atlas_vector_file` and `atlas_vector_sketch` are registered near the end. The close guard uses an atomic `editor_pending` command, not a domain event bus. **Verified:** no application-wide typed event channel was located in audited modules; most state transfer is request/response IPC. **Inference:** presentation reconstruction can preserve core types and command semantics while replacing UI modules.

## SQLite and source of truth

`core/src/store.rs:26–58` opens `Connection::open_in_memory()` and creates FTS5 articles, document metadata, names and links tables. It does not create durable `index.sqlite`. Article and registry contents are regular files; Atlas/chronology use versioned JSON and raster assets plus recovery data. Thus “SQLite index” means derived in-memory acceleration, not the persisted project database (despite historical naming in older work). `README.md:59` says stale prior on-disk `index.sqlite` is ignored.

## Coupling and boundaries

**Verified:** UI crate disables `loreforge-core` defaults (`rust-app/Cargo.toml:15–16`), excluding storage/Git from the WASM dependency. The same core crate is linked natively by Tauri with default storage (`src-tauri/Cargo.toml`). **Inference:** pure metadata, calendar, links, markdown rendering and vector geometry are strongest UI-independent units. `Workspaces` is not UI-independent at deployment scale because it owns files, mutex-coordinated workspace state and multiple feature stores. Frontend-specific signals/DOM canvas code is in Leptos modules.

**Unverified:** full portability to a different UI is plausible for pure core APIs but not proven for every workflow; there are no alternate frontend consumers in audited tree. Tauri command payloads are partly serialized JSON and errors are `String`, so reconstructing with a new UI should first capture existing request/response shapes from `commands.rs` and tests.
