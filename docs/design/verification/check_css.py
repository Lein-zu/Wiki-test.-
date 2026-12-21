"""Render the independent production CSS fixture, not Leptos/WASM or a native app."""
import json
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
measurements = []
with sync_playwright() as p:
    browser = p.chromium.launch(executable_path=os.environ.get("CHROMIUM"),
                                headless=True, args=["--no-sandbox"])
    page = browser.new_page(viewport={"width": 1366, "height": 768})
    page.goto((HERE / "css-fixture.html").as_uri())
    for width, height in [(1366, 768), (1920, 1080), (2560, 1440), (1092, 614), (683, 384)]:
        page.set_viewport_size({"width": width, "height": height})
        for module, selector in enumerate([".lf-article-body", ".atlas-viewport", ".vector-board", ".timeline-chart"]):
            page.evaluate("(i)=>fixture(i)", module)
            page.wait_for_timeout(220 if width == 1366 else 30)
            m = page.locator(selector).first.evaluate("""(e) => {
                const b=e.getBoundingClientRect();
                let l=Math.max(b.left,0),r=Math.min(b.right,innerWidth),t=Math.max(b.top,0),d=Math.min(b.bottom,innerHeight);
                for(let a=e.parentElement;a;a=a.parentElement){
                  const s=getComputedStyle(a),q=a.getBoundingClientRect();
                  if(s.overflowX!=='visible'){l=Math.max(l,q.left);r=Math.min(r,q.right)}
                  if(s.overflowY!=='visible'){t=Math.max(t,q.top);d=Math.min(d,q.bottom)}
                }
                return {width:Math.round(b.width),height:Math.round(b.height),visibleWidth:Math.max(0,Math.round(r-l)),visibleHeight:Math.max(0,Math.round(d-t)),horizontalPageOverflow:document.documentElement.scrollWidth>innerWidth};
            }""")
            assert m["visibleWidth"] > 0 and m["visibleHeight"] > 0, (width, height, module, m)
            assert not m["horizontalPageOverflow"], (width, height, module, m)
            measurements.append(dict(screen=[width,height],module=module,**m))
            if module == 3:
                event = page.locator(".timeline-event.uncertain").first
                assert event.evaluate("e=>getComputedStyle(e).borderTopStyle") == "dashed"
                assert "repeating-linear-gradient" in event.evaluate("e=>getComputedStyle(e).backgroundImage")
            if width == 1366:
                page.screenshot(path=HERE/f"css-{['wiki','atlas','vector','chronology'][module]}-1366.png")
    page.set_viewport_size({"width": 1366, "height": 768})
    page.evaluate("fixture(0,'dark')")
    page.screenshot(path=HERE/"css-wiki-dark.png")
    page.evaluate("fixture(0,'light',true);document.querySelector('.lf-palette').hidden=false;document.querySelector('.lf-palette-shade').hidden=false")
    assert page.locator(".lf-palette").evaluate("(e)=>getComputedStyle(e).animationDuration") == "0s"
    assert page.locator(".lf-palette").evaluate("(e)=>getComputedStyle(e).boxShadow") == "none"
    page.screenshot(path=HERE/"css-palette-performance.png")
    page.evaluate("document.querySelector('.lf-palette').hidden=true;document.querySelector('.lf-palette-shade').hidden=true;fixture(0);document.querySelector('.lf-new').hidden=false")
    page.wait_for_timeout(260)
    page.screenshot(path=HERE/"css-new-panel.png")
    page.evaluate("document.querySelector('.lf-new').hidden=true;fixture(1)")
    before = page.locator(".atlas-viewport").evaluate("e=>e.getBoundingClientRect().height")
    page.locator("#fixture-tools").click()
    assert page.locator("#lf-main-toolbar").is_hidden()
    assert page.locator(".lf-aux-toolbar").first.is_hidden()
    assert page.locator(".atlas-viewport").evaluate("e=>e.getBoundingClientRect().height") > before
    page.screenshot(path=HERE/"css-atlas-collapsed.png")
    page.locator("#fixture-tools").click()
    assert page.locator("#lf-main-toolbar").is_visible()
    page.locator(".lf-shell").evaluate("shell => shell.classList.add('lf-focus')")
    focused = page.locator(".atlas-viewport").bounding_box()
    assert focused["height"] > before and focused["height"] >= 0.7 * 768, (before, focused)
    print("Atlas fixture docked/focused heights", before, focused["height"])
    page.locator(".lf-shell").evaluate("shell => shell.classList.remove('lf-focus')")
    # Inject an acknowledged Mica state into this synthetic fixture. This
    # tests CSS alpha, not actual DWM pixels or unsupported-system behavior.
    def alpha(selector):
        return page.locator(selector).first.evaluate("""e => {
            const c=document.createElement('canvas');c.width=c.height=1;
            const ctx=c.getContext('2d');ctx.fillStyle=getComputedStyle(e).backgroundColor;
            ctx.fillRect(0,0,1,1);return ctx.getImageData(0,0,1,1).data[3];
        }""")
    for theme in ["light", "dark"]:
        for module in range(4):
            page.evaluate("(args)=>fixture(...args)", [module, theme, False])
            page.evaluate("shell.dataset.material='mica'")
            assert alpha("html") == 0 and alpha(".lf-shell") == 0
            for chrome in [".lf-title", ".lf-menu", ".lf-rail"]:
                assert 238 <= alpha(chrome) <= 242, (theme, module, chrome)
            if module == 0:
                assert 238 <= alpha(".lf-wiki > aside") <= 242
                assert alpha(".lf-article") == 255
                assert alpha(".lf-article-body") == 255
            else:
                assert alpha(".lf-module") == 255, (theme, module)
    page.evaluate("fixture(0,'light',true)")
    assert alpha("html") == 255 and alpha(".lf-shell") == 255
    assert alpha(".lf-title") == 255
    page.evaluate("fixture(0,'light',false)")
    page.emulate_media(forced_colors="active")
    assert alpha("html") == 255 and alpha(".lf-shell") == 255
    assert alpha(".lf-wiki > aside") == 255
    page.emulate_media(forced_colors="none")
    from measure_ui import measure
    measure(page, "css-fixture", fixture=True)
    from check_optics import check_optics
    check_optics(browser)
    browser.close()
(HERE/"css-measurements.json").write_text(json.dumps(measurements,indent=2)+"\n")
print(f"PASS: {len(measurements)} viewport/module geometry checks; performance flyout effect check; Mica tint alpha and fallback checks (synthetic)")
