from playwright.sync_api import sync_playwright
from pathlib import Path
import json, os
root=Path(__file__).resolve().parents[1]
with sync_playwright() as p:
 b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM_PATH'),args=['--no-sandbox'])
 page=b.new_page(viewport={'width':1440,'height':900},device_scale_factor=1)
 errors=[]; requests=[]
 page.on('pageerror',lambda err:errors.append(str(err)))
 page.on('request',lambda r:requests.append(r.url) if r.url.startswith(('http:','https:')) else None)
 page.goto((root/'index.html').as_uri())
 page.wait_for_timeout(400)
 for m in ['wiki','atlas','vector','timeline','calendar','workspace','settings','onboarding','lab']:
  if m=='lab': page.locator('.menubar [data-action=lab]').click()
  else: page.locator('#modulebar [data-module="'+m+'"]').click()
  page.wait_for_timeout(300)
  page.screenshot(path=str(root/'screenshots'/f'{m}.png'))
  if m=='lab':
   page.locator('#lab-2').scroll_into_view_if_needed();page.wait_for_timeout(180);page.screenshot(path=str(root/'screenshots'/'lab-states.png'))
   page.locator('#lab-3').scroll_into_view_if_needed();page.locator('[data-action=lab-menu]').last.click();page.wait_for_timeout(300);page.screenshot(path=str(root/'screenshots'/'lab-popover.png'));page.keyboard.press('Escape')
  for state in ['empty','loading','error']:
   page.locator('#preview-state').select_option(state);page.wait_for_timeout(210)
   page.screenshot(path=str(root/'screenshots'/f'{m}-{state}.png'))
   assert page.locator('.state-card').count()==1,(m,state)
  page.locator('#preview-state').select_option('normal')
 page.locator('#modulebar [data-module=vector]').click()
 # Geometry: draw a polygon with editor coordinate conversion.
 box=page.locator('#vector-svg').bounding_box()
 def pt(x,y):
  return page.evaluate('([x,y])=>{let s=document.querySelector("#vector-svg"),p=s.createSVGPoint();p.x=x;p.y=y;let q=p.matrixTransform(document.querySelector("#vscene").getScreenCTM());return {x:q.x,y:q.y}}',[x,y])
 def click(x,y): 
  q=pt(x,y);page.mouse.click(q['x'],q['y'])
 def drag(x,y,xx,yy):
  q=pt(x,y);r=pt(xx,yy);page.mouse.move(q['x'],q['y']);page.mouse.down();page.mouse.move(r['x'],r['y'],steps=6);page.mouse.up()
 page.locator('[data-action="vtool:draw"]').click()
 before=page.evaluate('shapes.length')
 for x,y in [(55,420),(115,395),(170,435)]:click(x,y)
 page.locator('[data-action=vector-finish]').click()
 assert page.evaluate('shapes.length')==before+1
 page.locator('[data-action=vector-undo]').click();assert page.evaluate('shapes.length')==before
 page.locator('[data-action=vector-redo]').click();assert page.evaluate('shapes.length')==before+1
 page.locator('[data-action="shape:basin"]').click()
 page.locator('.vector-instrument [data-action="vtool:nodes"]').click();old=page.evaluate('currentShape().points[0]')
 drag(*old,old[0]+20,old[1]+10)
 assert page.evaluate('currentShape().points[0]')!=old
 page.locator('[data-action=vector-undo]').click();assert page.evaluate('currentShape().points[0]')==old
 page.locator('[data-action="vtool:select"]').click();drag(445,190,1200,800)
 assert page.evaluate('shapes.every(s=>s.points.every(p=>p[0]>=0&&p[0]<=800&&p[1]>=0&&p[1]<=460))')
 page.locator('[data-action=vector-delete]').click();page.locator('[data-action=vector-undo]').click()
 page.locator('#modulebar [data-module=wiki]').click();page.locator('[data-action="wiki:edit"]').click()
 page.locator('#article-body').fill('Sample test edit');page.locator('[data-action=wiki-save]').click();assert 'Sample test edit' in page.locator('#article-body').inner_text()
 page.evaluate('localStorage.clear()');page.reload();page.wait_for_timeout(250)
 page.keyboard.press('Control+k');assert page.locator('#command-input').is_visible();page.keyboard.press('Escape')
 page.locator('#left .side-head [data-action=left]').click();page.wait_for_timeout(300);assert page.locator('.left-closed').count()
 page.locator('#right .side-head [data-action=right]').click();page.wait_for_timeout(300)
 page.screenshot(path=str(root/'screenshots'/'wiki-panels-contracted.png'))
 page.locator('#left .side-head [data-action=left]').click();page.locator('#right .side-head [data-action=right]').click()
 page.locator('#preview-state').select_option('error');page.wait_for_timeout(250);page.screenshot(path=str(root/'screenshots'/'wiki-error.png'))
 page.locator('#preview-state').select_option('normal')
 page.set_viewport_size({'width':900,'height':640});page.wait_for_timeout(300);page.screenshot(path=str(root/'screenshots'/'wiki-small.png'))
 print(json.dumps({'errors':errors,'network_requests':requests,'screens':len(list((root/'screenshots').glob('*.png'))),'result':'PASS' if not errors and not requests else 'FAIL'}))
 assert not errors and not requests
 b.close()
