# Phase 06A · Architectural risks

**design/prototype-sage · a0eada708b80b14fc5a0c88c378c30561f170006 · 2026-12-25**

All entries are open. Severity estimates the impact **if** the concern materializes. The source observations below are traceable. The possible failure or performance impact still needs the linked [test](TEST_PLAN.md). No leak, lost published file, exploit or successful Windows 11 composition is inferred from source alone. Use the same ID if a risk becomes a [confirmed bug](BUG_LOG.md), linking both records. Paths under the application start at `rust-app/`. Paths under `design/` and `.github/` start at repository root.

## Prioritize before broader testing

### LF06-012 · High · Initial sketch recovery race · V3

`Restore` in `src/atlas_ui/vector/recovery.rs:15-45` starts a read, checks identity on return and installs an offer asynchronously. Lines 46–69 skip protection until ready. `Studio` in `src/atlas_ui/vector.rs:438-443` and `pointer` in `src/atlas_ui/vector/tools.rs:281-295` gate edits on an offer, with no check of read readiness. If input arrives first, the new knots can be unprotected. Resume at `src/atlas_ui/vector/recovery.rs:107-113` assigns the old knots directly. Delay a real read with an existing sketch. Retire the risk only if early input is prevented or retained through reconciliation and navigation.

### LF06-013 · High · Close-warning delivery · S1

`App` in `src/ui.rs:549-564` asynchronously mirrors `Editor::locked` into a boolean. A rejected invocation sets a status message. `CloseGuard` in `src-tauri/src/main.rs:13-53` starts conservatively, then allows native close immediately when the last delivered value is false. The guard is separate from the workspace lock, which keeps prompts responsive. A delayed or failed transition after a clean acknowledgement could leave a new dirty edit unwarned. Check rapid and failed delivery with a disposable article, including Keep working. A browser mock cannot certify OS close behavior.

### LF06-014 · High · External writer and crash boundaries · D1

`Store::begin_write` at `core/src/store.rs:71-84` coordinates cooperative writers. `write_atomic` at `core/src/store.rs:769-799` syncs a temporary file, rechecks a precondition, then publishes via persist or no-clobber. An existing-file check and the OS replace are separate operations. There is no parent directory sync here. `rename_locked` at `core/src/store.rs:324-363` publishes the destination before removing the source and can report that both remain. A simultaneous independent editor or interruption could leave an unexpected result. Distinguish an explicit, recoverable duplicate from a silent overwrite. Ordinary stale-save tests cover only the first boundary. Durability across actual power loss remains unqualified.

## Interaction and lifecycle

### LF06-015 · Medium · Selection after drawing · V1

`draw` in `src/atlas_ui/vector/tools.rs:222-234` forces open paths to no fill. After Apply, `install` and `State::select` in `src/atlas_ui/vector.rs:277-295` and `src/atlas_ui/vector.rs:95-108` copy the created object's style back into active ink. The next rectangle at `src/atlas_ui/vector/tools.rs:469-481` can inherit no fill. `scene::hit` in `core/src/atlas/vector/scene.rs:145-195` accepts the outline but uses interior winding only for filled paths. The active tool also persists across `cancel` at `src/atlas_ui/vector.rs:77-82`. Check Select, edges, interior, Nodes and the object list at `src/atlas_ui/vector/dock.rs:350-380`. This can explain a missed selection. A general inability to edit shapes has not been demonstrated.

### LF06-016 · Medium · Pointer capture interruption · V2

`pointer` takes capture at `src/atlas_ui/vector/tools.rs:313-325`. `Board` in `src/atlas_ui/vector/render.rs:657-662` handles pointer cancel but has no lost-capture handler. Blur resets the space key. Check Alt+Tab, forced release, cancel and re-entry for a stuck drag or an unexpected commit. Browser-delivered cancellation may already resolve some cases.

### LF06-017 · Medium · Preview lifetime across routes · V4

