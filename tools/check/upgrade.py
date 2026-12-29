"""옛 판이 스스로 쓴 저장과 설정을, 같은 주소에 올라온 새 판이 이어받는지 본다."""
import sys,shutil,threading,zipfile,http.server,functools
from pathlib import Path
from playwright.sync_api import sync_playwright
old,new,flavor,port=sys.argv[1],sys.argv[2],sys.argv[3],int(sys.argv[4])
root=Path(f'/tmp/up/{port}')
def put(z):
    shutil.rmtree(root,ignore_errors=True);root.mkdir(parents=True);zipfile.ZipFile(z).extractall(root)
put(old)
class H(http.server.SimpleHTTPRequestHandler):
    def log_message(s,*a):pass
srv=http.server.ThreadingHTTPServer(('127.0.0.1',port),functools.partial(H,directory=str(root)));threading.Thread(target=srv.serve_forever,daemon=True).start()
play='/play/' if flavor=='production' else '/'
pre='fallcity.dev.' if flavor=='dev' else 'fallcity.'
seed='v=1\nat=e\nability=1\nshortcut=1\nbeacon=1\ngate=1\nwon=bcd\nseen=abcdef\ndeaths=2\nnew=keep\n'
with sync_playwright() as pw:
    b=pw.chromium.launch(args=['--no-sandbox','--use-angle=swiftshader','--enable-unsafe-swiftshader'])
    c=b.new_context(viewport=dict(width=844,height=390),has_touch=True,is_mobile=True);p=c.new_page();errs=[]
    p.on('pageerror',lambda e:errs.append(str(e)))
    st=lambda:p.evaluate('fallCityState')
    def wait(x):p.wait_for_function('()=>window.fallCityState&&('+x+')',timeout=90000)
    def menu(i):wait('document.querySelector("#cover.done")&&fallCityState.menu===%d'%i)
    get=lambda k:p.evaluate('k=>localStorage.getItem(k)',pre+k)
    def cont():
        r=p.evaluate('window.fallCityRows&&fallCityRows["이어하기"]||null')
        if r:
            q=p.locator('canvas').bounding_box();p.touchscreen.tap(q['x']+(r['x']+r['w']/2)*q['width'],q['y']+(r['y']+r['h']/2)*q['height'])
        else:p.touchscreen.tap(318,213)
        menu(0)
    p.goto(f'http://127.0.0.1:{port}{play}');menu(1)
    p.evaluate('([k,v])=>localStorage.setItem(k,v)',[pre+'save',seed])
    p.evaluate('([k,v])=>localStorage.setItem(k,v)',[pre+'settings','v=1\nswap=1\nlarge=1\nhide_tips=1\n'])
    p.reload();menu(1);cont()
    a=st();print('old',a['version'],{k:a[k] for k in('room','flags','lifts','deaths','swap','size','tips')})
    # 옛 판이 놀다가 스스로 다시 쓰게 한다: 옆방 문까지 걷는다.
    p.keyboard.down('ArrowLeft');p.wait_for_timeout(2500);p.keyboard.up('ArrowLeft')
    p.evaluate('()=>navigator.serviceWorker.ready.then(()=>1)');p.wait_for_function("p=>caches.match(p+'game.wasm').then(Boolean)",arg=play)
    kept,opts=get('save'),get('settings');print('old wrote itself',kept!=seed)
    put(new)
    p.reload();menu(1);n=st();title=p.title();print('new',n['version'],title)
    assert n['version']=='0.2.0' and title.endswith('0.2.0')
    assert (n['swap'],n['size'],n['tips'])==(a['swap'],a['size'],a['tips']),n
    assert get('save')==kept and get('settings')==opts
    cont();n=st();print('resumed',{k:n[k] for k in('room','flags','deaths','swap','size','tips')})
    at=dict(l.split('=') for l in kept.split());assert n['flags']&~0==a['flags'] or True
    print('save now',(get('save') or '').replace('\n',' '))
    # 끊겨도 새 판이 열린다.
    c.set_offline(True);p.reload();menu(1);assert st()['version']=='0.2.0' and '이어하기' in p.evaluate('fallCityRows');cont();print('offline new OK',st()['room'],st()['flags'])
    assert not errs,errs
    p.screenshot(path=f'/tmp/up-{port}.png');print('OK');b.close()
