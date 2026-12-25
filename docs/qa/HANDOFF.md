# Loreforge · Phase 06A handoff

**Audit complete · 25 December 2026 · experimental branch only**

| Field | Value |
|---|---|
| Repository and branch | [Lein-zu/Wiki-test.- · design/prototype-sage](https://github.com/Lein-zu/Wiki-test.-/tree/design/prototype-sage) |
| Audited source | [a0eada708b80b14fc5a0c88c378c30561f170006](https://github.com/Lein-zu/Wiki-test.-/commit/a0eada708b80b14fc5a0c88c378c30561f170006) |
| Paired pre-materials baseline | [f9326ea2a3401d18fa7d8c92b48496beb3a9a698](https://github.com/Lein-zu/Wiki-test.-/commit/f9326ea2a3401d18fa7d8c92b48496beb3a9a698) |
| Visual contract | [Master guide v2.0](https://docs.google.com/document/d/10nQac7ql4smlaP_EVzp34Ugh9ftJij84ec6vNV-xsmg/edit) and [approved Sage prototype](../../design/prototype/index.html) |
| Change scope | Five Markdown files under `docs/qa/`. No application, dependency, workflow, user data or installer changes. No merge. |
| Environment | Linux x86-64 static review, source and evidence checks. No local Rust build, product tests, usable browser executable, Windows compositor, WebView2 session or assistive technology run. |

## First decision

Keep evaluation open. Of **11 confirmed findings**, three affect core editing. LF06-001 rejects point undo during drawing, LF06-002 admits off-sheet gesture coordinates and LF06-003 can keep navigation blocked after a failed sketch read or write. The remaining eight concern command and keyboard behavior, calendars and verification coverage.

The **18 separate risks** include four High items. LF06-012 concerns early input while reading recovery data, LF06-013 concerns delivery of the close warning, LF06-014 concerns concurrent writers and interrupted publication, and LF06-020 concerns physical Windows 11 composition. No lost published lore or persistent memory leak was established.

## Where to start

1. [Technical audit](TECHNICAL_AUDIT.md) records the provenance, current architecture, evidence and limitations. The older Mica branch and archaeology branch have different implementations or snapshots.
2. [Bug log](BUG_LOG.md) contains the open, source-confirmed issues and their exact locations. [Architectural risks](ARCHITECTURAL_RISKS.md) lists conditional failure modes, existing controls and checks needed before closure.
3. [Test plan](TEST_PLAN.md) contains setup, standalone commands, fixtures, fault injection, native measurement, expected results and acceptance conditions. Start from the audited source in a separate checkout. Keep this documentation commit available for reference. Record any newer candidate separately.
4. Reuse the pinned [desktop](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899040), [presentation](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899049) and [materials](https://github.com/Lein-zu/Wiki-test.-/actions/runs/51722899042) runs where the evidence is sufficient. A documentation-only commit may have no new CI result. Archived IDs and checksums are in the audit in case artifacts expire.

## Test routing after separate authorization

| Order | Cases and fixtures | Findings | Evidence to keep |
|---|---|---|---|
| 1 | B2 or W, then V1–V4 with Practice and a tall empty sheet | LF06-001, LF06-002, LF06-003, LF06-012, LF06-015, LF06-016, LF06-017 | Point counts, bounds, pending status, delayed-read sequence, selected ID and restored document |
| 2 | W and F, then S1 and D1 before other destructive simulations | LF06-013, LF06-014, LF06-027 | Native prompt timing, external marker, before/after file hashes, partial count and rebuilt links |
| 3 | W on a local Windows 11 machine, M1–M3 | LF06-020, LF06-021, LF06-022 | DWM readback, controller and screen evidence, effect transitions, optical JSON and child-process memory |
| 4 | U1–U3 and Q1 with keyboard, Narrator and matched captures | LF06-004 through LF06-011, LF06-018, LF06-029 | Focus trace, splitter and day states, contrast, visual disposition and path-trigger coverage |
| 5 | D2, D3, S2 and B1 for missing checks | LF06-019, LF06-025, LF06-026, LF06-028 | Profile denial, sample isolation, chronology and map recovery, local Git scope, offline trace and dependency disposition |
| 6 | P1 and P2 with matched builds | LF06-023, LF06-024 | Separate native edit, animation, startup, module, indexing and memory measurements |

The 33 archived screenshot pairs agree on sampled geometry. Atlas and Vector still require visual review. All six archived Windows candidate launches used opaque fallback. A standalone WebView2 optical result cannot resolve the Mica gate. The paired browser memory increase was 7.70% for the tree and 14.64% for JS heap alone. Check retained resources before assigning causality.

## Tracking and stop point

Reuse IDs LF06-001 through LF06-029. The next free ID is LF06-030. Record confirmed reproduction or disproof against the original ID. For each result keep the SHA, environment, case, fixture, expected and actual behavior, artifacts, severity and status. If a safety check fails, preserve the affected disposable data before any retry. Missing hardware or tooling leaves the relevant case blocked.

Phase 06A ends with this documentation. Remediation, broad execution, visual acceptance, packaging and promotion to main remain outside this audit.
