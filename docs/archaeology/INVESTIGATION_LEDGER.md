# Investigation ledger

Scope snapshot: repository `Lein-zu/Wiki-test.-`, inspected 2026-12-25 (America/Bogota context). Audited main `5a13330665326bba99057a63a44dd1f935af6aee`. All six advertised remote design branches resolve and share main as merge base `5a13330`.

## Evidence labels

- **Verified**: directly observed in source, Git metadata, workflow, or test code at an audited revision.
- **Inference**: conclusion supported by observed structure or history but not asserted by runtime evidence.
- **Unverified**: source exists or documentation claims a behavior, but this investigation did not execute it.
- **Conflict**: source, docs, or branch evidence disagree; both sides are preserved.

## Inspected inventory

- Root policy and prototype: `AGENTS.md`, root `README.md`, root `index.html` presence and tree membership.
- Build/dependency manifests: `rust-app/Cargo.toml`, `core/Cargo.toml`, `src-tauri/Cargo.toml`, `Trunk.toml`, Tauri config; lockfile was inventoried, not dependency-by-dependency audited.
- Runtime entry points: `src/main.rs`, `src/api.rs`, `src-tauri/src/main.rs`, `src-tauri/src/commands.rs` command inventory.
- Core exports and module ownership: `core/src/lib.rs`, `workspace.rs`, `store.rs`; the remaining Git, Markdown, links, metadata, Atlas/vector, chronology and sample files were inventoried and signatures/consumers sampled, not exhaustively reviewed function by function.
- UI module map: `src/ui.rs`, metadata panel, tutorials, Atlas UI split, chronology UI split, vector renderer/dock/tools/recovery, stylesheet.
- Test inventory: all `core/tests/*.rs` paths and test-like function counts, Tauri command test module, three browser smoke scripts, workflow job definitions. Test bodies were not exhaustively read and tests were not run in this investigation.
- Architecture / format / audit material: `rust-app/README.md`, `AUDIT.md`, `ATLAS.md`, `CHRONOLOGY.md`, `METADATA.md`, `LINKS.md`, `ONBOARDING.md`, `VECTOR.md`, and `docs/vector-editor/*.md`.
- History: all remote branch heads, all available commit subjects (top 80), branch merge bases and diff name/status/stat relative to main.
- Experimental design/prototype evidence: master design and neumorphic specifications; redesign implementation report and Mica verification; prototype visual-acceptance report; Phase 03/04 verification; Mica and Sage native source; prototype source inventories and phase deliverable directories. Representative documents/source were inspected with `git show`/`git grep` without switching branches; not every design document or commit body was read in full.

## Findings recorded

1. `loreforge-core` is the shared policy/model layer. Its storage feature gates filesystem, SQLite and Git modules; the Leptos crate disables default core features. See `core/src/lib.rs` and manifests.
2. Durable content is Markdown and structured sidecar files; SQLite is in-memory and rebuildable. See `core/src/store.rs`, workspace and Atlas/chronology storage modules, README lines 49–59.
3. Tauri exposes 39 application commands plus `editor_pending`; `commands.rs` has additional test-only invoke handlers, not production API. Verify production registration in `src-tauri/src/main.rs:62–105`.
4. Current implementation areas are articles/links/search, metadata/tags, workspace/sample, Git history/commit/sync, Atlas raster/maps/sketch/vector, chronology/calendar, and onboarding.
5. Root `index.html` is a separate legacy v0.1 artifact. It is not the desktop entry point; desktop uses `rust-app/index.html` → Trunk/WASM → Tauri.
6. Branches are parallel alternatives: Phase 1, Meridian, two standalone prototype lines, Windows/Mica, and Sage phases 03–05. The standalone prototype explicitly records owner approval pending; its browser QA does not certify native behavior or WCAG conformance. Their docs and claims are not main-branch implementation evidence.
7. Current main performance audit explicitly says vector editor remains engineering preview; 30k-road desktop edit median 67.90 ms, p95 152.33 ms; target 50 ms missed (AUDIT lines 3, 52–70). This is an audit record, not a fresh reproduction.
8. CI definitions and historic audit results exist. No build, test, or benchmark was executed during this investigation.

## Outstanding / limitations

- No clean-room interactive install/runtime test, OS/platform test, security audit, or fresh performance run. Core functions and test bodies were not exhaustively inspected; the findings are architectural inventory, not line-by-line certification.
- No remote network sync with a real user repository was exercised.
- UI-independent boundaries were inferred from module placement and core test coverage; this audit did not prove every exported function's consumers.
- Detailed UI semantics and every persistence edge case are not exhaustively restated; follow the linked source/feature docs and use the verification status.
- Git history is represented by branch tips and relevant milestone commits, not a line-by-line review of every commit in the full repository history.
