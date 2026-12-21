# Compact workstation · verification

21 December 2026 · Experimental branch `design/windows-native-mica` · Main unchanged

## Decision

Keep the redesign available for manual Windows acceptance. Leave the lens off by default. Preserve the existing Windows Mica implementation, its readback check and the solid fallback. No change to workspace formats, dependencies, CSP, geometry, indexes, Git operations or native window permissions.

Start in the title row. **Panels** controls the module rail, tutorials, contextual rows, historical controls, status and toolbar auto-hide. **Focus** clears surrounding tools without closing a document. **Appearance** contains the existing Mica setting, the new experimental lens and performance mode. Appearance sliders remain an alternative to dragging. A divider moves its guide during a drag and commits the new width on release.

## Evidence and scope

- [Feasibility and starting point](WORKSTATION_FEASIBILITY.md) and [source audit](../../DESIGN_SOURCE_AUDIT.md). The baseline instrumentation commit [edd85cf](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50787554462) left production source at 39b844e. The synthetic fixture was measured before production edits. The release baseline ran independently while implementation proceeded.
- [Initial implementation](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50788760499) — **FAILED**. Leptos rejected prefixed popover attributes. [Correction](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50789552526) uses typed attributes. The closed Tutorials button now shares free toolbar space on wide screens, recovering height lost by the initial Vector layout.
- [12eef55](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50790675317) added the restore hint, menu stacking adjustment and extended interaction, contrast and lens cost checks. The tests passed, but screenshot review of 4816f83 found a **FAILED** Atlas layout. Its focus tools worked while the map stayed at 200 px tall. The inspector grid retained start alignment when the layout switched to flex.
- [d15020c](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50794103815) stretches the map, reserves space for the readout and tests both dimensions on entering Focus. It also clears the navigator pressed state outside Wiki. CI uses Rust 1.100.1 with locked dependencies, Ubuntu 22.04 and Windows Server 2022. All browser results use headless Linux Chromium 161.0.8219.4.

**VERIFIED — build and automated checks.** All five final jobs passed. Both platforms completed formatting, locked core and desktop tests, Clippy for native and WASM targets, and packaging. RustSec, the independent chronology workload, CSS and release Chromium checks passed. Nine opt-in scale tests were skipped by the ordinary Linux core test invocation. The separate chronology job exercised chronology_scale. This run did not repeat every ignored stress benchmark.

[Windows x64 installer archive](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50794103815/artifacts/17436991906) contains `Loreforge_0.2.0_x64-setup.exe` (5.34 MiB). The ZIP grew from 5,552,354 to 5,578,090 bytes, about 0.46%. The [Linux amd64 archive](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50794103815/artifacts/17435944116) contains the Debian package. Neither package was installed in an interactive desktop session.

## Feature ledger

VERIFIED applies only to the stated test boundary. PARTIALLY VERIFIED identifies a measured subset. NOT VERIFIED means there is no direct execution evidence. FAILED records an observed defect.

