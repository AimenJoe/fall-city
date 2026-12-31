"""저장소 뿌리에서 python3 tools/painted/test_paint.py. 받은 그림 없이 돈다."""
import tempfile
import unittest
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

import paint

# 받은 그림에 맞춘 nudge는 시험용 그림과 맞지 않는다.
SPEC = {**paint.PIECES["flyer"], "nudge": {}}
NAVY, CREAM, INK = "#1B3047", "#FFF1CC", "#10182C"


def sheet(skip=(), shift=(0, 0), star=True, size=(1248, 832)):
    """몸통과 날개만 있는 다섯 자세. 빈칸에는 ✦를 얹는다."""
    w, h = size
    im = Image.new("RGBA", size)
    d = ImageDraw.Draw(im)
    for name, c, r in SPEC["poses"]:
        if name in skip:
            continue
        x, y = w * (2 * c + 1) / 6, h * (2 * r + 1) / 4
        if name == "hurt":
            x, y = x + shift[0], y + shift[1]
        wing = {"high": -110, "level": -20, "low": 110, "hurt": 60}.get(name)
        if name == "aim":
            d.polygon([(x, y - 22), (x + 170, y - 6), (x, y + 22)], CREAM, INK, 5)
        else:
            for side in (-1, 1):
                d.polygon([(x, y), (x + side * 150, y + wing), (x + side * 90, y + 30)], CREAM, INK, 5)
        d.rounded_rectangle((x - 52, y - 26, x + 40, y + 26), 12, NAVY, INK, 5)
    if star:
        x, y, r = paint.mark(w, h)
        r *= 0.75
        d.polygon([(x, y - r), (x + r / 4, y - r / 4), (x + r, y), (x + r / 4, y + r / 4), (x, y + r), (x - r / 4, y + r / 4), (x - r, y), (x - r / 4, y - r / 4)], (255, 255, 255, 140))
    return im


def on(im, ground):
    back = Image.new("RGBA", im.size, ground)
    back.alpha_composite(im)
    return back.convert("RGB")


