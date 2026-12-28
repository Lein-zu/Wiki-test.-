"""Drive the WASM editor against a disposable native Workspaces instance."""
import functools
import http.server
import json
import os
from pathlib import Path
import subprocess
import threading

from playwright.sync_api import expect, sync_playwright
from vector_acceptance import acceptance, preview_layout

root = Path(__file__).resolve().parents[1]
bridge = r"""
window.__TAURI__ = {core:{invoke:async (cmd,args)=>{
    if(cmd==="atlas_vector_sketch" && window.holdSketch) {
        window.holdSketch=false;
        await new Promise(resolve=>window.releaseSketch=resolve);
    }
    if(cmd==="atlas_vector_sketch" && window.interruptSketch) {
        window.interruptSketch=false;
        throw "Injected sketch failure";
    }
    switch(cmd) {
    case "workspace":return [{generation:1,path:"/test",is_default:true,is_git:false,git:null,git_note:null},null];
    case "metadata_index":return JSON.stringify({registry:{version:1,tags:{},templates:{}},expected:null,issue:null,articles:[],calendars:[]});
    case "list_articles":case "article_catalog":return [];
    case "editor_pending":return null;
    case "chronology_open":return {document:{version:1},token:"empty",dirty:false,conflict:false,can_undo:false,can_redo:false};
    default:
        const r=await window.native(cmd,args);
        if(r?.failure)throw r.failure;
        if(cmd==="atlas_vector" && args.request.action==="practice")window.practice=r;
        return r;
    }
}}};
"""
workload = r"""async () => {
 const v=structuredClone(window.practice);
 const d=JSON.parse(v.change.text),e=d.eras[0];
 d.extent={width:12000,height:8000};
 e.items={};e.groups={};e.vertices={};e.layers={base:{name:"Roads",visible:true,locked:false,children:[]}};
 e.styles.land.fill={kind:"none"};e.styles.land.label=false;
 for(let i=0;i<30000;i++){
    const id="road"+i;
    const knots=Array.from({length:10},(_,k)=>({p:[i%200*60+k*5,Math.floor(i/200)*50+k%3*5],incoming:null,outgoing:null}));
    e.items[id]={name:"Routes",locked:false,visible:true,opacity:1,style:"land",semantic:null,
        geometry:{kind:"path",contours:[{knots,closed:false}],rule:"evenodd"}};
    e.layers.base.children.push({kind:"item",id});
 }
 v.change.text=JSON.stringify(d);
 const original=window.__TAURI__.core.invoke;
 window.__TAURI__.core.invoke=async(c,a)=>c==="atlas_vector"?v:original(c,a);
 const canvas=document.querySelector(".vector-board");
 const frame=()=>new Promise(resolve=>requestAnimationFrame(resolve));
 let strokes=0;
 const stroke=CanvasRenderingContext2D.prototype.stroke;
 CanvasRenderingContext2D.prototype.stroke=function(...args){strokes++;return stroke.apply(this,args)};
 const start=performance.now();
 Array.from(document.querySelectorAll("button")).find(b=>b.textContent.startsWith("Practice")).click();
 while(strokes<30000 && performance.now()-start<30000)await frame();
 const load=performance.now()-start;
 if(strokes<30000) throw Error("Missing paths: "+strokes);
 const trace=async()=>{
   const times=[];
   for(let n=0;n<105;n++){
     const t=await frame();
     canvas.dispatchEvent(new KeyboardEvent("keydown",{key:n%2?"ArrowLeft":"ArrowRight",bubbles:true}));
     const elapsed=await frame()-t;
     if(n>=5)times.push(elapsed);
   }
   times.sort((a,b)=>a-b);
   return [times[49],times[94],times[98],times[99]];
 };
 const fit=await trace();
 for(let n=0;n<10;n++)canvas.dispatchEvent(new KeyboardEvent("keydown",{key:"+",bubbles:true}));
 const zoom=await trace();
 const rect=canvas.getBoundingClientRect();
 const pointer=(name,x)=>canvas.dispatchEvent(new PointerEvent(name,{bubbles:true,isPrimary:true,
    pointerId:617,clientX:rect.left+x,clientY:rect.top+150}));
 Array.from(document.querySelectorAll("button")).find(b=>b.textContent==="Rectangle").click();
 await frame();
 pointer("pointerdown",100);
 await frame();
 let previews=0;
 const outline=CanvasRenderingContext2D.prototype.strokeRect;
 CanvasRenderingContext2D.prototype.strokeRect=function(...args){
   if(this.canvas.classList.contains("vector-gesture"))previews++;
   return outline.apply(this,args);
 };
 const before=strokes;
 const drag=[];
 for(let i=0;i<105;i++){
    const t=await frame();
    pointer("pointermove",110+i);
    const dt=await frame()-t;
    if(i>=5)drag.push(dt);
 }
 pointer("pointercancel",215);
 drag.sort((a,b)=>a-b);
 return {load,fit,zoom,strokes,drag:[drag[49],drag[94],drag[98],drag[99]],
         strokeCallsDuringDrag:strokes-before,previews};
}"""


