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
- Browser-based verification is **not yet complete**: local Chromium launcher existed but its underlying binary was absent; the remote browser rejected local file access. The provided Playwright suite is runnable where Chromium is installed.
- No fabricated screenshot files. Reference captures and visual acceptance remain pending unless independently recorded by a browser run.
- Focus-visible, contrast, rendering at Windows DPI, reduced motion and runtime gesture behavior need actual visual verification. No performance, accessibility conformance or native compositor certification is claimed.

## Approval checklist
Open index.html offline; inspect the laboratory and each module at 1440×900, 1120×760, 900×640; check Content/Empty/Loading/Error. Inspect button push-back, hover, selection, keyboard focus, disabled state, panel animations, command palette, hold-down, quick-tools expansion, vector drawing/undo/redo/node edit, canvas clipping. Compare against the v2 guide; approve or request visual changes.

## Locked boundaries after approval
Use these exact tokens, dimensions, shadows, component markup/CSS and asset geometry as the reference for implementation. Preserve the Rust core, existing data, IPC behavior, persistence and performance. If technical constraints require any material visual deviation, document and seek approval. No simulated CSS blur called Mica or production Liquid Glass.
