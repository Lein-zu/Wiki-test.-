"""Run real Leptos/WASM component states. No Tauri bridge or lore files."""
import functools
import http.server
import json
import threading
from pathlib import Path

from playwright.sync_api import expect, sync_playwright

app = Path(__file__).resolve().parents[1]
site = app / "target/material-gallery"
shots = app / "target/material-gallery-evidence"
shots.mkdir(parents=True, exist_ok=True)
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0),
    functools.partial(http.server.SimpleHTTPRequestHandler, directory=site))
threading.Thread(target=server.serve_forever, daemon=True).start()

with sync_playwright() as browser_api:
    browser = browser_api.chromium.launch()
    page = browser.new_page(viewport={"width": 1366, "height": 768})
    errors, external = [], []
    page.on("pageerror", lambda error: errors.append(str(error)))
    def route(request_route):
        if request_route.request.url.startswith(f"http://127.0.0.1:{server.server_port}/"):
            request_route.continue_()
        else:
            external.append(request_route.request.url)
            request_route.abort()
    page.route("**/*", route)
    page.goto(f"http://127.0.0.1:{server.server_port}/")
    get = lambda id: page.locator("#" + id)
    expect(get("normal")).to_be_visible(timeout=30000)
    expect(page.get_by_role("button", name="Search articles")).to_be_visible()
    expect(get("action-count")).to_have_text("Activations: 0")
    get("normal").hover()
    expect(get("normal")).to_have_css("background-color", "rgb(245, 239, 251)")
    page.screenshot(path=shots / "hover.png")
    page.mouse.down()
    expect(get("normal")).to_have_css("background-color", "rgb(232, 224, 240)")
    page.screenshot(path=shots / "pressed.png")
    page.mouse.up()
    expect(get("action-count")).to_have_text("Activations: 1")
    get("search-icon").focus()
    page.keyboard.press("Space")
    expect(get("action-count")).to_have_text("Activations: 2")
    expect(get("search-icon")).to_have_css("outline-style", "solid")
    get("search-icon").focus()
    page.keyboard.press("Enter")
    expect(get("action-count")).to_have_text("Activations: 3")
    expect(get("disabled")).to_be_disabled()
    expect(get("blocked-selected")).to_have_attribute("aria-pressed","true")
    expect(get("blocked-selected")).to_be_disabled()
    get("save").click()
    expect(get("save")).to_have_attribute("aria-busy","true")
    expect(get("save")).to_be_disabled()
    get("save").evaluate("(el)=>el.click()")
    expect(get("action-count")).to_have_text("Activations: 4")
    page.screenshot(path=shots / "loading.png")
    get("resolve").click()
    expect(get("save")).to_be_enabled()

    get("split").click()
    expect(get("split")).to_have_attribute("aria-pressed","true")
    expect(get("read")).to_have_attribute("aria-pressed","false")
    get("split").focus()
    expect(get("split")).to_have_css("outline-style","solid")
    get("slug").focus()
    expect(get("slug")).to_have_attribute("aria-invalid","true")
    expect(get("slug")).to_have_css("outline-style","solid")
    page.screenshot(path=shots / "invalid-focused.png")
    get("slug").fill("fenward")
    page.keyboard.press("Enter")
    expect(get("submit-count")).to_have_text("Valid submissions: 1")
    get("submit").click()
    expect(get("submit-count")).to_have_text("Valid submissions: 2")
    expect(get("slug")).to_have_attribute("aria-invalid","false")
    get("manuscript").fill("Uncommitted draft")
    get("bulk").check()
    expect(get("article-row")).to_have_attribute("aria-current","page")
    get("close-row").click()
    expect(get("article-row")).to_have_attribute("aria-current","false")
    expect(get("bulk")).to_be_checked()
    get("metric").focus()
    page.keyboard.press("ArrowRight")
    expect(get("fictional")).to_be_checked()
    get("module").select_option("vector")
    expect(get("module")).to_have_value("vector")
    get("width").focus()
    page.keyboard.press("ArrowRight")
    expect(get("width")).to_have_value("224")
    expect(get("commits")).to_have_text("Committed changes: 1")
    get("layers").click()
    expect(get("layers-content")).to_be_hidden()
    get("layers").click()
    expect(get("layers-content")).to_be_visible()
    get("property").fill("Test property")
    get("inspector-toggle").click()
    expect(get("property")).to_be_hidden()
    get("inspector-toggle").click()
    expect(get("property")).to_have_value("Test property")
    expect(get("manuscript")).to_have_value("Uncommitted draft")

    get("floating-toggle").click()
    expect(get("floating")).to_be_visible()
    glass = get("floating").evaluate("(el)=>getComputedStyle(el).backgroundColor")
    assert "0.96" in glass, glass
    page.screenshot(path=shots / "tinted.png", full_page=True)
    get("transparency").uncheck()
    expect(get("floating")).to_have_css("background-color","rgb(245, 239, 251)")
    get("transparency").check()
    get("quick").click()
    expect(get("quick-panel")).to_be_visible()
    page.keyboard.press("Escape")
    expect(get("quick-panel")).to_be_hidden()
    get("modal").click()
    expect(get("modal-dialog")).to_be_visible()
    expect(page.get_by_role("button",name="Close dialog")).to_be_focused()
    page.keyboard.press("Escape")
    expect(get("modal-dialog")).to_be_hidden()
    expect(get("modal")).to_be_focused()

    # Check cancellation: press on a button, release elsewhere. No action.
    before = get("action-count").inner_text()
    get("normal").hover()
    page.mouse.down()
    page.mouse.move(0, 0)
    page.mouse.up()
    expect(get("action-count")).to_have_text(before)

    page.set_viewport_size({"width":1280,"height":720})
    page.evaluate("window.scrollTo(0,0)")
    page.screenshot(path=shots / "light.png", full_page=True)
    get("theme").select_option("dark")
    expect(page.locator(".material-gallery")).to_have_css("background-color","rgb(33, 28, 36)")
    page.screenshot(path=shots / "dark.png", full_page=True)
    get("theme").select_option("system")
    page.emulate_media(color_scheme="dark")
    expect(page.locator(".material-gallery")).to_have_css("background-color","rgb(33, 28, 36)")
    page.emulate_media(color_scheme="light", reduced_motion="reduce")
    expect(get("normal")).to_have_css("transition-duration","0s")
    get("performance").check()
    expect(get("normal")).to_have_css("box-shadow","none")
    expect(get("floating")).to_have_css("background-color","rgb(245, 239, 251)")
    page.screenshot(path=shots / "minimal.png", full_page=True)
    get("performance").uncheck()
    page.emulate_media(forced_colors="active")
    expect(get("normal")).to_have_css("box-shadow","none")
    get("split").focus()
    page.screenshot(path=shots / "forced-colors.png", full_page=True)
    page.emulate_media(forced_colors="none", reduced_motion="no-preference")
    geometry = []
    for w,h in [(1366,768),(1920,1080),(1280,720),(683,384),(320,600)]:
        page.set_viewport_size({"width":w,"height":h})
        info = page.evaluate("""() => ({
          overflow: document.documentElement.scrollWidth > innerWidth,
          small: [...document.querySelectorAll('button:not(:disabled)')].filter(e => e.offsetWidth && (e.getBoundingClientRect().width < 24 || e.getBoundingClientRect().height < 24)).map(e=>e.id)
        })""")
        geometry.append({"width":w,"height":h,**info})
        assert not info["overflow"], geometry
        assert not info["small"], geometry
    assert not errors, errors
    assert not external, external
    (shots / "geometry.json").write_text(json.dumps(geometry,indent=2))
    print("PASS: real WASM controls, callbacks, draft retention, focus, modes and 5 viewport checks")
    browser.close()
server.shutdown()
