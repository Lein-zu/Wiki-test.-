# Loreforge desktop

Loreforge is an offline-first worldbuilding wiki. The desktop app uses Tauri 2 and a Rust/Leptos WebAssembly interface. It opens the existing default workspace under the platform's Loreforge app data folder. The root `index.html` is the v0.1 browser prototype.

## Tutorials and sample world

Open **Tutorials** for optional walkthroughs and the Sere Basin practice workspace. The sample is editable, offline, and stored separately from your own worlds. See the [onboarding guide](ONBOARDING.md) for exercises, reset behavior and limitations.

## Workspaces and articles

Use **Choose workspace** to open an existing folder or the root of a Git clone. Use **Default workspace** to return to the app-managed folder. Loreforge remembers the selection for the next launch and falls back to the default if the selected folder is unavailable.

Articles are UTF-8 files named `articles/<slug>.md`. Slugs use lowercase ASCII letters, digits, hyphens and underscores. The article folder is created on the first save if it is absent. Other lore files such as `world.toml`, maps, timelines and assets can coexist in the same workspace. **Refresh disk** reloads the index after an external edit, rename or deletion.

- Search matches a literal phrase against indexed article slugs and text using SQLite FTS5. Search folds case and Latin diacritics. An empty search lists all articles.
- The live preview supports CommonMark, tables, task lists and strikethrough. Use `[[Article title]]`, `[[Article title|label]]` or `[label](slug.md)` to link to an article. Autocomplete, colored links, hover previews, backlinks, unlinked mentions and navigation history are described in the [internal linking guide](LINKS.md). External links appear as text, images show their alt text and raw HTML is escaped.
- **Show revisions** lists up to 100 Git commits that changed the current article path. **Load as draft** puts a historical body in the editor. Review and save it to restore that text as a new local edit.
- Save writes Markdown with an atomic replacement and checks the editor's original text against the disk copy. If the file changed, save reports a conflict and keeps the draft in the editor. Use **Keep as new draft** to give the draft an unused slug and save a separate copy. Then reopen the original to compare. Closing the window while the editor reports unsaved edits or a pending operation prompts for confirmation. Drafts live in memory until saved. A crash or forced quit can still lose them.

## Tags and properties

Use **Tags & filters**, **Manage tags**, **Bulk edit**, and the **Article metadata** panel in Wiki. Tags, templates, typed properties, references and optional canon statuses are described in the [metadata guide](METADATA.md). Metadata is portable Markdown plus a versioned registry, with a disposable index.

## Interactive atlas

Open **Atlas** to import PNG maps, draw and style features, compare eras, measure distances and areas, and link places to wiki articles. Save geography independently of Markdown. See the [atlas guide](ATLAS.md) for the editor, recovery, file formats and sync behavior.

Atlas includes an opt-in [vector map preview](VECTOR.md). Read the [implementation record](docs/vector-editor/implementation.md) for verified coverage and differences from the [release design](docs/vector-editor/README.md). Keep a separate backup before upgrading a v1 map.

## Chronology and calendars

Open **Timeline** to define fictional calendars, organize events, convert dates, and inspect the atlas at a shared historical date. Chronology edits and recovery work independently of Markdown. See the [chronology guide](CHRONOLOGY.md) for date notation, the calendar schema and historical validity.

## Sync with a private GitHub lore repository

1. Create a separate **private** GitHub repository for the lore and initialize it with a commit. Clone it using Git over HTTPS or SSH. Set up the system Git credential helper or SSH agent, verify access in Git and select the clone's root in Loreforge. Install Git on the desktop application's PATH for these features.
2. Save changes locally. Use **Commit article changes** in Wiki for `articles/*.md` and `metadata.loreforge.json`, and **Commit atlas changes** in Atlas for `atlas/`, and **Commit chronology changes** in Timeline for `chronology.loreforge.json`. Set your Git author name and email if Git asks. Commit other structured lore with Git directly. Finish any existing staged changes in Git first. After a failed commit, inspect `git status` for new paths marked with intent to add and any staged deletions. If the entire articles directory disappeared, review that change in Git.
3. Use **Pull** to accept changes from GitHub on the local branch. ChatGPT can edit a lore file through GitHub when it has separately been granted access to that lore repository. Pull brings those edits into the desktop workspace.
4. Before **Push**, confirm that the repository shown in Loreforge is private. Push publishes existing local commits, including commits made outside Loreforge. Review the branch and its commits before publishing.

