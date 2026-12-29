"""Simulation code must not reach for the screen, sound, clock or devices."""
import re
import unittest
from pathlib import Path

SRC = Path(__file__).resolve().parents[1] / 'src'
RULES = ('world', 'route', 'scene', 'combat', 'enemy', 'player', 'echo', 'shade', 'collision', 'ground', 'tuning', 'guide', 'hook/mod', 'hook/city', 'hook/crumble', 'hook/debris', 'hook/focus', 'hook/foe', 'hook/map', 'interface/board', 'interface/signs', 'text/mod', 'text/pane', 'text/room', 'text/tree', 'text/wrap', 'words')
OUTSIDE = r'\b(?:draw_\w+|measure_text|get_time|get_frame_time|play_sound\w*|screen_(?:width|height)|is_(?:key|mouse)_\w+|KeyCode|load_texture|rand::|std::time)'


def code(path):
    return re.sub(r'//.*', '', path.read_text(encoding='utf-8'))


class Layers(unittest.TestCase):
    def test_rules_know_nothing_outside(self):
        for name in RULES:
            self.assertEqual(re.findall(OUTSIDE, code(SRC / f'{name}.rs')), [], name)

    def test_keys_live_in_one_file(self):
        found = {p.relative_to(SRC).as_posix() for p in SRC.rglob('*.rs') if 'KeyCode' in code(p)}
        self.assertEqual(found, {'input.rs'})


if __name__ == '__main__':
    unittest.main()
