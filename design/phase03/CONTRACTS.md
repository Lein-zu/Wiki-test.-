# Contracts for future module owners

Phase 03 provides the rendering boundary. Use the production owners below when migration is separately authorized. The guide's per-workspace persistence is a host responsibility. The isolated lab keeps transient state in the current page only.

## Components and input

| Component or family | Input and output | Invariants |
|---|---|---|
| Surface, Material | Kind plus optional class and children | Base 0, paper and sage 1, raised and metal 2, recessed −1, floating 3. Panel and engraved are available to auxiliary tools. A surface has no implicit click behavior. |
| Icon, Compass | Approved glyph key or fixed north-up instrument | Only known static glyphs are valid. All new keys require an asset review. Decorative glyphs are hidden from accessibility APIs. |
| Action | Label, action ID, optional glyph, visual class, icon-only, disabled and current flags | Emit the native activation once through data-action. Keep the accessible label and native title on icon-only controls. Native disabled suppresses activation. Native pressed appearance ends when the press ends. Persistent selection belongs to the owner. |
| Switch | Controlled boolean signal plus Callback&lt;bool&gt; | A native checkbox handles Space and label activation. The callback receives checked state. The parent owns acceptance. |
| Section, Property, Badge | Heading and content slot, label/value pair or status label | Preserve text independently of color. Keep a label adjacent to each value. |
| Panel, Workbench, Toolbar | Side ID, accessible name, heading and children. Workbench accepts left, right and main slots. Toolbar accepts breadcrumb and tools slots. | Exactly one left and one right panel per shell. Collapsing changes layout classes, keeping mounted input values. The center owns scrolling. |
| Dialog and menu | Title, close label, content, or a list of label/glyph/action triples | Leptos creates the overlay at the document root. Open from the triggering button. Escape restores focus. The modal makes the background inert. The palette filters locally and Enter activates the first match. |
| Preview | Content, empty, loading or error supplied by the fixture | Retry and restore return to sample content. No production retry, serialization or command occurs. |

The browser adapter reads the nearest data-action, data-module or data-menu on a button. Module and business requests emit a lab-intent event on #app and display a preview notice. The lab never opens an actual module. The adapter writes data-mode on #overlay and dispatches an input event to its Leptos owner. Child input events carry no data-mode. The owner creates or dismisses the view. Ctrl or Command plus K opens search. Tab and Shift+Tab cycle inside a modal.

Native text and option values stay browser-owned in the examples. Preserve raw input until the eventual owner validates it. Ranges keep native keyboard semantics. The segmented selector uses exclusive pressed state. The named tree rows keep current and nested states distinct. The ruler is a visual scale specimen. Sample measurements and compass art do not compute coordinates.

## Layout and motion

Each separator uses pointer capture or physical Left/Right arrows in 10 px steps. Clamp the explorer to 200–260 px and inspector to 240–300 px, with 226/266 px defaults. Collapsed width is 40 px. At 1000 px or below, or in compact preview, reveal one side at a time. Concentration snapshots both prior collapsed flags and restores them on exit. A future persistence owner should key durable widths and requested visibility by workspace, excluding temporary overlays, drag coordinates and focus state.

Keep the exact 120 ms press, 150 ms hover, 190 ms popup, 260 ms morph, 240 ms retract and 180 ms module entry rules. The native media query handles reduced motion. A 700 ms hold confirms once, with Enter or Space as the alternate route. Cancel on pointer cancellation, early release, leave or blur. No perpetual animation or polling is needed.

## Legacy inventory for Phase 04

All paths below are relative to rust-app. This is an inventory only.

| Existing source | Presentation to retire | Behavior to preserve |
|---|---|---|
| style.css, index.html | Global dark root, header/main/aside/nav grids, unscoped button, input, textarea, select and narrow breakpoints | Keep hidden semantics and keyboard focus. Avoid co-loading both global cascades. Keep the root repository index.html separate. |
| src/ui.rs · App, WorkspaceControls | Header workspace block, path and status, app-tabs, fixed navigation | Workspace generation, dirty and conflict guards, native picker, private Git checks, save and recovery messages |
| src/ui.rs · ArticleEditor, History | .editor, .panes, .preview, .revisions and article controls | Draft, composition and selection, sanitized Markdown, links, backlinks, rename and revisions |
| src/ui/metadata_panel.rs and tutorials.rs | TagSelect, MetadataBrowser, MetadataPanel and TutorialControls presentation | Registry operations, bulk selection, typed properties, sample reset and onboarding state |
| src/atlas_ui.rs and atlas_ui/inspector.rs | AtlasPanel, HistoricalInspector, FeatureInspector, SketchForm, MapSettings and legacy .atlas-bar, .atlas-layout, .atlas-fields | Tiling, camera, selection, era and validity rules, topology, pending sketches and measurements |
| src/atlas_ui/vector.rs and vector/dock.rs | Launch, Studio, Dock, Actions, Geography, Layers, Styles, Settings and Coordinates chrome | Keep the same Canvas and renderer, all 15 tools, capture, bounds, snap, nodes, transactions, undo/redo and recovery |
| src/chronology_ui.rs, chronology_ui/editor.rs and timeline.rs | ChronologyPanel, DateSelector, Timeline, SelectedEvent, RecordEditor, Calculator and .chronology-* panels | Exact ticks, calendar conversions, draft protection, virtualized event windows, cross-module links and history |

Leave API types, Rust core, disk and SQLite ownership, Tauri settings, native permissions, authored paint and geometry untouched. Never substitute demonstration records or browser storage for the real workspace services. Before replacing any owner, use its existing integration tests and compare its rendered state with the corresponding prototype screen.
