"""Drive the WASM editor against a disposable native Workspaces instance."""
import functools
import http.server
import json
import os
from pathlib import Path
import subprocess
import threading

from playwright.sync_api import expect, sync_playwright

root = Path(__file__).resolve().parents[1]
bridge = r"""
window.__TAURI__ = {core:{invoke:async (cmd,args)=>{
    switch(cmd) {
    case "workspace":return [{generation:1,path:"/test",is_default:true,is_git:false,git:null,git_note:null},null];
    case "metadata_index":return JSON.stringify({registry:{version:1,tags:{},templates:{}},expected:null,issue:null,articles:[],calendars:[]});
    case "list_articles":case "article_catalog":return [];
    case "set_native_mica": return {active:false,message:"Synthetic opaque fallback"};
    case "editor_pending":return null;
    case "chronology_open":return {document:{version:1},token:"empty",dirty:false,conflict:false,can_undo:false,can_redo:false};
    default:
        const r=await window.native(cmd,args);
        if(r.failure)throw r.failure;
        if(cmd==="atlas_vector" && args.request.action==="practice")window.practice=r;
        return r;
    }
}}};
"""
workload = r"""async () => {
 const v=structuredClone(window.practice);
 const d=JSON.parse(v.change.text),e=d.eras[0];
 d.extent={width:12000,height:8000};
 e.items={};e.groups={};e.vertices={};e.layers={};
 e.roots=Array.from({length:12},(_,i)=>"layer"+i);
 for(const key of e.roots)e.layers[key]={name:key,visible:true,locked:false,children:[]};
 e.styles.land.fill={kind:"none"};e.styles.land.label=false;
 for(let i=0;i<30000;i++){
    const id="road"+i;
    const knots=Array.from({length:10},(_,k)=>({p:[i%200*60+k*5,Math.floor(i/200)*50+k%3*5],incoming:null,outgoing:null}));
    e.items[id]={name:"Routes",locked:false,visible:true,opacity:1,style:"land",semantic:null,
        geometry:{kind:"path",contours:[{knots,closed:false}],rule:"evenodd"}};
    e.layers[e.roots[i%12]].children.push({kind:"item",id});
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


def editor_regressions(page):
    """Exercise the visible tools and compare accepted native documents byte for byte."""
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.add_init_script(bridge)
    page.goto(f"http://127.0.0.1:{server.server_port}/")

    def button(name):
        return page.get_by_role("button", name=name, exact=True)

    def settle():
        expect(button("Select")).to_be_enabled()
        expect(page.get_by_text("Protecting sketch…", exact=True)).to_be_hidden()

    def draw(x, y, u, v):
        box = board.bounding_box()
        page.mouse.move(box["x"] + x, box["y"] + y)
        page.mouse.down()
        page.mouse.move(box["x"] + u, box["y"] + v, steps=8)
        page.mouse.up()

    def check_step(action, expected):
        button(action).click()
        settle()
        assert accepted[0] == expected, action

    def items():
        return json.loads(accepted[0])["eras"][0]["items"]

    def knots():
        return next(iter(items().values()))["geometry"]["contours"][0]["knots"]

    button("Skip onboarding").click()
    button("Vector").click()
    expect(button("New vector map")).to_be_enabled()
    expect(button("Vector")).to_have_attribute("aria-pressed", "true")
    expect(button("Atlas")).to_have_attribute("aria-pressed", "false")
    expect(page.locator(".atlas-empty")).to_be_visible()
    expect(page.locator(".vector-board")).to_have_count(0)
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        page.wait_for_timeout(250)
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-vector-empty.png")
    before = len(calls)
    button("Vector").click()
    assert page.evaluate("""async () => {
        let count = 0;
        const root = document.querySelector('section.atlas');
        const empty = root.querySelector('.atlas-empty');
        const observer = new MutationObserver(ms => count += ms.length);
        observer.observe(root,{subtree:true,childList:true,attributes:true,characterData:true});
        const top = empty.getBoundingClientRect().top;
        for(let i=0;i<30;i++) {
            await new Promise(requestAnimationFrame);
            if (!empty.isConnected || empty.getBoundingClientRect().top !== top) return false;
        }
        observer.disconnect();
        return count === 0;
    }""")
    assert "atlas_maps" not in calls[before:]
    page.get_by_label("Width", exact=True).fill("500")
    page.get_by_label("Height", exact=True).fill("500")
    button("New vector map").click()
    board = page.locator(".vector-board")
    expect(board).to_be_visible()
    button("Focus canvas").click()
    settle()
    button("Hide drawing tools").click()
    expect(page.locator("#lf-drawing")).to_be_hidden()
    button("Quick drawing tools").click()
    quick = page.locator("#lf-quick-draw")
    expect(quick).to_be_visible()
    quick.get_by_role("button", name="Nodes", exact=True).click()
    expect(quick.get_by_role("button", name="Nodes", exact=True)).to_have_attribute("aria-pressed", "true")
    page.keyboard.press("Escape")
    expect(quick).to_be_hidden()
    button("Drawing tools").click()
    button("Select").click()
    settle()
    blank = accepted[0]
    picker = page.get_by_label("Map", exact=True)
    map_id = picker.input_value()
    box = board.bounding_box()
    w, h = box["width"], box["height"]
    assert w > h
    cx, cy = w / 2, h / 2
    button("Pen").click()
    board.click(position={"x": 5, "y": cy})
    expect(button("Undo")).to_be_disabled()
    expect(button("Finish")).to_be_hidden()
    board.click(position={"x": cx - 60, "y": cy})
    expect(button("Undo")).to_be_enabled()
    board.press("Control+z")
    expect(button("Finish")).to_be_hidden()
    button("Redo").click()
    board.click(position={"x": cx, "y": cy + 30})
    button("Back one point").click()
    page.keyboard.press("Control+Shift+z")
    expect(button("Redo")).to_be_disabled()
    button("Undo").click()
    board.click(position={"x": cx + 60, "y": cy})
    expect(button("Redo")).to_be_disabled()
    assert accepted[0] == blank
    button("Finish").click()
    settle()
    expect(button("Select")).to_have_attribute("aria-pressed", "true")
    assert len(knots()) == 2
    line = accepted[0]
    for _ in range(3):
        check_step("Undo", blank)
        check_step("Redo", line)
    check_step("Undo", blank)

    # A captured tangent and its reflected incoming handle stay in bounds.
    button("Bézier").click()
    draw(cx - 60, cy, cx + 15, cy - 50)
    settle()
    draw(cx + 60, cy, w + 10, cy + 20)
    settle()
    board.press("Control+z")
    board.press("Control+y")
    button("Finish").click()
    settle()
    assert len(knots()) == 2 and knots()[1]["incoming"] is not None
    for knot in knots():
        for point in knot.values():
            assert point is None or all(0 <= n <= 500 for n in point)
    check_step("Undo", blank)

    # Outside release must stop at the map edge even beyond the captured element.
    button("Rectangle").click()
    draw(cx - 60, cy - 40, w + 15, cy + 60)
    settle()
    assert max(k["p"][0] for k in knots()) == 500
    assert not board.evaluate("""el => [el, el.nextElementSibling].some(canvas => {
        const ctx = canvas.getContext('2d');
        return ctx.getImageData(canvas.width-3, canvas.height/2,1,1).data[3] !== 0;
    })""")
    check_step("Undo", blank)
    button("Rectangle").click()
    draw(cx - 80, cy - 60, cx + 80, cy + 60)
    settle()
    shape = accepted[0]
    shape_id = next(iter(items()))
    button("Save Atlas").click()
    settle()
    button("Exit focus").click()
    picker.select_option("")
    expect(page.locator(".atlas-empty")).to_be_visible()
    picker.select_option(map_id)
    button("Focus canvas").click()
    settle()
    assert accepted[0] == shape
    # The previous open stroke left this closed outline unfilled.
    assert next(iter(json.loads(shape)["eras"][0]["styles"].values()))["fill"]["kind"] == "none"
    button("Vector inspector").click()
    expect(page.get_by_label("Find object")).to_be_hidden()
    button("Vector inspector").click()
    expect(page.get_by_label("Find object")).to_be_visible()
    board.click(position={"x": cx, "y": cy})
    expect(page.get_by_label("Find object")).to_have_value(shape_id)
    draw(cx, cy, w + 20, cy)
    button("Apply preview").click()
    settle()
    assert abs(max(k["p"][0] for k in knots()) - 500) < 1e-6
    check_step("Undo", shape)
    button("Nodes").click()
    draw(cx - 80, cy - 60, -3, cy)
    settle()
    assert knots()[0]["p"][0] == 0
    check_step("Undo", shape)
    button("Insert").click()
    board.click(position={"x": cx, "y": cy - 60})
    settle()
    assert len(knots()) == 5
    inserted = accepted[0]
    button("Nodes").click()
    draw(cx, cy - 60, cx, cy - 90)
    settle()
    moved = accepted[0]
    assert moved != inserted and len(knots()) == 5
    check_step("Undo", inserted)
    check_step("Redo", moved)
    button("Erase node").click()
    board.click(position={"x": cx, "y": cy - 90})
    settle()
    assert accepted[0] == shape
    button("Select").click()
    draw(cx, cy, cx + 30, cy + 10)
    button("Cancel preview").click()
    assert accepted[0] == shape
    draw(cx, cy, cx + 30, cy + 10)
    button("Apply preview").click()
    settle()
    translated = accepted[0]
    assert translated != shape
    check_step("Undo", shape)
    check_step("Redo", translated)
    page.get_by_text("Transform and combine", exact=True).click()
    page.get_by_label("Scale X", exact=True).fill("50")
    button("Transform about first").click()
    settle()
    expect(button("Apply preview")).to_be_hidden()
    assert accepted[0] == translated
    page.get_by_label("Scale X", exact=True).fill("0.5")
    page.get_by_label("Degrees", exact=True).fill("90")
    button("Transform about first").click()
    button("Apply preview").click()
    settle()
    rotated = accepted[0]
    a, b = [k["p"] for k in knots()[:2]]
    assert abs(a[0] - b[0]) < 1e-6 and abs(a[1] - b[1]) > 1
    check_step("Undo", translated)
    check_step("Redo", rotated)
    button("Delete").click()
    button("Apply preview").click()
    settle()
    deleted = accepted[0]
    assert not items()
    check_step("Undo", rotated)
    check_step("Redo", deleted)
    check_step("Undo", rotated)

    # A second layer and a second overlapping path exercise painter ordering.
    page.get_by_text("Layers and groups", exact=True).click()
    button("Add layer").click()
    settle()
    layer = page.get_by_label("Drawing layer")
    layer.select_option(label="Districts")
    button("Rectangle").click()
    draw(cx - 40, cy - 30, cx + 75, cy + 40)
    settle()
    assert len(items()) == 2
    top = next(key for key in items() if key != shape_id)
    board.click(position={"x": cx + 30, "y": cy + 10})
    expect(page.get_by_label("Find object")).to_have_value(top)
    board.click(position={"x": cx + 30, "y": cy + 10}, modifiers=["Alt"])
    expect(page.get_by_label("Find object")).to_have_value(shape_id)
    # Cancelling a pending pointer must not consume a native history slot.
    button("Rectangle").click()
    previous = accepted[0]
    page.mouse.move(box["x"] + cx, box["y"] + cy)
    board.evaluate("el => el.addEventListener('pointerdown', e => el.testPointer = e.pointerId, {once:true})")
    page.mouse.down()
    page.mouse.move(box["x"] + cx + 60, box["y"] + cy + 50)
    board.evaluate("el => el.releasePointerCapture(el.testPointer)")
    page.mouse.move(box["x"] + cx + 80, box["y"] + cy + 50)
    page.mouse.up()
    settle()
    assert accepted[0] == previous
    button("Zoom in").click()
    button("Pan").click()
    draw(cx, cy, cx + 50, cy)
    button("Pencil").click()
    previous = accepted[0]
    draw(cx, cy, w + 15, cy + 70)
    settle()
    assert len(items()) == 3
    pencil = next(obj for key, obj in items().items() if key not in (top, shape_id))
    assert all(0 <= n <= 500 for k in pencil["geometry"]["contours"][0]["knots"] for n in k["p"])
    check_step("Undo", previous)
    button("Pencil").click()
    page.mouse.move(box["x"] + cx, box["y"] + cy)
    page.mouse.down()
    page.mouse.move(box["x"] + cx + 40, box["y"] + cy + 40)
    board.press("Escape")
    page.mouse.up()
    expect(button("Finish")).to_be_hidden()
    assert accepted[0] == previous
    assert not errors, errors
    print("Empty state, sketch, bounds, selection and transaction regressions passed")


def exercise(page):
    errors = []
    page.on("pageerror", lambda err: (errors.append(str(err)), print(err.stack)))
    page.add_init_script(bridge)
    page.goto(f"http://127.0.0.1:{server.server_port}/")

    def button(label):
        return page.get_by_role("button", name=label, exact=True)

    button("Skip onboarding").click()
    button("Atlas").click()
    page.get_by_text("Vector maps", exact=True).click()
    button("Practice · Canal districts").click()
    if os.environ.get("LOREFORGE_SCREENSHOTS"):
        expect(page.locator(".vector-board")).to_be_visible()
        page.wait_for_timeout(250)  # Capture settled chrome after module entry.
        page.screenshot(path=Path(os.environ["LOREFORGE_SCREENSHOTS"]) / "wasm-vector.png")
    button("Focus canvas").click()
    board = page.locator(".vector-board")
    board.click(position={"x": 150, "y": 240})
    expect(page.get_by_label("Name / text")).to_have_value("West")
    board.press("ArrowRight")
    expect(button("Apply preview")).to_be_enabled()
    expect(page.get_by_label("Map", exact=True)).to_be_disabled()
    expect(button("Wiki")).to_be_disabled()
    page.keyboard.press("Control+k")
    expect(page.locator(".lf-palette-results button").filter(has_text="Open Timeline")).to_be_disabled()
    page.keyboard.press("Escape")
    expect(board).to_be_focused()
    button("Cancel preview").click()
    expect(page.get_by_label("Map", exact=True)).to_be_enabled()
    button("Insert").click()
    size = board.bounding_box()
    board.click(position={"x": size["width"] / 2, "y": size["height"] / 2})
    button("Apply preview").click()
    expect(button("Undo")).to_be_enabled()
    button("Nodes").click()
    board.press("Control+v")
    expect(button("Nodes")).to_have_attribute("aria-pressed", "true")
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
    expect(page.locator(".vector-main output")).to_contain_text("region")
    button("Undo").click()
    expect(button("Make Atlas feature")).to_be_visible()
    button("Redo").click()
    expect(page.locator(".vector-main output")).to_contain_text("region")
    button("Save Atlas").click()
    expect(page.locator(".vector-studio strong").first).to_have_text("Saved")
    button("Exit focus").click()
    button("New vector map").click()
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
    picker.select_option(blank)
    button("Resume sketch").click()
    button("Finish").click()
    expect(button("Undo")).to_be_enabled()
    expect(button("Finish")).to_be_hidden()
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
    expect(page.locator(".vector-studio strong").first).to_have_text("Saved")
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
    assert not errors, errors
    print("Atlas vector smoke passed")


if __name__ == "__main__":
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(
        http.server.SimpleHTTPRequestHandler, directory=root / "dist"))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with subprocess.Popen([root / "target/debug/examples/vector_bridge"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as transport:
        calls = []
        accepted = [b""]

        def request(cmd, args):
            calls.append(cmd)
            print(json.dumps([cmd, args]), file=transport.stdin, flush=True)
            reply = json.loads(transport.stdout.readline())
            # Reconstruct only accepted native bytes. Preview receipts are private.
            if cmd == "atlas_vector" and "failure" not in reply:
                action = args["request"]["action"]
                if action in ("new", "open", "practice"):
                    accepted[0] = b""
                if action != "plan":
                    change = reply["change"]
                    start = change["start"]
                    end = start + change["removed"]
                    accepted[0] = accepted[0][:start] + change["text"].encode() + accepted[0][end:]
            return reply

        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=os.getenv("LOREFORGE_BROWSER_EXECUTABLE"),
                                         args=["--no-sandbox", "--disable-dev-shm-usage"])
            tab = browser.new_page(viewport={"width": 1120, "height": 760})
            tab.set_default_timeout(15000)
            tab.expose_function("native", request)
            try:
                editor_regressions(tab)
                tab.close()
                tab = browser.new_page(viewport={"width": 1120, "height": 760})
                tab.set_default_timeout(15000)
                tab.expose_function("native", request)
                exercise(tab)
            except Exception:
                print(tab.locator("body").inner_text()[-1400:])
                raise
            finally:
                browser.close()
                server.shutdown()
