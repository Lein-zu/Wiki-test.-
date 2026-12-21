# Component contracts

## Phase B implementation

See [component API and coverage](PHASE_B_COMPONENTS.md) for the implemented signatures and gallery. The contracts below continue to specify owner behavior during integration.

## Phase A · Material and behavior contracts

This section governs the next component work. The prior proposals below remain useful for domain wiring. Treat proposed APIs and search coverage there as design notes. The existing application remains the authority for available commands.

### Common interface

Use controlled `Signal<T>` inputs and typed `Callback<T>` outputs at the owner boundary. Immutable role, density, label and stable ID can be plain values. Keep one native root per control, forward its ID, name, description, focus reference and form semantics, and allow mounted children for stable groups. Default buttons to `type="button"`. Preserve explicit submit controls and prevent duplicate submit on Enter. No string command dispatch from a visual primitive.

Resolve the [surface](MATERIAL_SYSTEM.md) at rest. Then apply selected or expanded, hover only on enabled pointing targets, momentary press only while engaged, and finally disabled or busy suppression. Release or cancellation returns to the controlled state. Focus and validation are independent overlays that remain visible together. A pending operation keeps its name and footprint, exposes busy state and blocks duplicate activation. Preserve selection during failure. Use native disabled where possible. When a reason must remain keyboard discoverable, expose it outside the disabled target or guard both click and key activation of an aria-disabled target.

| Family and reuse point | Controlled inputs → event | Native contract and material |
|---|---|---|
| Action, icon, save, zoom | label, icon?, enabled, busy, intent → invoke once | Native button, named icon, hidden decorative SVG. Raised, primary filled or flat in groups. Enter and Space |
| Toggle, segment, tool selector | options keyed by ID, current, blocked IDs → choose ID | Preserve Edit/Read/Split and Studio button groups with `aria-pressed`. One named well, pressed child with marker. Do not assign tab semantics without tab panels |
| Navigation and article rows | ID, current, optional bulk selection → navigate or select separately | Flat current marker and `aria-current` where navigation changes location. Keep active article and bulk checkbox independent. Separate sibling close button |
| Text, search, metadata and property field | label, raw value, validation, readonly → input, commit, cancel | Labelled native input, textarea or select. Recessed short fields, opaque manuscript. Preserve composition, UTF-16 selection, focus, invalid raw text, descriptions and native undo |
| Checkbox, radio, switch | checked, group name, allowed → changed value | Native checkbox or named radio group, optional switch role for binary settings. Check, dot or position stays visible. Space toggles, radios keep arrow navigation |
| Slider and resize | label, bounds, step, value, unit → preview, commit or cancel | Native range plus readout. `Divider` stays a separator with value and keyboard resizing. Drag guide never rewrites the document |
| Dropdown and disclosure | anchor, open, content ID → request open or close | Native select for option picking. For panels use button with controls and expanded state. Prefer details/summary for nested groups, preserve open rows by stable key |
| Toolbar, well and inspector | label, density, visible, children → request collapse | Named group around mounted controls. Keep ordinary Tab order unless a complete toolbar keyboard model exists. Shared relief only |
| Floating surface and palette | anchor, kind, open, return target → dismiss or select | Named dialog only for modal work. Keep ordinary form controls in Panels and Appearance. Follow [focus ownership](INTERACTION_SPEC.md) |
| Scroller | scroll owner, labelled region if focusable | Native scrollbar, distinct thumb and track, platform forced colors, keyboard scrolling. Keep horizontal tabs and vertical lists separate |
| Status, load, empty and failure | severity, message, scope, retry? → retry or recover | Footer or inline region. Polite status for completion, alert only for urgent failure. Empty offers a valid first action. Keep conflicts and Apply/Cancel visible |

**State coverage for Phase B.** For each family exercise default, hover, physical press, persistent selection, keyboard focus, disabled, loading, error, expanded, recessed, elevated, glass and reduced effects wherever applicable. Record inapplicable combinations. Include selected + focus, disabled + selected, invalid + focus, busy + repeated activation, lost capture and closing during motion. Use native forms and real keyboard traversal. Check that a checkbox change or a cancelled press cannot generate a second event. No gallery is part of Phase A.

## Earlier Phase 2 domain contracts

