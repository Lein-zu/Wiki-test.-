# Migration and verification plan

## Phase A migration order

Use these slices in the new A–E sequence. The numbered Phase 2 plan below predates the current implementation. Preserve its regression cases. The [current inventory](REDESIGN_IMPLEMENTATION_REPORT.md) identifies the existing owners. The [reference manifest](phase-a/references.json) and [source audit](../../DESIGN_SOURCE_AUDIT.md) allow subsequent work to focus on changes since the pinned revisions.

| Assignment | First change and scope | Evidence required before widening scope |
|---|---|---|
| A · current | Freeze source, token registry, behavior and material contracts, screens and measurements | Registry and source checks pass. No app, native, workflow, installer or workspace changes |
| B · foundation | Add reusable control primitives in the existing Rust UI crate. Start with an action, named icon, field and one grouped toggle. Exercise the registry under a development-only host using existing CSS roles and local assets | Verify the [state matrix](COMPONENT_CONTRACTS.md), label forwarding, one callback per activation, contrast with effects off and keyboard focus. Keep the public shell and module views unchanged |
| B · remaining families | Extend the same primitives to native choices, slider, trigger, disclosure, toolbar, inspector, scroll area, feedback and floating surface. Include the gallery only in development | Compare light, dark, System, reduced motion, performance and forced colors. Assert no demo asset or dependency in the release bundle. End Phase B here |
| C · shared shell | Replace the original variables in place, update parity tests, then bind title, menu, rail, status, Appearance, Panels, WorkspaceControls, tutorials and separators | Preserve title index and local records, native frame, workspace guard and keyboard restore. Check the [fit algorithm](WORKSPACE_LAYOUT_SPEC.md) and reopen before touching modules |
| C · Wiki | Migrate article actions, search, hierarchy, metadata, tags, templates, links, backlinks and history in small batches | Edit → collapse → search → rejected save → restore. Preserve draft, raw properties, stable targets, caret and scroll. Exercise empty, loading, error and conflict routes |
| C · Atlas | Bind map controls, date and validity, scale, inspector, layers and settings to shared primitives | Test pan, zoom, fit, measurement and historical restrictions before and after Focus. Restore the same map, era, selection and camera |
| C · Vector | Bind Launch, Studio, quick tools, Dock and Restore. Keep both canvas owners, transaction path and rendering code intact | Exercise [vector regressions](../../rust-app/docs/vector-editor/interaction-verification.md). Explicitly test repeated empty entry, boundary capture, cancelled drag, local and durable undo/redo, overlapping shapes, node edits, transforms, Apply/Cancel and save/reopen |
| C · Timeline | Migrate axis and calendar fields, chart controls, records, conversion and status | Retain unknown dates, uncertainty, huge ticks, forms, selection and historical links to Atlas. Test chart keyboard navigation and input during a resize |
| D · effects | Profile the existing palette first. Evaluate each interaction and bounded optical enhancement separately using [material rules](MATERIAL_SYSTEM.md) | One controlled comparison per effect, repeated open/close, focus and context loss, device fallback and [paired profiling](PERF_METRICS.md). Reject an effect that conceals an action or degrades precision |
| E · independent audit | Run complete regression, accessibility, rendering, native acceptance and packaging checks against the same commit | Attach evidence and remaining exceptions. Record installer SHA and build commit. Main requires separate explicit approval |

### Change discipline and rollback

Use existing controls as adapters around unchanged module handlers. Replace one family in one owner per reviewable commit. Keep the same accessible names, selectors used by smoke tests and DOM identity where state survives. Remove obsolete style rules only after finding all consumers. Never run two live shells, duplicate IPC handlers or hide a second editor for comparison.

Before and after each integration slice, capture the same fixture and check workspace files for unintended writes. Compare screenshot geometry and keyboard traces against [the baseline](VISUAL_REGRESSION.md). On data loss, focus loss, stale results, repeated writes or unbounded work, stop expanding that slice. Revert its view and style commit together. Restore corresponding parity assertions, leave user data and saved preferences intact and rerun the affected tests. For an optical failure first select the opaque fallback. Reverting visual code must never require rolling back a document schema.

## Historical numbered-phase plan

Phase 2 ends with this design, the [baseline](PERFORMANCE_BASELINE.md) and isolated probes. This plan describes future work for an explicitly assigned Phase 3. The product entry point, Cargo manifests, CSP, legacy index.html and workspace schemas remain unchanged. Use [architecture](UI_ARCHITECTURE.md), [contracts](COMPONENT_CONTRACTS.md), [tokens](DESIGN_SYSTEM.md) and the [approved sample](mockups/meridian-pastel-sample.html) together.

