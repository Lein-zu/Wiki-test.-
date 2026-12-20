# Loreforge · Phase 4 independent design audit

20 December 2026 · Meridian Pastel · design/phase-1-exploration

**Release decision — native acceptance pending.** The corrected implementation compiles and packages in CI. Linux browser smoke tests pass. Native accessibility, visual inspection and paired performance comparisons remain open.

## Scope and evidence

The starting tree at [09f4841](https://github.com/Lein-zu/Wiki-test.-/tree/09f484168f6c79457dc88b662b24e2fb25b228e6) contained 185 files. All were read for byte-level comparison against their Git blob IDs, including both sample maps. Semantic review concentrated on the production shell, module transitions, workspace guards, viewport and timeline rendering, appearance, tests, backend contracts and the desktop workflow. File parity does not establish line-by-line correctness. All 19 changed and added blobs in the correction commit matched the intended local files. No other paths differed.

Review criteria came from [the brief](../../DESIGN_SPEC.md), [research](DESIGN_RESEARCH.md), [directions](DESIGN_DIRECTIONS.md), [identity](VISUAL_IDENTITY.md), [interaction specification](INTERACTION_SPEC.md), [selected sample](mockups/meridian-pastel-sample.html), [architecture](UI_ARCHITECTURE.md), [tokens](DESIGN_SYSTEM.md), [contracts](COMPONENT_CONTRACTS.md), [migration plan](IMPLEMENTATION_PLAN.md), [baseline](PERFORMANCE_BASELINE.md), [implementation](DESIGN_IMPLEMENTATION.md) and [results](PERFORMANCE_RESULTS.md). The approved pastel sample takes precedence over the earlier dark-first concept. See the [source matrix](../../DESIGN_SOURCE_AUDIT.md) and [engineering record](../../rust-app/AUDIT.md).

## Findings and changes

| Priority and finding | Correction | Evidence and residual risk |
|---|---|---|
| High · A native plan awaiting Apply could be replaced by changing maps. Recovery covers knots and cannot reconstruct that receipt. | Atlas exposes preview state to Editor.locked independently of sketch recovery. Guard the empty map choice before clearing, import, workspace changes, rail and palette. Escape cancels the preview before clearing knots. | Vector smoke checks navigation while pending, focus return, cancellation and subsequent application. Recheck historical transitions, failed Apply and restart with a disposable workspace. |
| High · Close-warning updates were issued independently. A stale clean update could supersede newer work and errors shared the transient status message. | One in-flight call resamples the latest desired state, with one retry per stable failure and an independent visible warning. | Delayed and rejected bridge responses covered in the harness. Native close before acknowledgement, failed IPC and forced process termination remain risks. Save before closing. |
| High · Palette activation depended on shell focus. Dismissal could move focus away from selected Markdown. | Cleaned-up window listener handles Ctrl/Meta+K and ignores composition, other modifiers and repeats. Background regions become inert. Restore a surviving invoker or the palette trigger, scroll selected results and announce index, label and availability. Failed article open no longer preemptively switches modules. | Browser checks cover body focus, selection and disabled routes. Verify IME, screen-reader announcements, Tab containment, closing over another flyout and platform shortcut reservation. |
| Medium · Shared button rules overwrote event styling. | Exclude timeline geometry from ordinary button and coarse-pointer sizing rules. Preserve event color, dashed uncertainty and hatching, including hover. | Added fixture and WASM checks. Inspect exact, estimated, guaranteed and overlapping spans with forced colors. Small instant targets require an equivalent event-list route. |
| Medium · Secondary text on dark selection missed 4.5:1. Disabled text also lost contrast through opacity. | Raised dark secondary from #A3B1A9 to #A6B4AC in both dark paths, removed opacity loss and added dashed disabled edges. Strengthened the Markdown field boundary. | Opaque pair rises from 4.40 to 4.55. Role parity and contrast tests pass. Translucent compositions and user-defined tag/event colors require rendering. |
| Medium · Focus exit could hide the requested panel. Two vector inspector flags disagreed. A manual reveal persisted across shrink. | Restore the requested panel, clear temporary reveals on width change, budget for 560 px Wiki or 640 px canvas, align the rail at 48 px and make 222 px a valid range value. Fullscreen uses the same inspector visibility state. | Width tests check preference alignment. Draft and resize checks added. Verify tiny layouts, scrollbars and vector fullscreen on both engines. |
| Medium · Reading mode could leave a fresh draft without a visible editor. Persistent rename controls crowded the stage. | Reset Read to Edit for a new draft, disclose rename on demand, size Split to the article body and update tutorial directions. | Smoke starts a new article from Read. Check saved-article rename, history and missing links with long slugs. |
| Medium · Modified shortcuts could change vector tools. Lost pointer capture could leave a drag active. | Filter keyboard modifiers in all three spatial views. Handle lost capture in both Atlas modes. | Vector suite checks Ctrl+V in Nodes. Validate pen, trackpad and pointer cancellation in native windows. |
| Medium · Invisible work could still resolve mentions or process map geometry and Timeline rows. | Skip mention resolution with the inspector hidden, skip hidden raster tiles, features and handles, and suppress hidden Timeline visible rows. | Source guards reviewed. Quantify reactivation and memory retention before claiming a speedup. |

## Architecture, fidelity and limits

- The changes stay in Leptos, CSS, tests and documentation. No new dependency, privilege, hosted service, persistence format, canonical file or Git behavior. Existing identifiers, Markdown and metadata, generation checks, disposable indexes, recovery and vector refitting remain in place. No test used real lore.
- The shell retains separate Snow title, Lavender Gray menu, Ivory dropdown and Antique White popover defaults. Article paper stays opaque. Serif reading and monospaced writing remain distinct. The icon master and shell share the same mark. Only the existing icon sheet received direct visual inspection here.
- Appearance remains local. Tinted chrome uses CSS over a known base. Native Mica is disabled. No justification surfaced for live blur over moving content, extra animation libraries or an experimental liquid toolbar. No native compositor behavior is asserted.
- The workspace keeps one live Wiki draft and bounded recent-article buttons. These are not a full multi-draft roving tablist. Width sliders remain the resize mechanism. A narrow article uses stacked Split instead of automatically removing manually revealed panels. The cross-module palette searches loaded data only. Menu expansion and anchored entry still fall short of full reversible geometry morphs. These gaps remain visible in the Phase 3 handoff.
- Existing module-specific inspector forms still need practical traversal checks, especially when a target is selected with Inspector collapsed. The source review cannot establish screen-reader or WCAG conformance.

## Verification ledger

| Check | Result |
|---|---|
| node docs/design/validation/check.mjs | Passed 196,656 policy cases and the model’s contrast assertions. Independent of production rendering. |
| node docs/design/verification/check_production.mjs | Passed 27 role pairs, system dark equality, eight title tints, 122 opaque contrast checks, slider defaults and logo path. Minimum text 4.553, non-text 3.643. |
| Python py_compile and Node --check | Passed for the Python verification and smoke files and four extracted JavaScript bridge/workload programs. Syntax only. |
| Pinned upstream SVG audit | Matched the stored JSON. [Icon sheet](verification/icon-size-check.png) inspected at 16, 24, 32, 48 and 64 px. |
| Cargo formatting, core and desktop tests, WASM Clippy, dependency audit, Trunk release and Debian packaging | Local commands unavailable. Cargo and Trunk were absent. No successful build or Rust test result. |
| Production CSS fixture and three release-WASM smoke scripts | Attempted. Chromium launcher exited 127 because /usr/lib/chromium/chromium was missing. Vector bridge executable also absent. No scenario or screenshot passed on that basis. |
| [GitHub Actions run 25](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50629123866) | Windows and Ubuntu desktop, CSS, chronology and RustSec all reported failure. Five empty step lists, five 404 BlobNotFound log responses, zero artifacts. Cause unknown. |

## Native acceptance still required

1. Review the generated [WASM screenshots](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50636174744/artifacts/17370548541) and [CSS fixture screenshots](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50636174744/artifacts/17370356605). Capture native desktop screenshots at each size. The local environment could not render them.
2. On Windows WebView2 and Linux WebKitGTK use empty, sample and populated disposable worlds. Check 1366 × 768, 1920 × 1080 and 2560 × 1440 at 100–200% scaling. Record Wiki edit/read/split, links and metadata, Atlas layers, vector plans and gestures, Timeline events and calendars, onboarding, workspace and conflict operations, palette and settings. Compare default, dark, reduced motion, forced colors and performance.
3. Exercise keyboard-only access, screen readers, tab order, text zoom, pointer alternatives and recovery after blocked writes. During edits, preview, Git and pending saves, test cancelling native close, then deliberately closing a disposable copy. Verify bytes, selection, history, stable links and recovery after reopening.
4. Complete the [paired measurements](PERFORMANCE_RESULTS.md). Separate native presentation from callback timing, sample idle viewers and compare cache return cost. Investigate the existing vector p95 breach and any new regression. Keep this branch out of release until those gates are resolved.

## Verification retry

[Run 27](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50636174744) tested commit 5d30348. The prior attempt exposed formatting differences and a stale sample-label assertion. Commit 794b1fa applied Rust 1.100.1 rustfmt output. Commit 5d30348 corrected the smoke assertion to check the workspace status. Production code remained unchanged between the Windows success in [run 26](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50634036626) and run 27.

- Linux desktop passed formatting, core and IPC tests, native and WASM Clippy, installer build and all three Chromium smoke suites. [Linux installer](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50636174744/artifacts/17370263725) and [rendered WASM screenshots](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50636174744/artifacts/17370548541) are available while retained by GitHub.
- CSS fixture, chronology workloads and RustSec passed in run 27. [CSS screenshots](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50636174744/artifacts/17370356605) show the synthetic fixture. The earlier Windows job passed and uploaded its NSIS installer in run 26. Run 27 Windows was still in progress at the time of this record.
- Chromium smoke uses a simulated IPC bridge and a disposable vector service. Screenshots were generated in CI. Native WebView appearance, real window close behavior and screen-reader traversal remain unverified. Native Mica remains disabled. Screenshot artifacts still need visual review on the target desktop.
- Browser chronology reported 10,003 events, 20 pans, median 16.65 ms and p95 16.8 ms. This is a callback interval in Chromium, with synthetic data. Paired native performance measurements remain outstanding.