| Area | Status | Evidence and remaining limits |
|---|---|---|
| Palette and role contrasts | VERIFIED | 122 production checks, 64 state and optical endpoint checks, 88 Mica tint checks. Minimum text 4.719 to 1, non-text 3.0099 to 1. Raw #7C6980 and #C44EB0 stay out of small body text. |
| WCAG 2.2 AA across the whole app | PARTIALLY VERIFIED | Token pairs, focus and keyboard scenarios cover a subset. User colors, forced-color devices, assistive technology, target sizes and OS scaling need a broader audit. The neutral-area target is a design constraint. Its exact percentage was not measured. |
| Responsive CSS | VERIFIED | All 20 fixture cases retained a visible stage with no horizontal page overflow. The small views may require internal scrolling. |
| Wiki, navigation and inspector | VERIFIED | Release Leptos in Chromium. Split Markdown, link targets, onboarding, writing Focus and return from a sample workspace. The footer showed the workspace path and full-path title. |
| Panel dimensions and visibility | VERIFIED | The release test changed navigator width from 222 to 224 with a key and inspector width from 264 to 284 by dragging. It checked actual width recovery, reload, tutorial, rail, context, date and status controls, toolbar auto-hide and keyboard restoration. |
| Shortcuts and input | VERIFIED | Ctrl+Shift+1 through 6, Ctrl+K focus, Escape restoration, popover dismissal and selected button interactions on Chromium. Command key and native system collisions remain outside this test. |
| Relief and motion | PARTIALLY VERIFIED | Sampled resting, hovered and pressed control styles. Reduced motion disabled the palette lens. Performance disabled the tested shadow, animation and Mica request. Menu exit, tool changes and every theme still need frame-level checks on WebView2. |
| Atlas | VERIFIED | Synthetic raster IPC. Quick tools open and dismiss. Viewport focus, pan, zoom, marker edits, recovery, links, undo, redo and distance checks passed. At 1280 × 920 the release viewport grew from 946 × 526 to 1280 × 743 in Focus. The ruler stayed in view. |
| Timeline | VERIFIED | Five ruler labels visible and distinct at 1280 × 920. 10,003 events, bounded rendering, uncertainty, zoom, exact ticks, links and undo exercised. The explanatory text below the chart can require scrolling. |
| Vector | VERIFIED | Browser with Rust vector bridge. Empty view stability, quick Nodes selection and toolbar restoration, inspector, viewport bounds, canvas focus, edits and history. No geometry changes. |
| Storage and portability | PARTIALLY VERIFIED | Rust tests and disposable browser state. No user lore, actual Tauri profile or cross-machine workspace migration tested. |
| Offline optical prototype | VERIFIED | Both modes for six contexts in the [lab](glass-prototype/README.md). Focus, typing, Escape, selection, teardown, reduced motion and performance fallback passed. |
| Bundled lens in Chromium | PARTIALLY VERIFIED | The same-origin map and SVG displacement produced a repeatable pixel difference in a controlled surface. The release palette requested the filter. Only New, Panels, palette and floating tools opt in. Native selects, context menus and notifications keep ordinary rendering outside the lab. |
| Windows composition and WebView2 optics | NOT VERIFIED | Server builds cannot verify a Windows 11 desktop. DWM appearance, transparency switching, packaged SVG loading and WebView2 displacement remain open. |
| Native interactions and performance | NOT VERIFIED | No installed application session, native cold starts, desktop idle private bytes or CPU, GPU frame costs, pen, screen reader or multi-DPI results. |

## Measurements

The [probe](verification/measure_ui.py) uses an isolated browser profile with synthetic IPC. Seven warm reloads time navigation through nonempty workspace path detection. Performance mode was toggled after those reloads. Idle CPU uses the sum of browser process CPU time over five seconds on a single-core basis. Summed RSS includes shared pages more than once. Twenty palette opens measure dispatch to the next animation frame callback. These include scheduling noise and exclude final presentation. Default and performance modes run sequentially. Different CI machines and caches limit inference from small differences.

### Release WebAssembly

| Metric | [Baseline](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50787554462/job/156729336668) | [Revised](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50794103815/job/156751461221) | Change |
|---|---:|---:|---:|
| Default warm reload, median | 60.1 ms | 75.7 ms | +15.6 ms |
| Default idle summed RSS | 493.4 MiB | 508.6 MiB | +15.2 MiB |
| Default idle CPU | 0.6% | 0.6% | 0 pp |
| Default palette p50 / p95 | 4.75 / 7.3 ms | 11.2 / 16.9 ms | +6.45 / +9.6 ms |
| Performance mode idle summed RSS | 502.1 MiB | 464.9 MiB | −37.2 MiB |
| Performance mode idle CPU | 0.4% | 0.2% | −0.2 pp |
| Performance mode palette p50 / p95 | 5.25 / 7.2 ms | 4.7 / 5.3 ms | −0.55 / −1.9 ms |
| Timeline pan p50 / p95, 20 dispatches | 16.65 / 16.8 ms | 16.7 / 16.8 ms | +0.05 / 0 ms |

Default palette timing regressed. The two earlier revised runs also measured 16.8 and 16.9 ms p95. Performance mode brought that down to 5.3 ms on the final run. The optical switch was off during these samples. Do not attribute the difference to refraction. Profile the entrance and dismissal transitions on device before enabling additional effects. Revised default reload medians varied from 63.1 to 78.5 ms across the last three builds. The earlier performance-mode RSS samples were 511.6 and 509.5 MiB. The final lower observation does not establish a durable memory saving.

The seven baseline reloads in ms were 157.6, 60.1, 53, 48.7, 64.2, 60.4 and 53.5. Revised reloads were 201.1, 79, 75.9, 74.2, 75.7, 74.5 and 69.5. The baseline release WASM payload matched the earlier 39b844e build byte for byte. The Linux installer artifact archive grew from 7,887,998 to 7,911,862 bytes (about 0.30%). This measures compressed distribution size only.

