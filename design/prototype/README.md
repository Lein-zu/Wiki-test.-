# Loreforge design prototype · v2.0

Open **index.html** directly in a current desktop browser (Edge/Chrome/Firefox). No server, network, build step, framework or CDN is required. The prototype is entirely separate from Rust/Leptos/Tauri.

Navigation: module bar → eight modules; Design lab → material/component specimens; bottom-right Content selector → Normal/Empty/Loading/Error per module; left/right panel toggles and resize grips; Ctrl+K command palette; concentration and compact-window view in title bar. Use the Lab to assess shadows, depth, interactive states, dialogs, menu morph, hold-down and reduced motion.

Vector practice: select and drag territories, use Nodes to drag square handles, use Polygon to click vertices then Finish/Enter. Undo/redo works for demonstration drawing transactions and edits; Escape discards unfinished sketches. Select and delete, rotate or scale with inspector controls. Save stores only sample polygons in browser localStorage. The extra vector tools menu denotes production tools that are not simulated.

Wiki: Read/Edit, linked sample articles, create articles and Save. Timeline: select event, change year/details, add a record, pan/zoom. Calendar: change month/year/select day. Atlas: pan/zoom, choose feature and era, measure sample distance, preview a local image. Workspace preferences and selection are browser-local demonstration settings. They do not open real folders, commit Git, run native dialogs, or execute exact Rust calendar/topology calculations. Some controls are visual contract examples, not production feature implementations.

## Structure
- index.html: desktop shell, direct offline entry point
- tokens.css: master color, geometry, typography, shadow and motion tokens
- materials.css: paper, raised, recessed, floating, metal
- components.css: reusable interaction and layout components
- animations.css: transitions and reduced-motion override
- modules/: module markup, fixture state and module-specific CSS
- assets/: original offline vector mark, cartographic illustration and paper texture
- tests/: dependency-free Node contracts and optional Playwright functional/screenshot suite
- screenshots/: actual screenshot evidence only if available
- PHASE_00_AUDIT.md and VISUAL_ACCEPTANCE.md: evidence, scope and approval gate

Run `node tests/contracts.cjs` for static/module contract tests; with Python Playwright and Chromium installed, run `python tests/check.py` (optionally set CHROMIUM_PATH). Screenshots are generated at 1440×900 and 900×640. No production integration before explicit approval.

### Sage palette candidate
This alternative adds fog green to the secondary inspectors and tools, sage to ornamental instrument details, and deep green to accent labels and icons. Violet, ivory and bronze retain their established roles. It is an offline design prototype only, pending visual approval. See VISUAL_ACCEPTANCE.md and the refreshed screenshots/ references.
