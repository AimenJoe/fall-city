//! 앞으로 피하며 쳐내는 몸짓. 공격이 곧 닿을 때 피하면 검을 앞에 낮게 겨눈 채 미끄러지고,
//! 닿는 틱에 걷어 올려 멈춤 동안 버틴 뒤 머리 위로 넘긴다. 규칙은 읽기만 한다.
use super::cel;
use crate::hook::Stage;
use macroquad::prelude::*;

const INK: Color = Color::new(0.03, 0.04, 0.09, 0.9);
const GLOW: u8 = 7;
/// 걷어 올린 칸. 버티고, 올리고, 머리 위로 넘기고, 앞으로 내린다.
const CATCH: usize = 240;
/// 공중에서 버티고, 올리고, 내리는 칸.
const MIDAIR: usize = 244;
/// 넘긴 검을 어깨 너머로 보내며 달리기 시작하는 칸.
const SHOULDER: usize = 247;
/// 검을 앞에 겨누고 미끄러지는 일곱 칸. 피하는 칸(71~77)과 다리가 같다.
const GUARD: usize = 248;
/// 뒤에 있던 검이 앞으로 나오는 첫 칸.
const DRAWS: usize = 255;

#[derive(Clone, Default)]
pub(super) struct Parry {
    /// 이번 피하기는 검을 앞에 겨누고 간다.
    guard: bool,
    /// 쳐낸 틱부터 센다. 멈춘 동안은 1이고, 0이면 쳐내지 않았다.
    age: u8,
    /// 검이 앞에 있었는가.
    ahead: bool,
    /// 쳐낸 뒤 공중에 있었는가.
    air: bool,
    /// 걷어 올린 빛이 남은 틱. 멈춘 동안에도 흐른다.
    glow: u8,
    cell: Option<usize>,
}
impl Parry {
    /// 쳐냈다.
    pub(super) fn catch(&mut self) {
        self.age = 1;
        self.glow = GLOW;
        self.cell = None;
    }
    /// 막 피하기 시작했다. `wary`면 곧 닿을 공격이 앞에 있다.
    pub(super) fn slide(&mut self, wary: bool, ahead: bool) {
        *self = Self {
            guard: wary,
            ahead,
            ..Self::default()
        };
    }
    /// `dodge`는 피하는 칸이고, `runs`는 달리는가, `busy`는 딴 몸짓이 먼저인가다.
    pub(super) fn step(&mut self, s: &Stage, dodge: Option<usize>, runs: bool, busy: bool) {
        let h = &s.hero;
        self.glow = self.glow.saturating_sub(1);
        if busy {
            *self = Self::default();
            return;
        }
        if self.age == 0 {
            self.guard &= dodge.is_some();
            self.cell = dodge.filter(|_| self.guard).and_then(|c| match c {
                // 뒤에 있던 검은 허리를 지나 두 틱에 앞으로 나온다.
                71 | 260 if !self.ahead => Some(260),
                72 | 291 if !self.ahead => Some(DRAWS),
                291 => Some(GUARD + 1),
                248 | 260 => Some(GUARD),
                71..=77 => Some(GUARD + c - 71),
                // 공중에서는 검을 앞에 내민 채 날아간다.
                202.. => Some(MIDAIR + 2),
                _ => None,
            });
            return;
        }
        if self.cell.is_some() && s.freeze == 0 {
            self.age += 1;
        }
        if self.cell.is_none() {
            self.air = !h.ground;
        }
        self.cell = match (h.swing, self.age) {
            // 1타로 이으면 머리 위로 넘긴 검이 그대로 다음 베기의 뒤로 간다.
            (Some(0), n) if h.swing_dir.y == 0. && h.ground && !self.air => match n {
                0..=2 => Some(CATCH + 1),
                _ => Some(CATCH + 2),
            },
            (Some(_), _) => None,
            (None, 1) if self.air => Some(MIDAIR),
            (None, 1) => Some(CATCH),
            (None, 2..=3) if self.air => Some(MIDAIR + 1),
            (None, 4) if self.air && !h.ground => Some(MIDAIR),
            (None, 5) if self.air && !h.ground => Some(MIDAIR + 2),
            _ if self.air || !h.ground => None,
            (None, 2) => Some(CATCH + 1),
            (None, 3) => Some(CATCH + 2),
            (None, 4) if runs => Some(SHOULDER),
            _ if runs => None,
            (None, 4..=6) => Some(CATCH + 2),
            (None, 7) => Some(CATCH + 1),
            (None, 8) => Some(CATCH),
            (None, 9) => Some(CATCH + 3),
            _ => None,
        };
        if self.cell.is_none() {
            self.age = 0;
            self.guard = false;
        }
    }
    /// 걷어 올린 빛. 발 앞에서 검끝까지 몸 앞을 쓸고, 꼬리부터 가늘어진다. 검보다 먼저 그려 검이 위에 놓인다.
    /// `mid`는 가슴, `tip`은 검끝이고, `clip`은 바닥에서 자른다.
    pub(super) fn draw(&self, mid: Vec2, tip: Vec2, face: f32, clip: impl Fn(Vec2) -> Vec2) {
        if self.glow == 0 || self.age != 1 {
            return;
        }
        let left = f32::from(self.glow) / f32::from(GLOW);
        let blade = (tip - mid) * vec2(face, 1.);
        let (head, long) = (blade.y.atan2(blade.x), blade.length());
        let tail = head + 1.9 * left + 0.15;
        let at = |k: f32, r: f32| {
            let a = tail + (head - tail) * k;
            clip(mid + vec2(a.cos() * face, a.sin()) * r)
        };
        let wide = |k: f32| 12. * left * (k * (1.2 - k) * 2.8).min(1.);
        for (more, c) in [(2.5, INK), (0., WHITE)] {
            for i in 0..16 {
                let set = |i: i32| {
                    let k = i as f32 / 16.;
                    (at(k, long + more), at(k, long - wide(k) - more))
                };
                let ((p, q), (u, v)) = (set(i), set(i + 1));
                draw_triangle(p, q, u, c);
                draw_triangle(q, u, v, c);
            }
        }
    }
    pub(super) fn cell(&self) -> Option<usize> {
        self.cell
    }
}

