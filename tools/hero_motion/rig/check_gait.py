"""Run with Pillow. Check the actual packed frames, including translucent outlines."""
from pathlib import Path
from statistics import mean
from PIL import Image
from empty import CELLS

root = Path(__file__).resolve().parents[3] / "assets/hook"


def measure(name):
    with Image.open(root / name) as sheet:
        alpha = sheet.convert("RGBA").getchannel("A").point(lambda a: 255 * (a > 90))
    cells = []
    for y in range(0, alpha.height, 192):
        for x in range(0, alpha.width, 192):
            box = alpha.crop((x, y, x + 192, y + 192)).getbbox()
            if box:
                l, t, r, b = box
                assert min(l, t, 192 - r, 192 - b) > 0, (name, x, y)
                cells.append((b - t, b))
    return cells


empty, gait = measure("empty.png"), measure("gait.png")
assert len(empty) == len(CELLS) and len(gait) == 64
for label, group in [("idle", empty[:8]), ("walk", gait[:16]), ("run", gait[16:32]),
                     ("bare walk", gait[32:48]), ("bare run", gait[48:])]:
    heights, bottoms = zip(*group)
    print(label, round(mean(heights), 1), min(bottoms), max(bottoms))
    assert 149 <= max(bottoms) <= 154
    if "walk" in label:
        assert min(bottoms) >= 149
