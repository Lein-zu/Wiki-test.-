# Material verification

## Phase B · Isolated material verification

The [component gallery](PHASE_B_COMPONENTS.md) renders the actual Rust/Leptos/WASM primitives with the target roles. Raised and recessed surfaces remain opaque; the floating surface uses CSS color mixing at 96% opacity only when approved, supported and not in performance or reduced-transparency mode. No filter, canvas, new animation frame, WebGL, native API or pixel displacement is used. The dark, minimal and forced-color routes are exercised in Chromium. See [visual evidence](VISUAL_REGRESSION.md) for captures and the precise run. Native DWM, WebView compatibility, optical costs and the existing production lens remain outside this result.

## Phase A · Evidence boundary

See the [material contract](MATERIAL_SYSTEM.md), [measured baseline](PERF_METRICS.md) and [rendered comparisons](VISUAL_REGRESSION.md). The observations below this section describe earlier builds. The current branch already contains both the native path and the static displacement pass.

| Path | Evidence at the baseline | Missing evidence and failure route |
|---|---|---|
| Relief and solid modes | Release Chromium screenshots and existing source checks. The target registry has a separate mathematical test | Render all target states after implementation. Disable relief and retain outlines, markers, names and focus |
| Native Mica | Windows-only config, Tauri dispatch and DWM checks in source. `check_mica.mjs` passed. Windows setup archive verified by digest | No Windows 11 desktop run. Keep root opaque on unsupported, stale or failed requests. CSS tint alone proves nothing about DWM |
| Static displacement | Vendored JS and packaged license match the pinned source byte for byte. Local PNG matches the repository blob. CI isolated the pixel effect and exercised removal in the six-context lab | Measure actual WebView2 output, edge stretch, resources after repeated close and failures of decode or filter. Ignore unsupported optics and use solid controls |
| Live controller / WebGL | Source review and an existing DOM controller lab. No WebGL path in the application | Context recovery and CPU/GPU budgets unverified. Keep out of production |

### Acceptance on the same Windows laptop

Follow [native steps](NATIVE_MICA_VERIFICATION.md) using a disposable workspace. Record build, OS, GPU driver, WebView2 version, DPI, power state and settings. Pair Mica off and on against the same wallpaper. Observe both the returned status and visible title, rail and navigator. Confirm opaque editing surfaces. Repeat inactive and refocused, maximized and restored, resized, moved between monitors, theme switched, transparency disabled, high contrast enabled and performance toggled. Check an unsupported system separately. Verify state after returning from Settings and after restart.

With Mica fixed, compare the same small flyout over a patterned background with displacement off and on. Verify stationary text and hits, edge movement, rapid open/close, resize and dismissal. Block the asset in an isolated test and confirm the solid route. Inspect live filters, observers, pending frames and private memory after repeated cycles. The permanent SVG definition may remain. There must be no growing collection of controllers or per-session resources. Attach captures and paired cost samples before expanding the allowlist.

## Historical Lilac record

Date: 2026-12-20 (America/Bogota)
Baseline source: fc203bbac661e3cca225517017558bf8fad517e4 (completed redesign + vector fixes). Main has not been altered. Work in the separate design/meridian-lilac-materials branch.

## Scope and evidence

Source received through GitHub connector and staged for static checks in a temporary local folder. No checkout, Rust/Cargo/Trunk/rustfmt, installed Loreforge process, Chrome or Edge desktop browser executable found in the execution environment. The WebView2 runtime directory exists, but that is not proof of a working application build or usable effect. Direct git ls-remote failed resolving github.com. No native executable was started, no real-world workspace was opened, no screenshots were produced. No claims of native interaction, Windows refraction, Mica, performance improvement or release readiness.

### Executed checks

