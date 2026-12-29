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


class Glyphs(unittest.TestCase):
    def test_interface_text(self):
        files = [*sorted((ROOT / 'src').glob('*.rs')), *sorted((ROOT / 'src/interface').glob('*.rs'))]
        source = '\n'.join(re.sub(r'//.*', '', path.read_text(encoding='utf-8')) for path in files if path.name != 'golden.rs')
        used = {c for c in ''.join(re.findall(r'"([^"\n]*)"', source)) if ord(c) > 0x7f}
        self.assertIn('저', used)
        for font in ('serif', 'body'):
            missing = used - characters(ROOT / f'assets/type/{font}.ttf')
            self.assertEqual(missing, set(), font)


if __name__ == '__main__':
    unittest.main()
