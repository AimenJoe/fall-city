from functools import partial
from http.server import ThreadingHTTPServer,SimpleHTTPRequestHandler
from pathlib import Path
from threading import Thread
from playwright.sync_api import sync_playwright
import sys,shutil
root=Path(__file__).resolve().parents[1]
server=ThreadingHTTPServer(('127.0.0.1',0),partial(SimpleHTTPRequestHandler,directory=root/'dist'))
Thread(target=server.serve_forever,daemon=True).start()
webkit='webkit' in sys.argv
with sync_playwright() as p:
 b=p.webkit.launch() if webkit else p.chromium.launch(executable_path=shutil.which('chromium'),args=['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader'])
 page=b.new_page(viewport={'width':844,'height':390},has_touch=True,is_mobile=True,device_scale_factor=2)
 errors=[]
 page.on('pageerror',lambda e:errors.append(str(e)))
 page.on('console',lambda e:print(e.type,e.text[:110]) if e.type in ('error','warning') else None)
 page.goto('https://fall-city-playtest.netlify.app/' if 'live' in sys.argv else f'http://127.0.0.1:{server.server_port}/')
 def wait(expr):
  page.wait_for_function("()=>window.fallCityState&&("+expr+")",timeout=45000)
 def state():return page.evaluate('window.fallCityState')
 wait('fallCityState.tick>3')
 print(state());assert state()['version']=='0.1.0' and state()['scenario']==8 and state()['modern']==1
 def tap(code):page.locator('[data-code="'+code+'"]').tap()
 def room(i):
  page.locator('#select').tap()
  page.locator('#rooms button').nth(i-1).tap()
  wait('fallCityState.scenario==='+str(i-1))
 def point(code):
  box=page.locator('[data-code="'+code+'"]').bounding_box()
  return {'x':box['x']+box['width']/2,'y':box['y']+box['height']/2,'id':['KeyD','Space','KeyK','KeyJ'].index(code)}
 def size(w,h):
  page.set_viewport_size({'width':w,'height':h})
  page.wait_for_function('()=>innerWidth==='+str(w))
  for box in page.locator('#bar button,#compare').all():
   q=box.bounding_box()
   assert q and q['x']>=0 and q['y']>=0 and q['x']+q['width']<=w+1 and q['y']+q['height']<=h+1,(w,h,q)
   assert box.evaluate("""b=>{let r=b.getBoundingClientRect();return document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)===b}"""),q
  print('fit',w,h)
 size(844,390)
 page.screenshot(path='/tmp/fc03'+('w' if webkit else 'c')+'.png',scale="css")
 def viewport():
  return page.evaluate('[visualViewport.scale,visualViewport.width,visualViewport.height,innerWidth,innerHeight]')
 original=viewport()
 page.evaluate("""()=>{
   window.samples=[]; window.edges=[];
   for(const name of ['resize','scroll'])visualViewport.addEventListener(name,()=>samples.push([visualViewport.scale,visualViewport.width,visualViewport.height]));
   for(const name of ['pointerdown','pointerup','pointercancel'])document.addEventListener(name,e=>edges.push([name,e.target.dataset.code]),true);
 }""")
 def repeat(selector,count=6):
  q=page.locator(selector).bounding_box()
  for _ in range(count):page.touchscreen.tap(q['x']+q['width']/2,q['y']+q['height']/2)
  assert viewport()==original,(selector,viewport(),original)
 repeat('canvas')
 start=state()['x'];repeat('[data-code=KeyD]');wait(f'fallCityState.x>{start}&&fallCityState.vx===0')
 repeat('[data-code=Space]');wait('fallCityState.grounded===1')
 repeat('[data-code=KeyJ]');repeat('[data-code=KeyK]')
 edges=page.evaluate('edges')
 for key in ['KeyD','Space','KeyJ','KeyK']:
  assert edges.count(['pointerdown',key])==edges.count(['pointerup',key])==6,edges
 page.locator('#select').tap()
 page.locator('#rooms button').last.tap()
 assert page.locator('#rooms').is_hidden()
 assert viewport()==original
 assert all(v==original[:3] for v in page.evaluate('samples'))
 assert page.evaluate("!String(getSelection())")
 print('repeat taps, scale, viewport, edges OK',original)
 room(7)
 wait("document.querySelector('#lesson').innerText.includes('금색 빗금')")
 page.screenshot(path='/tmp/f031lift'+('w' if webkit else 'c')+'.png',scale='css')
 if webkit:
  page.keyboard.down("d");wait("fallCityState.x>320");page.keyboard.up("d");wait("fallCityState.vx===0")
  assert state()["lifts"]==0
  tap("Space");wait("fallCityState.lifts===1 && fallCityState.y===242");print("WebKit pad OK")
 room(9)
 page.locator('#compare').tap();wait('fallCityState.modern===0')
 page.locator('#select').tap();page.locator('#rooms button').nth(9).tap();wait('fallCityState.modern===1')
 print('OLD NEW ok')

 room(1);wait("fallCityState.ready===1");tap("KeyL");wait("fallCityState.uses===1");print("recall OK")
 room(1);tap('KeyJ');wait('fallCityState.attack!==255');print('attack',state())
 wait('fallCityState.attack===255');tap('KeyK');wait('fallCityState.x>180');tap('KeyR');wait('fallCityState.x===140')
 tap('Space');wait('fallCityState.y<425');wait('fallCityState.y===432')
 if not webkit:
  c=page.context.new_cdp_session(page)
  def fire(k,*codes):c.send('Input.dispatchTouchEvent',{'type':k,'touchPoints':[point(x) for x in codes]})
  old=state()['x']
  tap('KeyD');wait(f'fallCityState.x>{old}')
  fire('touchStart','KeyD')
  wait('fallCityState.x>187')
  left=page.locator('[data-code=KeyA]').bounding_box()
  c.send('Input.dispatchTouchEvent',{'type':'touchMove','touchPoints':[dict(x=left['x']+20,y=left['y']+20,id=0)]})
  wait('fallCityState.vx<0')
  fire('touchEnd');wait('fallCityState.vx===0')
  fire('touchStart','KeyD');wait('fallCityState.vx>0')
  page.evaluate("window.dispatchEvent(new Event('blur'))")
  wait('fallCityState.vx===0');fire('touchCancel')
  tap('KeyR');wait('fallCityState.x===140')
  print('drag,release,blur ok')
  fire('touchStart','KeyD','KeyJ');wait('fallCityState.vx>0&&fallCityState.attack!==255');fire('touchEnd')
  print('move + attack OK')
  wait('fallCityState.attack===255');fire('touchStart','KeyD');wait('fallCityState.x>=245');fire('touchEnd');tap('KeyJ');wait('fallCityState.enemy_hp===98');print('touch hit OK')
  tap('KeyR');wait('fallCityState.x===140&&fallCityState.attack===255')
  fire('touchStart','KeyD');fire('touchStart','KeyD','Space')
  wait('fallCityState.x>180&&fallCityState.y<380');print('multi',state())
  fire('touchCancel');wait('fallCityState.y===432')
  x=state()['x'];t=state()['tick'];wait(f'fallCityState.tick>{t+12}');assert x==state()['x']
  room(7);fire('touchStart','KeyD');wait('fallCityState.x>320');fire('touchEnd');tap('Space');wait('fallCityState.lifts===1')
  wait('fallCityState.y===242');print('lift',state())
  fire('touchStart','KeyD')
 size(390,844);size(568,320);size(667,375)
 if not webkit:
  fire('touchCancel')
  assert page.locator('.down').count()==0
  room(8)
  page.locator('#compare').tap();wait('fallCityState.paused===1');t=state()['tick'];tap('Space');assert state()['tick']==t;page.locator('#compare').tap();wait('fallCityState.paused===0');print('map OK')
  wait("document.querySelector('#lesson').innerText.includes('잠겨')")
  fire('touchStart','KeyD');wait('fallCityState.x>500')
  assert state()['lifts']==0 and state()['flags']==0
  fire('touchEnd')
  fire('touchStart','KeyD')
  for r in (3,4):wait('fallCityState.room==='+str(r))
  wait("fallCityState.flags===1 && document.querySelector('#lesson').innerText.includes('활성화')")
  wait('fallCityState.room===5')
  fire('touchEnd')
  for r,n in [(2,1),(6,2)]:
   fire('touchStart','KeyD');wait('fallCityState.x>320');fire('touchEnd');tap('Space');wait('fallCityState.lifts==='+str(n))
   wait('fallCityState.y===242')
   l=page.locator('[data-code=KeyA]').bounding_box()
   c.send('Input.dispatchTouchEvent',{'type':'touchStart','touchPoints':[dict(x=l['x']+20,y=l['y']+20,id=0)]})
   wait('fallCityState.room==='+str(r))
   if r==6:wait('fallCityState.flags===7')
   fire('touchEnd')
  fire('touchStart','KeyD');wait('fallCityState.flags===15');fire('touchEnd')
  print('touch route complete',state())
 for i in [2,3,4,5,6,7,8,9]:room(i)
 assert not errors,errors
 print('mobile passed',b.version)
 b.close()
server.shutdown()
