"""Capture matched viewport comparisons of production WASM and approved HTML.
The isolated test bridge supplies the existing synthetic records; native storage
and the exact vector bridge remain covered by the integration checks.
"""
import ast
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
    report[tag]={"bounds":delta.getbbox(),"width":width,"height":height,
        "geometry":geometry,"matching_geometry":[k for k in geometry[0] if geometry[0][k]==geometry[1][k]],
        "fixture":"synthetic service records, not identical to prototype"}

with sync_playwright() as pw:
    browser=pw.chromium.launch(args=["--disable-partial-raster"])
    for name in ["wiki","atlas","vector","timeline","calendar","workspace","settings","onboarding"]:
        for width,height in [(1440,900),(1120,760),(900,640)]:
            tag=f"{name}-{width}"
            proto=browser.new_page(viewport={"width":width,"height":height},device_scale_factor=1)
            prod=browser.new_page(viewport={"width":width,"height":height},device_scale_factor=1)
            prod.on("pageerror",lambda e:errors.append(str(e)))
            transport=None
            if name=="vector":
                transport=subprocess.Popen([root/"rust-app/target/debug/examples/vector_bridge"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
                def request(command,args):
                    print(json.dumps([command,args]),file=transport.stdin,flush=True)
                    return json.loads(transport.stdout.readline())
                prod.expose_function("native",request)
                prod.add_init_script(bridge("vector_browser_smoke.py"))
            else:
                prod.add_init_script(bridge("chronology_browser_smoke.py" if name in ["calendar","timeline","atlas"] else "atlas_browser_smoke.py"))
            proto.goto(ref_url);proto.evaluate("(name)=>navigate(name)",name)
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
                        prod.locator(".metadata-article-row button").first.click()
                    elif name=="atlas":
                        prod.get_by_label("Map",exact=True).select_option("a"*32)
                        prod.locator(".atlas-svg").wait_for()
                    else:
                        prod.get_by_text("Vector maps",exact=True).click()
                        prod.get_by_role("button",name="Practice · Canal districts",exact=True).click()
                        prod.locator(".vector-board").wait_for()
                    if narrow: panel.click()
                prod.wait_for_timeout(500)
                proto.wait_for_timeout(500)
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
assert not errors and not any("error" in x for x in report.values()), report
