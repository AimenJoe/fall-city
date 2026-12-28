"""Run from this directory. Requires Playwright and Chromium."""
import base64
import json
import os
from pathlib import Path
import shutil

from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(
        executable_path=os.getenv("CHROMIUM_BIN") or shutil.which("chromium")
    )
    page = browser.new_page()
    page.add_script_tag(content=Path("draw.js").read_text() + "\n" + Path("bake.js").read_text())
    for i in range(4):
        data, png = page.evaluate("i => bake(i)", i)
        image = Path("../../assets/hook") / data["image"]
        image.write_bytes(base64.b64decode(png))
        assert len(data["frames"]) == 256
        assert all(f["hand"] == [94, 54] for f in data["frames"] if f["action"] == "hook")
        extra, png = page.evaluate("i => bake(i,true)", i)
        assert len(extra["frames"]) == 48
        image.with_name(extra["image"]).write_bytes(base64.b64decode(png))
    Path("../../web/sprites/clips.js").write_text("const clips = " + json.dumps(page.evaluate("clips")) + ";\n")
    Path("../../assets/hook/clamp.png").write_bytes(base64.b64decode(page.evaluate("bakeClamp()")))
    sources = [base64.b64encode(Path("cels",name+".png").read_bytes()).decode() for name in ("run","air","passing","swing","slash","rise","finish")]
    png = page.evaluate("""async sources=>{
        const images=await Promise.all(sources.map(async data=>{
            const im=new Image(); im.src="data:image/png;base64,"+data;
            await im.decode();return im;
        }));
        return bakeCels(...images);
    }""",sources)
    Path("../../assets/hook/cels.png").write_bytes(base64.b64decode(png))
    browser.close()
