"""화면의 글에 새 글자를 썼을 때 글꼴을 다시 줄인다.

    python3 tools/subset_type.py <GowunBatang-Bold.ttf와 GowunDodum-Regular.ttf가 있는 폴더>

원본은 assets/LICENSES.md의 주소에서 받는다. 지금 글꼴에 있는 글자는 그대로 두고, 말의 표에 있는 글자를 더한다.
"""
import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parents[1]
FONTS = {"serif.ttf": "GowunBatang-Bold.ttf", "body.ttf": "GowunDodum-Regular.ttf"}


def main(source):
    said = {ord(c) for p in (ROOT / "src/words").glob("*.rs") for c in p.read_text() if c > " "}
    for name, original in FONTS.items():
        kept = ROOT / "assets/type" / name
        old = TTFont(kept)
        want = set(old.getBestCmap()) | said
        options = subset.Options()
        # 지금 글꼴에 없는 표는 새로 넣지 않는다.
        full = TTFont(source / original)
        options.drop_tables += [t for t in full.keys() if t not in old]
        options.layout_features = []
        options.hinting = "fpgm" in old
        cut = subset.Subsetter(options)
        cut.populate(unicodes=want)
        cut.subset(full)
        assert full["head"].unitsPerEm == old["head"].unitsPerEm
        assert (full["hhea"].ascent, full["hhea"].descent) == (old["hhea"].ascent, old["hhea"].descent)
        full.save(kept)
        print(name, len(old.getBestCmap()), "->", len(full.getBestCmap()), kept.stat().st_size)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
