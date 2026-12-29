#!/usr/bin/env python3
"""첫 화면의 겹을 배경 원화에서 잘라 assets/title에 쓴다. Pillow와 NumPy가 필요하다. 결과를 커밋하고 CI에서는 돌리지 않는다.

원화 한 장을 셋으로 나눈다. 겹마다 따로 움직여야 도시가 떨어지는 느낌이 난다.
  back.png   앞의 것을 걷어 내고 그 자리를 둘레의 색으로 메운 먼 도시와 하늘
  near.png   왼쪽의 기운 시계탑과 오른쪽의 등 걸이. 원화와 같은 자리에 놓는다
  drift.png  하늘에 떠서 가라앉는 탑 셋. 자리는 아래 DRIFT, src/interface/title.rs의 표와 같다
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "assets/title"
W, H = 1672, 941
# 떠 있는 탑. 원화에서의 왼쪽, 위, 너비, 높이.
DRIFT = [(1480, 172, 122, 168), (1364, 282, 106, 146), (1044, 264, 36, 78)]
TOWER = [(0, 0), (536, 0), (512, 60), (486, 132), (492, 160), (462, 206), (440, 214), (426, 262), (418, 290), (436, 440), (436, 560),
         (380, 520), (352, 396), (348, 548), (308, 552), (306, 440), (290, 462), (250, 612), (214, 640), (190, 760), (0, 760)]
WIRES = [(414, 226), (480, 140), (560, 100), (606, 30), (618, 0), (676, 0), (640, 40), (600, 110), (556, 180), (500, 224), (420, 240)]
ARCH = [(1536, 0), (1672, 0), (1672, 760), (1606, 566), (1572, 526), (1543, 494), (1543, 372), (1566, 352), (1640, 322), (1640, 196), (1628, 236), (1594, 236), (1586, 150), (1536, 120)]


def polygon(*shapes):
    im = Image.new("L", (W, H))
    for points in shapes:
        ImageDraw.Draw(im).polygon(points, fill=255)
    return np.asarray(im) > 0


def disc(x, y, r):
    yy, xx = np.mgrid[:H, :W]
    return (xx - x) ** 2 + (yy - y) ** 2 < r * r


def soft(mask, blur):
    return np.asarray(Image.fromarray((mask * 255).astype("uint8")).filter(ImageFilter.GaussianBlur(blur))) / 255


def solid(mask, size=3):
    """흩어진 점을 지우고 작은 구멍을 메운다."""
    im = Image.fromarray((mask * 255).astype("uint8"))
    im = im.filter(ImageFilter.MaxFilter(size)).filter(ImageFilter.MinFilter(size))
    return np.asarray(im.filter(ImageFilter.MedianFilter(3))) > 127


def fill(rgb, hole):
    """구멍을 둘레의 색에서 번지게 메운다. 성긴 그림에서 촘촘한 그림으로 내려온다."""
    known, value = (~hole).astype("f4"), rgb * (~hole)[..., None]
    stack = [(value, known)]
    while min(stack[-1][1].shape) > 2:
        v, k = stack[-1]
        h, w = (k.shape[0] + 1) // 2 * 2, (k.shape[1] + 1) // 2 * 2
        v = np.pad(v, ((0, h - k.shape[0]), (0, w - k.shape[1]), (0, 0)), "edge")
        k = np.pad(k, ((0, h - k.shape[0]), (0, w - k.shape[1])), "edge")
        s = lambda a: a[::2, ::2] + a[1::2, ::2] + a[::2, 1::2] + a[1::2, 1::2]
        n = s(k)
        m = np.maximum(n, 1e-6)
        stack.append((s(v) / m[..., None] * np.minimum(n, 1)[..., None], np.minimum(n, 1)))
    v, k = stack[-1]
    full = v / np.maximum(k, 1e-6)[..., None]
    for v, k in reversed(stack[:-1]):
        up = Image.fromarray(np.clip(full, 0, 255).astype("uint8")).resize((k.shape[1], k.shape[0]), Image.Resampling.BICUBIC)
        full = v + np.asarray(up, "f4") * (1 - k)[..., None]
    return full


def save(im, name, colors):
    im.quantize(colors, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).save(OUT / name, optimize=True)


def main():
    OUT.mkdir(exist_ok=True)
    art = Image.open(ROOT / "assets/descent.png").convert("RGB")
    # 색을 줄이며 생긴 점무늬를 누른다. 먼 것은 흐려도 되고, 윤곽은 원화가 준다.
    calm = np.asarray(art.filter(ImageFilter.MedianFilter(3)), "f4")
    raw = np.asarray(art, "f4")
    light = calm @ np.array([0.3, 0.59, 0.11], "f4")
    dark = light < 70
    lit = dark | (raw[..., 0] > 140)
    lamps = (disc(48, 162, 36) | disc(328, 520, 26)) & lit
    tower = polygon(TOWER) & (dark | disc(300, 172, 86) | disc(228, 248, 48)) | lamps
    tower |= polygon(WIRES) & (light < 74)
    arch = polygon(ARCH) & dark | disc(1611, 198, 24) & lit
    near = solid(tower) | solid(arch)
    # 아래로 갈수록 안개에 잠긴다.
    yy = np.arange(H, dtype="f4")[:, None]
    fade = np.clip((730 - yy) / 90, 0, 1)
    fade = np.where(np.arange(W) > 1000, np.clip((560 - yy) / 70, 0, 1), fade)
    alpha = soft(near, 0.7) * fade
    # 색판이 투명도를 몇 단계만 담아 띠가 진다. 여덟 단계 사이를 고르게 흩어 메운다.
    b = np.array([[0, 2], [3, 1]])
    for _ in range(2):
        b = np.block([[4 * b, 4 * b + 2], [4 * b + 3, 4 * b + 1]])
    grain = np.tile(b, (H // 8 + 1, W // 8 + 1))[:H, :W] / 64
    alpha = np.where((fade > 0) & (fade < 1), np.floor(alpha * 8 + grain) / 8, alpha)
    rgba = np.dstack([raw, alpha * 255])
    save(Image.fromarray(rgba.astype("uint8"), "RGBA"), "near.png", 128)

    sheet = Image.new("RGBA", (sum(d[2] + 4 for d in DRIFT), max(d[3] for d in DRIFT)))
    drift, x = np.zeros((H, W), bool), 0
    for left, top, w, h in DRIFT:
        box = np.zeros((H, W), bool)
        box[top : top + h, left : left + w] = True
        r, b = calm[..., 0], calm[..., 2]
        body = solid(box & (r < 60) & (light < 104) & (b < 160))
        # 가장 큰 덩어리만 남긴다. 같은 빛의 구름 조각이 따라오지 않는다.
        body = biggest(body, (left, top, w, h))
        drift |= body
        cut = np.dstack([raw, soft(body, 0.6) * 255]).astype("uint8")[top : top + h, left : left + w]
        sheet.paste(Image.fromarray(cut, "RGBA"), (x, 0))
        x += w + 4
    save(sheet, "drift.png", 64)

    hole = np.asarray(Image.fromarray(((near & (fade > 0) | drift) * 255).astype("uint8")).filter(ImageFilter.MaxFilter(9))) > 0
    hole &= yy < 740
    back = np.where(hole[..., None], fill(raw, hole), raw)
    Image.fromarray(np.clip(back, 0, 255).astype("uint8")).quantize(128, dither=Image.Dither.FLOYDSTEINBERG).save(OUT / "back.png", optimize=True)


def biggest(mask, box):
    left, top, w, h = box
    m = mask[top : top + h, left : left + w].copy()
    best = np.zeros_like(m)
    while m.any():
        seed = np.zeros_like(m)
        y, x = np.argwhere(m)[0]
        seed[y, x] = True
        while True:
            grown = seed.copy()
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    grown |= np.roll(np.roll(seed, dy, 0), dx, 1)
            grown &= m
            if grown.sum() == seed.sum():
                break
            seed = grown
        if seed.sum() > best.sum():
            best = seed
        m &= ~seed
    out = np.zeros_like(mask)
    out[top : top + h, left : left + w] = best
    return out


if __name__ == "__main__":
    main()
