# Phase 1 — Three design directions

**Approval gate:** recommended Meridian; none accepted yet. Static concept renderings are original SVG artboards, 1366×768 CSS-pixel client reference, representative fictional Sere Basin records, not screenshots of the running app, not benchmarks and not functional UI. Open each image at original scale. The central article text/map/timeline is the visual focus.

| Direction | Wiki | Atlas | Vector | Chronology |
|---|---|---|---|---|
| **A · Meridian** | [Wiki](mockups/meridian-wiki.svg) | [Atlas](mockups/meridian-atlas.svg) | [Vector](mockups/meridian-vector.svg) | [Chronology](mockups/meridian-chronology.svg) |
| **B · Scriptorium** | [Wiki](mockups/scriptorium-wiki.svg) | [Atlas](mockups/scriptorium-atlas.svg) | [Vector](mockups/scriptorium-vector.svg) | [Chronology](mockups/scriptorium-chronology.svg) |
| **C · Contour** | [Wiki](mockups/contour-wiki.svg) | [Atlas](mockups/contour-atlas.svg) | [Vector](mockups/contour-vector.svg) | [Chronology](mockups/contour-chronology.svg) |

[Identity comparison](mockups/identity-sheet.svg) · [Interaction study](mockups/interaction-study.html)

## A — Meridian (recommended)

An author's cartographic workbench: subdued graphite with slight mineral green tint, soft chartreuse selection, blue internal links. **Character: quiet, exact, cartographic.** World: field notebooks, contour surveys, instruments, graphite; moment: cartographic geography and timeline; signature: cut-leaf/join mark and precise selected geometry. Content is opaque and almost flat. Native Mica candidate is behind the chrome, never behind the moving map; subtle static translucency for navigator/flyouts only when contrast and performance pass. Default dark and equivalent light theme, not mandatory glass. System type for controls, restrained serif reading title/body option, monospace for raw Markdown/code/coordinates only.

A 48px left rail carries Wiki/Atlas/Vector/Chronology; settings at bottom, workspace selector/New/search at compact 56px header, 40px local tab strip, 27px bottom status. Navigator 220px, inspector 270px, center 828px before resizing. At small widths collapse the inspector first, then nav to rail. Keep drop-in inspector outside the canvas, only temporary overlay when dock cannot fit. Article editing defaults to full-pane; preview/read/split switches explicit; backlinks, tag/property, history grouped in inspector. Atlas is full-available work area with map/era/layers/search in navigator, selected feature inspector, compact tools/measurements; Vector mode shares map identity but activates grouped tool strip, snapping, selection and edit properties. Timeline tracks left and horizontally navigable chart or table center; event/date/uncertainty/links in inspector. Contextual kebab at row/action, New becomes anchored panel without shifting the document, command palette immediate. Any motion optional and short. Original cut-leaf/route-join mark works one-color and can be recognized without wordmark. Accessibility: visible text labels for active module + tooltip and accessible name for compact rail, keyboard focus ring, readable paper and no color-only status. Risk: medium—shared shell and adaptive docks plus native material spike, manageable with opaque-first and preserving state.

## B — Scriptorium

Archive-oriented reading desk: warm off-white parchment-like *solid* surfaces, restrained rust accent, slate blue links, serif editorial type for article and titles with platform sans for controls. No literal paper texture or faux-leather skeuomorphism. Character: considered, archival, literary; signature: split folio mark. Horizontal module tabs across two-row 88px title/header; folder-driven navigator wider (276px), contextual inspector 252px, central 838px before resize. Inspector can collapse into documentation-style side notes, most writing uses single-pane reading, explicit split. Wiki relies on visible article outline/link trails; Atlas maps in cool desaturated ink colors, territory boundaries prioritized over paper styling, tools framed as a top shelf with docked tree; Vector uses a compact vertical tool palette, nodes and color swatches with accessible numeric values; Chronology uses readable horizontal lanes and list/table, dates aligned to calendar. Rail sacrificed for full text module names. Contextual menus simple white/cream, ordinary anchor and gentle opening; no elaborate glass. Logo folded folio is a book metaphor, but geometric mark not copied. Accessibility: strongest light environment choice, generous article readability, clear labels, strong enough text contrasts; warmer tinted selected state requires distinct border/icon. Lower material risk, medium layout migration, more vertical chrome, somewhat less workbench feel for Atlas and Vector. Good optional light-mode influence, not the recommended shell.

## C — Contour

Instrument-grade survey station: deep midnight blue neutral, cyan selected geometry, squared 2–4px corners, segmented tools, compact labels/numbers. Character: precise, technical, focused; signature: interlocking orthogonal survey-junction mark. 52px rail, 53px global strip, 36px tab strip, 190px navigator, 238px right inspector, 886px center. Shorter module/tool row; high contrast and reduced visual differentiation between navigation and work area. Wiki maximizes Markdown editing area, inspector compresses properties, links and revisions; article typography platform sans (reading comfort should be tested). Atlas map dominates shell with top controls; Vector top horizontal strip keeps left rail fixed, precise snapping/coordinates/status, count and geometry selection; Chronology compact timeline tracks plus details, multi-axis filters with dropdowns. Context menus crisp and mostly opaque; motion almost absent except anchor relationships and rare workspace transition. Accessibility: text at compact scales remains legible if target sizes preserved; avoid aggressive tiny type, dense control borders and accidental activation, test tool focus. Strong artifact space and lowest decorative effects risk, but complex grouping and tighter target margins create usability risk and may feel like CAD instead of a writer's workstation.

