from pathlib import Path
import sys,shutil,threading
from http.server import ThreadingHTTPServer,SimpleHTTPRequestHandler
from functools import partial
from playwright.sync_api import sync_playwright
root=Path(__file__).resolve().parents[1]
server=ThreadingHTTPServer(('127.0.0.1',0),partial(SimpleHTTPRequestHandler,directory=root/'dist'))
threading.Thread(target=server.serve_forever,daemon=True).start()
with sync_playwright() as p:
 b=p.chromium.launch(executable_path=shutil.which("chromium"),args=['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader'])
 pg=b.new_page(viewport={'width':844,'height':390},has_touch=True,is_mobile=True)
 pg.goto(sys.argv[1] if len(sys.argv)>1 else f'http://127.0.0.1:{server.server_port}')
 pg.wait_for_function('window.fallCityState?.tick>3')
 c=pg.context.new_cdp_session(pg)
 def pos(code):
  r=pg.locator(f'[data-code="{code}"]').bounding_box()
  return dict(x=r['x']+r['width']/2,y=r['y']+r['height']/2,id=1)
 def fire(k,*pts):c.send('Input.dispatchTouchEvent',{'type':'touch'+k,'touchPoints':list(pts)})
 def state():return pg.evaluate('fallCityState')
 def ticks(n):
  pg.wait_for_function(f'fallCityState.tick >= {state()["tick"]+n}')
 right,left=pos('KeyD'),pos('KeyA')
 fire('Start',right);ticks(14);x=state()['x'];fire('Move',left);ticks(14);y=state()['x'];print('drag R to L',x,y,flush=True);fire('End')
 assert y<x
 b.close()
server.shutdown()
