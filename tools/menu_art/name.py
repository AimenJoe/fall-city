#!/usr/bin/env python3
"""제목 글자를 구워 게임(assets/title/name.png)과 로딩 화면(web/icons/title.png)이 같은 그림을 쓰게 한다.
Pillow와 NumPy가 필요하다. 글자는 레포의 고운바탕이다. 결과를 커밋하고 CI에서는 돌리지 않는다."""
from pathlib import Path
import random

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
K = 3  # 게임 좌표 1에 세 점
W, H = 470, 150  # src/menu/scene.rs의 NAME과 같다
CREAM, MOON, BRASS = (255, 252, 240), (255, 222, 164), (250, 211, 146)


def face(size):
    return ImageFont.truetype(str(ROOT / "assets/type/serif.ttf"), round(size * K))


def letters():
    """글자마다 조금씩 더 내려앉는다. 앞의 두 글자가 이름처럼 가장 먼저 떨어진다."""
    im = Image.new("L", (W * K, H * K))
    d, x = ImageDraw.Draw(im), 10 * K
    font = face(80)
    for c, drop, turn in zip("추락하는 도시", (0, 7, 2, 0, 0, 0, 0), (0, 4, 0, 0, 0, 0, 0)):
        one = Image.new("L", im.size)
        ImageDraw.Draw(one).text((x, (4 + drop) * K), c, font=font, fill=255, stroke_width=1)
        if turn:
            one = one.rotate(-turn, Image.Resampling.BICUBIC, center=(x + 36 * K, 46 * K))
        im = ImageChops.lighter(im, one)
        x += d.textlength(c, font=font) * (0.62 if c == " " else 0.985)
    return im


def ramp(stops):
    ys = np.linspace(0, 1, H * K)
    cols = [np.interp(ys, [s[0] for s in stops], [s[1][i] for s in stops]) for i in range(3)]
    return Image.fromarray(np.repeat(np.stack(cols, -1)[:, None], W * K, 1).astype("uint8"), "RGB")


def crack(k):
    """왼쪽 위에서 오른쪽 아래로 가는 금. x마다의 높이."""
    rng, points, x = random.Random(11), [], -10
    while x < W + 20:
        points.append((x, 59 + x * 0.045 + rng.uniform(-3.4, 3.4)))
        x += rng.uniform(9, 24)
    xs, ys = zip(*points)
    return np.interp(np.arange(W * K) / K, xs, ys) * k


def name():
    whole = letters()
    a = np.asarray(whole)
    yy = np.arange(H * K)[:, None]
    line = crack(K)[None]
    upper = np.where(yy < line - 0.7 * K, a, 0).astype("uint8")
    lower = np.where(yy > line + 0.7 * K, a, 0).astype("uint8")
    # 금 아래가 조금 미끄러져 내려앉는다.
    lower = np.roll(np.roll(lower, round(3.2 * K), 0), round(2.6 * K), 1)
    shape = Image.fromarray(np.maximum(upper, lower))
    bits = Image.new("L", shape.size)
    rng = random.Random(4)
    for _ in range(26):
        x = rng.uniform(40, 220) if rng.random() < 0.72 else rng.uniform(220, 440)
        y = 94 + rng.random() ** 1.5 * 44
        r = rng.uniform(0.8, 2.9) * (1.25 - (y - 94) / 60)
        t = rng.uniform(0, 6.28)
        ImageDraw.Draw(bits).polygon([((x + r * m * np.cos(t + q)) * K, (y + r * m * np.sin(t + q)) * K) for q, m in ((0, 1.3), (2.0, 0.8), (3.3, 1.1), (4.7, 0.6))], fill=235)
    shape = ImageChops.lighter(shape, bits)
    out = Image.new("RGBA", shape.size)

    def lay(alpha, color, much, dx=0, dy=0):
        im = Image.new("RGBA", shape.size, color + (0,))
        im.putalpha(ImageChops.offset(alpha, round(dx * K), round(dy * K)).point(lambda v: round(v * much)))
        out.alpha_composite(im)

    lay(shape.filter(ImageFilter.GaussianBlur(9 * K)), (2, 12, 24), 0.85, 0, 2)
    lay(shape.filter(ImageFilter.GaussianBlur(1.2 * K)), (2, 12, 24), 0.9, 0, 2)
    paint = ramp([(0, CREAM), (0.42, CREAM), (0.62, MOON), (0.8, (214, 150, 96)), (1, (160, 104, 84))]).convert("RGBA")
    paint.putalpha(shape)
    out.alpha_composite(paint)
    # 금의 윗입술에 달빛이 걸린다.
    lip = np.where((yy < line - 0.7 * K) & (yy > line - 1.9 * K), a, 0).astype("uint8")
    lay(Image.fromarray(lip), (255, 255, 255), 0.9)
    small = Image.new("L", shape.size)
    d, x = ImageDraw.Draw(small), 262 * K
    for c in "FALL CITY":
        d.text((x, 121 * K), c, font=face(17), fill=255)
        x += d.textlength(c, font=face(17)) + 7.5 * K
    lay(small.filter(ImageFilter.GaussianBlur(1.5 * K)), (2, 12, 24), 0.9, 0, 1)
    lay(small, BRASS, 1)
    return out


def main():
    art = name().quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)
    for path in ("assets/title/name.png", "web/icons/title.png"):
        art.save(ROOT / path, optimize=True)


if __name__ == "__main__":
    main()