Loreforge checks that `origin` has one effective GitHub destination for both directions and rejects the Loreforge application repository. Git transport does not expose repository visibility. Confirm privacy before each push. A sync attempt, a successful article commit or a workspace refresh clears the checkbox. Access tokens belong in the system credential helper and SSH keys belong in the system SSH setup.

Sync operates on matching branch names at both ends and requires an existing remote branch, a clean checkout and no Git operation in progress. Loreforge refuses ignored article, metadata registry, atlas and chronology files, hidden index entries, unsaved atlas or chronology drafts and unresolved operations. It fetches a specific advertised commit without overwriting `FETCH_HEAD`. Pull checks incoming article names, file types and changed UTF-8 bodies before fast-forwarding. Atlas checks validate map metadata and raster assets before pull and push. Chronology checks validate the versioned document before transfer. Push uses Git's normal fast-forward protection and an explicit branch ref. A diverged branch requires reconciliation in Git. Loreforge leaves the worktree and both branch tips untouched if it detects divergence. Only open trusted checkouts. Local Git configuration, filters, credential helpers, the SSH setup and the installed executables are trusted. Loreforge suppresses Git stderr because it may contain secrets. Diagnose failures with Git in a terminal and redact any output before sharing.

## Architecture

| Component | Responsibility |
| --- | --- |
| `core/src/store.rs` | Reads and writes Markdown and rebuilds the in-memory SQLite search and backlink index. Full rebuilds run in a transaction. Saves normally update one article and its outgoing links. |
| `core/src/workspace.rs` | Owns workspace selection, the app-data lock and atomic preference updates. Selection and the process lock live outside the lore checkout. |
| `core/src/git.rs` | Uses the installed Git executable for article commits, history and transport. Git calls use argument arrays and suppress interactive credential prompts. |
| `core/src/git/sync.rs` | Pins the advertised commit, verifies branch and checkout state, validates incoming articles and enforces fast-forward sync. |
| `core/src/markdown.rs` and `core/src/links.rs` | Share Markdown parsing, article catalog and link resolution between the preview and backlink indexing. The WASM dependency excludes storage and Git. |
| `core/src/atlas/` and `core/src/atlas.rs` | Define the atlas schema, planar geometry, PNG tiling, authoritative file storage and recovery. |
| `core/src/chronology/` | Implements exact calendar conversion, event validation, range indexes, atlas validity and recovery. |
| `src-tauri/` | Runs filesystem and Git operations outside the WebView thread. The native folder picker exposes only the selected folder to the workspace service. |
| `src/` | Leptos editor, preview and typed IPC calls. Holds the draft in memory until Save. |

Markdown remains authoritative after an index error. Existing workspace paths continue to work. The app ignores any earlier on-disk `index.sqlite` and sidecars. Leave unfamiliar files in place. A failed index refresh can block lists and searches until the problem file is fixed and **Refresh disk** succeeds. The app-data lock coordinates desktop instances. Unix writers also lock the workspace directory for each mutation. Use regular, writable articles. Links, Windows reparse points and Unix hard-linked article files may be refused. External processes can still race an edit between the final check and replacement. Avoid concurrent writes to the same checkout.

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

## Verification and release readiness

See the [engineering audit](AUDIT.md) for the tested revisions, limits, recovery behavior, open release checks and MCP integration boundary. The [desktop workflow](https://github.com/Lein-zu/Wiki-test.-/actions/workflows/desktop.yml) builds unsigned test installers. Verify the exact commit and job result before using an artifact.

In addition to the build commands above, run `cargo audit` with an up-to-date RustSec database before cutting a release. The WebAssembly UI builds without the storage feature. Use `cargo tree --locked -p loreforge-ui --target wasm32-unknown-unknown` to check its dependencies.

In-app article deletion, Git revision history across renames, conflict merging, macOS installers and the MCP adapter remain open.
