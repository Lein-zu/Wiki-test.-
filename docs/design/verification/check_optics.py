"""Offline Chromium-only optical smoke. No Windows compositor assumptions."""
from pathlib import Path
from urllib.parse import urlsplit
from playwright.sync_api import expect

HERE = Path(__file__).resolve().parent
APP = HERE.parents[2] / "rust-app"
LAB = HERE.parent / "glass-prototype"


def check_optics(browser):
    page = browser.new_page(viewport={"width": 960, "height": 640})
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    assets = {"/" + name: LAB / name for name in
              ("index.html", "prototype.js", "prototype.css", "vendor/liquid-glass.js")}
    assets.update({"/lf-lens.png": APP / "lf-lens.png", "/style.css": APP / "style.css", "/tokens.css": APP / "src/material/tokens.css", "/controls.css": APP / "src/material/controls.css"})
    defs = (APP / "index.html").read_text().split("<body>")[1].split("</body>")[0]

    def serve(route):
        path = urlsplit(route.request.url).path
        if path == "/probe":
            # Keep every pixel and tint fixed while toggling displacement.
            route.fulfill(content_type="text/html", body=f"""<!doctype html>
            <link rel="stylesheet" href="/tokens.css">
            <link rel="stylesheet" href="/style.css">
            <link rel="stylesheet" href="/controls.css">
            <body>{defs}<div class="lf-shell lf-material-host lf-optics" data-performance="false"
              style="background:repeating-linear-gradient(45deg, black 0 4px, white 4px 8px)">
            <div id="lf-new" class="lf-new lf-flyout"
              style="top:100px;left:100px;width:288px;height:192px;animation:none">
              <button>Open article</button></div></div></body>""")
        elif path in assets:
            route.fulfill(path=assets[path])
        else:
            route.abort()

    page.route("**/*", serve)
    page.goto("http://localhost/index.html")
    for mode in ["content", "backdrop"]:
        page.locator("#optics").select_option(mode)
        for index in range(6):
            page.locator("#kind").select_option(index=index)
            page.locator("#open").click()
            expect(page.locator("#surface input")).to_be_focused()
            expect(page.locator("#surface")).to_have_attribute("data-glass", mode)
            expect(page.locator("filter feDisplacementMap")).to_have_count(1)
            page.locator("#surface input").fill("Harbor")
            page.keyboard.press("Escape")
            expect(page.locator("#open")).to_be_focused()
            expect(page.locator("filter")).to_have_count(0)
    page.locator("#open").click()
    page.locator("#performance").check()
    expect(page.locator("filter")).to_have_count(0)
    page.locator("#performance").uncheck()
    page.emulate_media(reduced_motion="reduce")
    expect(page.locator("filter")).to_have_count(0)
    page.emulate_media(reduced_motion="no-preference")
    page.locator("#select").click()
    expect(page.locator("#open")).to_be_focused()
    assert not errors, errors
    print("PASS: six lens contexts x two modes, focus, Escape, preference/close teardown")

    page.goto("http://localhost/probe")
    panel = page.locator("#lf-new")
    page.wait_for_timeout(300)
    computed = panel.evaluate("el => getComputedStyle(el).backdropFilter")
    active = panel.screenshot(path=HERE / "css-optics-on.png")
    panel.evaluate("el => el.style.backdropFilter = 'none'")
    opaque = panel.screenshot(path=HERE / "css-optics-no-displacement.png")
    panel.evaluate("el => el.style.removeProperty('backdrop-filter')")
    page.wait_for_timeout(100)
    repeat = panel.screenshot()
    print("LENS PIXEL PROBE", computed, "difference", active != opaque, "repeatable", repeat == active)
    assert active != opaque and repeat == active
    # ABBA controls for warm-up and ordering. Invalidate a synthetic backdrop
    # with a fixed-size translation. Account for Chromium and its subprocesses.
    cdp = browser.new_browser_cdp_session()
    def cpu():
        return sum(p["cpuTime"] for p in cdp.send("SystemInfo.getProcessInfo")["processInfo"])
    for enabled in (False, True, True, False):
        panel.evaluate("(el, enabled) => el.style.backdropFilter = enabled ? '' : 'none'", enabled)
        page.wait_for_timeout(250)
        start = cpu()
        frames = panel.evaluate("""async el => {
            const raf = () => new Promise(requestAnimationFrame);
            const shell = el.closest('.lf-shell'), samples = [];
            let previous = await raf();
            for(let i=0; i<60; i++) {
                shell.style.backgroundPosition = (i % 8) + "px 0";
                const now = await raf();
                samples.push(now-previous);
                previous = now;
            }
            return samples.sort((a,b)=>a-b);
        }""")
        print("LENS COST", enabled, "CPU ms/60 frames", round((cpu()-start)*1000, 1),
              "p95 interval ms", round(frames[56], 2))
    cdp.detach()
    panel.evaluate("el => el.style.removeProperty('backdrop-filter')")
    for pref in ("performance", "motion"):
        page.evaluate("""key => {
            const shell = document.querySelector('.lf-shell');
            shell.dataset.performance = String(key === 'performance');
            shell.dataset.motion = key === 'motion' ? 'reduced' : 'system';
        }""", pref)
        expect(panel).to_have_css("backdrop-filter", "none")
    assert not errors, errors
    page.close()
