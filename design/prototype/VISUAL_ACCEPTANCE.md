# Visual approval — pending

Approval pertains to the rendered prototype, not a screenshot approximation or compiled app. This is Phases 00–02 only. Do not port the design or change the production application until the owner explicitly approves.

| Review surface | Intended design |
|---|---|
| Material lab | All master tokens, raised/recessed/flat/floating/paper/metal specimens, normal/hover/pressed/selected/focused/disabled examples; menus, sliders, switch, controls, dialog and command palette |
| Wiki | Manuscript paper, page edges, ribbon, editorial typography and linked references |
| Atlas | Cartographic drawing, engraved compass and scale, compact floating tools, historical selection |
| Vector | Recessed instrument tray, ruled canvas, layer/object tree and square node handles |
| Timeline | Engraved ruler, event lanes, mechanical zoom controls, exact selected year |
| Calendars | Editorial almanac grid, date selector and sample festivals |
| Workspace | Stylized physical local folders, compact recent archive |
| Settings / onboarding | Shared controls, original sample book/map illustrations and useful walkthrough |
| Shell | Clear title, module navigation, retractable/resizable panels, concentration mode, bottom status |
| All modules | Preview states Content, Empty, Loading, Error; active selections; small window and panel controls |

## Actual verification
- The entire attached guide was extracted and read.
- Node syntax checks and test contracts executed locally (see tests/contracts.cjs). No network dependencies in application resources.
- Local Chromium was unavailable, so an isolated GitHub Actions QA branch ran Chromium and Playwright. First run exposed an ambiguous test selector; corrected it. Reviewed the initial eight captures, refined vector board aspect ratio/recessed surround, compact-panel behavior, color chips and event span. Second run succeeded: https://github.com/Lein-zu/Wiki-test.-/actions/runs/51055923170.
- Browser log: 40 screenshots, zero JavaScript page errors, zero HTTP/HTTPS application requests, PASS. Verified module and state navigation, drawing, undo/redo, node movement, bounded geometry, delete/undo, sample Wiki edit/save, command palette and panel collapse. Captures are committed as native PNGs under screenshots/.
- Inspected full-size normal module captures and representative lab, popover, compact, error and collapsed-panel captures. Scrolling is intentional where content exceeds the workspace.
- Windows DPI, native composition, formal WCAG conformance, full production toolset and benchmark targets are not certified. There is no native implementation, and some controls are design-only examples. User visual approval remains pending.

## Approval checklist
Open index.html offline; inspect the laboratory and each module at 1440×900, 1120×760, 900×640; check Content/Empty/Loading/Error. Inspect button push-back, hover, selection, keyboard focus, disabled state, panel animations, command palette, hold-down, quick-tools expansion, vector drawing/undo/redo/node edit, canvas clipping. Compare against the v2 guide; approve or request visual changes.

## Locked boundaries after approval
Use these exact tokens, dimensions, shadows, component markup/CSS and asset geometry as the reference for implementation. Preserve the Rust core, existing data, IPC behavior, persistence and performance. If technical constraints require any material visual deviation, document and seek approval. No simulated CSS blur called Mica or production Liquid Glass.

## Sage palette candidate — 2026-12-22
The owner's palette feedback is incorporated as a separate visual candidate, not approval of the prototype or authorization for production migration.
- `#DEE7DF`: secondary inspectors and recessed/floating tool surfaces.
- `#829B89`: decorative instrument details and borders; not a small-text foreground.
- `#486454`: readable accent labels and icons on fog-green surfaces (5.15:1 contrast).
- Lavenders remain the navigation and shell family, violet remains the primary action and selection accent, ivory remains the editing surface, and bronze remains the engraved instrument material. Green is deliberately restricted to auxiliary functions.
- The contrast of mid-sage against fog green is 2.37:1; use it only as an ornamental detail, not the sole indicator of meaning.
- Browser QA rerun: https://github.com/Lein-zu/Wiki-test.-/actions/runs/51059944051 — 40 captures, zero page errors, zero HTTP/HTTPS application requests; PASS. Native Windows fidelity is still unverified.
- The original prototype remains available on `design/prototype-v2`. This candidate requires separate explicit visual approval.
