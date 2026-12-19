# Loreforge atlas

For a blank canvas, vector artwork over raster tiles or SVG interchange see the [vector map guide](VECTOR.md). Version 2 is an opt-in preview. It shares the Atlas map picker, coordinate system, units, article identities and chronology targets. The following controls describe the original v1 workflow.

The Atlas tab works within the selected wiki workspace. Open an existing map or give a new map a name and import a static PNG. Imports accept non-interlaced PNGs up to 32,768 pixels on either side, 268,435,456 total pixels and 1.5 GiB on disk. Common RGB, grayscale, palette and alpha input is normalized to 8-bit RGBA. PNG color profiles and ancillary metadata are discarded. The app copies the artwork into its tile pyramid and leaves the source file in place.

## Drawing and navigation

- Drag to pan and use the wheel to zoom around the cursor. With the map focused, use the arrow keys and plus or minus. **Go to coordinates** centers on X and Y. **Use point** lets you draw, move, split or measure from a coordinate with the keyboard. The coordinate inputs retain full precision after a click. Turn off **Map labels** to navigate dense maps without changing saved label preferences.
- Start a marker, polyline or territory in **Features**. Click the map or enter points. For a territory, **Add hole** adds an interior ring to the active part. **Add territory part** adds a disconnected polygon. Use **Drawing ring** to switch between them. Rings close automatically. Omit the repeated starting point. **Apply feature** validates the geometry and stores an undoable draft.
- Keep **Share nearby vertices** checked when tracing a common border. Snap successive vertices to the same existing IDs as the neighboring territory. Hidden layers and features excluded by the search filters cannot supply snap targets, move handles or split targets. **Move vertex** updates every feature that uses that vertex in the selected era, including hidden neighbors. **Split edge** inserts the same vertex into every occurrence of that adjacent pair, including edges drawn in reverse order. Drawing over an existing line with snapping turned off creates independent geometry.
- Select a feature on the map or in the name, layer and type results. The inspector shows coordinates, line length or area and perimeter. It also opens the linked wiki article, if linked. Add a link by entering an existing article’s slug while editing a feature. After saving the atlas, use **Find on maps** in the article to open one of its map, era and feature references.
- Under **Map settings, eras and layers**, set units per source-image pixel and name the fictional unit. Distance and perimeter use Euclidean lengths. Area uses planar ring area, subtracts holes, adds disjoint parts and applies the squared scale. Perimeter counts both outer edges and hole edges. Use **Measure distance** to select two arbitrary positions.
- Layers draw from bottom to top. Each era owns its layer order, visibility and topology. **Copy to new era** takes a snapshot of the selected era and switches to the copy. New sketches default to the highest visible layer. If all layers are hidden, the editor warns you about the destination. You can then change its borders without affecting the original era. Name eras using the chronology of your setting.

## Inspect a historical date

