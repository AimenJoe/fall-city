//! 탐험의 가로줄. 고리가 걸리면 그 자리만 조금 처지고, 놓으면 몇 번 떨다 멎는다.
//! 걸리는 자리는 규칙이 정한다. 여기서는 그 자리를 그려진 줄 위에 맞추기만 한다.
use crate::hook::{map::Cell, Rope, Stage, Tile, TILE};
use macroquad::prelude::*;

/// 가로줄이 그려지는 높이. 줄의 칸 위쪽에서 잰다.
const HIGH: f32 = 37.;
/// 바늘이 줄을 지나 위로 나온 길이.
const PAST: f32 = 8.;
/// 가장 많이 처지는 만큼과, 처진 자리의 반 너비. 다른 자리의 높이를 잘못 읽지 않게 좁고 얕다.
const DEEP: f32 = 5.;
const WIDE: f32 = 80.;

#[derive(Clone, Copy, Default)]
pub(super) struct Cable {
    /// 마지막으로 걸린 자리.
    x: f32,
    dip: f32,
    was: f32,
    v: f32,
    held: bool,
}
/// 방 끝에서 끝까지 이어진 널빤지 줄은 가로줄이다. 그 높이를 알려 준다.
pub(super) fn strung(s: &Stage, c: Cell) -> Option<f32> {
    let wide = (s.map.size().x / TILE) as i32;
    (s.map.get(c) == Tile::Plank && (0..wide).all(|x| s.map.get(Cell(x, c.1)).hookable()))
        .then_some(c.1 as f32 * TILE + HIGH)
}
/// 가로줄에 걸린 바늘 끝. 줄이 아니면 없다.
pub(super) fn caught(s: &Stage, at: Vec2) -> Option<Vec2> {
    strung(s, Cell::at(at - vec2(0., 1.))).map(|y| vec2(at.x, y - PAST))
}
impl Cable {
    /// `slack`은 줄이 남아도는 길이. 팽팽할수록 많이 처진다.
    pub(super) fn step(&mut self, s: &Stage, slack: f32) {
        self.was = self.dip;
        let spot = match s.rope {
            Rope::Stuck { at, foe: None, .. } => caught(s, at),
            _ => None,
        };
        let goal = spot.map_or(0., |at| {
            if !self.held {
                // 다른 자리에 걸면 앞의 떨림은 버린다.
                if (at.x - self.x).abs() > WIDE * 0.5 {
                    (self.dip, self.was) = (0., 0.);
                }
                self.v = 1.6;
            }
            self.x = at.x;
            DEEP * (1. - slack / 40.).clamp(0., 1.)
        });
        self.held = spot.is_some();
        self.v = (self.v + (goal - self.dip) * 0.34) * 0.74;
        self.dip = (self.dip + self.v).clamp(-DEEP, DEEP + 1.5);
        if !self.held && self.dip.abs() + self.v.abs() < 0.05 {
            (self.dip, self.v) = (0., 0.);
        }
    }
    /// `x`에서 줄이 처진 만큼.
    pub(super) fn sag(&self, x: f32, alpha: f32) -> f32 {
        let k = 1. - ((x - self.x).abs() / WIDE).min(1.);
        (self.was + (self.dip - self.was) * alpha) * k * k * (3. - 2. * k)
    }
    pub(super) fn draw(&self, y: f32, wide: f32, alpha: f32) {
        let at = |x: f32| vec2(x, y + self.sag(x, alpha));
        for i in 0..(wide / 10.) as i32 {
            let (a, b) = (at(i as f32 * 10.), at(i as f32 * 10. + 10.));
            draw_line(a.x, a.y, b.x, b.y, 4., Color::from_rgba(12, 28, 44, 220));
        }
        for x in (0..wide as i32).step_by(TILE as usize) {
            let p = at(x as f32 + TILE * 0.5);
            // 큰 종처럼 누런 그림 앞에서도 점이 갈리게 테를 두른다.
            draw_circle(p.x, p.y, 5., Color::from_rgba(8, 18, 30, 255));
            draw_circle(p.x, p.y, 3.2, Color::from_rgba(255, 226, 92, 255));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hang(s: &mut Stage, at: Vec2) {
        s.rope = Rope::Stuck {
            at,
            len: 120.,
            foe: None,
            crack: false,
            age: 0,
        };
    }
    #[test]
    fn the_needle_sits_on_the_painted_cable_and_leaves_the_rest_level() {
        let mut s = Stage::street();
        let at = vec2(410., 200.);
        hang(&mut s, at);
        let tip = caught(&s, at).expect("가로줄에 걸렸다");
        assert_eq!(tip, vec2(410., 197. - PAST));
        let mut c = Cable::default();
        for _ in 0..30 {
            c.step(&s, 0.);
            assert!(c.sag(410., 1.) <= DEEP + 1.5);
            // 옆 칸 두 개 너머에서는 제 높이 그대로다.
            assert_eq!(c.sag(410. + WIDE, 1.), 0.);
        }
        assert!((c.sag(410., 1.) - DEEP).abs() < 0.2);
        s.rope = Rope::Idle;
        let mut up = false;
        for _ in 0..40 {
            c.step(&s, 0.);
            up |= c.sag(410., 1.) < -0.3;
        }
        assert!(up, "놓으면 한 번 튕겨 오른다");
        assert_eq!(c.sag(410., 1.), 0., "그리고 멎는다");
    }
    #[test]
    fn a_short_plank_is_not_a_cable() {
        let mut s = Stage::street();
        s.map.set(Cell(3, 4), Tile::Air);
        assert!(caught(&s, vec2(410., 200.)).is_none());
        // 첫 화면의 바늘은 줄이 아니라 그려진 기둥 끝에 걸린다.
        assert!(caught(&Stage::sky(), vec2(410., 200.)).is_none());
    }
}
