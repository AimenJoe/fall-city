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
 play='play/' if flavor=='production' else ''
 for f in ['boot.js','cover.js','game.wasm','gamepads.js','mq_js_bundle.js','save.js','shell.js','sw.js','touch.js']:
  z.write(d/f,play+f)
 for f in sorted((d/'icons').iterdir()):
  z.write(f,play+'icons/'+f.name)
 z.write(d/'robots.txt','robots.txt')
 html,manifest,headers=((d/f).read_text() for f in ('index.html','manifest.webmanifest','_headers'))
 if flavor=='production':
  html=html.replace('<meta charset="utf-8">','<meta charset="utf-8"><base href="/play/">')
  headers=headers.replace('/game.wasm','/play/game.wasm').replace('/manifest','/play/manifest')
 else:
  if "--concourse" in sys.argv[2:]:
   # Shared scripts resolve relative to the document, so the normal boot.js
   # fetches /concourse/game.wasm here. Reuse the root service worker.
   walk=d/'concourse'
   size=(walk/'game.wasm').stat().st_size
   cover=Path('web/cover.js').read_text().replace('wasmBytes=0;',f'wasmBytes={size};')
   (walk/'cover.js').write_text(cover.replace("register('sw.js')","register('../sw.js')"))
   page=html.replace('<link rel="manifest" href="manifest.webmanifest">','')
   page=page.replace('icons/','../icons/').replace('<script src="','<script src="../')
   (walk/'index.html').write_text(page.replace('../cover.js','cover.js'))
   for name in ('index.html','cover.js','game.wasm'):
    z.write(walk/name,'concourse/'+name)
   headers+="\n/concourse/game.wasm\n  Content-Type: application/wasm\n"
  # Motion study uses the same atlas bytes as the playable dev build.
  for name in ('index.html','viewer.js','clips.js','cel-map.js'):
   z.write(Path('web/sprites')/name,'sprites/'+name)
  for name in ('arc.png','clamp.png','palm.png','followups.png','cels.png'):
   z.write(Path('assets/hook')/name,'sprites/'+name)
  # Both editions can sit on one home screen, so the development one says so.
  html=html.replace('content="Fall City"','content="Fall City dev"')
  manifest=manifest.replace('· Fall City"','· Fall City 개발판"').replace('"Fall City"','"Fall City dev"')
  headers+="\n/*\n  Content-Security-Policy: script-src 'self' 'wasm-unsafe-eval'; object-src 'none'; base-uri 'none'; frame-src 'none'\n"
 z.writestr(play+'index.html',html)
 z.writestr(play+'manifest.webmanifest',manifest)
 z.writestr('_headers',headers)
 if flavor=='production':
  for f in ['index.html','en/index.html','style.css','crossing.webp']:
   z.write(Path('site')/f,f)
  z.write('assets/descent.png','descent.png')
  z.write('assets/type/serif.ttf','serif.ttf')
 for p in sorted((d/'licenses').iterdir()):
  assert p.is_file() and not p.is_symlink()
  z.write(p,p.relative_to(d))
copyfile(d/'play-offline.html',out/(prefix+'.html'))
