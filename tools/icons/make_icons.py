#!/usr/bin/env python3
"""앱 아이콘과 로딩 화면 그림을 그려 web/icons에 쓴다. Pillow가 필요하다. 결과를 커밋하고 CI에서는 돌리지 않는다."""
from pathlib import Path
import math
import random

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "web/icons"
N = 1024  # 그림을 그리는 좌표
SS = 2  # 이 배로 그려서 줄인다
CREAM, GOLD, ORANGE = (255, 238, 200), (255, 203, 82), (240, 132, 52)
TEAL, TEAL_DARK, INK = (82, 208, 200), (24, 116, 128), (7, 20, 36)
VIOLET = (178, 128, 255)


def layer():
    return Image.new("RGBA", (N * SS, N * SS), (0, 0, 0, 0))


def curve(start, *parts):
    """시작점과 (조절점, 조절점, 끝점) 묶음을 잇는 3차 베지어."""
    out, a = [start], start
    for b, c, d in parts:
        for i in range(1, 33):
            t = i / 32
            u = 1 - t
            out.append(tuple(u**3 * a[k] + 3 * u * u * t * b[k] + 3 * u * t * t * c[k] + t**3 * d[k] for k in (0, 1)))
        a = d
    return out


def poly(im, points, color):
    ImageDraw.Draw(im).polygon([(x * SS, y * SS) for x, y in points], fill=color)


def disc(im, x, y, r, color, ry=None):
    ry = ry or r
    ImageDraw.Draw(im).ellipse([(x - r) * SS, (y - ry) * SS, (x + r) * SS, (y + ry) * SS], fill=color)


def ramp(stops):
    """세로 그러데이션. stops는 (0..1 자리, 색)."""
    strip = Image.new("RGB", (1, N * SS))
    for y in range(N * SS):
        t = y / (N * SS - 1)
        for (p, a), (q, b) in zip(stops, stops[1:]):
            if t <= q:
                k = (t - p) / (q - p)
                strip.putpixel((0, y), tuple(round(a[i] + (b[i] - a[i]) * k) for i in range(3)))
                break
    return strip.resize((N * SS, N * SS)).convert("RGBA")


def shaded(shape, stops):
    """shape의 모양을 세로 그러데이션으로 칠한다."""
    out = ramp(stops)
    out.putalpha(shape.getchannel("A"))
    return out


def grown(shape, size, color):
    """shape를 size만큼 부풀린 한 색 테두리."""
    a = shape.getchannel("A").filter(ImageFilter.GaussianBlur(size * SS * 0.55)).point(lambda v: min(255, max(0, (v - 14) * 9)))
    out = Image.new("RGBA", shape.size, color + (0,))
    out.putalpha(a)
    return out


def glow(shape, size, color, strength):
    a = shape.getchannel("A").filter(ImageFilter.GaussianBlur(size * SS)).point(lambda v: round(v * strength))
    out = Image.new("RGBA", shape.size, color + (0,))
    out.putalpha(a)
    return out


HOOD = curve(
    (742, 520),
    ((742, 700), (610, 772), (500, 772)),
    ((372, 772), (262, 690), (262, 545)),
    ((262, 440), (236, 330), (176, 236)),
    ((300, 236), (400, 262), (500, 276)),
    ((640, 292), (742, 380), (742, 520)),
)
FACE = (560, 540, 168)
CLOAK = curve(
    (322, 1200),
    ((322, 900), (390, 760), (520, 742)),
    ((660, 742), (752, 880), (786, 1200)),
)
SCARF = curve(
    (330, 700),
    ((440, 772), (620, 778), (716, 690)),
    ((738, 740), (738, 776), (716, 806)),
    ((600, 880), (430, 872), (318, 790)),
    ((300, 766), (306, 730), (330, 700)),
)
TAIL = curve(
    (352, 742),
    ((250, 742), (190, 826), (40, 800)),
    ((90, 860), (70, 900), (20, 946)),
    ((190, 960), (330, 900), (392, 832)),
)


def runner(dx, dy):
    """두건을 쓴 주인공의 윗몸. 테두리까지 그린 그림과 모양만 있는 그림을 돌려준다."""
    parts = []
    for shape, stops in (
        (TAIL, [(0, GOLD), (0.74, GOLD), (0.95, ORANGE), (1, ORANGE)]),
        (CLOAK, [(0, TEAL), (0.76, TEAL), (1, TEAL_DARK)]),
        (SCARF, [(0, GOLD), (0.74, (255, 214, 104)), (0.86, ORANGE), (1, ORANGE)]),
        (HOOD, [(0, (255, 250, 232)), (0.4, (255, 250, 234)), (0.76, (232, 204, 170)), (1, (232, 204, 170))]),
    ):
        im = layer()
        poly(im, [(x + dx, y + dy) for x, y in shape], (255, 255, 255, 255))
        parts.append((im, shaded(im, stops)))
    whole = layer()
    for shape, _ in parts:
        whole.alpha_composite(shape)
    out = grown(whole, 17, INK)
    for i, (shape, paint) in enumerate(parts):
        if i:
            edge = grown(shape, 9, INK)
            edge.putalpha(ImageChops.multiply(edge.getchannel("A"), whole.getchannel("A")))
            out.alpha_composite(edge)
        out.alpha_composite(paint)
    x, y, r = FACE[0] + dx, FACE[1] + dy, FACE[2]
    disc(out, x, y, r, INK + (255,), r * 1.04)
    for ex in (x - 24, x + 84):
        ImageDraw.Draw(out).rounded_rectangle(
            [(ex - 21) * SS, (y - 56) * SS, (ex + 21) * SS, (y + 54) * SS], 21 * SS, fill=(255, 255, 255, 255)
        )
    return out, whole


