# Drawing in Atlas

Vector maps are an opt-in preview. Use **Atlas → Vector maps → Practice · Canal districts** in the sample workspace first. This creates a separate saved map each time. **New vector map** uses the Map name field and the width and height in Vector maps. Leave an existing v1 PNG map as it is to keep using its original editor.

## A walk through the canal

1. Choose **Focus canvas**. **Inspector** hides or restores the side panel. Fit shows the whole 100 × 50 map. Roll the wheel to zoom around the pointer. Drag with Pan, middle mouse or Space. Click the canvas before using keyboard shortcuts.
2. Select West. The inspector shows the category, measurements in leagues and the population property. Choose **Insert** and click halfway along its shared edge. Check both banks in the preview, then apply. With **Nodes**, drag that new vertex. The two provinces share a vertex ID. Cancel to leave both unchanged. Locking either province should block the change.
3. Switch to Select, clear the selection in the object list, choose the drawing layer, type a name, then choose Pen. Click a route through the district. Enter finishes it. Pick a stroke and use **Apply style**. Change Category to `road`, then **Make Atlas feature → Apply preview**. The original object ID survives conversion. Its length now uses the map scale.
4. In the sample workspace, enter `fenward` in Article slug and choose **Bind article**. Save Atlas before navigating. Open the article and use Find on maps. A binding uses an article's stable identity and may add that identity to the article. Use Unlink to remove the binding. Changing a displayed object name does not rename the article.
5. To record an earlier canal, open **Map, scale and history**, enter the era's name, fork, then choose it in the era selector. This copies a snapshot. Edit its geometry independently. Save before using Feature validity, Layer validity or Era validity. Use Timeline to save validity rules and associate events with the Atlas target. The date inspector filters the map and disables vector edits. Clear the date to resume editing.

## Editing an existing drawing

Open **Vector** and choose a map. Choose **Select** or press V on the canvas. Click inside a closed outline or on an open stroke. Alt-click cycles overlapping objects. **Vector inspector → Find object** also selects by name. Drag to move, then choose **Apply preview**. **Transform and combine** provides Move X/Y, Degrees and Scale X/Y. Use **Delete** to preview removal. For individual points, choose **Nodes**, **Insert** or **Erase node**.

Undo and Redo step through unfinished points first. Adding a new point replaces the undone points. Finish returns to Select and makes the entire drawing one undo step. Release a Pencil stroke to commit it. Escape during a drag cancels that gesture. After a preview, apply it or cancel before using history. The on-screen map edge limits drawing even when zoomed or panned.

## Drawing and selection

- **Pen** creates a polyline. **Pencil** samples a drag and simplifies it. **Bézier** uses click-drag for a tangent and a click for a corner. **Polygon** closes automatically on Finish. Rectangle and Ellipse use opposite corners of a drag box. Symbol and Text use a click. Enter the label in Name / text before placing it.
- To add islands or holes, select a decorative closed path, draw another polygon and choose **Add island or hole**. Even-odd nesting makes an interior ring a hole. Promote only after checking the footprint. Promotion approximates curves using the stated tolerance in map pixels. Undo restores the original artwork. Share matching vertices reuses exact coordinates. Snapping alone does not create shared IDs.
- **Nodes** drags anchors and control handles. Use **Node coordinates** to step through a selected path by keyboard, center the view or enter exact positions. **Insert** splits a segment. **Erase node** removes a knot. Use Ctrl during placement to bypass snapping. A positive grid interval snaps within eight screen pixels of the nearest intersection. **Measure** reports the scaled length of a drag. Set the unit and units per pixel in Map, scale and history. Area uses the squared conversion.
- Shift-click toggles objects. Alt-click cycles overlapping hits. Drag a box starting in empty space for a bounds selection. Filter by name or category. The inspector pages through 200 matches at a time, including hidden objects for management. Filter more narrowly to find others. A drag moves the selection. Alt-drag requests detachment. Use **Transform and combine** for precise offsets, rotation and separate scale factors about the first selected object's bounding-box center.
- **Cut** subdivides a single simple territory. Start and end on its exterior and keep the intermediate line inside. Use the finish button and check both children. Union, intersection and subtraction take two selected territories in selection order. They create a result and keep the sources. Hide overlapping sources to examine it. These tools reject unsupported or ambiguous topology. Boolean inputs are limited to 2,048 vertices together.

## Appearance and tracing

Layers and groups provides named root layers, nested layers, grouping, order, visibility and locks. Select the current layer or a group before changing the container. A group controls its members' order and visibility. Select the individual members to transform them together. **Apply style** assigns the current settings to selected objects. **Edit shared style** previews a change to all users of the first object's style. Use Advanced style for map or screen units, line joins, dash lengths, alpha, gradient stops and font settings. Load settings before applying. Typed properties accept a JSON object, for example

```json
{
  "capital": {"type": "boolean", "value": true},
  "depth": {"type": "quantity", "value": {"amount": 14, "unit": "fathoms"}}
}
```

**Files and recovery → Trace PNG** adds a locked tiled reference. Unlock it to change opacity or transform it, then lock it again. Texture uses the first available raster's overview as a repeating tile. The original raster remains a local Atlas asset. Use separate layers for coasts, ridges, rivers, forests, settlements, labels and political boundaries. Symbols, hatches, gradients and dashes can distinguish them without requiring article links.

## Keyboard

With the canvas focused, use V for Select, N for Nodes, P for Pen, B for Bézier, M for Measure and F for focus. Use +, − and 0 for zoom and fit. Arrows nudge selected objects or pan without selection. Shift increases the step tenfold. Enter finishes, Shift+Enter closes, Backspace removes the latest point and Escape cancels. Delete previews removal. Ctrl or Command with D duplicates, G groups, S saves, Z undoes and Shift+Z redoes.

## Files and recovery

- A preview is temporary. When moving a border node, check the affected feature count. A locked neighbor prevents the move. **Apply preview** writes a local draft. Undo, redo and applied edits use checked local recovery. **Save Atlas** publishes the map JSON for Git. Wait for sketch protection to finish before leaving. Resume a recovered sketch only after checking the map and era. A sketch saves path points, tool, layer and name. Reselect a target for a cut or additional ring and recheck appearance. An interrupted drag may be lost.
- On an external change, reopen and inspect the draft. **Save a copy** creates an independent map. The original recovery is retained. Check Wiki and Timeline references before discarding anything. An independent map does not redirect existing references. Back up and commit the original v1 map before explicitly upgrading. Older applications cannot open v2. Keep the whole workspace, including raster assets, for a complete backup.
- SVG is for exchanging artwork. Export one era's visible vector drawing to a **new** file. The object filter is ignored. Authored text is public. Links, properties, history, generated labels, locks, grouping and Atlas IDs stay in the Atlas workspace. Keep that workspace to preserve semantics. Import creates fresh decorative objects in a new layer. It never updates features by SVG ID. Hide reference images before export. Patterns and textures cannot be exported. Convert elliptical arc commands to cubic paths first. Circle and ellipse elements are approximated with four cubic segments in the preview. Check the result before applying. Plain object titles become names. Comments, descriptions and group titles are omitted. Inline supported presentation attributes and remove CSS, scripts, external resources and unsupported XML. A rejected import leaves the map unchanged.

See [interaction verification](docs/vector-editor/interaction-verification.md) and [implementation evidence and limits](docs/vector-editor/implementation.md) before working on a production world.
