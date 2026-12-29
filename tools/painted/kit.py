#!/usr/bin/env python3
"""미술 자료실의 조각 시트에서 게임이 쓰는 조각만 골라 굽는다. numpy, pillow, scipy가 필요하다.

  kit.py                     docs/design/rigging에서 굽는다
  kit.py 폴더                 atlas.webp와 atlas.json이 있는 다른 폴더에서 굽는다

쓸 조각은 kit.json에 적는다. 조각마다 제 크기와 반 크기를 함께 담아 작은 화면에서도 자글거리지 않는다.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

import paint

FROM = paint.ROOT / "docs/design/rigging"
SHEET = paint.ART / "kit.png"
TABLE = paint.ROOT / "src/painted/kit/table.rs"
# 이웃한 조각의 색이 번지지 않는 틈.
GAP = 4


def pick(folder, names):
    """조각을 잘라 (이름, 그림, 기준점)으로 준다. 반으로 줄여도 점이 맞도록 가로세로를 짝수로 넓힌다."""
    note = json.loads((folder / "atlas.json").read_text())
    whole = np.asarray(paint.opened(folder / "atlas.webp").convert("RGBA")).astype(float) / 255
    out = []
    for name in names:
        if name not in note["sprites"]:
            raise paint.Refused(f"'{name}'이라는 조각이 없다. 있는 것: {', '.join(note['sprites'])}")
        s = note["sprites"][name]
        x, y, w, h = s["rect"]
        cell = np.zeros((h + h % 2, w + w % 2, 4))
        cell[:h, :w] = whole[y : y + h, x : x + w]
        out.append((name, cell, s["pivot"]))
    return note["density"], out


def pack(cells, wide):
    """키가 큰 것부터 선반에 늘어놓는다. 자리는 받은 차례대로 돌려준다."""
    spots, x, y, shelf = [None] * len(cells), 0, 0, 0
    for i in sorted(range(len(cells)), key=lambda i: -cells[i].shape[0]):
        h, w = cells[i].shape[:2]
        if x and x + w > wide:
            x, y, shelf = 0, y + shelf + GAP, 0
        spots[i] = (x, y)
        x, shelf = x + w + GAP, max(shelf, h)
    out = np.zeros((y + shelf, max(p[0] + c.shape[1] for p, c in zip(spots, cells)), 4))
    for (x, y), c in zip(spots, cells):
        out[y : y + c.shape[0], x : x + c.shape[1]] = c
    return out, spots


def bake(folder=FROM):
    names = json.loads((paint.HERE / "kit.json").read_text())
    dense, got = pick(Path(folder), names)
    full = [c for _, c, _ in got]
    sheet, spots = pack(full + [paint.shrink(c, 0.5) for c in full], 512)
    picture = Image.fromarray((sheet * 255 + 0.5).astype("uint8"), "RGBA")
    picture = picture.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    paint.ART.mkdir(parents=True, exist_ok=True)
    picture.save(SHEET, optimize=True)
    text = "//! tools/painted/kit.py가 쓴 표. 손으로 고치지 않는다.\nuse super::Piece;\n"
    text += f"#[cfg(test)]\npub const SIZE: (f32, f32) = ({sheet.shape[1]}., {sheet.shape[0]}.);\n"
    text += f"/// 게임 한 단위에 든 점의 수.\npub const DENSE: f32 = {dense}.;\n"
    for i, (name, c, pivot) in enumerate(got):
        (x, y), (u, v) = spots[i], spots[i + len(got)]
        text += (
            f"pub const {name.upper()}: Piece = Piece {{\n    at: ({x}., {y}.),\n    half: ({u}., {v}.),\n"
            f"    size: ({c.shape[1]}., {c.shape[0]}.),\n    pivot: ({pivot[0]}., {pivot[1]}.),\n}};\n"
        )
    TABLE.parent.mkdir(parents=True, exist_ok=True)
    TABLE.write_text(text)
    return sheet.shape


if __name__ == "__main__":
    try:
        print(bake(*sys.argv[1:2]), SHEET.stat().st_size, "바이트")
    except paint.Refused as no:
        raise SystemExit(f"멈춤: {no}")
