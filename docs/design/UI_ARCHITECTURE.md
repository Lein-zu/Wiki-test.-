# Meridian Pastel workbench architecture

Phase 2 • 20 December 2026 • [approved sample](mockups/meridian-pastel-sample.html) at `b7b8045` • [brief §16](../../DESIGN_SPEC.md)

The approval selects Meridian's workbench with the pastel sample's distinct surfaces. This decision supersedes the pending language and dark default in the historical Phase 1 proposals. Keep the four module layouts and interaction intent from [directions](DESIGN_DIRECTIONS.md) and [interactions](INTERACTION_SPEC.md). The sample's disabled rail, fake window buttons, fixed text, imperative scripts and incomplete handlers have no production role.

Start with an author editing a page who follows a map reference, checks an event at an exact date, then returns to the insertion point. The UI needs three views of one workspace, one owner for each mutable document and a guarded path back. A resize, tab switch or palette invocation must never be interpreted as a save, reset, plan, workspace change or new editor session.

## Package and ownership decisions

Keep the locked CSR stack. The current lock resolves Leptos 0.7.8, web-sys 0.3.107, wasm-bindgen 0.2.130, Tauri 2.13.1 and Wry 0.58.2. No new runtime package, storage plugin, font service, JS framework or native capability is required for the foundation. Use ordinary CSS and existing serde, web-sys, Leptos and wasm-bindgen. Check individual web-sys features at WASM compile time for dialog, focus, media and visibility APIs. Enable only missing bindings. Keep storage features out of loreforge-ui.

Proposed paths below are relative to rust-app. All names introduced here are design APIs. [Contracts](COMPONENT_CONTRACTS.md) define the I/O. Only the [isolated validation code](validation/meridian.rs) and [CSR probe](validation/probe.rs) exist for the new architecture.

