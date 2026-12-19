# Implementation sequence and acceptance

[Design index](README.md) · Proposed gates, not measured editor results. Ship each stage behind an internal v2 capability switch until both readers and writers agree. Never write a public v2 file with incomplete support for required fields. Use disposable workspaces and local synthetic remotes.

## Roadmap

| Phase | Deliverable and dependency | Exit gate |
| --- | --- | --- |
| 0 · Establish the baseline | Record the existing release binary, WASM, memory and browser traces. Freeze v1 golden files, journals and Sere Basin target graph. Spike native predicate/overlay/XML adapters and Canvas2D on both WebViews. | Reproduce baseline commands below. Reject dependencies failing correctness, bounding or license checks. Stop before a format freeze if the dense fixture cannot fit. |
| 1 · Read and validate | Add strict version probe, model, pure transforms, full graph validator, catalog, v1 adapter and read-only migration preview. Replace direct v1 dependencies in chronology, Wiki picker, links, sample and Git tree checks. | Both formats enumerate and resolve across modules. Opening every fixture changes zero bytes. Malformed files isolate locally and block unsafe sync. No writer yet. |
| 2 · Recoverable editing core | Implement plans, lock/impact guards, immutable patches, checkpoints, atomic publication, draft sketches and saved-reference diff. Add scoped Tauri sessions, import staging and mixed-version Git preflight. | Fault injection, concurrent profile, undo/redo, rollback and remote tests pass. New blank and upgraded files restricted to test builds. |
| 3 · Usable map workspace | Implement camera, spatial index, bounded scene, tile queue, tree, inspector, focus mode, selection and full-precision picking. Wire existing marker, line, territory, measurement and binding flows. | Keyboard walkthrough, dated views, scale and memory gates on both platforms. No dependence on full-map IPC. |
| 4 · Drawing and geography | Pen, pencil, shape and node tools, groups, transforms, styles, locked references, promotion, shared boundaries, booleans, cuts and successor workflow. | Geometry differential suite, reversible plans, protected links, historical impact and all workflow examples pass. |
| 5 · SVG exchange | Add strict decoder, loss preview, bounded native export and visual comparison fixtures. Depends on accepted path, style and transaction semantics. | Fuzz, cancellation, no-network, strict reimport and reviewed-loss tests pass. Fail closed if decoder unavailable. |
| 6 · Release | Run combined workloads and installer, upgrade and recovery matrix. Update ATLAS.md, AUDIT.md, CHRONOLOGY.md, metadata guide and optional Atlas tutorial. Document collaborator compatibility warning. | Publish measurements by revision and platform with unresolved defects. Enable v2 creation only after all blocking gates pass. Retain dual read and v1 editing. |

If a gate fails, keep the v1 selection path, disable new v2 creation and preserve already-created v2 files, recovery and read-only export. Do not redirect v2 to a v1 writer. A rollback of application binaries requires restoring an isolated compatible workspace first.

## Test plan

Extend existing integration suites. Place additional tests in `core/tests/vector_*.rs`, native command mocks alongside `src-tauri/src/commands.rs`, and `tests/vector_browser_smoke.py`. Keep large generators and fuzz corpora out of installed assets. Persist seeds, smallest failing input, accepted-operation prefix and revision with each failure. Reproduce randomized failures using fixed test inputs.

