# Meridian Lilac design system

This table describes the shipped experimental CSS at `3cb32ea` and feeds `verification/check_production.mjs`. The [Phase A token contract](DESIGN_TOKENS.md) sets its next values. Migrate this table, the existing variables and their assertions together when the live theme is adopted.

Approved [surface study](mockups/meridian-pastel-sample.html), [identity](VISUAL_IDENTITY.md) and [interaction rules](INTERACTION_SPEC.md). Phase 2 specifies shared roles for ordinary CSS and Leptos. The original dark study supplies the dark companion. Use Pastel light on first use, offer System and Dark in Appearance. In System follow prefers-color-scheme live, defaulting to light when unavailable. This first-use choice is a design recommendation.

## Tokens

Use each name below prefixed with `--lf-` under one shell root including overlays. Set data-theme, data-material, data-motion and data-performance on that root. Module styles consume roles and never recolor stored map styles, tags or event data. These are opaque sRGB fallbacks.

| Role | Pastel | Dark | Scope |
|---|---|---|---|
| base | #F2EBF3 | #211C24 | window underlay |
| title | #FFFAFA | #2B2430 | caption tint where supported |
| menu | #F2EBF3 | #2B2430 | menu bar |
| rail | #F2EBF3 | #211C24 | activity bar |
| rail-ink | #38293B | #F2EBF3 | rail symbols |
| navigator | #F2EBF3 | #2B2430 | tree |
| inspector | #F2EBF3 | #2B2430 | properties |
| paper | #FFFBFC | #241E28 | article, code, fields, text dialog body |
| tab-idle | #F0E5F0 | #302635 | inactive strip |
| toolbar | #F2EBF3 | #2B2430 | contextual tools |
| dropdown | #F7EFF7 | #382D3C | menus, completion, floating tools |
| context | #F5ECF2 | #382D3C | row actions and contextual menus |
| popover | #F7EFF7 | #3A2F40 | New, palette shell and temporary panel |
| selection | #E9D9E8 | #44334A | active tree row, checked state, selected result |
| status | #F2EBF3 | #2B2430 | footer |
| ink | #38293B | #F2EBF3 | primary |
| prose | #38293B | #F2EBF3 | long-form reading |
| secondary | #6C596F | #C6B4CA | supporting text |
| rule | #D5C8D8 | #534458 | decorative dividers |
| control | #8D778F | #A58CA9 | essential edges and resize affordance |
| accent | #973681 | #EE82C3 | actions and active tab marker |
| on-accent | #FFFFFF | #38293B | filled controls |
| focus | #793AAB | #D7A0F3 | focus on content |
| link | #315B99 | #9FC5FF | resolved underlined article link |
| danger | #922D46 | #FFBBC9 | errors, unresolved links with label |
| warning | #77470F | #FFD09B | recoverable or uncertain with explanation |
| success | #35604A | #B9DDC4 | acknowledged success with text |

