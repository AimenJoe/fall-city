"""What every baked cell goes through before it is packed. Pillow only."""

from PIL import Image, ImageDraw, ImageFilter


def silhouette(cell):
    """Ink behind coverage only. One solid texel, a soft outer fraction."""
    alpha = cell.getchannel("A")
    mask = alpha.point(lambda a: 0 if a < 48 else min(255, a * 2))
    core = mask.filter(ImageFilter.MaxFilter(3))
    fringe = mask.filter(ImageFilter.MaxFilter(5))
    ink = Image.new("RGBA", cell.size, (10, 18, 36, 0))
    ink.putalpha(Image.blend(core, fringe, 0.29).point(lambda a: round(a * 0.86)))
    ink.alpha_composite(cell)
    x, y, right, bottom = ink.getchannel("A").point(lambda a: 255 * (a > 8)).getbbox()
    assert min(x, y, cell.width - right, cell.height - bottom) >= 1
    return ink


def loose(cell):
    """Pixels left after filling the connected figure. Diagonal specks are tiny."""
    mask = cell.getchannel("A").point(lambda a: 255 * (a > 40))
    x = cell.width // 2
    y = max(range(cell.height), key=lambda y: mask.getpixel((x, y)))
    ImageDraw.floodfill(mask, (x, y), 0)
    return mask.histogram()[255]
