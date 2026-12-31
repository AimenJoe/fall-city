#!/usr/bin/env python3
"""그림 생성 도구에서 받은 그림을 게임 그림으로 바꾼다. numpy, scipy, pillow가 필요하다.

  paint.py prompt flyer              붙여 넣을 프롬프트를 찍는다
  paint.py take 받은그림.png flyer "만든 도구"  검사하고, 원본을 WebP로 들이고, 굽는다
  paint.py bake                      들여 둔 원본에서 게임 그림과 표를 다시 굽는다
  paint.py look flyer 폴더           게임 크기로 밝은 데, 어두운 데, 흑백, 색약으로 본다
  paint.py tile 벽.png 폴더          이어 붙이는 무늬의 이음매를 잰다
"""
import hashlib
import json
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image, UnidentifiedImageError
from scipy import ndimage as nd

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PIECES = json.loads((HERE / "pieces.json").read_text())
SOURCE = HERE / "source"
ART = ROOT / "assets/painted"
TABLE = ROOT / "src/painted/sheet.rs"
GAP = 4
# 그림체 기준의 외곽선 색.
INK = "#10182C"


class Refused(Exception):
    """다시 받아야 하는 그림. 글은 무엇을 고쳐 청할지 말한다."""


def known(piece):
    if piece not in PIECES:
        raise Refused(f"'{piece}'라는 그림 이름이 없다. 있는 것: {', '.join(PIECES)}")
    return PIECES[piece]


def opened(path):
    """그림 파일을 끝까지 읽는다. 없거나 깨졌으면 한 줄로 말한다."""
    try:
        with Image.open(path) as image:
            image.load()
        return image
    except (FileNotFoundError, IsADirectoryError):
        raise Refused(f"'{path}' 파일이 없다. 자리와 이름을 본다") from None
    except UnidentifiedImageError:
        raise Refused(f"'{path}'은 그림 파일이 아니다. 도구에서 내려받은 PNG를 준다") from None
    except (OSError, SyntaxError):
        raise Refused(f"'{path}'을 끝까지 읽지 못했다. 받다가 끊긴 파일일 수 있으니 다시 내려받는다") from None


def where(spec, name):
    """멈출 때 어느 자세인지 자리와 우리말로 부른다. 예: 왼쪽 아래 'aim'(겨누기)"""
    cols, rows = spec["grid"]
    c, r = next((c, r) for n, c, r in spec["poses"] if n == name)
    across = {1: [""], 2: ["왼쪽", "오른쪽"], 3: ["왼쪽", "가운데", "오른쪽"]}.get(cols) or [f"{i + 1}번째" for i in range(cols)]
    down = {1: [""], 2: ["위", "아래"]}.get(rows) or [f"{i + 1}줄" for i in range(rows)]
    say = spec.get("say", {}).get(name)
    return f"{across[c]} {down[r]} '{name}'".strip() + (f"({say})" if say else "")


def prompt(piece):
    known(piece)
    text = (HERE / f"prompt/{piece}.txt").read_text()
    for part in ("style", "world"):
        text = text.replace("{%s}" % part, (HERE / f"prompt/{part}.txt").read_text().rstrip("\n"))
    return text


def rgb(code):
    return np.array([int(code[i : i + 2], 16) for i in (1, 3, 5)], float)


def chunks(path):
    """PNG 보조 덩어리의 이름. caBX는 만든 곳을 적은 C2PA다."""
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        return []
    at, names = 8, []
    while at + 8 <= len(data):
        size, name = struct.unpack_from(">I4s", data, at)
        names.append(name.decode("latin1"))
        at += size + 12
    return sorted(set(names) - {"IHDR", "IDAT", "IEND"})


