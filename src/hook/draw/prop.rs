//! 건드린 물건의 움직임. 흔들리는 종과 휘는 널빤지다. 그림일 뿐이라 규칙은 이것을 모른다.
use crate::hook::map::{Cell, Map, TILE};
use macroquad::prelude::*;

/// 종이 제자리로 끌리는 세기와 한 틱마다 잦아드는 몫.
const PULL: f32 = 0.0171;
const DAMP: f32 = 0.98;
/// 맞은 종이 밀려나는 틱과 한 틱에 밀리는 각.
const SHOVE: u8 = 7;
const PUSH: f32 = 0.066;
/// 널빤지가 휘는 너비의 반.
const SPAN: f32 = 66.;

#[derive(Clone, Copy, Default)]
struct Sway {
    was: f32,
    turn: f32,
    v: f32,
    /// 밀리고 있는 틱과 그쪽.
    push: u8,
    side: f32,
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
        (self.bells[i].push, self.bells[i].side) = (SHOVE, side);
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
            if b.push > 0 {
                // 크게 밀린 다음부터 제 무게로 천천히 오간다.
                b.push -= 1;
                b.v = -b.side * PUSH * (0.35 + f32::from(b.push) / f32::from(SHOVE));
                b.turn += b.v;
                continue;
            }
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

/// 무너지는 기둥에서 떨어져 나온 덩어리. 금을 따라 갈라진 한쪽이다.
pub(super) struct Wreck {
    /// 밑동의 자리와 기운 각.
    was: (Vec2, f32),
    now: (Vec2, f32),
    v: Vec2,
    spin: f32,
    side: f32,
    age: f32,
    /// 부서질 때까지의 틱.
    life: f32,
    /// 금의 왼쪽 반인가.
    pub left: bool,
    /// 이 덩어리에 든 칸.
    pub cells: Vec<Cell>,
}
impl Wreck {
    /// 위아래로 이어진 `cells`가 `side` 쪽으로 넘어간다.
    pub fn new(cells: Vec<Cell>, left: bool, side: f32, life: f32) -> Self {
        let low = cells.iter().map(|c| c.1).max().unwrap_or(0) + 1;
        let x = cells.first().map_or(0, |c| c.0) as f32 * TILE;
        let foot = vec2(x + if left { 11. } else { 29. }, low as f32 * TILE);
        Self {
            was: (foot, 0.),
            now: (foot, 0.),
            v: Vec2::ZERO,
            spin: 0.,
            side,
            age: 0.,
            life,
            left,
            cells,
        }
    }
    fn home(&self) -> Vec2 {
        let low = self.cells.iter().map(|c| c.1).max().unwrap_or(0) + 1;
        let x = self.cells.first().map_or(0, |c| c.0) as f32 * TILE;
        vec2(x + if self.left { 11. } else { 29. }, low as f32 * TILE)
    }
    /// 부서질 때가 되면 거짓이다.
    pub fn tick(&mut self, map: &Map) -> bool {
        self.was = self.now;
        self.age += 1.;
        // 처음에는 밑동을 딛고 기울다가 갈수록 빨리 넘어간다.
        self.spin += self.side * (0.013 + 0.001 * self.age);
        let (at, turn) = self.now;
        let held = map.get(Cell::at(at + vec2(0., 3.))).blocks();
        if held {
            self.v = vec2(self.side * 0.5, 0.);
        } else if self.age > 3. {
            self.v += vec2(self.side * 0.12, 0.5);
        }
        self.now = (at + self.v, turn + self.spin);
        self.age < self.life && self.now.1.abs() < 1.35
    }
    /// 처음 자리 `p`가 지금 있는 곳.
    pub fn place(&self, p: Vec2, alpha: f32) -> Vec2 {
        let at = self.was.0 + (self.now.0 - self.was.0) * alpha;
        let turn = self.was.1 + (self.now.1 - self.was.1) * alpha;
        at + Vec2::from_angle(turn).rotate(p - self.home())
    }
    pub fn speed(&self) -> Vec2 {
        self.v + vec2(self.side * 2.5, 1.)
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
            assert!(p.turn(1, 0.) == 0., "stands still at first");
            let mut far = 0f32;
            for _ in 0..8 {
                p.tick();
                far = far.max(-p.turn(1, 1.) * side);
            }
            assert!(far > 0.35, "{far}");
            for _ in 0..600 {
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
    #[test]
    fn a_broken_pillar_leans_before_it_shatters() {
        let map = Map::load("######\n#....#\n#....#\n######");
        for side in [-1., 1.] {
            let mut w = Wreck::new(vec![Cell(2, 1), Cell(2, 2)], true, side, 14.);
            let top = vec2(2.3, 1.) * TILE;
            assert_eq!(w.place(top, 1.), top);
            let mut last = top;
            let mut ticks = 0;
            while w.tick(&map) {
                let now = w.place(top, 1.);
                assert!((now.x - last.x) * side > 0. && (now - last).length() < 26.);
                (last, ticks) = (now, ticks + 1);
            }
            assert!(
                ticks >= 8 && (last.x - top.x) * side > 20.,
                "{ticks} {last}"
            );
        }
    }
}