def bitmap_release(page):
    """LF06-022. Two distinct references, one completes after unmount."""
    page.evaluate("""() => {
        const original=window.__TAURI__.core.invoke;
        const view=structuredClone(window.practice), doc=JSON.parse(view.change.text);
        const era=doc.eras[0];
        era.items={};era.vertices={};era.groups={};
        era.layers={base:{name:"Tiles",visible:true,locked:false,children:[]}};
        era.roots=["base"];
        for(const id of ["now","late"]){
            era.items[id]={name:id,visible:true,locked:false,opacity:1,style:null,semantic:null,
                geometry:{kind:"raster",asset:id,size:{width:32,height:32},matrix:[1,0,0,1,20,20]}};
            era.layers.base.children.push({kind:"item",id});
        }
        view.change.text=JSON.stringify(doc);
        const delivered=new Set();
        const raster=document.createElement('canvas');
        raster.width=raster.height=32;
        raster.getContext('2d').fillRect(0,0,32,32);
        const bytes=Uint8Array.from(atob(raster.toDataURL('image/png').split(',')[1]),
                                    c=>c.charCodeAt(0));
        const decode=window.createImageBitmap.bind(window);
        window.closedTiles=0;
        window.__TAURI__.core.invoke=async(c,a)=>{
            if(c==="atlas_vector")return view;
            if(c==="atlas_tile"){
                if(a.asset==="late")await new Promise(resolve=>window.deliverTile=resolve);
                return bytes.slice().buffer;
            }
            return original(c,a);
        };
        window.createImageBitmap=async blob=>{
            const tile=await decode(blob);
            delivered.add(tile);
            window.createdTiles=delivered.size;
            return tile;
        };
        const close=ImageBitmap.prototype.close;
        ImageBitmap.prototype.close=function(){
            if(delivered.has(this))window.closedTiles++;
            return close.call(this);
        };
    }""")
    page.get_by_role("button", name="Practice · Canal districts", exact=True).click()
    page.wait_for_function("window.createdTiles===1 && !!window.deliverTile")
    page.get_by_label("Map", exact=True).select_option("")
    expect(page.locator(".vector-board")).to_have_count(0)
    page.wait_for_function("window.closedTiles===1")
    page.evaluate("window.deliverTile()")
    page.wait_for_function("window.createdTiles===2 && window.closedTiles===2")
    print("LF06-022 cached and late bitmap closed")


