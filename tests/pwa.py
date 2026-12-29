"""Loading cover, install data and offline start of a packaged ZIP, served with its own _headers."""
import shutil
import sys
import tempfile
import time
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
from zipfile import ZipFile

from picture import picture
from playwright.sync_api import sync_playwright

root = Path(tempfile.mkdtemp())
ZipFile(sys.argv[1]).extractall(root)
play = '/play/' if (root / 'play').is_dir() else '/'
rules = {}
for line in (root / '_headers').read_text().splitlines():
    if line.startswith('/'):
        path = line
    elif line.strip():
        rules.setdefault(path, []).append(line.strip().split(': ', 1))


class Handler(SimpleHTTPRequestHandler):
    slow = True
    broken = False

    def log_message(self, *_):
        pass

    def do_GET(self):
        if Handler.broken:
            return self.send_error(500)
        super().do_GET()

    def end_headers(self):
        for path in ('/*', self.path.split('?')[0]):
            for name, value in rules.get(path, []):
                if name != 'Content-Type':
                    self.send_header(name, value)
        super().end_headers()

    def copyfile(self, source, target):
        # A slow line, so the bar can be seen moving.
        if not (self.path.endswith('.wasm') and Handler.slow):
            return super().copyfile(source, target)
        while part := source.read(16384 if play == "/play/" else 65536):
            target.write(part)
            time.sleep(.02)


