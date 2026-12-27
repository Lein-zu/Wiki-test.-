"""Measure disposable CI desktops only. Never attach a debugger to a user's workspace."""
import json
import os
from pathlib import Path
import platform
import socket
import statistics
import subprocess
import time
import urllib.request
import psutil
from playwright.sync_api import sync_playwright

assert os.environ.get('GITHUB_ACTIONS') == 'true' and os.environ.get('RUNNER_ENVIRONMENT') == 'github-hosted'
out = Path('evidence')
out.mkdir(exist_ok=True)
stats = {'os': platform.platform(), 'samples': {'before': [], 'after': []}}

def measure(pw, key, index):
    profile = Path(os.environ['RUNNER_TEMP']) / ('profile-' + key)
    with socket.socket() as listener:
        listener.bind(('127.0.0.1', 0))
        port = listener.getsockname()[1]
    # Isolated loopback port, fresh CI worker, synthetic default workspace only.
    env = dict(os.environ, WEBVIEW2_USER_DATA_FOLDER=str(profile),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=f'--remote-debugging-port={port} --remote-debugging-address=127.0.0.1')
    endpoint = f'http://127.0.0.1:{port}'
    launch = time.time() * 1000
    app = subprocess.Popen([str(Path(key + '.exe').resolve())], env=env)
    try:
        parent = psutil.Process(app.pid)
        for _ in range(400):
            if app.poll() is not None:
                raise RuntimeError(f'Desktop exited {app.returncode}')
            try:
                with urllib.request.urlopen(endpoint+'/json/list', timeout=.4) as response:
                    if any('tauri.localhost' in page['url'] for page in json.load(response)):
                        break
            except OSError:
                pass
            time.sleep(.05)
        else:
            raise TimeoutError('No local Tauri target')
        browser = pw.chromium.connect_over_cdp(endpoint)
        # The target can exist before WebView2 delivers its first navigation
        # to Playwright. Wait for this single test window and its document.
        context = browser.contexts[0]
        page = context.pages[0] if context.pages else context.wait_for_event('page', timeout=15000)
        page.on("pageerror", lambda e: print('pageerror',e,flush=True))
        page.set_default_timeout(15000)
        try:
            page.locator('html[data-bench-ready]').wait_for(state='attached')
            assert 'tauri.localhost' in page.url
            if key == 'after':
                page.locator('html[data-backdrop]').wait_for(state='attached')
        except Exception:
            print('Readiness failure',page.url,page.evaluate('''[document.readyState,
                document.visibilityState,typeof window.__TAURI__,!!document.querySelector('#app'),
                document.documentElement.dataset.backdrop]'''),flush=True)
            page.screenshot(path=out/(key+'-startup.png'))
            raise
        page.wait_for_timeout(1000)
        info = page.evaluate("""() => ({
          ua:navigator.userAgent, ready:phaseReady, timestamp:performance.timeOrigin + phaseReady,
          mode:document.documentElement.dataset.backdrop, title:getComputedStyle(document.querySelector('.titlebar')).backgroundColor,
          size:[innerWidth,innerHeight,devicePixelRatio]})""")
        info['launch_ms'] = round(info.pop('timestamp') - launch, 2)
        if key == 'after':
            assert info['mode'] in ('disabled','opaque','mica'), info
        tree = [parent] + parent.children(recursive=True)
        processes = []
        for proc in tree:
            try:
                memory = proc.memory_info()
                processes.append([proc.name(), memory.private, memory.rss])
            except psutil.NoSuchProcess:
                pass
        assert any('webview2' in proc[0].lower() for proc in processes), processes
        info.update(processes=processes, private=sum(p[1] for p in processes), rss=sum(p[2] for p in processes))
        if not index:
            page.screenshot(path=out/(key+'-desktop.png'))
        info['intervals'] = page.evaluate("""async () => {
          const frame=()=>new Promise(requestAnimationFrame), samples=[];
          for(let i=0;i<30;i++){
            await frame();
            const t=performance.now();
            document.querySelector('.menus button').click();
            await frame();
            samples.push(+(performance.now()-t).toFixed(2));
          }
          return samples;
        }""")
        info['p95'] = sorted(info['intervals'])[28]
        page.locator('.menus button').first.click()
        page.wait_for_timeout(400)
        info['lenses'] = page.locator('[data-lens]').count()
        if not index:
            page.screenshot(path=out/(key+'-menu.png'))
        page.get_by_role('button',name='Close menu',exact=True).click()
        page.locator('filter[id^="loreforge-lens-"]').first.wait_for(state='detached')
        print(key,index,{k: v for k,v in info.items() if k not in ('processes','intervals')},flush=True)
        stats['samples'][key].append(info)
        (out/'desktop.json').write_text(json.dumps(stats,indent=2))
        if key == "after":
            page.locator('#app[data-close-pending="false"]').wait_for(state="attached")
        browser.close()
        if key == "after":
            # Require a normal close on a clean test workspace. Cleanup below
            # must never silently turn a timed out shutdown into a passing run.
            assert app.poll() is None, "desktop quit before the close request"
            subprocess.run(['powershell','-NoProfile','-Command',
                f'if (!(Get-Process -Id {app.pid}).CloseMainWindow()) {{ exit 1 }}'],check=True)
            assert app.wait(timeout=8) == 0, "clean close failed"
            info["clean_close"] = True
            print("LF06-013 clean WM_CLOSE passed", index, flush=True)
            (out/'desktop.json').write_text(json.dumps(stats,indent=2))
    finally:
        if app.poll() is None:
            # WM_CLOSE, preserving normal Tauri shutdown. Force only our disposable test process on timeout.
            subprocess.run(['powershell','-NoProfile','-Command',f'(Get-Process -Id {app.pid}).CloseMainWindow()'],check=False)
            try:
                app.wait(timeout=5)
            except subprocess.TimeoutExpired:
                subprocess.run(['taskkill','/PID',str(app.pid),'/T','/F'],check=False)
        time.sleep(.4)

with sync_playwright() as pw:
    for i in range(6):
        for variant in (('after','before') if i % 2 else ('before','after')):
            measure(pw,variant,i)
for variant, samples in stats['samples'].items():
    print(variant, 'first',samples[0]['launch_ms'], 'warm medians',
          {k:statistics.median(s[k] for s in samples[1:]) for k in ('launch_ms','private','rss','p95')})
