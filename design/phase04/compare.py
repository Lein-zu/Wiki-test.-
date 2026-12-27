"""Capture matched viewport comparisons of production WASM and approved HTML.
The isolated bridge translates approved reference records into the real service
contracts; vector geometry is created through a disposable native workspace.
"""
import ast
import acceptance
import stabilization
import base64
import io
import math
import functools
import http.server
import json
import threading
import subprocess
from pathlib import Path
from PIL import Image, ImageChops
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[2]
out = root / "evidence"
out.mkdir(exist_ok=True)
def bridge(name):
    source = ast.parse((root / "rust-app/tests" / name).read_text())
    return next(ast.literal_eval(n.value) for n in source.body if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=="bridge" for t in n.targets))
def serve(path):
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0),functools.partial(http.server.SimpleHTTPRequestHandler,directory=path))
    threading.Thread(target=server.serve_forever,daemon=True).start()
    return server,f"http://127.0.0.1:{server.server_port}"
ref, ref_url=serve(root/"design/prototype")
app, app_url=serve(root/"rust-app/dist")
report={}
errors=[]
def bounds(page):
    return page.evaluate("""() => Object.fromEntries(['.titlebar','.menubar','.modulebar','.workbench','.side.left','.side.right','.main','.statusbar','.module-toolbar','.stage'].map(selector=>{
        const el=[...document.querySelectorAll(selector)].find(e=>e.getBoundingClientRect().width && e.getBoundingClientRect().height);
        if(!el)return [selector,null];
        const r=el.getBoundingClientRect();return [selector,[r.x,r.y,r.width,r.height]];
    }))""")
def pair(tag,proto,prod,width,height):
    for side,pg in [("reference",proto),("production",prod)]:
        pg.evaluate("document.fonts.ready")
        pg.mouse.move(1,1)
        pg.wait_for_timeout(300)
        pg.screenshot(path=out/f"{tag}-{side}.png",caret="hide")
    a=Image.open(out/f"{tag}-reference.png").convert("RGB")
    b=Image.open(out/f"{tag}-production.png").convert("RGB")
    delta=ImageChops.difference(a,b)
    delta.save(out/f"{tag}-diff.png")
    geometry=[bounds(proto),bounds(prod)]
    r,g,b=delta.split()
    changed=width*height-ImageChops.lighter(ImageChops.lighter(r,g),b).histogram()[0]
    report[tag]={"bounds":delta.getbbox(),"width":width,"height":height,
        "changed_pixels":changed,"changed_fraction":changed/(width*height),
        "geometry":geometry,"matching_geometry":[k for k in geometry[0] if geometry[0][k]==geometry[1][k]],
        "fixture":("approved sample content translated to real record shapes" if tag.startswith(("wiki-","atlas-","vector-","timeline-","calendar-")) else "real controls with isolated synthetic service records")}

