# Tutorials and the Sere Basin sample

The first launch offers a walkthrough above the workspace. Choose **Skip onboarding**
to dismiss the prompt or **Tutorials** to start. The app remembers that choice in
the local WebView profile. Open **Tutorials** at any time, use **Topic** to skip to
an exercise, and use **Restart tutorial** to return to Workspaces. Opening the
panel from Atlas or Timeline selects the corresponding topic. The panel is
optional and can stay open while you work.

## Practice world

Choose **Tutorials → Open sample workspace**. Loreforge opens **Start Here**
if it still exists. The installed sample is fully offline. The Sere Basin has 37
original articles about the two banks of a failing waterway and the people who
have to divide its upkeep.

| Try this | In the sample |
| --- | --- |
| Write, search and navigate the wiki | Follow the basin overview to Fenward through a labeled wiki link. Hover over a link and visit Backlinks. Look up Glassbreak under its alias, The Weir Failure. |
| Combine tags and properties | Filter on `geography/settlements` and search for `ferry`. Inspect Fenward’s population, ferry landing status, and references to the Reed Compact and Atlas. Apply a built-in template to a fresh practice article. |
| Compare maps and measure shapes | Sere Basin overview has the two borders, routes and settlements, with eras before and after the accord and a scale in reed-miles. Linn Reach shows the weir and lock sites in tow-chains. Inspect a route’s length, measure a segment, or select the Reed Compact polygon to see its area and an unclaimed pool inside it. |
| Convert dates | In Timeline, enter `charter/founding/0/7/0` and convert to calendar ID `bell`. This is Bell year 1, day 1, time 0 and absolute tick `basin@360`. The calendars share this axis and anchor relationship. Charter years have two months and an intercalary day in every fourth internal year, and their days take 60 ticks. Bell days take 48 ticks and use ordinal days. |
| Explore uncertainty and relationships | Survey Season overlaps Accord Talks. Glassbreak precedes and causes the survey. The Lantern Vigil is approximate and the undated Old Weir Register appears under Unplaced events. The Dry Channel track records a hypothetical outcome alongside the canonical basin history. |
| Inspect historical geography | Inspect Glassbreak at `basin@60` and open the Old Weir map target. Inspect Opening of the New Lock at `basin@600` and open the lock target. The map's historical feature and layer validity changes with the date. Clear the date to edit again. |

Tutorials also cover creating a workspace, editing shared geography, creating a
calendar, Git synchronization, and restoring revisions or recovering drafts.
See [Wiki links](LINKS.md), [metadata](METADATA.md), [Atlas](ATLAS.md),
[Timeline](CHRONOLOGY.md), and [workspace and Git setup](README.md).

## Isolation and reset

- The sample is a regular editable Markdown/JSON workspace in a unique
  directory under `sample-copies` in Loreforge’s application data folder.
  The workspace header displays its path and labels it as a sample.
- **Return to my workspace** opens the last regular workspace. Loreforge
  remembers that regular workspace on restart. Choose **Open sample workspace**
  again to resume the current practice copy.
- **Reset sample workspace… → Open fresh copy** creates and validates a new
  sample before changing which copy opens by default. It keeps the previous
  directory and recovery data on disk. Record the visible path if you want to
  find earlier practice work. Old copies and their journals use disk space
  until manually removed. No ordinary workspace is changed or deleted.
- Normal unsaved-edit guards apply. Save or discard pending editor changes
  before switching. Each sample copy has its own applied Atlas and Timeline
  recovery journals.
- Git commands are disabled for the managed sample. Git lessons explain setup
  and recovery for an ordinary private clone. The app performs no network
  operations during onboarding or sample installation.

## Scope and fixture

The guide presents contextual steps and navigation shortcuts. It does not
record task completion. Alternative accounts use tracks and canon labels on a
shared axis. Branch inheritance and automatic account reconciliation are
unavailable. Calendars and advanced event records use the existing JSON
editors. Atlas uses static PNG basemaps and planar scale. The sample demonstrates
historical vectors over a common raster.

Source Markdown, the tag registry, chronology, and source artwork are under
`core/fixtures/sere-basin/`. The app embeds these files and materializes
both rasters through the same tiler used by Atlas import. The output uses ordinary
workspace files. Core integration tests open the real sample with the regular
workspace service and check links, references, map geometry, raster tiles,
calendar conversion, overlaps, and reset isolation. Test copies are temporary.

## Resume a walkthrough

The WebView stores the last topic number alongside the welcome preference.
Reopen **Tutorials** from Wiki after restarting to resume it. Atlas and
Timeline open their own topics when invoked from those tools. **Restart
tutorial** selects Workspaces without resetting the sample or changing the
active folder. If local storage is unavailable, the controls still work for
the current session. Tutorial progress contains no workspace path or prose.

**Reset sample workspace** installs a fresh directory and changes the sample
selection. It leaves the previous copy and its recovery journals intact.
There is no automatic cleanup or in-app recursive deletion. If the previous
regular workspace path is missing or redirects elsewhere, choose the intended
folder explicitly. The sample stays open after a failed return.

## Vector practice

Choose the vector drawing topic and open the sample workspace. Follow [Sketch a new border](core/fixtures/sere-basin/articles/start-here.md) and the [vector walkthrough](VECTOR.md). The practice command creates a fresh map from the checked-in Canal districts fixture with a new map ID. This leaves the two original maps in their original v1 format. Sample reset opens a fresh copy. The previous workspace and any additional maps remain on disk.
