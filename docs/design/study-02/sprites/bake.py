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
    for i in range(3):
        data, png = page.evaluate("i => bake(i)", i)
        image = Path(data["image"])
        image.write_bytes(base64.b64decode(png))
        image.with_suffix(".json").write_text(json.dumps(data, indent=2) + "\n")
    browser.close()