# ---- 바탕
def clear(image):
    """투명한 바탕이면 그대로, 한 가지 색이면 지운다. 0에서 1까지의 RGBA."""
    a = np.asarray(image.convert("RGBA")).astype(float) / 255
    if (a[..., 3] < 0.05).mean() > 0.2:
        a[..., 3] = np.clip((a[..., 3] - 0.06) / 0.94, 0, 1)
        return a
    c = a[..., :3] * 255
    rim = np.concatenate([c[:6].reshape(-1, 3), c[-6:].reshape(-1, 3), c[:, :6].reshape(-1, 3), c[:, -6:].reshape(-1, 3)])
    key = np.median(rim, 0)
    if (np.abs(rim - key).max(1) > 20).mean() > 0.03:
        raise Refused("바탕이 투명하지도, 한 가지 색이지도 않다(체크무늬나 그림자). 같은 대화에서 "
                      '"Extract the drawings onto a fully transparent background."를 청한다')
    far = np.abs(c - key).max(2)
    near = far < 26
    lab, _ = nd.label(near)
    edge = np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]]))
    ground = np.isin(lab, edge[edge > 0])
    # 날개와 몸 사이에 갇힌 바탕. 바탕색 그대로인 큰 덩어리만 지운다.
    lab, n = nd.label(far < 9)
    size = nd.sum(far < 9, lab, np.arange(1, n + 1))
    ground |= np.isin(lab, 1 + np.flatnonzero(size > far.size * 0.0004))
    # 바탕과 섞인 가장자리는 깎지 않고, 바탕색을 빼고 그만큼 비치게 한다.
    band = nd.binary_dilation(ground, iterations=2) & ~ground
    alpha = np.where(ground, 0, 1.0)
    alpha[band] = np.clip(far[band] / 90, 0.05, 1)
    mixed = band & (alpha < 1)
    c[mixed] = (c[mixed] - (1 - alpha[mixed, None]) * key) / alpha[mixed, None]
    return np.dstack([c.clip(0, 255) / 255, alpha])


def mark(w, h):
    """보이는 ✦가 찍히는 자리와 반지름. 그림 넓이의 제곱근에 비례한다."""
    k = (w * h) ** 0.5
    return w - 0.118 * k, h - 0.12 * k, 0.032 * k


# ---- 자세
def cut(a, spec):
    """칸마다 한 자세. 칸을 넘은 날개도 몸이 있는 칸에 붙는다. 빈칸에 있는 것은 버린다."""
    h, w = a.shape[:2]
    cols, rows = spec["grid"]
    solid = a[..., 3] > 0.35
    lab, n = nd.label(nd.binary_dilation(solid, iterations=2))
    ids = np.arange(1, n + 1)
    area = nd.sum(solid, lab, ids)
    mid = nd.center_of_mass(solid, lab, ids)
    boxes = nd.find_objects(lab)
    wanted = {(c, r): name for name, c, r in spec["poses"]}
    parts, dropped = {name: [] for name in wanted.values()}, []
    big = np.median(sorted(area)[-len(wanted) :]) if n else 0
    for i in range(n):
        cell = (min(cols - 1, int(mid[i][1] * cols / w)), min(rows - 1, int(mid[i][0] * rows / h)))
        ys, xs = boxes[i]
        if area[i] < big * 0.004:
            continue
        if xs.stop - xs.start > w / cols * 1.35 or ys.stop - ys.start > h / rows * 1.35:
            raise Refused("두 자세가 붙어 있다. 더 넓은 여백을 청한다")
        if cell in wanted:
            parts[wanted[cell]].append(i + 1)
        else:
            dropped.append((cell, float(area[i] / big)))
    mx, my, mr = mark(w, h)
    yy, xx = np.mgrid[0:h, 0:w]
    star = (xx - mx) ** 2 + (yy - my) ** 2 < mr**2
    out = {}
    # 그림 끝에 닿은 자세는 그 너머가 잘린 것이다.
    rim = max(3, round(max(w, h) * 0.003))
    for name, own in parts.items():
        if not own or sum(area[i - 1] for i in own) < big * 0.25:
            raise Refused(f"{where(spec, name)} 자세가 제 칸에 없거나 옆 자세와 붙어 있다. 자세마다의 칸과 여백을 다시 청한다")
        mine = np.isin(lab, own)
        ys, xs = np.nonzero(mine & solid)
        if min(xs.min(), ys.min(), w - 1 - xs.max(), h - 1 - ys.max()) < rim:
            raise Refused(f"{where(spec, name)} 자세가 그림 끝에 닿아 잘렸다. 칸마다의 여백을 더 청한다")
        if (mine & star & solid).any():
            raise Refused(f"{where(spec, name)} 자세가 ✦가 찍히는 오른쪽 아래와 겹친다. 그 칸을 비워 다시 청한다")
        out[name] = np.dstack([a[..., :3], a[..., 3] * mine])
    return out, dropped


def blob(a, code, loose=34):
    """그 색으로 칠한 가장 큰 덩어리의 가운데."""
    c = a[..., :3] * 255
    far = np.abs(c - rgb(code)).max(2)
    # 몸통의 남색은 외곽선 먹색과 가깝다. 먹색에 더 가까운 점은 선으로 본다.
    hit = (far < loose) & (far < np.abs(c - rgb(INK)).max(2)) & (a[..., 3] > 0.8)
    hit = nd.binary_closing(hit, iterations=3)
    lab, n = nd.label(hit)
    if n == 0:
        return None
    area = nd.sum(hit, lab, np.arange(1, n + 1))
    k = 1 + int(np.argmax(area))
    # 얼룩진 몸통은 작은 조각만 잡힌다. 그 가운데는 자세마다 달라 몸이 흔들린다.
    if area[k - 1] < (a[..., 3] > 0.8).sum() * 0.01:
        return None
    y, x = nd.center_of_mass(lab == k)
    return x, y