### Synthetic geometry and timing

The **independent CSS fixture** changed from 31.8 to 26.7 ms median reload, 431.4 to 455.4 MiB summed RSS, 0.6% to 0.8% idle CPU and 6.0/6.2 to 6.25/16.7 ms palette p50/p95. The latter tail rose by about 10 ms. Performance mode yielded 6.2/6.2 ms on the revised fixture. This test toggles representative markup and cannot predict release input latency.

At 1366 × 768 the same fixture reported these visible rectangles, in CSS pixels. Atlas now reserves space below the viewport for controls. In Focus the map grows from 484 to 628 px high. The wider module rail avoids a broken Timeline label. The Timeline chart sizes to its example content and gained a tighter ruler, reducing the measured rectangle.

| Stage | Baseline | Revised | Height change |
|---|---:|---:|---:|
| Wiki body | 832 × 467 | 824 × 512 | +45 |
| Atlas viewport | 1032 × 491 | 1032 × 484 | −7 |
| Vector board | 1018 × 495 | 1018 × 517 | +22 |
| Timeline chart | 1032 × 269 | 1024 × 258 | −11 |

Also exercised 1920 × 1080, 2560 × 1440, 1092 × 614 and 683 × 384. At the shortest size the visible Wiki, Atlas, Vector and Timeline heights were 135, 82, 82 and 66 px. Use Focus or collapse toolbars at this size. See [fixture evidence](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50794103815/artifacts/17433913544).

### Cost of refraction

[Chromium probe](verification/check_optics.py) with a 288 × 192 panel over diagonal stripes. Keep the 96% tint unchanged. Enabling the filter changed 2,712 of 55,296 pixels, all within the outer 15 px. The center including the control was identical. Re-enabling reproduced the first image byte for byte. Compare css-optics-on.png with css-optics-no-displacement.png in the fixture evidence above.

A separate stress probe shifts the backdrop once per frame for 60 frames per block. Across off/on/on/off blocks, Chromium used 470/510/520/410 ms CPU. The averages were 440 ms off and 515 ms on, an additional 75 ms per 60 frames, about 17%. The four p95 frame intervals ranged from 16.7 to 16.8 ms. A previous run on 12eef55 measured an extra 70 ms. These are aggregate browser CPU samples under forced repaint. The application has no corresponding animation loop. The fixed map avoids per-resize generation but stretches its edge on surfaces of different sizes.

## Rendered evidence

[Seven release screenshots](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50794103815/artifacts/17435773145) cover Wiki split view, writing Focus, default Atlas, Atlas Focus, Timeline, Vector and dark performance settings. The bridge provides synthetic articles, dates and a white raster tile for the Atlas binary-loading test. For a colored map example, see the independent CSS fixture archive above. The Actions artifacts have a retention deadline of 21 March 2027 and may require GitHub sign-in.

Reviewed all seven captures from [4816f83](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50789552526/artifacts/17434657627) visually, then inspected the final CSS Atlas capture. The local workspace disconnected during the rebuild. Final release geometry, control state and the seven-file archive were confirmed in CI logs. The last seven PNGs were not individually reopened. The final capture code waits for module motion to settle.

To reproduce, run the Loreforge desktop workflow on the tested revision. The CSS job invokes the source checks, Playwright fixture and lens comparison. The Linux desktop job builds the release bundle and runs chronology_browser_smoke.py, atlas_browser_smoke.py and vector_browser_smoke.py with LOREFORGE_SCREENSHOTS set. Look for LOREFORGE_SAMPLE, LENS COST and Atlas docked/focused in the logs.

## Native acceptance still required

Use the [Mica checklist](NATIVE_MICA_VERIFICATION.md) with a disposable workspace on Windows 11. Confirm DWM readback and the visible title, rail and navigator against the same wallpaper with Mica on and off. Repeat with Windows transparency off, contrast themes, reduced motion and performance mode. Test focus regain, resize, 100/125/150/200% scale, monitor changes and restart. Check that a failed image or unsupported effect leaves legible controls. Compare the same popup above a patterned map with and without the lens, checking text, clipping, click targets and Escape.

For each build on the same laptop, alternate defaults, effects off, Mica alone and the lens alone. Repeat launches and the same writing, mapping, dragging and palette sequence. Record process-tree private memory, idle CPU, cold launch to usable editor, frame presentation latency and GPU cost. Retain logs with OS build, WebView2 version and power settings. Keep main isolated pending acceptance.