| Check | Classification | Result |
|---|---|---|
| node docs/design/validation/check.mjs | VERIFIED (historical policy model) | Exit 0. 196,656 independent layout cases, historical palette arithmetic. Not actual DOM measurements. |
| node docs/design/verification/check_production.mjs | VERIFIED (source/opaque contrast) | Exit 0. 27 light/dark roles, system-dark parity, 122 opaque contrast checks. Minimum text 4.719:1; minimum checked non-text 3.474:1. Eight title tints and width steps pass. Not an accessibility certification. |
| node docs/design/verification/check_lilac.mjs | VERIFIED (source contract) | Exit 0. Exact palette, derived tokens, toolbar persistence/restoration hooks, isolated refraction, unchanged CSP/Mica defaults. |
| Node module syntax check for prototype and exact upstream engine | VERIFIED (syntax only) | Exit 0 for both. |
| Supplementary role and source checks | VERIFIED (static only) | 106 opaque role pairs including selection control edges; minimum text 4.719:1, non-text 3.010:1. Twelve assertions on final source, including exact vendored engine/license, four shortcuts, path/title removal, and preserved preview controls, passed. |
| Cargo format, WASM/native compile, tests and installer | NOT VERIFIED | Missing local toolchain. Existing desktop workflow retained; new source checks added. |
| Chromium synthetic CSS fixture and WASM regression tests | NOT VERIFIED | Browser executables/toolchain unavailable locally. Fixture updated to cover collapsed toolbar viewport height and status path; atlas smoke checks collapsing and shortcut restoration. |
| Rendered application native interaction, screenshots, accessibility | NOT VERIFIED | Actual desktop application not executable here. |
| Windows Mica and WebView2 refraction | NOT VERIFIED | No native test or production activation. |

Static token calculations are for opaque role colors; blended backdrop and custom event/tag colors require additional checks. Dynamic hover/pressed and keyboard states have source coverage only; not a full WCAG 2.2 AA audit.

## Feature ledger

| Requested feature | Classification | Implementation / limitation |
|---|---|---|
| Exact lavender material palette and derived state/semantic tokens | VERIFIED (source and contrast) | Shared CSS roles, 27 role table updated. Raw colors retained as brand tokens; darker foreground/action role. Optional warmer variant is a reference, not separate selectable theme. |
| Neumorphic buttons, inputs, tool wells, selected/disabled/focus | PARTIALLY VERIFIED | CSS implementation; no rendered interaction or perceived-depth test. Performance/forced-colors flatten shadows. |
| Wiki paper, Atlas instrument glyphs and ruler, Timeline actual tick engravings, Vector tool well, Workspace folder icon | PARTIALLY VERIFIED | Source-level implementation with existing functionality preserved; actual rendered evidence missing. No uncalibrated north compass or decorative overlay on maps. |
| Left/right/inspector sizing and visibility | PARTIALLY VERIFIED | Retained existing persisted width sliders and adaptive fit logic, focus suppression, new shortcuts. Direct drag resizing and per-module dimensions are not implemented here. |
| Top toolbar, map chooser, timeline filter, tab strip and ordinary vector tool-well retract | PARTIALLY VERIFIED | Persistent shared toggle; title restore and Ctrl/Meta+Shift+1. Save, active preview/apply/cancel and warning controls remain. Focus remains transient. Individual bar toggles and auto-hide not shipped. |
| Workspace directory in bottom status | PARTIALLY VERIFIED | Truncated with tooltip; source and smoke assertion. No rendered check. |
| Full-canvas Atlas/Vector and Wiki distraction-free | PARTIALLY VERIFIED | Existing focus plus reduced chrome budget; native vector fullscreen retained. Not all nonessential controls independently collapsible; no full-canvas native measurement. |
| Contextual floating toolbar, complete morph, close/collapse/module transitions | NOT VERIFIED / not implemented | Existing anchored flyout entry and palette animations remain; short color/press feedback added. Animated layout collapse intentionally avoided pending responsiveness testing. |
| Liquid Glass popover/menu/dropdown/palette/floating control/notification prototype | PARTIALLY VERIFIED | One isolated synthetic harness with exact vendored engine, opaque fallbacks and teardown, not production integration. No rendered pixels or WebView2 test. |
| Genuine native Mica | NOT VERIFIED / deferred | Tauri configuration and native host remain opaque. Requires disposable Windows-native composition experiment. No CSS blur is called Mica. |
| Performance mode / reduced-motion preferences | PARTIALLY VERIFIED | Static source checks: no decorative shadows/transitions in performance; no refraction in production; opt-in existing tinted chrome disabled. Actual rendering and measured CPU/GPU overhead missing. |
| Offline architecture and data compatibility | PARTIALLY VERIFIED | No core geometry, backend, dependencies, schema, IPC, canonical data, CSP or window config edits. UI-only preference appended compatibly. Regression builds still needed. |

