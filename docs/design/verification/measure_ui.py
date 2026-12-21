"""Small Chromium sample. RSS sums shared pages. A frame callback is not presentation."""
import json
import statistics
import time
from pathlib import Path


def measure(page, label, fixture=False):
    browser = page.context.browser
    session = browser.new_browser_cdp_session()
    ready = ".lf-article-body" if fixture else ".lf-status-path"
    starts = []
    for _ in range(7):
        page.reload(wait_until="commit")
        page.wait_for_function("""selector => {
            const e = document.querySelector(selector);
            return e && e.textContent.trim().length > 0;
        }""", arg=ready)
        starts.append(round(page.evaluate("performance.now()"), 1))

    def sample():
        processes = session.send("SystemInfo.getProcessInfo")["processInfo"]
        cpu = sum(p["cpuTime"] for p in processes)
        # Linux CI. Sum only processes reported by this isolated browser.
        rss = 0
        for process in processes:
            try:
                status = Path(f"/proc/{process['id']}/status").read_text()
                rss += int(status.split("VmRSS:")[1].split()[0])
            except (OSError, IndexError):
                pass
        return cpu, round(rss / 1024, 1)

    for performance in [False, True]:
        if fixture:
            page.evaluate("mode => fixture(0, 'light', mode)", performance)
        else:
            page.get_by_role("button", name="Appearance", exact=True).click()
            page.get_by_label("Performance mode", exact=True).set_checked(performance)
            page.keyboard.press("Escape")
        page.wait_for_timeout(600)
        before, _ = sample()
        t = time.monotonic()
        page.wait_for_timeout(5000)
        after, rss = sample()
        idle = round((after - before) * 100 / (time.monotonic() - t), 2)
        frames = page.evaluate("""async fixture => {
            const menu = document.querySelector('.lf-palette');
            const raf = () => new Promise(r => requestAnimationFrame(r));
            const samples = [];
            for (let i = 0; i < 20; i++) {
                await raf();
                const t = performance.now();
                if (fixture) menu.hidden = false;
                else document.querySelector('.lf-palette-trigger').click();
                await raf();
                samples.push(performance.now() - t);
                if (menu.hidden) throw Error('Palette failed to open');
                if (fixture) menu.hidden = true;
                else document.activeElement.dispatchEvent(new KeyboardEvent('keydown', {key:'Escape', bubbles:true}));
                await new Promise(r => setTimeout(r, 160));
                if (!menu.hidden) throw Error('Palette failed to close');
            }
            return samples;
        }""", fixture)
        print("LOREFORGE_SAMPLE", json.dumps(dict(
            label=label, browser=browser.version, performance=performance,
            default_reload_ms=starts, rss_mib=rss or None, idle_cpu_pct=idle,
            palette_raf_p50=round(statistics.median(frames), 2),
            palette_raf_p95=round(sorted(frames)[18], 2))), flush=True)
    session.detach()