## Functional location matrix (all directions)

| Workflow | A Meridian | B Scriptorium | C Contour |
|---|---|---|---|
| Workspace selection, settings, Git sync | global selector/panel, status conflict | header menu, sync panel | selector and compact status/menu |
| Sample/onboarding | contextual welcome / help navigator, removable | archive shelf / tutorial | help command and navigator |
| Markdown, templates, rename, tags, search/filter | document tab, edit/read/split, + New, navigator filters and inspector | folder and article focus, + New | editor-first tab and compact inspector |
| Links/backlinks, mentions, revisions | inspector and explicit navigation history | reading-side outline and link panel | inspector grouped lists |
| Map selection, raster import/vector open, history, search/feature filters | map nav, + New/import, toolbar | maps shelf | maps tree/toolbar |
| Layers, semantic bindings, units, measurements, metadata | atlas nav/dock with measurement readout, selected feature | layer panel / details | compact layer/dock, coordinates footer |
| Vector create, topology, node, bezier, primitives, transforms, style, snap, undo/redo, SVG | grouped toolbar, inspector sections, explicit action menus | vertical toolbox, property sheet | top toolbox and dock |
| Chronology axis/calendars, event types, exact/uncertain/unknown, causal hierarchy | axis/nav tracks, chart/table, inspector, calculator | archive calendar shelf and timeline | compact filters, list/table and inspector |
| Draft/recovery/deletion conflict | durable status/banner + explicit recovery panel | same semantics | same semantics |
| Future Drive/MCP/manuscript/canon/extensions | no visible placeholder, named commands/modules can be added when implemented | same | same |

Do not infer support for a specific command solely from these drawings: use current command capability and state checks. Synthetic labels are illustrative, not claims that all shown features already exist. The mockups simplify lengthy editing forms and exceptional states; their functional location is specified here and in INTERACTION_SPEC, not omitted from migration.

## Spatial model, not measured app performance

The following estimates are arithmetic for the artboard arrangement, not OS client measurements or WCAG conformance. Actual native title bar reduces physical display area; test 1120×760 current window and device scale.

| At 1366×768 reference | A | B | C |
|---|---:|---:|---:|
| Center width (both docks open) | 828px / 60.6% | 838px / 61.3% | 886px / 64.9% |
| Center height after header, tab, toolbar, status | 602px | 569px | 608px |
| Center rectangle | 498,456px² / 47.5% | 476,822px² / 45.5% | 538,688px² / 51.4% |
| Center with inspector closed | 1098px | 1090px | 1124px |
| Max artifact focus with rail only (or no rail B) | 1318px | 1366px | 1314px |

A uses 56+40+43+27=166px vertical chrome; B 88+40+43+28=199; C 53+36+43+28=160. Current Atlas viewport ceiling 62vh (~476px at 768); current Wiki always split ~535px per pane under modeled viewport; these are static CSS estimates, not native measurements. Meridian's center at 1920 with 48+256+304 docks =1312px, at 2560 with 48+288+320 =1904px; article text still limited ~65–75ch, rest supports split, notes, or blank focus margin rather than giant line length.

Proposed A boundaries: logical viewport, not physical px. Navigator 180–340, default 220/256; inspector 240–360, default 270/304; rail 48. Reserve central work region minimum 560px (single article)/640px (map desktop default). When width <1080 or 125/150% DPI drives logical width under bounds, inspector closes to a labeled button before navigator; at <800 both docks can be overlays individually, never overlap each other. Buttons use keyboard-accessible 28–32px bounds, 36px where practical, no 16px-only hit targets. Text scaling can increase tool heights, triggering compact/dock collapse. 1920×1080 and 2560×1440 layout rules proposed, native tests pending, not rendered at those sizes.

## Decision matrix (judgment, not usability study)

Scores 1–5, all higher better, weighted. Performance and accessibility are risk estimates conditional on later verification, not claims. Need verify with actual user tasks and benchmarks.

| Criterion (weight) | A | B | C |
|---|---:|---:|---:|
| Desktop productivity (20) | 5 | 4 | 4 |
| Coherence/original identity (15) | 5 | 4 | 4 |
| Density without clutter (15) | 5 | 3 | 5 |
| Accessibility/long duration (15) | 4 | 5 | 3 |
| Workspace utilization (15) | 4 | 3 | 5 |
| Feasibility (10) | 4 | 4 | 3 |
| Performance confidence (5) | 4 | 5 | 4 |
| Existing functionality fit (5) | 5 | 4 | 4 |
| Weighted / 100 | **91** | 78 | 81 |

Meridian wins because the same workbench can support writer and cartographer while allowing the editor to take space when the user asks for it. Contour gives slightly more raw canvas and fewer effects but demands denser controls; Scriptorium is most reader-first but consumes more vertical pixels in every tool. Adopt Scriptorium's light-theme warmth and Contour's explicit performance mode only as secondary influences, not an unapproved hybrid layout. A's Mica is contingent: if native disabled or unstable, choose same palette opaque—not another design direction.

## Approve, revise, or reject

Approve A Meridian as the base direction, specify a different direction, or request adjustments to layout density, material tint, logo or color. Architecture is explicitly unapproved until user response. No production files changed.