def box(a):
    ys, xs = np.nonzero(a[..., 3] > 0.1)
    return xs.min(), ys.min(), xs.max() + 1, ys.max() + 1


def shrink(a, k):
    """비치는 만큼 색을 곱한 채 줄여, 가장자리에 바탕색이 끼지 않는다."""
    size = max(1, round(a.shape[1] * k)), max(1, round(a.shape[0] * k))
    pre = np.dstack([a[..., :3] * a[..., 3:], a[..., 3]]).astype("float32")
    ch = [np.asarray(Image.fromarray(pre[..., i]).resize(size, Image.LANCZOS)) for i in range(4)]
    alpha = np.clip(ch[3], 0, 1)
    col = np.stack(ch[:3], 2) / np.maximum(alpha, 1e-4)[..., None]
    return np.dstack([np.clip(col, 0, 1) * (alpha > 0.004)[..., None], alpha])


def middle(a, spec):
    """자세를 맞출 자리. 몸통 색이 없는 그림(탄)은 테두리의 한가운데를 쓴다."""
    if spec["anchor"]:
        return blob(a, spec["anchor"])
    x0, y0, x1, y1 = box(a)
    return (x0 + x1) / 2, (y0 + y1) / 2


def fits(spec, sha):
    """nudge는 그림 한 장의 점 자리다. 다른 그림에 쓰면 자세마다 몸이 튄다."""
    if spec["nudge"] and spec.get("nudge_for") != sha:
        raise Refused("pieces.json의 nudge는 다른 그림에 맞춘 자리다. 이 그림에서 다시 재어 적고 "
                      f'"nudge_for"를 "{sha}"로 바꾼다. 재기 전이면 nudge를 {{}}로 비워 몸통 색으로 먼저 찾아 본다')


def lens(poses, pins, spec, k):
    """기준점에서 렌즈까지. 예고 자세의 렌즈는 몸통 맨 앞에 있다. 색으로 찾으면 붉은 천과 헷갈린다."""
    tell = spec["tell"]
    px, py = pins[tell]
    tall = 4 * spec["dense"] / k
    y0, y1 = int(max(0, py - tall)), int(py + tall)
    xs = np.nonzero(poses[tell][y0:y1, :, 3] > 0.5)[1]
    tip = xs.min() if spec["faces"] < 0 else xs.max()
    at = spec["nudge"].get("eye") or (tip - spec["faces"] * 3 * spec["dense"] / k, py)
    return [round(float((v - o) * k / spec["dense"]), 1) for v, o in zip(at, (px, py))]


def build(image, spec):
    """자세를 몸통에 맞춰 같은 칸에 놓는다. 기준점과 눈의 자리는 게임 단위로 준다."""
    poses, dropped = cut(clear(image), spec)
    wide = max(box(poses[n])[2] - box(poses[n])[0] for n in spec["measure"])
    k = spec["span"] * spec["dense"] / wide
    if k > 1.5:
        raise Refused(f"그림이 작다(가장 넓은 자세가 {wide}px). 전체 크기로 저장한 파일인지 본다")
    pins = {}
    for name, a in poses.items():
        pin = spec["nudge"].get(name) or middle(a, spec)
        if pin is None:
            raise Refused(f"{where(spec, name)}에서 몸통 색({spec['anchor']})을 한 덩어리로 찾지 못했다. "
                          "pieces.json의 nudge에 모든 자세에 있는 한 점의 자리를 적고, nudge_for에 받은 파일의 지문(sha256)을 적는다")
        pins[name] = pin
    reach = [0, 0, 0, 0]
    for name, a in poses.items():
        x0, y0, x1, y1 = box(a)
        px, py = pins[name]
        reach = [max(r, v) for r, v in zip(reach, (px - x0, py - y0, x1 - px, y1 - py))]
    # 반으로 줄인 판도 점이 맞도록 칸과 기준점을 네 점 단위로 둔다.
    left, top, right, low = (int(np.ceil(v * k / 4) * 4 + 4) for v in reach)
    cells = []
    for name, _, _ in spec["poses"]:
        a, (px, py) = poses[name], pins[name]
        x0, y0, x1, y1 = box(a)
        part = shrink(a[y0:y1, x0:x1], k)
        cell = np.zeros((top + low, left + right, 4))
        x, y = round(left + (x0 - px) * k), round(top + (y0 - py) * k)
        x, y = max(0, x), max(0, y)
        part = part[: cell.shape[0] - y, : cell.shape[1] - x]
        cell[y : y + part.shape[0], x : x + part.shape[1]] = part
        cells.append(cell)
    look = lens(poses, pins, spec, k) if spec["tell"] else (0.0, 0.0)
    return {"cells": cells, "pivot": (left, top), "eye": look, "scale": k, "dropped": dropped}


