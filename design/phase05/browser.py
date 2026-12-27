"""Paired release WASM with synthetic workspace IPC. This cannot test DWM."""
import ast
import functools
import http.server
import json
import math
import statistics
import threading
from pathlib import Path

from PIL import Image, ImageChops
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[2]
out = root / 'evidence'
out.mkdir(exist_ok=True)
source = ast.parse((root / 'rust-app/tests/atlas_browser_smoke.py').read_text())
bridge = next(ast.literal_eval(n.value) for n in source.body if isinstance(n, ast.Assign)
              and any(isinstance(t, ast.Name) and t.id == 'bridge' for t in n.targets))
# Only the test page supplies a native response. Force the opaque exterior even
# with the glass path active to isolate the effect on editor and menu pixels.
bridge += """
window.__TAURI_INTERNALS__={};
window.result={backdrop:'opaque',glass:true};
const original = window.__TAURI__.core.invoke;
window.__TAURI__.core.invoke = async (cmd,args) => {
  if(cmd!=='configure_materials') return original(cmd,args);
  if(window.failHost) throw Error('Test bridge unavailable');
  if(!args.enabled) return {backdrop:'disabled',glass:false};
  if(window.waitHost) await new Promise(resolve=>window.resumeHost=resolve);
  return window.result;
};
window.lensUrls = new Set();
window.mapEncodes = 0;
// The map renderer owns other PNG blobs. Count only canvas-encoded lens maps.
const maps=new WeakSet(), encode=HTMLCanvasElement.prototype.toBlob;
HTMLCanvasElement.prototype.toBlob=function(done,...args) {
  window.mapEncodes++;
  return encode.call(this, blob=>{ if(blob) maps.add(blob); done(blob); }, ...args);
};
const make=URL.createObjectURL.bind(URL), revoke=URL.revokeObjectURL.bind(URL);
URL.createObjectURL=b=>{const u=make(b);if(maps.has(b))lensUrls.add(u);return u;};
URL.revokeObjectURL=u=>{lensUrls.delete(u);revoke(u);};
"""
csp = json.loads((root/'rust-app/src-tauri/tauri.conf.json').read_text())['app']['security']['csp']
class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header('Content-Security-Policy', csp)
        super().end_headers()
    def log_message(self,*args):
        pass

server = http.server.ThreadingHTTPServer(('127.0.0.1',0),
    functools.partial(Handler,directory=root/'paired'))
threading.Thread(target=server.serve_forever,daemon=True).start()
base = f'http://127.0.0.1:{server.server_port}/'
report = {'errors': [], 'requests': []}

def open_page(browser,key,errors=None):
    page = browser.new_page(viewport={'width':1440,'height':900},device_scale_factor=1)
    page.add_init_script(bridge)
    page.set_default_timeout(6000)
    if errors is None:
        errors=report['errors']
    page.on('pageerror',lambda e:errors.append(str(e)))
    page.on('console',lambda m:print(m.text,flush=True) if m.type=='error' else None)
    page.on('request',lambda r:report['requests'].append(r.url)
            if not r.url.startswith((base,'blob:')) else None)
    page.goto(base+key+'/')
    ready(page,key)
    return page

def ready(page,key):
    page.locator('html[data-bench-ready]').wait_for(state='attached')
    if key == 'after':
        page.locator('html[data-backdrop="opaque"]').wait_for(state='attached')
    return round(page.evaluate('phaseReady'),2)