| Area | Required oracle and failure cases |
| --- | --- |
| Schema and migration | Validate the example with Draft 2020-12 and typed Rust. Reject duplicate escaped keys, unknown kinds, unsupported versions, unsafe names, invalid UTF-8, bad numeric tokens, overflow, orphaned styles/vertices, cycles and every limit at −1/0/+1 relative to its boundary. Verify deterministic bytes, fractional f64 bits and ID stability. Keep compact v1 readable. Compare sample before/after excluding new raster item. Exercise clean, dirty, corrupt and missing journals, old clients, aborted conversion and reverse compatibility. |
| Geometry | Generate ≥10,000 seeded small cases nightly. Compare orientation and area with independent integer/rational oracles. Include slivers, touching corners, collinearity, very short edges, near-parallel segments, reflected winding, enclosed islands, nested holes, degenerate curves and high-coordinate cancellation. Check cubic split against direct evaluation, sampling deviations and tangent continuity. Compare incremental validation against full validation after every operation and inverse. |
| Topology and overlay | Use the [Sere Basin split](README.md) including reverse closure, hidden neighbor, locked neighbor, branching junction and invalid neighbor. Test repeated line uses and hole edges. For grid-aligned rectangles compare exact cell occupancy with an independent raster of unit cells. Assert union/intersection commutativity, A−A empty, A∪A=A, area identities, cut conservation, no orphan IDs and identical shared coordinates. Compare normalized geometry independently of generated IDs. Reject unsafe rounding and budget overruns with byte-identical pre-state. |
| Picking and rendering | Compare indexed hits, snaps, bounds and ordered visibility to brute force including long offscreen runs, labels, holes, transformed tiles and clipping. Compare full redraw with incremental redraw on the same engine. Check shared simplification at every LOD, dash continuity, device scale changes and pointer anchoring to <0.01 CSS px. Vary zoom while measuring and compare exact geometry hashes. |
| State and recovery | Random edit/undo/redo/save/reopen sequences against a full-snapshot test model. Test compacted history, stale request/plan/cursor, acknowledgment loss, whitespace rewrite, replaced checkpoint with same embedded token, same-length external changes, dropped sketch writes and a second profile. Kill before/after each write, sync, head swap, asset rename, map replace and clean checkpoint. Simulate short writes, full disk, revoked permission and Windows locks. Reopen to old or new complete state with all acknowledged draft data accounted for. |
| Relationships | Resolve existing `AtlasTarget` variants, nested properties, reusable templates, article rename, duplicate/missing identities and same-slug replacement. Try removal via undo, demotion, group deletion and fork cleanup. Include pending Timeline references, corrupt files, inactive ancestors, competing axes, gaps and half-open transitions. Verify Sere Basin at ticks 359/360 and 599/600. Repeat after rebuilding SQLite, changing workspace mid-request, sample reset and return. |
| Transport | Use bare remotes and independent clones for mixed versions, vector-only maps, multiple assets, replaced tile, malformed map, missing reference in an unchanged consumer, hidden index bits, ignored paths, modes, symlinks, case variants, unrelated staging, remote advancement and divergence. Compare HEAD, FETCH_HEAD, index and worktree before/after refused operations. Test permitted SSH/HTTPS separately against disposable private remotes. |
| SVG | Grammar, implicit repeats, relative commands, equivalent quadratic/cubic, terminal closure, transforms, viewBox origins, opacity, paint inheritance, text escaping and style reuse. Strict export → normalized reimport at q=0.5,1,4. Compare sampled geometry and paint order, use platform-specific snapshots with font and antialias tolerance. Include malformed XML, forbidden elements, entity declarations, encoded references, excessive nesting, huge counts and interrupted imports. Assert zero network, external resource reads, active DOM or saved changes on rejection. |
| Desktop and accessibility | Verify generation checks after picker return, binary tile responses, close guard, stale result discard, touchpad, external pointer release, IME and keyboard-only edit/undo/recovery. Test screen readers on both platforms, 100/125/150/200% scaling, 1120×760 and 1366×768, high contrast, offline launch, non-ASCII paths, upgrades and uninstall retaining data. |

For a quick schema check from `rust-app/` with Python jsonschema installed, run

```sh
python - <<'PY'
import json
from pathlib import Path
from jsonschema import Draft202012Validator
root = Path("docs/vector-editor")
schema = json.loads((root / "map-v2.schema.json").read_text(encoding="utf-8"))
Draft202012Validator.check_schema(schema)
Draft202012Validator(schema).validate(json.loads((root / "example-map.json").read_text(encoding="utf-8")))
PY
```

Keep [desktop CI](../../../.github/workflows/desktop.yml) and [existing build checks](../../README.md) including locked core, no-default-features core, mock IPC, native and wasm32 Clippy, formatting, Trunk and both browser suites. Add the schema check and small deterministic fixtures to CI. Run existing opt-in workloads separately.

```sh
cargo test --release --locked -p loreforge-core --test atlas -- --ignored --nocapture --test-threads=1
cargo test --release --locked -p loreforge-core --test chronology chronology_scale -- --ignored --nocapture
cargo test --release --locked -p loreforge-core --test integrated_scale -- --ignored --nocapture
LOREFORGE_ATLAS_SCALE=1 python tests/atlas_browser_smoke.py
```

Use a separate pinned nightly performance job. Run release checks with native IPC and installed builds. Mocked Chromium alone cannot close those gates.

## Workload and performance acceptance