/// 피하기 시작할 때 검이 몸 앞에 있는가.
pub(super) fn ahead(turn: f32) -> bool {
    turn.abs() < cel::blade(DRAWS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{PI, TAU};

    /// 멈춘 여섯 틱 뒤로 `ticks`틱을 이어 간 칸. `edit`는 틱마다 몸을 바꾼다.
    fn film(ticks: u8, runs: bool, edit: impl Fn(u8, &mut Stage)) -> Vec<usize> {
        let mut s = Stage::new();
        s.hero.ground = true;
        let mut p = Parry::default();
        p.catch();
        let mut cells = vec![];
        for t in 0..6 + ticks {
            s.freeze = 6_u8.saturating_sub(t);
            edit(t, &mut s);
            p.step(&s, None, runs && t >= 6, false);
            cells.extend(p.cell());
        }
        cells
    }
    fn smooth(cells: &[usize], most: f32) {
        for w in cells.windows(2) {
            let step = cel::blade(w[1]) - cel::blade(w[0]);
            let step = ((step + PI).rem_euclid(TAU) - PI).abs();
            assert!(step < most, "{w:?} {step}");
        }
    }
    /// 멈춘 동안은 걷어 올린 자세로 버티고, 그 뒤로도 검이 한 장에 크게 넘어가지 않는다.
    #[test]
    fn a_caught_blow_is_held_and_then_carried_over() {
        for (runs, air) in [(false, false), (true, false), (false, true)] {
            let cells = film(12, runs, |_, s| s.hero.ground = !air);
            let first = if air { MIDAIR } else { CATCH };
            assert!(cells[..6].iter().all(|c| *c == first), "{cells:?}");
            assert!(cells.len() < 17, "{cells:?}");
            // 불꽃이 튀는 장에 검은 이미 앞에서 위를 본다.
            assert!((-1.2..-0.5).contains(&cel::blade(first)));
            smooth(&cells, 1.45);
        }
    }
    /// 곧바로 1타로 이으면 넘긴 검이 그대로 베기의 뒤로 간다.
    #[test]
    fn the_next_cut_starts_from_the_raised_blade() {
        let cells = film(4, false, |t, s| {
            s.hero.swing = t.checked_sub(6).map(|n| n / 2);
        });
        assert_eq!(cells[6..], [CATCH + 1, CATCH + 2]);
    }
    /// 검을 앞에 겨누고 미끄러지는 칸은 내내 앞을 본다.
    #[test]
    fn the_guard_keeps_the_point_ahead() {
        smooth(&[0, GUARD], 0.7);
        for c in GUARD..DRAWS {
            assert!((0.0..0.7).contains(&cel::blade(c)), "{c}");
        }
        smooth(&[GUARD + 3, CATCH], 1.45);
        // 뒤에 있던 검은 허리를 지나 두 틱에 앞으로 온다.
        let mut p = Parry::default();
        p.slide(true, false);
        let mut s = Stage::new();
        s.hero.ground = true;
        let mut cells = vec![115];
        for c in 71..=73 {
            p.step(&s, Some(c), false, false);
            cells.extend(p.cell());
        }
        assert_eq!(cells, [115, 260, DRAWS, GUARD + 2]);
        smooth(&cells, 0.95);
    }
}
