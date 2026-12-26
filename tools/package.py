"""Package only game assets. Keep standalone HTML separate."""
from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
from shutil import copyfile
import sys,tomllib
flavor=sys.argv[1]
assert flavor in ('production','dev')
version=tomllib.loads(Path('Cargo.toml').read_text())['package']['version']
out=Path('out')
out.mkdir(exist_ok=True)
prefix=f'fall-city-{flavor}-v{version}'
d=Path('dist')
with ZipFile(out/(prefix+'.zip'),'w',ZIP_DEFLATED,strict_timestamps=False) as z:
 for f in ['index.html','game.wasm','touch.js','save.js','gamepads.js','mq_js_bundle.js','_headers','robots.txt']:
  if f=='index.html':
   html=(d/f).read_text()
   if flavor=='dev':
    before,script=html.split('<script>',1)
    init,after=script.split('</script>',1)
    z.writestr('boot.js',init)
    z.writestr(f,before+'<script src="boot.js"></script>'+after)
   else:
    z.writestr('play/index.html',html.replace('<meta charset="utf-8">','<meta charset="utf-8"><base href="/play/">'))
  elif f=='_headers' and flavor=='production':
   z.writestr(f,(d/f).read_text().replace('/game.wasm','/play/game.wasm'))
  elif f=='_headers' and flavor=='dev':
   z.writestr(f,(d/f).read_text()+"\n/*\n  Content-Security-Policy: script-src 'self' 'wasm-unsafe-eval'; object-src 'none'; base-uri 'none'; frame-src 'none'\n")
  else:
   z.write(d/f, "play/"+f if flavor=="production" and f.endswith((".js",".wasm")) else f)
 if flavor=='production':
  for f in ['index.html','en/index.html','style.css','crossing.png']:
   z.write(Path('site')/f,f)
  z.write('assets/descent.png','descent.png')
  z.write('assets/type/serif.ttf','serif.ttf')
 for p in sorted((d/'licenses').iterdir()):
  assert p.is_file() and not p.is_symlink()
  z.write(p,p.relative_to(d))
copyfile(d/'play-offline.html',out/(prefix+'.html'))