def sample(browser,key):
    page = open_page(browser,key)
    first = ready(page,key)
    page.wait_for_timeout(450)
    durations = page.evaluate("""async()=>{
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
    modules = page.evaluate("""async()=>{
      const frame=()=>new Promise(requestAnimationFrame), samples=[];
      for(let i=0;i<30;i++){
        await frame();
        const t=performance.now();
        document.querySelectorAll('.modulebar button')[i%2 ? 0 : 6].click();
        await frame();
        samples.push(+(performance.now()-t).toFixed(2));
      }
      return samples;
    }""")
    page.locator('.menus button').first.click()
    if key=='after':
        page.wait_for_selector('.dialog[data-lens]')
    page.wait_for_timeout(500)
    session=browser.new_browser_cdp_session()
    def processes():
        return session.send('SystemInfo.getProcessInfo')['processInfo']
    start=sum(p['cpuTime'] for p in processes())
    page.wait_for_timeout(5000)
    rss,pss=[],[]
    procs=processes()
    for proc in procs:
        try:
            stats=Path('/proc',str(proc['id']),'smaps_rollup').read_text()
            rss.append(int(stats.split('Rss:')[1].split()[0]))
            pss.append(int(stats.split('Pss:')[1].split()[0]))
        except (OSError,IndexError):
            continue
    assert rss
    # Take the process-tree sample before repeated reloads can retain old WASM heaps.
    cdp=page.context.new_cdp_session(page)
    cdp.send('Performance.enable')
    metrics={m['name']:m['value'] for m in cdp.send('Performance.getMetrics')['metrics']}
    cdp.detach()
    times = []
    for _ in range(7):
        page.reload()
        times.append(ready(page,key))
    info=dict(js_heap_bytes=metrics['JSHeapUsedSize'],first_ms=first,reload_ms=times,median_ms=statistics.median(times),
              menu_ms=durations,menu_p95=sorted(durations)[28],switch_ms=modules,
              switch_p95=sorted(modules)[28],rss_kib=sum(rss),pss_kib=sum(pss),
              processes=len(rss),cpu_seconds_5s=round(sum(p['cpuTime'] for p in procs)-start,3))
    print(key,info,flush=True)
    return info

def save():
    (out/'materials.json').write_text(json.dumps(report,indent=2))

def lifecycle(browser):
    page=open_page(browser,'after')
    def quiet():
        page.locator('filter[id^="loreforge-lens-"],[data-lens]').first.wait_for(state='detached')
        assert page.evaluate('lensUrls.size') == 0
    def click(name):
        page.get_by_role('button',name=name,exact=True).click()
    def mode(name):
        page.locator(f'html[data-backdrop="{name}"]').wait_for(state='attached')
    def host(state):
        page.evaluate("""s=>{window.result=s; window.dispatchEvent(new Event('focus'));}""",state)
    def capture(name):
        page.mouse.move(2,2)
        page.wait_for_timeout(330)
        page.screenshot(path=out/(name+'.png'))
    def compare(name,selector):
        page.wait_for_selector(selector+'[data-lens]')
        capture(name+'-glass')
        rect=page.locator(selector).bounding_box()
        assert page.evaluate('lensUrls.size') >= 1
        host({'backdrop':'opaque','glass':False})
        quiet()
        capture(name+'-solid')
        assert rect==page.locator(selector).bounding_box()
        a,b=[Image.open(out/(name+'-'+suffix+'.png')).convert('RGB') for suffix in ('glass','solid')]
        diff=ImageChops.difference(a,b)
        diff.save(out/(name+'-delta.png'))
        bounds=diff.getbbox()
        print(name,'diff',bounds,'rect',rect,flush=True)
        # Blink can requantize antialiased edges when compositing starts.
        # Retain the unmodified diff, count every outside pixel and bound both
        # the channel error and the affected area independently of geometry.
        x,y=math.floor(rect['x']),math.floor(rect['y'])
        u,v=math.ceil(rect['x']+rect['width']),math.ceil(rect['y']+rect['height'])
        red,green,blue=diff.split()
        maximum=ImageChops.lighter(ImageChops.lighter(red,green),blue)
        inside=maximum.crop((x,y,u,v))
        assert inside.getextrema()[1] > 2
        exterior=maximum.copy()
        exterior.paste(0,(x,y,u,v))
        changed=a.width*a.height-exterior.histogram()[0]
        excess=exterior.getextrema()[1]
        report[name]=dict(bounds=bounds,rect=rect,outside_pixels=changed,outside_max=excess,
                          inside_max=inside.getextrema()[1])
        print(name,report[name],flush=True)
        assert excess <= 2 and changed < a.width*a.height*.002
        host({'backdrop':'opaque','glass':True})
    page.wait_for_timeout(400)
    quiet()
    click('File')
    compare('menu','.production-command .dialog')
    click('Close menu')
    quiet()
    for name in ('Help','Edit'):
        click(name)
        page.wait_for_selector('.dialog[data-lens]')
        click('Close menu')
        quiet()
    for name in ('View','Commands'):
        if name=='View':
            click(name)
        else:
            page.locator('.command-key').click()
        page.wait_for_selector('.dialog')
        page.wait_for_timeout(150)
        quiet()
        click('Close menu')
    click('File')
    page.wait_for_selector('.dialog[data-lens]')
    click('Open Wiki')
    page.locator('.modulebar button.active').filter(has_text='Wiki').wait_for()
    quiet()
    # The CSS disclosure test uses a synthetic native acknowledgment only.
    host({'backdrop':'mica','glass':True})
    mode('mica')
    assert page.evaluate("""getComputedStyle(document.body).backgroundColor==='rgba(0, 0, 0, 0)' &&
         getComputedStyle(document.querySelector('.titlebar')).backgroundColor.includes('0.92')""")
    page.evaluate("window.failHost=true;window.dispatchEvent(new Event('focus'))")
    mode('unavailable')
    assert page.evaluate("getComputedStyle(document.querySelector('.titlebar')).backgroundColor==='rgb(250, 248, 251)'")
    page.evaluate("window.failHost=false")
    host({'backdrop':'opaque','glass':True})
    mode('opaque')
    # Supply the original Sere Basin art through the raster tile IPC contract.
    # Only this visual check replaces the smoke fixture's one-pixel white tile.
    page.evaluate("""async()=>{
      const img=new Image();
      img.src='assets/basin-map.svg';
      await img.decode();
      const tiles=new Map();
      const invoke=window.__TAURI__.core.invoke;
      window.__TAURI__.core.invoke=async(cmd,args)=>{
        if(cmd==='atlas_open'){
          const entry=await invoke(cmd,args);
          entry.map.title='Sere Basin';
          entry.map.raster={width:1000,height:720};
          return entry;
        }
        if(cmd!=='atlas_tile') return invoke(cmd,args);
        const {x,y,z}=args, k=2**z, key=[x,y,z].join('/');
        if(!tiles.has(key)){
          const canvas=document.createElement('canvas');
          canvas.width=Math.min(256,Math.ceil(1000/k)-256*x);
          canvas.height=Math.min(256,Math.ceil(720/k)-256*y);
          canvas.getContext('2d').drawImage(img,-256*x,-256*y,1000/k,720/k);
          tiles.set(key,Uint8Array.from(atob(canvas.toDataURL().split(',')[1]),s=>s.charCodeAt(0)));
        }
        return tiles.get(key).slice().buffer;
      };
    }""")
    click('Atlas')
    page.get_by_label('Map',exact=True).select_option('a'*32)
    page.wait_for_selector('.atlas-svg')
    page.wait_for_timeout(500)
    dismiss=page.get_by_role('button',name='Dismiss message',exact=True)
    if dismiss.is_visible() and dismiss.is_enabled():
        dismiss.click()
    compare('instruments','.map-tools.floating')
    click('Zoom in')
    click('Fit map')
    page.wait_for_selector('.map-tools[data-lens]')
    for option in [{'forced_colors':'active'},{'reduced_motion':'reduce'}]:
        page.emulate_media(**option)
        mode('disabled')
        quiet()
        page.emulate_media(forced_colors='none',reduced_motion='no-preference')
        page.wait_for_selector('.map-tools[data-lens]')
    click('Wiki')
    quiet()
    click('Settings')
    click('Accessibility')
    switch=page.get_by_role('checkbox',name='Opaque surfaces')
    switch.evaluate('e=>e.click()')
    mode('disabled')
    quiet()
    page.reload()
    mode('disabled')
    click('Settings')
    click('Accessibility')
    assert switch.is_checked()
    switch.evaluate('e=>e.click()')
    mode('opaque')
    page.evaluate("window.waitHost=true;window.dispatchEvent(new Event('focus'))")
    assert page.evaluate('!!window.resumeHost')
    switch.evaluate('e=>e.click()')
    page.evaluate("window.waitHost=false;window.resumeHost()")
    mode('disabled')
    quiet()
    switch.evaluate('e=>e.click()')
    mode('opaque')
    click('File')
    page.wait_for_selector('.dialog[data-lens]')
    encodes=page.evaluate('mapEncodes')
    click('Close menu')
    quiet()
    page.evaluate("""async () => {
      for(let i=0;i<40;i++){
        document.querySelector('.menus button').click();
        await new Promise(requestAnimationFrame);
        document.querySelector('.dialog header button').click();
        await new Promise(requestAnimationFrame);
      }
    }""")
    page.wait_for_timeout(350)
    quiet()
    report['repeated_menu_encodes']=page.evaluate('mapEncodes')-encodes
    assert report['repeated_menu_encodes']==0
    # LF06-021. Hold one encoder and issue 40 replacements against that
    # surface. Superseded sizes should not allocate new canvases or URLs.
    report["resize_encodes"] = page.evaluate("""async () => {
        const {attachLens} = await import('./assets/phase05/lens.js');
        const target = document.createElement('div'), cache = new Map();
        document.body.append(target);
        const original = HTMLCanvasElement.prototype.toBlob;
        const calls = [];
        let release;
        HTMLCanvasElement.prototype.toBlob = function(done, ...args) {
            calls.push(this.width);
            if (calls.length === 1) release = () => original.call(this, done, ...args);
            else original.call(this, done, ...args);
        };
        let dispose;
        try {
            for (let i=0; i<=40; i++) {
                dispose?.();
                dispose=attachLens(target, 100+i, 48, cache);
            }
            const blocked = calls.length;
            release();
            for(let i=0; !target.dataset.lens && i<120; i++)
                await new Promise(requestAnimationFrame);
            return [blocked,calls.length,Boolean(target.dataset.lens)];
        } finally {
            dispose?.();
            HTMLCanvasElement.prototype.toBlob=original;
            target.remove();
        }
    }""")
    assert report["resize_encodes"] == [1,2,True], report["resize_encodes"]
    quiet()
    report['lifecycle']='passed'

try:
    with sync_playwright() as pw:
        report['samples']={'before':[], 'after':[]}
        for i in range(3):
            for name in (['before','after'] if i%2==0 else ['after','before']):
                browser=pw.chromium.launch()
                report['chromium']=browser.version
                report['samples'][name].append(sample(browser,name))
                browser.close()
                save()
        for name,rows in report['samples'].items():
            report[name]={k:statistics.median(row[k] for row in rows)
                          for k,v in rows[0].items() if isinstance(v,(int,float))}
        save()
        browser=pw.chromium.launch()
        # Reproduce the prior dismissal issue separately with a real pointer click.
        report['baseline_dismissal_errors']=[]
        page=open_page(browser,'before',report['baseline_dismissal_errors'])
        page.wait_for_timeout(400)
        page.screenshot(path=out/'previous.png')
        page.get_by_role('button',name='File',exact=True).click()
        page.get_by_role('button',name='Close menu',exact=True).click()
        page.wait_for_timeout(100)
        page.close()
        page=open_page(browser,'after')
        page.wait_for_timeout(400)
        page.screenshot(path=out/'current.png')
        pixels=[Image.open(out/(f+'.png')).convert('RGB') for f in ('previous','current')]
        report['opaque_delta']=ImageChops.difference(*pixels).getbbox()
        page.close()
        try:
            lifecycle(browser)
        except Exception:
            for i,ctx in enumerate(browser.contexts):
                for page in ctx.pages:
                    page.screenshot(path=out/f'failure-{i}.png')
                    print(page.evaluate('''() => [document.documentElement.dataset.backdrop, lensUrls.size,
                          document.querySelectorAll('[data-lens]').length, document.activeElement.tagName]'''))
            raise
        browser.close()
        assert not report['opaque_delta'] and not report['errors'] and not report['requests'], report
finally:
    save()
    server.shutdown()
