"""Bake the clamp creature's body. Run from the repository root. Requires Pillow.

Rows: jaw breathing, jaw opening, and struggling overhead. Only the last one has legs.
Elsewhere src/hook/draw/crab.rs plants them on the ground, in the same shapes."""
from math import cos, pi, sin
import re

from PIL import Image, ImageDraw

FINE = 16
INK, NAVY, CREAM, TAN = "#10182c", "#1b3047", "#fff1cc", "#dba973"
BRASS, RUST, RED, LIGHT = "#f5a32e", "#913e24", "#f24325", "#fffad2"
BLUE = "#29516a"
# Resting x of each boot, whether it is on the far side, and its share of a cycle.
LEGS = ((-7, True, 0.5), (22, True, 0), (-19, False, 0), (9, False, 0.5))


class Brush:
    """The few canvas calls the drawing needs, at 16 samples a pixel."""

    def __init__(self):
        self.image = Image.new("RGBA", (80 * FINE, 64 * FINE))
        self.draw = ImageDraw.Draw(self.image)
        self.place = lambda x, y: (x, y)

    def at(self, x, y):
        x, y = self.place(x, y)
        return (x + 40) * FINE, (y + 32) * FINE

    def path(self, text, fill, edge=INK, width=1.6):
        pen, contour = (0, 0), []
        for op, args in re.findall(r"([MLlC])([^MLlCZ]*)", text):
            n = [float(v) for v in re.findall(r"-?[\d.]+", args)]
            if op == "C":
                p = [pen] + [(n[i], n[i + 1]) for i in (0, 2, 4)]
                for i in range(1, 33):
                    t = i / 32
                    w = [(1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t**3]
                    contour.append(tuple(sum(a * q[k] for a, q in zip(w, p)) for k in (0, 1)))
            else:
                for i in range(0, len(n), 2):
                    dx, dy = pen if op == "l" else (0, 0)
                    contour.append((n[i] + dx, n[i + 1] + dy))
                    pen = contour[-1]
            pen = contour[-1]
        points = [self.at(*p) for p in contour]
        if fill:
            self.draw.polygon(points, fill)
        if width:
            r = width * FINE / 2
            if fill:
                points.append(points[0])
            self.draw.line(points, edge, round(width * FINE))
            for x, y in points:
                self.draw.ellipse((x - r, y - r, x + r, y + r), edge)

    def disc(self, x, y, r, fill):
        x, y = self.at(x, y)
        r *= FINE
        self.draw.ellipse((x - r, y - r, x + r, y + r), fill)


def legs(b, phase):
    for rest, far, share in LEGS:
        a = 2 * pi * (phase + share)
        x, y = rest + 6 * cos(a), 17 - 8 * max(0, sin(a))
        side = -1 if rest < 0 else 1
        k, q = (rest + x) / 2 + 3 * side, 4 + (y - 22) * 0.35
        b.path(f"M{side * 6} 3L{k:.2f} {q:.2f}", None, INK, 6)
        b.path(f"M{side * 6} 3L{k:.2f} {q:.2f}", None, NAVY, 3)
        fill = BLUE if far else TAN
        b.path(f"M{k - 3:.2f} {q:.2f}L{x:.2f} {y:.2f}L{k + 3:.2f} {q:.2f}Z", fill)
        b.disc(k, q, 3, INK)
        b.disc(k, q, 1.8, BRASS)


def body(gape, phase=None):
    b = Brush()
    if phase is not None:
        legs(b, phase)
    for color, width in ((INK, 6), (TAN, 3.5), (LIGHT, 1)):
        b.path("M10 -10C5 -27 24 -27 18 -10", None, color, width)
    b.path("M-15 3L-4 -11L16 -13L28 -6L21 6L9 9Z", NAVY)
    b.path("M17 -10L27 -6L19 -5L12 0Z", RED)
    for x in range(0, 16, 4):
        b.path(f"M{x - 4} -6l5 -8l3 1l-4 8Z", BRASS, INK, 1)
    for side in (-1, 1):
        a = -gape * 0.42

        def place(x, y, a=a, side=side):
            return 9 + x * cos(a) - y * sin(a), side * (x * sin(a) + y * cos(a))

        b.place = place
        b.path("M2 0L-6 6L-29 11L-41 10L-35 4L-33 6L-30 3L-28 5L-22 2L-21 4L-8 0Z", TAN)
        b.path("M-5 5L-29 10L-39 9L-27 7Z", CREAM, INK, 0)
        for line in ("M-34 5L-31 10", "M-30 5L-27 10"):
            b.path(line, None, RED, 2)
    b.place = lambda x, y: (x, y)
    for disc in (
        (9, 0, 7, INK),
        (9, 0, 5.5, BRASS),
        (9, 0, 3, RUST),
        (-10, -1, 6, INK),
        (-10, -1, 4.4, RED),
        (-11, -2, 2.4, LIGHT),
    ):
        b.disc(*disc)
    # Average in premultiplied space so the rim keeps the ink colour.
    return b.image.convert("RGBa").resize((160, 128), Image.Resampling.BOX).convert("RGBA")


def main():
    sheet = Image.new("RGBA", (1280, 384))
    for i in range(8):
        cells = body(0.11 + 0.09 * sin(i * pi / 4)), body(i / 7), body(i / 7, i / 8)
        for row, cell in enumerate(cells):
            x0, y0, x1, y1 = cell.getbbox()
            assert min(x0, y0, 160 - x1, 128 - y1) >= 2, (row, i)
            sheet.paste(cell, (160 * i, 128 * row))
    sheet.save("assets/hook/clamp.png", optimize=True)


if __name__ == "__main__":
    main()
