# Phase 3 verification artifacts

- logo-audit.json: actual, unmodified output of the upstream logo-design SVG audit (pinned revision recorded in DESIGN_SOURCE_AUDIT).
- icon-size-check.png: actual rasterized packaged ICO at different sizes, inspected on light and dark backgrounds. Not an OS taskbar screenshot.
- css-fixture.html: independent representative module layouts using the **production** stylesheet. It is not a Rust build, not a live workspace or a native app.
- check_css.py: Playwright geometry checks and screenshots. Local launch was blocked because the Chromium executable was absent. The CI design-css job uploads css-*.png and css-measurements.json upon execution.
- Existing release-WASM bridge tests in rust-app/tests capture screenshots when LOREFORGE_SCREENSHOTS is set. These exercise production Leptos markup with synthetic bridge data; not native desktop screenshots.
- Compare screenshots against docs/design/mockups/meridian-pastel-sample.html and original pinned build. No fabricated screenshot or baseline result has been included.

Reproduce locally from repository root with installed Chromium/Playwright: python docs/design/verification/check_css.py (set CHROMIUM to a custom executable if needed). Or use the design-css CI job. Inspect gutters, tab focus, scroll owners, inspector reachability, popover anchoring and contrast at the required dimensions. Capture native default and performance modes separately on Windows and Linux.
