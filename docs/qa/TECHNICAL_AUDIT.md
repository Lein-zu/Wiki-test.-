# Loreforge · Phase 06A technical audit

**25 December 2026 · experimental branch [design/prototype-sage](https://github.com/Lein-zu/Wiki-test.-/tree/a0eada708b80b14fc5a0c88c378c30561f170006)**

Audited commit `a0eada708b80b14fc5a0c88c378c30561f170006` · Git tree `9910cb25a917338019452ae590069bef3f841435`

## Decision

Keep the experimental build under evaluation. The Rust core still owns durable state, and the production shell uses the intended native integration points. Three **High** defects prevent an editing sign-off. A sketch has no point-level undo/redo, the input path admits off-map coordinates, and a failed recovery write can keep navigation disabled. Physical Windows 11 Mica, end-to-end recovery and full visual acceptance are still open. A passing build is insufficient to resolve any of these.

| Evidence class | High | Medium | Low | Total |
|---|---:|---:|---:|---:|
| [Confirmed defects and contract gaps](BUG_LOG.md) | 3 | 8 | 0 | 11 |
| [Conditional risks and missing qualification](ARCHITECTURAL_RISKS.md) | 4 | 12 | 2 | 18 |

The registers share a sequence of 29 persistent finding IDs. The two registers contain the reproduction conditions, symbols and line ranges. The [test plan](TEST_PLAN.md) maps every ID to a case. [Handoff](HANDOFF.md) gives the first checks and stop conditions. Findings are open. Phase 06A changed only these five reports.

## Evidence and limits

- Inspected the GitHub branch tree at the pin, checked the local review copies of text and code against Git blob identities, compared branch history and traced UI actions through IPC and native storage. Reviewed existing job logs and matched downloaded evidence archives to the corresponding run artifacts. Used static color arithmetic and file comparisons. No new product tests, benchmarks, service calls to user workspaces, installation, remediation or merge.
- Review environment was a Linux x86-64 workspace without a checkout of the target branch. A pinned source mirror was used. There was no usable local Rust/Cargo toolchain or browser binary, Windows desktop, WebView2 controller, compositor, profiler or assistive technology session. Binary captures were reviewed as archived evidence. No line-coverage percentage, crash-durability guarantee, end-to-end security certification or leak-free claim follows.
- Source references below use repository-relative paths. Where the prefix is omitted, `src/`, `core/`, `src-tauri/`, `assets/`, `materials/` and `tests/` are under `rust-app/`. All lines refer to the audited commit unless a different ref is explicit.

### Design and architecture inputs

| Material reviewed | How it was used |
|---|---|
| [Master guide v2.0](https://docs.google.com/document/d/10nQac7ql4smlaP_EVzp34Ugh9ftJij84ec6vNV-xsmg/edit), revision dated 2026-12-22 13:34 UTC, sections 01–07 | Product boundaries, offline operation, approved Sage visuals, focus and keyboard rules, physical materials, reference budgets and sequencing. |
| `design/prototype/` including Phase 00 audit, HTML, CSS, assets, module JS, screenshot inventory, acceptance notes and contract tests | The approved subtree matches [d8950a1](https://github.com/Lein-zu/Wiki-test.-/tree/d8950a152e55888a2d35398db0cc4c11560145f6/design/prototype). `design/phase03/README.md:3-5` and `design/phase04/README.md:3-9` document later owner approval of the reference. The older pending note in `design/prototype/VISUAL_ACCEPTANCE.md:1-4` does not revoke it. Approval applies to the prototype. |
| Phase 03 lab, host, component contracts, measurements and verification at [b77d8b4](https://github.com/Lein-zu/Wiki-test.-/tree/b77d8b49ddb4f44a440a4818d95694ca912648b9/design/phase03), Phase 04 migration, harness and verification, Phase 05 native and optical sources, workflows, matched release evidence | `design/phase03/CONTRACTS.md:9-25` defines modal, layout and motion behavior. Lines 27–42 map legacy owners. `design/phase04/VERIFICATION.md:73-94` retains visual deviations. The Phase 05 README and verification notes were workspace copies absent from this Git tree. Their claims were checked against pinned sources and CI. Do not depend on those two files in a fresh checkout. |
| `AGENTS.md`, `rust-app/README.md`, `AUDIT.md`, `ATLAS.md`, `CHRONOLOGY.md`, `LINKS.md`, `METADATA.md`, `ONBOARDING.md`, `VECTOR.md` and `rust-app/docs/vector-editor/` format, geometry, decisions, SVG, transactions, delivery, implementation and workspace docs | Persistence, business invariants, previous measurements and supported interactions. Keep the root v0.1 reference separate from the Rust product and the approved prototype. |
| [Archaeology at 23f3f95](https://github.com/Lein-zu/Wiki-test.-/tree/23f3f955ed05ec38fa159458c2e5321ef3354488/docs/archaeology) | Read all twelve reports, including architecture, dependencies, symbols, reuse, divergence, history, dead code, debt, verification and ledger. They describe an earlier main snapshot, `5a13330665326bba99057a63a44dd1f935af6aee`. Compared the core and command sources and recounted production handlers at the current pin. |
| Earlier redesign lines [exploration](https://github.com/Lein-zu/Wiki-test.-/tree/fc203bbac661e3cca225517017558bf8fad517e4), [Meridian](https://github.com/Lein-zu/Wiki-test.-/tree/48c4f5654588f8faa955a0d201c2c28adb3f6f75), [Windows materials](https://github.com/Lein-zu/Wiki-test.-/tree/64c5c3edb7880f6b12acebcab8d4ebf1dee94841), [prototype v2](https://github.com/Lein-zu/Wiki-test.-/tree/5207b013ad937a26469615491a46d7acf85f6747) and [prototype QA](https://github.com/Lein-zu/Wiki-test.-/tree/5ff26b68a35a8c9f89ea87b4bd85db65c7eb33b9) | Reviewed earlier specifications, research, design system, implementation, phase reports, workbench, accessibility, performance, visual and material verification as historical evidence. The [other branch's vector interaction report](https://github.com/Lein-zu/Wiki-test.-/blob/64c5c3edb7880f6b12acebcab8d4ebf1dee94841/rust-app/docs/vector-editor/interaction-verification.md#L7-L13) describes point history, clipping and selection work missing from the equivalent Sage paths. Do not transfer its test results or native implementation to this branch. |

## What runs and who owns it

### Dependency and command boundaries

1. Trunk stages the release client from `rust-app/index.html:7-15` and `src-tauri/tauri.conf.json:6-20`. `src/main.rs:1-9` mounts Leptos CSR. `rust-app/Cargo.toml:6-20` disables default core features for WASM. `core/Cargo.toml:7-26` and `core/src/lib.rs:1-17` gate Git, sample, store and workspace. `src-tauri/Cargo.toml:10-23` links the storage-enabled core and Windows-only interfaces. Shared types and pure calculations can run in the browser. SQLite, file publication and Git remain native.
2. Locked integration is Leptos 0.7.8, Tauri 2.13.1, tauri-runtime-wry 2.14.0, webview2-com 0.39.1 and Wry 0.58.2. See `rust-app/Cargo.lock:1926-1927`, lines 3857–3858, 4049–4050, 4736–4737 and 5066–5067. A crate version does not identify the installed WebView2 runtime.
3. `src/api.rs:5-25` invokes `window.__TAURI__.core` with serialized objects. `Editor::call` at `src/ui.rs:120-138` supplies generation for scoped requests. `src-tauri/src/main.rs:54-104` opens the app data workspace and registers 40 commands. The two shell handlers are `editor_pending` and `configure_materials`. The other 38 are in `commands`. Each name has a client reference. The literal cross-check cannot validate every payload or response.
4. `work` at `src-tauri/src/commands.rs:18-37` takes the desktop mutex inside a blocking task and checks generation before the operation. `choose_workspace` at lines 50–66 and `atlas_vector_file` at lines 910–944 perform native selection separately. The latter checks generation after the picker. `atlas_vector_sketch` at lines 945–957 follows the same scope. `Workspaces` at `core/src/workspace.rs:151-165` clears resident vector state on activation. The single serialized owner simplifies integrity but constrains throughput (LF06-024, LF06-025).
5. The business boundary is strongest on persistence. Interaction policy remains distributed. `Editor` coordinates routes, drafts, eligibility and commands. Vector tools turn input into core geometry, and the almanac projects exact calendar moments into cells. Duplicated lock, focus and selection decisions explain why isolated core tests miss LF06-001 through LF06-008 and LF06-011 through LF06-019.

### State, rollback and error flow

- `src/ui.rs:99-118` and lines 549–564 combine busy state, Wiki dirtiness and two at-risk flags. Failed and successful operations share message text. A busy second submission returns immediately. `set_workspace` at lines 174–192 resets filters, histories, private confirmation and the draft. `App` at lines 573–624 and 692–711 retains active components under hidden routes. The resize listener in `src/presentation.rs:96-100` is removed on cleanup.
- `src/atlas_ui.rs:126-142` invalidates Atlas state on epoch changes. `src/chronology_ui.rs:45-83` loads by generation and revision even when the panel is hidden. `src/chronology_ui/editor.rs:281-305` and lines 476–478, 528–539 protect form input. The chronology view at `src/chronology_ui.rs:412-444` separates applied draft operations from the conditional Almanac. `src/chronology_ui/almanac.rs:53-73` limits a day preview to three event titles. Timeline remains the source for the full list. U3 checks discoverability and date correctness.
- `src/ui/tutorials.rs:77-109` and lines 244–258 manage the first-use preference and isolated sample actions. Shared controls still expose distinct workspace switch paths (LF06-019). Local layout settings and raster sketch storage require different failure behavior (LF06-026).
- Vector editing distinguishes unfinished work, proposals and applied drafts. Knots have their own compare-and-set sketch. A proposed transform carries a temporary receipt. Apply records a local recoverable draft. Save Atlas publishes it. See `src/atlas_ui/vector/recovery.rs:15-115`, `core/src/workspace.rs:286-378` and `core/src/atlas/storage/session.rs:574-609`. Undo, close and recovery tests must identify the current state instead of treating all visible geometry as saved.

### Persistence, SQLite and filesystem safety

- `Store::open` at `core/src/store.rs:34-57` builds an **in-memory** SQLite FTS5 index with documents, names and directional links. `refresh` at lines 90–112 rebuilds transactionally with the dirty flag set. `update_index` and `ensure_index` at lines 594–622 recover derived state. Search, backlinks and metadata need to converge with Markdown after a restart. Repairing a persistent SQLite database would target the wrong layer.
- `save_locked` at `core/src/store.rs:438-525` checks expected content, validates data and maintains names. Lines 700–759 inspect links, handles and platform-specific path attributes. `write_atomic` at lines 769–799 uses a synced temporary file and checks the publication precondition. New files have no-clobber handling. Windows reparse protection, Unix no-follow and link checks and cooperative locks reduce accidental replacement. External concurrent replacement, multi-file partial completion and rename recovery have distinct boundaries (LF06-014, LF06-027).
- `core/src/chronology/storage.rs:164-213` verifies snapshot and journal consistency. Lines 335–378, 438–475 and 478–520 separate edit, publication and checkpoint. A published save followed by a failed checkpoint needs a distinct status. `core/src/atlas/storage/session.rs:90-128` replays segments, lines 387–404 check the vector write, lines 513–521 cover save state and lines 717–800 protect sketches by digest. `core/src/atlas/storage/session/vertex.rs:90-122` checks the resident cache against disk. These are substantial safeguards. Interrupted I/O and actual restart still need D1 and D3.

### Security and offline operation

- `src-tauri/tauri.conf.json:12-20` exposes global Tauri, declares an empty capability list and restricts scripts to local code plus WebAssembly evaluation, styles to local/inline, images to self/blob and connections to self and IPC. Frames, form destinations and base changes are blocked. The registered application commands remain a trust boundary. The capability list alone cannot establish safe behavior.
- `render_with_resolver` and `parse` at `core/src/markdown.rs:54-98` and lines 171–241 control what reaches the Wiki HTML sink at `src/ui.rs:1183-1200`. The local navigation handler and escaping tests at `core/src/markdown.rs:276-286` matter because that sink interprets HTML. `core/src/atlas/vector/exchange.rs:339-456` and lines 464–565 parse supported SVG as drawing data. Verify with inert fixtures, allowlisted local links and existing rejection tests in S2.
- `src-tauri/src/commands.rs:262-278` and `core/src/workspace.rs:540-562` gate explicit Git synchronization. `core/src/git/sync.rs:11-60` and lines 91–123 constrain target and incoming history. Article, Atlas and chronology commits have separate scopes. The frontend stages local assets. No required runtime CDN surfaced in the release path. First-time tool installation and explicit Git operations have different network needs. A disconnected installed session with actual WebView2 remains unverified (LF06-019, LF06-025, LF06-028).

### Presentation, accessibility and native effects

- `design/phase04/build.sh:4-6` compares five approved stylesheets and three SVG files byte for byte. The legacy root page is isolated. The production app imports a Rust lab module with dead-code allowance and retains application-specific overrides, including duplicate event position rules. The old global dark shell was replaced. No deletion of compatibility code is justified by the lab inventory alone (LF06-009, LF06-010, LF06-029).
- The shell uses real buttons, a named dialog, inert background and semantic toggles. The vector canvas has a keyboard label and shortcuts at `src/atlas_ui/vector/render.rs:657-662`. The command filter, focus return, modal cycle, splitter values, calendar selection and weekday contrast remain incomplete (LF06-004 through LF06-008, LF06-011). Compare against `design/phase03/CONTRACTS.md:9-25` and the [W3C dialog pattern](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/). Browser keyboard coverage cannot certify Narrator or forced colors.
- Native Mica uses the main Tauri window, Win32 DWM and the WebView2 controller. `src-tauri/src/materials/native.rs:22-97` checks local session, composition, Windows effects and high contrast, requests `DWMSBT_MAINWINDOW`, extends the frame, and reads back both DWM and controller alpha. `src-tauri/src/materials.rs:14-43` chooses mica, opaque, disabled, unavailable or unsupported. `rust-app/style.css:194-209` exposes only the title strip under a 92% title tint. Opaque mode can still allow displacement. A visible lens cannot certify Mica (LF06-020).
- `assets/phase05/materials.js:3-60` gates the lens by runtime, user preferences and visibility. File, Edit, Help, the floating Atlas tools and operation status are targeted. Lines 62–135 serialize native updates and remove observers on shutdown. `assets/phase05/lens.js:14-82` uses locally encoded SVG displacement with an 8–600 by 8–280 px size range, a 125,000 px area limit and a four-entry cache. `assets/phase05/LIQUIDGLASS-LICENSE.txt` accompanies the local assets. Tile disposal, hidden views and rapid filter churn warrant separate measurements (LF06-021, LF06-022).
- `src/atlas_ui/vector/render.rs:593-634` disconnects the resize observer and attempts incremental index refitting before rebuilding. A fast overlay path does not remove the client document clone, native verification or full-list work (LF06-023).

## Existing verification at the exact pin

The results below predate this audit. They are evidence of particular workloads. No test was rerun in Phase 06A.

### Build, functional and dependency checks

[Desktop workflow 51722899040](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899040) uses `.github/workflows/desktop.yml:17-41` and lines 43–112. The [Ubuntu job](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899040/job/159893576575) recorded 100 passing default core tests and the [Windows Server 2022 job](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899040/job/159893576529) recorded 93. Both skipped nine by default, passed three no-default library tests and six host tests, and passed format, Clippy and build jobs. Platform counts overlap. Do not add them as unique tests. The host results cover five command tests in `src-tauri/src/commands.rs:538-907` plus one mock material test in `src-tauri/src/materials.rs:70-88`. The latter exercises rollback order and enable failures without DWM or WebView2.

[Chronology workloads](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899040/job/159893576255) separately ran the ignored scale case in debug and release. [RustSec](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899040/job/159893576563) used cargo-audit 0.23.0 on 489 dependencies and completed with two allowed maintenance warnings (LF06-028). Build artifacts do not certify installation or upgrades.

| Area | Positive evidence | Unverified edge |
|---|---|---|
| Wiki, registry, links, Git | `core/tests/workspaces.rs:13-238` and `core/src/git/tests.rs:67-189`, lines 204–334 and 457–560 cover workspace and scoped local Git behavior. | Multi-writer publication timing, interrupted batch feedback, blocked helper and disconnected native UI. |
| Atlas and Vector | `core/tests/vector.rs:154-194`, lines 290–319, 398–464, 540–566, 911–990, 1068–1108 and 1185 onward cover replay, receipts, sketches, winding, vertex moves, external edits and switching. `tests/vector_browser_smoke.py:97-145` drives a native test bridge. | Initial restore races, off-sheet gestures, in-progress undo, no-map flicker on WebView2, real pickers and restart. |
| Chronology | `core/tests/chronology.rs:561-728` and lines 831–925 cover journal conflicts, decimal persistence, calendar oracle and extremes. | Calendar view continuity, selection semantics, long labels, input method state and cross-module dates on desktop. |
| Shell | Production screenshots, browser smokes, isolated optics and a hosted native launch sample. | Screen reader, compact focus, high DPI, real DWM success, native process-tree retention and stable disk timing. |

### Rendered client

[Production run 51722899049](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899049/job/159893575907) · [capture archive 17824655329](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899049/artifacts/17824655329) · SHA-256 `2ca9cdfe3e45946d3856c2c945bd4ca7c1a8982025d262a7432788ace9f9f7b5`.

The JSON reports 33 paired captures, no page errors and matching sampled rectangles. The harness measures ten regions. At 1440 px the reported raw changes were Wiki 13.6%, Atlas 48.0%, Vector 39.6%, Timeline 22.9%, Calendars 20.1%, Workspace 10.4%, Settings 6.7% and Onboarding 2.2%. Record and control differences contribute. Prioritize the Atlas instruments, Vector hierarchy and handles, Timeline placement and inspector controls. The pass condition in `design/phase04/compare.py:254-258` cannot certify those surfaces (LF06-010, LF06-029).

The hosted Chromium smoke measured 10,003 events over 20 pans at 16.8 ms p95. The synthetic vector workload in `tests/vector_browser_smoke.py:29-94` loaded 30,000 objects and 300,000 vertices in 688.6 ms, with 16.7/16.8/16.7 ms fit, zoom and drag callback p95, zero static strokes and 105 preview updates. The mock replaces the dense native command path. Earlier storage measurements at `rust-app/AUDIT.md:49-57` reported 67.90 ms median and 152.33 ms p95 per 30,000-road edit against a 50 ms goal. The metrics cover different operations. No new storage speedup is established.

### Material and memory evidence

[Phase 05 run 51722899042](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042) paired the previous production revision `f9326ea2a3401d18fa7d8c92b48496beb3a9a698` with the audited client. [Paired release 17823363047](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/artifacts/17823363047) SHA-256 `ece61ae4d2d8827e88a3d59c2ac1c343c3cb9243170f0c43a4b074b215e74e02`. The after WASM SHA-256 `b7f0381f19ab7eb6196403edd6f54e6102cd2a8bbc317d1cdfffad1cf04f9263` also matches presentation evidence.

- [Chromium probe](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/artifacts/17824310680) and [WinForms WebView2 probe](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/artifacts/17823812661) both changed **120 rim pixels and zero center pixels** at the threshold in `design/phase05/check.py:7-18`. Chromium 136 and WebView2 131 demonstrated displacement on the isolated striped fixture. The latter uses `design/phase05/webview.ps1:1-56`.
- [Browser evidence](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/artifacts/17824461127) uses synthetic IPC, 1440 × 900 at scale 1, three paired sessions. `design/phase05/browser.py:14-53`, lines 79–137 and 274–352 measure clients, memory and filter behavior. After warm-up, 40 same-size openings needed no new encodes. Recorded cleanup removed filters and URLs. No external requests or page errors were recorded in this workload.
- [Windows host job](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/job/159894471241) uses the actual Tauri client on Windows Server 2022 in `design/phase05/windows.py:14-31`, lines 51–104 and 115–121. **All six candidate launches reported opaque.** A File lens was present. The host timings use instrumented release clients on CI. No physical Windows 11 Mica session is in this evidence.

| Scope and metric | Before | Audited client | Interpretation |
|---|---:|---:|---|
| Chromium tree PSS, KiB | 304,595 | 328,055 | +7.70% under matched browser workload |
| JS used heap, bytes | 4,330,372 | 4,964,456 | +14.64% for this submetric. Collection timing matters. |
| Chromium File callback p95 | 16.8 ms | 16.8 ms | A callback interval cannot prove every frame met 16.67 ms. |
| Chromium module switch p95 | 16.8 ms | 16.9 ms | Synthetic service data |
| Windows warm launch median, last five | 1,212.42 ms | 1,252 ms | Hosted environment only |
| Windows aggregate private bytes | 184,057,856 | 185,155,584 | +0.60% with fallback |
| Windows summed RSS, bytes | 393,224,192 | 402,542,592 | Shared pages can be counted twice. |
| Windows callback p95 | 17.2 ms | 17.4 ms | Physical frame delivery remains unqualified. |

A bounded snapshot cannot diagnose growth over time. Use the matched tree and idle measurements in M3 and P1. The guide's targets are warm ≤1.5 s, cold ≤3 s, module ≤200 ms, 60 FPS at 16.67 ms, memory regression ≤10%, zero required CDN or data loss and complete offline authoring. Final acceptance remains open.