# ---- 굽기
def sheet(got):
    """윗줄은 제 크기, 아랫줄은 반. 작은 화면에서 그림이 자글거리지 않는다."""
    h, w = got["cells"][0].shape[:2]
    n = len(got["cells"])
    out = np.zeros((h + GAP + h // 2, n * (w + GAP) - GAP, 4))
    for i, cell in enumerate(got["cells"]):
        out[:h, i * (w + GAP) : i * (w + GAP) + w] = cell
        half = shrink(cell, 0.5)
        x = i * (w // 2 + GAP)
        out[h + GAP : h + GAP + h // 2, x : x + w // 2] = half
    whole = Image.fromarray((out * 255 + 0.5).astype("uint8"), "RGBA")
    return whole.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE)


def row(piece, spec, got):
    h, w = got["cells"][0].shape[:2]
    px, py = got["pivot"]
    return (
        f"pub const {piece.upper()}: Option<Sheet> = Some(Sheet {{\n"
        f'    png: include_bytes!("../../assets/painted/{piece}.png"),\n'
        f"    cell: ({w}., {h}.),\n    pivot: ({px}., {py}.),\n    gap: {GAP}.,\n"
        f"    dense: {spec['dense']}.,\n    faces: {float(spec['faces'])},\n"
        f"    eye: ({float(got['eye'][0])}, {float(got['eye'][1])}),\n}});\n"
    )


def bake():
    ART.mkdir(parents=True, exist_ok=True)
    text = "//! tools/painted/paint.py가 쓴 표. 손으로 고치지 않는다.\n"
    rows, some = "", False
    for piece, spec in PIECES.items():
        raw = SOURCE / f"{piece}.webp"
        if not raw.exists():
            rows += f"pub const {piece.upper()}: Option<Sheet> = None;\n"
            continue
        some = True
        fits(spec, json.loads((SOURCE / f"{piece}.json").read_text())["sha256"])
        got = build(Image.open(raw), spec)
        sheet(got).save(ART / f"{piece}.png", optimize=True)
        rows += row(piece, spec, got)
    TABLE.parent.mkdir(parents=True, exist_ok=True)
    TABLE.write_text(text + "use super::Sheet;\n" + rows)
    return some


def take(path, piece, tool):
    spec = known(piece)
    image = opened(path)
    sha = hashlib.sha256(Path(path).read_bytes()).hexdigest()
    fits(spec, sha)
    got = build(image, spec)
    SOURCE.mkdir(exist_ok=True)
    # 원본 파일은 저장소에 넣지 않는다. 같은 크기의 WebP와, 원본을 가리키는 지문만 둔다.
    image.convert("RGBA").save(SOURCE / f"{piece}.webp", quality=92, alpha_quality=100, method=6)
    note = {
        "sha256": sha,
        "size": list(image.size),
        "bytes": Path(path).stat().st_size,
        "chunks": chunks(Path(path)),
        "made_with": tool,
    }
    (SOURCE / f"{piece}.json").write_text(json.dumps(note, ensure_ascii=False, indent=2) + "\n")
    bake()
    return got, note


# ---- 보기
NIGHT, CLOUD = (20, 58, 84), (214, 224, 232)
SHIFT = {  # Machado 2009, 정도 1.0. 선형 RGB에 곱한다.
    "protan": [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
    "deutan": [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
}


def linear(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - 0.055)


def light(c):
    return linear(c) @ [0.2126, 0.7152, 0.0722]


def over(a, ground):
    return a[..., :3] * a[..., 3:] + np.array(ground) / 255 * (1 - a[..., 3:])


def look(piece, folder):
    """폰(844×390, 세 배 밀도)에서 보이는 점 크기로 줄여 견준다."""
    spec, folder = known(piece), Path(folder)
    if not (SOURCE / f"{piece}.webp").exists():
        raise Refused(f"'{piece}'은 아직 들인 그림이 없다. paint.py take로 먼저 들인다")
    folder.mkdir(parents=True, exist_ok=True)
    got = build(Image.open(SOURCE / f"{piece}.webp"), spec)
    phone = [shrink(c, 390 / 540 * 3 / spec["dense"]) for c in got["cells"]]
    line = np.concatenate(phone, 1)
    rows = [over(line, NIGHT), over(line, CLOUD)]
    rows.append(np.repeat(srgb(light(rows[0]))[..., None], 3, 2))
    rows += [srgb(linear(rows[0]) @ np.array(m).T) for m in SHIFT.values()]
    picture = Image.fromarray((np.concatenate(rows) * 255).clip(0, 255).astype("uint8"))
    picture.save(folder / f"{piece}-보기.png")
    names = [n for n, _, _ in spec["poses"]]
    beat = ["high"] * 9 + ["level"] * 4 + ["low"] * 7 + ["level"] * 6
    if all(n in names for n in set(beat)):
        frames = [Image.fromarray((over(phone[names.index(n)], NIGHT) * 255).astype("uint8")) for n in beat * 2]
        frames[0].save(folder / f"{piece}-날갯짓.gif", save_all=True, append_images=frames[1:], duration=20, loop=0)
    # 색을 빼고도 읽히는가: 몸 둘레의 밝기 차이와, 예고 자세가 다른 자세와 겹치는 몫.
    report = {}
    for name, a in zip(names, phone):
        body = a[..., 3] > 0.6
        inner = body & nd.binary_dilation(~body, iterations=6)
        lum = np.percentile(light(a[..., :3])[inner], 75)
        ground = [float(light(np.array(g) / 255)) for g in (NIGHT, CLOUD)]
        report[name] = {"밤": round(float(max(lum, ground[0]) + 0.05) / float(min(lum, ground[0]) + 0.05), 1)}
        dark = np.percentile(light(a[..., :3])[inner], 10)
        report[name]["구름"] = round(float((ground[1] + 0.05) / (dark + 0.05)), 1)
    if not spec["tell"]:
        return report
    tell = phone[names.index(spec["tell"])][..., 3] > 0.5
    for name, a in zip(names, phone):
        if name != spec["tell"]:
            other = a[..., 3] > 0.5
            report[name]["예고와 겹침"] = round(float((tell & other).sum() / (tell | other).sum()), 2)
    return report


def tile(path, folder):
    """이음매에서 뛰는 만큼을, 그림 안에서 이웃한 줄이 뛰는 만큼과 견준다. 1에 가까우면 이어진다."""
    c = np.asarray(opened(path).convert("RGB")).astype(float) / 255
    y = srgb(light(c))
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    around = np.roll(c, (c.shape[0] // 2, c.shape[1] // 2), (0, 1))
    Image.fromarray((np.tile(around, (2, 2, 1)) * 255).astype("uint8")).save(folder / (Path(path).stem + "-이어붙임.png"))
    side = np.abs(y[:, 0] - y[:, -1]).mean() / np.abs(np.diff(y, axis=1)).mean()
    down = np.abs(y[0] - y[-1]).mean() / np.abs(np.diff(y, axis=0)).mean()
    low = nd.gaussian_filter(y, min(y.shape) / 12, mode="wrap")
    return {"옆 이음매": round(float(side), 2), "위아래 이음매": round(float(down), 2), "얼룩": round(float(low.max() - low.min()), 2)}


def main(args):
    need = {"prompt": 2, "look": 3, "tile": 3}
    if args and len(args) < need.get(args[0], 1):
        raise SystemExit(__doc__)
    if args[:1] == ["prompt"]:
        print(prompt(args[1]), end="")
    elif args[:1] == ["take"]:
        if len(args) > 2:
            known(args[2])
        if len(args) < 4 or not args[3].strip():
            raise Refused('무엇으로 만든 그림인지 적는다. 예: paint.py take 받은그림.png flyer "ChatGPT Image Generation (image_gen)"')
        got, note = take(args[1], args[2], args[3].strip())
        print(f"{args[2]}: 배율 {got['scale']:.2f}, 눈 {got['eye']}, 버린 조각 {got['dropped']}")
        print("출처 덩어리", note["chunks"], "png", (ART / f"{args[2]}.png").stat().st_size, "바이트")
    elif args == ["bake"]:
        bake()
    elif args[:1] == ["look"]:
        for name, r in look(args[1], args[2]).items():
            print(name, r)
    elif args[:1] == ["tile"]:
        print(tile(args[1], args[2]))
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except Refused as why:
        raise SystemExit(f"멈춤: {why}")