def clock(im, x, y, r):
    """달이 곧 시계판이다."""
    face = layer()
    disc(face, x, y, r, (255, 255, 255, 255))
    im.alpha_composite(glow(face, 60, (255, 214, 140), 0.75))
    im.alpha_composite(shaded(face, [(0, (255, 236, 178)), (0.4, (255, 211, 128)), (0.8, (226, 146, 78)), (1, (226, 146, 78))]))
    marks = layer()
    d = ImageDraw.Draw(marks)
    ring = (118, 74, 48, 255)
    for q, w in ((r - 16, 12), (r - 84, 6)):
        d.ellipse([(x - q) * SS, (y - q) * SS, (x + q) * SS, (y + q) * SS], outline=ring, width=w * SS)
    for i in range(12):
        a = i * math.pi / 6
        c, s = math.sin(a), -math.cos(a)
        inner, w = (74, 20) if i % 3 == 0 else (64, 12)
        d.line([((x + c * (r - 34)) * SS, (y + s * (r - 34)) * SS), ((x + c * (r - inner)) * SS, (y + s * (r - inner)) * SS)], fill=ring, width=w * SS)
    im.alpha_composite(marks)


def city(im, base, tallest, color, seed, lean, lit):
    """기울어 가라앉는 탑들. 창 몇 개에는 불이 켜져 있다."""
    rng = random.Random(seed)
    x = -40
    while x < N + 40:
        w = rng.randint(46, 92)
        h = tallest * rng.uniform(0.3, 1)
        cap = w * rng.uniform(0.9, 1.7)

        def at(u, v):
            return (x + u * w + lean * v, base - v)

        poly(im, [at(0, -200), at(0, h), at(1, h), at(1, -200)], color)
        poly(im, [at(-0.14, h), at(0.5, h + cap), at(1.14, h)], color)
        if lit and rng.random() < 0.75:
            v = h * rng.uniform(0.55, 0.8)
            poly(im, [at(0.36, v), at(0.36, v + 30), at(0.5, v + 42), at(0.64, v + 30), at(0.64, v)], (255, 206, 120, 255))
        x += w * rng.uniform(0.95, 1.3)
    poly(im, [(0, base), (N, base), (N, N), (0, N)], color)


def icon():
    im = ramp([(0, (6, 26, 52)), (0.42, (18, 92, 116)), (0.75, (12, 56, 84)), (1, (5, 18, 36))])
    clock(im, 560, 440, 372)
    city(im, 960, 330, (14, 72, 98, 255), 12, 0.16, False)
    city(im, 1010, 230, (7, 32, 54, 255), 5, 0.16, True)
    # 잔상: 한 박자 뒤에 남은 같은 모습.
    _, whole = runner(-128, -74)
    alpha = whole.getchannel("A")
    im.alpha_composite(glow(whole, 30, VIOLET, 0.9))
    for color, a in (
        (VIOLET, alpha.point(lambda v: round(v * 0.82))),
        ((236, 218, 255), ImageChops.subtract(grown(whole, 15, VIOLET).getchannel("A"), alpha)),
    ):
        tint = Image.new("RGBA", im.size, color + (0,))
        tint.putalpha(a)
        im.alpha_composite(tint)
    im.alpha_composite(runner(34, 10)[0])
    return im.convert("RGB")


def sized(im, size):
    return im.resize((size, size), Image.Resampling.LANCZOS)


def rounded(im, size):
    out = sized(im, size).convert("RGBA")
    mask = Image.new("L", (size * 4, size * 4))
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, size * 4 - 1, size * 4 - 1], size * 4 * 0.22, fill=255)
    out.putalpha(mask.resize((size, size), Image.Resampling.LANCZOS))
    return out


def title():
    """첫 화면의 제목(src/interface.rs의 Title). 로딩에서 메뉴로 넘어갈 때 글자가 움직이지 않게 자리까지 맞춘다."""
    k = 3
    w, h = 460, 140  # 게임 좌표. 가운데는 화면 가운데에서 왼쪽으로 145, 위는 84다.
    im = Image.new("RGBA", (w * k, h * k), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    brass = (250, 211, 146, 255)
    for text, y, size, color in (("F A L L    C I T Y", 105, 24, brass), ("추락하는 도시", 177, 73, (255, 255, 255, 255))):
        font = ImageFont.truetype(str(ROOT / "assets/type/serif.ttf"), size * k)
        _, top, _, bottom = d.textbbox((0, 0), text, font=font)
        x = (w * k - d.textlength(text, font=font)) / 2
        y = (y - 84) * k - (top + bottom) / 2
        for drop, c in ((2 * k, (0, 0, 0, 140)), (0, color)):
            over = Image.new("RGBA", im.size, (0, 0, 0, 0))
            ImageDraw.Draw(over).text((x, y + drop), text, font=font, fill=c)
            im.alpha_composite(over)
    return im


def main():
    OUT.mkdir(exist_ok=True)
    art = icon()
    rounded(art, 192).save(OUT / "icon-192.png", optimize=True)
    rounded(art, 512).save(OUT / "icon-512.png", optimize=True)
    sized(art, 512).save(OUT / "maskable-512.png", optimize=True)
    sized(art, 180).save(OUT / "apple-touch-icon.png", optimize=True)
    title().quantize(96, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).save(OUT / "title.png", optimize=True)
    Image.open(ROOT / "assets/descent.png").convert("RGB").save(OUT / "sky.webp", quality=60, method=6)


if __name__ == "__main__":
    main()
