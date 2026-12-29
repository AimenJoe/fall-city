#!/usr/bin/env python3
"""미술 자료실의 조각 시트에서 게임이 쓰는 조각만 골라 굽는다. numpy, pillow, scipy가 필요하다.
쓰는 물건은 kit.json에서 kit.png로, 뒤에 놓는 꾸밈은 decor.json에서 decor.png로 간다.

  kit.py                     docs/design/rigging에서 굽는다
  kit.py 폴더                 atlas.webp와 atlas.json이 있는 다른 폴더에서 굽는다

쓸 조각은 kit.json에 적는다. 조각마다 제 크기와 반 크기를 함께 담아 작은 화면에서도 자글거리지 않는다.
한 조각에서 가로띠만 떼어 쓰려면 이름 대신 {"name", "from", "bands"}를 적는다. 띠 하나는 [첫 줄, 끝 줄, 구울 높이, 밝기]다.
어두운 곳에 묻히는 조각은 {"name", "from", "gain"}으로 밝혀 굽는다.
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
DECOR_DENSE = 2


def press(art, tall, gain):
    """세로만 `tall`줄로 줄이고 `gain`배 밝힌다. 빈 곳의 색이 섞이지 않게 알파를 곱해 줄인다."""
    solid = art * np.concatenate([art[..., 3:].repeat(3, 2), np.ones_like(art[..., 3:])], 2)
    bands = [np.asarray(Image.fromarray(solid[..., i].astype("float32")).resize((art.shape[1], tall), Image.Resampling.BOX)) for i in range(4)]
    out = np.stack(bands, 2).astype(float)
    out[..., :3] *= gain / np.maximum(out[..., 3:], 1e-6)
    return np.clip(out, 0, 1)


# 꾸밈에 깔리는 밤안개의 색.
FOG = np.array([28, 62, 98]) / 255


def haze(a):
    """딛는 것과 갈리도록 뒤로 물린다. 검은 테두리는 푸른 어둠이 되고, 윗면의 밝은 줄은 눌린다."""
    light = a[..., :3] @ [0.2126, 0.7152, 0.0722]
    calm = np.where(light > 0.45, (0.45 + (light - 0.45) * 0.45) / np.maximum(light, 1e-6), 1)
    out = a.copy()
    out[..., :3] = np.clip(a[..., :3] * calm[..., None] * 0.55 + FOG * 0.45, 0, 1)
    return out


def decor():
    """뒤에 놓는 꾸밈. 크기는 하나만 담는다."""
    want = json.loads((paint.HERE / "decor.json").read_text())
    got = []
    for part in want:
        dense, cells = pick(paint.ROOT / part["folder"], part["names"])
        for name, cell, pivot in cells:
            k = DECOR_DENSE / dense
            cell = cell if k == 1 else paint.shrink(cell, k)
            got.append((name, haze(cell) if part["haze"] else cell, [v * k for v in pivot]))
    sheet, spots = pack([c for _, c, _ in got], 512)
    save(sheet, paint.ART / "decor.png")
    text = "//! tools/painted/kit.py가 쓴 표. 손으로 고치지 않는다.\nuse super::Prop;\n"
    text += f"/// 게임 한 단위에 든 점의 수.\npub const DENSE: f32 = {DECOR_DENSE}.;\n"
    for (name, c, (px, py)), (x, y) in zip(got, spots):
        text += (
            f"pub const {name.upper()}: Prop = Prop {{\n    at: ({x}., {y}.),\n"
            f"    size: ({c.shape[1]}., {c.shape[0]}.),\n    pivot: ({px:.1f}, {py:.1f}),\n}};\n"
        )
    (paint.ROOT / "src/painted/decor").mkdir(exist_ok=True)
    (paint.ROOT / "src/painted/decor/table.rs").write_text(text)
    return sheet.shape


def save(sheet, path):
    picture = Image.fromarray((sheet * 255 + 0.5).astype("uint8"), "RGBA")
    picture = picture.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    paint.ART.mkdir(parents=True, exist_ok=True)
    picture.save(path, optimize=True)


def pick(folder, names):
    """조각을 잘라 (이름, 그림, 기준점)으로 준다. 반으로 줄여도 점이 맞도록 가로세로를 짝수로 넓힌다."""
    note = json.loads((folder / "atlas.json").read_text())
    whole = np.asarray(paint.opened(folder / "atlas.webp").convert("RGBA")).astype(float) / 255
    out = []
    for want in names:
        want = want if isinstance(want, dict) else {"name": want, "from": want}
        if want["from"] not in note["sprites"]:
            raise paint.Refused(f"'{want['from']}'이라는 조각이 없다. 있는 것: {', '.join(note['sprites'])}")
        s = note["sprites"][want["from"]]
        x, y, w, h = s["rect"]
        art, pivot = whole[y : y + h, x : x + w], s["pivot"]
        if "bands" in want:
            # 비스듬히 내려다본 윗면을 납작하게 눌러, 옆에서 보는 게임의 발판에 맞춘다.
            art, pivot = np.concatenate([press(art[a:b], tall, gain) for a, b, tall, gain in want["bands"]]), [0, 0]
        if "gain" in want:
            art = press(art, h, want["gain"])
        h, w = art.shape[:2]
        cell = np.zeros((h + h % 2, w + w % 2, 4))
        cell[:h, :w] = art
        out.append((want["name"], cell, pivot))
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
    save(sheet, SHEET)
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
        print(decor(), (paint.ART / "decor.png").stat().st_size, "바이트")
    except paint.Refused as no:
        raise SystemExit(f"멈춤: {no}")