Use the shared historical date in Atlas or Timeline. Set validity on the selected era, filtered layer or selected feature to retain when it was present. A feature can have successive owners or conditions while retaining the same geometry. Draw a successor feature for a border or route that changes shape and give each version its own validity interval. Use **Clear date** to edit geography again. See the [chronology guide](CHRONOLOGY.md#historical-geography) for interval boundaries and event links.

## Saving, recovery and sync

**Apply feature**, vertex moves, edge splits, layer changes and era changes write a recovery journal under the desktop app’s data directory. **Save atlas** writes the portable JSON. Undo and redo work across Save and relaunch while the journal still matches the saved revision. The journal keeps up to 12 prior or future edits within a 16 MiB budget. The current draft takes precedence when the budget trims history. An unfinished feature sketch is stored separately in the WebView’s local storage, keyed to the workspace path, map and era. After restarting, open the same map and era to resume it. If sketch storage fails, apply the feature before leaving. The app blocks navigation that could discard the in-memory sketch and enables the window close warning. Forced exits can still lose that sketch. A sketch based on a changed map remains visible and must be reviewed before being redrawn against the new revision.

Loreforge uses a SHA-256 revision of the exact saved JSON bytes for optimistic writes and checks draft revisions within the workspace service. If another editor changes or removes the saved map, open the recovered draft and use **Save recovery copy**. It gets a new map ID and reuses the existing raster. The original draft remains available until you explicitly discard it. Removing a map deletes its metadata and leaves the raster in place, including any tiles referenced by a recovery copy. Use Git or your backups to recover removed map metadata.

**Commit atlas changes** commits the reserved atlas files and refuses to consume pre-staged work. New article links also add a Markdown identity marker to the article. Commit those Markdown changes with **Commit article changes** in the Wiki tab. Save or discard recovered atlas edits before committing or syncing. The existing clean checkout, visible-index, expected remote/branch, private push confirmation and fast-forward safeguards also apply to the atlas. A local atlas commit also decodes the tiles to catch corrupt or wrong-sized images before staging. Before a transfer, Loreforge checks map schema, canonical paths, Git object modes, raster manifests and tile completeness. Changed tiles are decoded with bounded sizes before a pull or push. Resolve divergent branches in Git and review changes to both geography and assets before retrying.

## Portable format, version 1

| Path | Contents |
| --- | --- |
| `atlas/maps/<map-id>.json` | Authoritative map name, scale, raster reference and dimensions, era snapshots, layer arrays, vertex tables and feature tables. |
| `atlas/assets/<asset-id>/raster.json` | Raster width and height in source pixels. |
| `atlas/assets/<asset-id>/<level>/<x>-<y>.png` | Regular 8-bit RGBA PNG tiles. Level 0 contains source-resolution pixels. Higher levels halve each axis, rounding up, until the raster fits a single tile. Tiles are 256 × 256 except at the edges. |
| `articles/<slug>.md` | Authoritative wiki body. When linked to the atlas, the article contains an HTML comment of the form `<!-- loreforge-id: 32-lowercase-hex-digits -->`. Keep it when renaming the file or editing its body. The preview hides the marker. |

Coordinates are finite planar `[x, y]` pairs in image pixels with the origin at the top left, X increasing right and Y increasing down. This is a documented local coordinate space. GeoJSON’s WGS 84 longitude, latitude and antimeridian rules do not apply.

Map, asset and linked-article IDs are lowercase UUID hex strings without punctuation. Era identifiers are scoped to their map. Layer, feature and vertex IDs are scoped to their era and survive ordinary edits. A feature’s shape has a `kind` and `coordinates`. `marker` contains one vertex ID, `line` contains an ordered list, and `territory` contains parts with an `outer` ring and a `holes` array. Store each vertex once per ring and omit the repeated closing vertex. The topology is shared by vertex ID and by consecutive pairs of IDs. Ring winding is immaterial. Rings cannot self-intersect, and a part’s holes must be strictly inside it without touching or overlapping. Separate features may overlap. Draw overlapping claims on independent layers when useful.

The writer emits pretty UTF-8 JSON with deterministic object-key ordering. Manually edited maps must pass the same validation as desktop edits. Use new map or asset IDs for new objects. Each map file is capped at 4 MiB, with up to 64 eras, 128 layers, 20,000 features and 100,000 vertices per era. Individual features can use up to 1,024 vertex references. The 4 MiB file cap often takes effect before those per-era limits. The `atlas` directory is reserved for this layout. Existing lore elsewhere in the workspace retains its existing paths. If an unversioned `.atlas-import-…` directory remains after an interrupted import, inspect it in your filesystem before moving it out of the atlas directory.

Markdown remains authoritative. SQLite indexes article bodies, outgoing wiki links and article IDs in memory. An external article rename preserves map navigation if the marker moves with the content. A removed article is reported when opening the link. Opening or binding a link checks Markdown for duplicate identities, including copies made since the last refresh. A new or changed link must resolve uniquely when applied. Existing broken references remain available for repair. The map retains the stable ID so the link can be resolved after repairs.

## Architecture and scope

The shared Rust core defines the format, topology, validation, edit operations and measurement. The native workspace service owns import, journals and revision-checked mutations. Tauri provides a native PNG picker, generation-scoped commands and binary tile responses. The Leptos viewport displays a coarse fallback tile and requests only visible detail tiles. It uses coarser levels as needed to cap the mounted detail set at 160 tiles, plus the overview. Outstanding requests and total WebView memory can still grow. It culls feature overlays outside the viewport and paginates the results list. Native PNG import buffers tile-height strips across the pyramid. It does not allocate a full-resolution bitmap. Presentation uses the same core types as storage and IPC.

A future MCP adapter can wrap read-only map and era enumeration, bounded feature lookup and measurement. Expose named edit operations with explicit workspace grants and an expected revision. Keep filesystem paths, the native picker, unrestricted JSON replacement, recovery administration, Git commits and publication outside that adapter. Article and map identifiers are references rather than authorization.

Imports currently accept static, non-interlaced PNG only. Historical states share the same base raster. There is no georeferencing, automatic border tracing, automatic Git merge, asset garbage collection or MCP server. Git stores the whole raster pyramid, so large or frequently changed artwork increases repository size. Atlas drafts and unfinished sketches are local to a desktop profile. Native platform prerequisites, external-writer races and abrupt power-loss limits are described in the [desktop audit](AUDIT.md). Valuable lore should have a separate backup before installer testing.

## Verification

See the [follow-up engineering audit](AUDIT.md#interactive-atlas-follow-up) for current results and release gates. Run the optional multi-era workload alongside the importer with the release command below. Set the environment variable `LOREFORGE_ATLAS_SCALE=1` for the dense browser workload.

### Original implementation

Local verification used Debian 13 and Rust 1.100.1. The core suite passed 27 tests, including a synthetic bare Git remote. The storage-disabled core passed both parser tests. Both mocked desktop IPC tests passed, including the raw binary tile response and stale-workspace rejection. Formatting and warnings-as-errors Clippy passed. The release WASM build passed and its dependency graph excluded native atlas storage and SQLite. Cargo reported the existing future-compatibility notice for `proc-macro-error2`.

A synthetic 8,192 × 6,144 PNG produced 1,025 tiles. The release importer took 1.49 seconds and peak resident memory for the test process was 21.1 MiB. The unoptimized importer took 46.7 seconds with a 22.4 MiB peak. These figures cover one importer workload. Desktop WebView memory and frame times on an 8 GB machine remain unmeasured.

```sh
cargo test --release --locked -p loreforge-core --test atlas -- --ignored --nocapture
trunk build --release --locked
# With Python Playwright and Chromium installed
python tests/atlas_browser_smoke.py
```

The Chromium 156 browser harness passed with synthetic local IPC. It exercised binary SVG tiles, keyboard pan and zoom controls, reload recovery, marker border opacity and selection, undo and redo, search, both wiki navigation directions and distance measurement. The Linux release build produced and verified the contents of the 5.42 MiB amd64 Debian package, including the executable, launcher and icons. Installation and native WebView behavior on end-user machines remain outside these checks. The desktop workflow runs the core, IPC and WASM checks and builds unsigned Linux and Windows installers. The hosted Ubuntu and Windows jobs passed formatting, core tests and native and WASM lint for the implementation commit. The run records IPC and installer results for both platforms. [Implementation build](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50131924074)
