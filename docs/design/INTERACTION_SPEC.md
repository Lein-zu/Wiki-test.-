# Interaction specification

## Current contract · Phase A

Use this section over the historical exploration below. [Layout](WORKSPACE_LAYOUT_SPEC.md) owns panel geometry. [Tokens](DESIGN_TOKENS.md) own durations. The desktop controls remain operable without any animation.

| Scope | Existing inputs to preserve | Guard or return path |
|---|---|---|
| Shell | Ctrl/Cmd+K opens commands. Ctrl/Cmd+Shift+1…6 toggles main tools, navigator, inspector, Focus, rail and context respectively | Ignore composition, default-prevented events, Alt and repeated toggles. Do not move panels behind a modal |
| Palette | Query, Up/Down, Enter, Tab/Shift+Tab, close button and Escape | Clamp to available results. Keep modal isolation and restore the visible connected origin, then the trigger. On a successful route focus its destination |
| Workbench | Enter/Space on buttons, open via title controls, hover or focus-within for auto-hide. Separator arrows 2 px or Shift 20 px, Home/End bounds | Preserve main toolbar override and range alternative. The previous 8/32 px proposal is retired |
| Article | Native editing, composition, link completion dismissal and ordinary form submission | Keep text undo in the field. Never route canvas shortcuts from text input. Preserve draft, caret and scroll during overlays |
| Atlas | Arrows pan by 75 CSS px. Plus/equal and minus zoom, wheel zooms at pointer | Keep pointer target stable and preserve cursor/world mapping |
| Vector board | V/N/P/B/M select, nodes, pen, Bézier and measure. F focuses canvas. Space pans, 0 fits, +/- zoom, arrows nudge or pan, Shift increases step. Enter finishes, Backspace steps back, Delete removes. With Ctrl/Cmd, Z undoes, Shift+Z or Y redoes, S saves, D duplicates and G groups | Board-local only. Respect busy, historical, preview and recovery guards. Escape cancels drag first, then preview or drawing as applicable. Blur or lost capture aborts the gesture |
| Timeline chart | Left/Right, +/- or equal. Ctrl/Alt+wheel zoom, Shift/horizontal wheel pan | Do not steal scrolling from other regions. Preserve the selected event and the exact tick range |

### Transient ownership

Retain the single shell `flyout` discriminator and origin in `ui.rs`. Palette results currently derive only while open from five static commands, catalog suggestions, maps, current-era features and up to six matches from loaded chronology. It is not full-text or complete cross-workspace search. Preserve command guards on activation even when a result was enabled at query time.

On open capture origin, commit open state, expose controls and place focus. Only modal work isolates background and traps Tab. Escape goes to the top owner, then stops. On outside pointer dismissal let the clicked control receive focus. On cancelled keyboard dismissal return to the opener or nearest visible named fallback. A hidden layer must immediately stop taking hits and keyboard focus. Close instantly if an inert exit is unsupported. Keep native quick-tool popovers and their docked fallback.

### Motion policy for later implementation

| Cause | Role | Choreography |
|---|---|---|
| Press / hover | `motion-press` / `hover` | Immediate semantic state. At most 1 px movement, no movement on pointer-sensitive instruments. Named color properties only |
| Selection | `motion-material` | Preserve marker and switch relief without interpolating large shadows |
| Popover / palette | `menu-motion` / `palette-motion` | Anchor to trigger, small transform and opacity. Keyboard palette opens immediately. Dismiss with `motion-exit` only if interaction is already removed |
| Expansion | `motion-panel` | Commit space once, animate revealed chrome. Do not scale the editor. Keep children keyed, skip stagger on large lists |
| New / kebab | `new-motion` | A later morph can use measured trigger and final bounds once with a decorative layer. Keep real fields stable. Current New uses an unfold animation |
| Depth | `ease` for entry, `ease-state` for feedback, `ease-exit` for exit | Limit push-back to a bounded navigation layer. Omit optional gooey tools unless measured to help |