def exercise(page):
    errors = []
    page.on("pageerror", lambda err: (errors.append(str(err)), print(err.stack)))
    page.add_init_script(bridge)
    page.goto(f"http://127.0.0.1:{server.server_port}/")

    def button(label):
        return page.get_by_role("button", name=label, exact=True)

    button("Atlas").click()
    page.get_by_text("Vector maps", exact=True).click()
    button("Practice · Canal districts").click()
    button("Focus canvas").click()
    board = page.locator(".vector-board")
    board.click(position={"x": 150, "y": 240})
    expect(page.get_by_label("Name / text")).to_have_value("West")
    board.press("ArrowRight")
    expect(button("Wiki")).to_be_disabled()
    expect(page.locator("#app")).to_have_attribute("data-close-pending", "true")
    expect(page.get_by_label("Map", exact=True)).to_be_disabled()
    preview_layout(page)
    button("Cancel preview").click()
    expect(button("Wiki")).to_be_enabled()
    expect(page.locator("#app")).to_have_attribute("data-close-pending", "false")
    button("Insert").click()
    size = board.bounding_box()
    board.click(position={"x": size["width"] / 2, "y": size["height"] / 2})
    button("Apply preview").click()
    expect(button("Undo")).to_be_enabled()
    button("Nodes").click()
    size = board.bounding_box()
    x, y = size["x"] + size["width"]/2, size["y"] + size["height"]/2
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + 32, y + 8, steps=10)
    page.mouse.up()
    expect(page.locator(".vector-studio strong").filter(has_text="2 affected features")).to_be_visible()
    button("Apply preview").click()
    expect(button("Apply preview")).to_be_hidden()
    button("Undo").click()
    expect(button("Redo")).to_be_enabled()
    button("Undo").click()
    expect(button("Redo")).to_be_enabled()
    button("Rectangle").click()
    rect = board.bounding_box()
    page.mouse.move(rect["x"] + 140, rect["y"] + 210)
    page.mouse.down()
    page.mouse.move(rect["x"] + 230, rect["y"] + 310)
    page.mouse.up()
    page.get_by_label("Category", exact=True).fill("region")
    button("Make Atlas feature").click()
    button("Apply preview").click()
    expect(page.locator(".right output")).to_contain_text("region")
    button("Undo").click()
    expect(button("Make Atlas feature")).to_be_visible()
    button("Redo").click()
    expect(page.locator(".right output")).to_contain_text("region")
    button("Save Atlas").click()
    expect(page.locator(".vector-toolbar strong").first).to_have_text("Saved")
    button("Exit focus").click()
    # LF06-003/012. Fail before the native read, then before the first replace.
    page.evaluate("window.interruptSketch=true")
    button("New vector map").click()
    retry = button("Retry sketch protection")
    expect(retry).to_be_visible()
    expect(button("Pen")).to_be_disabled()
    expect(page.get_by_label("Map", exact=True)).to_be_disabled()
    retry.click()
    button("Polygon").click()
    box = board.bounding_box()
    w, h = box["width"], box["height"]
    cx, cy = w / 2, h / 2
    # LF06-002. A fitted 2048x1536 sheet has either side or top margins.
    assert abs(w - h * 4 / 3) > 12
    margin = {"x": 2, "y": cy} if w > h * 4 / 3 else {"x": cx, "y": 2}
    board.click(position=margin, modifiers=["Control"])
    expect(button("Finish")).to_be_hidden()
    page.evaluate("window.interruptSketch=true")
    board.click(position={"x": cx, "y": cy})
    expect(retry).to_be_visible()
    expect(button("Undo")).to_be_disabled()
    expect(page.get_by_label("Map", exact=True)).to_be_disabled()
    retry.click()
    expect(page.get_by_label("Map", exact=True)).to_be_enabled()
    # LF06-001. Cross the empty sketch boundary, redo, then branch.
    board.press("Control+z")
    expect(button("Finish")).to_be_hidden()
    board.press("Control+y")
    expect(button("Finish")).to_be_visible()
    board.click(position={"x": cx + 40, "y": cy})
    button("Back one point").click()
    expect(button("Redo")).to_be_enabled()
    board.press("Control+Shift+z")
    expect(button("Redo")).to_be_disabled()
    button("Undo").click()
    board.click(position={"x": cx - 30, "y": cy})
    expect(button("Redo")).to_be_disabled()
    button("Cancel sketch").click()
    # LF06-016. Losing capture must not create the unfinished rectangle.
    button("Rectangle").click()
    box = board.bounding_box()
    page.mouse.move(box["x"] + cx, box["y"] + cy)
    page.mouse.down()
    page.mouse.move(box["x"] + cx + 40, box["y"] + cy + 20)
    board.evaluate("el => el.blur()")
    page.mouse.up()
    expect(button("Undo")).to_be_disabled()
    expect(page.get_by_label("Map", exact=True)).to_be_enabled()
    print("LF06-001/002/003/012 sketch history, margins and retry passed")
    expect(page.get_by_label("Name / text")).to_have_value("Study")
    button("Pen").click()
    board.click(position={"x": 220, "y": 210})
    board.click(position={"x": 330, "y": 310})
    expect(page.get_by_text("Protecting sketch…", exact=True)).to_be_hidden()
    # Switch between two real native sessions. A temporary sketch survives.
    picker = page.get_by_label("Map", exact=True)
    blank = picker.input_value()
    practice = page.evaluate("window.practice.map")
    assert blank and blank != practice
    picker.select_option(practice)
    expect(page.get_by_label("Vector era")).to_have_value("present")
    expect(page.get_by_label("Drawing layer")).to_have_value("base")
    page.evaluate("window.holdSketch=true")
    picker.select_option(blank)
    page.wait_for_function("typeof window.releaseSketch==='function'")
    expect(button("Pen")).to_be_disabled()
    board.press("p")
    board.click(position={"x": 220, "y": 210})
    expect(button("Finish")).to_be_hidden()
    page.evaluate("window.releaseSketch()")
    button("Resume sketch").click()
    button("Finish").click()
    expect(button("Undo")).to_be_enabled()
    expect(button("Finish")).to_be_hidden()
    expect(button("Select")).to_have_attribute("aria-pressed","true")
    page.get_by_text("Paint and labels", exact=True).click()
    button("Toggle dash").click()
    button("Apply style").click()
    expect(button("Save Atlas")).to_be_enabled()
    page.get_by_text("Paint and labels", exact=True).click()
    page.get_by_text("Layers and groups", exact=True).click()
    button("Nest layer").click()
    expect(page.get_by_label("Drawing layer")).to_contain_text("Districts")
    page.get_by_text("Layers and groups", exact=True).click()
    button("Focus canvas").click()
    button("Bézier").click()
    rect = board.bounding_box()
    for x, y in [(240, 220), (430, 310)]:
        page.mouse.move(rect["x"] + x, rect["y"] + y)
        page.mouse.down()
        page.mouse.move(rect["x"] + x + 20, rect["y"] + y - 60)
        page.mouse.up()
    button("Finish").click()
    expect(button("Finish")).to_be_hidden()
    expect(page.get_by_label("Find object").locator("option")).to_have_count(3)
    button("Save Atlas").click()
    expect(page.locator(".vector-toolbar strong").first).to_have_text("Saved")
    button("Exit focus").click()
    if os.getenv("LOREFORGE_VECTOR_BENCH"):
        result = page.evaluate(workload)
        print("Chromium callback intervals in ms, p50 p95 p99 max", result)
        assert result["strokeCallsDuringDrag"] == 0 and result["previews"] >= 100, result
        cdp = page.context.browser.new_browser_cdp_session()
        processes = cdp.send("SystemInfo.getProcessInfo")["processInfo"]
        # Linux proportional set size avoids double counting shared mappings.
        for process in processes:
            report = Path(f"/proc/{process['id']}/smaps_rollup")
            try:
                pss = next(x for x in report.read_text().splitlines() if x.startswith("Pss:"))
            except (OSError, StopIteration):
                continue
            print(process["type"], pss, "CPU seconds", process["cpuTime"])
    bitmap_release(page)
    assert not errors, errors
    print("Atlas vector smoke passed")


