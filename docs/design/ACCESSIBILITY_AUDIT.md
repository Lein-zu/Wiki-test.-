# Accessibility review · Phases A and B

## Phase B · Isolated controls

The real Leptos gallery exercises native keyboard activation (Enter, Space, Tab and arrows), names, current versus bulk selection, focus combined with selected and invalid states, cancellation on release outside, disabled and busy suppression, retained drafts, native dialog Escape and focus return, forced colors and appearance preferences. The geometry test checks five CSS viewports including 320 px, and reports zero horizontal overflow and no visible enabled buttons smaller than 24 × 24 CSS px. The rendered review identified transitional low contrast during theme switches; the correction resolves colors synchronously and exercises computed dark foreground/background values. Forced colors maps the host and controls to system colors. See [Phase B verification](PHASE_B_COMPONENTS.md) and [visual evidence](VISUAL_REGRESSION.md). These are browser checks of a gallery, not a full WCAG audit: NVDA/Narrator, native WebView2/High Contrast, zoom and DPI on real hardware, complex tree navigation and the workspace focus owners remain open.

## Phase A · Baseline

Scope is source review, archived screenshots and mathematical contrast. WCAG 2.2 AA acceptance remains open. The [token checker](phase-a/check.mjs) uses linearized sRGB luminance and unrounded thresholds. It covers 788 combinations across both themes including ordinary surfaces, all eight saved title tints, 94% native chrome and 96% floating tints against black and white. The minimum tested normal text contrast is 5.036:1 and the minimum essential non-text contrast is 3.678:1 rounded. These results describe the target roles in isolation.

At the current baseline, `check_production.mjs` passed 122 role checks and 64 state/optical checks. `check_mica.mjs` passed 88 simulated tint checks. These tests cannot detect a clipped ring, a mislabeled button or an obscured popover.

| Finding | Required treatment and verification |
|---|---|
| Color and contrast · 1.4.1, 1.4.3, 1.4.11 | The raw secondary misses normal-text contrast on the base. Use the derived [roles](DESIGN_TOKENS.md). Test placeholders, all hovered states, near-black and bright artwork, event colors, disabled explanations and actual compositing. Keep dashed uncertainty and named link statuses |
| Keyboard and focus · 2.1.1, 2.1.2, 2.4.3, 2.4.7, 2.4.11 | Existing palette isolates the workbench and restores an origin. Auto-hide and stacked panes can move that origin. Traverse from title to footer, open each layer, remove the originating row, dismiss, restore focus and check the ring is visible at every scroll edge. Never trap a nonmodal flyout |
| Names and states · 1.3.1, 2.5.3, 4.1.2 | Active Wiki article currently uses `class:active` beside a separate bulk checkbox. Expose current navigation independently of bulk selection. Verify close buttons, icon-only tools, canvas and separator names and values in the accessibility tree |
| Error and status · 3.3.1, 3.3.2, 4.1.3 | Keep text errors attached to fields and save conflicts visible beyond transient feedback. Test rejected writes and stale selections with NVDA or Narrator. Announce result count and meaningful changes once, never each pointer move |
| Size and drag · 2.5.7, 2.5.8 | Check hit rectangles and adjacent spacing, especially narrow tabs, splitters and overlapping handles. Retain range controls for resize and the list, coordinate and transformation editors for precise work. Document uncovered drag operations and any valid exceptions |
| Reflow and zoom · 1.4.4, 1.4.10 | Inspect at 200% text and a 320 CSS px equivalent where applicable. Keep text, forms, menus and recovery scrollable even when a map or chart requires two axes. Positive fixture height alone is insufficient |
| Motion and contrast preferences | Emulate reduced motion, forced colors, reduced transparency and performance independently and together. Verify system focus and selected state remain distinguishable without shadows, tint, translation or animation |

Use the [interaction cases](INTERACTION_SPEC.md) and [screens](VISUAL_REGRESSION.md). Record environment, input method, expected and actual behavior and corrective commit for each failure. The exact high-DPI, assistive technology and Windows High Contrast results remain unmeasured.

## Phase C · Production adoption

The material host retains native forms and native controls. Wiki current navigation and bulk choice have independent semantics; Atlas feature selection is pressed state rather than a styling-only class. Existing overlay focus owners, editor selection restore, canvas keyboard navigation, panel resize and fallback access remain in place. The new eight disclosures use a native summary, controlled open attribute and mounted children; the storage key records only layout preferences. Footer path expansion responds to keyboard focus. The [Phase C verification](PHASE_C_WORKBENCH.md) tests these changes alongside the production regressions. The token and computed-role contrast checks now use the production generated role set. No complete WCAG, screen reader, Windows High Contrast or high-DPI acceptance is claimed.
