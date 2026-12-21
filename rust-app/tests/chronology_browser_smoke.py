"""Exercise the release timeline and historical atlas through a synthetic Tauri bridge."""

import functools
import http.server
import os
import re
import threading
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

site = Path(__file__).resolve().parents[1] / "dist"
server = http.server.ThreadingHTTPServer(
    ("127.0.0.1", 0), functools.partial(http.server.SimpleHTTPRequestHandler, directory=site)
)
threading.Thread(target=server.serve_forever, daemon=True).start()

bridge = r"""
const mapId = "a".repeat(32), stable = "b".repeat(32);
const ref = tick => ({kind:"moment", moment:{axis:"world",tick:String(tick)}});
const event = (id, title, tick, extra = {}) => ({
    id, title, axis:"world", track:"Foundations",
    occurrence:{kind:"instant",at:{kind:"exact",date:ref(tick)}}, ...extra
});
const doc = {
    version:1,
    calendars:[{id:"coast",name:"Coastal",axis:"world",year_zero:false,rules:[{
        id:"original",anchor:"0",anchor_year:0,anchor_day:1,ticks_per_day:60,
        patterns:[[{name:"Tides",kind:"month",days:90,advances_week:true}]],cycle:[0]
    }]}],
    events:[
        event("harbor-founding","Harbor founded",30,{articles:[stable],atlas:[{kind:"feature",map:mapId,era:"present",feature:"harbor"}]}),
        event("old-dock","Old dock reported",28,{occurrence:{kind:"instant", at:{kind:"approximate", earliest:ref(25),latest:ref(29),label:"After the flood"}}}),
        event("unplaced","An undated charter",0,{occurrence:{kind:"instant",at:{kind:"unknown"}}}),
        ...Array.from({length: 10000}, (_,i) => event("sim-"+i,"Simultaneous "+i,31,{track:"Simultaneous"}))
    ],
    geography:[{id:"harbor-date",target:{kind:"feature",map:mapId,era:"present",feature:"harbor"},
        axis:"world",from:ref(30),until:ref(40),name:"Harbor charter",owner:"Port authority",events:["harbor-founding"]},
        {id:"harbor-next",target:{kind:"feature",map:mapId,era:"present",feature:"harbor"},
        axis:"world",from:ref(40),until:null,name:"Treaty",owner:"Guild",events:[]},
        {id:"ports",target:{kind:"layer",map:mapId,era:"present",layer:"places"},
        axis:"world",from:null,until:ref(50),name:"Harbor layer",events:[]}]
};
const map = {
    version:1,id:mapId,asset:mapId,title:"Synthetic chronology coast",
    raster:{width:1025,height:513},unit:"league",units_per_pixel:1,
    eras:[{id:"present",name:"Present",layers:[{id:"places",name:"Places",visible:true}],
        vertices:{p:[450,250]},features:{harbor:{name:"Harbor",layer:"places",article:stable,
            style:{stroke:"#81a6e1",fill:"#a584cf",width:2,label:true,icon:"circle",stroke_opacity:1,opacity:1},
            shape:{kind:"marker",coordinates:"p"}}},next_id:1}],next_era:1
};
const image = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+ZrxsAAAAASUVORK5CYII=";
let saved = {document:doc,token:"initial",dirty:false,conflict:false,can_undo:false,can_redo:false};
let previous;
window.chronologyCalls = [];
window.__TAURI__ = {core:{invoke:async (cmd,args) => {
    window.chronologyCalls.push([cmd,args]);
    switch(cmd){
      case "set_native_mica": return {active:false,message:"Synthetic opaque fallback"};
    case "editor_pending": return null;
      case "workspace": return [{generation:1,path:"/synthetic/chronology",is_default:true,is_git:false,git:null},null];
      case "list_articles": return ["harbor"];
      case "metadata_index": return JSON.stringify({registry:{version:1,tags:{},templates:{}},expected:null,issue:null,articles:[],calendars:[]});
      case "article_catalog": return [{id:"harbor",title:"Harbor",aliases:[],stable,excerpt:"Harbor"}];
      case "open_article": return {id:"harbor",body:"# Harbor\n\n<!-- loreforge-id: "+stable+" -->\n"};
      case "backlinks": case "atlas_links": return [];
      case "atlas_article_slug": return "harbor";
      case "atlas_maps": return [{id:mapId,title:map.title,recovery:false,saved:true}];
      case "atlas_open": return {map, token:"map",dirty:false,conflict:false,can_undo:false,can_redo:false};
      case "atlas_tile": return Uint8Array.from(atob(image), t => t.charCodeAt(0)).buffer;
      case "chronology_open": return structuredClone(saved);
      case "chronology_edit": {
        if(args.expected !== saved.token) throw new Error("Unexpected chronology token");
        if(args.edit.kind !== "event") throw new Error("Unexpected edit kind");
        previous = structuredClone(saved);
        const item = {...args.edit.event,id:"new-generated"};
        saved.document.events.push(item);
        saved = {...saved,dirty:true,can_undo:true,token:"edited"};
        return structuredClone(saved);
      }
      case "chronology_action": {
        if(args.expected !== saved.token) throw new Error("Unexpected chronology token");
        if(args.action === "undo") saved = {...previous,can_redo:true,token:"undone"};
        else if(args.action === "save") saved = {...saved,dirty:false,token:"saved"};
        else throw new Error("Unexpected action");
        return structuredClone(saved);
      }
      default: throw new Error("Unexpected IPC "+cmd);
    }
}}};
"""