Meridian Lilac supersedes the former Pastel role values. The requested brand colors are retained as `--lf-brand-primary` (#C44EB0), `--lf-brand-highlight` (#EE82C3), `--lf-brand-secondary` (#8B54C9), and `--lf-brand-secondary-text` (#7C6980). Use #973681 for filled actions and #6C596F for smaller supporting text, rather than failing the 4.5:1 text threshold. The white and mauve shadows are decorative only; #8D778F identifies actual control edges. Dark and System-dark share a violet-neutral counterpart. The legacy title preset remains an explicit override.

Active tab uses title and an accent line. Tooltips use ink with paper foreground. Quiet hover uses a subtle selection tint, press adds a control edge. Selection also uses a check, bold label or geometric marker. Disabled actions retain readable text and expose a reason. Status and notifications pair severity with text. Only subtle dividers may use rule. The prototype border #A5B4A9 on white gives 2.16:1, so use control for field recognition. The eight light title choices are White #FFFFFF, Pale Gold #FFF4CE, Snow #FFFAFA, Antique White #FAEBD7, Ivory #FCF5E5, Seashell #FFF5EE, Lavender Gray #F6F1F4 and Sage #F1F9EC. Store a named preset separately from theme. Changing title does not recolor other surfaces. Dark uses its own title.

### Metrics and hierarchy

| Token family | Values in CSS pixels at default text scale |
|---|---|
| space-1 through space-8 | 4, 8, 12, 16, 20, 24, 28, 32. Optical correction 2 |
| radius-control, radius-flyout, radius-dialog | 4, 7, 8 |
| glyph-sm, glyph, glyph-rail, mark | 16, 18, 20, 20. Preserve cut folio mark and 32-unit viewBox |
| hit-compact, hit-normal, hit-rail, row | 28, 32, 36, 32. Grow to fit text. Expand on coarse pointers |
| title-h, menu-h, tabs-h, tools-h, status-h | 34, 40, 36, 39, 27 minimums, inclusive of borders |
| rail-w, resize-hit, resize-line | 48, 8, 1. Hit area lives inside panel padding |
| focus-ring, focus-offset | 2, 2. Use rail-ink on rail, two-tone outline over arbitrary canvas fills |
| shadow-flyout, shadow-dialog | 0 6px 18px #263C3026, 0 12px 32px #263C3033. Docks have no shadow |
| layer-work, layer-dock, layer-floating, layer-menu, layer-modal, layer-alert | 0, 10, 20, 40, 60, 80 within one stacking context. Native dialog top layer hosts its own menus and alerts |

Use Segoe UI Variable, Segoe UI, system-ui, sans-serif for controls. Local Georgia, serif for reading and ui-monospace, monospace for source and coordinates. Use rem with a 16 px reference. Status 12/16, UI 13/18 or 14/20, field text 14/20, article 17/28, headings 22/28 and 34/41. Weights 400, 600, 700. Prefer 68ch prose, let tables and diagrams use the full pane and scroll locally. No downloaded fonts. Test logo at 16, 20, 32 and 64 on both themes before packaging. Keep controls labeled when zoom forces overflow.

## Panel algorithm

Use measured WebView inner width W. Native caption is outside the client. Only charge title-h where the client renders the title row. Never add a second caption. The conservative sample budget charges all five rows (176 px). Measure actual chrome including wrapped controls, safe insets, banners and scrollbars. Center height is remaining block size. Use grid auto rows with one minmax(0,1fr) work row, min-inline-size and min-block-size zero along the chain. One scroll owner per navigator, inspector and article pane. One horizontal time scroller coordinates ruler and lanes. Keep the last action reachable when the inspector scrolls. At low heights move low-frequency items to a named overflow and keep Save, Finish, Cancel and conflict access.

1. Use saved widths if present. Initial nav/inspector are 222/264 below 1600, 256/304 from 1600, 288/320 from 2200. Clamp to 180–340 and 240–360. Retain preferred values separately from the fit result. Collapse the rail into a named module menu below 480 or in focus mode.
2. Reserve 560 for Wiki single or 640 for Atlas, Vector and Chronology. Explicit split needs 808 including an 8 px internal separator and two 400 px minimums. If unavailable show the focused half with a selector and restore split when sufficient. Clamp saved split ratio to available pane widths, default half. Save the ratio as integer thousandths.
3. Collapse inspector first below 1080 or if both requested widths would violate the reserve. Collapse nav below 800 or if still necessary. Focus suppresses both. At extreme widths use the full remainder and reflow, with access to every command. The interactive resizer maximum also accounts for the opposite open dock and center floor. Do not collapse its neighbor in mid-drag. Window resize can temporarily collapse either.
4. One temporary panel at a time. Give it a close button, maximum width W minus 32, and a full-width modal sheet if the minimum no longer fits. Put focus inside and restore it on dismissal. Re-evaluate when text scale changes. Focus mode preserves requested layout. Do not persist adaptive closures.

The [Rust policy](validation/meridian.rs) resolves whole CSS pixels. Use the same rules on fractional widths after rounding down, leaving fractional remainder to the center grid track. [Baseline](PERFORMANCE_BASELINE.md) separates available space from visible content.

## Material resolution

Opaque paper is mandatory for Markdown, articles, tables, text dialogs, geometry and tracks. Allowed tint opacity is 96% for stationary navigation, 94% for menus and 96% for flyouts on known static surfaces. Use 100% on moving or unknown backgrounds until composite contrast is verified. The sample's 65% navigation and 75% menu simulation are too backdrop-dependent to guarantee label contrast. Omit continuous backdrop-filter. Floating tools and temporary inspectors use a solid fill while the underlying camera or timeline can move.

Resolve in order. Forced colors uses system Canvas, CanvasText, ButtonText, Highlight, HighlightText and visible native focus. Performance or transparency-off selects opaque fills, disables native effects, blur and shadows. Reduced motion independently removes transitions. If supported and tested, Windows 11 may request a Mica base under the tinted chrome. Otherwise keep every surface opaque. OS high contrast, deactivation, power saving, transparency settings and compositor support can override Mica. Linux WebKitGTK uses opaque fallback. Leave other platforms opaque pending native tests.

The checked-in Tauri config lacks transparent and windowEffects. In an isolated Windows build, retain native decorations, enable a transparent host at creation, verify WebView2 background alpha and CSS root composition, and request Effect::Mica via EffectsBuilder and Window::set_effects from Rust. A successful return reports dispatch only. The pinned implementation ignores the inner effect result. Record requested, unsupported or fallback separately and verify pixels on real hardware. To turn off, cover with opaque fills first, request clearing effects with None and check compositor cost. If transparent-host overhead persists, use an opaque launch setting on next startup and explain restart. Do not recreate a dirty window. Keep caption buttons native. If the OS cannot tint the caption, apply the chosen title color to the workspace identity area and explain the limitation in Appearance.

Sources include [Tauri configuration](https://v2.tauri.app/reference/config/#windoweffects), [pinned window implementation](https://github.com/tauri-apps/tauri/blob/tauri-v2.13.1/crates/tauri/src/window/mod.rs), [Windows effects](https://github.com/tauri-apps/tauri/blob/tauri-v2.13.1/crates/tauri/src/vibrancy/windows.rs) and [Microsoft Mica fallback conditions](https://learn.microsoft.com/en-us/windows/apps/design/style/mica).

## Motion tokens

Enter cubic-bezier(.16,1,.3,1), exit cubic-bezier(.2,0,.4,1), morph cubic-bezier(.4,0,.2,1). Hover 90 ms, menu 150/120 ms open/close, disclosure 170 ms with up to 40 ms total stagger across three small rows, New 220 ms, palette 160 ms, project/settings 240 ms. Use a shell transform and opacity only. Measure anchor once, grow a background from the trigger bounds and keep text unscaled. Popover origin follows its clamped edge. Input and keyboard actions work synchronously. Shortcuts used repeatedly, drag, drawing, typing, scrub and ordinary navigation have zero delay. No gooey filter. Reduced or performance mode sets durations and delays to zero. Track current target and revision, reverse from actual intermediate state, disable hit testing on dismissal and ignore stale completion. Never gate state, focus return or cleanup exclusively on transitionend.
