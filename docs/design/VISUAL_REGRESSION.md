# Visual verification · Phase B gallery and Phase A baseline

## Phase B · Actual component gallery

[Successful gallery CI](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50850945486) tested commit `3e383ce`. [Artifact 17459684589](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50850945486/artifacts/17459684589) contains compiled WASM, its loopback-served site and the captures below. The downloaded ZIP SHA-256 matched GitHub's digest. [CI record](phase-b/ci-record.json) lists the exact revision, checks, evidence digests and build sizes.

| Capture | Rendered observation |
|---|---|
| [Light](phase-b/evidence/light.png) and [dark](phase-b/evidence/dark.png) | Distinct opaque paper and recessed fields, lifted actions, neutral destructive labels, pink-purple accent, distinct selected marker and visible disabled boundary. Dark colors now settle atomically. |
| [Hover](phase-b/evidence/hover.png) and [press](phase-b/evidence/pressed.png) | Momentary press is recessed and returns on release independently of persistent mode selection. |
| [Busy](phase-b/evidence/loading.png) and [invalid + focus](phase-b/evidence/invalid-focused.png) | Pending footprint and name are retained; visible disabled state and error border remain separate from keyboard focus. |
| [Floating tint](phase-b/evidence/tinted.png) | Bounded translucent contextual panel over a patterned sample; text remains stationary. No refraction. |
| [Minimal effects](phase-b/evidence/minimal.png) and [forced colors](phase-b/evidence/forced-colors.png) | Solid floating surface, no relief, labels and markers retained. System-colored host and native controls in forced-color emulation. |

The earlier passing browser run 50849448828 exposed a visual defect in the immediate dark-mode capture: interpolated foreground and background temporarily converged. Commit `3e383ce` removed semantic-color interpolation, corrected the valid-slug feedback color and explicitly resolved the forced-color host. The new dark and forced-color screenshots were inspected after the regression assertions passed. This is a correction to component presentation, not a workspace redesign.

The [geometry record](phase-b/evidence/geometry.json) has no horizontal overflow and no visible enabled button below 24 × 24 CSS px at 1366×768, 1920×1080, 1280×720, 683×384 and 320×600 CSS viewports. Full-page captures intentionally include scrollable content (1280×1038 or 1366×1038); the viewport was not increased to hide overflow. These are release-WASM browser screenshots, not genuine desktop captures and not a reference for the final workspace layout.

## Phase A · Production baseline

These are unchanged [CI captures](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50794103815) from `d15020c`, the production tree at Phase A entry. The [job records](phase-a/ci-samples.json) identify artifacts 17435773145 and 17433913544. All seven release screenshots were reopened for this review. They show Linux Chromium with the release Leptos UI and test data. Vector uses the Rust test bridge. None shows Windows composition or the target design.

| Capture | Finding and comparison point |
|---|---|
| [Wiki split](phase-a/evidence/wasm-wiki.png) | The current tab, active article and Split choice each have a different emphasis. Preserve distinct draft and bulk selection, readable paper and the dashed missing link |
| [Writing Focus](phase-a/evidence/wasm-writing-focus.png) | The editor expands vertically and retains Save and Exit focus. Keep this usable even when both sides are hidden |
| [Atlas](phase-a/evidence/wasm-atlas.png) and [Focus](phase-a/evidence/wasm-atlas-focus.png) | Five rows precede the map in normal mode. The fixture returns a white test tile. The map grows from about 946 × 526 to 1280 × 743 in Focus. Keep scale and tools reachable |
| [Vector](phase-a/evidence/wasm-vector.png) | At 1120 × 760 the stage begins around y = 287. Fifteen mode buttons compete visually with setup controls. Select has a square marker and the active inspector has two entry points. Group tools without losing Nodes, undo or precision |
| [Timeline](phase-a/evidence/wasm-chronology.png) | The ruler, simultaneous events and dashed uncertainty remain distinct. Dense filters wrap above the chart, and explanatory text is partly below the visible area. Check the scroll path |
| [Dark appearance](phase-a/evidence/wasm-dark-performance.png) | Performance disables native and optical options. Preserve the explanatory labels and accessible width sliders in a flat presentation |

