"""Capture matched viewport comparisons of production WASM and approved HTML.
The isolated test bridge supplies the existing synthetic records; native storage
and the exact vector bridge remain covered by the integration checks.
"""
import ast
import functools
import http.server
import json
import threading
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
with sync_playwright() as pw:
    browser=pw.chromium.launch(args=["--disable-partial-raster"])
    for name in ["wiki","atlas","vector","timeline","calendar","workspace","settings","onboarding"]:
        for width,height in [(1440,900),(1120,760),(900,640)]:
            tag=f"{name}-{width}"
            proto=browser.new_page(viewport={"width":width,"height":height},device_scale_factor=1)
            prod=browser.new_page(viewport={"width":width,"height":height},device_scale_factor=1)
            prod.on("pageerror",lambda e:errors.append(str(e)))
            prod.add_init_script(bridge("chronology_browser_smoke.py" if name in ["calendar","timeline","atlas"] else "atlas_browser_smoke.py"))
            proto.goto(ref_url);proto.evaluate("(name)=>navigate(name)",name)
            prod.goto(app_url)
            try:
                prod.locator(".modulebar button").first.wait_for()
                prod.get_by_role("button",name={"calendar":"Calendars"}.get(name,name.capitalize()),exact=True).click()
                if width>1000 and name=="wiki":
                    prod.locator(".metadata-article-row button").first.click()
                if width>1000 and name=="atlas":
                    prod.get_by_label("Map",exact=True).select_option("a"*32)
                prod.wait_for_timeout(500)
                proto.wait_for_timeout(500)
                for side,pg in [("reference",proto),("production",prod)]:
                    pg.evaluate("document.fonts.ready")
                    pg.mouse.move(1,1)
                    pg.screenshot(path=out/f"{tag}-{side}.png",caret="hide")
                a=Image.open(out/f"{tag}-reference.png").convert("RGB")
                b=Image.open(out/f"{tag}-production.png").convert("RGB")
                delta=ImageChops.difference(a,b)
                delta.save(out/f"{tag}-diff.png")
                report[tag]={"bounds":delta.getbbox(),"width":width,"height":height,"fixture":"synthetic service records, not identical to prototype"}
            except Exception as e:
                report[tag]={"error":str(e)}
                prod.screenshot(path=out/f"{tag}-production-error.png")
            finally:
                proto.close();prod.close()
    browser.close()
ref.shutdown();app.shutdown()
(out/"phase04-report.json").write_text(json.dumps({"captures":report,"page_errors":errors},indent=2))
assert not errors and not any("error" in x for x in report.values()), report