def fixture_override(name, proto, tiles):
    # Test-only translation: the same approved fictional content enters the
    # production renderer through service response contracts, never production files.
    base = """
const phase04Original=window.__TAURI__.core.invoke;
window.__TAURI__.core.invoke=async(cmd,args)=>{
    if(cmd==='workspace')return [{generation:1,path:'/worlds/Sere Basin',is_default:true,is_git:false,git:null,git_note:null},null];
    __FIXTURE__
    return phase04Original(cmd,args);
};
"""
    if name == "wiki":
        articles=proto.evaluate(r"""() => Object.fromEntries(Object.entries(articles).map(([id,a])=>{
            const doc=new DOMParser().parseFromString(a.html,'text/html');
            for(const link of doc.querySelectorAll('a[data-action]'))link.replaceWith(document.createTextNode('[['+link.textContent+']]'));
            const content=[...doc.body.children].map(el=>el.tagName==='H2'?'## '+el.textContent:el.tagName==='BLOCKQUOTE'?'> '+el.textContent:el.textContent).join('\n\n');
            return [id,{title:a.title,body:'# '+a.title+'\n\n*'+a.sub+'*\n\n'+content}];
        }))""")
        # Use the same article titles, aliases and actual Markdown text; the
        # existing sanitizer/resolver still renders the result.
        return base.replace("__FIXTURE__",f"""
const entries={json.dumps(articles)};
if(cmd==='list_articles')return Object.keys(entries);
if(cmd==='article_catalog')return Object.entries(entries).map(([id,a])=>({{id,title:a.title,aliases:[],stable:null,excerpt:a.title}}));
if(cmd==='open_article')return {{id:args.id,body:entries[args.id].body}};
if(cmd==='backlinks')return args.id==='sere-basin'?['vesper','ash-ridge']:[];
""")
    if name == "atlas":
        places=proto.evaluate("atlasPlaces")
        coords=[[513,283],[242,230],[557,146],[654,345],[364,486]]
        layers=[{"id":"territories","name":"Territories","visible":True},{"id":"settlements","name":"Settlements","visible":True},{"id":"roads","name":"Trade roads","visible":True}]
        features={str(i):{"name":p,"layer":"settlements","style":{"stroke":"#897c68","fill":"#7d5ba6","width":2,"label":True,"icon":"circle","stroke_opacity":1,"opacity":1},"shape":{"kind":"marker","coordinates":str(i)}} for i,p in enumerate(places)}
        record={"version":1,"id":"a"*32,"asset":"a"*32,"title":"Sere Basin","raster":{"width":1000,"height":720},"unit":"km","units_per_pixel":1.2,"eras":[{"id":"present","name":"432 BR","layers":layers,"vertices":dict(zip(features,coords)),"features":features,"next_id":len(features)+1}],"next_era":1}
        return base.replace("__FIXTURE__",f"""
const sample={json.dumps(record)};
if(cmd==='atlas_maps')return [{{id:sample.id,title:sample.title,recovery:false,saved:true}}];
if(cmd==='atlas_open')return {{map:sample,token:'reference',dirty:false,conflict:false,can_undo:false,can_redo:false}};
if(cmd==='atlas_tile'){{const tiles={json.dumps(tiles)};return Uint8Array.from(atob(tiles[[args.z,args.x,args.y].join(':')]),s=>s.charCodeAt(0)).buffer;}}
""")
    if name in ("timeline","calendar"):
        items=proto.evaluate("events")
        lanes=proto.evaluate("laneNames")
        months=proto.evaluate("months")
        colors=["#8b9c78","#8b70a5","#bc897f","#b59c67"]
        def exact(tick): return {"kind":"exact","date":{"kind":"moment","moment":{"axis":"basin","tick":str(tick)}}}
        timeline=[{"id":f"event-{i}","title":e["name"],"description":e["detail"],"axis":"basin","track":lanes[e["lane"]],"category":e["kind"].lower(),"color":colors[e["lane"]],"occurrence":({"kind":"instant","at":exact(e["year"]*360)} if e["from"]==e["to"] else {"kind":"span","start":exact(e["from"]*360),"end":exact(e["to"]*360)})} for i,e in enumerate(items)]
        if name=="calendar":
            timeline.extend({"id":f"day-{day}","title":label,"axis":"basin","track":"Observances","occurrence":{"kind":"instant","at":exact(432*360+60+day-1)}} for day,label in [(7,"Market gathering"),(17,"River blessing"),(25,"Council day")])
        calendar={"id":"basin","name":"Basin Reckoning","axis":"basin","year_zero":True,"rules":[{"id":"accord","anchor":str(432*360+60),"anchor_year":432,"anchor_day":61,"ticks_per_day":1,"weekdays":["Sun","Moon","Reed","Stone","River","Wind","Rest"],"anchor_weekday":(432*360+60)%7,"patterns":[[{"name":m,"kind":"month","days":30,"advances_week":True} for m in months]],"cycle":[0]}]}
        categories=[{"id":e["kind"].lower(),"name":e["kind"],"color":colors[e["lane"]]} for e in items]
        document={"version":1,"calendars":[calendar],"events":timeline,"categories":categories}
        return base.replace("__FIXTURE__",f"if(cmd==='chronology_open')return {{document:{json.dumps(document)},token:'reference',dirty:false,conflict:false,can_undo:false,can_redo:false}};")
    return base.replace("__FIXTURE__","")

