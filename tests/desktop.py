#!/usr/bin/env python3
"""Run the real built macroquad application in Chromium, using observed game state."""
from functools import partial
from http.server import ThreadingHTTPServer, SimpleHTTPRequestHandler
from pathlib import Path
from threading import Thread
from playwright.sync_api import sync_playwright
import os
import shutil

ROOT = Path(__file__).resolve().parents[1]
class Handler(SimpleHTTPRequestHandler):
    def log_message(self, *_): pass
server=ThreadingHTTPServer(("127.0.0.1",0),partial(Handler,directory=ROOT/"dist"))
Thread(target=server.serve_forever,daemon=True).start()
with sync_playwright() as p:
    browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_BIN") or shutil.which("chromium"),args=["--no-sandbox","--use-angle=swiftshader","--enable-unsafe-swiftshader","--ignore-gpu-blocklist"])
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
    wait("fallCityState.menu===1");press("Enter");wait("fallCityState.tick>2")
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
    press("k");wait("fallCityState.x>190");wait("fallCityState.dash===0")
    print("jump and dash",state())
    press("Tab");wait("fallCityState.windup===7")
    press("ArrowUp");assert state()["windup"]==7;press("]");wait("fallCityState.windup===8")
    print("A/B and immediate tuning",state())
    # Inject a standard gamepad snapshot; this exercises browser plugin + action mapping,
    # not the physical device driver.
    press("r");wait("fallCityState.x===140")
    page.evaluate("padAxes[0]=1;padButtons[0]=true")
    wait("fallCityState.y<400&&fallCityState.vx>0")
    page.evaluate("padAxes[0]=-1");wait("!fallCityState.grounded&&fallCityState.vx<0")
    page.evaluate("padAxes[0]=0")
    page.evaluate("padButtons[0]=false")
    wait("fallCityState.y===432")
    page.evaluate("padButtons[3]=true")
    wait("fallCityState.windup===5")
    page.evaluate("padButtons[3]=false")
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
    def reopen(text):
        page.evaluate("t=>localStorage.setItem('fallcity.dev.save',t)",text)
        page.reload();wait("fallCityState.menu===1");page.locator("#glcanvas").focus()
    run="ability=1\nat=d\ndeaths=2\ngate=1\nseen=abcdf\nv=1\nwon=bc\n"
    reopen(run)
    press("Enter");wait("fallCityState.room===5&&fallCityState.flags===17&&fallCityState.deaths===2&&fallCityState.enemy_hp>0")
    press("1");wait("fallCityState.scenario===0")
    press("8");wait("fallCityState.scenario===7&&fallCityState.room===2")
    page.keyboard.down("d");wait("fallCityState.room===3");page.keyboard.up("d")
    press("r");wait("fallCityState.room===2")
    assert saved()==run,saved()
    print("resume and separate practice",state())
    # Resuming with left already held stays in the corridor until the key is released once.
    def ticks(n):
        tick=state()["tick"];wait(f"fallCityState.tick>{tick+n}")
    reopen("ability=1\nat=a\ngate=1\nseen=abcdef\nshortcut=1\nv=1\nwon=bcd\n")
    page.keyboard.down("a");press("Enter");wait("fallCityState.menu===0&&fallCityState.x===0")
    ticks(40);assert state()["room"]==2,state()
    page.keyboard.up("a");ticks(3)
    page.keyboard.down("a");wait("fallCityState.room===5");page.keyboard.up("a")
    print("resume with a held direction",state())
    # Damaged text falls back to a new run instead of stopping the game.
    reopen("\u0000=\nat=zz\nv=?")
    press("Enter");wait("fallCityState.menu===0&&fallCityState.room===2&&fallCityState.flags===0")
    # A browser that refuses storage still lets the run go on.
    page.add_init_script("Storage.prototype.setItem=Storage.prototype.getItem=Storage.prototype.removeItem=()=>{throw new DOMException('blocked','SecurityError')}")
    page.reload();wait("fallCityState.menu===1");page.locator("#glcanvas").focus()
    # Accept and initial movement can land in one frame. The focused run wins.
    page.evaluate("""() => {
        const c = document.querySelector('#glcanvas');
        for (const code of ['Enter','KeyD'])
            c.dispatchEvent(new KeyboardEvent('keydown',{code,key:code==='Enter'?'Enter':'d',bubbles:true}));
    }""")
    wait("fallCityState.menu===0 && fallCityState.room===2")
    page.keyboard.up("Enter")
    wait("fallCityState.room===4");page.keyboard.up("d")
    page.screenshot(path=str(ROOT/"tests/storage-smoke.png"))
    print("damaged and blocked storage",state())
    page.close()
    # The hook playground opens from the title of a development build and leaves the save alone.
    page=browser.new_page(viewport={"width":960,"height":540})
    page.on("pageerror",lambda e:errors.append(str(e)))
    page.goto(f"http://127.0.0.1:{server.server_port}");wait("document.querySelector('#cover.done')&&fallCityState.menu===1")
    before=saved()
    page.locator("#glcanvas").focus()
    # Right column, second row, and focus restored when leaving the lab.
    def navigate(key):
        # Sample both the press and the neutral state even on a slow GPU.
        for event in (page.keyboard.down, page.keyboard.up):
            event(key)
            page.evaluate("() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)))")
    navigate("ArrowRight");navigate("ArrowDown");navigate("Enter")
    wait("fallCityState.menu===5")
    navigate("Escape");wait("fallCityState.menu===1")
    navigate("Enter");wait("fallCityState.menu===5")
    navigate("Escape");wait("fallCityState.menu===1")
    page.mouse.click(742,300)
    def hook(expr):
        page.wait_for_function("() => window.fallCityHook && ("+expr+")",timeout=15000)
    hook("fallCityHook.tick>20&&fallCityHook.ground===1&&fallCityHook.hp===5")
    # Pause and resume the sole CEL hero without changing the pose bridge.
    assert page.evaluate("!('costume' in fallCityHook) && Number.isInteger(fallCityHook.pose)")
    page.mouse.click(898,56)
    hook("fallCityHook.paused===1")
    press("Enter")
    hook("fallCityHook.tick>32&&!fallCityHook.paused")
    # One tap goes up and forward, holds without the key, and a second tap hooks again in the air.
    press("k");hook("fallCityHook.hanging===1");press("k");hook("fallCityHook.hooks>=2&&fallCityHook.hanging===1&&fallCityHook.ground===0")
    press("Space");hook("fallCityHook.hanging===0&&fallCityHook.flings>=1&&fallCityHook.vy<0")
    page.screenshot(path=str(ROOT/"tests/hook-smoke.png"))
    # Holding the button aims in slow time and shoots only on release.
    hook("fallCityHook.ground===1||fallCityHook.tick>900")
    def pace():
        page.wait_for_timeout(300)
        return page.evaluate("""() => new Promise(done => {const tick=fallCityHook.tick,from=performance.now();
            setTimeout(() => done((fallCityHook.tick-tick)*1000/60/(performance.now()-from)), 400)})""")
    shots=page.evaluate("fallCityHook.hooks")
    page.keyboard.down("k");slow=pace()
    assert slow<0.75 and page.evaluate("fallCityHook.hooks")==shots,slow
    page.keyboard.up("k");hook(f"fallCityHook.hooks>{shots}")
    # Losing the window drops the aim: no late shot, and time runs again.
    press("Space");page.wait_for_timeout(200);shots=page.evaluate("fallCityHook.hooks")
    page.keyboard.down("k");page.wait_for_timeout(200);page.evaluate("dispatchEvent(new Event('blur'))")
    free=pace();page.keyboard.up("k");page.wait_for_timeout(400)
    assert free>slow and page.evaluate("fallCityHook.hooks")==shots,(slow,free)
    print("aim in slow time",round(slow,2),round(free,2))
    press("Escape");hook("fallCityHook.paused===1");held=page.evaluate("fallCityHook.tick")
    page.wait_for_timeout(300);assert page.evaluate("fallCityHook.tick")==held
    press("Enter");hook(f"fallCityHook.paused===0&&fallCityHook.tick>{held}")
    assert saved()==before,saved()
    print("hook playground",page.evaluate("fallCityHook"))
    # With no checkpoint, the space below restart is inert.
    page.evaluate("localStorage.removeItem('fallcity.dev.save')")
    page.reload();wait("document.querySelector('#cover.done')&&fallCityState.menu===1")
    page.mouse.click(712,288);hook("fallCityHook.tick>5")
    page.mouse.click(898,56);hook("fallCityHook.paused===1")
    page.mouse.click(278,377);navigate("Enter")
    hook("fallCityHook.paused===0&&fallCityHook.tick>10")
    assert saved() is None
    # A checkpoint unlocks a direct return. Up wraps to the last pause item.
    reopen(run)
    wait("document.querySelector('#cover.done')")
    navigate("ArrowRight");navigate("Enter");hook("fallCityHook.tick>5")
    navigate("Escape");hook("fallCityHook.paused===1")
    navigate("ArrowUp");navigate("Enter")
    wait("fallCityState.menu===0&&fallCityState.room===5&&fallCityState.deaths===2")
    assert saved()==run, saved()
    print("direct return from hook and no-save fallback OK")
    page.close()
    # A laptop with a touch screen starts in the touch layout. A real mouse must still press
    # the first menu, while a tap and the emulated click after it stay one touch.
    page=browser.new_page(viewport={"width":960,"height":540},has_touch=True)
    page.on("pageerror",lambda e:errors.append(str(e)))
    page.goto(f"http://127.0.0.1:{server.server_port}")
    wait("document.querySelector('#cover.done')&&fallCityState.menu===1&&fallCityState.touch===1")
    page.mouse.click(335,304);wait("fallCityState.menu===0&&fallCityState.touch===0")
    cdp=page.context.new_cdp_session(page)
    def tap(x,y):
        cdp.send("Input.synthesizeTapGesture",{"x":x,"y":y,"gestureSourceType":"touch"})
        page.wait_for_timeout(600)
    tap(888,60);assert state()["menu"]==2 and state()["touch"]==1,state()
    tap(278,140);assert state()["menu"]==0 and state()["touch"]==1,state()
    page.mouse.click(888,60);wait("fallCityState.menu===2&&fallCityState.touch===0")
    print("mouse on a touch laptop",state())
    assert not errors, errors
    print("browser smoke ok; no unexpected errors")
    browser.close()
server.shutdown()
