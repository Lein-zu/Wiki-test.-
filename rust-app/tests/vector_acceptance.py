"""Manual acceptance regressions, run on the real WASM UI and installed WebView2."""
from pathlib import Path

from playwright.sync_api import expect


def preview_layout(page):
    """Check simultaneous rectangles, including during animated panel resizing."""
    review = page.locator(".vector-review")
    expect(review).to_be_visible()
    def measure():
        frames = page.evaluate("""async () => {
            const frames=[];
            const rect=el=> {
                const r=el.getBoundingClientRect();
                return {left:r.left,right:r.right,top:r.top,bottom:r.bottom};
            };
            for(let i=0;i<5;i++){
                await new Promise(requestAnimationFrame);
                const rail=document.querySelector(".vector-instrument");
                const review=document.querySelector(".vector-review");
                frames.push([rect(rail),rect(review),
                    ...Array.from(review.querySelectorAll("button"),rect)]);
            }
            return frames;
        }""")
        for rail, panel, *buttons in frames:
            assert rail["right"] <= panel["left"] + 1, (rail, panel)
            for button in buttons:
                assert rail["right"] <= button["left"] + 1, (rail, button)
    measure()
    # Test actual pointer hit targets, not only non-overlapping DOM rectangles.
    for label in ("Apply preview", "Cancel preview"):
        review.get_by_role("button", name=label, exact=True).click(trial=True)
    measure()


