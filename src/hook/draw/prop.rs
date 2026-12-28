//! 건드린 물건의 움직임. 흔들리는 종과 휘는 널빤지다. 그림일 뿐이라 규칙은 이것을 모른다.
use crate::hook::map::TILE;
use macroquad::prelude::*;

/// 종이 제자리로 끌리는 세기와 한 틱마다 잦아드는 몫.
const PULL: f32 = 0.085;
const DAMP: f32 = 0.975;
/// 널빤지가 휘는 너비의 반.
const SPAN: f32 = 66.;

#[derive(Clone, Copy, Default)]
struct Sway {
    was: f32,
    turn: f32,
    v: f32,
}
struct Bend {
    at: Vec2,
    deep: f32,
    age: f32,
}
#[derive(Default)]
pub(super) struct Props {
    bells: Vec<Sway>,
    bends: Vec<Bend>,
}
impl Props {
    /// `i`번째 종을 `side` 쪽으로 친다.
    pub fn ring(&mut self, i: usize, side: f32) {
        if self.bells.len() <= i {
            self.bells.resize(i + 1, Sway::default());
        }
        // 화면에서 시계 방향으로 도는 각이라, 오른쪽으로 치면 아래가 왼쪽 각으로 돈다.
        self.bells[i].v -= side * 0.125;
    }
    /// 널빤지의 `at`을 빠르기 `v`로 밟는다.
    pub fn press(&mut self, at: Vec2, v: f32) {
        self.bends.push(Bend {
            at,
            deep: (v * 0.7).min(11.),
            age: 0.,
        });
    }
    pub fn tick(&mut self) {
        for b in &mut self.bells {
            b.was = b.turn;
            b.v = (b.v - b.turn * PULL) * DAMP;
            b.turn += b.v;
        }
        for b in &mut self.bends {
            b.age += 1.;
        }
        self.bends.retain(|b| b.age < 26.);
    }
    pub fn turn(&self, i: usize, alpha: f32) -> f32 {
        self.bells
            .get(i)
            .map_or(0., |b| b.was + (b.turn - b.was) * alpha)
    }
    /// 어딘가 휘어 있는가.
    pub fn bent(&self) -> bool {
        !self.bends.is_empty()
    }
    /// 널빤지의 `at`이 내려가 있는 만큼.
    pub fn sag(&self, at: Vec2, alpha: f32) -> f32 {
        self.bends
            .iter()
            .filter(|b| (b.at.y - at.y).abs() < TILE * 0.5)
            .map(|b| {
                let near = (1. - (at.x - b.at.x).abs() / SPAN).max(0.);
                let t = b.age + alpha - 1.;
                let press = (t / 2.).clamp(0., 1.);
                b.deep
                    * near
                    * near.mul_add(-2., 3.)
                    * near
                    * press
                    * 0.83f32.powf(t)
                    * (t * 0.5).cos()
            })
            .sum()
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// 뜯기는 금 간 기둥의 한 칸. 바늘이 박힌 곳부터 금이 벌어지며 떨린다.
pub(super) struct Crumble {
    pub off: Vec2,
    /// 금이 벌어진 정도(0~1).
    pub open: f32,
}
impl Crumble {
    /// `far`는 바늘에서 이 칸까지, `k`는 뜯길 때까지 지난 몫이다.
    pub fn at(far: f32, k: f32, time: f32, seed: f32) -> Self {
        let late = (far / 260.).min(1.) * 0.5;
        let open = ((k - late) / (1. - late)).clamp(0., 1.);
        let beat = vec2(
            (time * 2.7 + seed * 2.1).sin(),
            (time * 3.3 + seed * 4.7).sin() * 0.5,
        );
        Self {
            off: beat * open * 3.4,
            open,
        }
    }
}

/// 겨눈 곳이 바뀐 뒤로 지난 틱. 새 자리에서 표시가 조여들며 나타난다.
#[derive(Default)]
pub(super) struct Focus {
    last: Option<(u32, Vec2)>,
    age: f32,
}
impl Focus {
    pub fn tick(&mut self, kind: u32, at: Vec2) {
        let moved = self
            .last
            .is_none_or(|(k, p)| k != kind || (p - at).length() > 34.);
        // 연달아 바뀌면 다시 벌어지지 않는다.
        self.age = if moved && self.age > 7. {
            0.
        } else {
            self.age + 1.
        };
        self.last = Some((kind, at));
    }
    /// 표시가 아직 벌어져 있는 만큼.
    pub fn wide(&self, alpha: f32) -> f32 {
        let left = (1. - (self.age + alpha) / 7.).max(0.);
        9. * left * left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bell_swings_the_way_it_is_struck_and_settles() {
        for side in [-1., 1.] {
            let mut p = Props::default();
            p.ring(1, side);
            p.tick();
            assert!((p.turn(1, 0.)).abs() < 0.01, "stands still at first");
            let mut far = 0f32;
            for _ in 0..8 {
                p.tick();
                far = far.max(-p.turn(1, 1.) * side);
            }
            assert!(far > 0.2, "{far}");
            for _ in 0..240 {
                p.tick();
            }
            assert!(p.turn(1, 1.).abs() < 0.01 && p.turn(0, 1.) == 0.);
        }
    }
    #[test]
    fn a_plank_gives_where_it_is_trodden_and_springs_back() {
        let mut p = Props::default();
        p.press(vec2(100., 40.), 15.);
        let mut low = 0f32;
        for _ in 0..30 {
            p.tick();
            low = low.max(p.sag(vec2(100., 40.), 1.));
            assert!(p.sag(vec2(180., 40.), 1.) == 0. && p.sag(vec2(100., 120.), 1.) == 0.);
        }
        assert!(low > 2. && p.sag(vec2(100., 40.), 1.) == 0., "{low}");
    }
}
