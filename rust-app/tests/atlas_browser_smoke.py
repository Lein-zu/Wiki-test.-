"""Exercise the release WASM UI with a synthetic, local Tauri bridge."""

import functools
import http.server
import os
import re
import threading
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

site = Path(__file__).resolve().parents[1] / "dist"
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(http.server.SimpleHTTPRequestHandler, directory=site))
threading.Thread(target=server.serve_forever, daemon=True).start()

bridge = r"""
const id = "a".repeat(32);
const stable = "b".repeat(32);
const fresh = {map:{version:1,id,asset:id,title:"Synthetic world",raster:{width:1025,height:513},unit:"league",units_per_pixel:0.5,
    eras:[{id:"present",name:"Present",layers:[{id:"places",name:"Places",visible:true}],vertices:{},features:{},next_id:1}],next_era:1},
    token:"original",dirty:false,conflict:false,can_undo:false,can_redo:false};
let current = JSON.parse(localStorage.getItem("mock-map") || JSON.stringify(fresh));
let undo = null, redo = null;
let article = "# Capital\n\n[[Dock]] and [[Missing Place]].\n\n<!-- loreforge-id: " + stable + " -->\n";
let workspace = {generation:1,path:"/synthetic/atlas",is_default:true,is_git:false,git:null,git_note:null};
const save = () => {localStorage.setItem("mock-map",JSON.stringify(current)); return structuredClone(current);};
window.__ATLAS_CALLS = [];
window.mockMica = false;
window.guard = {active:0, peak:0, fail:false, hold:false, last:null};
window.__TAURI__ = { core: { invoke: async (cmd, args) => {
    window.__ATLAS_CALLS.push([cmd,args]);
    switch(cmd) {
      case "set_native_mica": return {active:args.enabled && window.mockMica,message:"Synthetic backdrop response"};
      case "editor_pending": {
        const guard = window.guard;
        guard.peak = Math.max(++guard.active,guard.peak);
        try {
          if (guard.hold) await new Promise(resolve => { guard.release = resolve; });
          if (guard.fail) throw "mock guard unavailable";
          guard.last = args.pending;
          return null;
        } finally { guard.active--; }
      }
      case "workspace": return [workspace,null];
      case "sample_workspace":
        if (args.generation !== workspace.generation) throw "stale workspace";
        return workspace = {...workspace,generation:workspace.generation+1,path:args.reset?"/sample/fresh":"/sample/current",is_default:false,is_sample:true};
      case "leave_sample":
        if (args.generation !== workspace.generation || !workspace.is_sample) throw "stale workspace";
        return workspace = {...workspace,generation:workspace.generation+1,path:"/synthetic/atlas",is_default:true,is_sample:false};
      case "chronology_open": return {document:{version:1},token:"empty",dirty:false,conflict:false,can_undo:false,can_redo:false};
      case "list_articles": return workspace.is_sample ? ["start-here"] : ["capital", "dock"];
      case "metadata_index": return JSON.stringify({registry:{version:1,tags:{"geography/ports":{path:"geography/ports",color:"#123abc",removed:false}},templates:{"Settlement":{properties:{"Population":{type:"number",value:0}}}}},expected:null,issue:null,articles:[],calendars:[]});
      case "article_catalog": return workspace.is_sample ? [{id:"start-here",title:"Start Here",aliases:[],stable:null,excerpt:"Sample"}] :
        [{id:"capital",title:"Capital",aliases:[],stable,excerpt:"Capital"}, {id:"dock",title:"Dock",aliases:[],stable:null,excerpt:"The harbor dock."}];
      case "backlinks": return args.id === "dock" ? ["capital"] : [];
      case "open_article": return args.id === "start-here" ? {id:"start-here",body:"# Start Here"} :
        args.id === "dock" ? {id:"dock",body:"# Dock\n\nThe harbor dock."} : {id:"capital",body:article};
      case "atlas_maps": return [{id,title:current.map.title,recovery:current.dirty,saved:true}];
      case "atlas_open": case "atlas_import": return structuredClone(current);
      case "atlas_tile": return Uint8Array.from(atob("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+ZrxsAAAAASUVORK5CYII="), t => t.charCodeAt(0)).buffer;
      case "atlas_bind_article": return stable;
      case "atlas_article_slug": return "capital";
      case "atlas_links": return [{map:id,map_title:"Synthetic world",era:"present",era_name:"Present",feature:"id-1",name:"Harbor"}];
      case "atlas_edit": {
        if(args.expected !== current.token) throw "unexpected token";
        undo = structuredClone(current);
        redo = null;
        const e = args.edit, era = current.map.eras.find(x => x.id === e.era);
        if(e.op === "fork_era"){
          const source = current.map.eras.find(x=>x.id===e.from);
          const fork = {...structuredClone(source), id:"past",name:e.name};
          fork.layers.push({id:"hidden",name:"Hidden",visible:false});
          fork.vertices.hidden=[701,301];
          fork.features.hidden={...fork.features["id-1"],name:"Hidden",layer:"hidden",shape:{kind:"marker",coordinates:"hidden"}};
          current.map.eras.push(fork);
          current.token="fork";
          current.dirty=true;
          return save();
        }
        if(e.op !== "put_feature") throw "unexpected edit " + e.op;
        const copy = structuredClone(e.feature);
        const resolve = v => {
          if(v.kind === "existing") return v.value;
          const id = "v-" + era.next_id++;
          era.vertices[id] = v.value;
          return id;
        };
        if(copy.shape.kind === "marker") copy.shape.coordinates = resolve(copy.shape.coordinates);
        if(copy.shape.kind === "line") copy.shape.coordinates = copy.shape.coordinates.map(resolve);
        if(copy.shape.kind === "territory") copy.shape.coordinates = copy.shape.coordinates.map(p => ({outer:p.outer.map(resolve),holes:p.holes.map(h => h.map(resolve))}));
        era.features[e.id || "id-" + (Object.keys(era.features).length + 1)] = copy;
        current.token = "edit-" + era.next_id;
        current.dirty = current.can_undo = true;
        current.can_redo = false;
        return save();
      }
      case "atlas_action": {
        if(args.action === "save") { current.dirty = false; current.token = "saved"; }
        if(args.action === "undo") { redo = current; current = undo; current.can_redo = true; }
        if(args.action === "redo") { undo = current; current = redo; current.can_redo = false; }
        return save();
      }
      default: throw new Error("unexpected IPC " + cmd);
    }
}}};
"""

