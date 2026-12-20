# Loreforge desktop engineering audit

## Phase 4 · Meridian Pastel · December 20, 2026

Audited the design branch at 09f484168f6c79457dc88b662b24e2fb25b228e6. See the [final design audit](../docs/design/FINAL_DESIGN_AUDIT.md) and [performance evidence](../docs/design/PERFORMANCE_RESULTS.md). **Keep the desktop build in preview.** Previous native results below belong to the revisions named there.

- Editor now serializes close-guard updates, resamples after completion, retries one failed update and retains a separate failure warning. There is still a delivery interval before native acknowledgement. Kill, crash and failed IPC cannot guarantee recovery of unsaved Wiki text.
- Pending vector plans block replacement and workspace navigation independently of durable sketch recovery. Apply and Cancel retain their existing receipt path. Control shortcuts no longer fall through to letter tools. The vector inspector uses one visibility source, with a temporary control in fullscreen.
- Hidden work skips raster tile enumeration, feature drawing, handle and sketch generation, Timeline visible rows and collapsed Wiki mention resolution. On return raster tiles may need fresh requests. Measure this tradeoff. No changes to core, Tauri, storage, permissions, dependencies, cache sizes, refitting, Git or the fixture content.
- The command dialog tracks the invoking control, excludes the mounted background from focus, exposes keyboard selection feedback and uses a cleaned-up window listener. Scope and verify these behaviors in the three release-WASM smoke tests. Browser bridges cannot establish native keyboard or close interception behavior.
- Node layout policy and production token checks passed locally, as did Python syntax and the pinned SVG audit. Cargo, Trunk, Chromium and the compiled vector bridge were unavailable. Run locked tests, lint, packaging, actual WebView interactions and paired profiling before release.

## Vector editor stabilization · December 20, 2026

The editor remains an engineering preview. The desktop command path is much faster, but a 30,000-road edit still exceeded the 50 ms target at the median. The original functional API has no demonstrated speedup. See the [implementation record](docs/vector-editor/implementation.md) for the wire contract and [drawing guide](VECTOR.md) for the user workflow.

