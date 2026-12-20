# Meridian verification artifacts

- logo-audit.json: actual, unmodified output of the upstream logo-design SVG audit (pinned revision recorded in DESIGN_SOURCE_AUDIT).
- icon-size-check.png: actual rasterized packaged ICO at different sizes, inspected on light and dark backgrounds. Not an OS taskbar screenshot.
- css-fixture.html: independent representative module layouts using the **production** stylesheet. It is not a Rust build, not a live workspace or a native app.
- check_css.py: Playwright geometry checks and screenshots. Local launch was blocked because the Chromium executable was absent. The CI design-css job uploads css-*.png and css-measurements.json upon execution.
- Existing release-WASM bridge tests in rust-app/tests capture screenshots when LOREFORGE_SCREENSHOTS is set. These exercise production Leptos markup with synthetic bridge data; not native desktop screenshots.
- Compare screenshots against docs/design/mockups/meridian-pastel-sample.html and original pinned build. No fabricated screenshot or baseline result has been included.

Reproduce locally from repository root with installed Chromium/Playwright: python docs/design/verification/check_css.py (set CHROMIUM to a custom executable if needed). Or use the design-css CI job. Inspect gutters, tab focus, scroll owners, inspector reachability, popover anchoring and contrast at the required dimensions. Capture native default and performance modes separately on Windows and Linux.

## Phase 4

Run `node docs/design/verification/check_production.mjs` from the repository root. It reads the production CSS, Rust appearance settings, SVG, identity path and approved token table. The independent layout model remains a separate check. Neither supplies rendered or native evidence.

The CSS fixture now checks uncertainty styling. The release-WASM tests add guard delays and errors, keyboard focus, draft retention, viewport changes, dark performance appearance, Timeline styling and vector plan protection. The new screenshot target is wasm-dark-performance.png. Existing screenshots are only emitted after their test steps run. Check the [audit](../FINAL_DESIGN_AUDIT.md) for execution status.
