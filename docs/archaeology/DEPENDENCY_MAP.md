# Dependency map

## Workspace crates

```mermaid
flowchart LR
  UI[loreforge-ui / Leptos CSR] --> Core[loreforge-core / no storage feature]
  Host[loreforge / Tauri 2] --> CoreStorage[loreforge-core / storage feature]
  Host --> UIBuild[Trunk-built WASM assets]
  CoreStorage --> Files[Markdown and structured workspace files]
  CoreStorage --> SQLite[In-memory SQLite index]
  CoreStorage --> GitBin[Installed Git executable]
```

**Verified:** root `rust-app/Cargo.toml:1–16` creates a workspace and declares `loreforge-ui`, Leptos 0.7 CSR, WASM/browser bindings and `loreforge-core` with default features disabled. `core/Cargo.toml` makes `storage` the default and gates rusqlite, tempfile, filesystem/process helpers, PNG, hashing, UUID, SVG parser/geometry dependencies. `src-tauri/Cargo.toml` depends on Tauri 2, dialog plugin and core. `src-tauri/tauri.conf.json`, `Trunk.toml`, and `build.rs` join native shell to built frontend assets.

## External dependency purpose / risk centers

| Dependency group | Main use / owner | Coupling and operational note |
|---|---|---|
| Leptos 0.7; `wasm-bindgen`, `web-sys`, `js-sys`, `serde-wasm-bindgen` | Browser UI, signals, Canvas/DOM/pointer APIs, IPC serialization | UI is CSR; many interactions depend on Web APIs. Replacing Leptos still requires retaining command/data contracts. |
| Serde / serde_json | Shared command payload and portable document serialization | Cross-layer API coupling is high; enums and structs in core are the schema surface. |
| Tauri 2; `tauri-plugin-dialog` | Desktop lifecycle, IPC, native folder picker | `commands.rs` is effectively the desktop application API. Dialog is native boundary. |
| rusqlite (bundled, FTS5), pulldown-cmark | Derived article search/link/metadata index; Markdown parsing | SQLite is optional and in-memory. Markdown parser is shared by UI preview/index behavior. |
| `same-file`, `libc`, tempfile, `which` | File identity/lock safety, Unix writer locking, test temp dirs, Git discovery | Platform-specific filesystem behavior and external executable are trusted inputs. |
| `png`, `sha2`, `uuid` | Raster tiles, content-addressed recovery, IDs | Atlas storage and recovery depend on exact bytes and validation. |
| `i_overlay`, `robust`, `quick-xml`, `svgtypes` | Polygon Boolean geometry and restricted SVG intake | Feature-rich vector subsystem; SVG is a typed, restricted exchange boundary. |
| Installed Git | Commit/history/fetch/fast-forward/push | Not a Rust library dependency; environment configuration, credential helpers and filters are trusted (`README.md:43`). |
| CI tooling: Rust 1.100.1, Trunk 0.21.14, Tauri CLI 2.13.1, Chromium/Playwright | Build, package and browser smoke checks | Versions in `README.md:65–82` and `.github/workflows/desktop.yml:71–112`; verify current workflow before relying on version details. |

## Internal coupling

- `ui.rs` and feature UI modules call the generic `api::{raw,call,empty}` helper with literal command names. This leaves no compile-time link between frontend call names and Tauri registration; command tests catch only exercised calls.
- Tauri `Desktop` contains `Workspaces` and one optional warning. Every normal command funnels through `work()` and one `Arc<Mutex<Desktop>>`; generation tokens reject stale requests after changing workspace. `src-tauri/src/commands.rs:13–37`.
- `Workspaces` coordinates Store + Atlas + chronology + Git + sample. This is the domain facade, but it also contains orchestration and disk lifecycle responsibility. `workspace.rs:9–16`.
- Atlas and chronology reference each other at workflow edges (Atlas article links; chronology geography validity / timeline-protected deletes). They share workspace persistence ownership and are not isolated feature packages.
- Core is a good extraction boundary only for pure logic and serialized types. Storage modules are portable Rust but platform/environment dependent; UI-independent does not mean side-effect-free.

## Dependency direction cautions

1. Keep pure validation/geometry/calendar/metadata functions in core; avoid importing Leptos/DOM into core.
2. Treat JSON shapes and enums as public wire/schema contracts even when Rust visibility is private to the app.
3. Do not create a durable SQLite dependency: Markdown/JSON/raster files remain authoritative.
4. Avoid adding remote/provider APIs to core storage by default; AGENTS specifies offline-first with Git-based manual sync and no paid API dependency.