| Boundary | Owns | May call |
|---|---|---|
| src/ui.rs App → src/workbench/mod.rs Workbench | Root owner, one Editor, ChronologyState then AtlasState, shell and overlay slots | Existing adapters and projected view models |
| workbench/state.rs, layout.rs | Small pure transitions, routes, panel preferences, tab keys, history, focus mode | No DOM, file I/O or IPC |
| workbench/commands.rs, search.rs | Static command definitions, scoped enablement, short-lived query controllers | Typed module callbacks and read services |
| workbench/appearance.rs, preferences.rs | Validated local preferences, resolved theme, OS listeners | Storage adapter, optional narrow native effect request |
| workbench/focus.rs, overlays.rs | Focus return tokens, Escape stack, animation cancellation, bounded placement | DOM adapter and presentation callbacks |
| src/components/* | Controlled fields, tree, menus, panel frame, feedback, tabs, tool strips | Read-only projections and event callbacks |
| ui, atlas_ui, atlas_ui/vector, chronology_ui | Document state, edit validation, geometry, render caches, calendar logic, recovery | Editor::call, api::raw for existing binary tile path, core pure functions |
| src-tauri/src/commands.rs → core/src/workspace.rs | Generation check, serialized workspace access, expected values, native receipts and Git | Existing storage, validation and indexing |

The shell never imports portable map internals or parses chronology JSON. Module adapters emit small labels, availability, inspector targets and routes. A command resolves the latest target at dispatch. Modules keep their private mutation methods. Future integrations can add typed targets and providers in Rust when implemented. No dynamic plugin host or visible future entries.

## State lifetimes

1. At mount, create root-owned handles once, as in ui.rs App. Load appearance before expensive views. Keep default close protection until workspace and recovery state are known. Bootstrap workspace, catalog, metadata and article list using existing paths. A failed index leaves source files authoritative and exposes Refresh disk. Offer an explicit retry.
2. Use one active route in place of independently writable atlas_active and chronology_active. During migration project these flags from the route, with Atlas true for Vector where existing code expects Atlas. Replace *all* writes including load_checked, tutorials, history and dated navigation together. Until that step existing flags are authoritative. A pending destination is separate from the active route. Commit history and focus only after successful resolution.
3. Maintain a registry keyed by (workspace generation, document key). Article keys prefer a verified stable ID, otherwise a checked slug, or a session nonce for an unsaved article. On Save or rename, reconcile aliases, both history stacks and tab keys after successful readback. Prevent identity collision. For history with an id: reference preserve stable_slug and load_checked. Do not follow a reused slug on identity mismatch. Use map ID for the single Atlas/Vector document, with era and tool under view state. One chronology document owns axis, selected event and inspection Moment. A second view shares document state and has its own ViewId, focus and scroll.
4. Keep tab descriptors cheap. Store visible order in a small signal, active key in another. Key Leptos For by stable TabId, never by title or index. Retain dirty buffers outside conditional view owners. For variable-lifetime buffers use reference-counted ArcRwSignal or explicit owned records removed on close. Keep browser-only objects in local storage handles with cleanup. Avoid arena allocations per keystroke or tab on the permanent root. No body, Arc<Document>, scene tree or canvas in route, overlay or history data.
5. Keep the existing single map session and single chronology session. Inactive map tabs are references plus camera/selection, never independently mutable sessions. When another map would replace a live proposal, pending write or unprotected sketch, require resolution first. Protect local journal drafts and expose recovery when returning. Do not promise arbitrary concurrent map editing. Only evict clean, reloadable content. Retain at most the active heavy renderer and one visible Wiki split, with inactive Wiki bodies reloadable when clean. Dirty tabs are never evicted silently.
6. A workspace transition first checks all risk owners, runs the existing command, then installs its returned generation. Clear old history, selections, search requests, private confirmation and cached providers. Refresh or sync can keep the generation unchanged. Increment a local data epoch on invalidating operations even then. Keep atlas_epoch tied to actual invalidation. It clears map/vector state and closes a chronology record form today. Panel changes must never bump it. Confirm before replacing a dirty record or article. On failure retain the previous session unless native activation already succeeded, in which case show the new workspace with a load warning and retry.

## Draft and operation protocol

The current Editor::locked combines busy, sketch_at_risk, chronology_at_risk and Draft::dirty. Keep it intact until equivalent guards have regression coverage. Extract the singleton draft into keyed records carrying slug, body, expected original, edit revision, conflict and validation state. Aggregate risk over all records plus busy operations, sketch protection, live record forms and unapplied changes. Journaled changes and unsaved in-memory edits need distinct indicators. Never infer safety from a hidden view.

| Intent | Admission and completion |
|---|---|
| Change panel, focus or theme | Local only. Keep IME composition and caret. Defer changes that detach a captured editing surface until release or explicit cancellation. |
| Go to a tab or link | If legacy locked, retain guard and explain Save/Cancel. With session isolation proven, park the draft in memory, revalidate target and change view. On load failure keep source and focus. |
| Save article | Serialize through existing Editor::run path. Freeze the target during Save. Send original expected text, preserve alias validation, consume Outcome and reread persisted Markdown before rebasing. A conflict retains the draft and Keep as new draft. A completed write with failed index or reread is a separate reconciliation state. Never blindly retry the write. |
| Bulk edit, rename, refresh, Git, reset or change workspace | Recheck active generation and every affected draft. If affected set cannot be established require clean state. Preserve separate commit domains, target checks and per-push privacy confirmation. Keep existing native rejection of divergent history and draft conflicts. |
| Close tab or window | Closing a secondary view keeps the shared buffer. Last dirty view offers supported Save, Discard with confirmation or Cancel. Keep in memory only if a reachable owner remains. Native CloseGuard retains final authority. |

Serialize editor_pending notifications with one outstanding send and the latest desired state. Reconcile on completion, including rapid dirty/clean changes. A failed notification leaves an explicit persistent warning, retries the latest state and must never be treated as a successful guard. The existing boolean protocol has a delivery window. Before relaxing locks, test delayed and failed notifications and add native acknowledgement or sequence protection if needed. Never clear the guard during a transient unmount.

For reads bind generation, epoch, view and monotonically fresh request ID at issue. Allocate one ReadSlot per provider/consumer, invalidate it on close, refresh, filter, view replacement or generation change. Check both live owner and ticket before accepting results or errors. For writes pin the command, document identity, revision and native preconditions. A root controller reconciles every result even after the originating widget disappears. The global native mutex and spawn_blocking path remain. Keep single-writer admission, do not queue competing mutations behind speculative search or make a detached write look cancelled.

## Rendering policy

- Use narrow RwSignal values, borrowed with/with_untracked reads, Memo for equality-changing projections and batched transitions. Dispatch inside event handlers. Avoid an effect that writes back to its own inputs. Preserve separate gesture, camera, selected metadata, tile and document revision signals. CSS owns hover, color and geometry. Theme changes never regenerate domain models.
- Split root services from visual owners *before* replacing hidden attributes with conditional mounts. Keep ChronologyState's epoch refresh for cross-module dates, Atlas history validity, sketch protection and pending receipts alive when required. Lift RecordEditor local fields, QuickEvent, metadata form edits and vector Restore readiness/pending/digest state first. Leaving a surface cannot run a reset handler. Leptos owner cleanup invalidates arena signals, so late tasks must check the owner before reading disposed state.
- On deactivate stop scheduling paint, detach ResizeObserver, cancel pending frame handles and hover timers, release pointer capture safely, stop new tile fetches. Key completions by asset, epoch and view, revoke stale Blob URLs, close unneeded ImageBitmaps and release hidden canvases and backing caches. Existing in-flight writes and protection continue. Hidden tasks perform no recurring redraw, polling or background search. Re-entry restores logical state and revalidates revision once, then fits after a nonzero observation.
- Keep Atlas SVG culling, 160 detail tiles plus overview and 1,500 handle cap. Preserve Vector's bounded tile cache (128 entries, six pending), device ratio clamp, overscanned surface and gesture overlay. Retain refit_vertex only for matching parent, era and delta, evict affected paths, rebuild on mismatch. Avoid retaining extra Arc clones across mutation because Arc::make_mut and Arc::get_mut depend on uniqueness. Header, focus and panel drag must never trigger document cloning or native plan creation.
- Chronology retains integer Tick and Moment, bounded 80-row pages and unknown-date mode. Rebuild the interval index on document changes, query on window/filter changes. Resize preserves the visible anchor date and adjusts bounds through checked core arithmetic. Keep exact dates separate from uncertain evidence and prevent invalid historical edits. Wiki preview computes only when visible and relevant text or lookup changes, with current sanitization and link resolver.

### Recovery boundaries

The Atlas v1 feature sketch in atlas_ui/sketch.rs lives in WebView local storage keyed by workspace, map and era. Its journaled edits are separate. Vector's Restore uses atlas_vector_sketch with origin and digest. Never interchange these paths. Protected data must survive layout reset. Failed protection blocks leaving the editable context while Finish or Apply remains reachable. Chronology record fields have no implicit durable save. Applied changes use the existing journal and explicit Save chronology writes portable data. In each case expose conflict, stale-origin and recovery prompts in the owning module before restoring a saved selection.

## Persistence and platforms

Use a dedicated versioned local UI key (proposed `loreforge.ui.v1`) for non-sensitive global theme and per-module dimensions. A workspace-specific record belongs in app data under an opaque local key assigned by the native workspace manager, scoped separately for sample, default and selected folders. Until that mapping exists keep workspace tabs in memory. WorkspaceInfo.generation is process-local, never a durable namespace. Never persist credentials, private confirmations, raw paths in WebView storage, document text, recovery data, receipts or transient overlays in layout.

Example schema for a single workspace record

```json
{"version":1,"module":"wiki","docks":{"wiki":{"nav":222,"inspector":264,"showNav":true,"showInspector":true}},"tabs":[{"kind":"article","stable":"example-id","mode":"edit","splitPermille":500}],"active":0}
```

Illustrative ID only. Validate against actual resolver and workspace before restoring. Persist optional restore information for clean stable targets only, at most 24 entries and 32 KiB per record. Save final resize and settled layout after 300 ms inactivity. Flush pending local preferences on orderly switch, never wait on UI storage to protect lore. For missing, malformed or oversized data use defaults. Quota errors leave session state usable. Preserve unknown newer versions without overwriting. Migrate older known versions in memory and write after successful validation. Reset clears only the current UI record. After onboarding and recovery checks, restore descriptors lazily and skip missing or ambiguous IDs with an explanation. Never auto-run commands on restore.

Preserve native caption controls, existing CSP and empty capability list. Native material requests stay in Rust, isolated from filesystem commands. [Design system](DESIGN_SYSTEM.md) specifies policy. [Migration](IMPLEMENTATION_PLAN.md) defines validation and fallback. No production UI, window config, schema or dependency changes in this phase.
