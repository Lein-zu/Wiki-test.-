# Vector editing inside Loreforge Atlas

**Status · Opt-in preview under verification.** See [implementation and evidence](implementation.md) for shipped code paths, API differences and outstanding gates. The [drawing guide](../../VECTOR.md) describes the available UI. The documents below retain the approved release criteria.

**Original design baseline.** The baseline is [1bef2872](https://github.com/Lein-zu/Wiki-test.-/commit/1bef2872f7d22ebd1f03e50d8a82dafc210be38b) on main. No editor, new format reader, dependency, benchmark result or workspace upgrade ships with this specification. Paths below are relative to `rust-app/`. “Must” defines an acceptance condition for the proposed implementation.

An author can start with a blank extent or trace a PNG, sketch the Sere Basin, promote its coastline to a measurable territory, and cut provinces that share their border. Editing a shared node updates both provinces in one recoverable operation. An author dating a treaty can instead make an independent successor geometry. The Wiki and Timeline continue to address Atlas features throughout.

## Implementation guide

| Decision to implement | Contract |
| --- | --- |
| File layout, identities, supported values, conversion and downgrade | [Map format and migration](format.md), [JSON Schema](map-v2.schema.json), [standalone example](example-map.json) |
| Drawing, predicates, conversion, transformations, boolean operations and topology | [Geometry kernel](geometry.md) |
| Command shapes, preview, persistence, concurrency, cross-module checks and Git | [Application contract](transactions.md) |
| Workspace, worldbuilding recipes, renderer, visibility and labels | [Interaction and rendering](workspace.md) |
| Supported SVG, normalization, safe limits and fidelity | [SVG exchange profile](svg.md) |
| Work packages, tests, reference hardware, budgets and release gates | [Delivery plan](delivery.md) |
| Rationale and alternatives | [Decision records](decisions.md) |

Read the format and transaction contracts together. The schema checks structure. The Rust validator also checks limits in bytes, graph relationships, geometry and external references. Where an input cannot be represented or checked, return a diagnostic and preserve the original. The contracts cover desktop Atlas only. The v0.1 prototype, app shell outside Atlas, remote MCP, projections, procedural generation and a general SVG authoring suite are outside scope.

## Baseline evidence

The review used the 110-file Git tree `83cafc6b95aa32d35e38ba741296436e460a6a94`, [contributor handoff](../../../AGENTS.md), [desktop guide](../../README.md), [audit history](../../AUDIT.md), fixtures and repository history. Use the following as regression constraints.

| Area | Existing behavior at the baseline | Required change |
| --- | --- | --- |
| [Atlas](../../ATLAS.md) | `core/src/atlas.rs` has strict v1 `MapDoc`, mandatory raster, per-era layers, shared vertex tables and `Shape<V>`. `apply` clones and validates a map. `geometry.rs` uses an absolute 1e-8 tolerance and a left-edge sweep. | Preserve v1 behavior. Add opt-in v2, separate artwork from feature semantics, add robust geometry and incremental transactions. |
| Session | `atlas/storage.rs` saves exact-byte revisions, 12 full undo/redo states within 16 MiB and an embedded journal token. `atlas_edit` returns `OpenMap`. Unapplied sketches use WebView storage. | Bounded native sessions, changed records and durable local recovery. No full-map round trip per action. |
| View | `src/atlas_ui/viewport.rs` uses SVG, one overview and up to 160 detail tiles, 1,500 handles, labels and ordering by layer then ID. The mounted set does not bound outstanding reads. | Keep camera math and binary tiles. Batch dense scenes, bound queues and maintain a keyboard-accessible object tree. |
| [Chronology](../../CHRONOLOGY.md) | `AtlasTarget` has Era, Layer, Feature. HistoricalIndex resolves half-open intervals. Event endpoints are inclusive. Saved and pending history can protect a target. | Generalize target lookup and preserve historical inspection. Avoid a second timeline in the map. |
| [Wiki](../../LINKS.md) and [metadata](../../METADATA.md) | Markdown markers identify articles. Typed Atlas properties also occur in nested lists and templates. The metadata picker calls `atlas_open`. | Use a version-neutral saved-target query. Keep stable IDs and live checks, including before deletion and publication. |
| Git and samples | `AtlasTree` validates a closed path set, maps and complete pyramids. Git preflights prospective trees. [Sere Basin](../../ONBOARDING.md) is an isolated editable copy with Git disabled. | Dispatch by map version in local and Git reads. Extend preflight to graph differences. Exercise both formats against the same sample. |

History behind these constraints includes Atlas introduction `1868a9ac` and corrections `efcc82fb`, calendar integration `69b4c975`, indexed history `3c272d1c`, destructive-change protection `b0852c14`, exact chronology journal checks `a535ee3f`, Wiki/metadata/sample changes `8d87c059`, `73f72557`, `1ea269e5`, workspace switching `11fb57ce` and publication checks `1bef2872`. Keep the scoped staging and remote pinning from `deeece38`. Earlier measurements guide experiments only.

## Ownership and dependencies

Use the existing three Cargo packages. The native core owns accepted state. Rust compiled to WASM owns short-lived gestures and a read-only scene projection. No new background service, network request, web font, remote image, database file or separate drawing project is required.

| Proposed unit | Responsibility and allowed dependencies |
| --- | --- |
| `core/src/atlas/document.rs` | `Document::V1(MapDoc) / V2(MapV2)`, strict version dispatch, migration, `TargetCatalog`, dimensions and common summaries. Retain existing v1 types. |
| `core/src/atlas/vector/{model,math,path,style,protocol}.rs` | Pure Rust types, camera/affine math, path subdivision, paint resolution and DTOs. Shared by native and storage-disabled WASM. No Leptos, filesystem or chronology storage. |
| `core/src/atlas/vector/{validate,topology,overlay,plan,scene}.rs` | Native authoritative predicates, reverse-use indexes, operation planning, bounds, selection, spatial queries and scene packets. Depend on the pure model. Isolate overlay behind `PolygonKernel`. |
| `core/src/atlas/{session,recovery,exchange}.rs` | Storage feature only. Immutable session snapshots, transaction coordinator, journal, staging, SVG decoder/encoder, bounded jobs. Reuse `storage`, `raster`, `Store` and checked path primitives. |
| `core/src/{workspace,chronology/storage,chronology/events,git/sync,store}.rs` | Workspace owns session lifetime and checks references. `AtlasTarget::exists_in` takes a catalog, independent of file version. Keep history lookup in chronology. Git and disk use the same validators. |
| `src-tauri/src/{main,commands}.rs` | Register typed commands, native dialogs, binary responses, close guard and generation checks. Keep CPU jobs outside the long-held desktop mutex. |
| `src/atlas_ui/{tools,tree,properties,scene,canvas,overlay}.rs` | Extend AtlasState and existing viewport/inspector/sketch. Reuse navigation, date, messages, shortcuts and pending-state guards. Adapt `src/ui/metadata_panel.rs` and `src/chronology_ui.rs` to saved targets. |

Keep `loreforge-core` default features off in the UI. Reuse serde with float round trips, BTreeMap for deterministic output, native uuid, sha2, png, tempfile and same-file. Add only the used web-sys Canvas2D, path, bitmap/image and event bindings. Evaluate native-only `quick-xml` for streaming XML, `robust` for adaptive orientation, and `i_overlay` behind a checked integer adapter. These are candidates subject to the acceptance tests, license, MSRV, dependency audit and size gates. Use a packed bounds hierarchy built in core initially. Avoid adding a GIS stack, JS editor framework, standalone GPU runtime or second SVG DOM. Pin approved crates in Cargo.lock during implementation. A failed dependency trial blocks its capability until an equivalent implementation passes the same contracts.

### Worked integration check

In a disposable Sere Basin copy, upgrade the overview and select `present`. The Reed Compact traverses `v-11 → v-12`. The Vesper League closes its outer ring in reverse. Split at [357.5, 256], the midpoint of [355, 158] and [360, 354]. Both rings must use one new vertex, even when a name filter hides Vesper League. The area and perimeter of each territory stay unchanged to measurement tolerance. Its owner and article stay attached to the same target. The other era still has [310, 139] and [326, 364]. Undo, save, reopen and verify both original sequences. Then repeat with one participant locked and expect rejection before a journal write.
