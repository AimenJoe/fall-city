"""Test a built canvas through the public touch entry point."""
import sys,shutil
from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
 wk='webkit' in sys.argv
 b=pw.webkit.launch() if wk else pw.chromium.launch(executable_path=shutil.which("chromium") or pw.chromium.executable_path,args=['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader'])
 p=b.new_page(viewport=dict(width=844,height=390),has_touch=True,is_mobile=True,device_scale_factor=2 if wk else 1)
 errors=[]
 p.on("pageerror",lambda e:errors.append(str(e)))
 p.goto(sys.argv[1])
 def wait(expr):p.wait_for_function('()=>window.fallCityState&&('+expr+')',timeout=60000)
 def state():return p.evaluate('fallCityState')
 def point(x,y):
  a=0 if x<160 else (844 if x>620 else 422)
  return a+(x-a)*scale,y*scale
 def tap(x,y):p.touchscreen.tap(*point(x,y))
 def menu(i):wait('fallCityState.menu==='+str(i))
 menu(1)
 scale=p.locator("canvas").bounding_box()["height"]/390
 assert state()['version']=='0.1.2' and state()['dev']==int('dev' in sys.argv)
 tap(318,267);menu(4)
 tap(422,119);wait('fallCityState.swap===1')
 tap(422,167);wait('fallCityState.size===1')
 tap(422,119);tap(422,167);wait('fallCityState.swap===0&&fallCityState.size===0')
 tap(422,262);menu(1);tap(318,219);menu(0)
 wait("fallCityState.ready")
 tap(736,43);menu(3);tick=state()['tick'];tap(30,200);assert state()['tick']==tick
 tap(422,334);menu(0);tap(783,232);wait("fallCityState.uses===1")
 tap(696,335);wait('fallCityState.y<425');wait('fallCityState.grounded===1')
 for _ in range(6):tap(778,319)
 wait('fallCityState.attack!==255')
 assert p.evaluate('visualViewport.scale')==1
 wait('fallCityState.attack===255')
 tap(709,260);wait('fallCityState.x>180')
 tap(792,43);menu(2)
 tap(422,263);menu(6);tap(422,274);menu(0)
 wait('fallCityState.x===140')
 print('title, settings, map, echo, jump, attack, dodge, confirm OK',flush=True)
 for w,h in [(390,844),(568,320),(844,390)]:
  p.set_viewport_size(dict(width=w,height=h));p.wait_for_function('()=>innerWidth==='+str(w))
 if not wk:
  c=p.context.new_cdp_session(p)
  def fire(kind,*points):c.send('Input.dispatchTouchEvent',dict(type='touch'+kind,touchPoints=[dict(x=point(x,y)[0],y=point(x,y)[1],id=i) for i,(x,y) in enumerate(points)]))
  def hold(x):fire('Start',(x,318))
  def up():fire('End')
  hold(126);wait('fallCityState.x>180');fire('Move',(50,318));wait('fallCityState.vx<0');fire('Cancel');wait('fallCityState.vx===0')
  hold(126);fire('Start',(126,318),(778,319));wait('fallCityState.attack!==255&&fallCityState.vx>0')
  p.evaluate("window.dispatchEvent(new Event('blur'))");wait('fallCityState.vx===0');fire('Cancel')
  print('drag, multitouch, blur, cancel OK',flush=True)
  hold(126)
  for room in (3,4,5):wait('fallCityState.room==='+str(room))
  up()
  for room,n in [(2,1),(6,2)]:
   hold(126);wait('fallCityState.x>320');up();tap(696,335);wait('fallCityState.lifts==='+str(n)+'&&fallCityState.y===242')
   hold(50);wait('fallCityState.room==='+str(room))
   if room==6:wait('fallCityState.flags===7')
   up()
  hold(126);wait('fallCityState.flags===15');up();menu(7)
 assert not errors,errors
 print('OK',state());b.close()