`Editor::locked` at `src/ui.rs:99-104` excludes proposals. `open_id` at `src/atlas_ui.rs:366-389` can replace a map. `install` and `Studio` in `src/atlas_ui/vector.rs:253-270` and `src/atlas_ui/vector.rs:481-484` keep a proposal separate from the saved draft and clear only the client preview on Cancel. The native receipt in `core/src/workspace.rs:294-298` and `core/src/workspace.rs:357-378` is generation-bound and replaced on a later non-Apply request. A user can mistake a transient preview for protected work. One cancelled plan may also remain resident until invalidated. Check visible disposition, stale receipt handling and memory release. This is bounded retention, not evidence of cumulative growth.

### LF06-018 · Medium · Two canvas focus flags · U2

`Studio` at `src/atlas_ui/vector.rs:451-454` toggles both vector focus and `Layout::canvas_focus`. `State::clear` at `src/atlas_ui/vector.rs:83-93` and dock handlers at `src/atlas_ui/vector/dock.rs:115-118`, `src/atlas_ui/vector/dock.rs:287` and `src/atlas_ui/vector/dock.rs:338` clear only the local flag. `Layout::visible` at `src/presentation.rs:118-126` still reads the other flag. Check the explorer and ability to reveal it after opening validity, switching maps and returning from a link.

### LF06-019 · Medium · Workspace switching and Git scope · S2

`src/ui.rs:794-807` and `WorkspaceControls` at `src/ui.rs:885-923` own separate workspace actions. `Editor::set_workspace` at `src/ui.rs:174-192` clears data and history. `src/ui.rs:926-946` derives commit label and command from the underlying Atlas and Chronology active flags. These agree with each other. The previous module can still be unexpected in the Workspace view. Check context, typed commit message, private confirmation and file set after either entry path using two isolated repositories.

## Native materials and resource costs

### LF06-020 · High · Windows 11 Mica is unqualified · M1

`preferences_allow` and `Desktop` at `src-tauri/src/materials/native.rs:22-76` verify settings, DWM backdrop type and controller alpha. `apply` at `src-tauri/src/materials.rs:14-27` reports success only after both enables. The rollback discards the result of clearing DWM and the disabled branch reports disabled even if solid restoration fails. `configure` at `src-tauri/src/materials/native.rs:79-97` awaits a UI callback. `assets/phase05/materials.js:62-135` serializes preference changes without an explicit timeout. Host callback failure or an OS preference change without a refresh event could leave stale state. All six archived candidate launches used opaque fallback. Require live Win11 evidence with real preference transitions, including rollback. Lack of hardware evidence is a release qualification risk, not a finding that Mica is simulated.

### LF06-021 · Medium · Displacement support and rapid resize · M2

`supported` at `assets/phase05/materials.js:3-10` checks Chrome major, SVG and CSS support. `observeSurfaces` at lines 12–60 limits observed DOM targets. `assets/phase05/lens.js:14-53` limits dimensions and caches four encodings. Lines 53–82 remove filter nodes and revoke URLs. Distinct resizes can have concurrent encodes beyond the cache's resident count. A parsed CSS property cannot prove visible refraction on every driver or DPI. Check rim displacement, legible centers, rejection of oversized targets, clean removal and a plateau after resize. No WebGL context is created by this path.

### LF06-022 · Medium · Tile and hidden panel retention · M3

`bitmap` at `src/atlas_ui/vector/render.rs:36-96` limits concurrent jobs to six and caches about 128 tiles, explicitly closing evicted bitmaps. A late completion after disposal returns without an explicit close. `Board` at lines 593–630 refreshes rendering state. `App` at `src/ui.rs:692-700` also keeps inactive panels mounted. Compare the raster `TileImage` cleanup in `src/atlas_ui/viewport.rs:179-244`. Check native graphics memory and process-tree memory across large maps, hide, replace and dispose. A warm cache or deferred garbage collection alone is insufficient to diagnose a leak.

