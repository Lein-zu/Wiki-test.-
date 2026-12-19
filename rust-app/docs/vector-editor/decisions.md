# Architectural decision records

[Design index](README.md) · All records are proposed for v2. Revisit with evidence from the [delivery gates](delivery.md). None records a shipped capability.

## ADR 01 · One map, one geometry owner

**Context.** Atlas features already have topology and stable scoped addresses. Storing an editable SVG beside each territory creates two answers to a border edit. An SVG-only file would require private extensions for shared vertices, feature identity, validity and asset checks.

**Decision.** One versioned Atlas JSON map owns artwork and feature records. An item changes role in place. SVG provides controlled import, export and a transient gesture overlay. SQLite and scene buffers are disposable projections.

**Cost.** An exported drawing cannot reconstruct the world. Share the workspace for collaborative editing. Reconsider an additional interchange profile only with explicit identity mapping and a validated conflict policy.

## ADR 02 · A bounded file per map

**Context.** V1 has one atomic publication path, but the 4 MiB byte ceiling dominates dense data. Sharding by layer would split shared edges across files. Per-object files increase Git enumeration and make cross-record publication harder.

**Decision.** Retain the paths, use a 64 MiB ceiling for v2, exact-byte revisions and a single atomic replacement. Keep asset pyramids immutable and publish them first. Use typed version dispatch and explicit opt-in conversion.

**Cost.** Save and sync process whole map blobs. Simultaneous edits to a large ordered array may conflict. If workloads B/C miss publication or memory gates after profiling, evaluate an immutable chunk manifest with one atomic root in a separate format proposal. Never silently shard a v2 file.

## ADR 03 · Curves in artwork, shared straight segments in geography

**Context.** A reversed pair of IDs already encodes adjacency. Analytic shared curves would require edge IDs, parameter intervals, curved containment, intersections and a new measurement model.

**Decision.** Keep analytic cubic artwork until reviewed promotion. Use bounded tessellation, explicit holes/parts and the existing shared-pair model for geography. Use robust signs for validation and an explicit grid only for overlay. Scope a planar partition to requested operations. Allow independent overlapping claims.

**Cost.** Promoted curves lose live handles and may gain many vertices. Precise operations can refuse a near-degenerate case. Revisit curved semantic edges only with reversible topology, shared-edge subdivision, area and historical migration tests.

## ADR 04 · Identity survives drawing changes

**Context.** Wiki properties and Timeline already use era-scoped targets. Replacing targets with SVG IDs or copying chronology into map metadata could silently change earlier views.

**Decision.** Preserve the current target algebra and use the item key as feature key. Change ownership through chronology. Create separate successor shapes for changed borders. Warn on impact even when an ID survives. Layer validity governs decorative history.

**Cost.** Forked eras and successor graphs use additional space. There is no universal cross-era identity. Link versions through an article and dates. Introduce a lineage concept only after defining branching, deletion and conflict semantics for it.

## ADR 05 · Hybrid WebView rendering

**Context.** The existing SVG viewport is easy to inspect but dense labeled scenes were expensive in the audit. A native GPU layer brings platform, surface, packaging and device-loss work before a bottleneck is measured.

**Decision.** Use a single Canvas2D composition pipeline for ordered v2 artwork and tiles. Keep a bounded generated SVG interaction layer and accessible HTML controls. Use full geometry for selection and derived LOD for display. Keep v1 SVG intact.

**Cost.** Atlas must own hit testing, accessibility and dirty redraws. If measured CPU painting dominates after culling, prototype WebGL2 behind the scene packet interface with Canvas fallback and context-loss tests. Benchmark before approving another runtime.

## ADR 06 · Native validated sessions and reversible operations

**Context.** Full MapDoc IPC and snapshot journals multiply memory per edit. A pure command log replaying the latest geometry implementation risks different results after an upgrade.

**Decision.** Use revision-bound plans, immutable checkpoints and exact before/after patches. Store recovery locally, separate from authored maps. One user gesture has one undo boundary. Do expensive work on immutable snapshots and recheck mutable state under the workspace lock.

**Cost.** Recovery formats and compaction need crash testing. Bound local storage and retain verified generations. If replay changes, add a versioned local reader before retiring a writer. Never require a working cache to open saved maps.

## ADR 07 · Guard references without a distributed transaction

**Context.** Markdown, chronology and Atlas have independent saves and Git scopes. File renames cannot atomically commit all three together. A clean textual Git merge can still damage topology.

**Decision.** Validate each directional dependency against saved data, block destructive changes against saved and pending consumers, save providers first and remove them last. Use a resumable receipt for historical workflows. Check graph deltas against actual Git objects. Keep guarded fast-forward sync and human resolution of divergent branches.

**Cost.** A failed second save can leave a harmless extra marker or an undated feature requiring review. External writers can race final file checks. Cross-profile coordination, unsupported external metadata and semantic intent after manual ID reuse remain limitations. Consider a workspace transaction manifest only if real partial-workflow failures justify a format change.

## ADR 08 · Restricted, typed SVG exchange

**Context.** An XML drawing may contain active references, CSS or expensive expansion. General browser rendering cannot provide the topology or resource bounds needed here.

**Decision.** Decode a small explicit profile natively with no network or resource resolver. Build a typed candidate and a loss report. Emit fresh escaped XML. Treat every imported ID as untrusted. Never infer article bindings.

**Cost.** Many exports from general illustration tools need simplification. Embedded raster data, arbitrary fonts and filters remain unsupported. Expand one feature at a time with hostile-input, fidelity and memory tests.

## Outstanding verification and ownership

| Unresolved item | Owner, required evidence and fallback |
| --- | --- |
| Exact predicate and overlay crate versions, arithmetic range, licensing, bounded allocation | Core maintainers before phase 1. Run range and differential trials. Reject unsupported jobs until an adapter passes. |
| Real process memory, WebView acceleration, text metrics and package increase | UI and release maintainers before phase 3 exit. Measure the two target WebViews. Keep Canvas2D, reduce caches and remeasure before considering GPU work. |
| Windows directory replacement and recovery under power interruption | Storage maintainers before phase 6. Run native fault tests, document residual filesystem guarantees and require verified backups for conversion. |
| Input coverage from actual map-authoring programs | Exchange maintainer before phase 5 exit. Gather permissioned sanitized samples and record rejected features. Keep strict mode as default. |
| macOS packaging, geodesic coordinates, automatic tracing, arbitrary SVG effects, asset collection and automatic concurrent merge | Deferred beyond v2. No compatibility or support claim until separately designed and tested. |