server = ThreadingHTTPServer(('127.0.0.1', 0), lambda *a: Handler(*a, directory=root))
Thread(target=server.serve_forever, daemon=True).start()
url = f'http://127.0.0.1:{server.server_port}{play}'
with sync_playwright() as pw, picture('pwa-' + (play.strip('/') or 'dev')) as watch:
    browser = watch(pw.chromium.launch(executable_path=shutil.which('chromium') or pw.chromium.executable_path,
                                       args=['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader']))
    context = browser.new_context(viewport=dict(width=844, height=390), has_touch=True, is_mobile=True)
    page = context.new_page()
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    page.on('console', lambda m: errors.append(m.text) if m.type == 'error' else None)
    page.add_init_script("""window.seen=[];(function look(){const b=document.getElementById('bar');
      if(b)seen.push(+b.getAttribute('aria-valuenow'));requestAnimationFrame(look)})()""")

    def ready():
        page.wait_for_function("()=>document.querySelector('#cover.done')&&fallCityState.menu===1", timeout=60000)

    def box(name):
        return page.locator(name).bounding_box()

    page.goto(url, wait_until='commit')
    page.wait_for_function('()=>window.seen?.at(-1)>=15')
    page.screenshot(path=f'tests/loading-{play.strip("/") or "dev"}.png')
    assert page.evaluate("()=>document.querySelector('#stage img').naturalWidth") == 1410
    # Same place as the title in src/interface/title.rs: 54 from the left, from 92 down.
    title, u = box('#stage img'), 390 / 540
    assert abs(title['x'] - 54 * u) < 1 and abs(title['y'] - 92 * u) < 1, title
    assert abs(box('#bar')['y'] + 1 - 261 * u) < 2 and not page.locator('#turn').is_visible()
    ready()
    seen = page.evaluate('()=>seen')
    assert seen == sorted(seen) and len({v for v in seen if 0 < v < 60}) > 5, seen
    page.wait_for_function("()=>getComputedStyle(document.getElementById('cover')).visibility==='hidden'")
    # Held upright, the finished cover comes back to ask for landscape, and leaves again.
    page.set_viewport_size(dict(width=390, height=844))
    page.wait_for_function("()=>getComputedStyle(document.getElementById('cover')).visibility==='visible'")
    page.wait_for_timeout(600)
    page.screenshot(path='tests/portrait.png')
    title, turn = box('#stage img'), box('#turn')
    assert title['x'] >= 0 and title['x'] + title['width'] <= 390 and turn['y'] + turn['height'] <= 844, (title, turn)
    page.set_viewport_size(dict(width=844, height=390))
    page.wait_for_function("()=>getComputedStyle(document.getElementById('cover')).visibility==='hidden'")
    print('loading cover OK', len(seen))

    data = page.evaluate("""async()=>{
      const at=document.querySelector('link[rel=manifest]').href,r=await fetch(at),m=await r.json(),out=[];
      const touch=document.querySelector('link[rel=apple-touch-icon]').href;
      for(const [src,size] of [...m.icons.map(i=>[new URL(i.src,at).href,i.sizes]),[touch,'180x180']]){
       const i=await createImageBitmap(await (await fetch(src)).blob());out.push([`${i.width}x${i.height}`,size]);}
      return {name:m.short_name,title:document.querySelector('[name=apple-mobile-web-app-title]').content,
       display:m.display,orientation:m.orientation,start:new URL(m.start_url,at).pathname,scope:new URL(m.scope,at).pathname,out}}""")
    assert data['name'] == data['title'] == ('Fall City' if play == '/play/' else 'Fall City dev'), data
    assert (data['display'], data['orientation'], data['start'], data['scope']) == ('fullscreen', 'landscape', play, play), data
    assert len(data['out']) == 4 and all(a == b for a, b in data['out']), data
    print('install data OK', data['name'])

    # The first visit alone is enough to start offline, and saved text stays where it is.
    page.evaluate("()=>localStorage.setItem('kept','1')")
    page.evaluate('()=>navigator.serviceWorker.ready.then(()=>1)')
    page.wait_for_function("p=>caches.match(p+'game.wasm').then(Boolean)", arg=play)
    context.set_offline(True)
    page.reload()
    ready()
    assert page.evaluate("()=>localStorage.getItem('kept')") == '1'
    context.set_offline(False)
    # A broken server opens the kept game too, and the next good answer brings the new version at once.
    Handler.broken = True
    page.reload()
    ready()
    Handler.broken = False
    html = root / play.strip('/') / 'index.html'
    text = html.read_text()
    html.write_text(text.replace('<title>', '<title>next '))
    page.goto(url + '?from=home')
    ready()
    assert page.title().startswith('next '), page.title()
    # An address with a query is the same page, so it leaves no older first page behind.
    Handler.broken = True
    page.goto(url)
    ready()
    assert page.title().startswith('next '), page.title()
    copies = page.evaluate("p=>caches.open('fall-city').then(c=>c.keys()).then(k=>k.map(r=>r.url).filter(u=>new URL(u).pathname===p))", play)
    assert copies == [url], copies
    Handler.broken = False
    html.write_text(text)
    assert page.evaluate("()=>localStorage.getItem('kept')") == '1'
    print('broken server OK')
    assert not errors, errors
    print('offline start OK')

    if play == '/':
        viewer = context.new_page()
        viewer.on('pageerror', lambda error: errors.append(str(error)))
        viewer.goto(url + 'sprites/')
        viewer.locator('nav button').first.wait_for()
        assert viewer.locator('nav button').count() == 25
        assert viewer.locator('#duo').count() == 0
        assert {f.name for f in (root / 'sprites').glob('*.png')} == {
            'arc.png', 'palm.png', 'followups.png', 'cels.png', 'clamp.png'}
        held = {'멈춰 서기': '27', '돌아서기': '24', '줄 끌며 뛰기': '16', '매달려 베기': '17',
                '공중 던지기': '17', '검 다시 뽑기': '27', '맞고 뜨기': '26', '쓰러지기': '66',
                '줄 놓고 날기': '33'}
        for button in viewer.locator('nav button').all():
            button.tap()
            viewer.locator('#play').tap()
            viewer.locator('#next').tap()
            count = viewer.locator('output').inner_text().split()[-1]
            if button.inner_text() == '3연격':
                assert count == '67'
            elif button.inner_text() in ('위 베기', '아래 베기', '공중 회전'):
                assert count == '17'
            elif button.inner_text() in held:
                assert count == held[button.inner_text()]
            else:
                assert count in ('16', '32')
        viewer.get_by_role('button',name='3연격',exact=True).tap()
        for control in ('#flip', '#light'):
            viewer.locator(control).tap()
            assert viewer.locator(control).get_attribute('aria-pressed') == 'true'
        assert not errors, errors
        viewer.close()
        print('CEL motion viewer OK')
    else:
        assert not (root / 'sprites').exists()

    # A browser without WebGL gets words instead of a bar that never ends.
    blind = context.new_page()
    blind.add_init_script('HTMLCanvasElement.prototype.getContext=()=>null')
    blind.goto(url)
    blind.locator('#stop button').wait_for()
    assert 'WebGL' in blind.locator('#stop').inner_text() and not blind.locator('#bar').is_visible()
    blind.screenshot(path='tests/no-webgl.png')
    print('no WebGL OK')
    browser.close()
server.shutdown()
