"""Run only AFTER capturing matched production and prototype states."""
from playwright.sync_api import expect


def exercise(page, name, out):
    def button(label):
        return page.get_by_role("button", name=label, exact=True)

    if name == "wiki":
        # The existing materials benchmark activates the same trigger twice.
        page.evaluate("""()=>{const b=document.querySelector('.menus button');b.click();b.click()}""")
        expect(page.locator(".production-command")).to_have_count(0)
        for label in ("File", "Edit", "View", "Help"):
            trigger = page.locator(".menus").get_by_role("button", name=label, exact=True)
            trigger.focus()
            trigger.press("Enter")
            close = button("Close menu")
            expect(close).to_be_focused()
            last = page.locator(".command-list button:visible:enabled").last
            page.keyboard.press("Shift+Tab")
            expect(last).to_be_focused()
            page.keyboard.press("Tab")
            expect(close).to_be_focused()
            page.keyboard.press("Escape")
            expect(trigger).to_be_focused()
        field = page.locator("#article-search")
        field.focus()
        page.keyboard.press("Control+k")
        search = page.get_by_label("Search commands", exact=True)
        expect(search).to_be_focused()
        search.fill("zz_no_action_976")
        search.press("Enter")
        expect(page.locator(".no-commands")).to_be_visible()
        expect(page.locator(".titlebar button").first).to_have_attribute("aria-pressed", "false")
        page.keyboard.press("Escape")
        expect(field).to_be_focused()
        for side, low, high, direction in (("explorer", 200, 260, 1), ("inspector", 240, 300, -1)):
            grip = page.locator('.resize[aria-label="Resize ' + side + '"]:visible')
            expect(grip).to_have_count(1)
            expect(grip).to_have_attribute("aria-valuemin", str(low))
            expect(grip).to_have_attribute("aria-valuemax", str(high))
            initial = int(grip.get_attribute("aria-valuenow"))
            grip.press("ArrowRight")
            expect(grip).to_have_attribute("aria-valuenow", str(initial + direction * 10))
            grip.press("ArrowLeft")
            element = grip.element_handle()
            button("Toggle " + side).click()
            assert element.get_attribute("tabindex") == "-1"
            element.dispatch_event("keydown", {"key": "ArrowRight"})
            assert int(element.get_attribute("aria-valuenow")) == initial
            button("Toggle " + side).click()
        button("Toggle compact window").click()
        button("Toggle explorer").click()
        expect(page.locator("#article-search")).to_be_visible()
        assert element.get_attribute("aria-disabled") == "true"
        page.screenshot(path=out/"wiki-reveal.png")
        button("Toggle explorer").click()
        button("Toggle compact window").click()
        print("LF06-004/005/006 command filtering, modal ownership and splitters passed")
    elif name == "calendar":
        heading = page.locator(".almanac h1")
        first = heading.inner_text()
        expect(page.locator(".calendar-grid button[aria-pressed=true]")).to_have_count(1)
        page.locator(".almanac").get_by_role("button", name="Next", exact=True).click()
        expect(heading).not_to_have_text(first)
        second = heading.inner_text()
        day = page.locator(".calendar-grid button.day").nth(3)
        day.click()
        expect(day).to_have_attribute("aria-pressed", "true")
        button("Timeline").click()
        expect(heading).to_have_count(0)
        button("Calendars").click()
        expect(heading).to_have_text(second)
        expect(day).to_have_attribute("aria-pressed", "true")
        print("LF06-008/011 calendar cursor and selected day passed")
    elif name == "settings":
        sample = button("Example")
        sample.hover()
        page.screenshot(path=out/"settings-hover.png")
        page.mouse.down()
        page.screenshot(path=out/"settings-pressed.png")
        page.mouse.up()
        expect(sample).to_have_attribute("aria-pressed", "true")
        example = page.get_by_label("Example field", exact=True)
        example.fill("Temporary")
        expect(example).to_have_value("Temporary")
        expect(page.locator(".right .section").filter(has_text="Native materials")).to_be_visible()
        print("LF06-038 interactive specimens passed")
        page.evaluate("""() => {
            window.storePreference = Storage.prototype.setItem;
            Storage.prototype.setItem = function() { throw new DOMException('test','QuotaExceededError'); };
        }""")
        select = page.get_by_label("Reading typeface", exact=True)
        select.select_option("Times New Roman")
        expect(page.locator(".profile-warning")).to_be_visible()
        page.evaluate("Storage.prototype.setItem = window.storePreference")
        select.select_option("Georgia")
        expect(page.locator(".profile-warning")).to_be_hidden()
        assert page.evaluate("JSON.parse(localStorage.getItem('loreforge.presentation.v1')).paper") == "Georgia"
        print("LF06-026 quota failure and next successful write passed")
    elif name == "atlas":
        expect(page.locator(".atlas-selection")).to_be_visible()
        expect(page.locator(".atlas-layers input[type=checkbox]").first).to_be_visible()
        tools = page.locator(".atlas-coordinate-tools")
        h = page.locator(".atlas-viewport").bounding_box()["height"]
        tools.locator("summary").click()
        expect(button("Go to coordinates")).to_be_visible()
        tools.locator("summary").click()
        assert page.locator(".atlas-viewport").bounding_box()["height"] == h
        print("LF06-031 map selection, layer visibility and instrument collapse passed")
    elif name == "timeline":
        title = page.locator(".timeline-event.selected span").first
        expect(title).to_be_visible()
        assert title.evaluate("e=>e.offsetHeight>=20 && e.scrollWidth<=e.clientWidth+1")
    elif name == "vector":
        expect(page.locator(".module-toolbar:visible")).to_have_count(1)
        expect(page.locator(".vector-toolbar")).to_be_visible()
        expect(page.locator(".vector-board")).to_be_visible()
        expect(page.get_by_label("Find object", exact=True)).to_be_visible()
        expect(page.get_by_label("Drawing layer", exact=True)).to_be_visible()
        expect(page.locator(".vector-instrument button")).to_have_count(15)
        button("Focus canvas").click()
        closed = page.locator(".atlas .workbench.left-closed")
        expect(closed).to_have_count(1)
        page.get_by_text("Map, scale and history", exact=True).click()
        button("Era validity").click()
        expect(closed).to_have_count(0)
        print("LF06-018/033 focus released and 15 tools with layers and objects present")
