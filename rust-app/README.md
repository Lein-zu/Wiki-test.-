# Loreforge v0.2 — Rust foundation

Status: initial implementation, NOT compiled or packaged yet. Original HTML prototype remains at repository root.

## Development (desktop)
Install Rust stable, Tauri 2 platform prerequisites, and the system WebView dependencies for your OS. See https://v2.tauri.app/start/prerequisites/.

From this directory:
```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install tauri-cli --version "^2" --locked
cargo tauri dev
```
Test backend: `cargo test --manifest-path src-tauri/Cargo.toml`.
Check frontend: `cargo check --target wasm32-unknown-unknown`.
Build without installer: `cargo tauri build --no-bundle`.

Current implementation: Leptos editor, file-backed Markdown creation/editing, local SQLite index, substring search, disk refresh, stale-content conflict check, slug validation. The local workspace is under the platform app data directory, in world/articles. Save errors after a successful file write must be handled by refreshing and reopening.

## Synchronization contract
Authoritative lore lives in a separate PRIVATE Git repository, not in this application repository. Intended layout: articles/<stable-id>.md, world.toml, maps/, characters/, timelines/, assets/. Git commits provide history. SQLite is disposable. Never store access tokens in source or lore. This version does not clone/pull/push or select an external workspace yet. Until that is implemented, manual file copying is required; ChatGPT can edit files in a separately authorized lore repository, but its edits do not yet automatically reach the desktop app.

## Review priorities
1. Compile on Windows and Linux; fix Leptos/Tauri IPC/config compatibility and add CI. Lock dependencies.
2. Extract storage into a standalone testable core crate. Test atomic saves, symlink handling, concurrent writers, external modifications and index recovery.
3. Workspace selection and Git sync with explicit pull/push, dirty-tree detection, non-destructive conflict resolution, OS-managed credentials. Never force push.
4. Markdown preview (safe rendering), backlinks, rename/delete and revision history; port atlas from prototype.
5. Real FTS5 search with safe query parsing, incremental indexing, migrations, Unicode support, performance tests.
6. Enable installer bundles, icons, and packaging after builds pass.
7. Future MCP adapter should expose narrowly scoped workspace operations, not arbitrary filesystem or shell access.

No actual canon imported. No automatic sync, atlas, installer, authentication, Markdown preview, or backlinks in this Rust iteration. Search currently uses substring matching against the index rather than FTS MATCH. Desktop first; mobile support deferred.
