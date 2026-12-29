//! 시험에서만 쓰는 조종사. 0.4초에 한 번, 사람이 할 수 있는 서른여섯 가지를 조금 앞까지 해 보고 고른다.
use super::*;
use std::collections::VecDeque;
const HOLD: u32 = 24;
const AHEAD: u32 = 44;
pub struct Pilot {
    bell: usize,
    far: Vec<f32>,
    been: Vec<f32>,
    bricks: usize,
    left: u32,
    hold: Input,
    /// 갈고리를 누르고 있는 틱. 0이면 톡 친다.
    press: u32,
}
fn bricks(m: &Map) -> usize {
    (0..m.w * m.h)
        .filter(|i| m.get(Cell(i % m.w, i / m.w)) == Tile::Brick)
        .count()
}
/// 종까지 남은 칸 수. 벽돌은 파며 갈 수 있어서 조금 멀게만 친다.
fn field(m: &Map, to: Vec2) -> Vec<f32> {
    let mut far = vec![1000.; (m.w * m.h) as usize];
    let mut next = VecDeque::from([(Cell::at(to), 0.)]);
    while let Some((c, d)) = next.pop_front() {
        if c.0 < 0 || c.1 < 0 || c.0 >= m.w || c.1 >= m.h {
            continue;
        }
        let d = match m.get(c) {
            Tile::Air | Tile::Plank => d,
            Tile::Brick => d + 4.,
            _ => continue,
        };
        let old = &mut far[(c.1 * m.w + c.0) as usize];
        if d < *old {
            *old = d;
            for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                next.push_back((Cell(c.0 + x, c.1 + y), d + 1.));
            }
        }
    }
    far
}
/// 버튼은 한 번만 누르고 스틱은 그대로 둔다. `age`는 누른 뒤 지난 틱.
fn held(a: Input, age: u32, press: u32) -> Input {
    Input {
        hook: false,
        hook_held: a.hook_held && age < press,
        jump: false,
        attack: false,
        ..a
    }
}
impl Pilot {
    pub fn new(s: &Stage, bell: usize) -> Self {
        Self {
            bell,
            far: field(&s.map, s.bells[bell].at),
            been: vec![0.; (s.map.w * s.map.h) as usize],
            bricks: bricks(&s.map),
            left: 0,
            hold: Input::default(),
            press: 0,
        }
    }
    /// 위에서 `rows`칸 안의 하늘로만 가려는 손.
    pub fn high(s: &Stage, bell: usize, rows: i32) -> Self {
        let mut map = s.map.clone();
        for i in rows * map.w..map.h * map.w {
            map.set(Cell(i % map.w, i / map.w), Tile::Stone);
        }
        Self {
            far: field(&map, s.bells[bell].at),
            ..Self::aiming(s, bell)
        }
    }
    /// 느려진 동안 여덟 틱(실제로는 0.4초쯤)을 눌러 겨누는 손.
    pub fn aiming(s: &Stage, bell: usize) -> Self {
        Self {
            press: 14,
            ..Self::new(s, bell)
        }
    }
    pub fn next(&mut self, s: &Stage) -> Input {
        if self.left > 0 {
            self.left -= 1;
            return held(self.hold, HOLD - 1 - self.left, self.press);
        }
        let now = bricks(&s.map);
        if now < self.bricks {
            self.bricks = now;
            self.far = field(&s.map, s.bells[self.bell].at);
        }
        // 같은 자리에서 맴돌면 다른 길을 고른다.
        let k = Self::spot(s);
        if let Some(n) = self.been.get_mut(k) {
            *n += 1.5;
        }
        let mut best = (f32::INFINITY, Input::default());
        for turn in 0..9 {
            let stick = if turn == 8 {
                Vec2::ZERO
            } else {
                Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4)
            };
            for act in 0..4 {
                let input = Input {
                    stick,
                    hook: act == 1,
                    hook_held: act == 1 && self.press > 0,
                    jump: act == 2,
                    jump_held: act == 2,
                    attack: act == 3,
                };
                let score = self.score(s, input) + act as f32 * 0.1;
                if score < best.0 {
                    best = (score, input);
                }
            }
        }
        self.hold = best.1;
        self.left = HOLD - 1;
        best.1
    }
    fn spot(s: &Stage) -> usize {
        let c = Cell::at(s.hero.chest());
        (c.1 * s.map.w + c.0).max(0) as usize
    }
    fn score(&self, s: &Stage, input: Input) -> f32 {
        let mut t = s.clone();
        t.step(input);
        for age in 1..AHEAD {
            t.step(held(input, age, self.press));
        }
        if t.bells[self.bell].rung {
            return -100.;
        }
        let k = Self::spot(&t);
        let d = self.far.get(k).map_or(200., |d| d + self.been[k]);
        let lost = s.hero.hp.saturating_sub(t.hero.hp) as f32;
        let dug = self.bricks.saturating_sub(bricks(&t.map)) as f32;
        d + lost * 5. - dug * 0.8
    }
}
