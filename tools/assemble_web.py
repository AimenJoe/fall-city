#!/usr/bin/env python3
"""Copy the exact Cargo.lock-resolved JS glue, not remote hotlinks."""
import base64
import json
import re
import pathlib
import shutil
import html as html_escape
import subprocess
root = pathlib.Path(__file__).resolve().parents[1]
packages = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked"], cwd=root))["packages"]
def crate(name, version):
    p = [p for p in packages if p["name"] == name and p["version"] == version]
    assert len(p) == 1, (name, version)
    return pathlib.Path(p[0]["manifest_path"]).parent
mq = crate("macroquad", "0.4.16")
pad = crate("gamepads", "0.1.7")
out = root / "dist"
out.mkdir(exist_ok=True)
s = (mq / "js/mq_js_bundle.js").read_text()
# Upstream unused quad-net registration assigns an undeclared variable under strict mode.
old = "function i(){}register_plugin=function(e)"
assert s.count(old) == 1
(out / "mq_js_bundle.js").write_text(s.replace(old, "function i(){}var register_plugin;register_plugin=function(e)"))
s = (pad / "js/macroquad-gamepads-0.1.js").read_text()
assert s.count('version:"0.1.7"') == 1
(out / "gamepads.js").write_text(s.replace('version:"0.1.7"', "version:65543"))
shutil.copy2(root / "web/index.html", out)
shutil.copy2(root / "target/wasm32-unknown-unknown/release/fall_city.wasm", out / "game.wasm")
for prefix, source in [("macroquad", mq), ("gamepads", pad)]:
    for license in source.glob("LICENSE-*"):
        shutil.copy2(license, out / (prefix + "-" + license.name))
# Include upstream license files for every resolved dependency available in the lock.
licenses = out / "licenses"
licenses.mkdir(exist_ok=True)
notice_lines = []
for package in packages:
    if package["name"] == "fall_city":
        continue
    name = package["name"] + "-" + package["version"]
    source = pathlib.Path(package["manifest_path"]).parent
    files = sorted(p for p in source.iterdir() if p.is_file() and (p.name.lower().startswith("license") or p.name.lower().startswith("copying") or p.name.lower().startswith("notice")))
    notice_lines.append(name + " | " + str(package.get("license") or "See source") + " | " + str(package.get("repository") or ""))
    for file in files:
        dest = licenses / (name + "-" + file.name)
        shutil.copy2(file, dest)
(licenses / "DEPENDENCIES.txt").write_text("\n".join(notice_lines))
print("Assembled", out)

# Self-contained offline browser build: same exact WASM and glue, no server or CDN.
html = (out / "index.html").read_text()
for extra in ("boot.js","sw.js","touch.js","save.js","shell.js","manifest.webmanifest","robots.txt","_headers"):
    shutil.copy2(root / "web" / extra,out)
shutil.copytree(root / "web/icons", out / "icons", dirs_exist_ok=True)
cover = (root / "web/cover.js").read_text()
assert cover.count("wasmBytes=0;") == 1
(out / "cover.js").write_text(cover.replace("wasmBytes=0;", f"wasmBytes={(out / 'game.wasm').stat().st_size};"))
# The single file has no install data, and carries the loading art inside.
html = re.sub(r"<link [^>]*>\n", "", html)
for art, kind in (("icons/sky.webp", "webp"), ("icons/title.png", "png")):
    assert art in html
    html = html.replace(art, f"data:image/{kind};base64," + base64.b64encode((out / art).read_bytes()).decode())
for src in ("cover.js", "mq_js_bundle.js", "shell.js", "gamepads.js","touch.js","save.js","boot.js"):
    js = (out / src).read_text()
    assert "</script" not in js.lower()
    html = html.replace(f'<script src="{src}"></script>', f'<script>{js}</script>')
html = html.replace('load("game.wasm")',
    'load("data:application/wasm;base64,' + base64.b64encode((out / "game.wasm").read_bytes()).decode() + '")')
for f in (root / "assets/type").glob("*OFL.txt"): shutil.copyfile(f,licenses/f.name)
notice = "\n\n".join(p.name + "\n" + p.read_text(errors="replace") for p in sorted(licenses.iterdir()))
html += '<script type="text/plain" id="third-party-notices">' + html_escape.escape(notice) + "</script>"
(out / "play-offline.html").write_text(html)