Phase 2 design API for Leptos 0.7 CSR. These signatures specify the intended inputs to #[component] functions returning impl IntoView. Names below are proposed unless an existing path is cited. Use Signal<T> for controlled values, Callback<T> for events, Children for actively mounted slots and typed keys for list rows. Keep mutable Editor and workspace services private to adapters. No component takes user-provided HTML or arbitrary IPC method names. Only the existing sanitized Markdown route supplies rendered article markup.

## Shared vocabulary

```rust
// Interface sketch. IDs are opaque wrappers. Typed domain values stay in adapters.
enum Module { Wiki, Atlas, Vector, Chronology }
enum ArticleKey { Stable(String), Slug(String), New(u64) }
enum Target {
    Article(ArticleKey),
    Map { map: String, era: String, feature: Option<String> },
    Vector { map: String, era: String, object: Option<String> },
    Event { axis: String, event: String },
    Calendar(String),
    Workspace,
}
struct Invocation {
    generation: u32, epoch: u64, view: ViewId, target: Target, command: CommandId,
}
enum Availability { Hidden, Disabled(String), Ready }
enum Phase<T> { Idle, Loading, Ready(T), Empty, Failed(String) }
enum Panel { Navigation, Inspector }
enum Adjust { By(i16), Minimum, Maximum, Reset, Toggle }
```

Target is a locator. A mutable invocation additionally captures the expected document token or draft revision inside its adapter. Resolve the current authority at execution. A missing, changed or ambiguous selection cancels dispatch with an explanation. Suppress duplicate clicks by acquiring the operation guard synchronously before spawning work.

## Shell boundaries

| Component and input | Output | Required behavior |
|---|---|---|
| Workbench(layout: Signal<Layout>, active: Signal<ViewId>, named slots) | ShellIntent | Single root. Render active stage, rail, menus, status and overlay host. A status update leaves stage identity stable. |
| ActivityRail(active: Signal<Module>, entries: Vec<ModuleSpec>) | Activate(Module) | Named native buttons, visible active indicator, aria-pressed. Restore module’s last valid view, or show chooser. |
| DocumentTabs(order: Signal<Vec<TabId>>, active: Signal<TabId>, lookup) | Focus, Select, Close by ID | Roving tablist, aria-selected and controls. Left/Right, Home/End move focus. Enter/Space activates expensive views. Delete requests guarded close. Adjacent named close action outside tab button. Middle click follows same guard. On removal select right neighbor then left then navigator. |
| PanelFrame(id, label, side, expanded: Signal<bool>, children) | Toggle, Dismiss | aria-controls on persistent toggle. Docked content is a named region. Collapsed regions have no focusable descendants. Modal sheet owns focus on tiny windows. |
| Splitter(label, controls, min, max, value: Signal<u16>, side) | Callback<Adjust> | Vertical separator, aria-valuemin/max/now and value text in pixels. Left/right 8 px, Shift 32, reverse for right dock. Home/End use feasible limits. Enter and labeled button toggle, double-click resets. An 8 px hit strip sits inside existing edge. Pointer capture, one update per frame, final commit on release. Escape or capture loss reverts. |
| SplitHost(mode, ratio, primary, secondary) | FocusPane, Adjust | Wiki Edit/Read share one buffer with independent scroll. One writable editor per article. Keep caret in UTF-16 units with selection direction. Never move a composing editor until composition ends. |
| ContextToolbar(scope, actions, overflow) | Invocation | Show current document, selection and tools. Keep primary actions visible. Named overflow for lower frequency controls. If role toolbar is used, implement arrow roving, otherwise normal Tab order. |
| Inspector(target: Signal<Option<Target>>, section, renderer) | SelectSection, Intent | Stable frame with module-specific controls. Keep unfinished fields in session. Prompt on destructive retarget. Distinguish no selection, mixed values, invalid, locked and historical. A failed Apply leaves input and selection intact. |
| WorkspaceSwitcher(info, risk, sync, sample) | Choose, Default, Sample, LeaveSample, Reset, Refresh, Commit(scope), Pull, Push | Path and branch review, existing picker, sample isolation, explicit reset confirmation and private remote confirmation. All authoritative checks remain native. |
| StatusBar(save, busy, conflict, recovery) | InspectIssue, Retry, Recover | Separate draft in memory, journaled draft, saved, saved with stale index, failed and unresolved conflict. Never replace an outstanding warning with progress. |

