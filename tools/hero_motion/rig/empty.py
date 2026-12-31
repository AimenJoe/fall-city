"""The clerk before the report: the same body with nothing in the right hand.

CEL_OUT=... blender -b ... -P bake.py -- empty, then python3 empty.py. Pillow and numpy.
"""

import os
from pathlib import Path

# Standing, walking, jumping, turning, and the steps between them.
CELLS = [
    *range(32),
    *range(100, 141),
    *range(172, 175),
    *range(183, 192),
    197,
    198,
    *range(229, 234),
    *range(238, 244),
    247,
    286,
    290,
]
ROW = 16


def pack(name="empty", cells=CELLS):
    import numpy as np
    from PIL import Image
    from outline import loose, silhouette

    src = Path(os.environ.get("CEL_OUT", "/tmp/cel-frames"))
    out = Path(__file__).resolve().parents[3] / "assets/hook"
    # The colours the other sheets already share, so the body does not change hue.
    body = np.array(Image.open(out / "cels.png").convert("RGBA")).reshape(-1, 4)
    palette = np.unique(body, axis=0)
    assert len(palette) <= 256
    sheet = Image.new("RGBA", (192 * ROW, 192 * -(-len(cells) // ROW)))
    for k, i in enumerate(cells):
        cell = Image.open(src / f"{name}{i:03}.png").convert("RGBA")
        assert cell.size == (384, 384), (name, i, cell.size)
        cell = cell.resize((192, 192), Image.Resampling.LANCZOS)
        assert loose(cell) < 9, (i, loose(cell))
        sheet.paste(silhouette(cell), (k % ROW * 192, k // ROW * 192))
    seen, at = np.unique(np.array(sheet).reshape(-1, 4), axis=0, return_inverse=True)

    def weigh(c):
        c = c.astype("f4")
        return np.concatenate([c[:, :3] * (c[:, 3:] / 255), c[:, 3:]], 1)

    a, b = weigh(seen), weigh(palette)
    near = [
        ((a[n : n + 4096, None] - b[None]) ** 2).sum(2).argmin(1)
        for n in range(0, len(a), 4096)
    ]
    index = np.concatenate(near)[at.ravel()].astype("u1")
    image = Image.fromarray(index.reshape(sheet.height, sheet.width), "P")
    image.putpalette([int(v) for c in palette for v in c[:3]])
    alpha = bytes(int(c[3]) for c in palette)
    image.save(out / f"{name}.png", optimize=True, transparency=alpha)


if __name__ == "__main__":
    import sys
    if "--gait" in sys.argv:
        pack("gait", range(64))
    else:
        pack()
