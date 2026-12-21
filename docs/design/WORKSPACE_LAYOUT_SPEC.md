# Workspace layout contract

The OS owns the frame, dragging, caption buttons and native hit testing. Keep the near-white identity row inside that frame. It holds recovery controls including Panels, Focus and commands. The menu owns Workspace, New and Appearance. The central stage owns scrolling independently of the footer. Keep the path in `.lf-status-path` with ellipsis and the complete title value. Provide keyboard access to the full path when migrating. Do not copy a path into appearance preferences.

## Requested versus effective layout

Use the existing shell observer in `rust-app/src/ui.rs`. For width W subtract 56 px for a visible vertical rail at W ≥ 480. Call the result A. Below 480 the visible rail becomes a row. With no temporary override, a requested navigator fits at W ≥ 800 and A ≥ nav width + 560. Only Wiki occupies this column. A requested inspector fits at W ≥ 1080 and A ≥ occupied navigator + inspector width + 560 for Wiki or + 640 for other modules. Focus suppresses peripheral chrome. Re-evaluate on shell width, rail or module changes. A temporary reveal overrides fit only until the next changed width. Do not write an adaptive collapse back as the user's preference.

At 1120 px with defaults, Wiki has 1064 px after the rail and needs 1046 for both panels and the reserved center. At 1024 the inspector closes automatically. Restoring 1120 must restore the requested inspector. Also check extreme widths and toggling Focus while a disclosure owns focus.

Respect the actual CSS container thresholds. The article split stacks at 807 px, the inspector layouts adapt at 1031 px and the navigator and vector layout stack at 690 px. Do not infer those from monitor pixels alone. Hide dividers on stacked or hidden seams. At short heights expose scrolling and a reachable exit. Keep the map readout clear of the viewport and avoid applying transforms to a canvas ancestor.

## Existing local records

| WebView storage key | Pipe-separated order and defaults |
|---|---|
| `loreforge.appearance.v1` | theme light, title index 2, performance 0, reduced 0, navigator 222, inspector 264, navigator open 1, inspector open 1, translucent 0, toolbar open 1 |
| `loreforge.panels.v1` | rail 1, help 1, context 1, dates 1, auto-hide 0, experimental glass 0, status 1, drawing 1 |
| `loreforge.mica.v1` | Single flag, on unless explicitly 0. Availability is a separate native reply |

Preserve field order and validation in `workbench.rs` and `panels.rs`. Navigator range is 180–340 px and inspector 240–360 px. During drag capture only the primary pointer. Move the guide, clamp the accepted even width, commit once on release and discard on lost capture. Arrow directions follow the physical seam. Keep the Appearance sliders. In-session fallback must survive denied storage. Focus, transient overrides, anchor rectangles and active gestures are never persisted.

### Migration boundaries

| Area | Preserve | Gap to address in Phase C |
|---|---|---|
| Wiki | Mounted article, preview, revision and relationship state, metadata and bulk selection | Context currently groups tabs and auxiliary actions. Split formatting visibility only where controls exist |
| Atlas | Current map, era, sketch, historical restrictions and independent measurement | Separate layer visibility from shared inspector visibility without hiding unsaved settings |
| Vector | Same Atlas session, independent canvas focus, drawing flag, quick tools and Dock | Layers and properties share a dock. Retain Select, Nodes, preview decisions and fullscreen exit when splitting |
| Timeline | Timeline window, filters, dates, conversion and record edits | Keep a restore route to filters and track controls without losing editor input |
| Shell | Restore controls, open tutorials, onboarding, nonempty feedback, save and recovery | Preserve explicit Hide precedence over auto-hide. Keep alerts and active inspection context visible when optional rows collapse |

If independent panels require new storage, add a versioned local extension keyed by known module and panel IDs. Derive initial visibility from current flags, clamp finite dimensions and ignore unknown entries. Retain both v1 records for rollback. Do not persist document IDs, labels or draft data as layout. Test reopen, corrupt input, storage denial and downgrade before relying on the extension. No new record is created in Phase A.

## Phase C implementation

[Phase C workbench](PHASE_C_WORKBENCH.md) adopts the previously approved geometry. No existing storage field changes. A separate `loreforge.sections.v1` record stores only the eight known disclosure booleans, using named `key=0|key=1` entries. All unknown keys and invalid values are ignored; absent values take the documented defaults. Details children are kept mounted. Synchronous native summary activation avoids queuing a callback past the lifecycle of conditional DOM owners. The two closed Atlas disclosures share one strip, open forms expand rather than overflow over the map. A closed summary does not affect the other group's preference. Existing Focus, responsive fit, temporary overrides, resize guide and rollback rules remain in place.
