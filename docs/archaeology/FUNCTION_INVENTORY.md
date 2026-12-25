# Function inventory

The inventory groups behavior by owning module; it is not a claim that every path has been interactively validated. Main implementation evidence is in Rust source. Product guides are secondary context.

| Area / status | Implemented surface | Main implementation locations and dependencies |
|---|---|---|
| Workspace selection and lifecycle — **Verified source** | Default and selected folders, remembered selection, process lock, sample workspace, generation invalidation, refresh, workspace status | `core/src/workspace.rs`; `src-tauri/src/commands.rs:40–110`; UI `src/ui.rs`. Depends on `store`, filesystem and Tauri dialog. |
| Markdown wiki — **Verified source** | Article IDs and content, search, open/save, rename, history/revision, explicit article commits | `core/src/store.rs`, `git.rs`, `workspace.rs`; `src/ui.rs`. Markdown is file-backed; expected-content checks guard edits. |
| Links/backlinks — **Verified source** | Markdown link parsing/resolution, catalog, backlinks, rename-aware link handling | `core/src/markdown.rs`, `links.rs`, store index; UI editor/preview. Shared between rendered preview and indexing. |
| Tags and structured properties — **Verified source** | Front matter parse/write, registry, templates, validation, typed input, filtering/sorting, bulk tags | `core/src/metadata.rs`, `metadata_json.rs`, store/workspace; `src/ui/metadata_panel.rs`. Calendars enrich date properties. |
| Git — **Verified source; runtime conditional** | status/target, article history/revision, local commits, guarded fetch/fast-forward/push | `core/src/git.rs`, `git/sync.rs`, workspace, commands. Uses installed Git and local checkout; requires clean state and existing corresponding remote branch for sync. |
| Atlas map — **Verified source** | Map catalog/eras/layers/features, raster import and pyramid tiles, viewport, drawing sketch, feature inspect/edit, links to articles | `core/src/atlas.rs`, `atlas/document.rs`, `atlas/storage.rs`, `atlas/raster.rs`; `src/atlas_ui*`; Tauri Atlas command group. |
| Atlas vector editor — **Verified source; engineering preview** | MapV2 scene/tree, geometric edits, selection/hit tests, properties/layers, restricted SVG import/export, undo/redo and recovery sessions | `core/src/atlas/vector/*`, Atlas storage/session; `src/atlas_ui/vector*`; vector editor docs. 50k items cap in audit; 30k roads still exceed 50 ms target (audit, not fresh measurement). |
| Chronology and calendars — **Verified source** | Exact ticks/moments, fictional calendar arithmetic, eras, event records, indexes, timeline, editor/calculator, Atlas-linked validity | `core/src/chronology*`; `src/chronology_ui*`; commands in `commands.rs:453–501`. Depends on Atlas for historical geography references. |
| Sample / onboarding — **Verified source** | Sere Basin fixture copied/reset in app data, walkthrough/progress state and practice map | `core/src/sample.rs`, fixture tree, `src/ui/tutorials.rs`, `ONBOARDING.md`. Git is disabled in sample. |
| Window close protection — **Verified source** | Pending work flag and confirm-close dialog | `src-tauri/src/main.rs:15–59`; UI drives `editor_pending`. Not a general dirty-state transaction coordinator. |
| Legacy browser prototype — **Verified artifact, separate runtime** | Root v0.1 UI reference | `/index.html`, root `README.md`; not built by current Tauri workspace. |
| Native Mica / Sage workbench — **Experimental only** | Distinct Mica implementations and large design-system/workbench pass | `design/windows-native-mica` (`64c5c3e`) and `design/prototype-sage` (`a0eada7`), not main. See branch divergence. |
| Standalone interactive redesign — **Experimental only** | HTML/CSS/JS screens and prototype modules (wiki, Atlas, calendar, timeline, workspace, lab, onboarding/settings) | `design/prototype-v2` (`5207b01`) and `design/prototype-qa` (`5ff26b6`). No evidence that prototype persists to core/Tauri. |

## Tauri command families

Production registry is source of truth (`src-tauri/src/main.rs:62–104`); implementations: `src-tauri/src/commands.rs`.

- Workspace: `workspace`, `choose_workspace`, `default_workspace`, `sample_workspace`, `leave_sample`, `refresh`.
- Articles/metadata: `list_articles`, `open_article`, `backlinks`, `article_catalog`, `metadata_index`, `edit_metadata_registry`, `bulk_tags`, `rename_article`, `save_article`, `history`, `revision`, `commit_articles`, `sync`.
- Atlas: `atlas_vector`, `atlas_targets`, `atlas_maps`, `atlas_open`, `atlas_import`, `atlas_edit`, `atlas_action`, `atlas_delete`, `atlas_tile`, `atlas_links`, `atlas_article_slug`, `atlas_bind_article`, `commit_atlas`, `atlas_vector_file`, `atlas_vector_sketch`.
- Chronology: `chronology_open`, `chronology_edit`, `chronology_action`, `commit_chronology`.
- Window safety: `editor_pending` in `src-tauri/src/main.rs`.

Command names are strings in frontend calls (`api.rs`, UI modules), while payloads use serde structs/enums in core. Keep frontend payload shape synchronized with registration/signature and associated enum definitions.