## Validate the foundation

- [meridian.rs](validation/meridian.rs) implements pure dock resolution and stale read rejection. ReadSlot consumes a result once. Its caller issues a fresh key on every request and invalidates on lifecycle change. It must never suppress a write acknowledgement.
- [probe.rs](validation/probe.rs) binds Leptos signals to an accessible inspector toggle, with independent requested and adaptive visibility. The width slider drives a synthetic client width. The output and named region expose the result. This is a wiring test only, with no complete drawer, persistence or real document.
- [check.mjs](validation/check.mjs) is an independent arithmetic and contrast oracle using no runtime packages. Output after the count is nominal width, scale, CSS width, CSS height, original pane width, original Atlas CSS height, Wiki center, canvas center, requested split center and shell content height. The final rows are foreground, background and ratio. The sample edge is a diagnostic comparison.

From a disposable checkout at the Phase 2 revision, run these POSIX commands with the repository toolchain installed. Only the independent model has run here. Use a clean copy so temporary examples cannot shadow existing work.

```sh
node docs/design/validation/check.mjs
cd rust-app
rustc --edition=2021 --test ../docs/design/validation/meridian.rs -o /tmp/lf-meridian-tests
/tmp/lf-meridian-tests
mkdir -p examples/probe
cp ../docs/design/validation/meridian.rs examples/probe/meridian.rs
cp ../docs/design/validation/probe.rs examples/meridian_probe.rs
cargo check --locked -p loreforge-ui --example meridian_probe --target wasm32-unknown-unknown
```

The probe references a subset of the policy, so unused item warnings are possible. Exercise 1366 → 1120 → 1366 in a CSR harness. The map center should go 832 → 850 → 832, with inspector docked → temporary when requested → docked. Explicitly hiding the dock at 1366 should keep it closed after resizing. Verify aria-expanded, controls and keyboard activation. Promotion moves the tested policy into workbench/layout and search. Keep one production implementation and move its tests alongside it.

## Ordered migration slices

Each row is independently reviewable. Capture before/after at the same fixture and logical size. Keep the old route available during incremental validation through a build-time choice at the composition root. Mount only one owner of a document or writer. Never duplicate both full trees to compare them. Build rollback switches at next launch after normal guard checks.

| Order | Files and change | Exit check |
|---|---|---|
| 0 | Capture installed original behavior on Windows and Linux using the baseline. Pin toolchain, fixtures, dependency graph, screenshots and logs. | Repeatable measurements or explicitly scoped gaps per platform. Reproduce known B overrun before attributing changes. |
| 1 | Scope CSS tokens, theme and opaque fallbacks under workbench root. Override broad style.css header, nav, main, aside and button selectors locally. Add shared field, menu, dialog, notification and focus primitives. | Original and new controls coexist without style leakage. Contrast, keyboard, long labels and forced colors pass. |
| 2 | Split ui.rs App composition and WorkspaceControls from domain calls. Extract risk aggregation and guarded routes before changing lifetime. Map active flags together. Build shell, rail, resizers and panel policy. | Legacy close prompt, privacy checkbox reset, no unauthorized transition. Resize with unsaved text, chronology form and protected/unprotected sketches. |
| 3 | Extract stable tab registry, shared draft and view descriptors, local preferences, history, contextual toolbar and Inspector frame. Establish dispatch service now, palette presentation later. | Two views of one document cannot diverge. A hidden dirty tab prevents unsafe reset or exit. Refresh, stale completion, bad preferences and quota failure preserve work. |
| 4 | Wiki ArticleEditor, History, MetadataBrowser and MetadataPanel. Separate full width Edit and Read from optional split. Move discovery/filtering to nav and relationship tools to inspector. | Save with expected text, index warning, duplicate title, alias, moved/deleted links, template, typed metadata, tag merge, bulk edits and revisions preserve semantics. Check caret after split and IME. |
| 5 | AtlasPanel, Viewport, FeatureInspector, MapSettings and sketch protection. Move import, era, filters, layers, history and measurements into contextual slots. | Pixel/world anchoring on resize, scale and fictitious units, layer visibility, holes, shared topology, era locks, quota errors, URL cleanup and tile caps pass. |
| 6 | Vector Launch/Studio, Board, Dock and Restore in the same map session. Split gesture and base lifetimes. Keep review, semantic conversion, styles, snapping and SVG exchange. | A second tab cannot replace a pending receipt. Verify lost capture, stale Apply, lock, undo, redo, reopening and restored sketch. Drag preview does not restroke base. Repeat B/C. |
| 7 | ChronologyPanel, Timeline, DateSelector, RecordEditor, QuickEvent and Calculator. Hoist raw fields and record identity before remounting. | 80 mounted rows, table and undated views, large ticks, negative years, axis mismatch, conflicting/uncertain evidence, historical visibility and date conversion pass. |
| 8 | Settings, Git, sample world and TutorialControls. Keep local tutorial progress keys distinct. Route walkthrough anchors through the same controls. | Explicit sync only, clean and divergent Git, rejected push, staged changes, reset confirmation, leave/return, unavailable folder and interrupted setup pass. |
| 9 | Wire palette UI and bounded read providers, popover placement, keyboard and interruption handling. Add motion and conditional native backdrop last. Review logo sizes and assets. | No speculative workspace reads on empty open, partial coverage labeled, focus restored, reduced/performance paths and Windows/Linux fallback verified. |
| 10 | Remove temporary shell selection after parity, rerun full suite and package tests. Update design audit, implementation record and results. | No dropped workflows or unexplained regressions. Preserve comparison evidence for independent Phase 4. |

