# Phase 1 — Visual identity proposal: Meridian

**Status:** approval required. These are design targets; architecture and production tokens are Phase 2+.

Loreforge is the desk where a writer constructs a world and verifies its geography and history. It should feel **quiet, exact, cartographic** rather than branded as fantasy itself. User content supplies personality. The signature is a cut folio joined to a route segment, echoed in stable connections and outline handles, not additional decorative flourishes.

## Mark discovery and concepts

Logo Design Skill at 9e92d677… specifies discovery, multiple one-line ideas, selection, monochrome vector build, small-size and context testing, approval before asset-kit delivery. Original ideas screened without importing upstream assets: folded leaf (readable but common), leaf crossed with route (chosen), split folio (chosen alternate), intersecting orthogonal survey junction (chosen alternate), terrain ridge (generic map brand), orbital timeline (generic astronomy), stacked archive (common storage metaphor), bridge over coordinate point (complex at 16), interlinked pages (potential chain cliché), quill/compass (overused fantasy). No competitor or legal trademark clearance performed; this is a visual proposal, not uniqueness guarantee.

[Identity sheet](mockups/identity-sheet.svg) shows 64/32/16 px display sizes. Editable prototype SVGs: [Meridian](mockups/logo-meridian.svg), [Scriptorium](mockups/logo-scriptorium.svg), [Contour](mockups/logo-contour.svg). No <text> in standalone marks, no raster imports, filters, gradients, external fonts, or borrowed path. Wordmark is separate live text in previews with Segoe UI fallback.

| Idea | Clarity | Distinction | Simplicity | Relevance | Small silhouette | Total / 25 |
|---|---:|---:|---:|---:|---:|---:|
| Meridian, cut leaf + route join | 4 | 4 | 5 | 5 | 4 | **22** |
| Scriptorium, folded archive folio | 5 | 3 | 4 | 5 | 4 | 21 |
| Contour, survey junction | 4 | 4 | 5 | 4 | 4 | 21 |

These are self-assessed concept scores, not externally validated. Meridian mark uses a 32-unit grid, orthogonal slabs with 45° cut and a separate angled route link; no stroke, transparent negative space, 3+ unit margins, single fill. Build in monochrome first; use same mark in accent on neutral or solid black/white. At 16px, gaps/ends should resolve at least ~1px; review scaled output at actual device pixel ratio. Scriptorium is more literal and may collapse as a book at small size; Contour reads as a lattice, less writer-oriented. Full true-size raster/icon export, mirror/rotate, competitor shelf test, optical corrections and OS taskbar testing remain pending; do not replace app icons in Phase 1.

## Proposed tokens

Dark Meridian matches the mockups. Light is a proposed equivalent, not a completed rendered theme. Color values are sRGB. System theme maps to same roles, not independently tuned modules.

| Semantic role | Dark | Light |
|---|---|---|
| window/base fallback | #171b1c | #edece6 |
| chrome | #202625 | #f0f0e9 |
| navigator/inspector | #242b29 | #e6e9e1 |
| opaque editor/reading | #161b1a | #fffdf7 |
| raised/hover neutral | #2d3531 | #f3f4ed |
| separator (decorative) | #35433d | #c9d0c4 |
| necessary control boundary | #7c8e81 | #68796c |
| text primary | #e9eeea | #25332b |
| text secondary | #a3b1a9 | #465a4d |
| text muted/placeholder | #879e91 | #536459 |
| accent/action/focus | #b7d28f | #46692e |
| selected surface | #34483d | #dce7d2 |
| on primary action | #162018 | #fffdf7 |
| resolved wiki link | #9ec9ec | #245f96 |
| unresolved/ambiguous | #ffb3aa | #9c3032 |
| warning | #ffd08a | #854c10 |
| success | #b7d28f | #486d35 |
| error | #ffb3aa | #9c3032 |

