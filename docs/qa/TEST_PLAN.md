# Phase 06A · Execution plan for the next tester

**Target** [design/prototype-sage at a0eada708b80b14fc5a0c88c378c30561f170006](https://github.com/Lein-zu/Wiki-test.-/tree/a0eada708b80b14fc5a0c88c378c30561f170006). **Status** prepared, not executed in 06A. Use the [prior evidence](TECHNICAL_AUDIT.md) when it satisfies the exact build, fixture and environment. Run the missing cases first. Later candidates require a new recorded SHA. Do not carry a pass across a changed path without checking its dependencies.

## Scope and evidence

- Start with V1–V3, S1, D1 and M1. A failure on this revision is useful evidence. Keep unrelated cases running in new fixtures. Stop the affected case on unexpected data modification, preserve a copy and compare hashes before any retry. Leave fixes, publication, installer delivery and merges to separate authorization.
- Use a disposable non-administrator desktop user, test-only WebView2 data, synthetic workspaces and temporary local Git repositories. No real workspace, remote push, secrets or cloud sync. Use a separate clone for modified test harnesses. No modifications to release binaries for acceptance. Keep logs and captures outside tracked files, with paths and account identifiers redacted.
- Record one row per case and environment. Use **PASS** only for every listed criterion, **FAIL** for an observed deviation, **BLOCKED** for a missing prerequisite, **INCONCLUSIVE** for incomplete evidence and **SKIPPED** with reason for a deliberate omission. A skipped or ignored test is never a pass. A successful reproduction still means the product case failed.
- Include case and LF06 ID, date, full SHA, baseline, OS/build, runtime versions, CPU/RAM, GPU/driver, power mode, scale, viewport, motion/contrast, fixture hash, steps, expected, actual, time, exit status and evidence paths. Preserve plain command output, browser errors, before/after screenshots, process samples and file differences. Identify whether the service was native, a bridge or mocked. Reuse IDs in [BUG_LOG](BUG_LOG.md) and [ARCHITECTURAL_RISKS](ARCHITECTURAL_RISKS.md).

## Setup

Use Git, rustup, a C/C++ linker, Node 20+, Python 3.10+ with venv, and a free local port 8921 for the optical probe. On Linux use Ubuntu 22.04 x86-64 with Bash and a desktop session for interactive Playwright. On Windows use x64 Windows 11 build 22621 or newer with Visual Studio 2022 C++ tools, Windows SDK, WebView2 Runtime, Git, Rust MSVC, PowerShell and Python. Record a second fallback environment if available. Install dependencies before taking the desktop offline.

Run from a fresh parent directory. Use Git Bash or Bash for shell blocks. Windows PowerShell commands assume the same pinned checkout on the Windows test machine.

```bash
set -euo pipefail
git clone --branch design/prototype-sage --single-branch https://github.com/Lein-zu/Wiki-test.-.git loreforge-qa
cd loreforge-qa
PIN=a0eada708b80b14fc5a0c88c378c30561f170006
BASE=f9326ea2a3401d18fa7d8c92b48496beb3a9a698
git switch --detach "$PIN"
test "$(git rev-parse HEAD)" = "$PIN"
git status --short
export RUSTUP_TOOLCHAIN=1.100.1
rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown
rustc -Vv
cargo -V
git --version
```

Linux setup, from repository root. Keep the venv active across browser cases.

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config python3-venv libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
python3 -m venv ../lf-qa-venv
source ../lf-qa-venv/bin/activate
python -m pip install playwright==1.52.0 pillow==11.2.1
python -m playwright install --with-deps chromium
cargo install wasm-bindgen-cli --version 0.2.130 --locked
node --version
wasm-bindgen --version
mkdir -p evidence
```

### B1 · Locked build and regression inventory · LF06-028

Run once per relevant host. Use the narrower commands below to isolate a failure if the suite has already run. Cargo audit requires an available advisory database. Record its update time, and distinguish a fetch error from a security finding.

```bash
(
  cd rust-app
  cargo fmt --all -- --check
  cargo test --locked -p loreforge-core
  cargo test --locked -p loreforge-core --no-default-features --lib
  cargo clippy --locked -p loreforge-core -p loreforge --all-targets -- -D warnings
  cargo clippy --locked -p loreforge-ui --target wasm32-unknown-unknown -- -D warnings
  cargo test --locked -p loreforge
  cargo tree --workspace --locked -i paste
  cargo tree --workspace --locked -i proc-macro-error2
  cargo install cargo-audit --locked --version 0.23.0
  cargo audit
)
```

Expected zero compile, lint, formatting and unignored test failures. Compare totals and platform exclusions with the audit. Explain discrepancies. Confirm the private preview, binary tile, stale generation, large calendar, sample reset and material rollback cases actually ran. List both historical advisories and any new ones separately. Passing this case requires a recorded disposition for all warnings and no untriaged vulnerability. Leave maintenance risk open while affected versions remain.

### B2 · Browser fixtures and baseline checks

From repository root on Linux. Build the client and the temporary native vector bridge before running manual browser cases. A production Tauri build may replace `dist`. Rebuild these fixtures if switching build modes.

```bash
node design/prototype/tests/contracts.cjs
bash design/phase04/build.sh
(cd rust-app && cargo build --locked -p loreforge-core --example vector_bridge)
(cd rust-app && python tests/atlas_browser_smoke.py)
(cd rust-app && python tests/chronology_browser_smoke.py)
(cd rust-app && python tests/vector_browser_smoke.py)
```

Expected all commands exit zero. A failed `cmp` is source drift. Record which asset differed before proceeding. Require no script exception, lost selection, misrouted command or broken journal checks. The vector smoke bridges to a temporary Rust workspace. The other browser fixtures simulate services. For P1, enable the optional dense workload on this same vector smoke invocation to avoid a duplicate run.

### W · Native desktop without an installer

From the Windows checkout root, in a fresh disposable desktop user. The profile directory isolates WebView2. The fresh OS account also isolates native app data. Use the ordinary release build for acceptance and the debug build only for diagnostics.

```powershell
$ErrorActionPreference = 'Stop'
$env:RUSTUP_TOOLCHAIN = '1.100.1'
$env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $env:TEMP ("LFQA-" + [guid]::NewGuid())
Set-Location rust-app
cargo install trunk --version 0.21.14 --locked
if ($LASTEXITCODE) { throw 'Trunk setup failed' }
cargo install tauri-cli --version 2.13.1 --locked
if ($LASTEXITCODE) { throw 'Tauri CLI setup failed' }
cargo tauri build --no-bundle -- --locked
if ($LASTEXITCODE) { throw 'Release build failed' }
$lf = Start-Process .\target\release\loreforge.exe -PassThru
Set-Location ..
```

Expected a responsive main window with no development server. If using a diagnostic session, close the release app first, enter `rust-app` and run `cargo tauri dev` with the synthetic account. Do not attach to a personal session. Record release results separately.

### F · Shared disposable data

Use the following setup in Bash from any temporary parent with Python. It creates two workspaces, each with two articles, a local Git history and no remote. Python prints their paths. Keep an untouched copy of the printed root for each destructive simulation. Use Workspace → Choose workspace to open A. A clean load must list both articles. Create a third empty directory with no articles for empty-state checks. Also use Onboarding to open the isolated Sere Basin sample for prelinked maps and dates. Return to A before storage tests.

```bash
python - <<'PY'
from pathlib import Path
import subprocess, tempfile
base = Path(tempfile.mkdtemp(prefix="lf06-"))
for label in ("A", "B"):
    root = base / label
    folder = root / "articles"
    folder.mkdir(parents=True)
    (folder/"port.md").write_text(f"# Port {label}\n\n[[river]] café\n", encoding="utf8")
    (folder/"river.md").write_text(f"# River {label}\n\nWaterway {label}\n", encoding="utf8")
    def git(*args):
        subprocess.run(["git", "-C", str(root), *args], check=True)
    git("init", "-b", "main")
    git("config", "user.name", "Fixture")
    git("config", "user.email", "fixture@example.invalid")
    git("add", "articles")
    git("commit", "-m", "Disposable QA baseline")
    print(root)
PY
```

Before and after disk operations, run `git -C "$A" status --short` and `git -C "$A" diff -- articles` in Bash, setting `A` to the printed path. Use `git -C "$A" ls-files --others --exclude-standard` to include new files. For a byte inventory, run the following with the workspace closed or idle. Compare authored files separately from journals.

```bash
python - "$A" <<'PY'
from pathlib import Path
import hashlib, sys
base = Path(sys.argv[1])
for p in sorted(base.rglob("*")):
    if ".git" not in p.parts and p.is_file() and not p.is_symlink():
        print(hashlib.sha256(p.read_bytes()).hexdigest(), p.relative_to(base))
PY
```

## Vector editing and recovery

### V1 · Draft history, picking and editing · LF06-001, LF06-015

1. Use W or B2 with the interactive harness in V3 in normal mode. Open Atlas → Vector maps → Practice · Canal districts. Inspect the empty Vector route first in a fresh workspace. Wait ten seconds without input. Require a stable empty state, no render loop and no repeating status or map requests.
2. Fit the board. With Polygon, click three interior vertices. Focus the canvas, press Ctrl+Z then Ctrl+Y. Compare the toolbar buttons, Back one point and a new point after undo. Expect 3 → 2 → 3 points, redo cleared after divergence and unchanged saved history. Record the refusal message or disabled controls separately.
3. Cancel. Draw an open Pen path and Finish. Apply if offered. Draw a rectangle. Record active tool and fill. Use Select at center, then within 8 CSS px of the edge, then Find object. Repeat with an explicitly filled rectangle. Test a locked and a hidden layer. Expected the filled center, visible edges and list to select the same eligible ID. For an unfilled outline record whether the UI explains edge-only picking. No selection on a disabled layer.
4. Use Nodes, Insert, Erase node and Select to change geometry, move, scale, rotate and delete a copy. Reject one preview and accept another. Undo and redo one applied transaction at a time, Save Atlas, reopen. Require exact saved geometry and style, no duplicate edits or prior preview after cancel. Repeat one key shortcut while typing in Name / text. Only text should change.

### V2 · Canvas limits and interrupted input · LF06-002, LF06-016

Create a 400 × 1200 map with New vector map. Fit to an 1120 × 760 window, leaving wide margins. Start a Polygon in a margin, drag Rectangle across each edge, and draw Pencil and Bézier handles across a corner. Repeat one point with Ctrl, snap, zoom and pan. Drag an existing node beyond the map, release outside the board, then Alt+Tab mid-drag and return. In an interactive browser run, release capture on a drag using this one-shot console listener before pressing down.

```js
document.querySelector('.vector-board').addEventListener('pointerdown', e => {
  const board = e.currentTarget, id = e.pointerId
  requestAnimationFrame(() => {
    if (board.hasPointerCapture(id)) board.releasePointerCapture(id)
  })
}, {once:true})
```

Record actual map coordinates, overlay screenshots and any validation message. Inspect the sketch after reopen. Require no gesture painted outside the map, no outside draft anchors, no unintended edit after cancellation or re-entry and no invalid committed document. An eventual native rejection is insufficient for the preview criterion. Off-sheet control handles must not draw uncontrolled geometry beyond the clipping boundary.

### V3 · Recovery faults and delayed reads · LF06-003, LF06-012

Requires B2 and a graphical Linux session. From the repository root use the following **in-memory test harness only**. Set `MODE` to `read`, `replace`, `hold` or `normal`. Restart the command for each distinct case. It reuses the project's temporary workspace and Chromium test setup and pauses for manual interaction in Playwright Inspector. The release client and repository files stay unchanged.

```bash
MODE=read PWDEBUG=1 python - <<'PY'
from pathlib import Path
import os
p = Path("rust-app/tests/vector_browser_smoke.py").resolve()
s = p.read_text()
mode = os.environ["MODE"]
assert mode in {"normal","read","replace","hold"}
hook = r"""
    if (cmd === "atlas_vector_sketch") {
        const kind = args.action.action
        console.log("sketch", kind)
        if (!window.qaFired && kind === "MODE") {
            window.qaFired = true
            throw "QA one-shot " + kind
        }
        if ("MODE" === "hold" && kind === "read") {
            const value = await window.native(cmd, args)
            if (value.failure) throw value.failure
            if (value.data) {
                window.qaHeld = true
                await new Promise(resolve => { window.qaRelease = resolve })
            }
            return value
        }
    }
""".replace("MODE", mode)
assert s.count("    switch(cmd) {") == 1
s = s.replace("    switch(cmd) {", hook + "\n    switch(cmd) {")
a, b = s.index('    button("Atlas").click()'), s.index('if __name__ == "__main__":')
s = s[:a] + '''    page.on("console", lambda m: print(m.text, flush=True))
    page.pause()
    assert not errors, errors

''' + s[b:]
exec(compile(s, str(p), "exec"), {"__file__":str(p), "__name__":"__main__"})
PY
```

1. At the pause, open Practice as in V1. In `read` expect a single simulated read failure. In `replace` place one Polygon point and wait for the injected failure. Confirm the appropriate error in each session. The next call is healthy. Try Cancel sketch where available, Reload map list, switching maps and Wiki. Require clear recovery status and a usable safe retry or explicit discard. Never silently unlock while a draft remains unprotected. Capture unavailable controls and persistent messages.
2. In `hold` create two distinct points and wait until protection completes. Exit canvas focus if needed, note the map name, set Map to Select a map, then reopen that same map. The prior native read response is held only when it contains a sketch. Confirm `window.qaHeld === true` in Chromium DevTools. Attempt a point at a different coordinate. Record editability and whether Wiki is enabled. In the console run `window.qaRelease()`. If offered, use Resume sketch and inspect every point. Pass if early input is blocked or reconciled without loss and the protected prior sketch remains recoverable. No held response means inconclusive.
3. Click Resume in Playwright Inspector to finish each session. Treat a harness error or missing native bridge separately from a failed product assertion.

### V4 · Proposal versus applied draft · LF06-017

In Practice select West, focus the board, press ArrowRight and confirm a preview. Cancel and check the unchanged base. Repeat, leave for Wiki, return, then try a different map with a proposal pending. Record whether the view survives or clearly discloses cancellation. Confirm the second map cannot apply the old receipt. Apply a fresh proposal and restart before Save Atlas. Expect an identified local draft with the new geometry. Save, reopen and require exactly one change. In `rust-app`, isolate receipt checks if needed with `cargo test --locked -p loreforge-core --test vector plan_is_private_single_use_and_revision_bound` and `cargo test --locked -p loreforge-core --test vector moved_sample_marker_survives_rename_and_switch_invalidates_preview`. A preview alone must never modify the saved map.

## Shell, accessibility and visual reference

### U1 · Command search and dialogs · LF06-004, LF06-005

Use W with Narrator and keyboard only. Repeat in the paused B2 browser if a focus trace is needed. Open File, Edit, View, Help and Ctrl+K from a known focused button. Record the accessible name and first focused element. Tab beyond the last control and Shift+Tab before the first. Press Escape without clicking. Open again and dismiss with the close button. Require focus inside on open, an inert background, a contained focus cycle, Escape at every focus position and return to the initiator. Inspect `document.activeElement` in the diagnostic session.

With panels visible, enter `zz_no_action_976` in Commands and press Enter. Require no route or concentration change. With query `calendars`, Enter should execute exactly one enabled match. With an unsaved article test a disabled navigation match. It must never invoke a different command. Repeat Ctrl+K while composing text and verify no character loss or duplicate command.

### U2 · Layout, preferences and vector focus · LF06-006, LF06-018

Use W and workspaces A and B. At 1440 × 900, check default widths 226 and 266 px. Verify 32 px title, 40 px tools and 24 px status heights. Drag both edges to their limits. Use Left/Right for 10 px steps. Require 200–260 px explorer, 240–300 px inspector, 40 px collapsed panels and an accessible value, minimum and maximum on each adjustable separator. Verify right-side direction and no invisible resize while collapsed. Enter concentration with only one panel collapsed. Exit and expect the exact prior state.

Repeat at 1001 and 1000 CSS px wide, 800 × 600, 125% and 150% display scale and 200% text zoom. Require a single revealed compact panel, no inaccessible focus stops or clipped primary actions. In Practice choose Focus canvas, then a layer or feature validity action, return, switch maps and reopen the explorer. Compare toolbar text, expanded state and real visibility. Switch A → B → A with remembering enabled. Only persistent panel geometry should return. Require no carried-over transient focus, hidden keyboard trap or inaccessible panel.

### U3 · Calendars and contrast · LF06-007, LF06-008, LF06-011

Use the Sere Basin sample with Charter Calendar and Bell Reckoning. Select the second, advance with Next, record the calendar and segment, open Timeline, then return. Repeat after a workspace switch. Expect the prior page within the same workspace and a valid new selection in the new workspace. On a named week inspect weekday text at standard width and below 650 CSS px. Use the browser contrast inspector on the effective background. The source calculation is reproducible from repository root.

```bash
python - <<'PY'
def lum(color):
    rgb = [v/255 for v in bytes.fromhex(color)]
    return sum(w*(v/12.92 if v <= .04045 else ((v+.055)/1.055)**2.4)
               for w,v in zip((.2126,.7152,.0722),rgb))
for paper in ("fcfaf7","ffffff"):
    print(paper, (lum(paper)+.05)/(lum("88775e")+.05))
PY
```

Require ≥4.5:1 for normal text and ≥3:1 for large text and meaningful boundaries. Use Space on a day, move away and return with Narrator. Require the selected state to be announced, visible focus and a matching axis/tick in Timeline and Atlas. Use four events on one day. Verify the complete set in Timeline and record whether the three-title preview leads to it. Check forced colors, reduced motion, keyboard-only operation and 200% zoom across all eight modules.

### Q1 · Production dependencies and visual acceptance · LF06-009, LF06-010, LF06-029

Requires B2. Use identical fonts, viewport, scale, data and state within each pair. Run in the repository root.

```bash
grep -n 'paths:' .github/workflows/{desktop,phase03,phase04,phase05}.yml
grep -n 'lab/kit.rs' rust-app/src/presentation.rs
python design/phase04/compare.py
python - <<'PY'
import json, pathlib
root = pathlib.Path("evidence")
r = json.loads((root/"phase04-report.json").read_text())
assert not r["page_errors"] and len(r["captures"]) == 33
for name,c in r["captures"].items():
    assert "error" not in c, (name,c)
    print(name, round(100*c["changed_fraction"],2), c["bounds"])
    a,b = c["geometry"]
    assert len(a) == 10 and a == b, (name,a,b)
    for kind in ("reference","production","diff"):
        assert (root/f"{name}-{kind}.png").is_file()
PY
```

1. Evaluate a path-only change to `design/phase03/lab/kit.rs` and its icon include against the printed patterns. No push is needed. Require production consumer checks to be scheduled and visual drift to require review. Document any missing trigger or absence of a gate even if all artifacts match.
2. Inspect every reference, production and diff triplet. Record each difference as fixture data, antialiasing, native composition, or structural/interaction mismatch. Review Atlas compass and rulers, Vector tools, layers and handles, Wiki paper and explorer, Timeline event position, calendar grid, workspace, settings and onboarding. Compare toolbar, title and status geometry, type, shadows, focus, overlays and compact controls. Inspect the computed top of `.timeline-event.instant`.
3. For each module also exercise populated, selected, empty, collapsed, loading and recoverable error states where applicable. Use the empty directory from F, sample content, the V3 delay and fault modes, or temporarily pause a test bridge response in the debugger. Record genuinely unavailable states. Check normal and reduced motion, including the reference press, hover, popup, panel retract and module entrance timings at `design/phase03/CONTRACTS.md:21-25`.
4. Require zero page errors, missing captures, unexplained layout changes, clipped actions or broken focus. Owner acceptance is required for structural deviations. A nonzero pixel count alone is neither a pass nor a failure. Separate visual review from workflow coverage in the results.

## Data integrity, errors and offline operation

### D1 · External edits, derived index and partial writes · LF06-014, LF06-027

Use W, F and a clean copy per fault. Targeted reruns from `rust-app` are `cargo test --locked -p loreforge-core --test workspaces`, `cargo test --locked -p loreforge-core --test links` and `cargo test --locked -p loreforge-core --test metadata`. Confirm `failed_index_rebuild_preserves_markdown_and_recovers_without_duplicates`, `disk_databases_and_sidecars_are_never_opened_as_the_index`, `invalid_versions_and_bulk_preflight_do_not_overwrite` and the platform-specific link/permission cases ran where supported.

1. In A verify Port's link, River's backlink and search for café. Rename River through the UI. Require a resolvable original reference and one backlink after Refresh disk and a full restart. Compare article bytes, tag counts and history. Duplicate titles must not silently redirect a link.
2. Edit Port in the UI without saving. In Bash use `printf '\nexternal-marker\n' >> "$A/articles/port.md"`. Attempt Save. Repeat on a copy with an externally removed article. Expect an explicit conflict, preserved external state, retained user text or recovery path, and no resurrection. Reopen and verify search. Read-only preflight must change zero files.
3. For a deterministic partial batch use a debug-only copy and a native debugger. Break at `rust-app/core/src/store.rs:261` inside `bulk_tags` when `i == 1` after the first success. Apply one tag to Port and River. Append an external marker to the second file using the path of `article.id` from the debugger. Resume. Require a visible one-of-two partial result, original second article plus external marker, a single changed tag and converged search, metadata and backlinks after reopening. A preflight denial does not cover this branch.
4. To isolate the final replace boundary, break after the final check and immediately before `persist` in `rust-app/core/src/store.rs:769-799` on an existing article. Record the file hash, edit it using a second local editor, then resume. A silent lost edit fails. For rename, interrupt after publishing the destination and before source removal in lines 324–363 on a separate copy. After restart require recoverable content, visible ambiguity if both exist and no silent misresolution. Preserve both files until comparison. Record power-loss durability separately as unverified without a disposable crash rig.

### D2 · Profile and raster recovery · LF06-026

In W, enable Remember panel layout, change panel widths in A and B and restart. Disable remembering and reopen. Inspect only test keys under `loreforge.layout.v1/` in a diagnostic WebView. Record retention separately from restoration. In a diagnostic session simulate storage failure before changing a preference or creating an unfinished raster sketch.

```js
const oldSet = Storage.prototype.setItem
Storage.prototype.setItem = function () { throw new DOMException("QA", "QuotaExceededError") }
```

Restore with `Storage.prototype.setItem = oldSet` or close this isolated diagnostic session. Expect usable defaults, no false durable-save claim, a visible at-risk warning for unsaved raster work and no contamination of the other workspace. Repeat the raster sketch with healthy storage. Restart and verify the correct map, era and points. Check that vector sketch recovery remains independent of profile quota.

### D3 · Atlas, timeline and sample regression control

Use W and F. Run the standard `atlas`, `chronology`, `sample` and `vector` integration targets from B1. To isolate them in `rust-app` use `cargo test --locked -p loreforge-core --test atlas --test chronology --test sample --test vector`.

- Open Onboarding, enter Sere Basin and follow an article → linked feature → dated event → article. Edit only the sample, reset it and return. Require untouched A and B hashes and resolved sample links. Check native picker cancellation, a valid local PNG or SVG import, non-clobber export and an unsupported file error. A rejected action must leave the current map usable.
- Pan and zoom the raster map, move a marker, undo, redo, switch era and inspect a historical date. Verify selection and historical restrictions. Apply a chronology edit, restart before publication, recover and Save. Reopen and verify the exact tick, links and order. Test a second external change while a draft is pending. Require conflict handling or explicit copy recovery.
- In disposable data interrupt after the journal exists and before Save, then reopen. In a debug copy break at the post-publication checkpoint in `rust-app/core/src/atlas/storage/session.rs:513-521` or `rust-app/core/src/chronology/storage.rs:438-475` and stop the process once. Require either the prior complete state or the new complete state with a recovery explanation. No double Apply, lost committed document or clean badge over a failed save.

### S1 · Native close guard · LF06-013

In W open A and wait until idle. Change an article and immediately use Alt+F4. Repeat once after the dirty indicator settles, then while a protected action is pending. Choose Keep working. Require exactly one prompt, intact text and an operable window. Save, wait for acknowledgement and verify a clean close. Check an unapplied chronology form separately.

For delayed delivery in a disposable diagnostic build, pause `editor_pending` in `rust-app/src-tauri/src/main.rs:20-22` on a true update after a false one, using a debugger that suspends only the delivering thread. Attempt native close. If the whole UI thread stops, record inconclusive. For failed delivery use a diagnostic frontend with a single rejected `editor_pending(true)` response before invoking native code. Record the status warning, the next successful acknowledgement and whether close can discard text. Never classify a mock-only observation as a native reproduction. Require protection or a safe recovery path throughout.

### S2 · Scoped Git, content handling and disconnected use · LF06-019, LF06-025

Run these targeted checks in `rust-app` if their B1 results are missing. Require a positive matching test count for each filter.

```bash
cargo test --locked -p loreforge-core --lib git::tests::
cargo test --locked -p loreforge-core --lib untrusted_markdown_cannot_emit_active_html
cargo test --locked -p loreforge-core --test vector exchange_adversarial_and_round_trip
cargo test --locked -p loreforge-core --test vector file_import_and_no_clobber
```

1. Open A via both workspace selection paths. Leave a test commit message unsubmitted, switch to B, then inspect label, message, scope and confirmation. Enter Workspace from Wiki, Atlas and Timeline in turn. Change only disposable records and commit locally through one scope. Verify `git -C "$A" show --name-only --format=oneline HEAD` and B's unchanged history. Require scope to match the visible action, no cross-workspace message or private confirmation reuse and no unrelated files staged. Use only the repository's local Git fixtures for remote mismatch, fast-forward, dirty state and divergence.
2. Close the app, disconnect external networking in the test VM, and launch the release executable again. Keep loopback available. Navigate all eight modules, author and save an article, reopen, search, use tags, open a local image map and edit the calendar. Use a plain Markdown paragraph containing literal HTML text, an ordinary external image reference and a local wiki link. Expect safe text, functional internal navigation, no outbound content fetch, external font/CDN dependency, missing icon or compulsory sync. Distinguish unrelated OS activity from the app's network trace.
3. In a throwaway profile without Git available, repeat authoring. Require readable Git status or a disabled Git action without blocking local work. If a supervised test Git helper is available, delay a local operation for five seconds, then release it. Record responsiveness, busy feedback and eventual recovery. A missing long-running process fixture leaves the timeout risk open. Restore networking only after saving evidence.

## Native materials and performance

### M1 · Win11 composition and safe fallback · LF06-020

Start W in a local desktop session at 100% scale with Windows transparency on, forced colors off, normal motion, Compact window off and Opaque surfaces off. Record build and WebView2 version. After the main window appears, the following read-only PowerShell check inspects the actual DWM attribute on the process launched in W. Define the type once, then repeat the query block after each transition. Use the Windows SDK definitions of [DWMWINDOWATTRIBUTE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwmwindowattribute) and [DWM_SYSTEMBACKDROP_TYPE](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type) for the numeric values.

```powershell
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class LFBackdrop {
  [DllImport("dwmapi.dll")]
  public static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out int value, int size);
}
'@
function Get-LoreforgeBackdrop {
    $lf.Refresh()
    $handle = $lf.MainWindowHandle
    if ($handle -eq [IntPtr]::Zero) { throw 'Main window unavailable' }
    [int]$value = 0
    $hr = [LFBackdrop]::DwmGetWindowAttribute($handle, 38, [ref]$value, 4)
    [pscustomobject]@{ Process = $lf.Id; HResult = $hr; Backdrop = $value }
}
Get-LoreforgeBackdrop
```

1. Expect HRESULT 0 and MAINWINDOW (2) for an eligible active window. Capture the title strip with the same wallpaper in active and inactive states. Check a diagnostic WebView's `document.documentElement.dataset.backdrop`, title background and controller alpha readback in `rust-app/src-tauri/src/materials/native.rs:61-75`. Eligible success needs native readback, a transparent controller, DOM mica state and a legible title strip. Compare the opaque toggle on the same host. The rest of the workspace must remain covered. A screenshot or DOM flag alone is insufficient.
2. Toggle Opaque surfaces, Reduce motion, Compact window, OS transparency off and a contrast theme separately. Check once before, then after bringing the window back into focus. Restore the original setting between cases. Expect opaque readable content, no glass under disabled conditions, no exposed desktop, stale transparent frame or unexpected input loss. On a supported host expect NONE (1) after disable. On an unsupported host allow the native call to fail with visible opaque fallback. Re-enable on the eligible host and require recovery.
3. Minimize and restore, change scale and move to another monitor if available. Record unavailable configurations. In `rust-app` isolate the mock check with `cargo test --locked -p loreforge never_reveal_without_a_confirmed_backdrop_and_controller`. Mock success covers call order. A failed solid restoration or stuck callback remains untested unless explicitly simulated. Do not treat Windows Server or a remote session as an eligible Win11 success.

### M2 · Liquid Glass optical isolation and compatibility · LF06-021

Start a loopback server from the repository root in its own terminal. Use a clean checkout without private files.

```bash
python -m http.server 8921 --bind 127.0.0.1
```

On Linux with B2 run `mkdir -p evidence` then `python design/phase05/check.py` from the same root in another terminal. On Windows start the same server on the Windows host. Use x64 Windows PowerShell with NuGet CLI on PATH, Python, .NET Framework and WebView2. This isolated probe restores the pinned SDK from NuGet before offline testing.

```powershell
$env:RUNNER_TEMP = Join-Path $env:TEMP ("LFProbe-" + [guid]::NewGuid())
New-Item -ItemType Directory -Force $env:RUNNER_TEMP, evidence | Out-Null
python -m pip install pillow==11.2.1
powershell.exe -NoProfile -File .\design\phase05\webview.ps1
if ($LASTEXITCODE) { throw 'WebView2 probe failed' }
python design/phase05/check.py evidence/webview2.png
if ($LASTEXITCODE) { throw 'Optical comparison failed' }
```

Stop the server with Ctrl+C. Require visible stripes, over 90 rim pixels and fewer than 10 central pixels changed at channel delta ≥15. Save PNG, JSON and runtime version. Require no remaining filter or lens tag after dismissal. A successful isolated probe is only the first half.

Run the paired application harness below once on Linux in a fresh checkout from Setup with neither `baseline` nor `paired` present. Keep the two products' target directory private to this test. The script stages instrumented copies in `dist`, so keep this checkout separate from acceptance builds.

```bash
git worktree add --detach baseline "$BASE"
bash design/phase05/build.sh
python design/phase05/browser.py
```

Expect no external requests, page exceptions, opaque pixel delta or repeated warm same-size menu encodes. In W check File, Edit, Help, Atlas floating tools and status against View, Commands and editor text. Resize a target through several distinct sizes, dismiss during decode, repeat at 150% DPI, then switch to opaque. Require a readable center, undistorted hit targets, no filters on excluded surfaces, fallback above 600 × 280 or 125,000 px² and cleanup after close. In a diagnostic client inspect `document.querySelectorAll('filter,[data-lens]').length` with every eligible target hidden. Expect zero after outstanding decodes settle.

### M3 · Native memory and cleanup · LF06-022

Use W and an equivalent release build from `git worktree add --detach ../lf-before "$BASE"`. Run only one build at a time, with separate disposable profiles. Match viewport, DPI, GPU, workspace contents, effects state and power mode. Prefer an 8 GB Windows 11 machine. Create two fixture PNGs with Pillow from a temporary directory.

```bash
python - <<'PY'
from PIL import Image, ImageDraw
for name,color in [("grid-a","ivory"),("grid-b","lightblue")]:
    im = Image.new("RGB",(4096,3072),color)
    d = ImageDraw.Draw(im)
    for x in range(0,4096,128):
        d.line((x,0,x,3071),fill="black")
    for y in range(0,3072,128):
        d.line((0,y,4095,y),fill="black")
    im.save(name+".png")
