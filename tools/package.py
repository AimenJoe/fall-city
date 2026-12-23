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
 for f in ['index.html','game.wasm','touch.js','gamepads.js','mq_js_bundle.js','_headers','robots.txt']:
  if flavor=='dev' and f=='index.html':
   # Leave the Netlify public badge outside the playable area.
   footer="""<style>canvas{height:calc(100% - 64px);height:calc(100dvh - 64px)}aside{position:fixed;bottom:25px;left:4%;color:#aed4df;font:13px sans-serif;pointer-events:none}</style><aside>개발판 · 일시정지에서 연습실 열기</aside>"""
   z.writestr(f,(d/f).read_text().replace('<canvas',footer+'<canvas'))
  else:
   z.write(d/f,f)
 for p in sorted((d/'licenses').iterdir()):
  assert p.is_file() and not p.is_symlink()
  z.write(p,p.relative_to(d))
copyfile(d/'play-offline.html',out/(prefix+'.html'))
