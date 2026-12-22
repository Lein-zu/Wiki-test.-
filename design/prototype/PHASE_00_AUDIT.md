# Phase 00 — Baseline and scope

Audit snapshot: repository Lein-zu/Wiki-test.-, main ref verified at 5a13330665326bba99057a63a44dd1f935af6aee (20 Dec 2026). Recursive Git tree: 172 entries, 344bb51ce9edfbb27717aa9d99882aca6c204417, not truncated. The scratch workspace had only the supplied DOCX; direct clone failed TLS verification, so inspection used repository read APIs. No working production build or native capture was available. A separate browser QA branch was used to capture the standalone prototype, not the production app.

## Inventoried UI and flows
| Current source | Scope | Design decision |
|---|---|---|
| root index.html, README.md, AGENTS.md | Legacy browser example; preserve | Standalone new directory only |
| rust-app/src/main.rs, ui.rs, api.rs | app root, workspace controls, editor, history, typed IPC | consistent shell; workspace in bottom status, not dominant |
| ui/metadata_panel.rs, ui/tutorials.rs | metadata registry/browser, properties, tutorials | inspector and practice walkthrough |
| atlas_ui.rs, inspector.rs, sketch.rs, viewport.rs | atlas, eras, feature selection, drawing, measurements, tiled raster | instrument-led cartographic workspace |
| atlas_ui/vector.rs and vector/{dock,recovery,render,tools}.rs | vector opt-in studio, layer/geometry dock, history, tools, Canvas 2D | tactile recessed tools, nodes, selection, bounded board |
| chronology_ui.rs, chronology_ui/{editor,timeline}.rs | time axis, calculator, records, event selection and virtualized timeline | engraved axis, lanes, almanac as separate navigation |
| rust-app/style.css (13,250 chars), index.html | existing dark legacy CSS, shared selectors and responsive layouts | replace presentation in later phases only; no changes now |
| rust-app/Cargo.toml, src-tauri/tauri.conf.json | Leptos 0.7 CSR, wasm-bindgen, serde, Tauri 2 build, default 1120×760 | offline vanilla prototype; production dependencies untouched |
| rust-app/README.md, docs/vector-editor/implementation.md | portable Markdown, disposable SQLite, workspace and Git, vector generation-scoped IPC, recovery | prototype-only sample records; preserve original schemas and flow contracts |

The 15 production vector tools in tools.rs are Select, Pan, Nodes, Insert, Erase node, Pen, Bézier, Pencil, Polygon, Rectangle, Ellipse, Symbol, Text, Cut, Measure. The prototype implements the visual selection/node/polygon/pan path, history, transforms, and represents other tools in a labelled preview menu. Production geometry and topology, calendar conversion, file picker, history and sync remain outside the HTML demo. Data objects are fictional Sere Basin examples, not copies of private lore.

## Design research ledger
README and LICENSE retrieved via GitHub connector; exact content blob revisions below. No external code or art incorporated into this prototype.
| URL | README blob / license | Observation |
|---|---|---|
| https://github.com/heydamir/unslop | 7af55c9c539bf48e4b89f1cbf1ec7c28aa058c26 / CC BY 4.0 (da6ab6cc8f333d7e89a99812866df8f24374d47c) | avoid repetitive dashboard chrome; work surface as hero |
| https://github.com/pbakaus/impeccable | ac4dedf50913431ee412e0ded8a2aeda0d05c11c / Apache 2.0 (bb3f6d23b1f8025514a62a12b51b47d73e3c9aa9) | differentiated module identity, usable hierarchy |
| https://github.com/emilkowalski/skills | a6d0202d23cc26edf5e3060351196fb0425b141d / MIT (57b46f1fd11dc62351ea548104a88aa3f659c11b) | ease-out entry, tactile response, no unnecessary motion |
| https://github.com/kaankiziltug/logo-design-skill | 8037053d7eed02f687b160bdbfc59ddac405071e / MIT (293aac6d8b54118d8ba4dcae40f7c36d18796764) | original small book/star mark, not an approved production logo |
| https://github.com/gentpan/liquidglass | 2cf201a7fb426099caaf84f2876f4c6342bef86e / MIT (72feb8f8f9caa8ad3a45a2fdf260fbe972b57eca) | no refractive integration in phases 00–02; opaque floating reference |

Taste Skill and UI Taste Kit: guide did not give unambiguous URLs; not audited. Tauri documentation and Liquid Glass source implementation review deferred to materials phase, no compatibility claims. Native visual baseline/performance inaccessible in this environment; prior vector report records resident edit and native verification boundaries, not current prototype measurements.

## Baseline boundaries
No Rust, Leptos, Tauri, workspace format, storage, production assets or legacy root prototype touched. No migration or native material changes. Design tokens match the v2 guide exactly; extended muted/text/line and map colors are new prototype proposals. English UI follows the inspected existing app. Local Segoe UI and Georgia use fallbacks on non-Windows systems.