with sync_playwright() as playwright:
    chromium = playwright.chromium.launch(headless=True, executable_path=os.environ.get("LOREFORGE_BROWSER_EXECUTABLE"), args=["--no-sandbox", "--disable-dev-shm-usage"])
    import runpy
    measure = runpy.run_path(str(site.parents[1] / "docs/design/verification/measure_ui.py"))["measure"]
    sample = chromium.new_page(viewport={"width": 1366, "height": 768})
    sample_errors = []
    sample.on("pageerror", lambda error: sample_errors.append(error.stack or str(error)))
    sample.add_init_script(bridge)
    sample.goto(f"http://127.0.0.1:{server.server_port}")
    measure(sample, "release-wasm")
    # Use a separate, disposable profile for layout round-trips.
    sample.get_by_role("button", name="Skip onboarding", exact=True).click()
    def control(name):
        return sample.get_by_role("button", name=name, exact=True)
    # Per-section visibility restores without rewriting v1 or storing lore.
    metadata = sample.locator(".metadata-panel")
    metadata.locator("summary").press("Enter")
    sample.wait_for_function("localStorage.getItem('loreforge.sections.v1')?.includes('wiki-properties=1')")
    sample.reload()
    expect(metadata.locator("summary")).to_be_visible()
    assert metadata.evaluate("e=>e.open")
    metadata.locator("summary").click()
    sample.wait_for_function("localStorage.getItem('loreforge.sections.v1')?.includes('wiki-properties=0')")
    path = sample.locator(".lf-status-path")
    path.focus()
    expect(path).to_be_focused()
    expect(path).to_have_css("white-space", "normal")
    nav = sample.get_by_role("separator", name="Resize navigator")
    nav.press("ArrowRight")
    expect(nav).to_have_attribute("aria-valuenow", "224")
    grip = sample.get_by_role("separator", name="Resize inspector")
    point = grip.bounding_box()
    sample.mouse.move(point["x"] + 5, point["y"] + 70)
    sample.mouse.down()
    sample.mouse.move(point["x"] - 15, point["y"] + 70)
    sample.mouse.up()
    expect(grip).to_have_attribute("aria-valuenow", "284")
    for digit, handle in (("2", nav), ("3", grip)):
        body = sample.locator(".lf-article-body")
        width = body.bounding_box()["width"]
        sample.keyboard.press("Control+Shift+" + digit)
        expect(handle).to_be_hidden()
        assert body.bounding_box()["width"] > width
        sample.keyboard.press("Control+Shift+" + digit)
        expect(handle).to_be_visible()
    control("Panels").click()
    sample.get_by_label("Workspace path and status", exact=True).uncheck()
    expect(sample.locator(".lf-status-path")).to_be_hidden()
    sample.get_by_label("Workspace path and status", exact=True).check()
    expect(sample.locator(".lf-status-path")).to_be_visible()
    sample.get_by_label("Tutorial bar", exact=True).uncheck()
    sample.keyboard.press("Escape")
    expect(control("Panels")).to_be_focused()
    sample.keyboard.press("Control+Shift+5")
    sample.keyboard.press("Control+Shift+6")
    sample.reload()
    expect(nav).to_have_attribute("aria-valuenow", "224")
    expect(grip).to_have_attribute("aria-valuenow", "284")
    for selector in (".lf-rail", ".tutorials", ".lf-document-tab"):
        expect(sample.locator(selector)).to_be_hidden()
    sample.keyboard.press("Control+Shift+5")
    sample.keyboard.press("Control+Shift+6")
    expect(sample.locator(".lf-rail")).to_be_visible()
    control("Panels").click()
    sample.get_by_label("Auto-hide main toolbar", exact=True).check()
    sample.keyboard.press("Escape")
    sample.locator("#article-body").click()
    expect(sample.locator("#lf-main-toolbar")).to_be_hidden()
    control("Panels").focus()
    expect(sample.locator("#lf-main-toolbar")).to_be_visible()
    control("Appearance").click()
    glass = sample.get_by_label("Liquid glass (experimental)", exact=True)
    expect(glass).to_be_disabled()
    sample.get_by_label("Performance mode", exact=True).uncheck()
    glass.check()
    sample.wait_for_selector(".lf-optics")
    sample.keyboard.press("Escape")
    # Inspect the same control at rest, hover, press and release.
    trigger = control("Workspace")
    sample.mouse.move(0, 0)
    sample.wait_for_timeout(220)
    def material():
        return trigger.evaluate("""e => {
            const s = getComputedStyle(e);
            return [s.backgroundColor, s.boxShadow, s.transform];
        }""")
    resting = material()
    trigger.hover()
    sample.wait_for_timeout(220)
    hovered = material()
    sample.mouse.down()
    sample.wait_for_timeout(220)
    pressed = material()
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        sample.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-pressed.png")
    sample.mouse.up()
    expect(sample.locator("#lf-workspace")).to_be_visible()
    assert resting[0] != hovered[0] and hovered[1] != pressed[1], (resting, hovered, pressed)
    sample.keyboard.press("Escape")
    expect(trigger).to_be_focused()
    sample.keyboard.press("Control+k")
    expect(sample.get_by_label("Search commands and articles")).to_be_focused()
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        sample.wait_for_timeout(250)
        sample.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-palette.png")
    print("Optical CSS request (not a pixel test)", sample.locator("#lf-palette").evaluate("e=>getComputedStyle(e).backdropFilter"))
    sample.emulate_media(reduced_motion="reduce")
    expect(sample.locator("#lf-palette")).to_have_css("backdrop-filter","none")
    sample.keyboard.press("Escape")
    control("Focus").click()
    expect(nav).to_be_hidden()
    expect(grip).to_be_hidden()
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        sample.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-writing-focus.png")
    # Inspect actual responsive markup, not only the independent CSS fixture.
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        for width, height in ((1280,720),(1920,1080)):
            sample.set_viewport_size({"width":width,"height":height})
            sample.wait_for_timeout(250)
            expect(sample.locator(".lf-article-body")).to_be_in_viewport()
            sample.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / f"wasm-writing-{width}.png")
    sample.evaluate("localStorage.setItem('loreforge.sections.v1','wiki-properties=invalid|unknown=1|atlas-layers=1')")
    sample.reload()
    expect(metadata.locator("summary")).to_be_visible()
    assert not metadata.evaluate("e=>e.open")
    sample.wait_for_function("localStorage.getItem('loreforge.sections.v1')?.includes('atlas-layers=1')")
    assert "unknown=" not in sample.evaluate("localStorage.getItem('loreforge.sections.v1')")
    # Storage policy denial must not compromise the active workbench.
    sample.add_init_script("""(() => {
        for (const method of ['getItem','setItem']) {
            const native = Storage.prototype[method];
            Storage.prototype[method] = function(key,...args) {
                if (key === 'loreforge.sections.v1') throw new DOMException('Denied','SecurityError');
                return native.call(this,key,...args);
            };
        }
    })()""")
    sample.reload()
    expect(metadata.locator("summary")).to_be_visible()
    metadata.locator("summary").press("Space")
    assert metadata.evaluate("e=>e.open")
    metadata.locator("summary").press("Space")
    assert not metadata.evaluate("e=>e.open")
    assert not sample_errors, sample_errors
    sample.close()
    browser = chromium.new_context(viewport={"width": 1280, "height": 920})
    page = browser.new_page()
    exceptions = []
    page.on("pageerror", lambda error: exceptions.append(error.stack or str(error)))
    page.add_init_script(bridge)
    page.goto(f"http://127.0.0.1:{server.server_port}")
    expect(page.locator(".lf-shell")).to_be_visible()
    page.keyboard.press("Control+k")  # No prior focus inside the workbench.
    expect(page.get_by_label("Search commands and articles")).to_be_focused()
    expect(page.locator(".lf-workbench")).to_have_attribute("inert", "")
    page.keyboard.press("Escape")
    expect(page.get_by_role("button", name="Command palette")).to_be_focused()
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        page.wait_for_timeout(250)  # Capture the settled surface.
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-onboarding.png")
    page.get_by_role("button", name="Skip onboarding", exact=True).click()
    expect(page.get_by_role("button", name="Skip onboarding", exact=True)).to_have_count(0)
    assert not page.evaluate("window.__ATLAS_CALLS.some(([cmd]) => cmd === 'sample_workspace')")
    page.get_by_role("button", name="Tutorials", exact=True).click()
    page.get_by_label("Topic", exact=True).select_option(label="Git sync and recovery")
    expect(page.get_by_text("Use a separate private GitHub lore repository.", exact=False)).to_be_visible()
    page.reload()
    expect(page.get_by_role("button", name="Skip onboarding", exact=True)).to_have_count(0)
    page.get_by_role("button", name="Tutorials", exact=True).click()
    expect(page.get_by_label("Topic", exact=True)).to_have_value("6")
    page.get_by_role("button", name="Restart tutorial", exact=True).click()
    expect(page.get_by_label("Topic", exact=True)).to_have_value("0")
    page.get_by_role("button", name="Open sample workspace", exact=True).click()
    expect(page.get_by_label("Article slug", exact=True)).to_have_value("start-here")
    expect(page.locator(".status")).to_contain_text("Opened the Sere Basin sample workspace.")
    page.get_by_role("button", name="Reset sample workspace…", exact=True).click()
    page.get_by_role("button", name="Cancel reset", exact=True).click()
    assert not page.evaluate("window.__ATLAS_CALLS.some(([cmd,args]) => cmd === 'sample_workspace' && args.reset)")
    page.get_by_role("button", name="Reset sample workspace…", exact=True).click()
    page.get_by_role("button", name="Open fresh copy", exact=True).click()
    expect(page.locator(".lf-status-path")).to_have_text("/sample/fresh")
    expect(page.locator(".lf-status-path")).to_have_attribute("title", "/sample/fresh")
    expect(page.locator(".lf-title-path")).to_have_count(0)
    page.get_by_role("button", name="Hide tools", exact=True).click()
    expect(page.locator("#lf-main-toolbar")).to_be_hidden()
    expect(page.get_by_role("button", name="Show tools", exact=True)).to_be_visible()
    page.wait_for_function("localStorage.getItem('loreforge.appearance.v1')?.split('|').at(-1) === '0'")
    page.keyboard.press("Control+Shift+1")
    expect(page.locator("#lf-main-toolbar")).to_be_visible()
    page.wait_for_function("localStorage.getItem('loreforge.appearance.v1')?.split('|').at(-1) === '1'")

    page.get_by_role("button", name="Workspace", exact=True).click()
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        page.wait_for_timeout(250)  # Capture the settled surface.
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-workspace.png")
    page.get_by_role("button", name="Return to my workspace", exact=True).click()
    page.get_by_role("button", name="Workspace", exact=True).click()
    page.keyboard.press("Control+k")
    palette = page.get_by_role("dialog", name="Search and commands")
    expect(palette).to_be_visible()
    search = palette.get_by_label("Search commands and articles")
    expect(search).to_be_focused()
    search.fill("dock")
    expect(palette.get_by_role("button", name=re.compile("Dock"))).to_be_visible()
    page.keyboard.press("Escape")
    expect(palette).to_be_hidden()
    expect(page.get_by_role("button", name="Workspace", exact=True)).to_be_focused()
    page.get_by_role("button", name="Appearance", exact=True).click()
    shell = page.locator(".lf-shell")
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        page.wait_for_timeout(250)  # Capture the settled surface.
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-settings.png")
    mica = page.get_by_label("Native Windows Mica", exact=True)
    expect(mica).to_be_checked()
    expect(shell).to_have_attribute("data-material", "opaque")
    page.evaluate("window.mockMica = true")
    mica.uncheck()
    page.wait_for_function("localStorage.getItem('loreforge.mica.v1') === '0'")
    mica.check()
    expect(shell).to_have_attribute("data-material", "mica")
    page.wait_for_function("localStorage.getItem('loreforge.mica.v1') === '1'")
    page.get_by_role("combobox", name="Appearance", exact=True).select_option("dark")
    expect(page.locator(".lf-shell")).to_have_attribute("data-theme", "dark")
    page.get_by_label("Performance mode").check()
    expect(page.locator(".lf-shell")).to_have_attribute("data-performance", "true")
    expect(shell).to_have_attribute("data-material", "opaque")
    expect(mica).to_be_disabled()
    page.wait_for_function("window.__ATLAS_CALLS.filter(([cmd]) => cmd === 'set_native_mica').at(-1)?.[1].enabled === false")
    expect(page.locator("#lf-appearance")).to_have_css("box-shadow", "none")
    expect(page.locator("#lf-appearance")).to_have_css("animation-duration", "0s")
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        page.wait_for_timeout(250)  # Capture settled chrome after module entry.
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-dark-performance.png")
    page.get_by_role("combobox", name="Appearance", exact=True).select_option("light")
    page.get_by_label("Performance mode").uncheck()
    expect(shell).to_have_attribute("data-material", "mica")
    page.evaluate("window.mockMica = false; window.dispatchEvent(new Event('focus'))")
    expect(shell).to_have_attribute("data-material", "opaque")
    page.get_by_role("button", name="Appearance", exact=True).click()

    expect(page.locator(".lf-status-path")).to_have_text("/synthetic/atlas")
    page.get_by_role("button", name="Tutorials", exact=True).click()
    page.get_by_role("button", name="Read", exact=True).click()
    page.get_by_role("button", name="+ New", exact=True).click()
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        page.wait_for_timeout(250)  # Capture the settled surface.
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-new.png")
    page.locator("#lf-new").get_by_role("button", name="Article", exact=True).click()
    expect(page.get_by_label("Markdown", exact=True)).to_be_visible()
    page.get_by_role("button", name="Atlas", exact=True).click()
    page.get_by_label("Map", exact=True).select_option("a" * 32)
    expect(page.locator("svg image").first).to_have_attribute("href", re.compile(r"^blob:"))
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        page.wait_for_timeout(250)  # Capture settled chrome after module entry.
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-atlas.png")
    settings = page.locator(".atlas-settings")
    layers = page.locator(".lf-atlas-layers")
    settings.locator("summary").click()
    settings.get_by_label("Distance unit").fill("uncommitted unit")
    layers.locator("summary").click()
    settings.locator("summary").click()
    expect(settings.get_by_label("Distance unit")).to_be_hidden()
    expect(layers.get_by_role("button", name="Add layer")).to_be_visible()
    settings.locator("summary").click()
    expect(settings.get_by_label("Distance unit")).to_have_value("uncommitted unit")
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        layers.scroll_into_view_if_needed()
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-atlas-layers.png")
    settings.locator("summary").click()
    layers.locator("summary").click()
    page.wait_for_function("localStorage.getItem('loreforge.sections.v1').includes('atlas-layers=0')")
    page.locator('.atlas').evaluate('e=>e.scrollTop=0')
    assert page.locator("svg image").first.evaluate("(e) => e.namespaceURI") == "http://www.w3.org/2000/svg"
    page.get_by_role("button", name="Panels", exact=True).click()
    dates = page.get_by_label("Historical date and validity", exact=True)
    dates.uncheck()
    expect(page.locator(".atlas .chronology-date")).to_be_hidden()
    expect(page.locator(".lf-validity")).to_be_hidden()
    dates.check()
    expect(page.locator(".atlas .chronology-date")).to_be_visible()
    page.keyboard.press("Escape")
    viewport = page.get_by_role("region", name=re.compile("Interactive map"))
    docked = viewport.bounding_box()
    page.keyboard.press("Control+Shift+4")
    quick = page.get_by_role("button", name="Map tools", exact=True)
    quick.click()
    expect(page.locator("#lf-quick-map")).to_be_visible()
    page.keyboard.press("Escape")
    expect(page.locator("#lf-quick-map")).to_be_hidden()
    focused = viewport.bounding_box()
    print("Atlas docked/focused", docked, focused)
    assert focused["width"] > docked["width"] and focused["height"] > docked["height"]
    assert focused["height"] >= 0.75 * page.viewport_size["height"]
    expect(page.locator(".lf-ruler")).to_be_in_viewport()
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        page.wait_for_timeout(250)  # Capture settled chrome after module entry.
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-atlas-focus.png")
    page.keyboard.press("Control+Shift+4")
    camera = page.locator(".atlas-svg")
    old = camera.get_attribute("viewBox")
    page.get_by_role("button", name="Zoom in", exact=True).click()
    assert camera.get_attribute("viewBox") != old
    before_pan = camera.get_attribute("viewBox")
    viewport.focus()
    page.keyboard.press("ArrowRight")
    assert camera.get_attribute("viewBox") != before_pan

    page.get_by_role("button", name="New marker", exact=True).click()
    form = page.locator(".atlas-sketch")
    form.get_by_label("Name", exact=True).fill("Harbor")
    form.get_by_label("Article slug", exact=True).fill("capital")
    opacity = form.get_by_label("Border opacity", exact=True)
    opacity.press("Home")
    for _ in range(12):
        opacity.press("ArrowRight")
    page.get_by_label("X", exact=True).fill("101")
    page.get_by_label("Y", exact=True).fill("202")
    page.get_by_role("button", name="Use point", exact=True).click()
    expect(page.locator(".atlas-sketch-point")).to_have_count(1)
    page.reload()
    page.get_by_role("button", name="Atlas", exact=True).click()
    page.get_by_label("Map", exact=True).select_option("a" * 32)
    expect(form.get_by_label("Name", exact=True)).to_have_value("Harbor")
    expect(page.locator(".atlas-sketch-point")).to_have_count(1)
    form.get_by_role("button", name="Apply feature", exact=True).click()
    expect(page.get_by_text("Feature edit stored in recovery.", exact=True)).to_be_visible()
    expect(page.locator("svg [data-feature]")).to_have_count(1)
    expect(page.get_by_role("button", name="Next", exact=True)).to_be_disabled()
    feature_path = page.locator("svg [data-feature] path")
    expect(feature_path).to_have_attribute("stroke-opacity", "0.6")
    feature_path.click()
    expect(page.get_by_role("heading", name="Harbor", exact=True)).to_be_visible()
    page.get_by_role("button", name="Undo", exact=True).click()
    expect(page.locator("svg [data-feature]")).to_have_count(0)
    page.get_by_role("button", name="Redo", exact=True).click()
    expect(page.locator("svg [data-feature]")).to_have_count(1)
    page.get_by_role("button", name="Save atlas", exact=True).click()
    expect(page.get_by_text("Atlas saved to disk.", exact=True)).to_be_visible()

    page.get_by_label("Search by name").fill("unknown")
    expect(page.get_by_text("0 matching features", exact=True)).to_be_visible()
    expect(page.locator("svg [data-feature]")).to_have_count(0)
    page.get_by_label("Search by name").fill("harb")
    expect(page.get_by_text("1 matching features", exact=True)).to_be_visible()
    page.get_by_role("button", name="Harbor", exact=True).click()
    page.get_by_role("button", name="Open linked article", exact=True).click()
    expect(page.get_by_label("Article slug", exact=True)).to_have_value("capital")
    expect(page.locator(".atlas-svg image")).to_have_count(0)
    # Exercise wiki navigation and draft-safe autocomplete after the Atlas jump.
    page.get_by_role("button", name="Split", exact=True).click()
    expect(page.locator(".preview a.resolved")).to_have_count(1)
    expect(page.locator(".preview a.unresolved")).to_have_count(1)
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        page.wait_for_timeout(250)  # Capture settled chrome after module entry.
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-wiki.png")
    expect(page.locator(".preview a.resolved")).to_have_attribute("title", re.compile("The harbor dock"))
    editor_body = page.get_by_label("Markdown", exact=True)
    page.wait_for_function("guard.active === 0 && guard.last === false")
    page.evaluate("guard.hold = true")
    editor_body.fill("Protected text")
    page.wait_for_function("typeof guard.release === 'function'")
    editor_body.evaluate("(e) => e.setSelectionRange(2,5)")
    page.keyboard.press("Control+k")
    expect(search).to_be_focused()
    expect(palette.get_by_role("button", name=re.compile("Open Atlas"))).to_be_disabled()
    page.keyboard.press("Escape")
    expect(editor_body).to_be_focused()
    assert editor_body.evaluate("e => [e.selectionStart,e.selectionEnd]") == [2,5]
    page.get_by_role("button", name="Focus", exact=True).click()
    expect(page.locator(".lf-article-inspector")).to_be_hidden()
    page.get_by_role("button", name="Inspector", exact=True).click()
    expect(page.locator(".lf-article-inspector")).to_be_visible()
    page.set_viewport_size({"width": 683, "height": 384})
    expect(page.locator(".lf-article-inspector")).to_be_hidden()
    expect(editor_body).to_have_value("Protected text")
    page.set_viewport_size({"width": 1280, "height": 920})
    expect(page.locator(".lf-article-inspector")).to_be_visible()
    page.get_by_role("button", name="Discard edits", exact=True).click()
    page.evaluate("guard.hold = false; guard.release()")
    page.wait_for_function("guard.active === 0 && guard.last === false")
    assert page.evaluate("guard.peak") == 1
    page.evaluate("guard.fail = true")
    editor_body.fill("Guard error")
    warning = page.locator(".status [role=alert]")
    expect(warning).to_be_visible()
    page.evaluate("guard.fail = false")
    page.get_by_role("button", name="Discard edits", exact=True).click()
    expect(warning).to_be_hidden()
    editor_body.fill("🐚 \\[[Doc")
    expect(page.locator(".wiki-suggestions")).to_have_count(0)
    editor_body.fill("🐚 [[Doc|the pier]]")
    editor_body.evaluate("(e) => e.setSelectionRange(e.value.indexOf('|'),e.value.indexOf('|'))")
    editor_body.dispatch_event("click")
    page.locator(".wiki-suggestions").get_by_role("button", name="Dock (dock)", exact=True).click()
    expect(editor_body).to_have_value("🐚 [[slug:dock|the pier]]")
    page.get_by_role("button", name="Discard edits", exact=True).click()
    editor_body.fill(editor_body.input_value() + "\n[[Doc")
    page.locator(".wiki-suggestions").get_by_role("button", name="Dock (dock)", exact=True).click()
    expect(editor_body).to_have_value(re.compile(r"\[\[slug:dock\|Dock\]\]"))
    page.get_by_role("button", name="Discard edits", exact=True).click()
    page.locator(".preview a.resolved").click()
    expect(page.get_by_label("Article slug", exact=True)).to_have_value("dock")
    expect(page.get_by_role("heading", name="Backlinks", exact=True)).to_be_visible()
    page.get_by_role("button", name="Back", exact=True).click()
    expect(page.get_by_label("Article slug", exact=True)).to_have_value("capital")
    page.get_by_role("button", name="Forward", exact=True).click()
    expect(page.get_by_label("Article slug", exact=True)).to_have_value("dock")
    page.get_by_role("button", name="Back", exact=True).click()
    page.locator(".preview a.unresolved").click()
    expect(page.get_by_label("Article slug", exact=True)).to_have_value("missing-place")
    expect(editor_body).to_have_value(re.compile("Missing Place"))
    page.get_by_role("button", name="Discard edits", exact=True).click()
    page.get_by_role("button", name="Back", exact=True).click()
    expect(page.get_by_label("Article slug", exact=True)).to_have_value("capital")
    # Structured metadata remains a draft and never leaks into the prose preview.
    page.locator(".metadata-panel summary").click()
    page.get_by_label("Assign tag", exact=True).fill("ports")
    page.locator(".metadata-suggestions").get_by_role("button", name="geography/ports", exact=True).click()
    expect(editor_body).to_have_value(re.compile("geography/ports"))
    page.get_by_label("Template", exact=True).select_option("Settlement")
    page.get_by_role("button", name="Apply missing properties", exact=True).click()
    expect(editor_body).to_have_value(re.compile("Population"))
    expect(page.locator(".preview")).not_to_contain_text("loreforge-metadata")
    page.get_by_role("button", name="Discard edits", exact=True).click()
    page.locator(".metadata-panel summary").click()
    page.get_by_role("button", name="Find on maps", exact=True).click()
    page.get_by_role("button", name="Synthetic world · Present · Harbor", exact=True).click()
    expect(page.get_by_role("heading", name="Harbor", exact=True)).to_be_visible()
    page.get_by_role("button", name="Measure distance", exact=True).click()
    page.get_by_label("X", exact=True).fill("0")
    page.get_by_label("Y", exact=True).fill("0")
    page.get_by_role("button", name="Use point", exact=True).click()
    page.get_by_label("X", exact=True).fill("3")
    page.get_by_label("Y", exact=True).fill("4")
    page.get_by_role("button", name="Use point", exact=True).click()
    expect(page.get_by_text("Distance ≈ 2.500 league", exact=True)).to_be_visible()
    page.get_by_role("button", name="Stop measuring").click()
    page.locator(".atlas-settings summary").click()
    page.get_by_label("Era name", exact=True).fill("Past")
    page.get_by_role("button", name="Copy to new era").click()
    expect(page.get_by_label("Era", exact=True)).to_have_value("past")
    page.get_by_label("Search by name").fill("")
    page.get_by_role("button", name="Fit map").click()
    page.get_by_role("button", name="New marker").click()
    expect(form.get_by_role("combobox", name="Layer", exact=True)).to_have_value("places")
    expect(page.locator(".atlas-handle")).to_have_count(1)
    page.get_by_label("Search by name").fill("missing")
    expect(page.locator(".atlas-handle")).to_have_count(0)
    # Compare the picked point with the SVG's actual inverse screen transform.
    camera.scroll_into_view_if_needed()
    def at_cursor():
        return camera.evaluate("""svg => {
            const r = svg.getBoundingClientRect();
            const x = Math.floor(r.left + r.width * .65), y = Math.floor(r.top + r.height * .45);
            const p = new DOMPoint(x,y).matrixTransform(svg.getScreenCTM().inverse());
            return [x,y,p.x,p.y];
        }""")
    x,y,wx,wy = at_cursor()
    page.mouse.click(x,y)
    assert abs(float(page.get_by_label("X",exact=True).input_value())-wx) < .001
    assert abs(float(page.get_by_label("Y",exact=True).input_value())-wy) < .001
    old = camera.get_attribute("viewBox")
    page.mouse.wheel(0,-120)
    expect(camera).not_to_have_attribute("viewBox", old)
    _,_,zx,zy = at_cursor()
    assert abs(zx-wx)<.001 and abs(zy-wy)<.001
    page.get_by_label("Search by name").fill("")
    page.get_by_label("X",exact=True).fill("701")
    page.get_by_label("Y",exact=True).fill("301")
    page.get_by_role("button", name="Use point").click()
    value = page.evaluate("""() => JSON.parse(localStorage.getItem(Object.keys(localStorage).find(k=>k.endsWith('/past'))))""")
    assert value["parts"][0]["outer"] == [{"kind":"new","value":[701,301]}]
    page.evaluate("""() => {Storage.prototype.setItem = () => { throw new Error('quota'); };}""")
    form.get_by_label("Name",exact=True).fill("Retain me")
    expect(page.get_by_role("alert")).to_be_visible()
    expect(page.get_by_label("Map",exact=True)).to_be_disabled()
    page.get_by_role("button", name="Workspace", exact=True).click()
    expect(page.get_by_role("button",name="Refresh disk")).to_be_disabled()
    page.keyboard.press("Escape")
    expect(page.get_by_role("button",name="Wiki",exact=True)).to_be_disabled()
    expect(page.get_by_role("button",name="Apply feature")).to_be_enabled()
    page.get_by_role("button",name="Discard sketch").click()
    expect(page.get_by_label("Map",exact=True)).to_be_enabled()
    assert not exceptions, exceptions
    print("Browser smoke passed: binary SVG tile, viewport navigation, sketch recovery, marker selection and links, undo/redo, search and planar distance.")

    if os.environ.get("LOREFORGE_ATLAS_SCALE"):
        dense = browser.new_page()
        dense.on("pageerror", lambda error: exceptions.append(error.stack or str(error)))
        data = r"""
        const era = fresh.map.eras[0];
        fresh.map.raster = {width:8192,height:6144};
        const style = {fill:"#397d9b",stroke:"#e2f2f8",opacity:.55,stroke_opacity:1,width:2,label:true,icon:"circle"};
        for (let i=0;i<3000;i++){
            era.vertices["v"+i] = [(73*i)%8192,(97*i)%6144];
            era.features["f"+i] = {name:"Port "+i,layer:"places",article:null,style,shape:{kind:"marker",coordinates:"v"+i}};
        }
        fresh.map.eras.push({...structuredClone(era),id:"past",name:"Past"});
        """
        dense.add_init_script(bridge.replace("let current =", data+"let current =").replace(
            'localStorage.getItem("mock-map")', 'null'))
        dense.goto(f"http://127.0.0.1:{server.server_port}")
        dense.get_by_role("button", name="Atlas", exact=True).click()
        dense.get_by_label("Map", exact=True).select_option("a"*32)
        expect(dense.locator("svg [data-feature]")).to_have_count(3000, timeout=20000)
        expect(dense.locator(".atlas-results button")).to_have_count(50)
        pan = """async node => {
            const frames = [];
            const frame = () => new Promise(resolve => requestAnimationFrame(resolve));
            await frame();
            for (let i=0;i<20;i++) {
                const start = performance.now();
                node.dispatchEvent(new KeyboardEvent("keydown", {key:i%2?"ArrowLeft":"ArrowRight", bubbles:true}));
                await frame();
                frames.push(performance.now()-start);
            }
            return frames;
        }"""
        times = dense.locator(".atlas-viewport").evaluate(pan)
        import statistics
        print(f"3,000 visible labels, 20 alternating key pans, median {statistics.median(times):.1f} ms, max {max(times):.1f} ms to next animation callback")
        dense.get_by_label("Map labels",exact=True).uncheck()
        expect(dense.locator(".atlas-feature-label").first).to_be_hidden()
        times = dense.locator(".atlas-viewport").evaluate(pan)
        print(f"Labels off, median {statistics.median(times):.1f} ms, max {max(times):.1f} ms")
        dense.get_by_label("Era",exact=True).select_option("past")
        for _ in range(12):
            dense.get_by_role("button", name="Zoom in", exact=True).click()
        assert 0 < dense.locator("svg [data-feature]").count() < 300
        assert dense.locator("svg image").count() < 100
        assert not exceptions, exceptions