def native_vector_fixture(request, proto):
    # Generate the exact approved territorial path geometry through the native
    # vector editor's own validated transaction API in its disposable workspace.
    def native(value):
        reply=request("atlas_vector",{"request":value})
        if "failure" in reply:
            raise RuntimeError("Native reference fixture: "+reply["failure"])
        return reply
    view=native({"action":"new","title":"Regional study","extent":{"width":800,"height":460}})
    map_id=view["map"]
    doc=json.loads(view["change"]["text"])
    layer=doc["eras"][0]["roots"][0]
    era=doc["eras"][0]["id"]
    def command(cmd):
        nonlocal view
        proposal=native({"action":"plan","map":map_id,"expected":view["token"],"era":era,"command":cmd})
        view=native({"action":"apply","receipt":proposal["token"]})
    def ink(name, fill, stroke, width, label=True):
        return {"name":name,"fill":{"kind":"solid","color":fill} if fill else {"kind":"none"},
                "stroke":{"kind":"solid","color":stroke},"fill_alpha":1,"stroke_alpha":1,"width":width,
                "units":"map","dash":[],"offset":0,"cap":"round","join":"round",
                "icon":"circle","label":label,"font":"serif","font_size":15}
    command({"op":"container","target":{"kind":"layer","id":layer},"value":{"name":"Territories","visible":True,"locked":False}})
    def create(name, points, fill, stroke, width, closed=True, label=True):
        knots=[{"p":p,"incoming":None,"outgoing":None} for p in points]
        command({"op":"create","layer":layer,"name":name,"art":{"kind":"path","rule":"evenodd","contours":[{"closed":closed,"knots":knots}]},"ink":ink(name,fill,stroke,width,label)})
    for shape in proto.evaluate("initialShapes"):
        create(shape["name"],shape["points"],shape["fill"],shape["stroke"],1.5)
    # Same quadratic SVG river, with exact equivalent cubic control points.
    points=[[364,26],[370,160],[445,238],[495,353],[552,448]]
    controls=[[394,106],[346,214],[544,262],[446,444]]
    knots=[{"p":p,"incoming":None,"outgoing":None} for p in points]
    for j,q in enumerate(controls):
        knots[j]["outgoing"]=[points[j][k]+2*(q[k]-points[j][k])/3 for k in range(2)]
        knots[j+1]["incoming"]=[points[j+1][k]+2*(q[k]-points[j+1][k])/3 for k in range(2)]
    command({"op":"create","layer":layer,"name":"River","art":{"kind":"path","rule":"evenodd","contours":[{"closed":False,"knots":knots}]},"ink":ink("River",None,"#82a8af",5,False)})
    native({"action":"history","map":map_id,"expected":view["token"],"action_kind":"save"})
    return map_id

def map_tiles(browser):
    page=browser.new_page(viewport={"width":1000,"height":720},device_scale_factor=1)
    page.goto(ref_url+"/assets/basin-map.svg")
    page.evaluate("document.documentElement.setAttribute('width','1000');document.documentElement.setAttribute('height','720')")
    picture=Image.open(io.BytesIO(page.screenshot())).convert("RGB")
    page.close()
    result={}
    for z in range(3):
        level=picture.resize((math.ceil(1000/2**z),math.ceil(720/2**z)),Image.Resampling.LANCZOS)
        for y in range(math.ceil(level.height/256)):
            for x in range(math.ceil(level.width/256)):
                tile=level.crop((x*256,y*256,min((x+1)*256,level.width),min((y+1)*256,level.height)))
                buf=io.BytesIO();tile.save(buf,format="PNG");result[f"{z}:{x}:{y}"]=base64.b64encode(buf.getvalue()).decode()
    return result