Retarget from the current presentation on reversal. Increment a local generation on every transition. Cancel prior completion hooks. Ignore late events and never gate dispatch, save or focus on animation completion. With reduced motion, forced colors or performance mode settle synchronously. Test interruptions around 30% and 70%, five rapid toggles, focus loss during close, resize mid-open and a changed preference mid-transition.

## Historical exploration

Design contract, not implementation architecture. These behaviors are subject to approval and native testing. The existing Rust authority, Tauri IPC capabilities, generation checks, dirty sessions, stable IDs, validation and recovery remain the final authority. UI motion must never alter data or make a refused action appear successful.

## Shell and workspace

- Activity rail: Wiki, Atlas, Vector, Chronology. Vector opens an existing vector drawing or existing creation flow, not a second editable copy. A clear textual heading/tab indicates active mode; compact symbols have accessible labels and tooltips. Keyboard Tab and activation; optional configurable module shortcuts after checking conflicts with editor keys.
- Global header: current workspace, switcher, + New, search/commands, sync entry, settings. Keep native title/caption controls and window resize until verified. Workspace switch opens chooser, reveals path and local/sample/Git classification, dirty/conflicted state before switching. Never route sample fixtures into private sync accidentally. No automatic push or pull. Close/dismiss must not discard drafts.
- Tabs identify active document/entity by stable ID plus workspace identity, show dirty marker and close control. Same ID focuses existing tab; duplicate split is explicit, with shared draft authority. Changing module/layout does not save, publish, reset or duplicate data. Display tabs only as user opens them; do not add Drive/MCP/manuscript placeholders. Tab navigation supports Ctrl+Tab/Ctrl+Shift+Tab if native/WebView shortcuts permit. Closing dirty tab prompts Save / Keep draft where supported / Discard / Cancel; exact allowed actions are capability and recovery dependent. Native window close guard preserved.
- Left navigator per module, right selection/properties inspector. Resizable dividers with 8px interaction area, accessible separator and keyboard arrows (8px step, Shift 32; Home/End min/max; Enter collapse/restore if documented). Show explicit collapse controls (accessible state), restore last valid width, double-click reset optional. Clamp center minimum and use adaptive overlay when constraints fail. Persist only local viewport/view/tab identifiers/panel settings; schema validation and reset, never authoritative lore. A focus command hides peripheral panes then restores prior state and focus.
- Wiki: read/edit/split modes with actual active Markdown body and preview; save state and revision history. Keyboard shortcut assignment must not override text editing; explicit Save. Resolve blue/underlined wiki links, ambiguous/unresolved distinct label/status and create-missing flow. Hover preview is optional and never only access route. Search, filter, tags, templates and bulk actions remain reachable; exact references and type validation.
- Atlas: full viewport, map selection, active era and historical read-only badge with disabled reason, raster import and tiled controls, layer groups/search and measurement units. Feature selection via list or actual viewport; selected stable ID drives inspector. Return to geography from article/event and restore camera, preserve draft. On hidden workspaces, don't schedule per-frame updates; preserve logical state/recovery, not entire inactive renderer.
- Vector: visible grouped tools (Select, node family, draw/curve/shape, semantic conversions, style, topology, snap, Undo/Redo, import/export); actual available tool names from `atlas_ui/vector/tools.rs`. Tool group menu must not conceal default Select/Nodes. Keyboard shortcodes from existing Canvas where appropriate, not global while typing. For drawing: Esc cancels gesture not unsaved document, Enter finishes when valid, errors visible, pointer capture/lost capture recovery. Maintain existing two-canvas overlay, no expensive material on changing geometry. Dock selection/style/layers/property edit not on critical drag path. Distinguish semantic/decorative and review SVG import loss.
- Chronology: date axis selector, filter, category/track tree, chart/table/list/undated views, event inspection and calculator; uncertainty spans encoded by pattern + label, unknown dates not assigned a fake time. Historical atlas inspection shows same resolved date/canonical axis, no reinterpretation. Action links preserve article/event/feature identity; tree causal relations not conflated with parent hierarchy.
- Settings/Workspace: local appearance defaults System, Dark, Light; performance and reduced motion separate toggles with effect preview; no effect on data. “Performance mode” stronger than optional motion; remove alpha, filters, shadows. User OS reduced motion/forced colors overrides décor. Sample world reset only inside explicit confirmed sample scope. Tutorials skippable/restartable and linked to relevant tasks rather than permanently occupying editor.