Preliminary WCAG formula contrast for dark: primary on opaque paper 14.83:1, secondary on navigator 6.48:1, accent on selection 5.90:1, resolved link on paper 9.97:1, primary action text on accent 10.07:1. Dark original muted placeholder #7f9488 failed 4.5:1 against nav (4.47:1); changed to #879e91 in mockups. Scriptorium original #69776b similarly failed (3.76:1), updated to #58665a. Thin decorative separator may be below 3:1; must not be sole identifiable control boundary. Necessary control border/focus uses distinct stronger role above. Test blended surfaces on light/dark background extrema, native forced-colors, text scaling and all disabled/selected combinations. Colors constitute an artboard-level calculation only.

Typography: platform Segoe UI Variable/Segoe UI, system-ui elsewhere; no external fetch. 12px secondary/status (not default body), 13–14px UI/control, 14–16px property editor, 16–18px article body with 1.55–1.7 line height; 24–34px article title, 18–22 heading. Reading option: locally available Georgia/serif fallback; raw Markdown code/local monospace option. Never force a display face on user manuscript. UI text scalable. Tabular numbers for dates/units. Body reading width 65–75ch; split panes independently sized. Normalized weights 400/500/600/700. No giant product headline.

Spacing: 4px grid (2px micro nudge), 4/8/12/16/20/24/32; rows 32px default; selected row uses subtle tint and icon/title emphasis. Standard toolbar 36–40, icon-only clickable 32×32 min design target, glyph 16–20; inputs 30–32 height and labels adjacent. Focus 2px visible outline with 2px offset (don't obscure with overlay). Corners 3–5px controls/rows, 6–8px flyouts/dialog, not cards within cards. Scrollbars visible on focus/hover, keyboard usable, system-compatible; selection highlight, text caret and underlined links theme-aware. Keep native file picker and OS window controls. Rulers not decorative, use units.

Layer roles (relative, not CSS implementation contract): base 0, content 10, nav/toolbar 20, transient overlay/popover 40, palette/dialog 60, critical notification 80. Shadows: none on body/docks; optional small 0 4px 12px neutral shadow on overlay only, opaque performance fallback border. Focus visible on same layer. Overlay pointer capture explicitly scoped.

## Materials

Native base behind app chrome: explore Mica on Windows 11 when Tauri pinned effect API and OS/WebView permit; system personalization and policy fallback. Docs indicate native effect requires transparent window/web content and Linux unsupported. Existing config has no transparency/effect. Keep authoritative content opaque. If safe, chrome may be lightly translucent toward native base (suggest 94–98% tint for nav, 88–96% transient; check actual blend and contrast). Do not call a flat simulated artboard screenshot Mica. Temporary menus/floating toolbar may use compositor-backed opacity, no repeated backdrop filters over maps, vector or timelines. No glass over dense text, no moving-content bounce. On Windows 10, Linux, transparency off, battery policy, forced colors or native effect failure -> same opaque palette. Performance mode: all alpha 1, no backdrop, no decorative shadow, no motion, no runtime GPU filter; shape/selection remain clear. User preferences local, not authoritative lore. Theme/system and reduced motion independent of performance toggle.

## Iconography proposal

Single 18px grid, ~1.5–1.75px stroke, rounded joins, consistent optical size. Draw original simple book/page, folded map, node/polyline, time axis, folder, plus, search, link, more, sync, settings, panel, eye, lock, undo/redo and editing tools; the mockups show an original line set, no icon font dependency. Symbols are decorative when redundant with label; accessible name is action, not shape. Brand mark not reused as navigation glyph. Active rail includes left accent line and text or tooltip; use text/accessible labels for status and destructive actions. Eye/lock toggles name current operation. Geometry selection outline + handles; uncertain span dashed/hatching + text; exact instant point + label; unlinked/ambiguous link color plus underline/status. No emoji or color-only coding in production.

Deliverable deliberately excludes final icon formats, platform packaging replacements and new font assets until approval. See [interaction spec](INTERACTION_SPEC.md) and [source audit](../../DESIGN_SOURCE_AUDIT.md).
