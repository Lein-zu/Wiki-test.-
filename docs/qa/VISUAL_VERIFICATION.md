# Loreforge · Phase 06B visual verification

**25 December 2026 · experimental branch `design/prototype-sage`**

**Disposition: partial visual fidelity; desktop acceptance withheld.** All eight implemented modules and the shared web-rendered shell were compared visually at three normal viewport sizes and in concentration mode. Native Windows 11 composition, dynamic interaction states and full accessibility qualification remain open.

| Item | Pinned reference |
|---|---|
| Approved design | [Master guide v2.0](https://docs.google.com/document/d/10nQac7ql4smlaP_EVzp34Ugh9ftJij84ec6vNV-xsmg/edit), [Sage HTML/CSS prototype](../../design/prototype/index.html) and its module scripts |
| Audited branch at entry | [f659461db18aeb3491dfa9206ba129d8335aa68d](https://github.com/Lein-zu/Wiki-test.-/commit/f659461db18aeb3491dfa9206ba129d8335aa68d) |
| Rendered application source | [a0eada708b80b14fc5a0c88c378c30561f170006](https://github.com/Lein-zu/Wiki-test.-/commit/a0eada708b80b14fc5a0c88c378c30561f170006) |
| Isolated presentation correction | [06c12336e12184c840e7c0e46efe98c82fcf7126](https://github.com/Lein-zu/Wiki-test.-/commit/06c12336e12184c840e7c0e46efe98c82fcf7126) — LF06-007, weekday contrast |
| Phase 06A baseline | [Technical audit](TECHNICAL_AUDIT.md), [risks](ARCHITECTURAL_RISKS.md), [test plan](TEST_PLAN.md) |
| Earlier design work | [Phase 03 contracts](../../design/phase03/CONTRACTS.md), [Phase 04 verification](../../design/phase04/VERIFICATION.md); Phase 05 material implementation and verification reports available in the preceding work workspace |
| Evidence | [Screenshot catalogue](screenshots/README.md), [pixel metrics and raw image hashes](screenshots/metrics.json), [regression register](VISUAL_REGRESSIONS.md) |

## Method and limits

The master guide establishes the sage/lavender/ivory material hierarchy, upper-left light, tactile recessed/raised controls, per-module instruments, minimum text contrast, retractable panels and restricted native/glass effects. The selected repository prototype is the visual authority. The earlier design lab and other explored branches do not replace it.

This review **inspected actual rendered pixels**: the archived 33 reference/production/difference triplets from the [successful matching-release presentation run](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899049/artifacts/17824655329). The release app is the compiled Rust/Leptos WASM client, not a mock HTML reconstruction. The comparison source `design/phase04/compare.py` drives the two pages in Playwright against isolated loopback hosts. It waits for fonts and animation settlement (300 ms), moves the pointer away and hides the caret. The same viewport and device scale are used. The archive SHA-256 was verified against GitHub metadata. Recursive Git trees of the render commit and 06A entry commit differ only in the five audit Markdown files; their application, fixture, and prototype blobs agree. This made direct inspection of archived rendered evidence appropriate without repeating the full 33-state test suite.

All eight ordinary 1440×900 pairs, the eight 1120×760 and eight 900×640 pairs, eight concentration pairs and the Wiki Commands pair were reviewed in side-by-side views; material and Windows artifacts were also examined. The committed contact pairs are reduced review derivatives of the actual PNGs. Original unscaled PNG triplets remain in the pinned release artifact. The artifact uses hosted Linux Chromium, CSS pixel dimensions and scale 1. Font rasterization and native controls at different scale or OS are outside that matrix.

Content matching has limits. The harness translates the approved fictional Sere Basin article and map records, event titles/calendar, and four vector territories plus river into the actual service response types. The vector fixture uses a disposable native Rust bridge for creation and editing, instead of fake shape graphics. Other IPC replies are synthetic. Wiki metadata and quote attribution, Atlas marker symbols and camera fit, Vector tool/grid state, chronology selected time and category configuration, calendar event placement, actual available workspace records and enabled actions are not all identical. The same semantic scene and outer viewport therefore do not guarantee an identical active selection or authored representation. No user workspace or private lore was used.

The local Linux environment had Playwright libraries and Python/Pillow but no runnable Chromium executable, Rust compiler, real Tauri window, Windows compositor, Windows 11 or assistive technologies. The attached prior CI release screenshots provide evidence for the pinned source only. The automatic source-change workflow supplied a fresh post-correction matrix; see the rendered retest below. No fabricated screenshots or visual acceptance from CSS inspection alone.

## Measured comparison

Each of the 99 archived PNGs was decoded; dimensions, raw diff and exact changed-pixel counts were independently recomputed and matched the archived report. A pixel is changed if any RGB channel differs by one or more byte levels. The additional threshold (>32 in any channel) helps separate strong differences from small tint/raster changes. Neither percentage is a design score, a WCAG contrast measurement or a pass/fail threshold. Full-viewport percentages are affected by artwork, content and state mismatch.

| Module | 1440×900 any | 1440 >32 | 1120×760 any | 900×640 any | 1440 concentration any | Visual disposition |
|---|---:|---:|---:|---:|---:|---|
| Wiki | 13.64% | 5.96% | 17.56% | 8.79% | 6.25% | Paper and shell close; side panels differ |
| Atlas | 48.01% | 13.60% | 46.05% | 53.08% | 60.49% | Major map framing and inspector divergence |
| Vector | 39.61% | 12.31% | 39.68% | 43.35% | 44.39% | Major canvas tooling/overlay divergence |
| Timeline | 22.94% | 9.31% | 27.68% | 23.52% | 17.41% | Event readability and hierarchy differ |
| Calendars | 20.14% | 5.50% | 21.00% | 19.78% | 14.66% | Calendar controls consume sheet space |
| Workspace | 10.39% | 2.46% | 15.94% | 13.10% | 7.50% | Close material; record-dependent differences |
| Settings | 6.69% | 1.51% | 10.62% | 1.52% | 1.04% | Close; preview/details reduced |
| Onboarding | 2.24% | 1.07% | 3.41% | 1.76% | 1.15% | Close for rendered first step |

Wiki Commands: 12.19% changed, 4.57% above 32. In all **33/33** states the archived ten measured boxes (title, menu, module bar, workbench, two side panes, main, status, first toolbar and stage) matched exactly, including comparable absent boxes. The normal 1440×900 shell has 32 px title, 33 px menu, 46 px module bar, 226 px explorer, 266 px inspector and 24 px status. The reported page-error list was empty. These are outer-shell measurements, not internal-content parity. No pass is inferred from the CI status or bounding boxes; LF06-010 remains open.

## Perceptual inspection

The linked images are reference on left and production on right, rendered before LF06-007's correction. Compare in conjunction with [VISUAL_REGRESSIONS](VISUAL_REGRESSIONS.md) to distinguish true presentation departures from unmatched data or simulated controls.

### Desktop shell and common materials

[Wiki shell](screenshots/wiki-1440.webp) · [Commands](screenshots/wiki-1440-commands.webp) · [compact](screenshots/wiki-900.webp) · [concentration](screenshots/wiki-1440-concentration.webp).

The layered lavender chrome, ivory title, sage inspector, selected purple module tab, recessed command search, line icons and edge highlights/underside shadows agree perceptually. Main work area expands correctly in captured concentration and narrow resting states. Production title shows route/workspace rather than “Visual prototype”; Design lab and simulated state selector are correctly absent. The command modal has matching shape, dimming, focused input ring, icon scale and spacing. The available commands differ appropriately, including a disabled Save when there is no dirty article. The reference's prototype dialog label differs. This comparison confirms the window *content* shell, not the native non-client titlebar/frame.

### Wiki

[1440](screenshots/wiki-1440.webp) · [1120](screenshots/wiki-1120.webp) · [900](screenshots/wiki-900.webp) · [concentration](screenshots/wiki-1440-concentration.webp).

The same title, editorial serif, parchment surface, bookmark ribbon, engraved divider and article hierarchy approximate the intended reading experience. The real subtitle/divider and opening paragraph are slightly lower; quote attribution is inline because the bridge joins the sample blockquote text. The reference presents a compact search/new/filter row, labeled nested library tree, tags, properties/backlinks and map thumbnail. Production presents a wide input then Search, New article, management accordions and flat checkboxes, a slug editor and backlink/mention chips. Those alter density and information hierarchy, especially at 1120. Reference-only fictional metadata cannot be treated as missing service functionality. LF06-030 tracks the alignment of presentation without losing real metadata or paths.

### Atlas

[1440](screenshots/atlas-1440.webp) · [1120](screenshots/atlas-1120.webp) · [900](screenshots/atlas-900.webp) · [concentration](screenshots/atlas-1440-concentration.webp).

Same map illustration, warm parchment, engraved compass and raised floating sage tools. The production camera fits the real raster with letterbox margins, while reference uses different framing, so direct image registration would falsely mark large map regions. The reference selected Vesper seal and subdued labels read differently from the production dots and prominent outlined overlay labels over already printed map names. The selected feature and textual scale have weaker visual hierarchy than the prototype's seal and graphical ruler. Production's import/temporal fields, search/filter groups and coordinate row occupy more reading space. Differences recur with both panels hidden. Treat camera and symbol semantics separately from restyling; verify matched fit and selection before any renderer change. LF06-031, LF06-032.

### Vector editor

[1440](screenshots/vector-1440.webp) · [1120](screenshots/vector-1120.webp) · [900](screenshots/vector-900.webp) · [concentration](screenshots/vector-1440-concentration.webp).

The authored territory fills, river and engraved rulers are recognizable, with metal/sage tactile tools. The production toolbar follows a separate sparse breadcrumb row and the canvas receives less height; the side controls read as forms rather than the reference's layer/object hierarchy and contextual geometry sections. The production paper extent and zoom differ, reference grid is enabled while production snap grid is zero/off, and reference purple node handles are compared to production blue selection bounds (different tool state). These cannot prove missing grid or node-edit behavior. The displaced text anchors near/outside geometry and extra management rows remain perceptual discrepancies; matching labels and handles requires a mode-matched rendering test and preservation of geometry/editing contracts. LF06-033, LF06-034.

### Timeline

[1440](screenshots/timeline-1440.webp) · [1120](screenshots/timeline-1120.webp) · [900](screenshots/timeline-900.webp) · [concentration](screenshots/timeline-1440-concentration.webp).

The cream sheet, metallic ticks and circular time instrument survive. The reference puts the named chronology, year, compact actions and labeled tracks foremost. Production exposes raw axis, filters, range and view controls in multiple rows and the axis dial rather than the selected reference year. Event dots and very thin spans with tiny labels have less presence than reference date-and-title cards. At 900 the extra rows displace the timeline farther down. Different sort, range/category and date selection are fixture/semantic differences, not proof of incorrect chronology. Improve visual hierarchy using the real virtualized event windows. LF06-035 and LF06-036.

### Calendars

[1440](screenshots/calendar-1440.webp) · [1120](screenshots/calendar-1120.webp) · [900](screenshots/calendar-900.webp) · [concentration](screenshots/calendar-1440-concentration.webp).

The named Greenwake month, engraved seal, ivory grid and selected day 17 are recognizable. The calendar picker and previous/next controls add a full row inside the sheet; reference places navigation at the toolbar. Day grid and selected footer are consequently lower, with content below the initial viewport at narrower sizes. Actual inspector provides raw temporal tools/calculator and event editor rather than the reference definition/festival/conversion layout. The harness dates differ by a day for two events (7/25 versus 8/26); do not label this a date arithmetic defect. The small bronze weekday labels appear faint in both projects, and independently fail normal-text contrast (LF06-007). LF06-037 tracks placement and inspector hierarchy. Semantic selection LF06-011 and continuity LF06-008 remain technical bugs.

### Workspace

[1440](screenshots/workspace-1440.webp) · [1120](screenshots/workspace-1120.webp) · [900](screenshots/workspace-900.webp) · [concentration](screenshots/workspace-1440-concentration.webp).

The archive cards, realistic folder fronts, shadows and paper tabs largely match. The available current/sample/default folders replace fictional recent-world cards; the actual default is disabled in this fixture. Two “Sere Basin” names have different current/practice labels; no extra recent world should be fabricated. The actual detail panel exposes genuine disk operations and path. The differing card counts/labels and operational buttons are accepted content adaptations for this fixture; focus, disabled targeting, long paths and destructive operations remain separately testable.

### Settings

[1440](screenshots/settings-1440.webp) · [1120](screenshots/settings-1120.webp) · [900](screenshots/settings-900.webp) · [concentration](screenshots/settings-1440-concentration.webp).

Palette swatches, serif choice, density switch, typography, sidebar selection and calm layout are close. The reference material preview contains actual-looking nested raised and recessed controls and a native-material explanatory section. Production shows simpler labeled blocks and no status section in the captured Appearance view. LF06-038 records the limited specimen divergence; do not invent an active Mica status. Actual Accessibility preferences are implemented but not captured as a complete state-matched matrix here.

### Onboarding

[1440](screenshots/onboarding-1440.webp) · [1120](screenshots/onboarding-1120.webp) · [900](screenshots/onboarding-900.webp) · [concentration](screenshots/onboarding-1440-concentration.webp).

The sample illustration, centered manuscript, step indicator, headline, primary action and disabled Back are closely matched. The sample isolation explanation moves to the guide panel and simulated design-lab affordances are absent. This is reasonable presentation adaptation. Evidence is first step of four, not a complete walkthrough, practice reset or error-state validation.

## State, interaction, resizing and accessibility coverage

| Criterion | Rendered evidence | Disposition |
|---|---|---|
| Normal, selected, disabled | Eight normal modules; selected modules, article, day, tool and folder states; disabled Save/Back/default cards | Visible distinction in sampled states, not every control |
| Focus-visible | Commands input purple ring | Confirmed in that state only; modal focus entry/cycling/restore remain LF06-005 |
| Hover, pressed, hold, morph, panel transitions | Static comparisons deliberately park pointer and wait | Not verified from the still images. Exact shared motion sheet and Phase 03 contracts are source evidence only. Need state captures and temporal trace (LF06-039) |
| Window dimensions and concentration | Three equivalent viewport sizes and settled full-width state | Geometry confirmed at sampled sizes. Compact resting state closes both panes at 900. Dynamic drag, breakpoint crossing, compact reveal, scroll/tab access and actual Windows DPI not certified (LF06-006, LF06-039) |
| Typography and palette | Shared chrome and module surfaces visually agree; source design assets retained | Subdued labels and actual rendered contrast need per-state checks; weekday fails guide |
| Accessibility | Visible focus/selection/disabled samples; 06A source findings | No full WCAG, keyboard-only, Narrator or forced-colors certification. See U1–U3; do not infer semantics from visual style. |

The normal-text guide target is 4.5:1, large text and relevant graphical controls 3:1. Actual screenshot foreground antialiasing must not be used as the sole contrast calculation. The weekday colors use the nominal paper surface. Text sizing at 900 includes the inherited 8 px weekday rule, itself not adequate evidence of readable scaling. Leave broader sizing and dynamic states for targeted visual qualification rather than sweeping stylesheet changes.

## Native Mica and Liquid Glass

- [Windows actual Tauri WebView2 content, paired baseline/candidate](screenshots/native-server-desktop-before-after.webp) and [File menu](screenshots/native-server-menu-before-after.webp) are from the pinned [desktop-materials artifact](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042/artifacts/17824830183). Windows Server 2022, WebView2 131, 1028×749 CSS px at scale 1. Both show stable opaque title and first onboarding page. All six candidate launches acknowledged **opaque** backdrop and title rgb(250,248,251). The menu in the candidate is translucent, with faint map/book shapes showing through, and foreground remains readable. This is real WebView content evidence, not the full desktop compositor or Windows 11 wallpaper Mica. Do not interpret the native fallback as a defect on this unsupported host or a pass for physical Windows 11.
- [File glass versus solid](screenshots/materials-menu-solid-v-glass.webp) and [Atlas holder glass versus solid](screenshots/materials-atlas-solid-v-glass.webp) from paired Chromium release renders show restrained tint/refraction with the approved floating depth. The menu shape stays 480×218.375 px and archived delta is confined to the menu (max channel change 10). Atlas holder 54×189 px; max inside 21, outside 2 on 1,415 pixels. Render variation at that low outside intensity is not a leak finding. Text/icons remain visually clear in these samples; no global glass on paper or chart. The synthetic policy bridge is not native backdrop proof.
- [Chromium versus WebView2 optical probes](screenshots/optics-chromium-v-webview2.webp) used matching 520×184 striped backdrop and a button pair, with the production displacement graph on one button. Each reported 120 rim pixels changed by ≥15 and zero in the central patch. Refraction is demonstrated for these two runtimes in that probe. It is not proof of every GPU/WebView2 compositor, input state or accessibility preference. Prior lifecycle result was “passed” in the browser artifact, not a new resource audit.
- Unrendered: physical Windows 11 DWM/wallpaper composition, inactive and focused native frame, system menu/nonclient controls, minimize/maximize/restore snap, resize across monitors, DPI 125/150%, transparency disabled and contrast themes, battery saver, sleep/resume, native folder picker and installer/dialogs, native errors, actual Narrator focus announcement. No current evidence of enhanced Mica in the installed build. Retain LF06-020, LF06-021 and LF06-029 from the technical audit.

## Isolated correction and gate

LF06-007 was confirmed independently by nominal color calculations (original #88775e on #FCFAF7 = 4.158:1), consistent with the rendered faint weekday row. The candidate changes only `rust-app/style.css` by adding `.calendar-week { color:var(--subtle); }` after shared CSS, selecting the already-approved #776B79 subtle ink (4.841:1 on nominal paper). This narrowly scoped adjustment exceeds 4.5:1 and leaves the approved HTML, five shared stylesheets, all geometry, dates and business logic unchanged. The prototype is preserved as the approved reference; the production divergence fulfills its accessibility requirement. The original 33 screenshot pairs remain labeled pre-correction. The rendered retest confirms the changed cascade for these four ordinary browser states; Windows contrast themes remain unverified.

### Fresh rendered retest at correction commit

The [automatic presentation run 51864271999](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271999) completed successfully, including release build, browser capture and existing integration checks. The [new archive 17879193403](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271999/artifacts/17879193403) SHA-256 was verified as `8b01df787f78349a3871a45a4557ca8bd1da418793e8db7a611fbf19f87d9505`. The fresh release CSS contains the new rule. All 33 reference PNGs stayed byte-identical; all 33 sampled geometry records stayed identical; no page errors. Comparing production pre/post pixels independently, 29 of 33 states have zero changed pixels, the remaining four change only the eight-pixel-high weekday glyph row. Exact foreground pixels match the approved token. The actual unchanged textured paper colors around the glyphs are predominantly #FBF9F6, #FBFAF6, #FCF9F6 and #FBF9F7; calculated contrast against #776B79 is 4.799–4.829:1. The paper texture remains intact and labels are darker in the viewed before/after crops.

| Fresh state | Changed production pixels | Changed bounds (left, top, right, bottom, excl.) | Actual evidence |
|---|---:|---|---|
| Calendar 1440×900 | 976 | 325,438,1077,446 | [paired render](screenshots/calendar-1440-post.webp), [weekday crop](screenshots/calendar-1440-weekday-retest.png) |
| Calendar concentration | 976 | 345,438,1097,446 | [paired render](screenshots/calendar-1440-concentration-post.webp), [weekday crop](screenshots/calendar-1440-concentration-weekday-retest.png) |
| Calendar 1120×760 | 1002 | 301,438,782,446 | [paired render](screenshots/calendar-1120-post.webp), [weekday crop](screenshots/calendar-1120-weekday-retest.png) |
| Calendar 900×640 | 1002 | 115,419,788,427 | [paired render](screenshots/calendar-900-post.webp), [weekday crop](screenshots/calendar-900-weekday-retest.png) |

Largest channel delta is 27 in each case. This closes the ordinary browser visual contrast defect LF06-007; comprehensive U3 and native forced-colors/readability qualification remain open. The [desktop run 51864271984](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864271984) and [materials run 51864272048](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864272048) were also triggered automatically. The materials workflow completed successfully (paired build, both optical jobs, browser and desktop). The fresh [Windows host artifact 17878822618](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51864272048/artifacts/17878822618) was digest-verified; all six fresh candidate launches again reported opaque and the 1028×749 scale-1 onboarding and File PNGs were pixel-identical to the reviewed candidate captures. The desktop packaging/test workflow remained in progress at documentation preparation. If the prior Phase 05 opaque byte-equivalence test flags the intended calendar color change, record this four-state exception instead of relaxing thresholds globally. No other UI change is justified by that difference.

**Phase 06B ends with documented visual discrepancies and the isolated accessibility change.** Leave complex component/renderer redesign, native qualification, broad remediation, and main promotion for separately authorized phases.
