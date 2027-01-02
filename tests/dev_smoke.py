"""Fast touch smoke for the development WASM; the production suite covers the full route."""
import os
import shutil
import sys
import time

from picture import picture
from playwright.sync_api import sync_playwright


with sync_playwright() as pw, picture("dev") as watch:
    browser = watch(pw.chromium.launch(
        executable_path=os.getenv("CHROMIUM_BIN") or shutil.which("chromium"),
        args=["--no-sandbox", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
    ))
    page = browser.new_page(viewport={"width": 844, "height": 390}, has_touch=True, is_mobile=True)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.goto(sys.argv[1])
    if page.locator("a.play").count():
        page.locator("a.play").first.click()
    canvas = page.locator("canvas")

    def wait(expression):
        deadline = time.monotonic() + 60
        while not page.evaluate(f"() => window.fallCityState && ({expression})"):
            assert time.monotonic() < deadline, (expression, page.evaluate("window.fallCityState"))
            page.wait_for_timeout(12)

    last_x = 0

    def pick(name):
        global last_x
        rows = page.evaluate("fallCityRows")
        assert name in rows, (name, sorted(rows))
        row = rows[name]
        bounds = canvas.bounding_box()
        x = max(
            (bounds["x"] + (row["x"] + row["w"] * fraction) * bounds["width"]
             for fraction in (0.15, 0.5, 0.85)),
            key=lambda candidate: abs(candidate - last_x),
        )
        page.touchscreen.tap(x, bounds["y"] + (row["y"] + row["h"] / 2) * bounds["height"])
        last_x = x

    def title():
        wait('document.querySelector("#cover.done") && fallCityState.menu === 1')
        assert page.evaluate("fallCityState.dev") == 1

    title()
    pick("설정")
    wait("fallCityState.menu === 4")
    assert "긴 이름 보기" in page.evaluate("fallCityRows")
    pick("공격과 점프 위치")
    wait("fallCityState.swap === 1")
    page.reload()
    title()
    wait("fallCityState.swap === 1")
    pick("탐험 시작")
    wait("fallCityState.menu === 0 && fallCityState.grounded")
    bounds = canvas.bounding_box()
    scale = bounds["height"] / 390
    pointer = {"pointerType": "touch", "pointerId": 16777217,
               "clientX": bounds["x"] + 126 * scale, "clientY": bounds["y"] + 318 * scale}
    x = page.evaluate("fallCityState.x")
    canvas.dispatch_event("pointerdown", pointer)
    try:
        wait(f"fallCityState.x > {x + 4}")
    finally:
        canvas.dispatch_event("pointerup", pointer)
    wait("fallCityState.vx === 0")
    page.touchscreen.tap(bounds["x"] + bounds["width"] - 52 * scale, bounds["y"] + 43 * scale)
    wait("fallCityState.menu === 2")
    pick("계속하기")
    wait("fallCityState.menu === 0")
    assert not errors, errors
    print("Development WASM touch boot, dev locale, settings reload, movement and pause/return OK")

    saved = page.evaluate("JSON.stringify(localStorage)")
    page.goto(sys.argv[1].rstrip("/") + "/concourse/")
    wait('document.querySelector("#cover.done") && "claim" in fallCityState && fallCityState.grounded')
    x = page.evaluate("fallCityState.x")
    canvas.dispatch_event("pointerdown", pointer)
    wait(f"fallCityState.x > {x + 4}")
    canvas.dispatch_event("pointerup", pointer)
    assert page.evaluate("JSON.stringify(localStorage)") == saved
    assert not errors, errors
    print("Concourse touch movement and unchanged saves OK")
