"""Run from this directory. Requires Playwright and Chromium."""
import base64
import os
from pathlib import Path
import shutil

from playwright.sync_api import sync_playwright

with sync_playwright() as pw:
    browser = pw.chromium.launch(
        executable_path=os.getenv("CHROMIUM_BIN") or shutil.which("chromium")
    )
    page = browser.new_page()
    page.add_script_tag(content=Path("clamp.js").read_text())
    Path("../../assets/hook/clamp.png").write_bytes(base64.b64decode(page.evaluate("bakeClamp()")))
    browser.close()