## State and focus vocabulary

Every interactive control: normal, hover, focus-visible, pressed/active, disabled with discernible reason when relevant, busy scoped to operation, success, validation error; loading/empty/error for lists and panes. Pending async result must update only correct workspace revision/generation. “Saved” means actual durable save succeeded; “Local changes” vs “Saved locally · sync pending” vs conflict distinct. Errors: name failing action, preserve state, provide reattempt/recovery where supported. If operation cannot cancel after atomic phase, say so. Toast supplements—not sole holder of critical status.

Focus order: global controls → current module nav → tab/work area/tool strip → inspector → status/help where actionable; restore previous editor selection and scroll on overlays closing. Tab enters active tab panel, arrows move within roving tab group, Home/End jump endpoints; trap focus only modal dialog/command palette where necessary. Anchored menu returns focus to its trigger, Escape/outside click closes without action. If trigger removed, restore to nearest named parent/tool/tree. Dialogs use named title and description, initial focus safe control, no auto-focus destructive action. Screen reader live announcements debounced for meaningful state not every caret/drag frame. Canvas interaction has accessible parallel list/property editor path; no formal conformance claimed.

## Motion patterns

Common target curves: enter cubic-bezier(0.16,1,0.3,1), exit (0.2,0,0.4,1), morph (0.4,0,0.2,1), hover ease-out; test and adjust under actual native input. Immediate logical state and focus; cosmetic frames never block actions. CSS transform and opacity on panel shell only, size/layout calculated once, no inherited per-frame style variable, no transition:all. Animate reversal from current presentation; last intent wins; clear stale completion handlers. Reduced/performance motion = 0ms; leave all final geometry, labels and focus identical. 
   
| Interaction | Default motion | Frequent/reduced/performance behavior | Verification |
|---|---|---|---|
| Hover/press | 80–100ms surface tint, instant pressed state | instant when reduced; no scale on precision tools | keyboard focus independent of hover |
| + New | 220ms anchored shell morph; content fades within 90ms, available immediately | direct open; no scaling text or document | interrupt at 30%, re-open, Escape, focus return |
| Command palette | 160ms optional opacity/translateY≤6px shell, no delay to search or focus | frequent Ctrl+K: instant / reduced direct | type immediately, repeated toggle, stale query reply |
| Kebab | 150ms surface scale .96→1 + fade, origin anchored; closing 120 | instant | mouse/keyboard parity, menu items ready at first frame |
| Tree hierarchy | 150–180ms local reveal, max 40ms total stagger for first 3 visible new rows only | instant for large trees, repeated and reduced | no layout thrash, roving tree and selection |
| Workspace settings/project | 240ms opacity + small translated incoming surface; optional underlying push scale .99 only outside dirty/executing tasks | direct swap | cancel/back, focus restore, no data reopen |
| Gooey | not adopted; optional experiment only after verified source and benchmark | conventional toolstrip always default/fallback | no essential tool hidden, compare CPU/GPU, p95 latencies |
| Active drag, draw, scrub, article keystroke | none — immediate | none | no additional underlying redraw/IPC |

### New button-to-panel

Open via click or focused Enter/Space; anchored under trigger, align to work area, flip within viewport. One shell visually grows from original button geometry to max ~320px panel, no actual neighboring reflow; list layout immediately. Label/title stable (Create). Actions conditional on real capability: Article, template-derived Character/Location/Organization if present, Map (raster import vs blank vector), Event, Calendar. No unsupported duplicate actions; new article starts exact existing draft flow. Choose action via Tab or arrow-based list (consistent semantic implementation chosen in Phase 2), Enter activates once; Escape/backdrop close; when actual activation requires dialog, focus dialog and restore appropriate trigger if canceled. Existing unsaved/dirty lock checked before transition. Show disabled state/reason or hide unsupported, distinguish from permanently unavailable. Closing does not abort already committed operation.

