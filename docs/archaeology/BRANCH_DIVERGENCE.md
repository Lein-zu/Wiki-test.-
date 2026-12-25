# Branch divergence

All listed experimental branches have merge-base **`5a13330665326bba99057a63a44dd1f935af6aee`**, the audited main head, and are unmerged parallel lines at this snapshot. No branch should be presumed approved or production-ready from its name or latest commit.

| Remote branch | Audited tip | Main-relative character | Evidence / caution |
|---|---|---|---|
| `main` | `5a13330` | Rust/Leptos/Tauri application plus old root v0.1 prototype | `rust-app/` and CI. Baseline for this archaeology. |
| `design/phase-1-exploration` | `fc203bb` | Large design audit/spec/mockup and follow-up application stabilization; 70 changed paths, +5,438/-214 lines | Includes docs/design specs and source fixes. Review diff before cherry-picking; not all additions are code. |
| `design/meridian-lilac-materials` | `48c4f56` | Phase 1 plus material feasibility, gallery and lilac workbench experiments; 79 changed paths, +6,595/-221 | Shared design lineage, not an independent implementation from scratch. |
| `design/prototype-qa` | `5ff26b6` | Standalone HTML/CSS/JS prototype and browser screenshots/checks; 69 changed paths, +482 lines in comparison report | Prototype includes wiki/Atlas/calendar/timeline/workspace/lab/onboarding/settings modules but has no evidence of Tauri/core persistence. |
| `design/prototype-v2` | `5207b01` | Similar standalone prototype lineage, test scripts and design artifacts; 68 changed paths, +401 lines vs main | Its commit history includes restoration/clarification; do not assume prototype-qa and prototype-v2 are identical. |
| `design/windows-native-mica` | `64c5c3e` | Production UI / vector changes, material system/workbench, direct native Mica module, verification/docs; 150 changed paths, +13,130/-555 | Direct Windows API implementation in `rust-app/src-tauri/src/mica.rs`, UI integration and separate `windows-sys`; Mica claims only apply to this branch and recorded test conditions. |
| `design/prototype-sage` | `a0eada7` | Later phase 03–05 Sage redesign, Leptos lab, production UI migration, separate native materials impl, browser/WebView measurement and bounded lens prototype | 132 changed paths, +5,133/-677. Has `materials.rs` and `materials/native.rs` with `windows` crate; differs from windows-native-mica's `mica.rs`/`windows-sys` implementation. |

## Material differences worth preserving

- **Main vs visual prototype:** standalone prototype is web mockup and local JS state; core/Tauri-backed app is Rust. Reuse visual interaction specifications/assets only after mapping each affordance to real command and persistence behavior.
- **Windows Mica vs Sage:** both modify native composition independently, use different Windows bindings and call structures. Treat them as competing evolutions requiring API/OS review, not merge-ready duplicate modules.
- **Meridian vs Sage:** Meridian is the earlier design system and workbench implementation; Sage includes later prototype phases and integration. Histories are branch-specific; shared baseline means compare the actual diff, not branch names.
- **Main status:** the Mica/Sage production code is absent from main. The last main commit documents vector performance and native verification boundaries, not the newer UI.

## How to inspect safely

Use `git diff origin/main...origin/design/<branch> -- <path>` and compare implementation, tests, config and docs together. Build/test from the target branch, not main, if considering reuse. Resolve licenses for vendor assets in the corresponding branch. Avoid merging whole design branches as a shortcut: each contains broad source, CSS, test, visual and evidence changes, and there are overlapping independent implementations.

## Approval and verification state in the design lines

- Prototype `design/prototype/VISUAL_ACCEPTANCE.md` explicitly says **visual approval pending** and bars production port before owner approval. It records one local syntax/contract check and a hosted Chromium run with 40 captures/zero page errors/zero application network requests; it also says Windows DPI, native composition and WCAG conformance are not certified. Treat the run as prototype QA, not production parity.
- Phase 03/04 Sage docs (`design/phase03/VERIFICATION.md`, `design/phase04/VERIFICATION.md`) document isolated Leptos laboratory and production integration geometry/browser checks. Phase 04 compares real production data against a prototype; its own report notes visual differences still remain. Browser regressions passing is not identical to visual acceptance.
- Phase 05 source separates DWM Mica (`rust-app/src-tauri/src/materials/native.rs`) from gated/offline bounded lens work and includes fallback and lifecycle probes. `design/phase05/check.py`, `windows.py`, `webview.ps1`, and CI workflows establish intended verification tools; this archaeology did not execute them. Follow the branch's final verification doc and exact commit for actual outcomes.
- Earlier Phase A/B design reports themselves delimit implementation scope and say the isolated gallery did not imply production adoption. Read `docs/design/REDESIGN_IMPLEMENTATION_REPORT.md` and material verification alongside source before treating the branch as a finished redesign.