def acceptance(page, evidence=None, resize=False):
    """Disposable workspace only; no direct modification of the native document."""
    def button(label):
        return page.get_by_role("button", name=label, exact=True)

    def selected(count):
        expect(page.locator(".vector-bottom")).to_contain_text(f"{count} selected")

    def status(text):
        expect(page.locator(".vector-toolbar strong").first).to_have_text(text)

    def board_doc(map_id):
        return page.evaluate("""async map => {
            const invoke=window.__TAURI__.core.invoke;
            const [workspace]=await invoke("workspace");
            const view=await invoke("atlas_vector",{
                generation:workspace.generation,request:{action:"open",map}
            });
            return JSON.parse(view.change.text);
        }""", map_id)

    def geometry(map_id):
        return next(iter(board_doc(map_id)["eras"][0]["items"].values()))["geometry"]

    def settled():
        page.evaluate("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))")

    def screen(point):
        box = board.bounding_box()
        xs = page.locator(".vector-frame .ruler.horizontal span").all_inner_texts()
        ys = page.locator(".vector-frame .ruler.vertical span").all_inner_texts()
        return ((point[0] - float(xs[0])) * box["width"] / (float(xs[-1]) - float(xs[0])),
                (point[1] - float(ys[0])) * box["height"] / (float(ys[-1]) - float(ys[0])))

    def drag(x, y, dx, dy):
        board.scroll_into_view_if_needed()
        b = board.bounding_box()
        assert b and b["width"] > 100 and b["height"] > 100, b
        page.keyboard.down("Control")
        try:
            page.mouse.move(b["x"] + x, b["y"] + y)
            page.mouse.down()
            page.mouse.move(b["x"] + x + dx, b["y"] + y + dy, steps=8)
            page.mouse.up()
        finally:
            page.keyboard.up("Control")

    button("Atlas").click()
    page.get_by_text("Vector maps", exact=True).click()
    page.get_by_label("Vector map name").fill("Manual acceptance disposable")
    button("New vector map").click()
    board = page.locator(".vector-board")
    picker = page.get_by_label("Map", exact=True)
    expect(board).to_be_visible()
    expect(button("Delete map…")).to_be_enabled()
    map_id = picker.input_value()
    assert map_id
    button("Focus canvas").click()
    settled()
    button("Rectangle").click()
    expect(button("Rectangle")).to_have_attribute("aria-pressed", "true")
    board.scroll_into_view_if_needed()
    bounds = board.bounding_box()
    cx, cy = bounds["width"] / 2, bounds["height"] / 2
    radius = min(36, cx / 4, cy / 4)
    drag(cx - radius, cy - radius, 2 * radius, 2 * radius)
    status("Local draft")
    selected(1)
    expect(button("Select")).to_have_attribute("aria-pressed", "true")
    expect(button("Delete map…")).to_be_disabled()
    button("Save Atlas").click()
    status("Saved")
    original = geometry(map_id)
    assert original["kind"] == "path"

    # Reopen the authored map and verify canvas selection, not just the object list.
    button("Exit focus").click()
    picker.select_option("")
    expect(board).to_have_count(0)
    picker.select_option(map_id)
    expect(board).to_be_visible()
    expect(button("Select")).to_be_enabled()
    button("Focus canvas").click()
    settled()
    selected(0)
    # Target the actual stored interior after the focus transition, rather
    # than assume the drawing stayed at the centre of a resized viewport.
    corners = [k["p"] for k in original["contours"][0]["knots"]]
    center = [(min(p[i] for p in corners) + max(p[i] for p in corners)) / 2 for i in (0, 1)]
    board.scroll_into_view_if_needed()
    settled()
    cx, cy = screen(center)
    print("Reopened rectangle world centre", center, "screen target", (cx, cy), flush=True)
    board.click(position={"x": cx, "y": cy})
    selected(1)
    drag(cx, cy, 20, 10)
    status("Local draft")
    expect(button("Apply preview")).to_be_hidden()
    button("Undo").click()
    status("Saved")
    selected(1)
    assert geometry(map_id) == original
    button("Redo").click()
    status("Local draft")
    button("Save Atlas").click()
    status("Saved")
    moved = geometry(map_id)
    assert original != moved, "Drag did not change persisted geometry"

    # The first rectangle corner was radius px above/left of the centre.
    # Reopened/fitted viewport may have a slightly different scale; project
    # the stored vertex using the ruler's world extent and actual canvas size.

    button("Nodes").click()
    settled()
    x, y = screen(moved["contours"][0]["knots"][0]["p"])
    drag(x, y, -14, 12)
    status("Local draft")
    expect(button("Apply preview")).to_be_hidden()
    button("Save Atlas").click()
    status("Saved")
    edited = geometry(map_id)
    assert edited != moved, "Node drag did not change persisted geometry"
    if evidence:
        page.screenshot(path=Path(evidence) / "vector-edited-shape.png")

    # Confirm via the application, not a WebView2 script dialog.
    expect(button("Delete map…")).to_be_enabled()
    button("Delete map…").click()
    expect(button("Confirm map deletion")).to_be_visible()
    button("Cancel deletion").click()
    expect(button("Confirm map deletion")).to_be_hidden()
    expect(board).to_be_visible()
    button("Delete map…").click()
    button("Confirm map deletion").click()
    expect(board).to_have_count(0)
    expect(picker.locator("option", has_text="Manual acceptance disposable")).to_have_count(0)

    # Shared topology is intentionally still reviewed. Verify actual hit targets.
    page.get_by_text("Vector maps", exact=True).evaluate(
        "(el) => { el.parentElement.open = true; }"
    )
    button("Practice · Canal districts").click()
    expect(button("Select")).to_be_enabled()
    page.get_by_label("Find object").select_option(label="West")
    button("Focus canvas").click()
    board.press("ArrowRight")
    preview_layout(page)
    if evidence:
        page.screenshot(path=Path(evidence) / "vector-review.png")
    if resize:
        page.set_viewport_size({"width": 900, "height": 640})
        preview_layout(page)
        page.set_viewport_size({"width": 1120, "height": 760})
        preview_layout(page)
    button("Cancel preview").click()
    expect(button("Select")).to_be_enabled()
    expect(button("Apply preview")).to_be_hidden()
    button("Exit focus").click()
    button("Delete map…").click()
    button("Confirm map deletion").click()
    expect(board).to_have_count(0)
    print("LFMA-001/002/003: rail, safe deletion, reopened shape and node editing passed", flush=True)