## Performance comparison
No equivalent pre/post native benchmark was possible. Do not compare the historic core-service/vector/Chromium measurements in PERFORMANCE_BASELINE.md/PERFORMANCE_RESULTS.md to this static check.

| Metric | Baseline | Material update |
|---|---|---|
| Native startup (cold/warm), total process idle RSS and CPU/GPU | Not measured here | Not measured |
| Pan/zoom/draw/frame and search responsiveness | Not measured here | Not measured |
| Transient refraction overhead | No production effect | No production effect; isolated experiment not measured |
| Workbench geometry | Source CSS viewport budget 272 px | Source budget 272 px, 165 px with tools collapsed (not measured) |
| Native window composition | Opaque | Opaque; Mica deferred |

Follow PERFORMANCE_BASELINE.md with the identical executable profile, sample world, screen scale, Windows power state, and disposable copy on both revisions. Include process tree memory (not just Loreforge.exe), CPU/GPU, p50/p95 frame/input latency and cold/warm startup; capture screenshots of all modules at 1366×768, 1920×1080 and 2560×1440. Inspect actual Windows focus, status path, keyboard retraction, width restore, hidden pointer overlays, mutation during draft/preview, native contrast and reduced motion. Verify the standalone prototype first in browser and then in a dedicated Tauri/WebView2 test harness; only afterward consider production adoption.

## Release decision
Not release-certified. Preserve branch isolation until current CI and direct native acceptance succeed.

## First implementation CI observation
Commit [1b8f171](https://github.com/Lein-zu/Wiki-test.-/commit/1b8f171fcbf539348496a49bceca6dd1b71c272c) triggered [run 50707452240](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50707452240). The remote tree readback matched all 22 intended blob SHAs; no unrelated blob changed or disappeared. The CSS job completed successfully; job logs show 196,656 policy cases, 122 role contrast checks, and 20 synthetic viewport/module geometry checks including the collapse and performance assertions. [Synthetic screenshot archive](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50707452240/artifacts/17398498127) was uploaded (941,248 bytes). Download reference obtained, but local download failed host resolution: rendered pixels were not directly inspected. This is synthetic Chromium evidence, not WebView2/native evidence. RustSec and chronology workloads completed successfully. At the report update, both desktop jobs had passed rustfmt; Linux had passed core integration tests; compile, installer and WASM smoke were still running. Refer to the run for their eventual results.

Follow-up pass preserves scrollability of the status bar so long recovery/close-warning messages are not clipped by the truncated workspace path. Appearance opened from the palette with collapsed tools restores its trigger focus after rendering. Smoke now checks that both visibility states actually reach localStorage. These follow-up changes require their own CI run; first-run results are not attributed to the follow-up.

## Follow-up CI observation
Code revision [cb4c41c](https://github.com/Lein-zu/Wiki-test.-/commit/cb4c41c84bd75f8f2db1196ee070a4881dab9441); [run 50707753278](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50707753278). Final code tree readback verified all intended blobs, with zero unexpected changes. The synthetic CSS job, RustSec audit and chronology workload jobs completed successfully on this revision; both Windows and Linux desktop jobs completed formatting and the core wiki/atlas/chronology/Git integration tests. Native/WASM lint and packaging were still in progress during this observation. The CSS fixture produced a second [synthetic screenshot artifact](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50707753278/artifacts/17399391080), 941,351 bytes. Native visual inspection and paired metrics remain unverified. This note is documentation-only; use the linked code revision and CI run, not the documentation commit, for evidence.


## Native Mica follow-up (separate branch)
The historical Mica deferral above applies only to Meridian Lilac's original commit. On the approved isolated `design/windows-native-mica` branch, the genuine Tauri native effect and conservative Win32 readback gate are implemented; native rendering remains NOT VERIFIED. See the dedicated [native verification record](NATIVE_MICA_VERIFICATION.md) for scope, actual tests and release gate. No earlier CSS or desktop build result is attributed to the new native code.
