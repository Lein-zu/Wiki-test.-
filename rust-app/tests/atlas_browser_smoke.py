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
let article = "# Capital\n\n<!-- loreforge-id: " + stable + " -->\n";
const save = () => {localStorage.setItem("mock-map",JSON.stringify(current)); return structuredClone(current);};
window.__ATLAS_CALLS = [];
window.__TAURI__ = { core: { invoke: async (cmd, args) => {
    window.__ATLAS_CALLS.push([cmd,args]);
    switch(cmd) {
      case "editor_pending": return null;
      case "workspace": return [{generation:1,path:"/synthetic/atlas",is_default:true,is_git:false,git:null,git_note:null},null];
      case "list_articles": return ["capital"];
      case "backlinks": return [];
      case "open_article": return {id:"capital",body:article};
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
    browser = chromium.new_context(viewport={"width": 1280, "height": 920})
    page = browser.new_page()
    exceptions = []
    page.on("pageerror", lambda error: exceptions.append(str(error)))
    page.add_init_script(bridge)
    page.goto(f"http://127.0.0.1:{server.server_port}")
    page.get_by_role("button", name="Atlas", exact=True).click()
    page.get_by_label("Map", exact=True).select_option("a" * 32)
    expect(page.locator("svg image").first).to_have_attribute("href", re.compile(r"^blob:"))
    assert page.locator("svg image").first.evaluate("(e) => e.namespaceURI") == "http://www.w3.org/2000/svg"
    viewport = page.get_by_role("region", name=re.compile("Interactive map"))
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
    assert not exceptions, exceptions
    print("Browser smoke passed: binary SVG tile, viewport navigation, sketch recovery, marker selection and links, undo/redo, search and planar distance.")