The [earlier audit](../../AUDIT.md) reported a 98.7 ms labeled pan median versus 20.2 ms with labels off in a mocked Chromium workload and 451 ms for six journaled moves on a small multi-era map. These are different workloads from the gates below. The following are proposed targets for an 8 GB Core Ultra 5 125H class laptop, integrated graphics, SSD, AC power, 60 Hz, 1366×768, 100% scaling. Test Windows WebView2 and Linux WebKitGTK independently. Repeat interactions at 150% for regressions. macOS remains unverified until separately packaged and tested.

* **A · Compatibility.** Both Sere Basin maps, all 37 articles and chronology. Retain one v1 during upgrade, reopen, inspect historical targets, duplicate, split, undo and restore. Include the previous debug/release benchmark sizes for regressions.
* **B · Dense.** Blank 16,384² map, 30,000 independent ten-vertex roads across 12 layers. For i=0…29,999 and k=0…9 use [80(i mod 200)+4k,100 floor(i/200)+4(k mod 2)], layer i mod 12, distinct 16-hex vertex IDs and 32-hex feature IDs, short names and one labeled style. Run fitted then zoomed to a 2,048² region. Alternate 75 px pans, 1.25× zoom pairs and vertex drags. Record bytes on disk and peak encoded transaction size. Never quietly reduce the counts.
* **C · Mixed.** 10,000 markers, 5,000 eight-node rivers, 2,500 adjacent 4-node districts sharing a 51×51 lattice, 200 separated territories each with two holes, one 100,000-node sinuous coastline, 1,000 four-knot cubic contours and a low-compressibility 8,192×6,144 PNG traced at 40% opacity. Use deterministic seed 417. Add 10,000 historical records and 2,000 article bindings. Repeat zoom, dated selection and a split affecting both neighboring districts. Stress the raster queue separately at 16,384².
* **D · Limits.** Generate one case per cap, adversarial coincident boxes, million-reference repeated lines, long labels, interrupted saves and repeated large imports. A valid near-limit scene may refine progressively. A refused case must remain cancellable, diagnosed and non-destructive.

| Metric | Release threshold |
| --- | --- |
| A v1 overhead | No more than 10% regression in median open and save versus same revision with editor disabled. No change to saved bytes on read. |
| B/C cold open and recovery | p95 ≤5 s to useful overview, ≤10 s to complete editable indexed view, ≤10 s recovery with 32 MiB of patches. |
| B/C continuous motion | Warm pan/zoom p95 presented frame interval ≤33.4 ms, p99 ≤66.7 ms. First preview ≤50 ms p95, settled full visible geometry ≤750 ms p95 after release. Count missing frames. No persistent blank regions. |
| B/C interaction | Indexed hit or snap ≤25 ms p95 including IPC. Single-node durable edit ≤150 ms p95, undo/redo ≤200 ms p95. Shared four-way junction ≤250 ms p95. Historical selection ≤250 ms p95 to first correct frame. |
| B/C publication | Full Save ≤5 s p95. For two 5,000-point regular overlapping polygons offset half a radius, plan ≤2 s p95. Cancellation acknowledged within 250 ms outside the final atomic publication. |
| C raster | 8,192×6,144 import ≤10 s, native importer incremental peak ≤96 MiB. Enforce queue/cache limits throughout. |
| Memory | B/C peak incremental private memory over idle ≤512 MiB across native and WebView process tree, total ≤1 GiB. After 20 open/close cycles retained growth ≤32 MiB after settling. No unbounded request or handle growth. |
| Package | Compare locked release builds with identical toolchain and flags. Added compressed installer ≤3 MiB, raw WASM ≤750 KiB increase. No native-only XML, SQLite, PNG or overlay engine linked into WASM. Exceeding a gate requires profiling and a reviewed ADR before changing the threshold. |

Use 20 independent cold opens with documented cache state, five warmups and at least 100 observations per timed interaction, three 60-second motion traces per platform. Report nearest-rank p50/p95/p99, worst run, hardware, power mode, OS, WebView, build SHA, fixture digest and cache state. Use OS presentation traces for frame intervals. Record JS callbacks separately. Measure native and renderer memory together, avoiding double-counted shared pages. Log queue length, cache estimates, bytes over IPC, missed frames, cancellation and time to final detail. Release requires passing each platform separately. No timing budget permits a lost edit, false successful save, omitted feature or invalid graph.