if __name__ == "__main__":
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(
        http.server.SimpleHTTPRequestHandler, directory=root / "dist"))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with subprocess.Popen([root / "target/debug/examples/vector_bridge"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as transport:
        def request(cmd, args):
            print(json.dumps([cmd, args]), file=transport.stdin, flush=True)
            return json.loads(transport.stdout.readline())

        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=os.getenv("LOREFORGE_BROWSER_EXECUTABLE"),
                                         args=["--no-sandbox", "--disable-dev-shm-usage"])
            tab = browser.new_page(viewport={"width": 1120, "height": 760})
            tab.set_default_timeout(15000)
            tab.expose_function("native", request)
            try:
                focused = browser.new_page(viewport={"width": 1120, "height": 760})
                focused.set_default_timeout(15000)
                focused.expose_function("native", request)
                focused.add_init_script(bridge)
                focused.goto(f"http://127.0.0.1:{server.server_port}/")
                try:
                    evidence = root.parent / "evidence"
                    evidence.mkdir(exist_ok=True)
                    acceptance(focused, evidence=evidence, resize=True)
                except Exception:
                    print(focused.locator("body").inner_text()[-2000:])
                    focused.screenshot(path=root.parent / "evidence" / "vector-acceptance-failure.png")
                    raise
                finally:
                    focused.close()
                exercise(tab)
            except Exception:
                print(tab.locator("body").inner_text()[-1400:])
                raise
            finally:
                browser.close()
                server.shutdown()