| Revision | Scope |
| --- | --- |
| [886e363](https://github.com/Lein-zu/Wiki-test.-/commit/886e363da807525de18d5e32e8278340ade4c340) | Audited baseline |
| [8502291](https://github.com/Lein-zu/Wiki-test.-/commit/8502291c692bf83a75b6460242b7b98a5ec245e4) | Resident vertex plans, history, recovery replay and profiling harness |
| [ab37aae](https://github.com/Lein-zu/Wiki-test.-/commit/ab37aae7b203095ffffbc2fad178dfeb872cc23c) | Spatial refitting, gesture overlay, save, SVG review and integration coverage |
| [d70e376](https://github.com/Lein-zu/Wiki-test.-/commit/d70e3760b0bba22acaaa852a6969cd575f3d0062) | Tauri shared-vertex receipt test and verified installer source |

### Reproduction and root causes

Linux x86-64 sandbox, Intel Xeon Platinum 8573C, nine logical processors visible, Rust 1.100.1, default release flags and locked dependencies. Shared host, no frequency pinning or disk cache flush. Times below are local measurements, separate from the CI runners.

Before changing production code I ran the original B workload. The 35,318,180-byte map contains 30,000 semantic roads, 300,000 vertices and twelve layers. The earlier 2.40 s, 464 ms, 1.77 s and 228 MiB figures came from another run. In this environment the original benchmark gave the following results. Each column is a single run.

| B workload | Before | After |
| --- | ---: | ---: |
| Parse and validate | 967 ms | 924 ms |
| Tree build | 169 ms | 203 ms |
| Functional move returning a full second map | 685 ms | 726 ms |
| Encode including validation | 546 ms | 852 ms |
| Peak process RSS | 227.7 MiB | 227.0 MiB |

The functional API still clones the map and validates the result. The final sample was slower for tree construction, movement and encoding. Repeat post-change runs ranged from 478 to 772 ms for the move. The query distribution in the final B run was 9.95, 12.51 and 167.26 µs at p50, p95 and p99. The returned UTF-8 change serialized to 45 bytes. A small reply did not imply a cheap edit.

The separate command benchmark calls the same workspace service as Tauri. On the unchanged backend, the first Plan took 2,404 ms and Apply took 2,551 ms. Standalone measurements on this fixture were 390 ms to clone, 356 ms to validate and 617 ms to validate and encode. Those operations overlap and should not be summed. Both phases reconstructed the map and repeated global work. Recovery hashed the full map twice per patch. Once history was full, every subsequent edit rewrote the checkpoint. The UI rebuilt its spatial tree on each revision and subscribed the main canvas to transient gesture changes.

### Corrections and safety boundaries

* One disposable workspace session handles native vertex plans, recent undo and redo, and explicit saves. It checks every owner, including hidden objects and inherited locks. The proposal restores the original point. Incident lines are validated locally. A territorial move rechecks all territorial rings because changing an extent can change the global sweep budget.
* Apply requires a single-use receipt and checks the exact disk content and recovery head. For canonical maps between 1 and 40 MiB, one temporary copy of the base enables direct byte comparisons. Other cases use a streamed digest. A scoped worker computes the proposed digest concurrently for large maps. In successive exploratory 100-edit runs the resident implementation measured 111 ms median, concurrent checks 81 ms, then direct comparison 64 ms. These runs document iteration on a shared host without isolating the causal contribution of each change.
* Recovery verifies content-addressed blobs, links, inverse bytes, final checksum, canonical encoding and document invariants. Compaction at the count limit folds 17 entries and retains 48 recent inverses, subject to the byte budget. General edits derive the inverse from the removed bytes of one diff. Presentation edits skip orphan pruning. Explicit Save still validates the full map and external dependencies. Failed operations drop the disposable cache. Activation clears plans and cached state.
* A vertex delta identifies the era, before and after coordinates and sorted owner IDs. Only a matching revision can refit spatial leaves and their ancestors. A mismatch rebuilds the tree. A transparent canvas handles pointer feedback. Slow pencil strokes now measure distance from the last accepted knot. Linear paths avoid a per-edge subdivision allocation. Historical filtering uses ordered lookups.

### Command measurements

The first edit below includes the initial durable checkpoint. Each entry is one observation from the same fixture generator and release configuration, rounded to milliseconds. The two smaller post-change first-edit samples come from the preceding isolated run of the resident path. The Open column uses the final run. It includes Plan and Apply without human review time, transport, frontend installation or explicit Save.

| Roads | Open before / after | First edit before / after |
| ---: | ---: | ---: |
| 100 | 5.68 / 4.95 | 24.62 / 7.29 |
| 1,000 | 42.68 / 20.42 | 185.54 / 19.42 |
| 10,000 | 497.70 / 489.69 | 1,544.96 / 64.30 |
| 30,000 | 1,174.56 / 1,245.99 | 4,954.82 / 293.62 |

The post-change session used 100 edits per process, including checkpoint rotations. Quantiles use nearest ranks. CPU is process user plus system ticks at 100 Hz divided by wall time, as a percentage of one logical processor. Worker concurrency can exceed 100%. Peak RSS includes fixture creation, a simulated client string, recovery and Save. It excludes the desktop shell.

| Roads | Median ms | p95 ms | p99 ms | Max ms | CPU | Peak MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 3.54 | 6.27 | 7.91 | 8.78 | 23% | 7.6 |
| 1,000 | 4.70 | 6.96 | 12.85 | 16.77 | 31% | 15.1 |
| 10,000 | 23.85 | 42.99 | 86.20 | 242.31 | 97% | 104.5 |
| 30,000 | 67.90 | 152.33 | 337.93 | 409.75 | 112% | 254.4 |

| Roads | Parse ms | Index ms | Undo ms | Redo ms | Restart ms | Save ms |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 3.75 | 0.15 | 2.75 | 1.89 | 5.47 | 10.17 |
| 1,000 | 12.45 | 1.89 | 3.85 | 3.54 | 21.27 | 33.30 |
| 10,000 | 157.07 | 37.40 | 37.63 | 54.37 | 357.27 | 705.02 |
| 30,000 | 660.14 | 142.58 | 111.05 | 96.01 | 1,343.13 | 1,935.68 |

The longer baseline replay yielded 29.18/49.37/89.43 ms at 100 roads and 319.86/562.10/620.04 ms at 1,000 roads for median/p95/p99. At 10,000 roads the 65th edit took 4.86 s. The session was interrupted before complete pre-change distributions for the two largest sizes could be retained. The original 30,000-road one-edit run recorded undo 2,303 ms, redo 2,090 ms, restart 1,193 ms, Save 3,088 ms and 325.8 MiB peak. Its history was shorter than in the table.

On the final 30,000-road run the 65th edit took 410 ms as the journal folded older history. The 100th took 44 ms. Full candidate hashing, disk comparison, locating the vertex row and scanning owners still scale with document size. Checkpoint writes and file sync block the writer. Mutex wait time was not separately instrumented. The original kernel passed the memory goal. The full workspace exercise missed it by 4.4 MiB. Next priorities are measured incidence and offset indexes, the versioned digest tree in the transaction design and bounded checkpoint work. Never replace exact content checks with timestamps alone.

Two adjacent territories sharing 1,500 edges measured 13.83/16.85/20.60 ms with a 106.70 ms maximum across 100 committed moves. An overlapping query and exact tests of all 10,000 coincident lines took 29.42 ms. The 30,000-object decorative fixture took 693 ms to parse, 78 ms to index and 152 ms for one functional transform. The 100,000-item case verified rejection at the existing 50,000-item cap. No editing claim is made above that cap.

### Frontend and integration evidence

The local Playwright run used headless Chromium 158.0.8127.0 at 1120 × 760 with release WASM, wasm-bindgen 0.2.130 and the project stylesheet. A temporary native Rust workspace serviced the interaction tests. The surrounding shell was mocked. The separate rendering phase supplied 30,000 decorative paths from JavaScript.

* The time to reach 30,000 stroke calls was 1,814 ms. Fitted pan callback intervals measured 16.7/16.7/16.8 ms at median/p95/p99. Zoomed pan measured 16.7/16.8/16.8 ms, maximum 33.3 ms.
* The rectangle drag produced 105 overlay previews with zero underlying path strokes. After five warmups, 100 requestAnimationFrame intervals measured 16.7/16.8/16.8 ms. This measured callback spacing around dispatched movements. It cannot establish native frame presentation, sustained freehand latency or input-to-photon delay.
* At the final sample, proportional set sizes in KiB were 338,396 renderer, 43,078 browser, 30,316 GPU and 26,304 network service. Renderer CPU time was 8.28 seconds over the smoke process lifetime. The browser contains synthetic data and instrumentation. Adding this to the independent Rust peak would give a misleading total.

Regression tests compare refitted queries against full rebuilds. They cover inherited locks, same-size external writes, invalid coordinates, 85 shared moves with undo and redo, compaction, restart, stale receipts after workspace switching, sample upgrades, timeline-protected deletion, article rename and a local Git fast-forward with a changed shared vertex. Existing suites exercise holes, disconnected regions, Boolean identities, affine round trips, typed properties, raster coexistence, concurrent writers and corrupt sketches. Chromium exercised inserting and moving a shared node, undo, promotion, saving, nested layers, Bézier drawing and sketch restoration. Live remote sync and all possible cross-module deletion sequences were not exercised.

Inkscape 1.4 Plain SVG output exercised nested transforms, opacity, a titled cubic path and a four-span ellipse approximation. Graphviz 2.42.4 output was refused for its DTD. Both files are regression fixtures. Review mode reports flattening, approximations and omitted descriptions or comments. Unsupported CSS, scripts, clipping, images, patterns and text direction overrides fail explicitly. SVG is visual interchange. Properties, shared topology, article IDs, layers and event links require Atlas JSON. Full application interoperability and per-element loss reports remain open.

### Reproduction

Run from `rust-app`. Each workload should have its own process. For the original implementation use the baseline checkout with only the test harness copied over. Replace the section from `fn dense_semantic_roads` through EOF with the corresponding section of the tested integration test ending just before `fn move_plan`. Exclude new API tests. Run the new border workload on the current tree only.

```sh
cargo test --locked --release -p loreforge-core --test vector dense_semantic_roads -- --ignored --nocapture
cargo test --locked --release -p loreforge-core --test vector roads -- --ignored --nocapture
cargo test --locked --release -p loreforge-core --test vector dense_border_and_overlap -- --ignored --nocapture
for n in 100 1000 10000 30000
do
    PROFILE_N=$n REPS=100 cargo test --locked --release -p loreforge-core --test vector desktop_route -- --ignored --nocapture
done
cargo build --locked -p loreforge-core --example vector_bridge
trunk build --release --locked
LOREFORGE_VECTOR_BENCH=1 python3 tests/vector_browser_smoke.py
```

The service harness opens a temporary file, moves the second node of roads spaced by a deterministic stride of 7,919, undoes and redoes one change, drops the service, compares the exact recovered bytes on reopen, then saves and compares disk bytes. Use REPS=1 for the original first-edit profile. The optional browser profile requires Playwright and Chromium. The local run used a manually assembled wasm-bindgen build. The initial harness omitted the stylesheet and timed out on an Atlas control. Loading the project stylesheet fixed the harness. The packaged CI run uses Trunk.

### Verification and distributions

[Actions run 50549675516](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50549675516) passed all four jobs on d70e376. Both desktop runners passed formatting, strict Clippy, 100 core tests, three no-default-feature library tests and five Tauri mock-runtime IPC tests, including the new shared-vertex receipt test. Linux also passed the Atlas, vector and chronology Chromium tests. Four ignored vector workloads ran separately locally. RustSec passed with two unmaintained dependency warnings, paste and proc-macro-error2. The compiler also flagged future incompatibility in proc-macro-error2 2.0.1.

I downloaded both CI artifacts, checked the archive SHA-256 against GitHub and tested ZIP integrity. The table gives the SHA-256 of the extracted installer files. Links require GitHub access and expire under artifact retention rules.

| Package | Bytes | SHA-256 |
| --- | ---: | --- |
| [Loreforge_0.2.0_x64-setup.exe](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50549675516/artifacts/17337275687) | 5,470,527 | `f1e852b9de8bbfa1782d0e01e27771335426512ef7c6c135a7745f83a41fd62e` |
| [Loreforge_0.2.0_amd64.deb](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50549675516/artifacts/17336041010) | 7,834,324 | `da19e2770dfa1497abad5b5f5847ba609585fb63fca32569f92220c6ee8a74ae` |

The Windows archive contains an NSIS installer. The Debian package identifies itself as loreforge 0.2.0 amd64 and contains the x86-64 ELF application. Neither installer was run. Local Unix socket creation was denied, preventing an isolated native display. Native interaction, file dialogs, installed-app WebView memory, total application memory, physical power interruption and long-duration hardware testing remain unverified. Structural edits still rebuild large portions of the document, the WebAssembly preview still clones a typed map, and a global service lock still covers expensive operations. Future synchronization and MCP clients must use the revision, recovery and generation checks. This work added no provider, remote transport or application redesign.

## Integrated vector Atlas preview · December 19, 2026

The [implementation record](docs/vector-editor/implementation.md) tracks differences from the release architecture. [User instructions](VECTOR.md) cover practice, drawing, file boundaries and recovery. This verification covers the opt-in editor at [039d110](https://github.com/Lein-zu/Wiki-test.-/commit/039d11089fcdfff54ab19679652ab09c10e07035). The original v1 workflow remains available.

### Changes and regression coverage

- Kept one authoritative map per ID. Tested v1 conversion, preservation of the other era, shared-edge splitting, sample links and blocked deletion. Exercised v2 alongside raster assets in a scoped Git commit and fast-forward into a second local repository.
- Added generated transform, overlay and history checks. The area tests use 64 seeded overlap widths across union, subtraction and intersection. Other cases cover disconnected regions with holes, invalid crossings, locks, cut area, curve splitting, winding and fill selection. The first browser pass exposed a category carried between objects. Decorative selection now resets the suggested category.
- Checked single-use plans, stale revisions, interrupted recovery, damaged sketches, conflict copies and refusal to overwrite existing exports. SVG tests verify a supported quadratic/cubic, gradient, opacity, text and dash round trip and rejection of active content, malformed structures, large numeric tokens and external resource requests. This does not establish general SVG compatibility.
- Passed locked Rust suites on Linux with 94 core tests including 14 vector tests, 3 no-default-feature library tests and 4 desktop command tests. The no-default-feature tests repeat a subset under a different feature set. The initial run excluded six ignored scale tests. The additional 12-layer benchmark brings that count to seven. Ran both vector release workloads explicitly. Formatting and both CI Clippy targets passed with warnings denied. Cargo flagged future incompatibility in transitive proc-macro-error2 2.0.1.
- The Atlas v1 and chronology smoke tests used mocked IPC. The new Playwright smoke uses a disposable Workspaces instance for Atlas requests and mocks the surrounding shell. It exercises selection, preview cancellation, shared-edge insertion, undo, creation, promotion, measurement display, redo, save, map switching and unfinished-path recovery. The expanded local run also creates a nested layer, applies a dashed style and saves an open Bézier path. Native file dialogs, desktop rendering and assistive technology need separate testing.
- Local cargo-audit 0.23.0 and the [GitHub dependency job](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50517693849/job/155875807196) loaded 1,663 advisories for 489 locked dependencies. Both reported two allowed unmaintained-crate warnings, paste 1.0.15 (RUSTSEC-2024-0436) and proc-macro-error2 2.0.1 (RUSTSEC-2026-0173). No vulnerability failure was reported.
- The local locked Linux release build passed with Rust 1.100.1, Trunk 0.21.14, wasm-bindgen 0.2.130 and tauri-cli 2.13.1. Ran `cargo tauri build --bundles deb -- --locked`. Extracted the 7.46 MiB amd64 Debian bundle and verified the executable, launcher and declared GTK/WebKit dependencies. All three browser smoke suites passed on the Trunk distribution. No installation on a clean machine or native GUI run was performed.
- All four jobs in the [desktop workflow](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50517693849) passed at 039d110. GitHub produced [Windows x64 NSIS](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50517693849/artifacts/17323528676) and [Linux amd64 Debian](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50517693849/artifacts/17322479381) packages, 5.18 and 7.43 MiB respectively. Linux CI also ran the browser tests. The follow-up commit adds the extended tests and this audit without changing the application.

### Reproduction and measurements

Run from rust-app after building the release UI. Point LOREFORGE_BROWSER_EXECUTABLE at a local Chromium executable if needed.

```sh
cargo test --locked -p loreforge-core
cargo test --locked -p loreforge-core --no-default-features --lib
cargo test --locked -p loreforge
cargo test --locked --release -p loreforge-core --test vector roads -- --ignored --nocapture
cargo test --locked --release -p loreforge-core --test vector dense_semantic_roads -- --ignored --nocapture
cargo build --locked -p loreforge-core --example vector_bridge
python3 tests/atlas_browser_smoke.py
python3 tests/chronology_browser_smoke.py
LOREFORGE_VECTOR_BENCH=1 python3 tests/vector_browser_smoke.py
```

One native release run on the shared Linux worker used 30,000 ten-knot decorative roads, one layer, no labels, 12,000 × 8,000 map units. The canonical document occupied 38,355,089 bytes. Encoding took 284.06 ms, parsing with validation 1,467.64 ms, indexing 88.79 ms and 100 queries returning 35,700 total hits 0.707 ms. A one-road transform including candidate cloning and validation took 385.77 ms. Peak process RSS was 138,768 KiB. These figures exclude the renderer, disk save and IPC. Editing latency remains a release blocker.

The follow-up native workload uses the full B geometry of 30,000 semantic roads, 300,000 individually keyed vertices, 12 layers, one labeled style and a 16,384² extent. The 35,318,180-byte document encoded in 1.653 s, parsed and validated in 2.405 s and indexed in 464.35 ms. Across 100 sliding 2,048² queries after five warmups, p50 / p95 / p99 were 9.874 / 16.217 / 423.306 µs. One move of a single vertex took 1.770 s in the candidate edit path. The resulting forward byte splice serialized to 45 bytes. This excludes the preview envelope, journal and return trip. Peak process RSS was 233,108 KiB including the index, document copies and serialization buffers. Other jobs ran concurrently. The measurements justify prioritizing persistent native state and affected-object validation.

A separate Chromium run used a synthetic equivalent of the single-layer drawing with release WASM at 1120 × 760. The test measures requestAnimationFrame callback intervals, with five warmups and 100 alternating 32-pixel moves per view. The full extent fits in the initial viewport. Zoom uses ten 1.25× steps. Counting strokes adds overhead. Other builds were active, so these observations should not be extrapolated to laptop performance.

| Run | First drawing callback, ms | Fitted p50 / p95 / p99 / max, ms | Zoomed p50 / p95 / p99 / max, ms |
| --- | ---: | --- | --- |
| Before dense canvas cache | 10,883.8 | 1250 / 4766.5 / 6816.4 / 8299.6 | 116.6 / 250.1 / 499.9 / 500.1 |
| With bounded surface reuse | 3153.9 | 16.7 / 33.4 / 66.6 / 66.7 | 16.7 / 49.9 / 66.6 / 116.7 |
| Repeat on final editor code | 2311.6 | 16.7 / 16.8 / 33.3 / 33.3 | 16.7 / 16.7 / 16.8 / 83.4 |
| Final Trunk distribution | 1392.1 | 16.7 / 33.4 / 50 / 50.1 | 16.7 / 16.8 / 33.4 / 50 |

The second run reused an overscanned surface for short pans. Stroke counts were 3,259,924 before caching and 31,560 in the next two runs. The final Trunk run recorded 61,560 calls. Crossing cache boundaries, sustained travel, active selections, label density, dated layers and raster streaming can behave differently. None of these runs is a presentation trace, a cold-load distribution or the specified 12-layer reference workload. The [release matrix](docs/vector-editor/delivery.md) remains open.

## Wiki, metadata and onboarding audit · December 18, 2026

**Decision — continue development on backed-up workspaces.** The corrected
version passes the core and browser checks below. Hold stable distribution
until desktop installers, real private-repository transport, interrupted
writes and first-use workflows have been exercised on target machines.

The baseline was [11fb57ce](https://github.com/Lein-zu/Wiki-test.-/commit/11fb57ce09aa137abdab67e46710ce9e544489f2).
Review covered the repository inventory, contributor handoff, earlier audits,
workspace specifications, Git history, core storage, Leptos views, Tauri
commands, tests and bundled fixture. The legacy HTML reference is unchanged.
All generated worlds, article edits and Git transport fixtures used temporary
directories. No change to portable schema versions or runtime dependencies.

### Defects and corrective actions

| Severity | Failure and consequence | Correction and evidence |
| --- | --- | --- |
| High | A prose-only replacement could discard an unterminated header. Duplicate JSON keys and oversized integer literals could silently lose data during an unrelated structured edit. | Reject ambiguous or lossy JSON in article, template registry and typed input parsing. Preserve UTF-8 BOM and prose line endings. Test escaped duplicate keys inside arrays, integer boundaries, deep lists, external corruption, unknown fields and byte-preserving refusal. |
| High | Marker-shaped lines in fenced examples could claim another article's identity or disappear when copying a draft. Cached slugs could open a replacement file. | Only recognize standalone Markdown HTML comments for IDs and aliases. Require valid explicit targets and verify a stable route against unique Markdown ownership and the body actually opened. Wiki, history, Atlas and Timeline share that check. Reject a move or binding when an unfinished block hides the new marker. |
| High | Deleting a feature or changing a calendar could invalidate Wiki properties. A newly linked article could disappear between draft creation and publication. | Before destructive changes, inspect saved article and template properties recursively, even after external edits. Protect previously valid civil dates and calendar IDs. On Atlas and Timeline save, check newly introduced article IDs in one disk pass and recheck new Timeline map links. A failed save keeps the recovery journal. Tests cover a recovery across restart, external replacement, repair and retry. |
| High | Returning from the sample could follow a redirected regular workspace. Git push omitted the incoming Markdown checks. A fast-forward could remove the last article, an entire Atlas or a bound ID. | Verify the original canonical return path. Apply tree preflight in both directions. Reject unreadable changed metadata, duplicate claims and lost IDs while allowing a transfer to a new path. Local commit validation also checks metadata and identity uniqueness. Git tests use real local repositories, including move, copy, deletion, dirty tree and divergent histories. |
| Medium | Backlinks decoded every summary and resolved every edge per query. A one-file move rebuilt the entire workspace. Preview and mentions rebuilt separate maps while typing. | Share normalized lookup keys across preview and SQLite. Index owners and incoming sources, exclude conflicting keys, and update the moved article in one SQLite transaction. Reuse the UI lookup and avoid transferring the complete metadata index on each search. Compare a generated 48-article graph with the preview resolver before and after reconstruction. |
| Medium | A known read-only file could cause a partial bulk edit. Renamed tags could leave invisible filters. Redirect validation repeated long chains. | Preflight changed files, preserve the operation outcome across reload errors, clear vanished selections and filters, reject moves beneath the same path, and reuse checked redirect paths. Filter operands are parsed once per type. Multi-file edits remain individually atomic and retryable. |
| Medium | Completion could overwrite display text or appear in examples. The date picker exposed an internal year zero in Bell Reckoning. Calendar data could remain stale after save. | Preserve a completed link's label and handle escaped openings, UTF-16 offsets, metadata and code. Convert the actual rule anchor through the calendar engine, then refresh saved calendar choices. Tests include emoji, accents and Bell year 1. |
| Medium | The tutorial remembered dismissal alone. On first implementing resume, Chromium exposed a mismatch between the restored content and selected option. | Persist and bound-check the topic number, initialize the selected option, retain contextual entry and test skip, reload, resume, restart, reset cancellation and return. The guide explains memory-only Wiki drafts and missing IDs. |

### Persistence and scope

Markdown, registry JSON, map documents and assets, and chronology JSON remain
authoritative. The in-memory SQLite connection is recreated on open. Refresh
rebuilds FTS, summaries, property entries, name claims and edges from files.
An index failure after an atomic save marks the projection dirty. Recovery
tests exercise malformed articles, stale expected contents and ignored disk
database files. No disk SQLite migration or automatic rewrite is required.

The sample's 37 articles were parsed and checked for resolved links, inbound
sources, tags and typed references. Both map pyramids, distances and areas,
article identities, two calendar epochs, overlap, alternative history and the
lock transition at ticks 599/600 were exercised. Reset creates a separate
copy with separate journals. Tests retain the real workspace, old copy and
drafts. There is no recursive sample deletion operation.

### Measurements

Linux x86-64 sandbox, Xeon Platinum 8573C, Rust 1.100.1, release core.
Reproduce from the Rust workspace with
`cargo test --release --locked -p loreforge-core --test integrated_scale -- --ignored --nocapture`.
The fixture extends Sere Basin to each total below. It adds 300 hierarchical
tags, 2,000 markers and 2,000 events. Each generated dock has 12 prose links,
two tags and three typed properties, including a stable country ID. The
10,000-article case adds 119,556 prose links and 29,889 properties.
The move from reed-compact to reed-union checks every generated source, the
stable owner, both saved document values and equality after a full rebuild.

| Core operation | 1,000 articles | 10,000 articles |
| --- | ---: | ---: |
| Reopen profile and sample, build fresh SQLite index, ms | 86.06 | 1,197.45 |
| FTS phrase matching every dock, median / p95 ms | 1.708 / 2.174 | 20.248 / 22.450 |
| Two tags and numeric predicate, median / p95 ms | 0.465 / 0.606 | 6.024 / 9.302 |
| Dock 99 autocomplete, up to 12 matches, median / p95 ms | 0.055 / 0.095 | 0.659 / 1.019 |
| Country backlinks, median / p95 ms | 1.228 / 1.510 | 13.469 / 15.977 |
| Read, append, atomic save and index update, median / p95 ms | 1.425 / 2.599 | 1.749 / 10.798 |
| Single country move with incremental index, ms | 1.40 | 2.52 |
| Process high-water RSS, KiB | 24,784 | 120,260 |

Queries and saves use 31 samples per size. Open and move are single observations
with warm filesystem caches. RSS includes fixture generation, the catalog,
maps, events and the metadata index, cumulative within one test process.
These timings exclude WebView startup, IPC, UI layout and real transport.
The baseline with the same workload took 114.519 ms median for 10,000-article
backlinks and 1,011.84 ms for the move, with peak RSS 114,744 KiB. The reverse
index costs memory. A concurrent build and browser run produced a 22.641 ms
backlink median and 5.00 ms move on the corrected version. Use the isolated
results above as observations, not performance guarantees.

### Verification and open work

- Passed 80 default core tests, 3 storage-disabled unit tests and all five
  separately invoked release workloads. These include generated calendar
  and range-query oracles, the integrated workload, 8,192 × 6,144 raster
  import, geometry recovery and chronology up to 100,000 events.
- Passed locked WASM compilation, workspace formatting, core all-target and
  WASM Clippy with warnings denied. Both headless Chromium suites passed on
  the debug WASM build with mocked Tauri IPC. The 10,003-event browser check
  recorded 16.6 ms median and 16.9 ms p95 across 20 pans.
- Cargo Audit 0.23.0 scanned 476 dependencies against 1,662 advisories.
  No reported vulnerabilities. Two unmaintained dependencies remain,
  paste 1.0.15 (RUSTSEC-2024-0436) and proc-macro-error2 2.0.1
  (RUSTSEC-2026-0173). Rust also warns of future incompatibility in the latter.
- Local desktop tests stopped at missing GLib/GIO development packages.
  The local bundle command lacked the Tauri CLI. Check the desktop workflow
  for native IPC, Debian and Windows bundles and release browser results for
  this revision. A previous green run does not verify these changes.
- External edits require Refresh disk. A deleted and reused name can change
  the meaning of a title or slug without leaving evidence. Use stable IDs
  where identity matters. A valid civil label can change its absolute tick
  under a reform. Events link directly to articles. A dedicated event-valued
  property is outside schema v1. Unknown types are opaque. Existing broken
  links imported outside the app are not automatically repaired.
- Remaining costs include disk scans for identity verification, per-blob Git
  validation, full metadata transfer on refresh, linear mention matching,
  sorting dates and large unvirtualized article lists. Profile native IPC
  and rendering before changing the storage model.
- Test on installed Windows and Linux with screen readers, IME composition,
  actual private Git credentials, simultaneous editors, externally replaced
  directories, low disk space and process termination between move steps.
  Optimistic checks cannot prevent a non-cooperating writer racing the last
  check. A move can leave two files and a bulk edit can save a prefix. Unsaved
  Wiki text has no crash journal. Keep backups and verify recovery before
  entrusting the only copy of a world to this build.

## Chronology and atlas audit · December 18, 2026

[Reviewed revision](https://github.com/Lein-zu/Wiki-test.-/commit/cbd9d2d17b03e8a4e66a2bc3a146fd0a9207f57a) · [Calendar, history and UI changes](https://github.com/Lein-zu/Wiki-test.-/commit/3c272d1c4e30e8f5a51a7a12f6d5d4e62cff13c0) · [Map protection](https://github.com/Lein-zu/Wiki-test.-/commit/b0852c1474c3e979155d3219fc5f5f9e54efcf98) · [Tested code](https://github.com/Lein-zu/Wiki-test.-/commit/a535ee3f7fb79ef8a9ec8b0e655f385dae533ec2) · [Build and measurement logs](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50303937057)

**Release decision** — Continue testing on disposable workspaces. Hold stable distribution for native interaction, recovery and real transport testing. This review used the 54-file baseline, contributor instructions, specifications, previous audits and repository history. The corrections retain the v1 JSON and draft layouts, Markdown identity markers, disposable SQLite index and original prototype. No migration or new runtime dependency is required. All test lore was synthetic.

### Findings and corrections

| Finding | Correction and scope |
| --- | --- |
| Anniversary arithmetic rejected an era-valid year at the positive boundary because its default label exceeded the limit. | Calculate age from internal years, days and tick-of-day. Clamp the anniversary ordinal in short years and reject an age across different reforms. Elapsed ticks remain available. |
| An instant with unknown placement lost its known zero duration. An uncertain parent instant could appear to contain a necessarily positive span. | Separate duration from placement and flag impossible containment. Report missing historical event links. Preserve sources and approximation labels in the selected event. Only an exact instant enables one-click inspection. |
| Historical inspection could display ownership and article links for hidden geometry. Repeated date changes scanned every historical record for the map. | Apply era, layer, feature and filter visibility to the inspector. Index validity by axis and target, then binary-search the ordered intervals. A full-scan oracle covers gaps, adjacent transitions, other axes and the tick limits. Timeline and atlas share the selected axis and tick. |
| Authoring could orphan linked events and map targets. | Block removal of referenced events. Check saved and locally pending chronology links before removing a saved map, era, layer or feature. Existing unrelated broken references do not force rewriting imported records. |
| Clean undo history could survive an external rewrite. Rechecking a draft by its embedded token alone missed edits to the surrounding journal. | Invalidate clean history on any external byte change. Bind the editor token to the full journal and verify both file digests before replacement or discard. Retain dirty recovery on conflict. A completed replacement can still be recognized by document equality after interruption. |
| Large saves repeatedly parsed identical files. Pretty printing could prevent a legal compact document from being saved. | Validate the snapshot once, then compare bounded file bytes by SHA-256. Fall back to compact JSON within 16 MiB and check the size of restored edits. The 34 MiB local journal trims distant history as needed. |
| A valid fast-forward could remove the entire timeline. | Both sync directions check for disappearance of the reserved file. Intentional removal requires review in Git. A bare-remote regression covers refusal before checkout and subsequent recovery. |
| Large navigation deltas risked overflow. Stale calculator results and stale pages could mislead authors. | Bound drag distance and split multiplication into quotient and remainder. Reset pages on document updates, clear obsolete calculator results and guard asynchronous reloads. Page diagnostics and history records, search by owner and serialize only the displayed record page. |

### Mathematical scope and evidence

* Ticks are canonical decimal strings in JSON and signed 128-bit integers in Rust. The bounds are ±10³⁰ ticks and ±10¹² years. Both apply. A year contains at most 128 × 10⁶ days with at most 10¹² ticks each. Even the largest civil offset across the supported years plus its anchor stays below 2.58 × 10³², within signed 128-bit range. Valid axis positions differ by at most 2 × 10³⁰ ticks. External deltas use checked arithmetic. CSS positions are rounded only for display.
* Positive year lengths give strictly increasing day prefixes. Euclidean division gives a nonnegative within-day remainder at negative offsets. Repeating cycles use Euclidean year residues, and sparse corrections are relative to year zero. The active reform includes its anchor and excludes the next one. Invalid civil labels and cut-off days fail explicitly. Equal ticks on a common axis preserve the instant through conversion, including unnamed clock remainders. Unrelated axes have no defined ordering.
* The deterministic property test walks every day in years −30 through 30 for 24 generated configurations. It independently accumulates ticks and weekdays, checks both day edges, reverse conversion, segment days and invalid ordinals. Additional cases cover skipped zero, eras, partial-day reforms, sparse overrides, subtraction at the integer limit and all 60 source phases on selected years through ±9 billion across 60- and 105-tick days. This samples the rules without exhaustively proving every calendar configuration.
* Event evidence uses inclusive endpoints. Unknown endpoints remain unknown. Half-open map windows assign a shared boundary to the successor alone. Missing links, uncertain comparisons, contradictions and documented exceptions remain distinct. Parent cycles remain contradictions even when an edge in a separate causal cycle has an exception. Canon filters classify accounts. They do not infer which account is true or create an inherited timeline branch.

### Synthetic measurements

Ubuntu 22.04 GitHub Actions, Rust 1.100.1, locked dependencies. Single elapsed samples per profile on a shared runner, rounded to milliseconds. Run `cargo test --locked -p loreforge-core --test chronology chronology_scale -- --ignored --nocapture` in `rust-app` and repeat with `--release`. Validation includes calendar preparation and sorting history. Index time covers timeline construction. Query time totals 1,000 overlapping windows returning 80 rows each. Historical selection totals 200 dates on 500 targets with 20 ownership periods each. It excludes geography index construction, tiles, IPC and rendering.

| Build | Events / documents | Validation (ms) | Timeline index (ms) | 1,000 queries (ms) | 200 atlas dates (ms) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Debug | 10,000 / 1 | 59.87 | 10.21 | 6.15 | 137.66 |
| Debug | 50,000 / 1 | 202.44 | 56.63 | 6.82 | 141.97 |
| Debug | 100,000 / 2 | 383.44 | 108.50 | 7.12 | 139.36 |
| Release | 10,000 / 1 | 10.04 | 2.97 | 1.35 | 21.89 |
| Release | 50,000 / 1 | 32.10 | 14.97 | 1.38 | 22.14 |
| Release | 100,000 / 2 | 57.27 | 29.94 | 1.27 | 21.99 |

One in ten events uses a civil date on one of two calendars. The largest fixture spans roughly −12 to +18 billion years. Other events include simultaneous instants and uncertain or partially known spans. The 100,000-event test first checks rejection as a single document, then builds two independent 50,000-event indexes and alternates queries. Only one document carries the 10,000 historical states. The count test uses in-memory fixtures. The portable file remains limited to 50,000 events, 50,000 states and 16 MiB, whichever binds first.

The storage test opens the 10,000-event plus 10,000-state file, journals one addition and saves it. Linux VmHWM is the cumulative peak for the entire test process, including fixture generation, indexes, journal and all three sizes. These figures exclude the desktop shell and WebView.

| Build | Open (ms) | Journal edit (ms) | Save (ms) | Peak RSS (KiB) |
| --- | ---: | ---: | ---: | ---: |
| Debug | 523 | 2,217 | 4,075 | 202,312 |
| Release | 73 | 195 | 398 | 200,468 |

Before removing repeated validation, [run one](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50303097822) and [run two](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50303404446) measured release saves of 950 and 1,042 ms, with peaks of 258,340 and 258,328 KiB. The first workflow also exposed formatting differences corrected in the second revision. Different runners and filesystem caches limit comparisons. These results establish neither a latency guarantee nor a native frame rate.

### Automated verification

GitHub Actions built and tested `a535ee3`. The review environment had no local Rust toolchain. The no-default-features run repeats library tests under a second configuration.

| Check | Ubuntu 22.04 | Windows Server 2022 |
| --- | --- | --- |
| Formatting, native and wasm32 Clippy with warnings denied | Passed | Passed |
| Default core suites | 55 passed, 4 ignored | 50 passed, 4 ignored |
| Core library without default features | 2 passed | 2 passed |
| Tauri IPC tests with mock runtime | 3 passed | 3 passed |
| Locked release WASM, native build and uploaded installer | [Debian amd64](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50303937057/artifacts/17232480364) | [NSIS x64](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50303937057/artifacts/17234236578) |
| Release browser tests | Both passed | Linux job only |

The five additional Linux cases cover symlinks, hardlinks, concurrent writes and replaced workspace paths. Exercise Windows-specific equivalents on NTFS. Both installer artifacts identify the same tested commit. The mixed workload above ran separately in both profiles. The three older opt-in timing tests and optional dense atlas browser mode were excluded from this run. Prior atlas measurements below describe older code. The active suite includes a 12,000-event brute-force index comparison, generated calendar properties, journal rewrites, interrupted saves, ownership transitions, protected references, Git divergence and stale IPC generations.

Headless Chromium 160, Playwright 1.66, 1280 × 920, release WASM and synthetic Tauri bridge. The page held 10,003 events including 10,000 simultaneous instants and mounted 80 chart rows. Over 20 alternating key pans the median and nearest-rank p95 were both 16.7 ms from dispatch to the next animation callback. That metric includes scheduling and does not measure compositor presentation. The tests checked the approximate label, disabled exact-date shortcut, owner switch at tick 40, layer expiry at 50, shared inspection, article navigation, search, large tick serialization, calculator invalidation, sketch recovery and undo. The native Tauri WebViews were not exercised.

Cargo Audit 0.23.0 scanned 476 locked dependencies against 1,662 RustSec advisories. It succeeded with two unmaintained dependencies, [paste](https://rustsec.org/advisories/RUSTSEC-2024-0436) and [proc-macro-error2](https://rustsec.org/advisories/RUSTSEC-2026-0173). Rust also reported future incompatibility for proc-macro-error2. Separate locked installs of Trunk 0.21.14 and tauri-cli 2.13.1 warned about yanked transitive versions of pin-project-lite, crossbeam-channel and the serde family. Review toolchain updates and retest installers. The application lockfile is unchanged.

### Remaining release gates

* Exercise keyboard navigation, high-DPI dragging, text input, clipboard recovery, cold startup, native tile streaming and large-document edits on WebKitGTK and WebView2. Install, launch, upgrade and uninstall both bundles. Test unsigned installer prompts and signing separately.
* Verify Windows file sharing, full disks, forced process termination between replacements, and two live profiles with simultaneous external edits. The last file check and rename are separate. The workspace lock coordinates participating writers only. Directory durability across power loss remains filesystem-dependent. A form enters recovery only after Apply.
* Test real private-remote authentication, interrupted transfers and divergent edits on a disposable clone. Imported Git trees, other profiles, older undo entries and external article changes can still leave missing cross-file links. Schema validation cannot certify the entire reference graph. Distinct historical shapes need distinct IDs. Changing shared geometry affects every date pointing to it.
* Journal snapshots, document validation and IPC remain proportional to document size. Search over sparse matches, deep pagination and many distinct tracks can still cost a full scan. Timeline paging bounds event rows, while atlas SVG work still depends on visible features and labels. Measure native memory and high-percentile edit latency before increasing limits.
* Structured calendar and relationship editing still uses JSON. A future structured entity or MCP adapter should call the same validated workspace mutations, scope access to the selected workspace and require fresh generation and revision tokens. No adapter or automatic merge is enabled.

## Earlier chronology and calendar verification

The chronology uses checked, signed integer axis ticks and explicit links between calendars. Repeating year layouts are compiled into prefix tables and sparse year exceptions adjust those prefixes. Events retain their authored civil dates or axis coordinates. Unknown bounds stay unknown. The atlas consumes half-open validity records against the same date selector, with existing feature and layer identifiers carrying history independently of raster tiles.

The local release benchmark built a chronology of 50,000 synthetic instants and spans, including 10,000 instants at the same tick and spans with missing bounds. On Debian 13 x86-64 with Rust 1.100.1, the median of three runs was 73.2 ms for validation and index construction and 1.33 ms for 1,000 bounded range queries returning 80 rows each. The test executable reached 69,440 KiB peak RSS with the synthetic source data, validation engine and index resident. The benchmark excludes file I/O, Tauri IPC and browser rendering. The 12,000-event regression compares interval query pages directly with a brute-force scan.

The implementation revision is [`69b4c97`](https://github.com/Lein-zu/Wiki-test.-/commit/69b4c9754b0bfb400de8e17c4f33b02857cb878e). Its 46 active core tests passed locally, including signed epochs, omitted year zero, sparse leap overrides, irregular weeks, calendar reforms, billion-year histories, unknown and approximate dates, staged-work isolation, Git divergence, and recovery after interrupted replacement. Formatting, core and WASM Clippy, the release Trunk build, and both Chromium smoke suites passed locally. The chronology smoke uses 5,000 simultaneous events and verifies the render cap, the shared inspection date, article navigation, and preservation of tick strings larger than JavaScript's safe integer range.

Cargo Audit scanned the unchanged lockfile with 476 crate dependencies. It returned success with two existing maintenance advisories for `paste` and `proc-macro-error2`. Local native desktop compilation was blocked by missing GLib development metadata. The [desktop workflow on the implementation revision](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50195849004) runs the native IPC checks and bundled installer builds on Ubuntu and Windows.

The workspace file and the local edit journal have independent size limits. Revision checks preserve a recovered draft when an outside editor wins the race. Full-document snapshots still increase save and recovery cost for very large chronologies, and the final check and file replacement remain separate operations. Detailed calendar rules and relationship metadata currently use record JSON. See the [chronology specification](CHRONOLOGY.md) for storage, date math and extension boundaries.


## Interactive atlas follow-up

December 17, 2026 · [Reviewed source](https://github.com/Lein-zu/Wiki-test.-/commit/22993370ed5f8ee9d9d78b7150b68ee7dbe5001c) · [Tested implementation](https://github.com/Lein-zu/Wiki-test.-/commit/efcc82fb08a53d82b5ec26cda3d00aeb89711a2c) · [Desktop workflow](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50163476841)

**Release decision — Continue testing on disposable clones.** Hold stable distribution pending the native desktop, recovery and transport checks below. The audit covered the 44 tracked files, architecture, atlas specification, earlier audit and history through the atlas implementation and verification commits. The local source tree matched the published implementation tree. All fixtures were synthetic. The version 1 workspace layout, Markdown identity markers, journal schema and browser prototype remain in place. No migration is required.

### Defects and corrections

Six regression tests failed on the reviewed source before corrections. They reproduced deletion with an obsolete token, two stale-history cases, acceptance of a wrong-sized PNG, ambiguous article lookup and a one-bit float round-trip error.

| Area | Change and evidence |
| --- | --- |
| History and concurrent edits | Clean checkpoints now require an exact base revision. Reformatting a file invalidates its old deletion token. Undo and redo persist the clean state when returning to disk content. Removing saved JSON no longer lets orphaned clean history block listing or revive the map. Dirty drafts remain recoverable. Two profiles racing on one map preserved the winning save and the other draft, including a recovery copy from a 200-byte Unicode title. |
| Geometry and precision | JSON decoding preserves binary64 values and rejects duplicate vertex or feature keys before one entry can overwrite another. The viewport and editor share the same interior projection with a minimum edge length in source pixels. Anchored, compensated area summation reduces cancellation. A sweep skips nonoverlapping X intervals. Tests cover crossings, backtracking, self-contact, nested and touching holes, reversed winding, disjoint parts, near-endpoint projection and a shared closing hole edge traversed in reverse on a hidden layer. |
| Editing and eras | Hit tests and handles respect visibility and filters. Already shared boundaries still move or split together. A copied era becomes active, new features prefer visible layers, and stale filters, pages and confirmation controls reset. Tests check independent layer orders, protection of populated layers and rejection of an edit that would break a neighbor. |
| Rendering and recovery | Pointer coordinates account for the viewport border and fractional size. Inputs and SVG paths retain precision. Pan reconciliation uses integer keys and avoids cloning every path and recomputing marker transforms at constant zoom. The detail set is limited to 160 mounted tiles plus one overview. A display-only label switch helps dense maps. Simulated storage quota failure blocked navigation while leaving Apply available. |
| Wiki integrity | A cached hit could miss a copied article. Opening or binding checks authoritative Markdown. Saves refuse pasted duplicate IDs and multiple valid markers. New or changed feature links require one owner. Unchanged unresolved references survive unrelated edits. External article renames retain their links. |
| Binary assets and Git | Before sending a tile to the WebView, the native service validates the manifest, level, coordinate, dimensions, encoding and bounded PNG decode. Local atlas commits validate all tiles before staging. Pull and push retain the changed-blob batch checks. Tests protect unrelated staging, reject damaged or missing remote assets and preserve the local branch on failure. |

### Measured synthetic workloads

Debian 13 x86-64, Rust 1.100.1, Git 2.56.1, release core binaries. Each column gives the median of three alternating runs on the same shared host. Peak resident set size comes from Linux wait4 for each test executable, including setup. The import timer excludes source generation. The baseline uses the same benchmark harness as the revised code.

| Workload | Before | After |
| --- | ---: | ---: |
| Import 8,192 × 6,144 RGBA, 1,025 tiles | 1.876 s | 1.548 s |
| Import peak RSS | 21.2 MiB | 21.3 MiB |
| Open multi-era map | 20.5 ms | 18.7 ms |
| Six journaled moves | 1,291 ms | 451 ms |
| Reopen profile and recover draft | 110.8 ms | 79.1 ms |
| Undo followed by redo | 538.6 ms | 222.6 ms |
| Multi-era test peak RSS | 82.1 MiB | 52.7 MiB |

The 2,327,139-byte fixture has three eras with four layers each, 3,900 markers overall and a territory per era with a 768-point outer boundary and 128-point hole. Moves affect only the last era. Returning a validated in-memory snapshot after writing the journal avoids an immediate second parse and validation of all history. The importer still streams tile-height strips. Its timings varied with host I/O. One revised map open took 109 ms. These small samples describe this host and do not establish latency guarantees.

An additional temporary variant of the bare-remote test used the same 8,192 × 6,144 fixture. It committed 1,027 atlas files in 497 ms and pulled them by local fast-forward in 869 ms during a concurrent build. Corrupting a local tile left HEAD and the staged diff unchanged. Corrupt and missing incoming tiles failed before checkout. This was one local run with highly compressible repeated pixels and no GitHub network or credential latency.

The release WASM ran in Chromium 156 at 1,280 × 920 with mocked Tauri IPC. Three paired trials used two eras of 3,000 labeled markers each and 20 alternating horizontal key pans per trial. Median time from dispatch to the next animation callback was 102.6 ms with the old viewport and 98.7 ms with the new one. The run medians overlapped substantially. With **Map labels** off, the revised median was 20.2 ms. Leave labels off for dense overviews. These measurements do not include native tile I/O or guarantee screen presentation time. The harness also checked the inverse SVG transform, cursor anchoring on wheel zoom, pagination, zoom culling, hidden and filtered handles, era copying, sketch reload, quota failure, marker styling, article navigation, measurement and history.

### Automated checks

- All 37 default core tests passed. Both opt-in release workloads passed separately. The two storage-disabled parser tests and both mocked desktop IPC tests passed.
- Workspace formatting, native all-target Clippy and release WASM Clippy passed with warnings denied. The locked Trunk release build succeeded. The WASM dependency tree excluded SQLite, PNG decoding and native filesystem storage. Cargo still reports future incompatibility in `proc-macro-error2`.
- Cargo Audit 0.23.0 checked the unchanged lockfile of 476 packages against a downloaded RustSec archive containing 1,659 advisories. Zero vulnerability matches. The same unmaintained packages remain, `paste` 1.0.15 and `proc-macro-error2` 2.0.1. The archive had no Git freshness metadata. Repeat with the current advisory database at release.
- Tauri CLI 2.13.1 built the Linux amd64 Debian package (5,741,448 bytes). The local run reused the separately built release frontend by disabling the redundant before-build command for this invocation. The package extracted successfully. All six manifest checksums passed, the launcher and icons were present, and the executable resolved its shared libraries on this host. An attempted launch stopped at GTK initialization because the sandbox had no usable display. Native behavior and installation remain unverified.
- The [hosted jobs](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50163476841) passed formatting and core tests on Ubuntu 22.04 and Windows Server 2022. Installer results were pending at this checkpoint.

Repeat the routine commands in [README.md](README.md), then run the following from the desktop project directory with Python Playwright and Chromium installed. The scale workloads are opt-in. The normal desktop jobs run the Rust regression suite.

```sh
cargo test --release --locked -p loreforge-core --test atlas -- --ignored --nocapture --test-threads=1
trunk build --release --locked
LOREFORGE_ATLAS_SCALE=1 python tests/atlas_browser_smoke.py
```

### Remaining risks and manual release gates

1. **Desktop behavior.** Install and upgrade the exact packages on clean Windows and Linux systems. Test DPI changes, touchpads, drag capture outside the window, keyboard focus, native file dialogs, close warnings, non-ASCII paths, junctions, CRLF and WebView storage across restarts. Profile frame pacing and memory on an 8 GB laptop with a detailed, low-compressibility raster. Verify distribution signing separately. macOS packaging remains unverified.
2. **Scale.** The map is a single 4 MiB JSON document. A 16 MiB journal still stores full snapshots. Repeated edits clone and serialize data. The sweep can remain quadratic for strongly overlapping intervals. Floating-point predicates have tolerances and lack exact arithmetic for near-degenerate geometry. Visible handles are capped at 1,500. Large label sets, queued tile requests, synchronous full-document IPC, live Markdown identity scans and all-tile commit checks can be slow. Mounted tile limits do not bound WebView caches or in-flight reads.
3. **Recovery.** Test forced termination during asset publication, metadata replacement and journal checkpointing, disk exhaustion, damaged journals, antivirus locks and two concurrent native instances. A malformed journal can still block enumeration. Stale sketches require review and redrawing. The app-data lock and Unix advisory directory lock cannot exclude independent Git clients or close the final check-to-replace race. Keep independent backups.
4. **Git and links.** Verify both SSH and HTTPS with two disposable private clones. Exercise remote advancement, divergence and permission revocation. No automatic geometry merge or asset reclamation is attempted. A link marker and its map can land in different commits. An external deletion, duplicate marker or intervening change can leave an unresolved reference. Validate identity again at use. Never infer repository privacy from its transport URL.
5. **Timelines and MCP.** Era copies remain independent snapshots sharing one raster. An era name carries no date semantics. Future timeline events should reference the map and era IDs with a revision, and include the era when resolving local feature IDs. Define explicit date ranges and deletion behavior before adding a time slider. Expose bounded reads first. Require a workspace grant, generation check and expected revision for each subsequent mutation. Keep publication and recovery administration separate. No MCP endpoint, timeline migration or new network permission was introduced.

## Previous desktop audit

December 17, 2026 · Reviewed baseline [92c15bd](https://github.com/Lein-zu/Wiki-test.-/commit/92c15bd5b87da8644ef3f82db67ef1d0703eb579) · Tested source [64fe556](https://github.com/Lein-zu/Wiki-test.-/commit/64fe5564f0e32175231b8b629753486dd53fe9d2)

**Release decision** — Suitable for testing on disposable clones. Hold a stable release until the installer and recovery checks below pass. Keep an independent backup of valuable lore.

The review covered the browser prototype, contributor handoff, documentation, Rust workspace and dependency lock, Tauri configuration and assets, tests, workflow and 17 commits through the baseline. The original scaffold used a disk database. [The previous implementation](https://github.com/Lein-zu/Wiki-test.-/commit/bb65ce999db434f795371b6a89198a281c5a4cba) moved indexing into memory and added the desktop and Git services. This pass preserved the prototype, existing paths and file formats. All runtime tests used synthetic content. No private lore checkout was needed.

The findings and verification below describe the audited baseline. The atlas adds persistent geographical drafts, tiled raster assets and atlas tree validation. Its implementation, workflow and verification are recorded in the [atlas guide](ATLAS.md).

## Findings and corrections

| Risk at baseline | Correction | Evidence |
| --- | --- | --- |
| High · A partially staged article could lose its only indexed version during an automatic `git add -A`. | Refuse existing staged changes. Register new paths with intent to add and scope the commit to top-level article paths. Refuse a missing tracked article directory. | Reproduced the old behavior in a scratch Git repository. Tests compare HEAD, index and worktree independently, including a worktree reverted to HEAD. |
| High · Another Git client could replace `FETCH_HEAD` between fetch and merge. | Resolve one exact advertised branch, fetch its object ID with [`--no-write-fetch-head`](https://git-scm.com/docs/git-fetch), disable pruning, and recheck target, branch tip and tree state. Push uses an explicit source ID and destination without force. | Temporary clones exercise both directions, divergence and preservation of a sentinel `FETCH_HEAD`. |
| High · A fast-forward could install a linked or unreadable article before the index discovered it. Git status could hide local changes. | Inspect the incoming articles directory, modes, names and changed UTF-8 bodies. Reject hidden or unmerged index entries, ignored Markdown, active Git operations and index locks. Retain [`--no-overwrite-ignore`](https://git-scm.com/docs/git-merge). | Tests cover invalid bytes, nonportable names, symlinks on Unix, skip-worktree, assume-unchanged, ignored articles and merge state. |
| High · A queued request could run after a workspace change, even when two folders had identical Markdown. A selected directory could also be replaced on disk. | Check the selection generation inside the desktop mutex, including after the folder picker returns. Retain a directory handle and verify identity. Check directories again before publishing a save. | IPC rejects stale reads, saves, commits and selection changes. Unix tests replace an open directory and redirect a remembered selection. |
| High · File replacement could bypass read-only protection or follow an unexpected link. | Reject read-only replacements, invalid directory identities, linked app state and Windows reparse points on checked paths. Unix article opens use no-follow and nonblocking flags and reject multiple hard links. Unix writers take an advisory directory lock. | Read-only, hard-link, lock contention, symlink and stale-write tests. Windows junction behavior still needs a native fixture. |
| Medium · Failed writes or Git operations could leave plausible stale search results. A bad default article could prevent startup. | Mark the index dirty on save failure and before Git mutations. Build the default list on demand. A failed rebuild blocks index answers while direct reads remain available. Return a warning after a successful write if indexing fails. | Tests cover external edits and deletion, failed rebuild, retry without duplicates, switching out of a broken default workspace and untouched database sidecars. |
| Medium · Local Git errors could echo sensitive values and a prior privacy check could carry forward. | Omit subprocess stderr from UI errors. Limit production transports to SSH and HTTPS, suppress credential prompts and clear the UI confirmation after a sync attempt, commit or workspace refresh. | Error redaction, URL validation, mismatched destinations, IPC push gate and browser smoke check. |
| Medium · A conflicted draft had to be copied manually. Closing the window could silently discard edits. | **Keep as new draft** clears the slug and original version while preserving text. The native close handler asks for confirmation when the editor reports pending work. | Browser test exercised draft recovery and pending-state messages. Native dialog behavior remains unverified. |

## File and index contract

Only regular, UTF-8 `articles/<slug>.md` files supply article bodies. The create-only case expects a missing file. Updating an existing article requires its previous text. A save compares the expected body with disk, writes and syncs a temporary file in the same directory, verifies again and publishes it. A new article uses no-clobber creation. If a save returns an index warning, the Markdown is already saved. Repair the reported file and use **Refresh disk**. After a conflict, save the retained draft under a new slug before reopening the original.

Search and backlinks use an in-memory SQLite connection with temporary storage in memory. The database has no path supplied by the workspace. A keyed document table maps slugs to FTS row IDs and a source index accelerates outgoing-link replacement. Full rebuilds use one transaction, reuse prepared statements and skip HTML generation. Search and backlink results can still age between external edits and refresh. Unsupported filenames can remain on disk outside the article list. Review them in the filesystem.

## Verification

Local checks used Debian 13 x86-64, Rust 1.100.1 and Git 2.56.1. The original eight core tests passed before edits. Reproduction commands are in the [desktop README](README.md).

| Check | Observed result on tested source |
| --- | --- |
| Locked core tests | 12 unit and 10 integration tests passed. Both parser tests also passed with storage disabled (`cargo test --locked -p loreforge-core --no-default-features --lib`). |
| Locked Tauri tests | One mocked IPC test passed with save, conflict, search, backlink, private push and stale selection assertions. |
| Formatting and Clippy | Workspace formatting and native all-target and WASM checks passed with warnings denied. Cargo separately flagged future incompatibility in `proc-macro-error2`. |
| Builds | Native Linux debug binary linked and the release WASM target built. The UI dependency tree excluded SQLite and the native storage implementation. |
| Browser smoke check | A temporary Playwright harness loaded the compiled WASM in headless Chromium with a mocked Tauri bridge. It exercised link navigation, a conflicting save, draft recovery, the one-use privacy checkbox and a workspace switch. |
| Synthetic scale check | A single unoptimized run indexed 2,000 articles totaling 8,480,000 bytes in 1.16 s. Reading 2,000 backlinks took 1.33 ms and 100 sequential saves took 178 ms. Counts matched after a rebuild. These timings describe one machine and workload. |
| GitHub Actions | Ubuntu 22.04 and Windows Server 2022 passed formatting and core tests. Packaging was pending at review time. See the [run for the tested source](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50079581408). The [earlier baseline run](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50067634187) passed both installer jobs. Its artifacts predate these changes. |

### Repeat the recovery checks

Use a disposable workspace and create two pages, `a` linking to `b` and `b` containing `original`. Follow the link and edit the second page. While the draft is open, replace `b.md` externally with `external`. Save should report a conflict. Use **Keep as new draft**, enter `copy`, save and refresh. Verify `copy.md` contains the draft, `b.md` still reads `external` and the backlink from `a` still points to `b`. Repeat with an external deletion.

For the synthetic check, generate `a0.md` through `a1999.md` in a temporary workspace. Each file contains 80 repetitions of `geography [[capital]] and a kingdom rich in stories` followed by two LF characters per repetition. Measure a full refresh and a backlink query for `capital`. Replace the first 100 bodies with `New text [[city]]` through the save service. Verify 1,900 incoming links to `capital`, 100 to `city` and 1,900 keyword hits for `geography`. Rebuild and compare counts.

### Dependencies

Cargo Audit 0.23.0 checked a downloaded RustSec snapshot with 1,659 advisories. The pre-upgrade lock matched [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459.html). The reported case requires opening a disk database and a mismatched WAL. The current in-memory design does not use that path. Upgraded `rusqlite` from 0.32.1 to 0.41.1 and bundled `libsqlite3-sys` from 0.30.1 to 0.39.1. The final scan reported zero matching vulnerabilities and two unmaintained dependencies, [paste](https://rustsec.org/advisories/RUSTSEC-2024-0436.html) and [proc-macro-error2](https://rustsec.org/advisories/RUSTSEC-2026-0173.html). Both arrive through the UI dependency graph. Track upstream replacements and retest before changing the pinned toolchain. The advisory archive was downloaded from [RustSec](https://github.com/RustSec/advisory-db) on the review date. The scan covers the lockfile. System Git, WebView runtimes and build tools require separate maintenance.

## Remaining release checks

1. **Install and upgrade** — On clean Windows and Linux machines, install the exact CI artifacts, open a workspace with spaces and non-ASCII characters, save, relaunch and upgrade over an existing test profile. Confirm the picker, close and cancel behavior, offline startup, file permissions, Windows junction rejection, CRLF handling and recovery from a missing folder. Test the final distribution signing process separately.
2. **Real Git transport** — Use a disposable private GitHub repository and two clones. Verify HTTPS helper and SSH agent paths, revoked access, changed remotes, a branch advancing during a push and the absence of credentials in UI diagnostics. Inspect the commits to be pushed. Git transport cannot establish privacy, and local Git configuration, filters, helpers and executables are trusted.
3. **Concurrent writers and recovery** — The final check and rename are separate operations. Another editor or malicious process can race path checks, and Git commands do not share a transaction with external clients. Windows coordination across separate application-data directories remains open. Avoid simultaneous writes to one checkout. Test disk-full, antivirus locks, interrupted writes, power loss and recovery from a backup. File sync alone gives no guarantee of directory-entry durability after power loss. Article drafts remain in memory. Atlas recovery is described in the follow-up above.
4. **Scale and responsiveness** — The service serializes operations. Git helpers can stall, history still checks up to 100 tree entries with separate subprocesses and pull inspects each changed article blob. Large files, FTS memory use and full preview rendering need workload limits and measurements before accepting untrusted workspaces. Benchmark batch Git reads, cancellation and paginated search on representative hardware.
5. **Legacy prototype** — The v0.1 HTML remains unchanged by instruction. Browser storage quota failures, unsaved navigation and shallow backup validation remain concerns. Back up before restoring. The desktop app does not import or modify browser storage.

## MCP boundary

No server, listener, token store or remote write capability was added. Start a future adapter with read-only article lookup, search and backlinks on one explicitly granted workspace. Bind a session to that grant and check its generation under the same service lock as each operation. The generation counter only detects stale requests within a running process. It provides no authentication.

Keep filesystem paths, arbitrary Git arguments, raw SQL and workspace selection outside the tool surface. Treat article text as untrusted data. Add bounded request sizes, pagination, cancellation, explicit write grants and structured conflict results before enabling writes. Require an expected revision or create-only intent and route writes through the Markdown service. Keep commit and push permissions separate from editing. Use a local confirmation for publication. Test revocation, stale sessions and cross-workspace isolation before connecting a client.

## Phase 4 verification retry

[Run 27](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50636174744) passed Linux desktop formatting, core and IPC tests, native/WASM lint, Debian packaging and Chromium smoke suites. CSS, chronology and RustSec jobs passed. Windows packaging passed in run 26 at the same production code revision. See the [final design audit](../docs/design/FINAL_DESIGN_AUDIT.md) for artifact links and outstanding native acceptance. Paired native profiling and screen-reader tests remain open.
