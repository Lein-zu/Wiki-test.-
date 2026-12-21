# Semantic tokens for the desktop workbench

[The token registry](phase-a/tokens.json) is the normative target for the next component work. It is a design artifact. Trunk does not load it. The [existing table](DESIGN_SYSTEM.md) and `rust-app/style.css` describe the baseline. Use their existing `--lf-` namespace. Never load a second theme, fetch JSON at startup or give a module its own palette.

## Phase B usage

The [generator](../../rust-app/gallery/generate-tokens.mjs) serializes the registry into [tokens.css](../../rust-app/src/material/tokens.css), and the [component stylesheet](../../rust-app/src/material/controls.css) consumes its roles. Neither stylesheet is loaded by the production entry yet. The generator check enforces byte equality.

## Reading and applying the registry

Use the key prefixed by `--lf-`. Color pairs and the floating shadow pair are ordered light, dark. System follows the matching column live. Lengths use CSS px, durations ms and opacity percentages use 0–100. Type tuples are family key, size, line height and weight. Map them to `--lf-font-<role>` shorthands, converting size and line height to rem at 16 px. Keep local font fallbacks, tabular numerals for ticks, scales and coordinates and the existing manuscript selection. Never apply UI font rules to exported content.

For example, compact tool text resolves to 13/18 at weight 500 using the UI stack. Article text resolves to 17/27 in Georgia or a serif fallback. The registry also specifies chrome, navigation, headings, manuscript, metadata, map and timeline labels and status. Preserve user zoom. The pixel sizes describe the default scale.

| Intent | Light roles and use |
|---|---|
| Window and writing | `base` #F2EBF3, `title` #FFFAFA by default, `paper` #FFFBFC for stable reading and input |
| Structure | `menu` and `navigator` #EEE7F5, `rail` #E9E4FA, `toolbar` and `inspector` use the base, `popover` #F5EFFB |
| State | `hover-surface` #F5EFFB, `pressed-surface` #E8E0F0, `selection` #E9E4FA with `selection-mark` #8849A3. Keep a check, line or text change in addition to tint |
| Lighting | `light-shadow` #FFFFFF and `dark-shadow` #D5C8D8 for compact relief. `highlight-soft` #FFF8FF and `shadow-lavender` #CFC3DC for stronger relief |
| Optics | `glass-pink` #F4D9EE, `glass-violet` #DCD5FA and `refraction-accent` #BCB1ED are decorative rim or sheen colors outside the text field. Keep `popover` under content |
| Text and actions | `ink` and `prose` #40364E, `secondary` #60536C, `accent` #78388F with white `on-accent`, `focus` #673487, `control` #79658A |
| Feedback | `danger` covers errors and missing links, `warning` recoverable problems, `success` confirmed outcomes. Pair with text. `link` retains the blue underline. Use dashed underlines and explicit unresolved or ambiguous names |
| Data overlays | `label-ink` with `label-halo`, `handle` or `guide` with `handle-halo`. Keep `node`, `sketch` and `board-focus` distinct from document paint |

**Approved swatches and accessible uses.** `brand-primary` #A05BBA measures 3.820 against the base. Use it as a supplementary accent. `brand-secondary` #8849A3 is the active accent. `brand-secondary-text` #756780 measures 4.479 against the base. Reserve it for decorative or individually verified uses. Keep `secondary` for labels and placeholders. Do not round a failed ratio up. Keep the explicit dark palette, including its dark foreground on bright filled actions. Preserve the user's stored title tint index. The near-white default applies to new preferences. Yellow stays out of default controls and title chrome.

## Dimensions and depth

Use 2, 4, 6, 8, 12 and 16 px spacing steps. Keep a 1 px essential edge, 2 px focus outline and 2 px gap. Use 28 px compact and 32 px regular targets with 36 px coarse controls. Maintain at least 24 × 24 px or document a valid spacing, equivalent or native exception. Place a small glyph inside the target. The 6 px compact radius belongs to controls, 9 px to shared wells, 12 px to standalone regular controls and 17 px to roomy floating surfaces. Do not stack all four.

Shadow recipes belong to the surface owner. Use `raised` or `recessed` at compact density and their `-regular` variants on larger surfaces. `pressed` is a distinct inset. `shadow` belongs to a floating layer. Light comes from the upper left. Dark mode uses tonal steps and edges first. Skip outer relief on repeated items. The 15 px blur token is a reference ceiling for a small transient experiment, disabled by default. Motion roles and interruption rules live in [interaction](INTERACTION_SPEC.md).

## Migration checks

1. Run `node docs/design/phase-a/check.mjs` from the root. It checks production variable coverage, approved colors, theme pairs, recipe references, type bounds, timings and [contrast](ACCESSIBILITY_AUDIT.md).
2. The existing runtime inputs `--lf-light-title`, `--lf-nav-width` and `--lf-inspector-width` come from `Appearance::style`. Keep these overrides. Keep `--event-color` and authored vector, map and tag paints outside the registry.
3. Phase B can exercise the registry in an isolated development fixture. At adoption, update the original light, dark and System blocks in place, the 27-role baseline table and the exact swatch checks in `check_lilac.mjs`, `check_production.mjs` and `check_mica.mjs`. Compare computed colors against the registry, including fallbacks. Keep the non-color assertions. Do not append compensating selectors.
4. Move only view-owned handles and guides from `atlas_ui/vector/render.rs`. Resolve theme values on theme change, outside pointer, tile and drawing loops. Preserve file-defined colors and default artwork. Test both bright and dark maps.

## Phase C production adoption

The Phase A registry is now serialized and loaded by the production Trunk entry alongside shared controls. The previous duplicate production light/dark/System theme definitions have been retired. `Appearance::style` retains the title preference and width overrides; `--event-color` and authored map and vector paint remain data-owned. The role table and source swatch tests now refer to the generated tokens rather than the old stylesheet. See [integration details](PHASE_C_WORKBENCH.md).
