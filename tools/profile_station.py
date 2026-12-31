"""Build a local-only WASM timing probe in a disposable copy. Never package the output."""
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
PROBE = """
  // Sample one interval per game frame, including the previous frame's deferred GL work.
  const samples = window.stationSamples = [];
  let start, prev, ticks = 0, ms = 0, draw = 0, binds = 0, live = 0, uploads = 0;
  for (const cls of [window.WebGLRenderingContext, window.WebGL2RenderingContext]) {
    if (!cls) continue;
    for (const key of ['bindTexture','createTexture','deleteTexture','texImage2D']) {
      const original = cls.prototype[key];
      if (!original) continue;
      cls.prototype[key] = function(...args) {
        if (key === 'bindTexture') binds++;
        else if (key === 'createTexture') live++;
        else if (key === 'deleteTexture' && args[0]) live--;
        else if (key === 'texImage2D') uploads++;
        return original.apply(this,args);
      };
    }
  }
  for (const key of Object.keys(env).filter(k=>/^glDraw(Arrays|Elements)/.test(k))) {
    const fn = env[key];
    env[key] = (...args) => { draw++; return fn(...args); };
  }
  let render = 0;
  env.station_stamp = k => {
    const now = performance.now();
    if (k === 0) {
      if (prev !== undefined) samples.push([now-prev,ticks,ms,render,draw,binds,live,uploads,wasm_memory.buffer.byteLength]);
      if (samples.length >= 36000) samples.splice(0,18000);
      prev=now;
      ticks=ms=draw=binds=uploads=0;
    } else if (k === 1 || k === 3) start=now;
    else if (k === 2) { ticks++; ms+=now-start; }
    else if (k === 4) render=now-start;
  };
"""

def insert(folder, name, before, after):
    path = folder / name
    data = path.read_text()
    if data.count(before) != 1:
        raise ValueError(f"Review probe location in {name}: {before}")
    path.write_text(data.replace(before, after))

def build(out):
    if out.exists():
        raise FileExistsError(out)
    with tempfile.TemporaryDirectory() as where:
        root = pathlib.Path(where)
        for entry in ('src', 'web', 'tools'):
            shutil.copytree(ROOT / entry, root / entry)
        for entry in ('assets', '.cargo', 'third_party', 'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml'):
            (root / entry).symlink_to(ROOT / entry)
        insert(root,'web/touch.js','const env=i.env;', 'const env=i.env;'+PROBE)
        def stamp(n):
            return 'unsafe { station_stamp('+str(n)+'); }'
        insert(root,'src/main.rs','mod art;', 'extern "C" { fn station_stamp(k:i32); }\nmod art;')
        for key, n, pre in [('while acc >= 1. / 60. {',0,True),('let tick = world.ticks;',1,True),
                            ('acc -= 1. / 60.;',2,False),('view::frame(view::Frame {',3,True),
                            ('next_frame().await;',4,True)]:
            insert(root,'src/main.rs',key,stamp(n)+key if pre else key+stamp(n))
        subprocess.run(['cargo','build','--locked','--target','wasm32-unknown-unknown','--release'],cwd=root,check=True,env={**os.environ,'CARGO_TARGET_DIR':str(root/'target')})
        subprocess.run([sys.executable,'tools/assemble_web.py'],cwd=root,check=True,env={**os.environ,'CARGO_TARGET_DIR':str(root/'target')})
        shutil.copytree(root/'dist',out)

if __name__ == '__main__':
    build(pathlib.Path(sys.argv[1]))
