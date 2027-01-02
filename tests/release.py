"""Test a built canvas through the public touch entry point."""
import sys,shutil,time
from contextlib import contextmanager
from playwright.sync_api import sync_playwright
KEY='fallcity.dev.save' if 'dev' in sys.argv else 'fallcity.save'
pages=[]
# A failure leaves the screen it stopped on, so a run on another machine can still be read.
@contextmanager
def picture():
 try:yield
 except BaseException:
  path='tests/failed-'+('dev' if 'dev' in sys.argv else 'production')+'.png'
  if pages:pages[-1].screenshot(path=path);print('stopped here:',path,flush=True)
  raise
with sync_playwright() as pw,picture():
 wk='webkit' in sys.argv
 b=pw.webkit.launch() if wk else pw.chromium.launch(executable_path=shutil.which("chromium") or pw.chromium.executable_path,args=['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader'])
 p=b.new_page(viewport=dict(width=844,height=390),has_touch=True,is_mobile=True,device_scale_factor=2 if wk else 1)
 pages.append(p);errors=[]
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
 last=[0,0]
 def press(x,y):last[:]=x,y;p.touchscreen.tap(x,y)
 def tap(x,y):press(*point(x,y))
 # The game reports where each menu row is, so rows can move without breaking this test.
 # A label that is gone fails here and says which rows are on screen instead.
 def rows():return p.evaluate('fallCityRows')
 def row(name):
  found=rows();assert name in found,(name,sorted(found),state()['menu'])
  r=found[name];c=p.locator('canvas').bounding_box()
  return [c['x']+r['x']*c['width'],c['y']+r['y']*c['height'],r['w']*c['width'],r['h']*c['height']]
 # A second tap near the first, right after the screen changed, is dropped as a double tap.
 # Presses that follow a change of screen therefore land well away from the last one.
 def pick(name):
  x,y,w,h=row(name)
  press(max((x+w*k for k in (.15,.5,.85)),key=lambda at:abs(at-last[0])),y+h/2)
 # A new run starts in the city. The rooms are tested from a run saved in the hall, as a late-game
 # save would open, on a device that has learned nothing yet. The next page writes that itself
 # before the game starts: the old page still runs until the reload, and a skill it learns in
 # its last frames would put back the lessons erased here.
 p.add_init_script('''(()=>{const seed=sessionStorage.getItem('seed');if(!seed)return;
  sessionStorage.removeItem('seed');const [run,text]=JSON.parse(seed),kept=run.replace('save','settings');
  localStorage.setItem(run,text);
  localStorage.setItem(kept,(localStorage.getItem(kept)||'v=1\\n').replace(/^learned=.*\\n?/m,''))})()''')
 def start_over():
  p.evaluate("seed=>sessionStorage.setItem('seed',JSON.stringify(seed))",[KEY,'v=3\nchapter=5\nat=a\n'])
  p.reload();menu(1);pick('이어하기');menu(0);wait('fallCityState.room===2&&fallCityState.x===140')
 # The loading cover takes taps until the first frame is on screen.
 def menu(i):wait('document.querySelector("#cover.done")&&fallCityState.menu==='+str(i))
 menu(1)
 scale=p.locator("canvas").bounding_box()["height"]/390
 assert state()['version']=='0.2.1' and state()['dev']==int('dev' in sys.argv)
 # Neither edition offers a separate hook mode.
 tap(611,217);p.wait_for_timeout(500)
 assert state()['menu']==1 and p.evaluate('window.fallCityHook===undefined')
 pick('설정');menu(4)
 pick('공격과 점프 위치');wait('fallCityState.swap===1')
 pick('터치 버튼 크기');wait('fallCityState.size===1')
 pick('플레이 안내');wait('fallCityState.tips===0')
 # Settings must survive a reload. The title menu has no saved run yet.
 p.reload();menu(1);wait('fallCityState.swap===1&&fallCityState.size===1&&fallCityState.tips===0');pick('설정');menu(4)
 pick('공격과 점프 위치');pick('터치 버튼 크기');wait('fallCityState.swap===0&&fallCityState.size===0')
 pick('플레이 안내');wait('fallCityState.tips===1')
 # Only the development edition has the stand-in for a longer language.
 assert ('긴 이름 보기' in rows())==('dev' in sys.argv)
 pick('돌아가기');menu(1);pick('탐험 시작');menu(0)
 wait('fallCityState.room===9&&fallCityState.lesson===0')
 canvas=p.locator('canvas')
 def finger(kind,i,x,y):
  canvas.dispatch_event('pointer'+kind,dict(pointerType='touch',pointerId=16777216+i,clientX=x,clientY=y))
 def contact(kind,i,x,y):finger(kind,i,*point(x,y))
 # Optional pump checkpoint in this isolated browser. The two routes into the market
 # have different clues. Neither is a condition for the east reflector.
 if 'east' in sys.argv:
  clue='chart' if 'attic' in sys.argv else 'ticket'
  seed=f'v=3\nline=1\nchapter=5\nat=g\nbell=13\nslip=1\nshortcut=1\ngate=1\nwon=d\nlent=1\ndrained=1\nability=1\n{clue}=1\n'
  p.evaluate("seed=>sessionStorage.setItem('seed',JSON.stringify(seed))",[KEY,seed])
  def resume():
   p.reload();menu(1);pick('이어하기');menu(0)
   wait('fallCityState.ready&&fallCityState.y===2792')
  def field(value):
   wait(f"(localStorage.getItem('{KEY}')||'').split('\\n').includes('{value}')")
  def right(to):
   contact('down',1,126,318);wait(f'fallCityState.x>={to}')
   contact('up',1,126,318);wait('fallCityState.vx===0&&fallCityState.grounded')
  def elapse(count):
   wait(f"fallCityState.tick>={state()['tick']+count}")
  resume()
  contact('down',1,126,318);wait('fallCityState.x>410')
  contact('down',2,683,335);wait('fallCityState.x>553')
  contact('up',1,126,318);contact('up',2,683,335)
  wait('fallCityState.y===2752&&fallCityState.grounded&&fallCityState.vx===0')
  elapse(96)
  right(697)
  tap(791,116);elapse(6);tap(707,146)
  field('east=lit');elapse(40)
  right(701);tap(791,116);field('east=bag')
  resume();field('east=bag')
  right(433);tap(791,116);field('east=sent')
  resume();field('east=sent');field('drained=1');field(clue+'=1')
  assert not errors,errors
  print('east mirror, parcel, restore and',clue,'OK')
  pages.clear()
  b.close()
  sys.exit(0)
 wait('fallCityState.grounded')
 # Land alone, then cross the upper gallery and walk back below it.
 assert state()['y']==1152 and state()['x']==74 and not state()['dialogue'],state()
 assert p.evaluate('k=>localStorage.getItem(k)',KEY) is None
 contact('down',1,126,318);wait('fallCityState.x>=320')
 wait('fallCityState.x>=430&&fallCityState.grounded&&fallCityState.y===1152')
 wait('fallCityState.y===1632&&fallCityState.grounded')
 if 'latch' not in sys.argv:
  # Take the lower sorting lane, then jump at the end to inspect the quay.
  wait('fallCityState.x>=830')
  contact('down',2,683,335);wait('fallCityState.x>=960');contact('up',2,683,335)
  wait('fallCityState.grounded&&fallCityState.x>=1530')
  contact('down',2,683,335);wait('fallCityState.x>=1740');contact('up',2,683,335)
  wait('fallCityState.grounded&&fallCityState.y===1432&&fallCityState.x>=1810')
  wait('fallCityState.x>=2325')
  wait('fallCityState.grounded&&fallCityState.y===1432')
  assert not state()['dialogue']
 contact('up',1,126,318)
 contact('down',1,42,318);wait('fallCityState.y===2112&&fallCityState.grounded');contact('up',1,42,318)
 # The trail alone cannot write a diary entry.
 tap(792,43);menu(2);pick('지도');menu(3)
 assert '길잡이의 일기' not in rows()
 pick('돌아가기');menu(2);pick('계속하기');menu(0)
 # Pass the guest, return, and hold up to talk. Walking by must not grab the line.
 contact('down',1,126,318);wait('fallCityState.x>=362');contact('up',1,126,318)
 wait('fallCityState.vx===0')
 contact('down',1,42,318);wait('fallCityState.x<=219');contact('up',1,42,318)
 wait('fallCityState.vx===0')
 assert 110<state()['x']<275
 # Interaction belongs to its own pointer. Cancellation cannot open the counter.
 contact('down',8,791,116);contact('cancel',8,791,116)
 p.wait_for_timeout(180);assert state()['x']>110
 contact('down',1,96,318)
 contact('down',8,791,116);contact('move',1,101,318);contact('up',8,791,116)
 def glove(n):wait(f"(localStorage.getItem('{KEY}')||'').includes('glove={n}')")
 def conversation(outcome):
  wait('fallCityState.dialogue===1')
  tick=state()['tick']
  wait('fallCityState.read')
  assert state()['tick']==tick
  # Capture the very first closed frame, before another input or physics tick.
  p.evaluate("""key=>{window.closedRecord=null;function sample(){
   if(fallCityState.dialogue)requestAnimationFrame(sample);
   else window.closedRecord=[fallCityState.tick,localStorage.getItem(key)];
  }requestAnimationFrame(sample)}""",KEY)
  press(666,256)
  wait('window.closedRecord!==null')
  first,record=p.evaluate("closedRecord")
  assert first==tick+1 and outcome in record,(first,tick,outcome,record)
 contact('up',1,101,318);conversation('glove=1');glove(1)
 def ride():
  tap(791,116)
  wait('fallCityState.y===1632&&fallCityState.grounded')
 def stop_at(x):
  left=state()['x']>x
  key=42 if left else 126
  contact('down',1,key,318);wait('fallCityState.x'+('<=' if left else '>=')+str(x))
  contact('up',1,key,318);wait('fallCityState.vx===0&&fallCityState.grounded')
 stop_at(89);ride()
 # Take the upper inspection walk directly on the return visit.
 contact('down',1,126,318);wait('fallCityState.x>=820')
 contact('down',2,683,335);wait('fallCityState.x>=960');contact('up',2,683,335)
 wait('fallCityState.grounded&&fallCityState.x>=1130')
 contact('down',2,683,335);wait('fallCityState.x>=1310');contact('up',2,683,335)
 wait('fallCityState.grounded&&fallCityState.y===1432&&fallCityState.x>=1480')
 contact('down',2,683,335);wait('fallCityState.x>=1710');contact('up',2,683,335)
 wait('fallCityState.grounded&&fallCityState.y===1432&&fallCityState.x>=1810')
 wait('fallCityState.x>=2325')
 contact('up',1,126,318);wait('fallCityState.y===1432&&fallCityState.grounded&&fallCityState.vx===0')
 tap(791,116);glove(3)
 contact('down',1,42,318);wait('fallCityState.y===2112&&fallCityState.grounded');contact('up',1,42,318)
 stop_at(195)
 tap(791,116);conversation('handing=1');glove(4)
 wait('Math.abs(fallCityState.x-152)<=1')
 at_desk=state()['tick']
 wait(f'fallCityState.tick>{at_desk}+290')
 ride()
 stop_at(720)
 stop_at(544)
 assert 486 <= state()["x"] <= 558,state()
 assert state()['y']==1632
 tap(791,116)
 conversation('glove=4')
 wait('fallCityState.x===500')
 here=state()['x'];contact('down',1,42,318);wait(f'fallCityState.x<{here}-40');contact('up',1,42,318)
 p.wait_for_timeout(300);here=state()['x'];p.wait_for_timeout(300)
 assert state()['x']==here and 'glove=4' in p.evaluate('k=>localStorage.getItem(k)',KEY)
 contact('down',1,42,318)
 def checkpoint(n):wait(f"(localStorage.getItem('{KEY}')||'').includes('chapter={n}')")
 checkpoint(2)
 contact('up',1,42,318)
 # Let the whole accident play. No modal appears until we reach Naru and ask.
 # Catch a full idle bounce even if the hero has landed again at the end.
 p.evaluate("""() => {
   window.drift=null;
   window.watchFloor=true;
   requestAnimationFrame(function check() {
     if (!window.watchFloor) return;
     const s=fallCityState;
     if (s.y!==1632 || !s.grounded || s.dialogue) window.drift ??= {...s};
     requestAnimationFrame(check);
   })
 }""")
 end=state()['tick'];wait(f'fallCityState.tick>{end}+400')
 drift=p.evaluate('()=>{window.watchFloor=false;return window.drift}')
 assert not drift and state()['y']==1632 and not state()['dialogue'],(drift,state())
 contact('down',1,42,318);wait('fallCityState.y===2112&&fallCityState.grounded');contact('up',1,42,318)
 stop_at(195)
 assert not state()['dialogue']
 p.reload();menu(1);pick('이어하기');menu(0);wait('fallCityState.room===9&&fallCityState.grounded&&fallCityState.tick>=2')
 print('gloves, the pulled line and resume OK',flush=True)
 assert not state()['dialogue']
 if state()['x']<110:stop_at(194)
 tap(791,116)
 # A report survives reload, stops time and consumes its own controls.
 wait('fallCityState.dialogue===1')
 stopped=state()['tick']
 contact('down',11,721,334);contact('cancel',11,721,334)
 wait('fallCityState.read')
 press(420,110);p.wait_for_timeout(250)
 assert state()['dialogue']==1 and state()['tick']==stopped
 press(720,335);wait('fallCityState.dialogue===2&&fallCityState.read')
 press(580,335);wait('fallCityState.dialogue===1&&fallCityState.read')
 press(720,335);wait('fallCityState.dialogue===2')
 wait('fallCityState.read')
 press(720,335);wait('fallCityState.dialogue===3')
 wait('fallCityState.read')
 press(720,335);wait('fallCityState.dialogue===4')
 wait('fallCityState.read')
 press(720,335);wait('fallCityState.dialogue===0&&fallCityState.tick>'+str(stopped))
 assert state()['attack']==255 and state()['grounded'] and not state()['dash']
 wait(f"(localStorage.getItem('{KEY}')||'').includes('report=0')")
 print('report, cancel, previous, close and no leaked attack OK',flush=True)
 # A held thumb never swaps the city for the old hall.
 contact('down',7,87,273);wait('fallCityState.look===-1');assert state()['room']==9
 contact('up',7,87,273);wait('fallCityState.gaze===0')
 # Walking and jumping were already learned before filing.
 assert state()['lesson'] not in (1,2),state()
 tap(792,43);menu(2);pick('안내 마치기');menu(0);wait('fallCityState.lesson===0')
 tap(792,43);menu(2);assert '안내 마치기' not in rows();pick('첫 화면');menu(1)
 p.reload();menu(1);pick('이어하기');menu(0);wait('fallCityState.room===9&&fallCityState.grounded&&fallCityState.tick>=2')
 assert state()['lesson']==0 and state()['dialogue']==0,state()
 # The returned glove and the filed report survive a real reload.
 tap(792,43);menu(2);pick('지도');menu(3)
 pick('길잡이의 일기');wait("'뒷장' in fallCityRows")
 def visible_dialogue():
  # A live dialogue flag alone missed an invisible replay behind the journal.
  # Find the continuous warm upper border of the dialogue box on the rendered page.
  import base64
  png=base64.b64encode(p.screenshot()).decode()
  visible=p.evaluate("""async png=>{
    const bytes=Uint8Array.from(atob(png), c=>c.charCodeAt(0));
    const image=await createImageBitmap(new Blob([bytes],{type:'image/png'}));
    const ctx=document.createElement('canvas').getContext('2d');
    ctx.canvas.width=300;ctx.canvas.height=10;
    const s=Math.min(image.width/960,image.height/540);
    ctx.drawImage(image,image.width/2-300*s,image.height/2+52*s,600*s,10*s,0,0,300,10);
    const pixels=ctx.getImageData(0,0,300,10).data;
    for(let y=0;y<10;y++){
      let warm=0;
      for(let x=0;x<300;x++){
        const i=(300*y+x)*4;
        if(pixels[i]>120 && pixels[i]>pixels[i+2]+50) warm++;
      }
      if(warm>240)return true;
    }
    return false;
  }""",png)
  assert visible,'dialogue input active but no visible dialogue frame'
 # Replay a discovered report without firing the station event again.
 frozen=state()['tick']
 pick('신고 다시 보기');wait('fallCityState.dialogue===1&&fallCityState.read')
 visible_dialogue()
 press(420,110);p.wait_for_timeout(200)
 assert state()['dialogue']==1
 press(666,256);wait('fallCityState.dialogue===0')
 assert state()['tick']==frozen and state()['menu']==3
 fixed=[row(k) for k in ('도시 지도','앞장','뒷장')]
 pick('뒷장');wait("!('신고 다시 보기' in fallCityRows)")
 assert fixed==[row(k) for k in ('도시 지도','앞장','뒷장')]
 pick('앞장');wait("'신고 다시 보기' in fallCityRows")
 pick('도시 지도');wait("'길잡이의 일기' in fallCityRows")
 pick('돌아가기');menu(2);pick('계속하기');menu(0)
 assert state()['attack']==255 and state()['grounded']
 print('journal, return from map and lessons after the report OK',flush=True)
 contact('down',1,126,318);wait('fallCityState.x>=360')
 wait('fallCityState.x>=520&&fallCityState.grounded&&fallCityState.y===2112')
 # Now there is a reason to go: the brick is cut on the way out, not before.
 wait('fallCityState.x>=590&&fallCityState.grounded');tap(779,321)
 wait('fallCityState.x>=1430');contact('up',1,126,318)
 wait('fallCityState.vx===0')
 assert 'chapter=2' in p.evaluate("k=>localStorage.getItem(k)",KEY)
 tap(791,116);conversation('chapter=3');checkpoint(3)
 contact('down',1,126,318);assert state()['room']==9
 tap(709,260);wait('fallCityState.x>=1640')
 def reach_bell():
  contact('down',2,683,335);wait('fallCityState.x>=1750');contact('up',2,683,335)
  contact('up',1,126,318);wait('fallCityState.grounded')
  if state()['x']>1810:
   contact('down',1,42,318);wait('fallCityState.x<=1770');contact('up',1,42,318)
 reach_bell()
 wait(f"(localStorage.getItem('{KEY}')||'').includes('bell=')")
 assert not state()['flags']&3
 contact('down',1,42,318);wait('fallCityState.x<=1115');contact('up',1,42,318)
 contact('down',2,683,335);wait('fallCityState.y<2025');contact('up',2,683,335)
 wait('fallCityState.grounded&&fallCityState.y<2060')
 contact('down',7,87,273);wait('fallCityState.look===-1')
 tap(779,321);wait('fallCityState.flags&2');contact('up',7,87,273)
 wait(f"(localStorage.getItem('{KEY}')||'').includes('transfer=1')")
 assert 'ticket=1' not in p.evaluate('k=>localStorage.getItem(k)',KEY)
 assert not state()['flags']&1
 contact('down',1,126,318);wait('fallCityState.x>=1640')
 reach_bell()
 checkpoint(4)
 p.reload();menu(1);pick('이어하기');menu(0);wait('fallCityState.room===9&&fallCityState.x>1700&&fallCityState.grounded')
 wait(f"(localStorage.getItem('{KEY}')||'').includes('transfer=1')")
 assert 'ticket=1' not in p.evaluate('k=>localStorage.getItem(k)',KEY)
 assert not state()['ready'] and not state()['uses']
 contact('down',1,126,318);wait('fallCityState.flags&16')
 wait('fallCityState.x>=2880');contact('up',1,126,318)
 assert state()['room']==9 and state()['enemy_hp']>0 and not state()['uses'] and not p.evaluate('fallCityHook.hooks')
 print('gallery, market, return ticket and gatekeeper without echo or borrowed hook OK',flush=True)
 start_over()
 # The hook flies where the stick points: straight up to the rail.
 contact('down',1,87,273);wait('fallCityState.look===-1')
 tap(783,218);wait('fallCityHook.hanging===1&&!fallCityHook.ground')
 contact('up',1,87,273)
 assert state()['uses']==0 and state()['dash']==0
 tap(683,335);wait('!fallCityHook.hanging')
 wait('fallCityHook.ground')
 for n in (1,2,3):
  tap(779,321);wait(f'fallCityHook.chain==={n}')
  wait('fallCityState.attack>=6')
 print('exploration grapple and CEL combo OK',flush=True)
 start_over()
 wait('fallCityState.lesson===1')
 wait("fallCityState.ready")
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
 pick('돌아가기');menu(0);tap(707,146);wait("fallCityState.uses===1")
 tap(696,335);wait('fallCityState.y<425');wait('fallCityState.grounded===1')
 for _ in range(6):tap(778,319)
 wait('fallCityState.attack!==255')
 assert p.evaluate('visualViewport.scale')==1
 wait('fallCityState.attack===255')
 tap(709,260);wait('fallCityState.x<80')
 start_over()
 wait('fallCityState.x===140')
 print('title, settings, map, echo, jump, attack, dodge, confirm OK',flush=True)
 # Keep jump down while steering changes hands. Use large IDs to exercise the
 # f32 bridge and release the old stick only after the new one is pressed.
 contact('down',1,126,318);wait('fallCityState.lesson===2')
 contact('up',1,126,318);tap(696,335);wait('fallCityState.lesson===3')
 tap(778,319);wait('fallCityState.lesson===0')
 wait('fallCityState.attack===255&&fallCityState.grounded')
 tap(792,43);menu(2);pick('지도');menu(3);pick('돌아가기');menu(2)
 # Pause holds nothing that erases the run, and a finger that slides off a row picks nothing.
 assert not {'처음부터','처음부터 시작','다시 시작'}&set(rows()),rows()
 x,y,w,h=row('첫 화면');low=[row(n) for n in rows()];low=max(a+c for a,b,c,d in low if abs(b-y)<1)
 finger('down',4,x+w/2,y+h/2)
 for kind in ('move','up'):finger(kind,4,low+150*scale,y+h/2)
 press(low+53*scale,y+h/2);p.wait_for_timeout(300);assert state()['menu']==2
 # A double tap on the way back is one press. The second must not leave through the title row beneath it.
 pick('조작 안내');menu(9)
 X,Y,W,H=row('돌아가기');top,end=max(y,Y),min(y+h,Y+H);left,right=max(x,X),min(x+w,X+W)
 assert top<end and left<right,'the way back no longer covers the title row'
 for kind in ('down','up','down','up'):finger(kind,5,(left+right)/2,(top+end)/2)
 menu(2);p.wait_for_timeout(700);assert state()['menu']==2,state()
 pick('계속하기');menu(0)
 start_over();wait('fallCityState.lesson===1')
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
  start_over()
  wait('fallCityState.x===140')
 # Hold up from takeoff. Observe every presented airborne frame, including the descent.
 p.evaluate('''() => {window.airLook=[];const poll=()=>{const s=fallCityState;
 if(!s.grounded)airLook.push([s.tick,s.gaze,s.look]);else if(airLook.length)return;
 requestAnimationFrame(poll)};poll()}''')
 contact('down',1,87,273);contact('down',0,696,335)
 wait('airLook.length>0&&fallCityState.grounded')
 contact('up',0,696,335)
 assert p.evaluate('airLook.every(a=>a[2]===0)&&airLook.some(a=>a[1]===-1)'),p.evaluate('airLook')
 wait('fallCityState.look===-1')
 contact('up',1,87,273);wait('fallCityState.gaze===0')
 print('ground-only look, rising and downward cuts, dash slides OK',flush=True)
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
 # The body returns, but the way the player is looking must not flip. An evade without
 # the stick shows it: the body backs away from where it looks.
 contact('down',1,50,318);wait('fallCityState.vx<0');contact('up',1,50,318)
 tick=state()['tick'];wait(f'fallCityState.ready&&fallCityState.tick>{tick+100}')
 contact('down',1,126,318);wait('fallCityState.vx>0');contact('up',1,126,318)
 tap(707,146);wait('fallCityState.uses===1')
 tap(709,260);wait('fallCityState.dash>0')
 assert state()['vx']<0,state()
 print('echo keeps the facing after the stick is released OK',flush=True)
 start_over()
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
  p.reload();menu(1);pick('이어하기');menu(0)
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
 def saved():return p.evaluate('k=>localStorage.getItem(k)',KEY)
 assert 'at=e' in saved() and 'beacon=1' in saved(),saved()
 pick('다시 시작');menu(6);pick('취소');menu(7);assert 'at=e' in saved()
 # Finish, reload the page and continue: the run reopens where it last revived.
 pick('첫 화면');menu(1);p.reload();menu(1)
 p.screenshot(path='tests/continue-smoke.png')
 pick('이어하기');menu(0);wait('fallCityState.room===6&&fallCityState.flags===23')
 # The lit beacon opens a way back. Resume at the new checkpoint before
 # entering the market again and keep both the shortcut and the reward.
 hold(50);wait('fallCityState.room===2');up()
 assert 'at=a' in saved(),saved()
 p.reload();menu(1);pick('이어하기');menu(0)
 wait('fallCityState.room===2&&fallCityState.flags===23')
 hold(126);wait('fallCityState.room===3');up()
 assert 'at=b' in saved() and state()['flags']==23,saved()
 if 'latch' in sys.argv:
  assert state()['moves']&skills==skills and f'moves={skills}' in saved(),saved()
 print('beacon return, checkpoint change and revisit OK',flush=True)
 # Starting over asks first, and then the old run must not come back.
 tap(792,43);menu(2);pick('첫 화면');menu(1)
 pick('처음부터');menu(6);pick('취소');menu(1);assert 'at=b' in saved()
 pick('처음부터');menu(6);pick('처음부터 시작');menu(0);wait('fallCityState.room===9&&fallCityState.flags===0')
 assert saved() is None and state()['moves']==0,saved()
 p.reload();menu(1);pick('탐험 시작');menu(0);wait('fallCityState.room===9&&fallCityState.flags===0')
 print('settings and run survive reload, start over clears it OK',flush=True)
 start_over()
 # Weapons change from pause, stay on the device and leave the run alone.
 def armory():
  tap(792,43);menu(2);pick('무기와 기술');menu(8)
 armory()
 pick('창');wait('fallCityState.weapon===1')
 pick('망치');wait('fallCityState.weapon===2')
 p.reload();menu(1);wait('fallCityState.weapon===2')
 pick('이어하기');menu(0);armory()
 pick('검');wait('fallCityState.weapon===0')
 pick('창');wait('fallCityState.weapon===1')
 pick('돌아가기');menu(2);pick('계속하기');menu(0)
 wait('fallCityState.windup===7')
 tap(792,43);menu(2);pick('첫 화면');menu(1)
 assert 'at=a' in saved()
 print('armory from pause OK',flush=True)
 assert not errors,errors
 print('OK',state());b.close()
