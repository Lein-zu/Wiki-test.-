# Phase 07 · Windows 11 laptop acceptance

**Candidate only. No approval for use with original lore files, promotion to main or public distribution.** See [build report](BUILD_REPORT.md), [known issues](KNOWN_ISSUES.md), [readiness gates](RELEASE_READINESS.md) and executable [QA test plan](TEST_PLAN.md). Use the [verified installer archive](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52174783155/artifacts/18001099513) (run 52174783155), SHA-256 of extracted Loreforge_0.2.0_x64-setup.exe: `24fac6371d92099f2b38ca07f6cd7afd1bf1b1f722d7a3d007becb76bc56f74c`, 5,697,076 bytes. Candidate source `c503d19dd2c57ff32c77e0882c8f66eb8ff55b4e`. Mark each check Pass, Fail, Blocked or Not executed. Record issue ID, observed result, evidence and date. Do not use actual lore files for destructive checks.

## Prepare

- [ ] Backup all actual Loreforge workspace folders to a separate disk/location. Verify a few files against the copies. Do not open them in the candidate.
- [ ] Use a separate disposable Windows user if practical. Close any old running Loreforge instance. Open Settings → System → About and record Windows edition/build, x64 architecture, CPU, RAM, display resolution and scaling, GPU and driver, power mode and WebView2 Runtime version. Record whether transparency effects, High Contrast, reduced motion and remote desktop are active. For DWM Mica, Windows 11 build 22621 or later is needed.
- [ ] Download the exact experimental Actions artifact, extract its ZIP, open PowerShell in that directory, execute `Get-FileHash -Algorithm SHA256 .\Loreforge*setup.exe`. Compare the complete 64-character hash to SHA256SUMS.txt and the build report. Verify file size with `Get-Item .\Loreforge*setup.exe | Select-Object Name,Length`. Stop if either differs. The test installer is unsigned; Windows may show SmartScreen. No Microsoft Store is required. Do not disable antivirus or security protections.
- [ ] Ensure Microsoft Edge WebView2 Runtime is present (Installed apps). On PCs without it, the installer uses the Evergreen bootstrapper and may need a connection. Once runtime is installed, the application requires no network for local work. Test disconnection only after installation and any runtime setup.
- [ ] Use a fresh temporary workspace A and another workspace B, or disposable copies of existing layouts. Include two linked Markdown articles, a raster PNG and a small vector map. Keep hashes of the authored input files. No Google Drive, cloud sync or actual Git remote. Reuse fixture F in TEST_PLAN.

## Installation, lifecycle and safety (mandatory)

| Check | Steps | Acceptance / evidence | Status |
|---|---|---|---|
| 07-M01 | Install per-user. Launch from Start. Close normally, reopen, verify the app version and no development server. | One usable window, responsive shell, no crash, no user documents overwritten, expected native or opaque mode. Record screenshot + Windows Event Viewer errors if any. | Not executed |
| 07-M02 · LF06-013 | Type unsaved text and try closing immediately, choose Keep working. Repeat with in-flight save, lost/delayed confirmation if available in isolated fixture S1. | Prompt; exact draft remains after cancellation; late response cannot close a different attempt; clean close exits. | Not executed |
| 07-M03 · LF06-003/012/014/027 | Use F, D1, V3. Save Markdown, rename, reopen, and simulate external edits/denied writes while using copies. Preserve all before/after files. Interrupt vector draft read/write. | Saved bytes remain intact, conflict rather than silent overwrite, recovery/retry available, navigation unblocks; record any discarded draft or partial writes. | Not executed |
| 07-M04 | Change settings, close, reopen; switch A/B, open practice and return. Disconnect Wi-Fi temporarily, then repeat editing, links, search, Atlas, timeline, calendar. Reconnect afterward. | Settings and chosen workspace restore, sample stays separate, local operations succeed without external requests. | Not executed |
| 07-M05 | Close application, uninstall via Installed apps. Check default world folder and external fixture, reinstall exact candidate and reopen. | Authored bytes match prior hashes, reinstalled app opens intact data; no missing workspace. Do not elect to delete user data if the uninstaller asks. | Not executed |

## Module and interaction acceptance

