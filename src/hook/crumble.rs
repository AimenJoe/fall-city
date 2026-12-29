//! 떠 있는 돌은 딛거나 매달린 동안 금이 가고, 떠나면 곧 등 뒤에서 떨어진다. 규칙만 있고 그리지 않는다.
//! 까닭과 잰 값은 docs/decisions/0014.
use super::{debris::Blow, Cell, Event, Map, Rope, Stage, Tile, BODY, TILE};
use macroquad::math::{vec2, Vec2};
/// 이보다 큰 덩어리는 도시의 뼈대라 무너지지 않는다.
const FIRM: usize = 64;
/// 한 번에 떨어지는 조각의 너비(칸).
const WIDE: f32 = 5.;
/// 한 조각에 머물 수 있는 틱.
pub const STAY: u16 = 240;
/// 떠난 조각이 떨어지기까지. 바로 아래에 주인공이 있으면 여덟 배(6초)까지 기다려 준다.
const LEAVE: u16 = 45;
/// 이웃 조각이 떨어지고 따라 떨어지기까지.
const SPREAD: u16 = 60;
/// 떨어진 조각이 화면 밖에서 되돌아오기까지.
const BACK: u16 = 900;
/// 쉼터가 아닌 단단한 자리에서 쉴 수 있는 틱과, 땅이 울려 몸을 띄우는 빠르기.
pub const REST: u16 = 360;
const TOSS: f32 = 17.;
/// 울리기 전에 떨림과 먼지로 알리는 틱.
const WARN: u16 = 60;
/// 갈고리를 이만큼 다른 자리에 새로 박으면 쉬는 것이 아니라 애쓰는 것이다.
const REACH: f32 = 40.;
/// 이 안에 적이 있으면 싸우는 중이라 쉬는 시간을 세지 않는다.
const FIGHT: Vec2 = vec2(240., 110.);
/// 종과 첫 문 곁은 쉼터다. 무너지지도 울리지도 않는다.
const SHELTER: Vec2 = vec2(200., 160.);
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Whole,
    /// 금이 간 채 딛거나 매달린 틱과, 떠난 뒤 지난 틱.
    Cracked {
        held: u16,
        left: u16,
    },
    /// 떨어진 거리와 빠르기.
    Falling {
        drop: f32,
        v: f32,
    },
    /// 떨어지고 나서 지난 틱.
    Gone(u16),
}
#[derive(Clone, Debug)]
pub struct Piece {
    pub cells: Vec<Cell>,
    pub state: State,
    /// 왼쪽 위와 오른쪽 아래.
    pub low: Vec2,
    pub high: Vec2,
    /// 같은 덩어리에서 갈라진 조각은 번호가 같다.
    lump: usize,
}
impl Piece {
    /// 떨어지기까지 얼마나 왔는가(0~1). 금의 길이와 떨림은 이것으로 그린다.
    pub fn strain(&self) -> f32 {
        match self.state {
            State::Whole | State::Gone(_) => 0.,
            State::Falling { .. } => 1.,
            State::Cracked { held, left } => (held as f32 / STAY as f32)
                .max(left as f32 / LEAVE as f32)
                .min(1.),
        }
    }
    #[cfg(test)]
    pub fn near_hero(&self, s: &Stage) -> bool {
        self.near(s.hero.at + BODY * 0.5, 480., 270.)
    }
    /// 화면 안팎을 가를 때 쓴다.
    pub fn near(&self, p: Vec2, x: f32, y: f32) -> bool {
        p.x > self.low.x - x
            && p.x < self.high.x + x
            && p.y > self.low.y - y
            && p.y < self.high.y + y
    }
}
#[derive(Clone)]
pub struct Ruin {
    pub pieces: Vec<Piece>,
    /// 칸마다 어느 조각인가.
    at: Vec<Option<u16>>,
    w: i32,
    /// 쉼터가 아닌 단단한 자리에서 쉰 틱과, 쉬기 시작한 자리.
    pub idle: u16,
    spot: Vec2,
    /// 마지막으로 갈고리를 박은 자리.
    grip: Vec2,
    /// 곧 울릴 자리와, 얼마나 가까웠는가(0~1).
    pub alarm: Option<(Vec2, f32)>,
}
const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
fn over(a: Vec2, b: Vec2, p: Vec2, s: Vec2) -> bool {
    a.x < p.x + s.x && a.x + b.x > p.x && a.y < p.y + s.y && a.y + b.y > p.y
}
impl Ruin {
    pub fn new(map: &Map) -> Self {
        let mut at = vec![None; (map.w * map.h) as usize];
        let mut seen = vec![false; at.len()];
        let mut pieces = vec![];
        let index = |c: Cell| (c.1 * map.w + c.0) as usize;
        for lump in 0..at.len() {
            let c = Cell(lump as i32 % map.w, lump as i32 / map.w);
            if seen[lump] || map.get(c) != Tile::Stone {
                continue;
            }
            let (mut all, mut i) = (vec![c], 0);
            seen[lump] = true;
            // 벽돌에 박힌 돌과 종이 놓인 돌은 뼈대다.
            let mut firm = false;
            while i < all.len() {
                let c = all[i];
                i += 1;
                // 첫 문을 덮은 벽이 처음 거는 사람 위로 떨어지지 않는다.
                let gate = (c.mid() - map.start).abs();
                firm |= gate.x < SHELTER.x && gate.y < SHELTER.y * 1.5;
                firm |= map.bells.iter().any(|b| {
                    let b = Cell::at(*b);
                    c.0 == b.0 && (1..=3).contains(&(c.1 - b.1))
                });
                for d in SIDES {
                    let q = Cell(c.0 + d.0, c.1 + d.1);
                    firm |= map.get(q) == Tile::Brick;
                    if q.0 < 0
                        || q.1 < 0
                        || q.0 >= map.w
                        || q.1 >= map.h
                        || map.get(q) != Tile::Stone
                    {
                        continue;
                    }
                    if !std::mem::replace(&mut seen[index(q)], true) {
                        all.push(q);
                    }
                }
            }
            if firm || all.len() > FIRM {
                continue;
            }
            let l = all.iter().map(|c| c.0).min().unwrap();
            let wide = all.iter().map(|c| c.0).max().unwrap() - l + 1;
            let n = (wide as f32 / WIDE).round().max(1.) as i32;
            for k in 0..n {
                let part = all.iter().copied().filter(|c| (c.0 - l) * n / wide == k);
                let cells: Vec<Cell> = part.collect();
                let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
                for c in &cells {
                    at[index(*c)] = Some(pieces.len() as u16);
                    low = low.min(c.mid() - Vec2::splat(TILE * 0.5));
                    high = high.max(c.mid() + Vec2::splat(TILE * 0.5));
                }
                pieces.push(Piece {
                    cells,
                    state: State::Whole,
                    low,
                    high,
                    lump,
                });
            }
        }
        Self {
            pieces,
            at,
            w: map.w,
            idle: 0,
            spot: Vec2::ZERO,
            grip: Vec2::ZERO,
            alarm: None,
        }
    }
    /// 이 칸이 떨어지기까지 얼마나 왔는가(0~1).
    pub fn strain(&self, c: Cell) -> f32 {
        self.piece(c).map_or(0., |i| self.pieces[i].strain())
    }
    /// 이 칸의 돌이 떨어지는 중이면 떨어진 거리.
    pub fn fallen(&self, c: Cell) -> Option<f32> {
        match self.pieces[self.piece(c)?].state {
            State::Falling { drop, .. } => Some(drop),
            _ => None,
        }
    }
    fn piece(&self, c: Cell) -> Option<usize> {
        if c.0 < 0 || c.1 < 0 || c.0 >= self.w {
            return None;
        }
        self.at.get((c.1 * self.w + c.0) as usize)?.map(usize::from)
    }
    /// 지금 딛거나 매달린 조각인가.
    pub fn touched(&self, s: &Stage) -> Vec<usize> {
        let mut cells = vec![];
        if s.hero.ground {
            cells.extend(Map::cover(
                s.hero.at + vec2(0., BODY.y + 1.),
                vec2(BODY.x, 2.),
            ));
        }
        if let Rope::Stuck { at, foe: None, .. } = s.rope {
            cells.extend(Map::cover(at - Vec2::splat(3.), Vec2::splat(6.)));
        }
        cells.retain(|c| s.map.get(*c) == Tile::Stone);
        cells.into_iter().filter_map(|c| self.piece(c)).collect()
    }
    pub fn sheltered(s: &Stage) -> bool {
        s.bells.iter().any(|b| {
            let d = (b.at - s.hero.at).abs();
            d.x < SHELTER.x && d.y < SHELTER.y
        }) || (s.map.start - s.hero.at).length() < SHELTER.x
    }
    /// 규칙 한 틱. 몸과 줄이 움직인 뒤에 부른다. `away`는 되짚어 가는 중이라 아무것도 딛지 않는다는 뜻이고,
    /// `kept`는 되짚어 갈 자취가 지나는 네모인가를 답한다. 그 자리에는 돌이 되돌아오지 않는다.
    pub fn tick(&mut self, s: &mut Stage, away: bool, kept: &dyn Fn(Vec2, Vec2) -> bool) -> Blow {
        let mut blow = Blow::default();
        self.alarm = None;
        let touched = if away { vec![] } else { self.touched(s) };
        if !away {
            blow.toss = self.tremble(s, !touched.is_empty());
        }
        let hero = s.hero.at + BODY * 0.5;
        for i in 0..self.pieces.len() {
            let on = touched.contains(&i);
            let p = &mut self.pieces[i];
            match p.state {
                State::Whole if on => p.state = State::Cracked { held: 1, left: 0 },
                State::Whole => {}
                State::Cracked { held, left } => {
                    let under = hero.x > p.low.x - 40.
                        && hero.x < p.high.x + 40.
                        && (0. ..600.).contains(&(hero.y - p.high.y));
                    let wait = if under { LEAVE * 8 } else { LEAVE };
                    if held >= STAY || left >= wait {
                        self.fall(s, i);
                    } else if on {
                        p.state = State::Cracked {
                            held: held + 1,
                            left: 0,
                        };
                    } else {
                        p.state = State::Cracked {
                            held,
                            left: left + 1,
                        };
                    }
                }
                State::Falling { drop, v } => {
                    let v = (v + 0.6).min(16.);
                    p.state = State::Falling { drop: drop + v, v };
                    self.crush(s, i, drop + v, &mut blow);
                }
                State::Gone(n) => {
                    // 보이지 않는 곳에서, 적이 끼지 않을 때만 되돌아온다.
                    let stuck = s
                        .foes
                        .iter()
                        .any(|f| f.alive() && over(f.at, f.size(), p.low, p.high - p.low));
                    if n >= BACK && !stuck && !p.near(hero, 620., 400.) && !kept(p.low, p.high) {
                        for c in &p.cells {
                            s.map.set(*c, Tile::Stone);
                        }
                        p.state = State::Whole;
                    } else {
                        p.state = State::Gone(n.saturating_add(1));
                    }
                }
            }
        }
        blow
    }
    fn fall(&mut self, s: &mut Stage, i: usize) {
        let p = &mut self.pieces[i];
        p.state = State::Falling { drop: 0., v: 0. };
        s.events.push(Event::Crash((p.low + p.high) * 0.5, 0.5));
        let (lump, cells) = (p.lump, p.cells.clone());
        for c in &cells {
            s.map.set(*c, Tile::Air);
        }
        for q in &mut self.pieces {
            if q.lump == lump && q.state == State::Whole {
                q.state = State::Cracked {
                    held: STAY - SPREAD,
                    left: 0,
                };
            }
        }
        // 여기에 매달린 금 간 기둥도 함께 뜯긴다.
        for c in &cells {
            for d in SIDES {
                let q = Cell(c.0 + d.0, c.1 + d.1);
                if s.map.get(q) == Tile::Crack {
                    s.collapse(q);
                }
            }
        }
    }
    /// 떨어지는 조각이 적을 깔고, 무엇에든 닿으면 부서진다. 길을 막는 돌무더기는 남기지 않는다.
    fn crush(&mut self, s: &mut Stage, i: usize, drop: f32, blow: &mut Blow) {
        let p = &mut self.pieces[i];
        let mut land = drop > 4000.;
        for c in &p.cells {
            let (a, b) = (
                c.mid() + vec2(-0.5 * TILE, drop - 0.5 * TILE),
                Vec2::splat(TILE),
            );
            land |= Map::cover(a + vec2(4., 4.), b - vec2(8., 4.)).any(|q| s.map.get(q).blocks());
            for (k, f) in s.foes.iter().enumerate() {
                if f.solid() && over(a, b, f.at, f.size()) && !blow.crushed.contains(&k) {
                    blow.crushed.push(k);
                }
            }
            // 위에서 덮칠 때만 아프다. 함께 떨어지는 발밑도, 살짝 스친 것도 괜찮다.
            let (a, b) = (a + Vec2::splat(10.), b - Vec2::splat(20.));
            if a.y < s.hero.at.y && over(a, b, s.hero.at, BODY) {
                blow.hurt = Some(a + b * 0.5);
            }
        }
        if land {
            p.state = State::Gone(0);
            s.events.push(Event::Crash(
                vec2((p.low.x + p.high.x) * 0.5, p.high.y + drop),
                0.7,
            ));
        }
    }
    /// 단단한 자리도 쉼터가 아니면 오래는 못 있는다. 땅이 울려 몸을 띄우고, 벽돌은 발밑이 꺼지고, 박힌 갈고리는 빠진다.
    fn tremble(&mut self, s: &mut Stage, loose: bool) -> Option<f32> {
        // 매달렸으면 크게 흔들려도 갈고리가 박힌 자리에 있는 것으로 본다.
        let at = match s.rope {
            Rope::Stuck { at, .. } => at,
            _ => s.hero.at,
        };
        if (at - self.spot).length() > 200. || loose || Self::sheltered(s) {
            self.spot = at;
            self.idle = 0;
            return None;
        }
        if let Rope::Stuck { at, .. } = s.rope {
            if (at - self.grip).length() > REACH {
                self.idle = 0;
            }
            self.grip = at;
        }
        let fight = s.foes.iter().any(|f| {
            let d = (f.mid() - s.hero.at - BODY * 0.5).abs();
            f.alive() && d.cmplt(FIGHT).all()
        });
        if fight {
            self.idle = self.idle.min(REST - WARN);
            return None;
        }
        self.idle += 1;
        let foot = s.hero.at + vec2(BODY.x * 0.5, BODY.y);
        let held = s.hero.ground || s.hanging();
        if self.idle < REST || !held {
            let near = self.idle.saturating_sub(REST - WARN);
            let at = if s.hanging() { at } else { foot };
            self.alarm = (held && near > 0).then_some((at, f32::from(near) / f32::from(WARN)));
            return None;
        }
        self.idle = 0;
        s.release(false);
        let foot = s.hero.at + vec2(0., BODY.y);
        s.events.push(Event::Crash(foot, 0.4));
        let under = Cell::at(foot + vec2(BODY.x * 0.5, 4.));
        if s.hero.ground && s.map.get(under) == Tile::Brick {
            s.dig(foot - vec2(25., 0.), vec2(80., 40.), 2.);
            return None;
        }
        Some(TOSS)
    }
}
