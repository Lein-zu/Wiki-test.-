# Loreforge redesign handoff

## Phase B record

**Phase B complete in isolation.** [Green gallery CI](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50850945486) verifies the actual release WASM, component states, five viewports and production bundle isolation. [Evidence and regression review](VISUAL_REGRESSION.md) preserve the captures and the corrected theme-switch contrast issue. The exact tested source is `3e383ce`; the handoff/evidence commit is documentation only. No production module adoption, native effect changes or advanced interaction implementation. Ordinary desktop CI remains independent of the gallery; no desktop runtime or installer acceptance is claimed.

The reusable Rust controls and generated material styles are described in [PHASE_B_COMPONENTS.md](PHASE_B_COMPONENTS.md). The [development-only gallery](../../rust-app/gallery/README.md) is a separate Leptos example. It does not change the normal product entry or any module. For Phase C, adopt the tested primitives family by family using the existing migration order.

## Phase A record

**Scope complete for inspection and design-system consolidation.** The [complete specification](../../NEUMORPHIC_REDESIGN_SPEC.md) covers all five phases. That historical assignment ended before foundational component implementation. No changes to production code, assets, workflows, permissions, dependencies, lore, installer or stable branch. No gallery or module migration.

Branch `design/windows-native-mica` at [3cb32ea](https://github.com/Lein-zu/Wiki-test.-/commit/3cb32ea1f55c9e61921b303815b6fbcebfd678b1) was nine commits ahead of `design/meridian-lilac-materials` with no divergence. Its parent [d15020c](https://github.com/Lein-zu/Wiki-test.-/commit/d15020c5450b4ead55c182c7ea59b842956cabeb) is the identical runtime used for the baseline. Keep all work on the experimental branch.

### Start here when Phase B is assigned

1. Read the [target roles](DESIGN_TOKENS.md), [material resolution](MATERIAL_SYSTEM.md) and [control contracts](COMPONENT_CONTRACTS.md). Use [interaction](INTERACTION_SPEC.md) and [layout](WORKSPACE_LAYOUT_SPEC.md) for ownership boundaries. The earlier numbered phases document history. The new brief controls conflicts.
2. Follow the first two B slices in [the migration order](IMPLEMENTATION_PLAN.md). Keep the production theme in place while exercising the target in isolation. Do not re-import references. Consult the [audit](../../DESIGN_SOURCE_AUDIT.md) for the decisions and source pins.
3. Compare with [rendered evidence](VISUAL_REGRESSION.md), [costs](PERF_METRICS.md), [accessibility gaps](ACCESSIBILITY_AUDIT.md) and [material evidence](MATERIAL_VERIFICATION.md). The largest measured UI concern is the default palette p95 increase with the lens off.

## Frontend inventory and reuse

The production entry is `rust-app/index.html` and `rust-app/src/main.rs`, not the legacy root HTML. Inspected the source tree at the revision above, including the 19 Rust UI files (418,382 bytes), stylesheet, asset inputs, Tauri configuration and native bridge. Static occurrences include 39 component annotations, 247 button tags, 68 inputs, 28 selects, 18 details, 49 effects and four window event listener calls. These are source counts, not mounted node counts. The current CSS declares 61 distinct `--lf-` property names. All map into the target registry.

| Location under `rust-app/src` | Preserve and reuse | Specific issue or boundary |
|---|---|---|
| `main.rs`, `api.rs`, `ui.rs` | `App` mounts once and constructs Editor, ChronologyState, AtlasState, Appearance and Panels. Reuse flyout, origin, observer, command memo, route and close guards. IPC remains behind typed calls | Shell markup and action routing are coupled. Extract presentation leaves first. Do not use a theme signal to rebuild App |
| `workbench.rs`, `panels.rs` | AppearanceControls, PanelOptions, InspectorToggle and Divider, existing context and cleanup | Requested layout differs from adaptive visibility. Mica acknowledgement differs from the saved preference |
| `ui.rs`, `ui/metadata_panel.rs`, `ui/tutorials.rs` | WorkspaceControls, ArticleEditor, History, TagSelect, MetadataBrowser, MetadataPanel and TutorialControls | Tab, active row and bulk controls express different states. Keep article and tag identities, committed versus raw values and tutorial sample isolation |
| `atlas_ui.rs`, `atlas_ui/{viewport,inspector,sketch}.rs` | AtlasPanel, HistoricalInspector, ArticleMapLinks, Viewport, TileImage, FeatureDrawing, FeatureInspector, SketchForm and MapSettings | Many top rows compete with the viewport. Preserve tile lifecycle, world transforms, sketch recovery, measurements and current historical target |
| `atlas_ui/vector.rs`, `atlas_ui/vector/{dock,tools,render,recovery}.rs` | Launch, Studio, Dock, Board and Restore share Atlas. Preserve tool table, coordinate inputs, history and scene index | Duplicated tool presentation for quick and docked modes. One selected tool drives both. Never subscribe paint to flyouts or style updates per pointer sample |
| `chronology_ui.rs`, `chronology_ui/{timeline,editor}.rs` | ChronologyPanel, DateSelector, SelectedEvent, ArticleEvents, Timeline, RecordEditor and Calculator | Dense filters, time ruler and ordinary buttons share styling. Keep event fills, exact arithmetic, raw calendar draft and record selection separate from control state |

### Findings that drive the architecture

- `style.css` starts with element rules, then layers the shell, Lilac and workstation overrides. The child position `.lf-save-row button:first-child` controls primary treatment. Ancestor lists decide which buttons receive relief. A radio would match the generic recessed input rule. Replace contextual guesses with explicit intent and native input type during migration. Avoid new global button rules.
- The accent and text values in the current 27-role table differ from the new brief. Preserve one namespace and resolve those differences through [the registry](phase-a/tokens.json). Keep timeline event paint, SVG geometry and authored vector styles independent. No glass over moving work.
- `Editor::locked` aggregates busy, pending vector proposal, sketch risk, chronology risk and dirty article. Command-specific navigation uses its own guards. Preserve those differences. A disabled appearance cannot replace a command precondition. Do not make closing a panel commit or discard work.
- The two vector canvases separate board and gesture paint. Render and pointer paths test token and era. Maintain capture cancellation, hidden-state guards, resize observer cleanup and drawing bounds. Keep paint, tile updates and pointer movement free of preference writes.
- The earlier [UI architecture](UI_ARCHITECTURE.md), [design implementation](DESIGN_IMPLEMENTATION.md), [independent audit](FINAL_DESIGN_AUDIT.md), [Lilac feasibility](MATERIAL_FEASIBILITY.md), [workstation changes](WORKSTATION_VERIFICATION.md) and [native checks](NATIVE_MICA_VERIFICATION.md) document the evolution. Their proposed features are not evidence of current runtime behavior.

## Verification record

The [source document](https://docs.google.com/document/d/1sQXofrCTA7EWbNdMVbhLaLi0ylVz_OdrXyPVPdStzrk/edit) contained one tab and 921 text paragraphs. Removing only the added Markdown heading markers, CSS fences and final file newline reproduced all 28,182 UTF-8 bytes including the opening “Writing” and all 26 sections. Source text SHA-256 is `207e768cc6e66146685588308ced2130153d1db424c4f76216801a2f94933547`.

Run from repository root with Node. The first command tests the new target. The others protect the current runtime and older layout model.

```sh
node docs/design/phase-a/check.mjs
node docs/design/validation/check.mjs
node docs/design/verification/check_production.mjs
node docs/design/verification/check_lilac.mjs
node docs/design/verification/check_mica.mjs
```

These checks passed. GitHub reported five passing jobs at the last runtime change. Phase A inspected the archived captures, logs and packages. Cargo and a working local Chromium binary were unavailable here. No fresh Rust, browser or installed desktop run is claimed. Native Mica appearance, WebView2 optics, assistive technology, DPI transitions and paired laptop performance remain open. No Phase B–E acceptance is implied.

## Phase C implementation

See [Phase C workbench](PHASE_C_WORKBENCH.md) for the production migration, component ownership, section persistence, scope boundaries and linked verification evidence. The prior Phase A/B sections above are historical records rather than descriptions of the newly adopted runtime.
