"""Control and test have identical tint, striping and text. Only displacement may change."""
from pathlib import Path
from PIL import Image, ImageChops
import json
import sys

def check(path):
    shot = Image.open(path).convert('RGB')
    assert shot.getpixel((2, 10)) != shot.getpixel((7, 10)), 'Missing stripes'
    left, right = [shot.crop((x, 48, x+200, 136)) for x in (40, 280)]
    delta = ImageChops.difference(left, right)
    changed = lambda rect: sum(max(v) >= 15 for v in delta.crop(rect).getdata())
    edges = changed((1, 14, 14, 74)) + changed((186, 14, 199, 74))
    middle = changed((28, 14, 172, 74))
    stats = dict(rim_pixels=edges, center_pixels=middle)
    print(path, stats)
    Path(path).with_suffix('.json').write_text(json.dumps(stats))
    assert edges > 90 and middle < 10, 'No local displacement proof, or text/center changed'

if __name__ == '__main__':
    if len(sys.argv) > 1:
        check(sys.argv[1])
    else:
        from playwright.sync_api import sync_playwright
        with sync_playwright() as p:
            browser = p.chromium.launch()
            page = browser.new_page(viewport={'width': 520, 'height': 184})
            page.on('console', lambda m: print(m.text))
            page.on('pageerror', lambda e: print(e))
            page.goto('http://127.0.0.1:8921/design/phase05/probe.html')
            page.wait_for_timeout(600)
            print(browser.version, page.locator('#test').evaluate('e=>getComputedStyle(e).backdropFilter'))
            page.screenshot(path='evidence/chromium.png')
            assert page.locator('#test[data-lens]').count() == 1
            page.locator('#test').click()
            assert not page.locator('filter,[data-lens]').count()
            browser.close()
        check('evidence/chromium.png')