## Regression matrix

| Stimulus | Assert at the boundary |
|---|---|
| Open a dirty Wiki tab, split preview, open linked map and navigate back | Same verified key, exact source and original expected text, selection direction, focus and scroll. Against legacy guards refusal leaves source intact. |
| Race query A, B, close, reopen, A, refresh same generation and resolve in reverse | Only latest live result attaches. Earlier errors never replace results. Pending save completes once and is reconciled independently. |
| Edit externally between read and Save, trigger failed metadata index update separately | Conflict retains draft and comparison route. Saved-with-warning remains distinct from failed write. Keep as new draft requires unused slug. |
| Change real workspace to sample with same slug or map ID, switch during a blocked operation | Any refused switch preserves the original. A successful switch cannot show stale content, history or Git privacy consent. Verify sample reset isolation. |
| Hold a vector proposal, navigate, select historical era, use stale receipt twice | Require explicit Apply or Cancel before invalidation. Never auto-apply. Invalid token, historical or hidden locked owner cannot mutate authoritative bytes. |
| Collapse inspector halfway through record edits, move focus, change date, reopen | No lost raw JSON, dates or QuickEvent fields. Preserve chronology_at_risk. Prevent unsafe retarget. |
| Rapidly switch four modules 20 times, then remain idle for 60 s | No growing observer, listener, bitmap or Blob counts. No hidden render callbacks after settling. Check Arc uniqueness and spatial refit after return. |
| Drag past min/max, lose capture, use keyboard reset and change DPI midway | Preserve center, date and caret anchors. Never write temporary collapse into preferences. Repeat with localized title, conflict banner and 200% text. |
| Interrupt New at 30%, dismiss during search, open dialog from menu, enable performance during motion | Logical state follows last intent, no lost keystrokes, focus returns once, zero interactive ghost layers, all effects dispensable. |
| Keyboard-only traversal plus screen reader on each native platform | Verify names, expanded/selected states, status announcements, visible focus through overlays, exact dates and equivalent feature/object lists. Record failures without claiming universal conformance. |

Keep existing unit, workspace and IPC suites. Extend rust-app/tests/atlas_browser_smoke.py, chronology_browser_smoke.py and vector_browser_smoke.py using accessible roles and stable targets. Update changed visible labels with their owning slice. Preserve existing semantic assertions. Add a shell smoke for palette, tab ownership, focus and recovery plus native close and WebView tests outside the mocked bridge.

### Build and release checks for future slices

In rust-app use the pinned [workflow](../../.github/workflows/desktop.yml) and its native prerequisites. Run cargo fmt --all -- --check, cargo test --locked -p loreforge-core, cargo test --locked -p loreforge-core --no-default-features --lib and cargo test --locked -p loreforge. Run cargo clippy --locked -p loreforge-core -p loreforge --all-targets -- -D warnings and cargo clippy --locked -p loreforge-ui --target wasm32-unknown-unknown -- -D warnings. Check the WASM cargo tree, dependency audit and locked release builds. Run baseline scripts and install unsigned packages only on isolated test systems. Verify process tree, focus and material behavior directly.

### Rollback

On state loss, stale writes, unsafe close, missing commands or unacceptable performance, disable the affected presentation slice, keep the originating document alive and preserve native recovery files. Finish or reconcile any outstanding operation first. Revert the presentation commit on a branch without rewriting shared history. Rollback must work against the same Markdown, metadata, map and chronology bytes. UI-only version keys may be ignored by older builds. Never delete a workspace, reset a sample, clear all browser storage, force a sync or discard a sketch as a rollout step.
