# Reusability matrix for a UI reconstruction

| Component | Recommendation | Why / boundaries |
|---|---|---|
| `core/src/metadata.rs`, date/calendar value types and pure validation | **Preserve / expose through stable API** | UI-independent domain operations with existing test suites. Keep serde/file schemas compatible. |
| `core/src/markdown.rs`, `links.rs` | **Preserve** | Shared parser, link resolution and catalog; current preview and backlink behavior should remain semantically aligned. |
| `core/src/atlas/vector/{mod,path,scene,validate}.rs` | **Preserve, profile and refactor selectively** | Rich schema, geometry, hit testing and validation are independent from Leptos. Keep costly edit APIs and full-map validation visible as performance constraints. |
| `core/src/atlas/storage*`, recovery/session logic | **Preserve behind service facade** | Handles safety, journals/checkpoints and durable publication. UI should not duplicate file writes or recovery policy. Reduce coupling only with explicit transaction tests. |
| `core/src/chronology*` | **Preserve** | Exact calendar/event model and validation independent of view; coordinate Atlas reference semantics. |
| `core/src/store.rs`, workspace + Git | **Refactor behind typed use-case boundary** | Valuable persistence/search/sync behavior but broad mutable service, filesystem rules and lock policy are coupled. Keep Markdown-authoritative semantics, explicit expected revisions and refusal behavior. |
| Tauri command implementations in `src-tauri/src/commands.rs` | **Refactor facade / preserve behavior** | Inventory and transaction boundary are reusable; string command names, generic `String` errors and one broad mutex are awkward for a redesigned UI. Add generated or typed contracts while preserving API behavior. |
| Leptos UI modules `src/ui.rs`, `atlas_ui*`, `chronology_ui*` | **Replace or selectively port** | These are presentation and UI state implementations, not a portable business layer. Reuse workflow details and command mapping; do not port CSS/DOM assumptions blindly. |
| `rust-app/style.css` and experimental material token/components | **Replace after approved visual prototype; selectively port tokens/interaction contracts** | Existing main UI and experimental workbenches have different visual identities/architectures. Sage/Meridian CSS is not in main; validate prototypes against real app data and accessibility before adoption. |
| Root `index.html` | **Reference only / preserve** | Legacy prototype is explicitly protected and disconnected from current desktop runtime. Useful historical interaction reference, not current UI source. |
| Sere Basin fixtures and sample workflow | **Preserve and adapt** | Provides realistic article/map/chronology data and onboarding path; fixture shape can act as end-to-end reconstruction data. |
| Browser tests | **Preserve assertions, rewrite harness as needed** | Smoke scripts test existing Leptos DOM and native IPC setup. Convert behavior assertions to new UI selectors while retaining domain-level expectations. |
| Mica/lens implementations | **Review and consolidate before any reuse** | Two independent implementations on different branches. Windows-only; verify target framework/API/readback/fallback and accessibility. Not a main dependency today. |
| Standalone prototype modules and screenshots | **Use as design evidence, not as data implementation** | Prototype branches can guide visual direction and states; they do not prove persistence, permissions, IPC or app lifecycle parity. |

## Order for reconstruction

1. Freeze contracts for core document formats and use cases (`Article`, metadata edits, Atlas draft/commit, chronology draft/commit, workspace generation).
2. Define an IPC service interface with typed request/response and typed errors; adapt Tauri as an implementation.
3. Port pure core operations and keep filesystem/session transaction ownership in core/native host.
4. Build the new UI around those contracts, translating loading/empty/error/stale-generation/draft-recovery states explicitly.
5. Reuse existing integration assertions and fixtures; compare behavior before visual equivalence.