| Check | Cases | Acceptance / evidence | Status |
|---|---|---|---|
| 07-M06 | Wiki, D1/S2: create/edit/save two pages; Markdown preview, internal links and backlinks; tags/typed properties; search; history. | Correct paths, link targets, retrieval and visible failure messages; never silently overwrite. | Not executed |
| 07-M07 | Atlas, D3: import PNG, create and select landmarks/polygons, change layers, measure, pan/zoom, reopen and verify links. | Map remains bounded and saved; readable instruments, expected visible layers. | Not executed |
| 07-M08 · LF06-001/002/015/016/017/018 | V1–V4: open Vector with no map, then draw bounded paths with mouse and pen; undo each point, redo, select and drag nodes, change layer, preview/cancel/apply and save; drag from each edge and Alt+Tab during capture. | No flicker or ghost commits, no out-of-bounds drawing, geometry and undo history preserved, inspector/selection usable, navigation recovers. | Not executed |
| 07-M09 | Timeline/Calendars D3/U3: create, edit, place and filter events; open alternate calendar, change day, reopen, check negative date and conversion. | Correct date/selection, no overlapping inaccessible labels, persisted calendar and event bytes. | Not executed |
| 07-M10 · LF06-019/025 | Workspace/Onboarding/S2: exercise both workspace entry paths, a local Git fixture with no remote, practice reset only on the sample. | Private confirmation and intended file scope; no publication or changes to unrelated files. If Git absent, label blocked. | Not executed |
| 07-M11 · LF06-004–008/011/026/029–039 | Settings/U1–U3/Q1: command palette no-match Enter, Escape, repeated menu activation, compact and concentration modes, drag/keyboard splitters, 100/125/150/200% display scale, Narrator and forced colors. | Focus visible/restored, labels and announced state understood, no clipping preventing operation. Compare same content, zoom, selection and viewport with approved prototype. Record accepted remaining visual differences explicitly. | Not executed |

## Windows materials and performance

| Check | Cases | Acceptance / evidence | Status |
|---|---|---|---|
| 07-M12 · LF06-020/021 | M1–M2: observe native title/shell with translucency enabled on supported Windows build, change system transparency, high contrast, reduced motion, maximize/restore and mixed DPI if available. Open/close menus and compare intended Liquid Glass optical response. | Mica only on supported system; opaque readable fallback otherwise. No persistent overlay artifacts or motion when reduced. Record screenshots and DWM result if available rather than inferring from appearance. | Not executed |
| 07-M13 · LF06-022/023/024 | M3/P1/P2: Task Manager process tree, idle/active memory and CPU, repeated module and workspace switching, maps of increasing complexity, then 30k/300k/12 fixture if supported. Log actual host/load and repetitions; stop on severe slowdown. | No persistent resource growth after quiescence; comparable performance against design budgets and paired build, no crash or unexplained save failure. Hosted figures are context only. | Not executed |
| 07-M14 | Extended use: after bounded checks pass, use a disposable workspace for a 30-minute mixed workflow; reserve longer test for known resource/recovery signals. | Actual elapsed time, operations and resource series recorded; no freeze, lost save, unresponsive controls or persistent memory slope. | Not executed |

For performance collect process-tree rather than just the parent. Never run a 30k-entity stress case with unsaved real documents open. Stop if data integrity, close/recovery, or startup fails; retain hashes/screenshots and reopen the backlog ID. Approval must explicitly identify the candidate commit, SHA-256 and acceptance results. Record an explicit decision even if a lower-priority limitation is accepted. No main merge, package promotion or public release until approval.

## Retest after LFMA-001–003

Use the replacement experimental installer, not run 52174783155. Start with a disposable map.

1. Create and save a closed decorative path or rectangle. Close/reopen the map. Choose **Select**, click inside its visible shape, drag to move; check no review is shown for ordinary Art. Undo then redo; save.
2. Choose **Nodes**, drag an individual point or handle, save and reopen. Confirm the actual vertices changed and other objects are unaffected.
3. Open Practice · Canal districts, select West and nudge a shared boundary. The review should be explicit; Apply/Cancel controls must be readable and clickable, not covered by the instrument. Cancel and repeat at 100%, 125%, 150% display scaling and with panels collapsed/expanded. Shared-topology safeguards must remain intact.
4. In a disposable dirty map, verify **Delete map…** is disabled until save/discard and sketch protection are resolved. After saving, dismiss the confirmation (map remains). Confirm deletion (only that map disappears). Restart Loreforge; the deleted map must not reappear, and other maps and raster assets must remain. For a chronology-linked map or saved sketch in another era, deletion must be refused rather than silently removing data.
5. Report any further visual overlap, pointer misses, selection problems, dialogue behavior and display scaling with matching screenshots. The hosted results do not replace this laptop acceptance.
