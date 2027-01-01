#!/usr/bin/env python3
"""Run the real built macroquad application in Chromium, using observed game state."""
from functools import partial
from http.server import ThreadingHTTPServer, SimpleHTTPRequestHandler
from pathlib import Path
from threading import Thread
from picture import picture
from playwright.sync_api import sync_playwright
import os
import shutil

ROOT = Path(__file__).resolve().parents[1]
class Handler(SimpleHTTPRequestHandler):
    def log_message(self, *_): pass
server=ThreadingHTTPServer(("127.0.0.1",0),partial(Handler,directory=ROOT/"dist"))
Thread(target=server.serve_forever,daemon=True).start()
with sync_playwright() as p,picture('desktop') as watch:
    browser=watch(p.chromium.launch(executable_path=os.environ.get("CHROMIUM_BIN") or shutil.which("chromium"),args=["--no-sandbox","--use-angle=swiftshader","--enable-unsafe-swiftshader","--ignore-gpu-blocklist"]))
    page=browser.new_page(viewport={"width":960,"height":540})
    page.on("response",lambda r:print("bad response",r.url[:100]) if r.status>=400 else None)
    errors=[]
    page.on("console",lambda m: print("console",m.type,m.text,flush=True))
    page.on("pageerror",lambda e: print("page error",e,flush=True))
    page.on("pageerror",lambda e:errors.append(str(e)))
    page.on("console",lambda m: errors.append(m.text) if m.type=="error" or any(s in m.text.lower() for s in ("version mismatch","missed function","panic")) else None)
    page.add_init_script("""window.padButtons=Array(17).fill(false);window.padAxes=[0,0,0,0];Object.defineProperty(navigator,'getGamepads',{value:()=>[{index:0,id:'Synthetic test pad',connected:true,mapping:'standard',buttons:window.padButtons.map(pressed=>({pressed,value:pressed?1:0})),axes:window.padAxes}]});""")
    page.goto(f"http://127.0.0.1:{server.server_port}")
    def wait(expr):
        page.wait_for_function("() => window.fallCityState && ("+expr+")",timeout=15000)
    def state(): return page.evaluate("window.fallCityState")
    def press(k): page.keyboard.press(k,delay=50)
    # A new run starts in the city. The rooms are tested from a run saved in the hall.
    hall="v=3\nchapter=5\nat=a\n"
    wait("fallCityState.menu===1");page.evaluate("t=>localStorage.setItem('fallcity.dev.save',t)",hall)
    page.reload();wait("fallCityState.menu===1");page.locator("#glcanvas").focus()
    press("Enter");wait("fallCityState.menu===0&&fallCityState.room===2&&fallCityState.tick>2")
    for key,sign in [('ArrowUp',-1),('ArrowDown',1)]:
        page.keyboard.down(key);wait(f'fallCityState.gaze==={sign}');assert state()['grounded'];page.keyboard.up(key);wait('fallCityState.gaze===0')
    page.evaluate("padAxes[1]=-1");wait('fallCityState.gaze===-1')
    page.evaluate("padAxes[1]=1");wait('fallCityState.gaze===1')
    page.evaluate("padAxes[1]=0");wait('fallCityState.gaze===0')
    page.keyboard.down("ArrowUp");press("j");wait("fallCityState.aim===-1&&fallCityState.attack!==255");page.keyboard.up("ArrowUp")
    wait("fallCityState.attack===255")
    page.evaluate("padAxes[1]=-1;padButtons[2]=true");wait("fallCityState.attack!==255&&fallCityState.aim===-1")
    page.evaluate("padAxes[1]=0;padButtons[2]=false")
    press("1");wait("fallCityState.scenario===0")
    page.locator("#glcanvas").focus()
    print("boot",state())
    page.keyboard.down("d")
    wait("fallCityState.x>=245")
    page.keyboard.up("d")
    wait("fallCityState.x>=245")
    press("j")
    wait("fallCityState.enemy_hp===98")
    wait("fallCityState.attack===255")
    assert state()["enemy_hp"]==98,state()
    print("move and real attack",state())
    press("r");wait("fallCityState.enemy_hp===99 && fallCityState.x===140")
    page.keyboard.down("d");page.keyboard.down("Space");wait("fallCityState.y<390&&fallCityState.vx>0")
    page.keyboard.up("d");page.keyboard.down("a");wait("!fallCityState.grounded&&fallCityState.vx<0")
    page.keyboard.up("a");page.keyboard.up("Space")
    wait("fallCityState.y===432")
    press("r");wait("fallCityState.x===140&&fallCityState.grounded")
    press("k");wait("fallCityState.x<80");wait("fallCityState.dash===0")
    print("jump and dash",state())
    press("ArrowUp");assert state()["windup"]==5;press("]");wait("fallCityState.windup===6")
    print("immediate tuning",state())
    # Inject a standard gamepad snapshot; this exercises browser plugin + action mapping,
    # not the physical device driver.
    press("r");wait("fallCityState.x===140")
    page.evaluate("padAxes[0]=1;padButtons[0]=true")
    wait("fallCityState.y<400&&fallCityState.vx>0")
    page.evaluate("padAxes[0]=-1");wait("!fallCityState.grounded&&fallCityState.vx<0")
    page.evaluate("padAxes[0]=0")
    page.evaluate("padButtons[0]=false")
    wait("fallCityState.y===432")
    # The pad holds to aim and hooks on release. The jump above lands wherever real time
    # leaves it, and close to a wall a level line lets go within a few ticks. Start over
    # from the fixed spot and aim up, where the line holds until it is told to let go.
    press("r");wait("fallCityState.x===140&&fallCityState.grounded")
    page.evaluate("padAxes[1]=-1;padButtons[3]=true");page.wait_for_timeout(250)
    assert page.evaluate("fallCityHook.hooks===0&&fallCityHook.hanging===0")
    page.evaluate("padButtons[3]=false")
    wait("fallCityHook.hanging===1&&fallCityState.windup===6")
    page.evaluate("padAxes[1]=0")
    press("[");wait("fallCityState.windup===5")
    print("synthetic browser gamepad",state())
    for number,hp in [(2,4),(3,4),(4,3),(5,20),(6,11)]:
        press(str(number));wait(f"fallCityState.scenario==={number-1}&&fallCityState.enemy_hp==={hp}")
    press("5");wait("fallCityState.scenario===4")
    page.keyboard.down("d");wait("fallCityState.phase===1");page.keyboard.up("d")
    page.screenshot(path=str(ROOT/"tests/boss-smoke.png"))
    wait("fallCityState.phase===2")
    print("boss tell to active",state())
    press("r");wait("fallCityState.hp===6&&fallCityState.x===140")
    press("1");wait("fallCityState.scenario===0")
    # Resize narrow mobile-landscape viewport: actual canvas still renders, no state loss.
    page.set_viewport_size({"width":844,"height":390});prior=state()["tick"];wait(f"fallCityState.tick>{prior}")
    page.screenshot(path=str(ROOT/"tests/mobile-smoke.png"))
    # A saved run resumes by keyboard, and practice never touches it.
    page.set_viewport_size({"width":960,"height":540})
    def saved(): return page.evaluate("localStorage.getItem('fallcity.dev.save')")
    def ticks(n):
        tick=state()["tick"];wait(f"fallCityState.tick>{tick+n}")
    def reopen(text):
        page.evaluate("t=>localStorage.setItem('fallcity.dev.save',t)",text)
        page.reload();wait("fallCityState.menu===1");page.locator("#glcanvas").focus()
    run="ability=1\nat=d\ndeaths=2\ngate=1\nseen=abcdf\nchapter=5\nv=3\nwon=bc\n"
    # The counter report handles keyboard and gamepad before combat input.
    reopen("v=3\nchapter=2\nline=1\nreport=1\nat=g\n")
    press("Enter");wait("fallCityState.menu===0&&fallCityState.grounded")
    ticks(30);assert not state()['dialogue']
    if state()["x"]<110:
        page.keyboard.down("d");wait("fallCityState.x>=175");page.keyboard.up("d")
    page.keyboard.down("ArrowUp");wait("fallCityState.dialogue===1");page.keyboard.up("ArrowUp")
    wait("fallCityState.read")
    press("Enter");wait("fallCityState.dialogue===2&&fallCityState.read")
    press("ArrowUp");wait("fallCityState.dialogue===1&&fallCityState.read")
    page.evaluate("padButtons[0]=true");wait("fallCityState.dialogue===2")
    page.evaluate("padButtons[0]=false")
    wait("fallCityState.read")
    page.evaluate("padButtons[1]=true")
    page.wait_for_timeout(250)
    page.evaluate("padButtons[1]=false")
    assert state()['dialogue']==2 and state()['paused']
    page.evaluate("padButtons[9]=true");wait("fallCityState.dialogue===0&&!fallCityState.paused")
    page.evaluate("padButtons[9]=false")
    wait("fallCityState.tick>135")
    assert state()['attack']==255 and state()['grounded'] and not state()['dash']
    reopen(run)
    press("Enter");wait("fallCityState.room===5&&fallCityState.flags===17&&fallCityState.deaths===2&&fallCityState.enemy_hp>0")
    press("1");wait("fallCityState.scenario===0")
    press("8");wait("fallCityState.scenario===7&&fallCityState.room===2")
    page.keyboard.down("d");wait("fallCityState.room===3");page.keyboard.up("d")
    press("r");wait("fallCityState.room===2")
    assert saved()==run,saved()
    print("resume and separate practice",state())
    # Resuming with left already held stays in the corridor until the key is released once.
    reopen("ability=1\nat=a\ngate=1\nseen=abcdef\nshortcut=1\nchapter=5\nv=3\nwon=bcd\n")
    page.keyboard.down("a");press("Enter");wait("fallCityState.menu===0&&fallCityState.x===0")
    ticks(40);assert state()["room"]==2,state()
    page.keyboard.up("a");ticks(3)
    page.keyboard.down("a");wait("fallCityState.room===5");page.keyboard.up("a")
    print("resume with a held direction",state())
    # Damaged text falls back to a new run instead of stopping the game.
    reopen("\u0000=\nat=zz\nv=?")
    press("Enter");wait("fallCityState.menu===0&&fallCityState.room===9&&fallCityState.flags===0")
    wait("fallCityState.grounded")
    # Standing still on the gallery never starts the counter scene.
    assert state()["y"]==1352
    wait("fallCityState.tick>280")
    press("k");press("i");press("l");ticks(6)
    assert state()["x"]==74 and not state()["dash"] and not state()["uses"],state()
    page.evaluate("padAxes[1]=-1;padButtons[3]=true;padButtons[1]=true")
    ticks(30)
    page.evaluate("padAxes[1]=0;padButtons[3]=false;padButtons[1]=false")
    ticks(6)
    assert state()["room"]==9 and state()["x"]==74 and page.evaluate("fallCityHook.hooks===0")
    page.evaluate("padAxes[0]=1;padButtons[0]=true")
    wait("!fallCityState.grounded&&fallCityState.vx>0")
    page.evaluate("padAxes[0]=0;padButtons[0]=false")
    print("station locks, keyboard and synthetic gamepad OK")
    # A browser that refuses storage still lets the run go on.
    page.add_init_script("Storage.prototype.setItem=Storage.prototype.getItem=Storage.prototype.removeItem=()=>{throw new DOMException('blocked','SecurityError')}")
    page.reload();wait("fallCityState.menu===1");page.locator("#glcanvas").focus()
    # Accept and initial movement can land in one frame. The focused run wins.
    page.evaluate("""() => {
        const c = document.querySelector('#glcanvas');
        for (const code of ['Enter','KeyD'])
            c.dispatchEvent(new KeyboardEvent('keydown',{code,key:code==='Enter'?'Enter':'d',bubbles:true}));
    }""")
    wait("fallCityState.menu===0 && fallCityState.room===9")
    page.keyboard.up("Enter")
    wait("fallCityState.x>285");page.keyboard.up("d")
    page.screenshot(path=str(ROOT/"tests/storage-smoke.png"))
    print("damaged and blocked storage",state())
    page.close()
    # Exploration owns both the save and the CEL rope.
    page=browser.new_page(viewport={"width":960,"height":540})
    page.on("pageerror",lambda e:errors.append(str(e)))
    page.goto(f"http://127.0.0.1:{server.server_port}");wait("document.querySelector('#cover.done')&&fallCityState.menu===1")
    page.locator("#glcanvas").focus()
    # The lab is the last row, one step up from the first, and keeps the focus on return.
    def navigate(key):
        # Sample both the press and the neutral state even on a slow GPU.
        for event in (page.keyboard.down, page.keyboard.up):
            event(key)
            page.evaluate("() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)))")
    navigate("ArrowUp");navigate("Enter")
    wait("fallCityState.menu===5")
    navigate("Escape");wait("fallCityState.menu===1")
    navigate("Enter");wait("fallCityState.menu===5")
    navigate("Escape");wait("fallCityState.menu===1")
    # A close look at the city map pans with the arrows. One more press at its foot steps down
    # to the choices, so the way back can be picked without a mouse.
    reopen("");wait("document.querySelector('#cover.done')")
    navigate("Enter");wait("fallCityState.menu===0&&fallCityState.room===9")
    navigate("p");wait("fallCityState.menu===3")
    navigate("ArrowRight");navigate("Enter")
    page.keyboard.down("ArrowDown");page.wait_for_timeout(2500);page.keyboard.up("ArrowDown")
    navigate("ArrowDown");navigate("ArrowLeft");navigate("Enter");wait("fallCityState.menu===0")
    print("close map returns by keyboard OK")
    reopen(hall);wait("document.querySelector('#cover.done')");before=saved()
    page.mouse.click(150,282)
    def hook(expr):
        page.wait_for_function("() => window.fallCityHook && ("+expr+")",timeout=15000)
    hook("fallCityHook.tick>20&&fallCityHook.ground===1&&fallCityHook.hp===6")
    # Pause and resume the sole CEL hero without changing the pose bridge.
    assert page.evaluate("!('costume' in fallCityHook) && Number.isInteger(fallCityHook.pose)")
    page.mouse.click(898,56)
    hook("fallCityHook.paused===1")
    press("Enter")
    hook("fallCityHook.tick>32&&!fallCityHook.paused")
    # A tap goes where the keys point, holds without the key, and jump releases the same tether.
    page.keyboard.down("ArrowUp");press("i");hook("fallCityHook.hanging===1&&fallCityHook.ground===0")
    page.keyboard.up("ArrowUp")
    assert state()['dash']==0 and state()['uses']==0
    press("Space");hook("fallCityHook.hanging===0&&fallCityHook.vy<0")
    page.screenshot(path=str(ROOT/"tests/hook-smoke.png"))
    # Holding the button aims in slow time and shoots only on release.
    hook("fallCityHook.ground===1||fallCityHook.tick>900")
    def pace():
        page.wait_for_timeout(300)
        return page.evaluate("""() => new Promise(done => {const tick=fallCityHook.tick,from=performance.now();
            setTimeout(() => done((fallCityHook.tick-tick)*1000/60/(performance.now()-from)), 400)})""")
    shots=page.evaluate("fallCityHook.hooks")
    page.keyboard.down("i");slow=pace()
    assert slow<0.75 and page.evaluate("fallCityHook.hooks")==shots,slow
    page.keyboard.up("i");hook(f"fallCityHook.hooks>{shots}")
    # Losing the window drops the aim: no late shot, and time runs again.
    press("Space");page.wait_for_timeout(200);shots=page.evaluate("fallCityHook.hooks")
    page.keyboard.down("i");page.wait_for_timeout(200);page.evaluate("dispatchEvent(new Event('blur'))")
    free=pace();page.keyboard.up("i");page.wait_for_timeout(400)
    assert free>slow and page.evaluate("fallCityHook.hooks")==shots,(slow,free)
    print("aim in slow time",round(slow,2),round(free,2))
    press("Escape");hook("fallCityHook.paused===1");held=page.evaluate("fallCityHook.tick")
    page.wait_for_timeout(300);assert page.evaluate("fallCityHook.tick")==held
    press("Enter");hook(f"fallCityHook.paused===0&&fallCityHook.tick>{held}")
    assert saved()==before,saved()
    reopen(run)
    wait("document.querySelector('#cover.done')")
    navigate("Enter")
    wait("fallCityState.menu===0&&fallCityState.room===5&&fallCityState.deaths===2")
    hook("fallCityHook.hooks===0&&fallCityHook.hp===fallCityState.hp")
    assert saved()==run, saved()
    print("unified CEL exploration and checkpoint return OK")
    # Practice lives in the lab. Lift the nearer patrol and throw it at the second, then
    # leave: what was learned there never reaches the saved run. The gap closes in real
    # time, so a slow runner may start the scene again.
    page.keyboard.press("Escape");wait("fallCityState.menu===2")
    page.mouse.click(300,452);wait("fallCityState.menu===5")
    page.mouse.click(476,365);wait("fallCityState.menu===0&&fallCityState.scenario===10")
    for _ in range(6):
        for key in "ds": page.keyboard.down(key)
        wait("fallCityState.x>=385")
        press("j");page.wait_for_timeout(150);held=state()["holding"]
        for key in "ds": page.keyboard.up(key)
        wait("fallCityState.gaze===0")
        if held:
            press("j");wait("!fallCityState.holding");page.wait_for_timeout(700)
            if state()["moves"]&256: break
        press("r");wait("fallCityState.enemy_hp===11&&fallCityState.x===140")
    assert state()["moves"]&(1<<6) and state()["moves"]&256 and state()["enemy_hp"]<=9,state()
    assert saved()==run,saved()
    print("grab, throw, collision, practice isolation OK")
    page.close()
    # A laptop with a touch screen starts in the touch layout. A real mouse must still press
    # the first menu, while a tap and the emulated click after it stay one touch.
    page=browser.new_page(viewport={"width":960,"height":540},has_touch=True)
    page.on("pageerror",lambda e:errors.append(str(e)))
    page.goto(f"http://127.0.0.1:{server.server_port}")
    wait("document.querySelector('#cover.done')&&fallCityState.menu===1&&fallCityState.touch===1")
    page.mouse.click(150,282);wait("fallCityState.menu===0&&fallCityState.touch===0")
    cdp=page.context.new_cdp_session(page)
    def tap(x,y):
        cdp.send("Input.synthesizeTapGesture",{"x":x,"y":y,"gestureSourceType":"touch"})
        page.wait_for_timeout(600)
    tap(888,60);assert state()["menu"]==2 and state()["touch"]==1,state()
    tap(150,130);assert state()["menu"]==0 and state()["touch"]==1,state()
    page.mouse.click(888,60);wait("fallCityState.menu===2&&fallCityState.touch===0")
    print("mouse on a touch laptop",state())
    # The development edition has a row more than production, so rows are found by name.
    def spot(name):
        r=page.evaluate("window.fallCityRows")[name];c=page.locator("canvas").bounding_box()
        return c["x"]+150,c["y"]+(r["y"]+r["h"]/2)*c["height"]
    # Touch-only settings come and go with the hand in use. The press that brings them
    # was aimed at the old rows, so it picks nothing. Hidden values are kept.
    page.mouse.click(*spot("설정"));wait("fallCityState.menu===4")
    tap(150,269);assert state()["menu"]==4 and state()["touch"]==1 and state()["swap"]==0,state()
    tap(150,269);wait("fallCityState.swap===1")
    # Confirming from the keyboard drops the touch-only row. It must not turn the sound off instead.
    def quiet(): return "quiet=1" in (page.evaluate("localStorage.getItem('fallcity.dev.settings')") or "")
    press("Enter");wait("fallCityState.touch===0");page.wait_for_timeout(400)
    assert state()["menu"]==4 and state()["swap"]==1 and not quiet(),state()
    press("Enter");page.wait_for_timeout(400);assert quiet()
    press("Enter");page.wait_for_timeout(400);assert not quiet()
    tap(*spot('돌아가기'));assert state()["menu"]==4 and state()["touch"]==1,state()
    page.mouse.click(*spot('돌아가기'));wait("fallCityState.touch===0");page.wait_for_timeout(400)
    assert state()["menu"]==4 and state()["swap"]==1,state()
    # The stand-in for a longer language stretches every row, and the rows still answer.
    page.mouse.click(*spot('긴 이름 보기'));wait("'돌아가기가기' in fallCityRows")
    page.mouse.click(*spot('긴긴 이름름 보기기'));wait("'돌아가기' in fallCityRows")
    page.mouse.click(*spot('돌아가기'));wait("fallCityState.menu===2")
    print("settings follow the hand in use",state())
    assert not errors, errors
    print("browser smoke ok; no unexpected errors")
    browser.close()
server.shutdown()
