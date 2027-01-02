"""첫 장면의 소품을 한 장으로 묶는다. 저장소의 원화를 잘라 쓰고, 장갑만 원화의 천으로 새로 마름질한다.

python3 tools/painted/opening.py  (Pillow)
"""

import json
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
CELL = 192
INK = (13, 18, 32)


def cut(atlas, name, box=None):
    base = ROOT / f"docs/design/{atlas}/atlas"
    x, y, w, h = json.loads(base.with_suffix(".json").read_text())["sprites"][name]["rect"]
    art = Image.open(base.with_suffix(".webp")).convert("RGBA").crop((x, y, x + w, y + h))
    return art.crop(box) if box else art


def fit(art, wide, tall=None):
    k = min(wide / art.width, (tall or wide) / art.height)
    return art.resize((round(art.width * k), round(art.height * k)), Image.Resampling.LANCZOS)


def cell(art, foot=False):
    """`foot`이면 아래 끝에 맞춰 세우고, 아니면 가운데에 놓는다."""
    out = Image.new("RGBA", (CELL, CELL))
    y = CELL - art.height if foot else (CELL - art.height) // 2
    out.alpha_composite(art, ((CELL - art.width) // 2, y))
    return out


def keep(art, shape):
    """다각형 안쪽만 남긴다."""
    mask = Image.new("L", (art.width * 4, art.height * 4))
    ImageDraw.Draw(mask).polygon([(x * 4, y * 4) for x, y in shape], fill=255)
    out = art.copy()
    mask = mask.resize(art.size, Image.Resampling.LANCZOS)
    out.putalpha(ImageChops.multiply(art.getchannel("A"), mask))
    return out


def shelf(*, palette_reference=False):
    """찾아갈 사람을 기다리는 물건들. 선반 셋에 원화의 소품을 얹는다."""
    out = Image.new("RGBA", (CELL, CELL))
    # The station wall is visible between shelves. Keep load-bearing uprights.
    draw = ImageDraw.Draw(out)
    if palette_reference:
        # Reproduce the shared palette without changing the other nine sprites.
        draw.rectangle((8, 6, 183, 191), fill=(*INK, 255))
        draw.rectangle((12, 10, 179, 191), fill=(24, 38, 56, 255))
        for x in range(12, 180, 21):
            draw.line((x, 10, x, 191), fill=(17, 28, 44, 255), width=2)
    else:
        for x in (8, 178):
            draw.rectangle((x, 49, x + 5, 191), fill=(*INK, 255))
    rows = [
        (66, [("underworks", "boot", 38), ("skyworks", "basket", 44), ("underworks", "goggles", 40), ("skyworks", "kettle", 30)]),
        (126, [("underworks", "spool", 34), ("skyworks", "bowls", 32), ("underworks", "thimble", 38), ("rigging", "compass", 42)]),
        (184, [("skyworks", "oranges", 44), ("underworks", "map", 44), ("skyworks", "iron", 36), ("skyworks", "scale", 36)]),
    ]
    plank = cut("skyworks", "plank").resize((184, 20), Image.Resampling.LANCZOS)
    for floor, things in rows:
        x = 16
        for atlas, name, tall in things:
            art = fit(cut(atlas, name), 40, tall)
            out.alpha_composite(art, (x + (40 - art.width) // 2, floor - 7 - art.height + 2))
            x += 40
        out.alpha_composite(plank, (4, floor - 9))
    return out


def mitten(cloth, cuff, inside=False):
    """원화의 천을 벙어리장갑으로 마름질한다. 안감에는 꽃을 수놓는다."""
    k, n = 4, CELL * 4
    hand, thumb = Image.new("L", (n, n)), Image.new("L", (n, n))
    d = ImageDraw.Draw(hand)
    d.rounded_rectangle((52 * k, 18 * k, 132 * k, 150 * k), 40 * k, fill=255)
    d.rectangle((56 * k, 96 * k, 128 * k, 146 * k), fill=255)
    lobe = Image.new("L", (n, n))
    ImageDraw.Draw(lobe).rounded_rectangle((112 * k, 62 * k, 150 * k, 134 * k), 19 * k, fill=255)
    thumb = lobe.rotate(-28, center=(126 * k, 126 * k), resample=Image.Resampling.BICUBIC)
    band = Image.new("L", (n, n))
    ImageDraw.Draw(band).rounded_rectangle((46 * k, 138 * k, 138 * k, 176 * k), 9 * k, fill=255)
    out = Image.new("RGBA", (n, n))

    def patch(mask, art, dark=0):
        grown = mask.filter(ImageFilter.MaxFilter(25))
        out.paste((*INK, 255), (0, 0), grown)
        piece = art.resize((n, n), Image.Resampling.LANCZOS).convert("RGB")
        if dark:
            piece = Image.blend(piece, Image.new("RGB", piece.size, INK), dark)
        out.paste(piece, (0, 0), mask)
        # 오른쪽 아래로 그늘, 왼쪽 위로 빛. 원화의 빛과 같은 쪽이다.
        for (dx, dy), color, most in [((-7, -8), INK, 0.42), ((6, 7), (255, 244, 214), 0.3)]:
            edge = ImageChops.subtract(mask, ImageChops.offset(mask, dx * k, dy * k))
            edge = edge.filter(ImageFilter.GaussianBlur(2.4 * k))
            edge = ImageChops.multiply(edge, mask).point(lambda v: round(v * most))
            out.paste((*color, 255), (0, 0), edge)

    patch(thumb, cloth, 0.12)
    patch(hand, cloth)
    patch(band, cuff)
    d = ImageDraw.Draw(out)
    # 듬성듬성한 땀. 세탁소에서 한 번 꿰맨 장갑이다.
    for y in range(32, 132, 16):
        d.line((62 * k, y * k, 62 * k, (y + 8) * k), fill=(250, 228, 184, 255), width=2 * k)
    for x in range(56, 132, 15):
        d.line((x * k, 146 * k, x * k, 168 * k), fill=(*INK, 90), width=2 * k)
    if inside:
        import math

        for r, c in [(17, INK), (14, (201, 60, 44))]:
            for i in range(5):
                a = math.tau * i / 5 - math.pi / 2
                x, y = 92 + 19 * math.cos(a), 82 + 19 * math.sin(a)
                d.ellipse(((x - r) * k, (y - r) * k, (x + r) * k, (y + r) * k), fill=(*c, 255))
        for i in range(5):
            a = math.tau * i / 5 - math.pi / 2
            p = [(92 + r * math.cos(a)) * k for r in (9, 27)], [(82 + r * math.sin(a)) * k for r in (9, 27)]
            d.line((p[0][0], p[1][0], p[0][1], p[1][1]), fill=(255, 176, 120, 255), width=3 * k)
        d.ellipse((83 * k, 73 * k, 101 * k, 91 * k), fill=(*INK, 255))
        d.ellipse((85 * k, 75 * k, 99 * k, 89 * k), fill=(246, 190, 74, 255))
    return out.resize((CELL, CELL), Image.Resampling.LANCZOS)


def swatch(art, box, tint=None):
    piece = art.crop(box).convert("RGB")
    if tint:
        piece = Image.blend(piece, Image.new("RGB", piece.size, tint), 0.45)
    return piece


def sheets():
    bolts = cut("skyworks", "bolts")
    cream = swatch(bolts, (47, 41, 63, 53))
    red, blue = [swatch(bolts, (48, y - 6, 84, y + 6)) for y in (77, 103)]
    blue = Image.blend(blue, Image.new("RGB", blue.size, (72, 132, 158)), 0.55)
    fork = cut("underworks", "maestroReady", (150, 0, 252, 150))
    # 소리굽쇠의 두 갈래를 갈라 두 손가락으로 쓴다. 밑동의 못을 축으로 오므린다.
    near = keep(fork, [(36, 4), (50, 8), (80, 70), (84, 88), (64, 84), (36, 24)])
    far = keep(fork, [(52, 4), (66, 6), (97, 62), (90, 84), (82, 74), (52, 14)])
    arm = keep(fork, [(80, 70), (92, 72), (102, 86), (102, 104), (90, 108), (74, 134), (70, 150), (10, 150), (10, 124), (50, 124), (74, 96)])
    # 못이 칸의 가운데에 오게 옮긴다.
    pin = (83, 74)

    def about(art):
        out = Image.new("RGBA", (CELL, CELL))
        out.alpha_composite(art, (CELL // 2 - pin[0], CELL // 2 - pin[1]))
        return out

    return [
        shelf(palette_reference=True),
        cell(fit(cut("skyworks", "stall"), CELL), foot=True),
        cell(fit(cut("skyworks", "weight"), CELL - 8)),
        cell(fit(cut("underworks", "debris"), 150), foot=True),
        mitten(red, cream),
        mitten(blue, cream),
        mitten(cream, red, inside=True),
        about(near),
        about(far),
        about(arm),
    ]


if __name__ == "__main__":
    art = sheets()
    out = Image.new("RGBA", (CELL * 4, CELL * -(-len(art) // 4)))
    for i, piece in enumerate(art):
        out.paste(piece, (i % 4 * CELL, i // 4 * CELL))
    out = out.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    out = out.convert("RGBA")
    out.paste(shelf(), (0, 0))
    out.save(ROOT / "assets/painted/opening.png", optimize=True)