with sync_playwright() as pw:
    browser=pw.chromium.launch(args=["--disable-partial-raster"])
    tiles=map_tiles(browser)
    for name in ["wiki","atlas","vector","timeline","calendar","workspace","settings","onboarding"]:
        for width,height in [(1440,900),(1120,760),(900,640)]:
            tag=f"{name}-{width}"
            proto=browser.new_page(viewport={"width":width,"height":height},device_scale_factor=1)
            prod=browser.new_page(viewport={"width":width,"height":height},device_scale_factor=1)
            prod.set_default_timeout(12000)
            prod.on("pageerror",lambda e:errors.append(str(e)))
            transport=None
            vector_id=None
            vector_fixture_error=None
            proto.goto(ref_url);proto.evaluate("(name)=>navigate(name)",name)
            if name=="vector":
                transport=subprocess.Popen([root/"rust-app/target/debug/examples/vector_bridge"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
                def request(command,args):
                    print(json.dumps([command,args]),file=transport.stdin,flush=True)
                    return json.loads(transport.stdout.readline())
                try:
                    vector_id=native_vector_fixture(request,proto)
                except Exception as error:
                    vector_fixture_error=str(error)
                prod.expose_function("native",request)
                prod.add_init_script(bridge("vector_browser_smoke.py")+fixture_override(name,proto,tiles))
            else:
                prod.add_init_script(bridge("chronology_browser_smoke.py" if name in ["calendar","timeline","atlas"] else "atlas_browser_smoke.py")+fixture_override(name,proto,tiles))
            prod.goto(app_url)
            try:
                prod.locator(".modulebar button").first.wait_for()
                assert prod.evaluate("""() => {
                    const bar=document.querySelector('.titlebar');
                    return [...document.styleSheets].length >= 6 && getComputedStyle(bar).display==='flex';
                }"""), "Production stylesheet cascade not loaded"
                prod.get_by_role("button",name={"calendar":"Calendars"}.get(name,name.capitalize()),exact=True).click()
                if name in ["wiki","atlas","vector"]:
                    narrow=width<=1000
                    panel=prod.get_by_role("button",name="Toggle explorer",exact=True)
                    if narrow: panel.click()
                    if name=="wiki":
                        article=prod.locator(".metadata-article-row button").filter(has_text="The Sere Basin")
                        article.click()
                        prod.locator(".metadata-article-row button").filter(has_text="Vesper").click()
                        article.click()
                    elif name=="atlas":
                        prod.get_by_label("Map",exact=True).select_option("a"*32)
                        prod.locator(".atlas-svg").wait_for()
                    else:
                        if vector_fixture_error:
                            raise RuntimeError(vector_fixture_error)
                        prod.get_by_label("Map",exact=True).select_option(vector_id)
                        prod.locator(".vector-board").wait_for()
                    if narrow: panel.click()
                    if name=="vector":
                        board=prod.locator(".vector-board")
                        size=board.bounding_box()
                        board.click(position={"x":size["width"]*0.54,"y":size["height"]*0.48})
                    elif name=="atlas":
                        prod.locator('[data-feature="0"]').first.click()
                if name=="timeline":
                    prod.get_by_label("From tick",exact=True).fill(str(370*360))
                    prod.get_by_label("To tick",exact=True).fill(str(510*360))
                    prod.get_by_role("button",name="Go to range",exact=True).click()
                    prod.locator(".timeline-event").filter(has_text="River Accord").click()
                if name=="calendar":
                    prod.locator(".calendar-grid .day:not(.blank)").filter(has_text="17").first.click()
                prod.wait_for_timeout(500)
                proto.wait_for_timeout(500)
                dismiss=prod.get_by_role("button",name="Dismiss message",exact=True)
                if dismiss.is_visible() and dismiss.is_enabled(): dismiss.click()
                for pg in (proto,prod): pg.evaluate("document.querySelectorAll('.stage').forEach(e=>e.scrollTop=0)")
                pair(tag,proto,prod,width,height)
                if width==1440:
                    # Concentration mode uses the real controls in both renderers.
                    proto.locator(".window-controls [data-action=focus]").click()
                    prod.get_by_role("button",name="Toggle concentration mode",exact=True).click()
                    pair(tag+"-concentration",proto,prod,width,height)
                    proto.locator(".window-controls [data-action=focus]").click()
                    prod.get_by_role("button",name="Toggle concentration mode",exact=True).click()
                    if name=="wiki":
                        proto.keyboard.press("Control+k");prod.keyboard.press("Control+k")
                        pair(tag+"-commands",proto,prod,width,height)
                        proto.keyboard.press("Escape");prod.keyboard.press("Escape")
                    stabilization.exercise(prod, name, out)
            except Exception as e:
                report[tag]={"error":str(e)}
                prod.screenshot(path=out/f"{tag}-production-error.png")
            finally:
                proto.close();prod.close()
                if transport:
                    transport.stdin.close();transport.wait(timeout=10)
                (out/"phase04-report.json").write_text(json.dumps({"captures":report,"page_errors":errors},indent=2))
    browser.close()
ref.shutdown();app.shutdown()
(out/"phase04-report.json").write_text(json.dumps({"captures":report,"page_errors":errors},indent=2))
acceptance.verify(report, errors)
