"""Exercise the actual production entry point with touch, then play A → B → C → D → A → E."""
import sys,shutil
from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=shutil.which("chromium"),args=['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader'])
 p=b.new_page(viewport=dict(width=844,height=390),has_touch=True,is_mobile=True)
 errors=[]
 p.on("pageerror",lambda e:errors.append(str(e)))
 p.goto(sys.argv[1])
 def wait(expr):p.wait_for_function('()=>window.fallCityState&&('+expr+')',timeout=45000)
 def state():return p.evaluate('fallCityState')
 def tap(k):p.locator('[data-code='+k+']').tap()
 def select():p.locator('#select').tap()
 wait('fallCityState.ready')
 assert state()['version']=='0.1.0' and state()['dev']==0 and state()['room']==2
 assert p.locator('#compare').is_hidden()
 select();wait('fallCityState.paused');tick=state()['tick'];tap('Space');assert state()['tick']==tick
 select();wait('!fallCityState.paused');tap('KeyL');wait('fallCityState.uses===1')
 c=p.context.new_cdp_session(p)
 def hold(key):
  q=p.locator('[data-code='+key+']').bounding_box()
  c.send('Input.dispatchTouchEvent',dict(type='touchStart',touchPoints=[dict(x=q['x']+22,y=q['y']+22,id=0)]))
 def up():c.send('Input.dispatchTouchEvent',dict(type='touchEnd',touchPoints=[]))
 hold('KeyD')
 for room in (3,4,5):wait('fallCityState.room==='+str(room))
 up()
 for room,n in [(2,1),(6,2)]:
  hold('KeyD');wait('fallCityState.x>320');up();tap('Space');wait('fallCityState.lifts==='+str(n)+'&&fallCityState.y===242')
  hold('KeyA');wait('fallCityState.room==='+str(room))
  if room==6:wait('fallCityState.flags===7')
  up()
 hold('KeyD');wait('fallCityState.flags===15');up()
 assert not errors,errors
 print('release OK',state());b.close()