## Controls and overlays

| Contract | Semantics and failure behavior |
|---|---|
| ActionButton(label, icon?, state, shortcut?, run), IconButton(name, icon, pressed?, run) | Native type button. Submit only when explicit. Hidden icon artwork, accessible name even in compact mode. Block activation while busy. Explain unavailable action beside control or with described disabled wrapper. |
| TextField(id, label, value, error?, on_input, on_commit), SelectField(options, selected), CheckField(checked, mixed) | Native input, select and checkbox. Keep raw invalid strings. Label and link help/error with aria-describedby. Set aria-invalid after validation. Distinguish empty, zero, false and mixed. Escape restores prior field only when explicitly editing. |
| Tree(rows, active, expanded, query) | Prefer nested lists and disclosure buttons for simple groups. For tree use one tab stop, aria-level, expanded, selected, position and set size. Up/Down visible rows, Left parent/collapse, Right expand/child, Home/End, typeahead. Collapsing an ancestor keeps logical selection and moves focus to parent. Independent layer lock and visibility buttons. |
| Tooltip(owner, label), LinkPreview(target, excerpt) | Hover and keyboard focus, Escape dismisses. Keep hover content reachable. No actions inside a tooltip. Interactive preview uses a named popover with focus return. Full names available even if visually truncated. |
| MenuButton(anchor, items, scope), ContextMenu(target), CreationPanel(capabilities) | aria-haspopup, expanded, controls. Click, Enter, Space or Down opens, Shift+F10 or context key for row menu. Context-click targets the clicked object. Clamp with 8 px inset, flip as needed, scroll on overflow. Menus use arrow keys, Home/End, typeahead, Enter/Space, Escape, Tab exits. Panel with fields uses dialog semantics. Outside press dismisses without executing a hidden action. |
| Modal(title, description, initial, decision) | Prefer native dialog showModal with labeled heading, inert background, Tab containment and explicit safe Cancel. Confirm destructive consequence and affected IDs first. Escape closes the top dismissible layer only. Restore initiating control, else nearest live owner or stage heading. |
| SearchResults(rows, selected, more, pending), Feedback(phase, retry?) | Listbox with stable option IDs and visible active row, combobox owns focus. Loading uses aria-busy with delayed visual indicator, empty offers clear filters, errors keep input and provide named retry. Announce meaningful counts politely. |
| Notification(severity, text, action?), RecoveryBanner(issue, choices) | Noncritical completion via polite live region. Critical errors stay visible near their scope with recovery route and concise alert. Toast cannot be sole conflict or data-loss indicator. |

Keyboard priority is native modal → transient menu or completion → active gesture → editor → module → shell. Stop propagation only for handled keys. Skip IME composing events, native text shortcuts and unknown modifiers. Ctrl+K or Cmd+K opens the named palette where available. A visible Search button works without a shortcut. Ctrl+Tab and reverse require platform collision checks. Tab order is workspace/menu, rail, navigator, tabs, tools, stage, inspector, status. Focus mode retains an exit control. After a successful route change focus the destination, after cancellation restore the trigger. Do not let closing one layer steal focus from a newer one.

## Command and search service

A static slice of CommandSpec carries typed ID, visible label, aliases, scope, shortcut and optional icon. Reject duplicate IDs and shortcut collisions in the same scope during tests. Menu, toolbar and palette share availability and dispatch. Register module callbacks once with owner-scoped cleanup. Transient menus retain the opening scope, then revalidate it. Palette records use (provider, target key) for selection and a separate display label. Rank exact name, prefix, then substring for local candidates, with stable ID tie-break. Keep FTS results in backend rank order and deduplicate by resolved identity.

| Family | Adapter and limits |
|---|---|
| Article, template and history | Existing ui.rs open_checked, navigate, save, revision, metadata_panel and links::Lookup. Character and location appear only for available templates. Keep missing and ambiguous link decisions explicit. |
| Map and object | AtlasState::enter, open_history_target, vector Launch/Studio, selected era and visible feature list. Require actual tool, valid selection and writable era. Apply preview consumes the exact receipt once. |
| Event and calendar | ChronologyState::enter, timeline index, RecordEditor and Calculator. Require matching axis, supported precision and current token. Historical inspection can enter Atlas read-only. |
| Workspace, settings, help | Delegate to WorkspaceControls, TutorialControls and local preferences. Reset, remote sync and destructive operations always open review. No arbitrary path or Git input from search text. |