class Paint(unittest.TestCase):
    def test_every_pose_shares_one_cell_and_one_middle(self):
        got = paint.build(sheet(), SPEC)
        self.assertEqual(len(got["cells"]), 5)
        self.assertEqual(len({c.shape for c in got["cells"]}), 1)
        self.assertTrue(all(v % 4 == 0 for v in (*got["cells"][0].shape[:2], *got["pivot"])))
        x, y = got["pivot"]
        for cell in got["cells"]:
            mid = paint.blob(cell, SPEC["anchor"])
            self.assertLess(abs(mid[0] - x) + abs(mid[1] - y), 3)

    def test_the_star_goes_with_the_empty_corner(self):
        with_star, without = paint.build(sheet(), SPEC), paint.build(sheet(star=False), SPEC)
        self.assertEqual([d[0] for d in with_star["dropped"]], [(2, 1)])
        for a, b in zip(with_star["cells"], without["cells"]):
            self.assertTrue(np.array_equal(a, b))

    def test_a_flat_ground_gives_the_same_cut_as_a_clear_one(self):
        clear = paint.build(sheet(), SPEC)
        for ground in ("#00FF00", "#FFFFFF", "#08A218"):
            flat = paint.build(on(sheet(), ground), SPEC)
            for a, b in zip(clear["cells"], flat["cells"]):
                h, w = min(a.shape[0], b.shape[0]), min(a.shape[1], b.shape[1])
                self.assertLess(np.abs(a[:h, :w, 3] - b[:h, :w, 3]).mean(), 0.02, ground)

    def test_what_cannot_be_used_is_refused_with_a_reason(self):
        board = sheet(star=False)
        joined = board.copy()
        ImageDraw.Draw(joined).line((300, 200, 1000, 200), INK, 12)
        yy, xx = np.mgrid[0 : board.height, 0 : board.width]
        checks = np.where(((yy // 16 + xx // 16) % 2)[..., None], 255, 200).astype("uint8")
        ground = Image.fromarray(np.dstack([checks] * 3 + [np.full_like(checks, 255)]).reshape(board.height, board.width, 4))
        ground.alpha_composite(board)
        for im, word in [
            (ground.convert("RGB"), "바탕"),
            (sheet(skip=("aim",)), "aim"),
            (sheet(shift=(-230, 0)), "hurt"),
            (sheet(skip=("aim",)), "왼쪽 아래 'aim'(겨누기)"),
            (joined, "붙어"),
            (board.resize((390, 260)), "작다"),
        ]:
            with self.assertRaises(paint.Refused) as why:
                paint.build(im, SPEC)
            self.assertIn(word, str(why.exception))

    def test_a_pose_cut_by_the_border_is_refused(self):
        w, h = 1248, 832
        for box, name in [((90, 0, w, h), "왼쪽 위"), ((0, 130, w, h), "위"), ((0, 0, w, h - 160), "아래")]:
            with self.assertRaises(paint.Refused) as why:
                paint.build(sheet(star=False).crop(box), SPEC)
            self.assertIn("잘렸다", str(why.exception))
            self.assertIn(name, str(why.exception))

    def test_a_nudge_belongs_to_one_picture(self):
        with tempfile.TemporaryDirectory() as folder:
            other = Path(folder) / "other.png"
            sheet().save(other)
            with self.assertRaises(paint.Refused) as why:
                paint.take(other, "flyer", "시험")
            self.assertIn("nudge_for", str(why.exception))
        paint.fits(SPEC, "아무 그림")
        paint.fits({**SPEC, "nudge": {"aim": [1, 1]}, "nudge_for": "a"}, "a")

    def test_wrong_names_and_files_get_one_line(self):
        with tempfile.TemporaryDirectory() as folder:
            text, half = Path(folder) / "글.png", Path(folder) / "반.png"
            text.write_text("그림이 아니다")
            sheet().save(half)
            half.write_bytes(half.read_bytes()[:3000])
            for args, word in [
                (["prompt", "flier"], "있는 것: flyer"),
                (["take", "a.png", "flier"], "있는 것: flyer"),
                (["look", "flier", folder], "있는 것: flyer"),
                (["take", f"{folder}/없다.png", "flyer", "시험"], "파일이 없다"),
                (["take", str(text), "flyer", "시험"], "그림 파일이 아니다"),
                (["take", str(half), "flyer", "시험"], "끝까지"),
                (["tile", str(text), folder], "그림 파일이 아니다"),
            ]:
                with self.assertRaises(paint.Refused) as why:
                    paint.main(args)
                self.assertIn(word, str(why.exception))
                self.assertNotIn("\n", str(why.exception))

    def test_a_shot_has_no_body_and_no_tell(self):
        """탄: 네 장, 빈칸 둘, 몸통 색도 예고도 없다. 테두리의 가운데에 맞춘다."""
        spec = {
            "grid": [3, 2], "poses": [["a", 0, 0], ["b", 1, 0], ["c", 2, 0], ["back", 0, 1]], "say": {"back": "쳐낸 탄"},
            "faces": -1, "dense": 3, "span": 16, "measure": ["a", "b", "c"], "anchor": None, "tell": None, "nudge": {},
        }

        def shots(x=0):
            im = Image.new("RGBA", (1536, 1024))
            d = ImageDraw.Draw(im)
            for i in range(3):
                d.ellipse((512 * i + 76 + x, 136, 512 * i + 436 + x, 376), CREAM, INK, 40)
            d.polygon([(40, 728), (470, 768), (40, 808)], CREAM, INK, 14)
            return im

        got = paint.build(shots(), spec)
        self.assertEqual((len(got["cells"]), tuple(got["eye"])), (4, (0.0, 0.0)))
        x, y = got["pivot"]
        for cell in got["cells"]:
            x0, y0, x1, y1 = paint.box(cell)
            self.assertLess(abs((x0 + x1) / 2 - x) + abs((y0 + y1) / 2 - y), 2)
        with self.assertRaises(paint.Refused) as why:
            paint.build(shots(-75), spec)
        self.assertIn("왼쪽 위 'a'", str(why.exception))

    def test_a_mottled_body_is_not_guessed(self):
        board = np.array(sheet(star=False))
        navy = (board[..., :3] == paint.rgb(NAVY)).all(2)
        worn = navy & (np.random.default_rng(1).random(navy.shape) > 0.002)
        board[worn, :3] = (70, 62, 52)
        board = Image.fromarray(board)
        with self.assertRaises(paint.Refused) as why:
            paint.build(board, SPEC)
        self.assertIn("nudge", str(why.exception))
        w, h = board.size
        pins = {name: [w * (2 * c + 1) / 6, h * (2 * r + 1) / 4] for name, c, r in SPEC["poses"]}
        got = paint.build(board, {**SPEC, "nudge": {**pins, "eye": [pins["aim"][0] - 40, pins["aim"][1]]}})
        self.assertLess(got["eye"][0], 0)
        self.assertEqual(got["eye"][1], 0)

    def test_the_maker_must_be_named(self):
        for args in (["take", "a.png", "flyer"], ["take", "a.png", "flyer", " "]):
            with self.assertRaises(paint.Refused) as why:
                paint.main(args)
            self.assertIn("무엇으로 만든", str(why.exception))

    def test_prompts_are_whole(self):
        for piece in paint.PIECES:
            text = paint.prompt(piece)
            self.assertNotIn("{", text)
            for word in ("STYLE.", "WORLD.", "LAYOUT.", "BACKGROUND.", "Aspect ratio"):
                self.assertIn(word, text)


if __name__ == "__main__":
    unittest.main()
