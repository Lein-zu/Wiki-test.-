# Phase B component implementation

Phase A's [contract](COMPONENT_CONTRACTS.md), [registry](phase-a/tokens.json) and [material rules](MATERIAL_SYSTEM.md) remain the source of the target design. See the [gallery instructions](../../rust-app/gallery/README.md) for exact reproduction.

## Reusable code

| API in `src/material/mod.rs` | Implementation and state ownership |
|---|---|
| `Name`, `ButtonState`, `Action`, `Icon`, `Intent` | Dynamic stable IDs, names and descriptions. Native button and forwarded NodeRef. Optional controlled disabled, busy, pressed, current and expanded signals. Typed callback on native activation, with a guard rechecked at activation. Submit delegates exclusively to the owner's form. Shared SVG paths are decorative and icon-only buttons keep a label. |
| `Surface`, `Density`, `Group` | Explicit flat, raised, well, paper, instrument and floating roles. One group owns relief. Compact and regular dimensions inherit from group. Hidden children stay mounted. |
| `TextField`, `Manuscript`, `SelectField` | Labelled native input, search, textarea and select. Raw text callbacks, control values, native composition and field focus. TextField forwards form name, required, readonly, disabled, invalid and description; Manuscript is a minimal raw-text textarea and SelectField forwards disabled and description. Extend these interfaces for additional production form requirements without changing their native behavior. Option keys are independent of visible labels. |
| `Choice`, `ChoiceKind` | Native checkbox, radio group and switch semantics. Controlled values and a single native change listener. Native radio arrow navigation. |
| `Slider`, `RangeSpec` | Integer range with semantic label, output and separate preview/commit callbacks. Bounds and step are owner supplied. Keep the existing `panels::Divider` as the resize owner in Phase C. |
| `Disclosure`, `ScrollRegion` | Mounted disclosure children, controlled expansion and aria-controls. Native scrolling on a labelled region. |
| `Feedback`, `Severity` | Visible normal, success, warning or error with labelled status or urgent alert. Retry is a separate action invoked by its owner. |
| `FloatingSurface`, `QuickPopover`, `Modal` | Controlled mounted surface, browser-owned nonmodal popover and native dialog. The controlled surface has no global listeners. Top-layer dismissal and native focus isolation stay with the browser. A modal stays solid. |

### Integration notes

Use the components through the existing view owners, not as replacements for Editor, AtlasState, ChronologyState or the native command path. The grouped toggle is a collection of actions with one controlled value; its owner chooses stable keys and handles the choice. The navigation sample separates the bulk checkbox, current article button and close button. Rows in large collections should use Leptos keyed For and one shared material well rather than one lifted card per row.

A controlled field forwards raw input and does not validate or normalize it itself. Do not reassign formatted text on each composition event. A controlled surface requires the owner's Escape/dismiss and focus policy. QuickPopover uses native popover support and the production adapter must keep its existing docked fallback. Modal uses native dialog support; use the existing modal owner if the target WebView does not support it. The existing keyboard-accessible divider stays in panels.rs. Those owner-level integrations are Phase C/D scope. The command palette, panel geometry, Mica, actual refraction, morphs and data operations are unchanged.

## Styles and variants

Generated tokens are checked byte-for-byte against the existing registry. The gallery alone loads them under the inheritable host selector. Component rules apply to explicit native roots or groups. Essential edges, independent focus outlines, selected markers, native disabled semantics, dashed disabled boundaries, label descriptions, compact and regular controls, and reduced-effects routes are represented. The busy indicator is in-place. The translucent 96% popover tint uses the approved role against the backdrop; it does not distort pixels. No background filter or rendering loop is used.

The showcase uses reference paper, instrument and tactile controls without changing the stored map or timeline colors. State and theme changes resolve semantic colors immediately; cosmetic hover transitions are deferred to Phase D. Performance removes elevation and tint, transparency preference suppresses tint, and forced colors uses system colors (including the host) and restores native switch rendering. Preserve these controls during future migration.

## Verification matrix

| State / family | Gallery and automated exercise |
|---|---|
| Default, hover, momentary press, cancelled press | Open article uses computed styles, mouse down/up and release outside. Named icon uses Enter and Space. |
| Selected with focus and selected disabled | Edit/Read/Split group and locked tool expose aria-pressed. Selection marker remains independent of relief. |
| Disabled and loading | Undo and unavailable field/choice stay disabled. Save stays disabled and exposes aria-busy through completion. Attempt a duplicate click. |
| Error and focus, submit, text retention | Slug error is described and has invalid state. Verify focus and explicit form submission, reject invalid value in owner. Preserve raw manuscript and inspector input across collapse. |
| Choice, select, numeric range | Native check, radio arrows, select option and committed range change. Compare bulk vs current article state. |
| Expanded and collapsed | Group disclosure and inspector keep mounted children. |
| Recessed, elevated, opaque and glass | Field, shared well, raised action, paper body, instrument group, visible tinted surface and opaque dialog. |
| Transient keyboard behavior | Native quick popover and modal Escape. Modal restores trigger focus. |
| Reduced effects and responsive layout | Light/dark/System, reduced motion, performance, reduced transparency toggle, forced colors and several CSS viewports. |
| Empty and status | Labelled empty, loading, saved, warning and error sample messages plus clear/retry controls. |

Hover and active styles are not meaningful for passive status and reading surfaces. Busy and pressed are not assigned to non-actionable containers. Native lost pointer capture for custom canvas and splitter gestures remains with their existing owners; this gallery exercises cancellation of a native button press. The gallery does not claim native screen reader, Windows DWM, live WebView2, workspace-draft transaction or device performance acceptance. Those are tested in their later scope.


## Verified completion and continuation

- Source verification: [commit 3e383ce](https://github.com/Lein-zu/Wiki-test.-/commit/3e383ce5dc096bf23e4c3cf49d274b8849c251dc).
- [Successful CI](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50850945486) passed formatting, strict Clippy, token generation consistency, release WASM compilation, the interactive Chromium test and production bundle isolation.
- [Rendered evidence](VISUAL_REGRESSION.md) and [machine-readable CI record](phase-b/ci-record.json) preserve screenshots, geometry, artifact digest and build sizes. The archived gallery can run independently via the README.
- Only Phase B is complete. Before production adoption, follow the existing migration plan and the Phase A contracts. Extend owner-specific form, selection, overlay and accessibility behavior where required. No application modules, workspace data, native window configuration, release or stable branch were changed. Windows desktop and actual device-level performance remain separate checks.

## Phase C continuation

The production adoption described in [Phase C workbench](PHASE_C_WORKBENCH.md) loads these same generated tokens and component recipes. The gallery remains development-only and independently compiled; production contains the reusable material CSS but never the gallery entrypoint, example fixture state or gallery code. Existing module form and event owners are preserved through explicit native adapters where the primitive API is not an exact fit.
