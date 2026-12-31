"""Simulation code must not reach for the screen, sound, clock or devices."""
import re
import unittest
from pathlib import Path

SRC = Path(__file__).resolve().parents[1] / 'src'
RULES = ('world', 'route', 'scene', 'combat', 'enemy', 'player', 'echo', 'shade', 'collision', 'ground', 'tuning', 'guide', 'hook/mod', 'hook/city', 'hook/crumble', 'hook/debris', 'hook/focus', 'hook/foe', 'hook/map', 'interface/board', 'interface/hud', 'interface/seats', 'interface/signs', 'interface/tells', 'text/mod', 'text/pane', 'text/room', 'text/tree', 'text/wrap', 'words')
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

    def test_the_play_screen_is_drawn_from_its_seats(self):
        """놀이 화면에 붙은 것은 자리표를 거쳐 paint.rs가 그린다. 여기에 바로 그리면 무엇을 덮는지 시험이 모른다."""
        self.assertEqual(re.findall(r'\bdraw_\w+|\bpen::|\bpaint::(?!flag)\w+', code(SRC / 'interface.rs')), [])

    def test_nothing_is_drawn_over_the_words(self):
        frame = code(SRC / 'view.rs').split('pub fn frame(')[1].split('\nfn ')[0].split('\nconst ')[0]
        after = frame.split('panel.tell(&sheet);')[1]
        self.assertEqual(re.sub(r'[\s}]', '', after), '')


if __name__ == '__main__':
    unittest.main()
