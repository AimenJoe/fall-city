"""Every Korean letter drawn by the interface must exist in the subset fonts."""
import re
import struct
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def characters(path):
    data = path.read_bytes()
    count = struct.unpack_from('>H', data, 4)[0]
    tables = {tag: at for tag, _, at, _ in (struct.unpack_from('>4sIII', data, 12 + 16 * i) for i in range(count))}
    base = tables[b'cmap']
    found = set()
    for i in range(struct.unpack_from('>H', data, base + 2)[0]):
        at = base + struct.unpack_from('>HHI', data, base + 4 + 8 * i)[2]
        if struct.unpack_from('>H', data, at)[0] != 4:
            continue
        n = struct.unpack_from('>H', data, at + 6)[0] // 2
        ends = struct.unpack_from(f'>{n}H', data, at + 14)
        starts = struct.unpack_from(f'>{n}H', data, at + 16 + 2 * n)
        for first, last in zip(starts, ends):
            found.update(map(chr, range(first, last + 1)))
    return found


# 언어마다 표의 글을 그리는 글꼴. 언어를 더하면 여기에도 적는다.
FONTS = {'ko': ('serif', 'body')}
SCREENS = [ROOT / 'src/interface.rs', ROOT / 'src/view.rs', ROOT / 'src/main.rs', *sorted((ROOT / 'src/interface').glob('*.rs'))]


def strings(path):
    """시험과 주석을 뺀 코드의 글."""
    code = re.split(r'#\[cfg\(test\)\]\n(?:pub\(super\) )?mod tests \{', path.read_text(encoding='utf-8'))[0]
    return re.findall(r'"([^"\n]*)"', re.sub(r'//.*', '', code))


class Glyphs(unittest.TestCase):
    def test_every_text_comes_from_the_table(self):
        """화면 코드에 적은 글은 번역되지 않는다. 글은 모두 src/words에 둔다."""
        for path in SCREENS:
            found = [s for s in strings(path) if re.search(r'[^\x00-\x7f]', s)]
            self.assertEqual(found, [], path.name)

    def test_every_language_is_in_its_fonts(self):
        """언어마다 그 언어가 쓰는 글꼴로 표 전체를 본다. 표를 옮기거나 언어를 빠뜨려도 실패한다."""
        tables = {path.stem: strings(path) for path in sorted((ROOT / 'src/words').glob('*.rs'))}
        self.assertEqual(set(tables), set(FONTS))
        listed = re.findall(r'\("(\w+)", &\w+\)', (ROOT / 'src/words.rs').read_text(encoding='utf-8').split('pub static ALL')[1].split(';\n')[0])
        self.assertEqual(sorted(listed), sorted(FONTS))
        for language, texts in tables.items():
            self.assertGreater(len(texts), 200, language)
            for font in FONTS[language]:
                missing = {c for c in ''.join(texts) if c not in characters(ROOT / f'assets/type/{font}.ttf')}
                self.assertEqual(missing, set(), (language, font))

    def test_other_text(self):
        """표 밖의 글은 개발용 표시와 글쇠의 이름이다."""
        used = {c for path in SCREENS for s in strings(path) for c in s if ord(c) > 0x7f}
        for font in ('serif', 'body'):
            self.assertEqual(used - characters(ROOT / f'assets/type/{font}.ttf'), set(), font)


if __name__ == '__main__':
    unittest.main()