### LF06-023 · Medium · Large edit latency · P1

`install` at `src/atlas_ui/vector.rs:173-202` clones the typed map for a private vertex preview. Other updates at lines 209–251 involve raw document processing. `Board` at `src/atlas_ui/vector/render.rs:600-634` and `Dock` at `src/atlas_ui/vector/dock.rs:350-373` add index and list work. `VertexSession::checked_dir` at `core/src/atlas/storage/session/vertex.rs:90-122` retains disk checks for correctness. Compare pointer-only drawing with a real preview, Apply, undo and save at scale. Fast animation callbacks do not bound persistence latency.

### LF06-024 · Medium · Work queue and article size · P2

`Editor::run` at `src/ui.rs:106-118` drops busy submissions and presents success and error through the same text channel. `list` at lines 140–165 performs sequential requests including the metadata index. `work` at `src-tauri/src/commands.rs:18-37` serializes native state access inside blocking tasks. `read_article` at `core/src/store.rs:700-733` reads the whole string. Large local corpora or a stalled process may hold up unrelated commands. Measure ready time, visible feedback and peak memory with bounded synthetic data. Verify that an ignored action never appears successful.

## Storage, offline use and maintenance

### LF06-025 · Medium · External Git lifetime and trust · S2

`core/src/git.rs:502-513` and `core/src/git.rs:519-592` limit diagnostics, environment and transport behavior, but the process wait has no overall application deadline. `core/src/git/sync.rs:11-60` and `core/src/workspace.rs:540-562` enforce repository and consistency preconditions. The Git installation, repository configuration and the user's assertion of privacy remain trust dependencies. Exercise local fixtures and disconnected operation. Do not test against a personal remote or infer remote privacy from a checkbox.

### LF06-026 · Low · Browser profile persistence · D2

`read` and `write` at `src/presentation.rs:43-57` fall back silently or ignore a failed preference write. Lines 80–100 and 128–133 key layout by workspace path. Disabling future remembering in `src/ui.rs:859-877` need not erase existing keys. Raster drafts at `src/atlas_ui/sketch.rs:172-240` use separate profile storage with error handling. Verify denial, quota and restart behavior in a throwaway profile. Avoid exposing path keys or lore in evidence. Native vector recovery is a separate channel.

### LF06-027 · Medium · Partial batch and stale derived views · D1

`bulk_tags` in `core/src/store.rs:209-276` preflights, then writes articles in order. A later error can produce a partial outcome with a saved count. `src/ui/metadata_panel.rs:56-88` refreshes the editor. `update_index` and `ensure_index` at `core/src/store.rs:594-622` maintain a dirty marker and rebuild. Check a partial batch followed by refresh, search, backlinks, metadata and reopen. The multi-file operation is intentionally not a single SQLite transaction. The risk is a missed partial result or stale presentation.

### LF06-028 · Low · Dependency maintenance · B1

The pinned RustSec job reported `paste 1.0.15` and `proc-macro-error2 2.0.1` at `rust-app/Cargo.lock:2687-2688` and `rust-app/Cargo.lock:2875-2876`. Track [RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436.html) and [RUSTSEC-2026-0173](https://rustsec.org/advisories/RUSTSEC-2026-0173.html) against the locked dependency trees. The build also warned about future compiler compatibility. Neither warning proves a runtime compromise.

### LF06-029 · Medium · Cascade drift and visual acceptance · Q1

`rust-app/index.html:7-15` loads shared CSS before the production adapter. `rust-app/style.css:32-38` overlaps `materials/components.css:15-22`. The instant event rule at `rust-app/style.css:128` sets a 12 px top offset and the later rule at `rust-app/style.css:176` sets 25 px. Styles at lines 194–209 also depend on material state. `design/phase04/VERIFICATION.md:79-94` records remaining module differences. Review actual clipping, grouping and hit areas with real documents and the approved prototype. CSS precedence is deterministic. The impact on usability remains unqualified.