with sync_playwright() as playwright:
    chromium = playwright.chromium.launch(
        headless=True, executable_path=os.environ.get("LOREFORGE_BROWSER_EXECUTABLE"),
        args=["--no-sandbox", "--disable-dev-shm-usage"],
    )
    page = chromium.new_page(viewport={"width": 1280, "height": 920})
    exceptions = []
    page.on("pageerror", lambda error: exceptions.append(error.stack or str(error)))
    page.add_init_script(bridge)
    page.goto(f"http://127.0.0.1:{server.server_port}")
    page.get_by_role("button", name="Timeline", exact=True).click()
    timeline = page.get_by_role("region", name="Chronology", exact=True)
    expect(timeline.locator(".timeline-event")).to_have_count(80)
    uncertain = timeline.locator(".timeline-event.uncertain")
    expect(uncertain).to_have_count(1)
    expect(uncertain).to_have_css("border-top-style", "dashed")
    expect(uncertain).to_have_css("background-image", re.compile("repeating-linear-gradient"))
    expect(timeline.locator(".timeline-event.instant").first).to_have_css("min-height", "0px")
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        page.wait_for_timeout(250)  # Capture settled chrome after module entry.
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-chronology.png")
    samples = timeline.locator(".timeline-chart").evaluate("""async el => {
        const samples = [];
        for(let i=0; i<20; i++) {
            const start = performance.now();
            el.dispatchEvent(new KeyboardEvent('keydown', {key:i%2 ? 'ArrowLeft' : 'ArrowRight',bubbles:true}));
            await new Promise(requestAnimationFrame);
            samples.push(performance.now() - start);
        }
        return samples.sort((a,b)=>a-b);
    }""")
    print("10003 events, 20 pans, median / p95 ms", (samples[9]+samples[10])/2, samples[18])
    timeline.get_by_role("button", name="Old dock reported", exact=True).click()
    expect(timeline.get_by_text(re.compile("Approximate .*After the flood"))).to_be_visible()
    expect(timeline.get_by_role("button", name="Inspect event date")).to_have_count(0)
    timeline.get_by_text("Tracks", exact=True).click()
    timeline.get_by_role("checkbox", name="Simultaneous", exact=True).uncheck()
    expect(timeline.locator(".timeline-event")).to_have_count(2)
    timeline.get_by_role("checkbox", name="Simultaneous", exact=True).check()
    timeline.get_by_text("Tracks", exact=True).click()
    timeline.get_by_role("button", name="Zoom in", exact=True).click()
    expect(timeline.get_by_label("From tick", exact=True)).to_have_value("-400")
    track = timeline.get_by_role("region", name=re.compile("^Timeline. Drag"))
    track.focus()
    page.keyboard.press("ArrowRight")
    expect(timeline.get_by_label("From tick", exact=True)).to_have_value("-134")
    timeline.get_by_role("button", name="More events").click()
    expect(timeline.locator(".timeline-event")).to_have_count(80)
    timeline.get_by_label("Search events").fill("Harbor founded")
    expect(timeline.locator(".timeline-event")).to_have_count(1)
    timeline.get_by_role("button", name="Harbor founded", exact=True).click()
    timeline.get_by_role("button", name=re.compile("Open article")).click()
    page.get_by_role("button", name="Read", exact=True).click()
    expect(page.get_by_role("heading", name="Harbor", exact=True)).to_be_visible()
    page.get_by_role("button", name="Harbor founded", exact=True).click()
    expect(timeline.get_by_role("heading", name="Harbor founded", exact=True)).to_be_visible()
    timeline.get_by_role("button", name="Inspect event date").click()
    timeline.get_by_role("button", name=re.compile("Open atlas")).click()
    atlas = page.get_by_role("region", name="Atlas", exact=True)
    expect(atlas.locator("svg [data-feature]")).to_have_count(1)
    expect(atlas.get_by_text("Port authority")).to_be_visible()
    atlas.get_by_label("Historical tick").fill("40")
    atlas.get_by_role("button", name="Inspect date", exact=True).click()
    expect(atlas.get_by_text("Guild", exact=True)).to_be_visible()
    expect(atlas.get_by_text("Port authority")).to_have_count(0)
    atlas.get_by_label("Historical tick").fill("50")
    atlas.get_by_role("button", name="Inspect date", exact=True).click()
    expect(atlas.locator("svg [data-feature]")).to_have_count(0)
    expect(atlas.get_by_text("Guild", exact=True)).to_have_count(0)
    expect(atlas.get_by_role("heading", name="Harbor", exact=True)).to_have_count(0)
    atlas.get_by_label("Historical tick").fill("29")
    atlas.get_by_role("button", name="Inspect date", exact=True).click()
    expect(atlas.locator("svg [data-feature]")).to_have_count(0)
    atlas.get_by_role("button", name="Clear date").click()
    expect(atlas.locator("svg [data-feature]")).to_have_count(1)

    page.get_by_role("button", name="Timeline", exact=True).click()
    timeline.get_by_label("Search events").fill("")
    timeline.get_by_label("Timeline view", exact=True).select_option("undated")
    expect(timeline.get_by_role("button", name="An undated charter")).to_be_visible()
    timeline.get_by_label("Timeline view", exact=True).select_option("table")
    expect(timeline.locator("tbody tr")).to_have_count(80)
    timeline.get_by_text("Date conversion, elapsed time and age", exact=True).click()
    calendar = timeline.locator("details").filter(has=page.get_by_text("Date conversion, elapsed time and age", exact=True))
    calendar.get_by_label("Date", exact=True).fill("coast/original/1/1/1")
    calendar.get_by_label("Second date (optional)", exact=True).fill("world@61")
    calendar.get_by_label("Convert to calendar ID (optional)", exact=True).fill("coast")
    calendar.get_by_role("button", name="Calculate", exact=True).click()
    expect(calendar.locator("output")).to_contain_text("60 elapsed ticks")
    expect(calendar.locator("output")).to_contain_text("0 completed years")
    calendar.locator("summary").click()
    expect(calendar.get_by_label("Date", exact=True)).to_be_hidden()
    calendar.locator("summary").click()
    expect(calendar.get_by_label("Date", exact=True)).to_have_value("coast/original/1/1/1")
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        calendar.scroll_into_view_if_needed()
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-calendar.png")
    calendar.get_by_label("Date", exact=True).fill("world@-100")
    expect(calendar.get_by_role("button", name="Inspect result date")).to_be_disabled()

    timeline.get_by_role("button", name="New event", exact=True).click()
    timeline.get_by_label("Title", exact=True).fill("Far reopening")
    timeline.get_by_label("Date or start").fill("world@900719925474099312345")
    timeline.get_by_role("button", name="Apply record").click()
    expect(timeline.get_by_text("Recovery saved locally")).to_be_visible()
    assert page.evaluate("""() => chronologyCalls.find(call => call[0] === 'chronology_edit')[1]
        .edit.event.occurrence.at.date.moment.tick""") == "900719925474099312345"
    timeline.get_by_role("button", name="Save chronology", exact=True).click()
    expect(timeline.get_by_text("Recovery saved locally")).not_to_be_visible()
    timeline.get_by_role("button", name="Undo", exact=True).click()
    expect(timeline.get_by_role("button", name="Redo", exact=True)).to_be_enabled()
    assert not exceptions, exceptions
    print("Chronology smoke passed: bounded timeline, article links, atlas validity, unplaced events, exact ticks and undo.")
    chromium.close()

server.shutdown()
