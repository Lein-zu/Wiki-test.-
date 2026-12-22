"""Run from the repository root after build.sh. Compare only the isolated lab."""
import functools
import http.server
import json
import statistics
import threading
from pathlib import Path
from PIL import Image, ImageChops
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[2]
lab = root / 'rust-app/target/phase03'
ref = root / 'design/prototype'
out = root / 'evidence'
out.mkdir(exist_ok=True)
for file in [*ref.glob('*.css'), ref/'modules/modules.css', *ref.glob('assets/*')]:
    assert file.read_bytes() == (lab/file.relative_to(ref)).read_bytes()
servers = []
def serve(path):
    handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(path))
    server = http.server.ThreadingHTTPServer(('127.0.0.1',0),handler)
    servers.append(server)
    threading.Thread(target=server.serve_forever,daemon=True).start()
    return f'http://127.0.0.1:{server.server_port}/'

urls = [serve(ref), serve(lab)]
report = {'pairs':{},'bytes':{str(p.relative_to(lab)):p.stat().st_size for p in lab.rglob('*') if p.is_file()}}
def save():
    (out/'report.json').write_text(json.dumps(report,indent=2))
errors = []
with sync_playwright() as pw:
    browser = pw.chromium.launch(args=['--disable-partial-raster'])
    report['chromium'] = browser.version
    pages = [browser.new_page(viewport={'width':1440,'height':900},device_scale_factor=1) for _ in urls]
    def both(fn):
        for page in pages:
            fn(page)
    def ready(p):
        if p == pages[0]:
            p.evaluate("navigate('lab')")
        else:
            p.wait_for_selector('#app[data-ready]')
        p.wait_for_selector('#lab-4',state='attached')
        return p.evaluate('async()=>{await document.fonts.ready;await new Promise(requestAnimationFrame);return performance.now()}')
    def capture(name):
        images = []
        layouts = []
        for index,p in enumerate(pages):
            p.mouse.move(1,1)
            p.wait_for_timeout(380)
            # Repaint both settled pages completely. Neither page keeps a test style.
            p.evaluate("""async () => {
                const frame = () => new Promise(requestAnimationFrame);
                const root = document.documentElement;
                const original = root.style.opacity;
                root.style.opacity = '0';
                await frame(); await frame();
                root.style.opacity = original;
                await frame(); await frame();
            }""")
            layouts.append(p.evaluate("""() => Array.from(document.querySelectorAll('#app, #app *, #overlay *, #toast'), node => {
                const style=getComputedStyle(node), r=node.getBoundingClientRect();
                return [node.tagName,r.x,r.y,r.width,r.height,style.font,style.backgroundColor,
                    style.color,style.boxShadow,style.padding,style.margin,style.borderRadius,
                    style.opacity,style.transform,style.display,style.visibility];
            })"""))
            path=out/f'{name}-{index}.png'
            p.screenshot(path=path,caret='hide')
            images.append(Image.open(path).convert('RGB'))
        diff=ImageChops.difference(*images)
        count=sum(v for i,v in enumerate(diff.convert('L',matrix=(1,1,1,0)).histogram()) if i)
        if count:
            diff.save(out/f'{name}-diff.png')
        report['pairs'][name]=dict(changed=count,bounds=diff.getbbox(),elements=len(layouts[0]),layout_equal=layouts[0]==layouts[1])
        if layouts[0]!=layouts[1]:
            for a,b in zip(*layouts):
                if a!=b:
                    print('First layout difference',a,b,flush=True)
                    break
        print(name,report['pairs'][name],flush=True)
        save()
    for i,p in enumerate(pages):
        p.on('pageerror',lambda e:errors.append(str(e)))
        p.on('request',lambda req: None if req.url.startswith(tuple(urls)) else errors.append(req.url))
        p.goto(urls[i])
        report[['prototype_first_ms','leptos_first_ms'][i]]=round(ready(p),2)
    capture('normal')
    for block in [1,2,3,4]:
        both(lambda p:p.evaluate("(i)=>document.getElementById('lab-'+i).scrollIntoView({block:'start'})",block))
        capture('block-'+str(block))
    both(lambda p:p.locator('[data-action=gooey]').click())
    capture('expanded')
    both(lambda p:p.locator('[data-action=lab-menu]').last.click())
    capture('menu')
    both(lambda p:p.keyboard.press('Escape'))
    both(lambda p:p.locator('[data-action=lab-dialog]').click())
    capture('dialog')
    both(lambda p:p.keyboard.press('Escape'))
    both(lambda p:p.keyboard.press('Control+k'))
    capture('palette')
    both(lambda p:p.keyboard.press('Escape'))
    for state in ['empty','loading','error','normal']:
        both(lambda p:p.select_option('#preview-state',state))
        both(lambda p:p.evaluate('document.activeElement.blur()'))
        capture(state+'-preview')
    for side in ['left','right']:
        both(lambda p:p.locator('#'+side+' .side-head button').click())
    capture('collapsed')
    for side in ['left','right']:
        both(lambda p:p.locator('#'+side+' .side-head button').click())
    for w,h in [(1120,760),(900,640),(1440,900)]:
        both(lambda p:p.set_viewport_size({'width':w,'height':h}))
        both(lambda p:p.evaluate('document.activeElement.blur()'))
        capture(str(w))
    both(lambda p:p.emulate_media(reduced_motion='reduce'))
    both(lambda p:p.locator('[data-action=lab-seg]').last.click())
    capture('edit-reduced')
    p=pages[1]
    assert p.locator('.segmented .active').inner_text()=='Edit'
    p.fill('[aria-label="Sample input"]','  Élan  ')
    p.select_option('[aria-label="Sample select"]','Draft')
    p.locator('[aria-label="Sample range"]').press('ArrowRight')
    assert p.locator('[aria-label="Sample range"]').input_value()=='64'
    p.locator('.switch').first.click()
    assert not p.locator('.switch input').first.is_checked()
    p.locator('.window-controls [data-action=focus]').click()
    assert p.locator('.left-closed.right-closed').count()==1
    p.locator('.window-controls [data-action=focus]').click()
    assert p.locator('[aria-label="Sample input"]').input_value()=='  Élan  '
    assert p.locator('[aria-label="Sample select"]').input_value()=='Draft'
    p.locator('#left .resize').press('ArrowRight')
    assert p.evaluate("getComputedStyle(document.documentElement).getPropertyValue('--left-width').trim()")== '236px'
    p.locator('#hold-btn').press('Enter')
    assert 'Keyboard confirmation' in p.locator('#toast').inner_text()
    p.keyboard.press('Control+k')
    p.wait_for_selector('#command-input')
    p.fill('#command-input','calendar')
    assert p.locator('.command-list button:not([hidden])').count()==1
    p.keyboard.press('Escape')
    p.wait_for_selector('.dialog',state='detached')
    assert p.evaluate('localStorage.length')==0
    for i,p in enumerate(pages):
        p.emulate_media(reduced_motion='no-preference')
        times=[]
        for _ in range(7):
            p.reload()
            times.append(round(ready(p),2))
        p.wait_for_timeout(400)
        frames=p.evaluate("""async()=>{
          const next=()=>new Promise(requestAnimationFrame), times=[];
          for(let i=0;i<30;i++){
            await next();
            const t=performance.now();
            document.querySelectorAll('.segmented button')[i%2?0:1].click();
            await next();
            times.push(+(performance.now()-t).toFixed(2));
          }
          return times;
        }""")
        cdp=p.context.new_cdp_session(p)
        cdp.send('Performance.enable')
        metrics={item['name']:item['value'] for item in cdp.send('Performance.getMetrics')['metrics']}
        cdp.detach()
        report[['prototype','leptos'][i]]=dict(js_heap_bytes=metrics.get('JSHeapUsedSize'),reload_ms=times,median_ms=statistics.median(times),
            switch_raf_ms=frames,p50=statistics.median(frames),p95=sorted(frames)[28],elements=p.locator('*').count())
    # Fresh browser process trees per subject for the Linux memory sample.
    for i,url in enumerate(urls):
        isolated=pw.chromium.launch()
        single=isolated.new_page(viewport={'width':1440,'height':900})
        single.goto(url)
        if i==0:
            single.evaluate("navigate('lab')")
        single.wait_for_selector('#lab-4',state='attached')
        single.wait_for_timeout(1000)
        session=isolated.new_browser_cdp_session()
        def snapshot():
            return session.send('SystemInfo.getProcessInfo')['processInfo']
        start=sum(x['cpuTime'] for x in snapshot())
        single.wait_for_timeout(5000)
        processes=snapshot()
        rss=[]
        for proc in processes:
            try:
                status=Path('/proc',str(proc['id']),'status').read_text()
                rss.append(int(status.split('VmRSS:')[1].split()[0]))
            except (OSError,IndexError):
                continue
        report[['prototype','leptos'][i]].update(rss_kib=sum(rss) or None,
            processes_sampled=len(rss),cpu_seconds_5s=round(sum(x['cpuTime'] for x in processes)-start,3))
        isolated.close()
    report['errors']=errors
    save()
    print(json.dumps(report))
    browser.close()
for server in servers:
    server.shutdown()
assert not errors and not any(row['changed'] or not row['layout_equal'] for row in report['pairs'].values())
