# Material ownership and fallback rules

Phase A decision for the existing Leptos 0.7 CSR shell. The [brief](../../NEUMORPHIC_REDESIGN_SPEC.md) weights tactile surfaces, temporary glass and instrument cues roughly 65/20/15. Treat these as priorities. Mica is an independent window backdrop.

| Owner | Responsibility | Boundary |
|---|---|---|
| `workbench.rs / Appearance` | Theme, title, user preferences, native request and reply, window material | One focus listener and one serialized request loop. Never bind per component |
| `panels.rs / Panels` | Visibility, auto-hide and opt-in glass | Independent of document state. A panel toggle never opens a workspace |
| `ui.rs / App` | Apply existing `data-theme`, `data-material`, `data-performance`, `data-motion` and `lf-optics`. Own flyout identity, origin and isolation | Expose only resolved attributes and inherited roles to children. Keep overlays under the shell, including top-layer popovers |
| Shared control | Render native semantics and a single surface role. Read small controlled signals | No knowledge of native window effects, storage, IPC or module state |
| Module adapter | Choose density, grouping, icon, value, permission and callback | Own transactions, selection, history and recovery. Do not let a visual state initiate a command |
| `style.css` | Resolve semantic variables, geometry, relief, media preferences and fallback edges | Keep browser hover, active and focus local to CSS. Never allocate a signal, observer or renderer for each row |

### Phase B implementation

The [shared component implementation](PHASE_B_COMPONENTS.md) exposes these roles in an isolated material host, with generated CSS from the registry. It uses static opaque raised, well, flat, paper and instrument treatments, and a bounded 96% alpha floating tint when explicitly allowed. The browser owns native input events and top-layer dialog behavior. Semantic colors change atomically across themes. The production shell remains unchanged; its existing optical and native material paths are neither replaced nor exercised by these primitives.

### Surface vocabulary

These are target roles for the [component contract](COMPONENT_CONTRACTS.md). They introduce no new runtime API. In Phase B expose `data-surface` on the existing interactive element or group and `data-density` on the nearest group. Bind selection through native attributes, `aria-pressed`, `aria-current` or `aria-expanded` according to semantics. Do not encode a second selection flag in CSS.

| Surface | Rest | Engaged | Restrictions |
|---|---|---|---|
| flat | parent fill, no lift | marker and selected fill | rows, tabs, repeating events and navigation |
| raised | opaque toolbar, raised relief | pressed fill and inset, restore on release unless latched | standalone actions and tools |
| well | recessed field or group | keep inset and add independent focus to child | one relief owner per group, no shadow per segment |
| paper | opaque reading plane | selection and caret stay visible | manuscript, preview, forms, errors and recovery |
| instrument | solid local backing | explicit tick, check, label or outline | calibrated scales and handles, never alter authored geometry |
| floating | solid popover, illuminated edge, floating shadow | optional gated tint or displacement behind content | short-lived overlays only. Dialog forms keep opaque bodies |

### Resolve independent effects

Evaluate each axis in order. A lower-priority preference never re-enables an effect vetoed above it.

1. Forced colors selects system colors, essential borders, focus and state indicators. Disable decoration and all transparency. Performance mode selects opaque, flat, zero-duration materials and requests native clearing. Neither mode resets saved preferences.
2. Reduced transparency keeps all surfaces opaque and prevents root reveal. Reduced motion from the OS or app suppresses transitions and optical displacement. Static native Mica may remain under reduced motion when transparency is permitted. Input, focus and announcements are immediate in every mode.
3. Resolve the window independently. A Mica request starts opaque. `Appearance::bind_mica` coalesces focus and settings changes and retries the newest request after a stale response. Only a matching active reply yields `mica`. Pending, failed or unsupported requests resolve opaque. Only when Mica is explicitly off may the separate translucent preference select `tinted`. Otherwise select opaque.
4. The Windows override keeps the resizable decorated main window transparent. `src-tauri/src/mica.rs` checks system settings, uses Tauri `Effect::Mica` and reads `DWMWA_SYSTEMBACKDROP_TYPE` back as `DWMSBT_MAINWINDOW`. The code requires the build 22621+ readback path. Keep the root, shell and Wiki pass-through selective. Tint title, menu, rail and Wiki navigator at 94%. Keep articles, inspectors, other modules and footer solid. Never relax CSP or native capabilities for these effects.
5. Floating optics require explicit glass opt-in, successful local image load, permitted preferences and supported CSS. Restrict the current allowlist to New, Panels, command palette and open quick tools. Preserve the 96% popover backing. A failed precondition gives a solid popover. Renderer syntax support alone cannot prove visible displacement. Treat a failed device probe as a reason to leave the feature off.
6. Full, reduced and minimal describe effective combinations, not new persisted settings. Full permits eligible optics. Reduced can retain static relief with motion or transparency suppressed. Minimal is the current performance route. Remain functional if local storage is unavailable.

### Optical lifetime and budget

The current [generator](glass-prototype/generate-map.mjs) calls `renderLensMap` at 288 × 192 with radius 7, bezel 0.14, curvature 2 and specular 0. Trunk copies the local PNG and MIT notice. A neutral flood plus image composite feeds the single SVG `feDisplacementMap` in `rust-app/index.html` at scale 0.04. The fixed map stretches with the element. It displaces sampled backdrop pixels, while ordinary translucent fill or blur alone provides no refraction. A new radius does not change the map. Check corner alignment and stretching before enabling it on a new shape.

Keep the existing immutable definition for the document lifetime. Hide or close detaches the visible effect. No per-open JS renderer is needed. Do not filter an ancestor of an editor, canvas, list or interactive label. Keep the current fixed path as the first candidate. Cap future live experiments at one visible, bounded overlay. Prefer a solid fallback over a per-frame copy of live artwork.

For a later dynamic experiment, the overlay owner mounts an inert decorative sibling only after layout is nonzero. Coalesce size and anchor changes into one pending frame. Reuse dimensions on pure movement when sampling allows. Update only changed parameters. Invalidate the session on hide, unmount, preference changes, failure, replacement or context loss. Cancel pending frames, timers, subscriptions and observers, destroy the controller, remove owned nodes and revoke any adapter-created URLs. Guard delayed decode and resize callbacks with the session identity. On WebGL loss switch to solid immediately and stop scheduling. Recreate resources only for a current visible session after restoration and a fresh capability check. Teardown must tolerate repeat calls. No continuous loop, custom elements, CDN, video renderer or CSP expansion is approved.

[Source decisions](../../DESIGN_SOURCE_AUDIT.md) · [costs](PERF_METRICS.md) · [device checks](MATERIAL_VERIFICATION.md)

## Phase C adoption

The shell is now the production material host. Generated tokens and shared recipes supply explicit native adapters and typed component instances; layout and specialized data glyphs remain in `style.css` and their module owners. See [Phase C workbench](PHASE_C_WORKBENCH.md). Phase C does not introduce new displacement, backdrop effects, Mica code, motion, filter assets or permissions. Existing gates and fallback rules above still apply.
