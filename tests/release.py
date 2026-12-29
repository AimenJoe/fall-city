"""Test a built canvas through the public touch entry point."""
import sys,shutil,time
from playwright.sync_api import sync_playwright
with sync_playwright() as pw:
 wk='webkit' in sys.argv
 b=pw.webkit.launch() if wk else pw.chromium.launch(executable_path=shutil.which("chromium") or pw.chromium.executable_path,args=['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader'])
 p=b.new_page(viewport=dict(width=844,height=390),has_touch=True,is_mobile=True,device_scale_factor=2 if wk else 1)
 errors=[]
 p.on("pageerror",lambda e:errors.append(str(e)))
 p.goto(sys.argv[1])
 if p.locator('a.play').count():
  p.locator('a.play').first.click()
 def wait(expr):
  # Avoid string eval in the game context under the development site's CSP.
  deadline=time.monotonic()+60
  while not p.evaluate('()=>window.fallCityState&&('+expr+')'):
   if time.monotonic()>deadline:raise AssertionError((expr,state()))
   p.wait_for_timeout(12)
 def state():return p.evaluate('fallCityState')
 def point(x,y):
  a=0 if x<320 else (844 if x>620 else 422)
  return a+(x-a)*scale,y*scale
 def tap(x,y):p.touchscreen.tap(*point(x,y))
 # Menus hang from the left edge; the rare pair sits side by side at the foot.
 def restart_menu():
  tap(200,326);menu(6)
 # The loading cover takes taps until the first frame is on screen.
 def menu(i):wait('document.querySelector("#cover.done")&&fallCityState.menu==='+str(i))
 menu(1)
 scale=p.locator("canvas").bounding_box()["height"]/390
 assert state()['version']=='0.1.9' and state()['dev']==int('dev' in sys.argv)
 # Neither edition offers a separate hook mode.
 tap(611,217);p.wait_for_timeout(500)
 assert state()['menu']==1 and p.evaluate('window.fallCityHook===undefined')
 tap(100,250);menu(4)
 tap(100,99);wait('fallCityState.swap===1')
 tap(100,147);wait('fallCityState.size===1')
 tap(100,242);wait('fallCityState.tips===0')
 # Settings must survive a reload. The title menu has no saved run yet.
 p.reload();menu(1);wait('fallCityState.swap===1&&fallCityState.size===1&&fallCityState.tips===0');tap(100,250);menu(4)
 tap(100,99);tap(100,147);wait('fallCityState.swap===0&&fallCityState.size===0')
 tap(100,242);wait('fallCityState.tips===1')
 tap(100,290);menu(1);tap(100,204);menu(0)
 wait('fallCityState.lesson===1')
 tap(783,218);wait('fallCityHook.hanging===1&&!fallCityHook.ground')
 assert state()['uses']==0 and state()['dash']==0
 tap(683,335);wait('!fallCityHook.hanging')
 wait('fallCityHook.ground')
 for n in (1,2,3):
  tap(779,321);wait(f'fallCityHook.chain==={n}')
  wait('fallCityState.attack>=6')
 print('exploration grapple and CEL combo OK',flush=True)
 tap(792,43);menu(2);restart_menu();tap(519,252);menu(0)
 wait('fallCityState.lesson===1')
 wait("fallCityState.ready")
 canvas=p.locator('canvas')
 def frames():
  p.evaluate('()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(()=>done(1)))))')
 def sizes():
  return canvas.evaluate('e=>[e.width,e.height,e.clientWidth,e.clientHeight]')
 # Simulate a late browser toolbar/layout change without another window resize.
 canvas.evaluate("e=>e.style.height='301px'")
 frames()
 small=sizes()
 canvas.evaluate("e=>e.style.removeProperty('height')")
 frames()
 p.set_viewport_size(dict(width=390,height=844))
 frames()
 tick=state()['tick']
 frames()
 print('canvas dimensions',small,'portrait tick delta',state()['tick']-tick,flush=True)
 assert abs(small[1]*small[2]/small[0]-301)<1
 assert state()['tick']==tick and state()['paused']
 p.set_viewport_size(dict(width=844,height=390))
 frames()
 assert not state()['paused'] and state()['vx']==0
 tap(122,282);frames();assert state()['grounded'] and state()['gaze']==0
 tap(736,43);menu(3);tick=state()['tick'];tap(30,200);assert state()['tick']==tick
 tap(100,349);menu(0);tap(707,146);wait("fallCityState.uses===1")
 tap(696,335);wait('fallCityState.y<425');wait('fallCityState.grounded===1')
 for _ in range(6):tap(778,319)
 wait('fallCityState.attack!==255')
 assert p.evaluate('visualViewport.scale')==1
 wait('fallCityState.attack===255')
 tap(709,260);wait('fallCityState.x>180')
 tap(792,43);menu(2)
 restart_menu();tap(519,252);menu(0)
 wait('fallCityState.x===140')
 print('title, settings, map, echo, jump, attack, dodge, confirm OK',flush=True)
 # Keep jump down while steering changes hands. Use large IDs to exercise the
 # f32 bridge and release the old stick only after the new one is pressed.
 def contact(kind,i,x,y):
  px,py=point(x,y)
  canvas.dispatch_event('pointer'+kind,dict(pointerType='touch',pointerId=16777216+i,clientX=px,clientY=py))
 contact('down',1,126,318);wait('fallCityState.lesson===2')
 contact('up',1,126,318);tap(696,335);wait('fallCityState.lesson===3')
 tap(778,319);wait('fallCityState.lesson===0')
 wait('fallCityState.attack===255&&fallCityState.grounded')
 tap(792,43);menu(2);tap(100,140);menu(3);tap(100,349);menu(2)
 # Starting over sits beside the title row. Sliding across or tapping the gap picks neither, and it always asks first.
 kept=state()['x']
 contact('down',4,90,326);contact('move',4,200,326);contact('up',4,200,326)
 tap(152,326);p.wait_for_timeout(300);assert state()['menu']==2
 restart_menu();tap(324,252);menu(2)
 assert state()['x']==kept and state()['lesson']==0
 restart_menu();tap(519,252);menu(0);wait('fallCityState.lesson===1')
 print('starting over asks first OK',flush=True)
 print('interactive guide, settings persistence and pause map return OK',flush=True)
 contact('down',1,87,273);wait('fallCityState.look===-1')
 tap(778,319);wait('fallCityState.attack!==255&&fallCityState.aim===-1&&fallCityState.look===0')
 contact('up',1,87,273);wait('fallCityState.attack===255')
 contact('down',0,696,335);wait('fallCityState.y<420')
 contact('down',1,87,356);tap(778,319)
 wait('fallCityState.attack!==255&&fallCityState.aim===1&&!fallCityState.grounded')
 contact('up',0,696,335);contact('up',1,87,356)
 wait('fallCityState.grounded&&fallCityState.attack===255')
 for x,y,expr in [(778,319,'fallCityState.dashCut&&fallCityState.attack!==255'),(684,335,'!fallCityState.grounded&&fallCityState.vy<0')]:
  contact('down',3,695,244);contact('move',3,x,y);wait(expr)
  contact('up',3,x,y)
  tap(792,43);menu(2);restart_menu();tap(519,252);menu(0)
  wait('fallCityState.x===140')
 print('look, rising and downward cuts, dash slides OK',flush=True)
 contact('down',0,696,335);wait('fallCityState.y<425')
 contact('down',1,126,318);wait('fallCityState.vx>0&&!fallCityState.grounded')
 contact('down',2,50,318);contact('up',1,126,318)
 wait('fallCityState.vx<0')
 contact('up',0,696,335)
 contact('move',2,126,318);wait('fallCityState.vx>0')
 contact('cancel',2,126,318);wait('fallCityState.grounded&&fallCityState.vx===0')
 # Cancelling jump must leave the other finger free to reverse.
 contact('down',0,696,335);contact('down',1,126,318)
 wait('!fallCityState.grounded&&fallCityState.vx>0')
 contact('cancel',0,696,335);contact('move',1,50,318)
 wait('fallCityState.vx<0')
 contact('up',1,50,318);wait('fallCityState.grounded&&fallCityState.vx===0')
 print('jump-first, overlapping thumbs, independent release and cancel OK',flush=True)
 # Look left long enough to fill the echo, turn right, let go of the stick and recall.
 # The body returns, but the way the player is looking must not flip. A dash shows it.
 contact('down',1,50,318);wait('fallCityState.vx<0');contact('up',1,50,318)
 tick=state()['tick'];wait(f'fallCityState.ready&&fallCityState.tick>{tick+100}')
 contact('down',1,126,318);wait('fallCityState.vx>0');contact('up',1,126,318)
 tap(707,146);wait('fallCityState.uses===1')
 tap(709,260);wait('fallCityState.dash>0')
 assert state()['vx']>0,state()
 print('echo keeps the facing after the stick is released OK',flush=True)
 tap(792,43);menu(2);restart_menu();tap(519,252);menu(0)
 for w,h in [(390,844),(568,320),(844,390)]:
  p.set_viewport_size(dict(width=w,height=h));wait('innerWidth==='+str(w))
  # Let the canvas resize and discard the old orientation's pointer IDs
  # before dispatching a new contact to WebKit or Chromium.
  frames()
  assert abs(sizes()[2]-w)<2
 wait('!fallCityState.paused')
 if not wk:
  c=p.context.new_cdp_session(p)
  def fire(kind,*points):c.send('Input.dispatchTouchEvent',dict(type='touch'+kind,touchPoints=[dict(x=point(x,y)[0],y=point(x,y)[1],id=i) for i,(x,y) in enumerate(points)]))
  def hold(x):fire('Start',(x,318))
  def up():fire('End')
  fire("Start",(696,335));wait("fallCityState.y<420")
  fire("Start",(696,335),(126,318));wait("fallCityState.vx>0&&!fallCityState.grounded")
  fire("Move",(696,335),(50,318));wait("fallCityState.vx<0&&!fallCityState.grounded")
  up();wait("fallCityState.grounded&&fallCityState.vx===0")
  hold(126);wait('fallCityState.vx>0')
  p.set_viewport_size(dict(width=390,height=844));frames()
  assert state()['paused']
  p.set_viewport_size(dict(width=844,height=390));frames()
  wait('fallCityState.vx===0');fire('Cancel')
  fire('Start',(122,282));wait('fallCityState.vx>0&&fallCityState.gaze===-1')
  assert state()['grounded']
  fire('Move',(50,354));wait('fallCityState.vx<0&&fallCityState.gaze===1')
  assert state()['grounded']
  up();wait('fallCityState.gaze===0')
  hold(126);wait('fallCityState.vx>0')
  fire('Start',(126,318),(696,335));wait('fallCityState.vx>0&&fallCityState.y<415')
  fire('Move',(50,318),(696,335));wait('fallCityState.vx<0&&!fallCityState.grounded')
  fire('Cancel');wait('fallCityState.grounded===1&&fallCityState.vx===0')
  print('diagonal hold, two-finger running jump, airborne reversal OK',flush=True)
  hold(126);wait('fallCityState.x>180');fire('Move',(50,318));wait('fallCityState.vx<0');fire('Cancel');wait('fallCityState.vx===0')
  hold(126);fire('Start',(126,318),(778,319));wait('fallCityState.attack!==255&&fallCityState.vx>0')
  p.evaluate("window.dispatchEvent(new Event('blur'))");wait('fallCityState.vx===0');fire('Cancel')
  print('drag, multitouch, blur, cancel OK',flush=True)
 else:
  # WebKit has no CDP. Exercise the same route with the DOM pointer bridge.
  def hold(x):contact('down',4,x,318)
  def up():contact('up',4,126,318)
 hold(126)
 wait('fallCityState.room===3')
 # Exercise an actual run, not the isolated training scene. Use the optional
 # route to verify that learned skills follow a checkpoint across reloads.
 skills=(1<<6)|(1<<7)|(1<<8)  # Grip, Throw, Crash
 if 'latch' in sys.argv:
  wait('fallCityState.x>=305');up();wait('fallCityState.vx===0')
  contact('down',1,87,356);wait('fallCityState.gaze===1')
  tap(778,319);wait('fallCityState.holding===1')
  contact('up',1,87,356);wait('fallCityState.gaze===0')
  tap(778,319);wait(f'(fallCityState.moves&{skills})==={skills}')
  assert state()['enemy_hp']==6
  p.reload();menu(1);tap(100,204);menu(0)
  wait('fallCityState.room===3')
  assert state()['moves']&skills==skills and not state()['holding']
  hold(126)
 for room in (4,8):wait('fallCityState.room==='+str(room))
 if 'latch' in sys.argv:
  wait('fallCityState.x>=559');up();wait('fallCityState.vx===0')
  contact('down',0,696,335);wait('fallCityState.y<344')
  contact('down',1,87,356);tap(778,319);wait('fallCityState.flags===17')
  contact('up',0,696,335);contact('up',1,87,356)
  assert state()['uses']==0
  hold(126);wait('fallCityState.room===5');up()
  print('belfry opens without echo OK',flush=True)
 else:
  # The belfry gate stops a plain run. Ring the bell, recall to the gate, and let the echo ring it again.
  wait('fallCityState.x===646&&fallCityState.ready');up()
  assert state()['flags']==1
  hold(50);wait('fallCityState.x<198');up()
  tap(778,319);wait('fallCityState.attack>=5&&fallCityState.attack!==255');tap(707,146);wait('fallCityState.uses===1')
  hold(126);wait('fallCityState.flags===17');wait('fallCityState.room===5')
  up()
  print('belfry opens for the echo OK',flush=True)
 for room,n in [(2,1),(6,2)]:
  # Stop inside the near edge of the pad. A delayed release farther right
  # can draw the gatekeeper's rush before the jump reaches the upper ledge.
  hold(126);wait('fallCityState.x>=298');up();wait('fallCityState.vx===0')
  assert 300<=state()['x']+14<=480,state()
  tap(696,335)
  wait(f'fallCityState.lifts==={n}&&fallCityState.grounded&&fallCityState.y===242')
  hold(50);wait('fallCityState.room==='+str(room))
  if room==6:
   # Lighting the beacon must not walk on through the door beside it.
   wait('fallCityState.flags===23');tick=state()['tick'];wait(f'fallCityState.tick>{tick+60}')
   assert state()['room']==6,state()
  up()
 hold(126);wait('fallCityState.flags===31');up();menu(7)
 key='fallcity.dev.save' if 'dev' in sys.argv else 'fallcity.save'
 def saved():return p.evaluate('k=>localStorage.getItem(k)',key)
 assert 'at=e' in saved() and 'beacon=1' in saved(),saved()
 tap(340,222);menu(6);tap(325,252);menu(7);assert 'at=e' in saved()
 # Finish, reload the page and continue: the run reopens where it last revived.
 tap(537,222);menu(1);p.reload();menu(1)
 p.screenshot(path='tests/continue-smoke.png')
 tap(100,204);menu(0);wait('fallCityState.room===6&&fallCityState.flags===23')
 # The lit beacon opens a way back. Resume at the new checkpoint before
 # entering the market again and keep both the shortcut and the reward.
 hold(50);wait('fallCityState.room===2');up()
 assert 'at=a' in saved(),saved()
 p.reload();menu(1);tap(100,204);menu(0)
 wait('fallCityState.room===2&&fallCityState.flags===23')
 hold(126);wait('fallCityState.room===3');up()
 assert 'at=b' in saved() and state()['flags']==23,saved()
 if 'latch' in sys.argv:
  assert state()['moves']&skills==skills and f'moves={skills}' in saved(),saved()
 print('beacon return, checkpoint change and revisit OK',flush=True)
 # Starting over asks first, and then the old run must not come back.
 tap(792,43);menu(2);tap(93,326);menu(1)
 tap(100,342);menu(6);tap(325,252);menu(1);assert 'at=b' in saved()
 tap(100,342);menu(6);tap(519,252);menu(0);wait('fallCityState.room===2&&fallCityState.flags===0')
 assert saved() is None and state()['moves']==0,saved()
 p.reload();menu(1);tap(100,204);menu(0);wait('fallCityState.room===2&&fallCityState.flags===0')
 print('settings and run survive reload, start over clears it OK',flush=True)
 p.reload();menu(1)
 # Combat training is available in production and leaves the real run alone.
 tap(100,293);menu(8)
 tap(100,137);wait('fallCityState.weapon===1')
 tap(100,181);wait('fallCityState.weapon===2')
 p.reload();menu(1);wait('fallCityState.weapon===2')
 tap(100,293);menu(8);tap(100,92)
 wait('fallCityState.weapon===0')
 tap(100,226);menu(0);wait('fallCityState.scenario===10')
 # The patrols walk in from afar. Meet the first one, lift it and throw it at the
 # second. The gap closes in real time, so a slow runner may restart and try again.
 for _ in range(6):
  contact('down',1,126,352);wait('fallCityState.x>=385')
  tap(778,319);p.wait_for_timeout(150);held=state()['holding']
  contact('up',1,126,352);wait('fallCityState.gaze===0')
  if held:
   tap(778,319);wait('!fallCityState.holding');p.wait_for_timeout(700)
   if state()['moves']&256:break
  tap(792,43);menu(2);restart_menu();tap(519,252);menu(0)
  wait('fallCityState.enemy_hp===11&&fallCityState.x===140')
 assert state()['moves']&(1<<6) and state()['moves']&256 and state()['enemy_hp']<=9,state()
 tap(792,43);menu(2);tap(100,183);menu(8)
 tap(100,137);wait('fallCityState.weapon===1')
 tap(100,226);menu(2);tap(100,94);menu(0)
 wait('fallCityState.windup===7')
 tap(792,43);menu(2);tap(93,326);menu(1)
 assert saved() is None
 print('armory, grab, throw, collision, practice isolation OK',flush=True)
 assert not errors,errors
 print('OK',state());b.close()