### Global command palette

Ctrl+K / Cmd+K only if platform mapping not intercepting OS. Named dialog, input is focused and accepts typing synchronously on open, even before shell transition completes. Query blank shows available commands and recent local targets (optional if capability safe and stored locally); query searches existing indexed articles, geographic features and events with paged/bounded requests, grouped by type/module and accessible result status. Command registry names only supported actions; maintain keyboard ↑/↓, Enter, Escape, query editing, no delayed simulated query, no mandatory animation or search-index rebuild. Prevent stale query responses (debounce optional ~80–120ms remote/native search, input immediately; request sequence and workspace generation). Preserve explicit error/no matches/loading; selection identity stable even when results update. Focus return to previous active control on dismiss, destination after selection. No implicit save or sync.

### Contextual popovers

Row kebab visible on keyboard focus or pointer, permanent accessible button with label “More options for [entity]”. Use context-appropriate actions verified from existing operations: rename/move articles, tag manage/merge, layer/object/event controls, delete where allowed, open linked article; do not invent duplicate/export if unsupported. Popover anchors near trigger and flips against edges. Menu semantics menu/menuitem with arrows, Home/End, typeahead, Enter/Space, Escape; native context key/Shift+F10 where appropriate; outside click cancels. For destructive or cross-reference-changing actions, launch clear existing confirmation/recovery flow; list affected links or refusal if known, explicit confirmation, no one-click delete, no animation replacing safeguards. Preserve trigger focus when close. Optional origin scale from .96 not full icon choreography.

### Hierarchical expansion

Use disclosure button for simple section (`aria-expanded`, controls region); real tree pattern for navigable hierarchy (roving tab index, left/right collapse/expand and go parent/child, up/down, Home/End). State changes immediately; only small shallow reveal, no accordion folding or physics on every row, no height animation on huge virtualized collection. Preserve selection when closing ancestor (announce hidden child; focus parent). Section checkboxes, locks/visibility are separate controls not collapsed by click. Show breadcrumb and counts where meaningful; large trees use bounded rendering later.

### Push-back transitions

Only settings/workspace chooser major navigation; not article switching, map drag, node move, or scrub. Old pane not interactive under modal; simple optical fade/scale to establish hierarchy, avoid full-screen layout changes. Opening while dirty prompts existing safe decision; no silent data change.

### Gooey tools

Source inaccessible in Phase 1. Design study only: a static tool group can fan into adjacent icons using translate/opacity rather than liquid filter, but should not ship by default. If a native test confirms optional effect cost, compare disabled/standard and motion at same canvas density and verify keyboard access. Reject if p95 presentation or hit-test degrades or focus order becomes unclear. Anchored conventional group remains available, all tools named and reachable.

## Prototype boundaries and acceptance tests

[Standalone interaction study](mockups/interaction-study.html) is original local HTML/CSS/JS demonstrating New, command palette, kebab, hierarchy and reduced/performance modes using fabricated state. It has no Tauri app integration, persisted lore, actual command registry or claims about native performance. Drawings show expected layout, not all edge forms or state variants.

Phase 2/3 test cases: keyboard-only complete article edit/link/search/navigation; menu open/close by pointer/keyboard and repeated toggles; rename while backlink exists; select/inspect map feature with no pointer; vector node/cancel/recovery, overlay remains responsive under busy/native failure; timeline exact/uncertain/undated and historical transition; 50 rapid palette queries across workspace switch; invalid unsaved switch, save conflict and safe recovery; dock resize at 1366×768,1920×1080,2560×1440 including 100/125/150/200% scales; OS reduced motion/forced colors plus opaque light/dark; check accessible names/tab-order/focus restoration, contrast (text 4.5:1 normally, large 3:1, necessary non-text 3:1), WCAG 2.2 AA applicable. Native WebView2/WebKitGTK independently, screen reader with named tree/menu/list/dialog, long labels, dark/light contrast, stale data. Measure interaction-to-presentation p95, CPU/GPU and memory total process tree with existing B/C workloads, not callback spacing alone. No new measurements performed on production in Phase 1.
