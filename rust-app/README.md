# Loreforge desktop

Loreforge is an offline-first worldbuilding wiki. The desktop app uses Tauri 2 and a Rust/Leptos WebAssembly interface. It opens the existing default workspace under the platform's Loreforge app data folder. The root `index.html` is the v0.1 browser prototype.

## Workspaces and articles

Use **Choose workspace** to open an existing folder or the root of a Git clone. Use **Default workspace** to return to the app-managed folder. Loreforge remembers the selection for the next launch and falls back to the default if the selected folder is unavailable.

Articles are UTF-8 files named `articles/<slug>.md`. Slugs use lowercase ASCII letters, digits, hyphens and underscores. The article folder is created on the first save if it is absent. Other lore files such as `world.toml`, maps, timelines and assets can coexist in the same workspace. **Refresh disk** reloads the index after an external edit, rename or deletion.

- Search matches a literal phrase against indexed article slugs and text using SQLite FTS5. Search folds case and Latin diacritics. An empty search lists all articles.
- The live preview supports CommonMark, tables, task lists and strikethrough. Use `[[slug]]`, `[[slug|label]]` or `[label](slug.md)` to link to an article. Backlinks list the saved articles that refer to the current article. External links appear as text, images show their alt text and raw HTML is escaped.
- **Show revisions** lists up to 100 Git commits that changed the current article path. **Load as draft** puts a historical body in the editor. Review and save it to restore that text as a new local edit.
- Save writes Markdown with an atomic replacement and checks the editor's original text against the disk copy. If the file changed, save reports a conflict and keeps the draft in the editor. Copy the draft before discarding it and reopening the latest disk copy.

## Sync with a private GitHub lore repository

1. Create a separate **private** GitHub repository for the lore and initialize it with a commit. Clone it using Git over HTTPS or SSH. Set up the system Git credential helper or SSH agent, verify access in Git and select the clone's root in Loreforge. Install Git on the desktop application's PATH for these features.
2. Save article changes locally. Use **Commit article changes** to create a local commit for `articles/*.md`. Set your Git author name and email if Git asks. Use Git directly to commit any other files, such as maps or structured lore. A failed commit can leave article changes staged for retry.
3. Use **Pull** to accept changes from GitHub on the local branch. ChatGPT can edit a lore file through GitHub when it has separately been granted access to that lore repository. Pull brings those edits into the desktop workspace.
4. Before **Push**, confirm that the repository shown in Loreforge is private. Push publishes existing local commits, including commits made outside Loreforge. Review the branch and its commits before publishing.

Loreforge checks that `origin` has one effective GitHub destination for both directions and rejects the Loreforge application repository. Git transport does not expose repository visibility. Push requires the user's confirmation. Access tokens belong in the system credential helper and SSH keys belong in the system SSH setup.

Sync operates on matching branch names at both ends and requires an existing remote branch, a clean checkout and no Git operation in progress. Pull only fast-forwards. Push uses Git's normal fast-forward protection and an explicit branch ref. A diverged branch requires reconciliation in Git. Loreforge leaves the worktree and both branch tips untouched if it detects divergence. Remotes, repository configuration and Git-managed credential helpers are trusted local configuration.

## Architecture

| Component | Responsibility |
| --- | --- |
| `core/src/store.rs` | Reads and writes Markdown and rebuilds the in-memory SQLite search and backlink index. Full rebuilds run in a transaction. Saves normally update one article and its outgoing links. |
| `core/src/workspace.rs` | Owns workspace selection, the app-data lock and atomic preference updates. Selection and the process lock live outside the lore checkout. |
| `core/src/git.rs` | Uses the installed Git executable for scoped article commits, history and explicit fast-forward sync. Git calls use argument arrays and suppress interactive credential prompts. |
| `core/src/markdown.rs` | Shares Markdown parsing and link interpretation between the preview and backlink indexing. The WASM dependency excludes storage and Git. |
| `src-tauri/` | Runs filesystem and Git operations outside the WebView thread. The native folder picker exposes only the selected folder to the workspace service. |
| `src/` | Leptos editor, preview and typed IPC calls. Holds the draft in memory until Save. |

Markdown remains authoritative after an index error. Existing workspace paths continue to work. Earlier on-disk `index.sqlite` files are unused and can be removed. Atomic saves and a process lock coordinate Loreforge instances using the same app data directory. External processes can still race an edit between the final check and replacement. Avoid concurrent writes to the same checkout.

## Build and test

Install the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/). From `rust-app/`:

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown
rustup override set 1.100.1
cargo install trunk --version 0.21.14 --locked
cargo install tauri-cli --version 2.13.1 --locked
cargo tauri dev
```

```sh
cargo fmt --all -- --check
cargo test --locked -p loreforge-core
cargo test --locked -p loreforge
cargo clippy --locked -p loreforge-core -p loreforge --all-targets -- -D warnings
cargo clippy --locked -p loreforge-ui --target wasm32-unknown-unknown -- -D warnings
trunk build --release --locked
```

Use `cargo tauri build --bundles deb -- --locked` for Debian-based Linux or `cargo tauri build --bundles nsis -- --locked` on Windows. GitHub Actions is configured to run the checks and upload unsigned installers on Linux and Windows. Installers are also written locally under `target/release/bundle/`.

## Verification and open items

Verification used Debian 13 x86_64, Rust 1.100.1 and Git 2.56.1 on December 17, 2026.

- Eight core tests passed. They cover atomic Markdown saves, stale writes, selection persistence and fallback, symlink rejection on Unix, literal FTS search, shared Markdown links and backlinks, and Git behavior using temporary local clones and a bare remote.
- One mocked Tauri IPC test passed. It exercises save, open, search, backlinks, stale-save rejection and the push confirmation gate.
- Formatting and Clippy passed for the native crates and WASM frontend. The Trunk release asset build passed. Cargo reported a future-incompatibility warning in the transitive `proc-macro-error2` dependency.
- Tauri CLI 2.13.1 built the native Linux release binary and produced `Loreforge_0.2.0_amd64.deb`. The package archive contains the executable, desktop entry and icons.
- The workflow passed static validation with actionlint.

The Ubuntu 22.04 job passed and uploaded the Debian package. Windows Server 2022 passed formatting, core tests, native and WASM linting, and the mocked IPC test. The Windows installer job was still in progress when these results were recorded. See the [GitHub Actions run](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50067634187) for artifacts and the latest status.

Authenticated sync to a real private GitHub lore repository, installer launch, and the native folder picker still need interactive verification. Atlas editing, in-app article renames and deletes, history across renames, conflict merging, macOS installers and a scoped MCP adapter remain open.