### Independent HTML fixture

[New menu](phase-a/evidence/css-new-panel.png) and [performance palette](phase-a/evidence/css-palette-performance.png) use production CSS with representative markup. They demonstrate placement and solid fallback only. The [fixed lens](phase-a/evidence/css-optics-on.png) and [control image](phase-a/evidence/css-optics-no-displacement.png) differ at 2,712 of 55,296 pixels with the tint held constant. The saved images reproduce that count. No device compatibility inference follows.

[Measured visible rectangles](phase-a/evidence/css-measurements.json) in CSS pixels, in module order 0–3. All 20 observations had positive visible dimensions and no horizontal page overflow.

| Viewport | Wiki body | Atlas | Vector | Timeline |
|---|---|---|---|---|
| 1366 × 768 | 824 × 512 | 1032 × 484 | 1018 × 517 | 1024 × 258 |
| 1920 × 1080 | 1378 × 857 | 1586 × 796 | 1572 × 829 | 1578 × 258 |
| 2560 × 1440 | 2018 × 1217 | 2226 × 1156 | 2212 × 1189 | 2218 × 258 |
| 1092 × 614 | 550 × 358 | 758 × 330 | 744 × 363 | 750 × 258 |
| 683 × 384 | 627 × 135 | 619 × 82 | 607 × 82 | 611 × 66 |

### Future comparisons

Keep these baseline files immutable. Store new captures by commit, environment, module, size, DPI, mode and state. Reuse `verification/check_css.py` for the fixture and `LOREFORGE_SCREENSHOTS` with the three `rust-app/tests/*_browser_smoke.py` suites for the release build. Use equivalent data and wait for UI settlement. Record in-motion frames separately. Flag lost content, masked focus, overflow, clipped handles, changed pointer targets and inaccessible exits even when the image difference is small.

The 1280 × 920 capture does not cover 1280 × 720. Add the latter, 1366 × 768 and 1920 × 1080 on the actual application, plus 100/125/150/200% DPI. Capture workspace chooser, calendar edit, floating inspectors, empty views, active presses versus selection, New and palette in the real UI, forced colors and native Mica pairs. Recheck short-height scrolling with keyboard only. Leave Windows acceptance open until [native verification](MATERIAL_VERIFICATION.md).

## Phase C · Production adoption

[Phase C workbench](PHASE_C_WORKBENCH.md) uses the same release-WASM bridge tests as the baseline and adds separate inspection of workspace, settings, onboarding, calendar conversion, menus, empty Vector and responsive editing. The first real release capture revealed two issues beyond the source checks: the closed Atlas settings and layers consumed two rows, and immediate menu-close/open screenshots could contain an outgoing or incoming animation rather than the final surface. The layout fix puts both collapsed sections on one strip, hides the redundant Map tools trigger outside Focus, aligns article rows with the bulk-selection column, and takes settled screenshots. These changes leave existing motion ownership and optical enablement intact.

[Independent CSS comparison](phase-c/evidence/css-measurements.json) (20 observations at the same viewports, all with positive visible dimensions and no horizontal page overflow):

| Viewport 1366 × 768 | Phase A | Phase C |
|---|---:|---:|
| Wiki body | 824 × 512 | 824 × 550 |
| Atlas | 1032 × 484 | 1032 × 511 |
| Vector | 1018 × 517 | 1018 × 519 |
| Timeline | 1024 × 258 | 1024 × 259 |

These rectangles use representative fixture markup and do not claim the same sizes for production. Real edit modes, map aspect, open forms and active tutorial state affect actual workspace area. Windows frame, compositor, DPI and device screenshots are unverified.
