# Phase 3 — Meridian Pastel implementation

**2026-12-20, America/Bogota.** Phase 3 of [DESIGN_SPEC.md](../../DESIGN_SPEC.md) only. Approved visual direction: [Meridian Pastel sample](mockups/meridian-pastel-sample.html). Starting revision: [e7e5d1dc4e7e9102318eaf35fd7fb0fd1afd032b](https://github.com/Lein-zu/Wiki-test.-/commit/e7e5d1dc4e7e9102318eaf35fd7fb0fd1afd032b). Phase 1 and Phase 2 documents remain the approved references, not rewritten as if the implementation already matched every contract.

**State:** production migration committed for validation; **release readiness and full Phase 3 acceptance are pending**. This is not a successful Rust build or native desktop validation report.

## Scope and implementation

| Surface | Production location | Implemented change |
|---|---|---|
| Shared appearance | rust-app/src/workbench.rs; rust-app/style.css | Opaque Pastel and dark roles, live system color preference, eight title tints independent of menu, optional stationary translucent chrome (no blur), performance and reduced motion. |
| Shell | rust-app/src/ui.rs App | Native caption retained. Identity/title row, menu, anchored creation panel, activity rail, contextual modules and persistent footer. Workspace/Git controls remain the existing component, mounted behind a flyout. |
| Layout | App; workbench.rs; style.css | Collapsible navigator and inspector, focus, keyboard-accessible width sliders (180–340, 240–360 CSS px), local persistence, automatic suppression below 800/1080 and stacked layouts for narrow manual reopening. ResizeObserver tracks available client width without polling. |
| Wiki | ArticleEditor | One current draft; bounded recent document tabs, Back/Forward, default Edit and selectable Read/Split; retained Markdown textarea, completion, sanitized preview and link handler. Properties, tags, history, backlinks, mentions and map/event relationships moved to an inspector. Save and discard kept in visible toolbar. |
| Atlas | atlas_ui.rs; style.css | Existing map selector, tools, raster viewport, historical date selector, layers, recovery actions and inspectors remain. Map fills the central work area; inspector collapses independently. |
| Vector | atlas_ui/vector.rs, vector/render.rs | Vector rail opens the existing Atlas vector launch flow; not a second editor instance. Existing canvas, tools, gestures, snapping, undo, recovery, preview receipts, focus mode and object inspector retained. Hidden vector base/gesture paint effects return before drawing. |
| Chronology | chronology_ui.rs | Contextual action/date strip, chart and records in scrolling work area, event details/editor/calculator/diagnostics in collapsible inspector. Existing calendar math, event engine and persistence untouched. |
| Sample and onboarding | existing TutorialControls | Retained tutorial button, welcome dismissal, sample reset and return, topic state; no change to workspace isolation. |
| Commands | App | Ctrl/Meta+K focuses input; pointer opening uses a short entry animation; keyboard opening does not animate. Search commands, existing article lookup (slug, title and alias), loaded maps, current-era raster features or saved semantic vector features, loaded chronology events. Bounded provider results, no indexing or IPC during typing. Arrow/Enter, Tab, Escape, click-away, focus restoration to visible command trigger. Every activation uses existing guarded service paths. |
| Logo | App SVG; src-tauri/icons/meridian.svg and PNG/ICO | User-approved cut-folio mark with sage foreground on graphite tile. Existing icon paths retained. Original vector geometry and raster sizes 32/128/256, ICO includes 16–256. |
| Verification | rust-app/tests; .github/workflows/desktop.yml; verification/ | Added appearance/palette smoke assertions and artifact capture points, preserved existing regression workflows. Added production-CSS-only Chromium fixture and geometry checks. |

## Appearance

First-use theme is light. Theme and named title preset are independent. The title tint applies to the in-client identity row, not the native OS caption. Light role mapping: snow title (#FFFAFA), lavender-gray menu (#F6F1F4), sage navigator (#F1F9EC), graphite rail (#30363D), ivory dropdown (#FCF5E5), seashell context (#FFF5EE), antique-white popover (#FAEBD7), pale gold selection (#FFF4CE), white paper. Dark values come from DESIGN_SYSTEM. Theme never changes map or event styles stored in lore. Local storage key loreforge.appearance.v1 contains only validated values and panel preferences, no paths, drafts or data.

Performance mode selects opaque chrome, removes flyout shadows, sets durations to zero and disables the raster selection drop-shadow. System reduced-motion remains honored independently. Optional tinted chrome uses alpha of 94%/96% over the known base, not live blur, and is disabled in performance/forced-colors mode. All text/geometry/track surfaces remain solid. Native caption controls and OS window behavior remain unchanged.

## Preservation and limits

The core, workspace formats, SQLite, Git behavior, sample fixture files, native IPC, vector scene/index cache and geometry service are not changed. The existing workspace generation and token checks remain. New open and creation paths consult Editor::locked; no command bypasses the original dirty/risk guard. Closed docks use hidden/display only, not conditional destruction of editing components. Tabs are recent saved article identities, not parallel mutable drafts; reopen uses the existing article loader. Workspace generation change clears the tab list. Closing a tab is gated by the same draft lock. No forced pushes or workspace data access.

The CSS and structure substantially change the frontend, but the following are **known deviations / unfinished pieces**:

- Native Windows Mica was not activated: platform/runtime compatibility must be proven with WebView2 and an actual Windows 11 host. No transparent host was enabled speculatively. Optional stationary tint is **not Mica or frosted blur**. No blur over the maps/timeline. Native caption tint remains controlled by Windows.
- The existing module states still own a single mutable Wiki draft and one Atlas scene. No parallel unsaved documents, split workspace across modules or tab serialization. Tab strip covers loaded/saved Wiki identities only. Stable identities use existing resolution. Layout does not implement all Phase 2 pure-policy breakpoints or draggable separators; slider and keyboard controls are the lightweight alternative. Split proportion remains equal, with narrow stacked split. Native zoom/scale test required.
- Search is bounded and queries currently loaded catalogs, not every map or event on disk. Existing full Wiki search remains in navigator; no extra IPC or indexing on opening the palette. The Vector rail exposes the creation flow or current vector session instead of exposing a nonexistent standalone module.
- New and palette use anchored/centered transform and opacity entrance; menu triggers open their own colored panels. These are original lightweight effects, **not full shared-element geometry morphs**. No experimental gooey menu, 3D fold, delayed search typing, or push-back effect: no native performance evidence yet. Contextual destructive operations keep existing explicit confirmation controls; not all rows have a new kebab menu. Native details provide immediate hierarchical expansion rather than a full staged cascade.
- Existing article list is still a flat slug navigator with metadata filters; no new folder tree, because changing article hierarchy semantics without verified mapping is unsafe. Data interpretation and all existing properties are retained. Inspector fields are grouped using existing module components rather than a single generic property abstraction.
- Keyboard and screen-reader details (including focus restoration, modal tab wrapping, active dock resizing), forced colors and mixed old stress-suite selectors require runtime confirmation. No formal WCAG claim.
- Existing CPU/GPU optimization guards were retained. Hidden vector paint is explicitly gated and hidden Wiki preview/mentions avoid the expensive three-step text scan/render; raster and chronology reactive subscriptions are not all suspended because their shared data powers cross-module historical views. No memory or frame-rate improvement is asserted.

## Build and evidence

See [PERFORMANCE_RESULTS.md](PERFORMANCE_RESULTS.md) and [verification README](verification/README.md). Local workstation had no Rust/Trunk toolchain and the installed Chromium launcher pointed to an absent executable. No production app render, native installer or Rust test completed locally. The independent policy check was executed and passed; the actual pinned upstream SVG audit tool was executed and produced a score of 100 with no findings. The logo PNG/ICO was decoded and inspected at the supplied small sizes. Production-CSS fixture and existing WASM tests are wired into CI for real browser artifacts; these are not native measurements. Do not assume CI success until the run is inspected.

Next acceptance gate: build locked release with existing CI; correct format/lint/type errors, inspect actual WASM screenshots, run the previous Atlas/Vector/Chronology regression suites and compare native performance at matched workloads. Native material and accessibility require platform testing. No Phase 4 independent audit initiated.

### CI follow-up and small code review corrections

The first implementation commit was read back and all 25 changed entries matched. CI run 50625535035 failed all five jobs without available step logs/artifacts (three log-download requests returned 404 BlobNotFound). No build or rendered screenshot could be inspected from CI. Follow-up source review replaced text-glyph activity icons with original, labeled-by-button stroke shapes, tightened the palette's Tab wrap for mixed enabled/disabled results, and adjusted regular Rust layout formatting. These source changes remain subject to compilation. See PERFORMANCE_RESULTS for exact evidence. 
