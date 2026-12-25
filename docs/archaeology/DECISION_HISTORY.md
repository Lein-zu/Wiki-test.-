# Decision history

This is a recovered decision trail, not a complete ADR register. Reasons are recorded as **verified** when a source ADR or policy states them; otherwise labeled inference.

| Decision / current status | Evidence and rationale |
|---|---|
| Markdown and portable structured files are authoritative; SQLite index is disposable | **Verified policy:** `AGENTS.md` and `rust-app/README.md:49–59`. `core/src/store.rs:26–58` directly opens SQLite in memory. This supports file portability and recovery from index loss. |
| Use Rust core + Leptos CSR + Tauri 2, with core compiled differently for UI and desktop | **Verified:** workspace manifests, `core/src/lib.rs:3–16`, `src/main.rs`, Tauri config. UI disables default storage features; native host enables them. |
| One workspace process lock and generation tokens protect switching and mutations | **Verified source:** `workspace.rs:36–164`; Tauri `commands.rs:15–36`. Generation check occurs under the same mutex as operations, including after the folder dialog. Rationale: avoid stale request writes into a newly selected workspace. |
| Keep filesystem and Git off the WebView thread | **Verified:** `commands.rs:21–36` uses `spawn_blocking`; functions that open folder dialog use blocking picker within blocking task. **Inference:** this preserves UI responsiveness for local I/O. |
| Use installed Git executable and explicit fast-forward sync, no implicit merge | **Verified:** `git.rs`, `git/sync.rs`, `README.md:43`, AGENTS. Rationale stated in docs: preserve user's history/worktree and make divergence an explicit reconciliation step. |
| Atlas v2: bounded file per map, one geometry owner, stable identity, restricted SVG exchange, hybrid WebView rendering, native validated sessions/reversible edits | **Verified explicit decisions:** `rust-app/docs/vector-editor/decisions.md:5–67`. Reasons include avoid dual geometry authority, preserve identity through edits, bound parsing, and avoid importing arbitrary active SVG content. |
| Atlas editing uses a validation/session/recovery boundary and explicit publication | **Verified:** `docs/vector-editor/transactions.md:5–104`; implementation record and storage code. Rationale: retain drafts and undo/recovery while keeping portable files the published truth. |
| Visual redesign is developed on branches, not main | **Verified history:** branch bases all `5a13330`, branch names and commit lines in [branch divergence](BRANCH_DIVERGENCE.md). **Inference:** parallel experimentation appears intentional to avoid unapproved production UI replacement. Root AGENTS also requires preserving legacy prototype. |
| Native Mica is a Windows-only exterior material with fallback; effects are not CSS blur | **Experimental, not main:** `design/windows-native-mica` commit `2f0343c`, `src-tauri/src/mica.rs`, design docs; Sage later has separate implementation in `materials/native.rs`. Conflicting implementations mean no single accepted native contract is established in main. |
| Sage rework preserves approved material identity and gates native effects | **Experimental:** Sage commits `ef6113c`, `3583578`, `9e76ff1`, `a0eada7`; phase docs and browser verification. Not merged into main. |
| Search/tagging uses indexed derived views, but source remains article files | **Verified:** `store.rs` schema and read/write API plus README. This favors fast search/backlinks without requiring database portability or migrations. |

## History landmarks

- `886e363`/`8502291`/`ab37aae`/`d70e376`: Atlas vector session/performance and integration progression, recorded by `AUDIT.md:7–12`.
- `32696c5`: Meridian workbench audit; `e2d3ecb`: Phase 3 Meridian implementation; `195fcdb`: material controls/workbench sections (all on `design/windows-native-mica`).
- `e527222`: standalone visual prototype; `12f8035` and `ef6113c`: Leptos material laboratory and phase progression; `9e76ff1`: native Mica and bounded lens composition (Sage line).
- Branch head subjects/tips are pinned in `BRANCH_DIVERGENCE.md`. The history does not establish user approval or production adoption solely by having later commits.