Open synchronously with focus, recent valid targets and available commands. Empty search issues zero list_articles calls. Palette state is separate from Editor.search and navigator filters. Use local summaries, loaded geography and chronology metadata with an explicit loaded-scope label. Search by entity name across the loaded document even when it is outside the visible chart page. Do not mount another renderer. For expensive providers debounce by 100 ms, one in flight and one replaceable latest query, yield between bounded batches. On query change clear stale selectable results immediately. Each provider gets a ReadSlot with fresh request ID, invalidated even for repeated text. Arrow navigation preserves selected identity when new results arrive. Enter executes once. Closing invalidates all slots and outstanding timers.

The existing store.search returns every matching ID. A frontend slice still transfers all results. For production global article content search add a generation-checked, read-only, paged query reusing literal FTS escaping and deterministic rank/id order with limit 21 for 20 displayed plus more. Use bound parameters and validate offset. Never repurpose the full article list or rebuild the index on palette open. For unloaded map features add a disposable summary index refreshed at explicit load, import, update, delete or workspace refresh, keyed by map revision, with bounded native lookup and invalidation after sync. Until coverage is complete label partial results and offer explicit map navigation. Do not advertise workspace-wide coverage on a partial index. Bound initial rendering to 20 items per group and 60 total with explicit More. Yield native mutex priority to edits by suppressing fresh reads during writes. Late reads cannot mutate a newer workspace.

### Concrete command wiring

| CommandId | Current authoritative route | Revalidate immediately before action |
|---|---|---|
| ArticleSave | ui.rs Editor::save → save_article → open_article | Active draft and expected body, valid slug, writer available |
| ArticleOpenStable | Editor::open_stable → atlas_article_slug → open_checked | Unique match in generation, source protected, current ID checked again |
| ArticleRename | Editor::rename → rename_article | Saved, clean, valid new slug, preserve native collision checks |
| InspectOnMap | AtlasState::open_history_target | Axis, Moment and target visibility, protected sketch, resolve current era |
| ApplyVector | invoke_vector → atlas_vector with Request::Apply | Current preview receipt, editable era, no competing request, never retry automatically |
| EditRecord | RecordEditor → chronology_edit | Current token, valid record type and identity, no conflict |
| GitPush | Editor::sync → sync | No at-risk state or pending write, reviewed target, private confirmation, native preflight |

These are adapter operations, not a second route to the backend. A registry entry binds a stable CommandId to a label, a pure availability selector and a typed Callback<Invocation>. For example, a keystroke and an overflow click both emit ArticleSave. Reject a mismatch between current view and invocation, reacquire the editor state and run the same save handler. Do not shadow native undo in a text field with canvas history.

## Module-specific handoffs

- Wiki metadata and template controls retain native typed validation, tag hierarchy, bulk preview and conflict checks. Backlinks, mentions, history, ArticleMapLinks and ArticleEvents are inspector sections. Preserve autocomplete keyboard navigation, click resolution and hover preview. A revision loaded as draft carries the current expected disk body.
- Atlas exposes matched lists, feature binding, coordinates, unit scale, measurements, era validity and sketch recovery. Vector exposes Select and Nodes directly, Pan, Insert, Erase node, Pen, Bézier, Pencil, Polygon, Rectangle, Ellipse, Symbol, Text, Cut and Measure through named groups. Keep topology, transformations, snap, layers, styles, SVG review and export in owning adapters. A decorative item becomes semantic only via explicit conversion. Provide object lists and numeric alternatives to pointer editing.
- Chronology separates visible range, selected event, active axis, inspection date and editable record. Keep chart, list, table and undated modes, causal links, unknown and approximate dates, calendar rules, conversion, diagnostics and advanced JSON. Use exact Tick serialization. Do not round through a JavaScript number.
- Onboarding and sample reset share the same command availability as menus. Tutorial anchors reference stable command or control IDs, reveal a collapsed panel temporarily, then restore layout and focus. Skipping, restarting or leaving the sample never changes real workspace files.
