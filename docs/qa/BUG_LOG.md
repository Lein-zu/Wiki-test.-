# Phase 06A · Bug log

**Loreforge · design/prototype-sage · 2026-12-25**

Audited source [a0eada708b80b14fc5a0c88c378c30561f170006](https://github.com/Lein-zu/Wiki-test.-/tree/a0eada708b80b14fc5a0c88c378c30561f170006). Line numbers refer to that tree. Paths beginning with `src/`, `src-tauri/`, `core/`, `tests/`, `materials/` or `assets/` start in `rust-app/`. Other paths start at the repository root.

All entries are **open**. Confirmed means a reachable branch, missing contract or measurable property is established from source. Reproduction steps are for the next tester. No new desktop reproductions, fixes or retests occurred here. [Risk register](ARCHITECTURAL_RISKS.md) holds conditional outcomes and evidence gaps. [Test plan](TEST_PLAN.md) defines the fixtures and pass conditions.

| ID | Severity | Confirmed observation | Test |
|---|---|---|---|
| LF06-001 | High | Sketch undo and redo bypass point history | V1 |
| LF06-002 | High | Gesture coordinates escape map extent | V2 |
| LF06-003 | High | Protection error can latch workspace navigation off | V3 |
| LF06-004 | Medium | Unmatched command runs concentration | U1 |
| LF06-005 | Medium | Modal focus contract incomplete | U1 |
| LF06-006 | Medium | Splitters lack value semantics and inconsistent input guards | U2 |
| LF06-007 | Medium | Weekday labels fail normal-text contrast | U3 |
| LF06-008 | Medium | Reopening Calendars resets the selected calendar and page | U3 |
| LF06-009 | Medium | Production builds can miss a change to their shared Rust kit | Q1 |
| LF06-010 | Medium | Screenshot comparison can succeed with layout drift | Q1 |
| LF06-011 | Medium | Calendar day selection is conveyed only visually on the control | U3 |

Severity measures impact. High affects central editing, access to work or recovery. Medium impairs a workflow or assurance control. Low denotes limited exposure or maintenance debt. Critical is reserved for demonstrated severe loss or compromise. This review established no Critical issue. Preserve these IDs across branches and retests. New entries start after the highest ID in **both** registers. Append date, build, environment, evidence link, status and retest result to the affected record. Never reuse an ID.

## Editing and protection

### LF06-001 · High · Draft history

- In a practice map place three Polygon points, focus the board and press Ctrl+Z, then Ctrl+Y. Compare with Back one point.
- `src/atlas_ui/vector/tools.rs:505-538` routes both shortcuts to `history_vector`. `src/atlas_ui/vector.rs:362-382` returns “Finish or cancel this sketch first” for nonempty knots. `Studio` at `src/atlas_ui/vector.rs:461-462` enables history from the saved view. Lines 474–479 only pop a point. There is no matching draft redo stack. `design/prototype/modules/vector.js:14-16` implements point history.
- Expected one-point undo and redo before applying a transaction. Committed history must remain untouched. `tests/vector_browser_smoke.py:97-145` exercises applied operations and cannot close this entry.

### LF06-002 · High · Drawing bounds

- Fit an aspect-mismatched board. With Ctrl held, start in a margin or drag a rectangle from the map through its edge. Try Bézier handles and freehand points as well.
- `src/atlas_ui/viewport.rs:44-92` centers the map. `pointer` in `src/atlas_ui/vector/tools.rs:281-311` converts the entire canvas to world coordinates and can return raw coordinates. Lines 313–377 take capture, 392–414 update the gesture and 469–501 construct contours, knots and reflected handles without an extent check. `src/atlas_ui/vector/render.rs:384-430` paints the sheet and lines 501–550 draw the overlay without a map clip.
- Expected the gesture and recoverable draft to stay on the sheet. Core validation in `core/src/atlas/vector/validate.rs:306-340` checks anchors separately from control coordinates. `core/src/atlas/storage/session.rs:771-795` accepts sketch data under its own limits. This establishes an input and preview defect. It does **not** establish that an invalid anchor can be published.

### LF06-003 · High · Failed protection has no same-map retry

- Fail one initial sketch Read or one subsequent Replace, restore the service and cancel or finish the sketch. Try Wiki and Reload map list.
- `Restore` in `src/atlas_ui/vector/recovery.rs:15-45` sets risk on read error while readiness remains false. Lines 46–69 require readiness to reach the branch that clears risk. Lines 81–105 raise risk before writing and disable readiness on failure. Its initializer tracks map and era. Lines 107–115 offer no retry. `State::cancel` in `src/atlas_ui/vector.rs:77-82` clears local state only.
- `Editor::locked` and the navigation predicates in `src/ui.rs:99-104`, `src/ui.rs:593-624` and `src/ui.rs:652-657` honor this flag. Refreshing the list in `src/atlas_ui.rs:289-299` does not reinitialize the same identity. The warning to finish can therefore persist after the suggested action. Expected an explicit safe retry or acknowledged discard that verifies protection before unlocking. No disk loss was observed.

## Shell and accessibility

### LF06-004 · Medium · No-match Enter has a side effect

Type `zz_no_action_976` after Ctrl+K and press Enter. `App` in `src/ui.rs:714-741` clicks the first visible enabled command. Module, Save and New buttons filter by query. Toggle concentration at line 740 ignores the query and remains eligible. `src/presentation.rs:103-106` changes layout. Expected an empty result with no action, panel or route change.

### LF06-005 · Medium · Modal focus ownership

Open File, Edit, View and Help from the keyboard, then Commands. `App` in `src/ui.rs:636-669`, `src/ui.rs:681-684` and `src/ui.rs:712-723` makes the background inert and focuses the search input for Commands. It lacks entry focus for the other menus, first/last Tab cycling and a saved trigger for focus restoration. Escape handling is on the app container. The observed gap is in the handlers. The WebView2 focus destination requires U1. Expected all three guarantees in `design/phase03/CONTRACTS.md:14-18` and the reference adapter `design/phase03/host.js:18-25`.

### LF06-006 · Medium · Splitter semantics and keyboard behavior

Tab to each resize handle expanded, collapsed and compact. `Layout::resize` in `src/presentation.rs:150-166` clamps widths. The separator at `src/presentation.rs:193-220` declares orientation, name and `tabindex=0` without current, minimum or maximum value. Arrow keys suppress default behavior even in compact mode and omit the pointer path's closed check. `materials/components.css:9` positions the grip. Expected accessible width and range with equivalent keyboard and pointer availability. Hidden widths should not move.

### LF06-007 · Medium · Weekday contrast

Open a calendar with named weekdays. `Almanac` at `src/chronology_ui/almanac.rs:163-166` and `src/chronology_ui/almanac.rs:178-186` uses `.calendar-week` on paper. `materials/modules.css:6` and `materials/modules.css:10` set small labels, 10 px and 8 px at the narrow breakpoint. `materials/materials.css:1-8` and `materials/tokens.css:2` supply the surface. Linearized sRGB gives **4.16:1** for `#88775e` on `#fcfaf7` and at most **4.33:1** even on white. The guide requires 4.5:1. This is a source color calculation, independent of screenshot antialiasing. Confirm the effective cascade with U3.

### LF06-008 · Medium · Calendar context reset

Choose a second calendar, advance a page, switch to Timeline and return. `ChronologyPanel` in `src/chronology_ui.rs:439-444` conditionally mounts `Almanac`. Its initialization effect at `src/chronology_ui/almanac.rs:124-131` clears the passed selection and local cursor even for the same workspace generation. Lines 169–173 show the controls. Expected continuity within a workspace and reset on workspace change. Calendar records themselves are unaffected.

### LF06-011 · Medium · Selected calendar day

Choose a day using Space. `Almanac` at `src/chronology_ui/almanac.rs:188-196` sets `class:chosen` and footer text but exposes no selected or pressed state on the day button. Expected a screen reader to report selection when returning to that day without searching for the footer.

## Verification infrastructure

### LF06-009 · Medium · Production dependency outside trigger paths

`src/presentation.rs:7-11` imports `design/phase03/lab/kit.rs:4-8` by path, including its icon dependency. Compare a kit-only change against `.github/workflows/desktop.yml:3-8`, `.github/workflows/phase04.yml:3-6` and `.github/workflows/phase05.yml:3-6`. None schedules the production desktop, comparison or materials pipeline for that path alone. `.github/workflows/phase03.yml:3-5` covers the lab. A consumer compile and interaction check should cover changes to the shared kit. No workflow was modified or dispatched.

### LF06-010 · Medium · Comparison status is insufficient

`design/phase04/compare.py:32-54` defines the sampled geometry. Lines 167–246 produce comparisons and lines 254–258 govern completion. Page errors can fail the run. Geometry differences and changed pixels are reported without an acceptance gate. The pinned run contains substantial differences even where all sampled boxes agree. Expected an explicit review decision or approved layout tolerance before declaring parity. A raw difference percentage alone cannot distinguish fixture content from a broken control.