PY
```

Install `psutil==7.0.0` on the Windows test machine. With the app running use PowerShell from the repository root. The following samples ten minutes at one-second intervals. Stop after the last idle sample if finished sooner.

```powershell
New-Item -ItemType Directory -Force evidence | Out-Null
@'
import csv, psutil, sys, time
root = psutil.Process(int(sys.argv[1]))
with open(sys.argv[2], "x", newline="") as f:
    w = csv.writer(f)
    w.writerow(["elapsed_s","pids","private_bytes","rss_bytes","cpu_s"])
    start = time.monotonic()
    for _ in range(600):
        if not root.is_running(): break
        rows = []
        for p in [root] + root.children(recursive=True):
            try:
                m, t = p.memory_info(), p.cpu_times()
                rows.append((p.pid, m.private, m.rss, t.user + t.system))
            except (psutil.NoSuchProcess, psutil.AccessDenied): pass
        w.writerow([round(time.monotonic()-start,2), " ".join(str(x[0]) for x in rows),
                    *[sum(x[i] for x in rows) for i in (1,2,3)]])
        f.flush()
        time.sleep(1)
'@ | python - $lf.Id ("evidence\tree-" + $lf.Id + ".csv")
```

Record phase times. Idle 30 s after load. On separate maps use Trace PNG, pan, zoom, enter Vector, open and close File, hide the module and replace a map while tiles are loading. Run a warm-up then three equal blocks of five switches, allowing 30 s idle after each block. Return to an empty workspace, idle 60 s, close and check descendants. Verify that the process list includes WebView2 renderers and GPU, or mark memory totals incomplete. Record dedicated/shared GPU memory separately in Task Manager or Performance Monitor. Check working set, aggregate private bytes, CPU, retained DOM nodes, canvas/bitmap resources and JS heap in a separate diagnostic session. Report child churn when computing CPU deltas.

Pass the memory budget if matched median steady-state aggregate private bytes grow by ≤10% with complete process coverage and no sustained retention signal. Calculate `100 × (candidate / baseline − 1)` for equivalent phases. Report peaks and final idle samples separately. A monotonic rise after equal idle periods warrants a retained-object or allocation trace. Do not conclude a leak from working set, noisy GC or a single peak. No orphan app process, stale filter or map from a previous workspace may remain in use.

### P1 · Drawing latency, launch and module timing · LF06-023

Use B2 on Linux. Skip the first line if that option was enabled during B2. The second command runs a single release profile and includes checkpoint rotation.

```bash
(cd rust-app && LOREFORGE_VECTOR_BENCH=1 python tests/vector_browser_smoke.py)
(cd rust-app && PROFILE_N=30000 REPS=100 cargo test --locked --release -p loreforge-core --test vector desktop_route -- --ignored --nocapture)
```

Require no static path strokes during overlay dragging, at least 100 preview updates, identical recovered state and saved bytes, no command failure. Record p50, p95, p99, maximum and peak memory separately for renderer and native edit path. Compare the native edit median to the historical 50 ms goal and prior 67.90 ms result. Never report a callback interval as a completed transaction.

On W measure process launch to first usable workspace, then input to rendered destination for each module with the same dataset and scale. Use timestamped screen capture at 60 Hz or faster and OS process-start timestamps, or a local performance trace. Record first launch after a reboot and five consecutive warm launches. Include the WebView2 children. Separate first-ever profile creation from cold restart. Time Wiki → Atlas → Vector → Timeline → Calendars → Workspace → Settings → Onboarding → Wiki. Capture missed frames, long tasks and p95, plus raw samples. Compare warm ≤1.5 s, cold ≤3 s, each module ≤200 ms and animation budget 16.67 ms at 60 FPS. Flag overruns and measurement uncertainty explicitly. Use `design/phase05/windows.py` only in its original GitHub-hosted disposable environment. Never override its guard.

### P2 · Large corpus and queue feedback · LF06-024

From the repository root run these individual ignored workloads only if coverage for the target revision is missing.

```bash
(cd rust-app && cargo test --locked --release -p loreforge-core --test integrated_scale audit_scale -- --ignored --nocapture)
(cd rust-app && cargo test --locked --release -p loreforge-core --test chronology chronology_scale -- --ignored --nocapture)
```

For the UI close W, choose a fresh F copy and create a bounded local corpus. Set `A` to that test workspace only.

```bash
python - "$A" <<'PY'
from pathlib import Path
import sys
d = Path(sys.argv[1])/"articles"
assert (d/"port.md").exists() and (d/"river.md").exists()
for i in range(1000):
    with (d/f"qa-{i}.md").open("x",encoding="utf8") as f:
        f.write(f"# QA {i}\n\n[[river]]\n" + "local text "*(180000 if i==0 else 200))
PY
```

Open that copy, search for a unique title, refresh, change filters, switch modules and try a second navigation during load. Record command timings, queue feedback, peak memory and UI readiness. Expect 1,002 articles, 1,001 referencing documents for River, consistent results after reopen, no silent stale replacement, lost input, duplicate action or permanent busy state. Check memory and module targets using M3 and P1. Record indexing time separately because the guide gives no independent indexing threshold.

## Exit record

Supply the evidence table, environment manifest, unexecuted subcases and first failing step for each ID. Preserve distinctions between confirmed bugs, suspected risks and untested environments. A case with missing required hardware, simulated IPC only or missing screenshots cannot close its native or visual acceptance gate. Keep the audit revision as the immutable reference. Do not mark fixes, installer acceptance or merge readiness on the strength of this plan.
