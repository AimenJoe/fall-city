//! 탐험의 갈고리 규칙. 예전 시험 지형은 물리 회귀 시험에서만 불러온다.
//! 규칙만 있고 그리지 않는다. 그리기는 draw.rs, 소리는 sound.rs.
mod cel_map;
mod city;
mod draw;
pub(crate) use draw::{air, Imprint, Show};
#[cfg(test)]
mod fixture;
#[cfg(test)]
const CUT_STOP: u8 = 5;
#[cfg(test)]
const RUSH_STOP: u8 = 8;
mod focus;
mod foe;
mod map;
mod play;
mod sheet;
mod sound;
pub use play::Play;
#[cfg(test)]
mod city_tests;
#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod pilot;
#[cfg(test)]
mod tests;
use crate::tuning::HOOK as T;
use focus::Focus;
use foe::{Foe, Kind, Mood};
use macroquad::math::{vec2, Vec2};
use map::{Cell, Map, Tile, TILE};
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// 스틱. 오른쪽과 아래가 양수.
    pub stick: Vec2,
    /// 갈고리를 누른 틱과 누르고 있는 동안. 떼는 틱에 쏜다(focus.rs).
    pub hook: bool,
    pub hook_held: bool,
    #[cfg(test)]
    pub jump: bool,
    #[cfg(test)]
    pub jump_held: bool,
    #[cfg(test)]
    pub attack: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(test), allow(dead_code))] // Includes breakable terrain events from the regression fixture.
pub enum Event {
    /// 갈고리를 누른 순간. 쏘는 것은 뗄 때라, 손이 먼저 대답을 받게 한다.
    Ready,
    Shoot,
    Stick(Vec2),
    Miss(Vec2),
    Release(Vec2),
    Jump(Vec2),
    Land(Vec2, f32),
    Bump(Vec2),
    Slash,
    Hit(Vec2, bool),
    Clang(Vec2),
    Grab(Vec2),
    Throw(Vec2),
    Hurt(Vec2),
    Tell(Vec2),
    Slam(Vec2),
    Smash(Vec2),
    Burst(Vec2, bool),
    Brick(Vec2),
    Crack(Vec2),
    Crash(Vec2, f32),
    Bell(Vec2),
    Wake(Vec2),
    Win,
}
/// 스틱을 어떻게 읽었는가.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lean {
    /// 겨눈 그대로.
    Exact,
    /// 정확히 겨눈 것이 아니라서 앞 위 대각선으로 돌린다. 적은 앞에서 너그럽게 찾는다.
    Rise,
    /// 땅에서 눌러 앞을 겨눈다. 적은 앞에서 똑같이 너그럽게 찾는다.
    Ahead,
}
/// 누르면 무엇이 걸리는가. 그리기는 이것으로 표시의 모양을 고른다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Wall,
    Crack,
    Crab(usize),
    Guard(usize),
    Bell(usize),
    /// 닿는 것이 없다.
    Empty,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    pub at: Vec2,
    pub mark: Mark,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rope {
    Idle,
    /// 날아가는 갈고리.
    Fly {
        tip: Vec2,
        aim: Aim,
    },
    /// 걸렸다. `len`은 줄이 쉬는 길이, `foe`는 걸린 적.
    Stuck {
        at: Vec2,
        len: f32,
        foe: Option<usize>,
        crack: bool,
        age: u16,
    },
    /// 작은 적을 끌어오는 중.
    Yank {
        foe: usize,
        age: u8,
    },
    /// 빗나가 돌아오는 중.
    Back {
        tip: Vec2,
    },
}
pub const BODY: Vec2 = vec2(30., 62.);
#[derive(Clone, Debug)]
pub struct Hero {
    pub at: Vec2,
    pub was: Vec2,
    pub v: Vec2,
    pub face: f32,
    pub ground: bool,
    pub hp: u8,
    pub hurt: u8,
    pub down: u8,
    pub swing: Option<u8>,
    // Ground chain. A single buffered edge can advance exactly one cut.
    chain: u8,
    grace: u8,
    #[cfg(test)]
    pub swing_id: u32,
    pub swing_dir: Vec2,
    pub holding: Option<usize>,
    pub thrown: u8,
    #[cfg(test)]
    coyote: u8,
    #[cfg(test)]
    jump_aim: Vec2,
    hook_aim: Vec2,
    #[cfg(test)]
    cut_aim: Vec2,
    #[cfg(test)]
    jump_buffer: u8,
    attack_buffer: u8,
    hook_buffer: u8,
    jumping: bool,
    #[cfg(test)]
    drop: u8,
}
impl Hero {
    fn new(foot: Vec2) -> Self {
        let at = foot - vec2(BODY.x * 0.5, BODY.y);
        Self {
            at,
            was: at,
            v: Vec2::ZERO,
            face: 1.,
            ground: true,
            hp: HP,
            hurt: 0,
            down: 0,
            swing: None,
            #[cfg(test)]
            swing_id: 0,
            chain: 0,
            grace: 0,
            swing_dir: Vec2::X,
            holding: None,
            thrown: 0,
            #[cfg(test)]
            coyote: 0,
            #[cfg(test)]
            jump_aim: Vec2::ZERO,
            hook_aim: Vec2::ZERO,
            #[cfg(test)]
            cut_aim: Vec2::ZERO,
            #[cfg(test)]
            jump_buffer: 0,
            attack_buffer: 0,
            hook_buffer: 0,
            jumping: false,
            #[cfg(test)]
            drop: 0,
        }
    }
    fn cancel_cut(&mut self) {
        // A new jump+attack from idle remains a valid aerial attack.
        if self.swing.take().is_some() {
            self.attack_buffer = 0;
        }
        self.chain = 0;
        self.grace = 0;
    }
    fn windup(&self) -> u8 {
        T.windup + if self.chain == 3 { 3 } else { 0 }
    }
    fn duration(&self) -> u8 {
        self.windup() + T.active + T.recovery + if self.chain == 3 { 4 } else { 0 }
    }
    #[cfg(test)]
    fn linkable(&self) -> bool {
        matches!(self.chain, 1 | 2)
    }
    pub fn chest(&self) -> Vec2 {
        self.at + vec2(BODY.x * 0.5, 26.)
    }
}
pub const HP: u8 = 5;
#[derive(Clone, Debug)]
pub struct Slab {
    pub at: Vec2,
    #[cfg(test)]
    pub was: Vec2,
    pub size: Vec2,
    #[cfg(test)]
    pub v: f32,
    pub falling: bool,
    pub landed: bool,
    cells: Vec<Cell>,
    #[cfg(test)]
    hit: bool,
}
#[derive(Clone, Debug)]
pub struct Bell {
    pub at: Vec2,
    pub rung: bool,
    /// 울린 뒤 흔들리는 시간.
    #[cfg(test)]
    pub sway: u8,
}
#[derive(Clone)]
pub struct Stage {
    pub map: Map,
    pub hero: Hero,
    pub rope: Rope,
    pub foes: Vec<Foe>,
    pub slabs: Vec<Slab>,
    pub bells: Vec<Bell>,
    pub events: Vec<Event>,
    pub ticks: u64,
    /// 첫 움직임부터 세 종을 울릴 때까지.
    #[cfg(test)]
    pub clock: u32,
    #[cfg(test)]
    pub done: Option<u32>,
    weapon: crate::combat::Weapon,
    pub freeze: u8,
    pub stick: Vec2,
    /// 매달려 옆으로 미는 힘.
    swing: f32,
    lead: focus::Lead,
    pub focus: Focus,
    /// 해 본 것. 안내를 거두는 데 쓴다.
    pub hooks: u32,
    pub flings: u32,
    pub throws: u32,
    #[cfg(test)]
    home: Vec2,
    #[cfg(test)]
    moved: bool,
}
/// 적에게 끌리는 각도. 스틱을 정확히 겨누면 그 자리가 먼저다.
const NEAR: f32 = 0.26;
/// 60 Hz, excluding freezes.
pub const BREAK_FREE: u16 = 108;
impl Stage {
    #[cfg(test)]
    pub fn new() -> Self {
        Self::with(include_str!("level.txt"))
    }
    pub fn with(text: &str) -> Self {
        let map = Map::load(text);
        let mut foes: Vec<Foe> = vec![];
        foes.extend(map.crabs.iter().map(|&p| Foe::new(Kind::Crab, p)));
        foes.extend(map.guards.iter().map(|&p| Foe::new(Kind::Guard, p)));
        let mut slabs: Vec<Slab> = vec![];
        for y in 0..map.h {
            for x in 0..map.w {
                let c = Cell(x, y);
                if map.get(c) != Tile::Slab || slabs.iter().any(|s| s.cells.contains(&c)) {
                    continue;
                }
                let cells = map.group(c);
                let x1 = cells.iter().map(|c| c.0).max().unwrap();
                let y1 = cells.iter().map(|c| c.1).max().unwrap();
                let at = vec2(x as f32, y as f32) * TILE;
                slabs.push(Slab {
                    at,
                    #[cfg(test)]
                    was: at,
                    size: vec2((x1 - x + 1) as f32, (y1 - y + 1) as f32) * TILE,
                    #[cfg(test)]
                    v: 0.,
                    falling: false,
                    landed: false,
                    cells,
                    #[cfg(test)]
                    hit: false,
                });
            }
        }
        let bells = map.bells.iter().map(|&at| Bell {
            at,
            rung: false,
            #[cfg(test)]
            sway: 0,
        });
        Self {
            hero: Hero::new(map.start),
            #[cfg(test)]
            home: map.start,
            rope: Rope::Idle,
            foes,
            slabs,
            bells: bells.collect(),
            events: vec![],
            ticks: 0,
            #[cfg(test)]
            clock: 0,
            #[cfg(test)]
            done: None,
            weapon: Default::default(),
            freeze: 0,
            stick: Vec2::ZERO,
            swing: 0.,
            lead: Default::default(),
            focus: Focus::default(),
            hooks: 0,
            flings: 0,
            throws: 0,
            #[cfg(test)]
            moved: false,
            map,
        }
    }
    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn rung(&self) -> usize {
        self.bells.iter().filter(|b| b.rung).count()
    }
    pub fn hanging(&self) -> bool {
        matches!(self.rope, Rope::Stuck { .. })
    }
    /// 스틱이 가리키는 쪽. 스틱을 놓았거나, 땅에서 옆으로 밀며 톡 치면 앞 위 대각선이다.
    /// 눌러 겨누면 땅에서도 민 쪽 그대로다.
    fn heading(&self) -> (Vec2, Lean) {
        if self.focus.poised(self.hero.hook_buffer > 0) {
            self.pressed()
        } else {
            self.tapped()
        }
    }
    fn tapped(&self) -> (Vec2, Lean) {
        let s = self.stick;
        let front = |x: f32| (vec2(x * 0.72, -0.69), Lean::Rise);
        if s.length() < 0.35 {
            front(self.hero.face)
        } else if self.sideways() {
            front(s.x.signum())
        } else {
            (s.normalize(), Lean::Exact)
        }
    }
    fn pressed(&self) -> (Vec2, Lean) {
        let s = self.stick;
        // 던질 때는 옆으로 민 것을 늘 옆으로 던진다.
        if !self.sideways() || self.hero.holding.is_some() {
            return self.tapped();
        }
        // 엄지가 조금 처져도 발밑이 아니라 앞이다.
        (vec2(s.x, s.y.min(0.)).normalize(), Lean::Ahead)
    }
    /// 땅에서 스틱을 옆으로 밀고 있는가. 달리며 누르는 일이 많고 발밑을 겨눌 일은 없어서, 엄지가 조금 처지거나 들려도 봐준다.
    /// 공중에서는 옆도 아래도 겨눈 그대로 나간다.
    pub(super) fn sideways(&self) -> bool {
        let s = self.stick;
        let tilt = (s.y / s.x.abs().max(1e-4)).atan().to_degrees();
        self.hero.ground && s.length() >= 0.35 && (-T.flat_up..=T.flat_down).contains(&tilt)
    }
    pub fn aim(&self) -> Aim {
        self.aim_at(self.hero.chest())
    }
    /// 가슴이 `from`에 있다면 어디에 걸리는가. 그릴 때 틱 사이의 자리에서 다시 물을 수 있다.
    fn aim_at(&self, from: Vec2) -> Aim {
        self.aim_to(from, self.heading())
    }
    fn aim_to(&self, from: Vec2, (dir, lean): (Vec2, Lean)) -> Aim {
        let loose = lean == Lean::Rise;
        let hold = self.hero.holding;
        let mut best: Option<(f32, Aim)> = None;
        let mut offer = |at: Vec2, mark: Mark, flat: Vec2, cone: f32, reach: f32| {
            let d = at - from;
            let far = d.length();
            if !(1. ..=reach).contains(&far) {
                return;
            }
            let angle = flat.angle_between(d).abs();
            let score = angle * 300. + far * 0.35;
            if angle < cone && best.is_none_or(|b| score < b.0) && self.map.sees(from, at) {
                best = Some((score, Aim { at, mark }));
            }
        };
        // 느슨하게 겨눌 때 적은 옆으로 찾는다.
        let flat = if lean == Lean::Exact {
            dir
        } else {
            vec2(dir.x.signum(), 0.)
        };
        let cone = match (loose, hold.is_some()) {
            (_, true) => 0.6,
            (true, _) => 0.5,
            _ => NEAR,
        };
        for (i, f) in self.foes.iter().enumerate() {
            if !f.alive() || hold == Some(i) {
                continue;
            }
            let mark = match f.kind {
                Kind::Crab if f.mood == Mood::Flung => continue,
                Kind::Crab => Mark::Crab(i),
                Kind::Guard => Mark::Guard(i),
            };
            // 문지기는 던질 곳으로는 늘 잡지만, 줄은 정확히 겨눌 때만 건다.
            let guard = f.kind == Kind::Guard && hold.is_none();
            if !(guard && loose) {
                let reach = if loose && hold.is_none() {
                    330.
                } else {
                    T.range
                };
                offer(f.mid(), mark, flat, cone, reach);
            }
            if !guard && lean == Lean::Ahead {
                offer(f.mid(), mark, flat, 0.5, 330.);
            }
        }
        if hold.is_some() {
            for (i, b) in self.bells.iter().enumerate() {
                if !b.rung {
                    offer(b.at, Mark::Bell(i), flat, 0.4, T.range);
                }
            }
            return best.map_or(
                Aim {
                    at: from
                        + (if loose {
                            vec2(dir.x.signum(), -0.12)
                        } else {
                            dir
                        }) * 230.,
                    mark: Mark::Empty,
                },
                |b| b.1,
            );
        }
        if let Some((_, aim)) = best {
            return aim;
        }
        // 겨눈 쪽부터 조금씩 벌려 가며 걸릴 데를 찾는다. 정확히 겨눈 자리에 걸리면 늘 그 자리다.
        // 느슨하게 겨눌 때는 코앞의 벽보다 멀찍이 위에 거는 쪽이 낫다.
        // 금 간 기둥은 가늘어서, 거의 맞게 겨누면 옆의 돌보다 먼저 잡는다.
        for k in 0..=3 {
            for side in [-1., 1.] {
                let d = Vec2::from_angle(k as f32 * 0.06 * side).rotate(dir);
                if let Some((at, c)) = self.map.ray(from, d, T.range) {
                    if self.map.get(c) == Tile::Crack {
                        let at = at + d * 12.;
                        let mark = Mark::Crack;
                        return Aim { at, mark };
                    }
                }
            }
        }
        // 몸에 닿은 벽을 겨누면 걸려도 제자리다. 그때는 위로 더 벌려, 벽 저 위나 벽 너머를 찾는다.
        let good = |at: Vec2, near: f32| {
            let d = at - from;
            let side = (at.x / TILE - (at.x / TILE).round()).abs() < 0.01;
            let hug = side && d.x.abs() < T.hug;
            d.length() >= if hug { near.max(T.climb) } else { near }
        };
        let blocked = self
            .map
            .ray(from, dir, T.range)
            .is_some_and(|(at, _)| !good(at, 50.));
        for near in if loose { [150., 50.] } else { [50., 50.] } {
            for k in 0..=if blocked { 36 } else { 13 } {
                for side in [-1., 1.] {
                    let a = k as f32 * 0.07 * side * dir.x.signum();
                    let d = Vec2::from_angle(a).rotate(dir);
                    // 막혔을 때만 위로 더 벌리되, 등 뒤까지는 돌리지 않는다.
                    if k > 13 && (side > 0. || d.x * dir.x.signum() < -0.35) {
                        continue;
                    }
                    let Some((at, c)) = self.map.ray(from, d, T.range) else {
                        continue;
                    };
                    if !good(at, near) {
                        continue;
                    }
                    let crack = self.map.get(c) == Tile::Crack;
                    let (at, mark) = if crack {
                        (at + d * 12., Mark::Crack)
                    } else {
                        (at, Mark::Wall)
                    };
                    // 바로 가리킨 곳이 아니라 옆에서 찾은 자리면, 앞 화면에서 고른 자리를 먼저 지킨다.
                    // 새 자리가 스틱에 뚜렷이 더 가까울 때만 옮긴다.
                    let off = |p: Vec2| dir.angle_between(p - from).abs();
                    return self
                        .kept(from)
                        .filter(|a| k > 0 && good(a.at, 50.) && off(a.at) < off(at) + T.cling)
                        .unwrap_or(Aim { at, mark });
                }
            }
        }
        let empty = Aim {
            at: from + dir * T.range * 0.8,
            mark: Mark::Empty,
        };
        let wide = 14. * 0.07;
        self.kept(from)
            .filter(|a| good(a.at, 50.) && dir.angle_between(a.at - from).abs() < wide)
            .unwrap_or(empty)
    }
    fn hooks_tick(&mut self, stick: Vec2) {
        let from = self.hero.chest();
        if self.hero.hook_buffer > 0 && !matches!(self.rope, Rope::Yank { .. }) {
            self.hero.cancel_cut();
            let aim = self.aim();
            self.hero.hook_buffer = 0;
            if let Some(i) = self.hero.holding.take() {
                self.throw(i, aim);
            } else {
                self.rope = Rope::Fly { tip: from, aim };
                self.events.push(Event::Shoot);
                let dx = aim.at.x - from.x;
                if dx.abs() > 12. {
                    self.hero.face = dx.signum();
                }
            }
        }
        match self.rope {
            Rope::Idle => {}
            Rope::Fly { tip, aim } => {
                // 움직이는 적은 날아가는 동안에도 따라간다.
                let at = match aim.mark {
                    Mark::Crab(i) | Mark::Guard(i) if self.foes[i].alive() => self.foes[i].mid(),
                    _ => aim.at,
                };
                let d = at - tip;
                if d.length() > T.shot {
                    self.rope = Rope::Fly {
                        tip: tip + d.normalize() * T.shot,
                        aim,
                    };
                    return;
                }
                self.bite(at, aim.mark);
            }
            Rope::Stuck {
                at,
                len,
                foe,
                crack,
                age,
            } => {
                let at = foe.map_or(at, |i| self.foes[i].mid());
                let gone = foe.is_some_and(|i| !self.foes[i].alive())
                    || foe.is_none() && !self.near_solid(at);
                if gone {
                    self.release(false);
                    return;
                }
                if crack && age >= T.strain as u16 {
                    self.release(false);
                    self.collapse(Cell::at(at));
                    return;
                }
                if foe.is_none() && !crack && self.arrived(at) {
                    self.release(false);
                    return;
                }
                let len = len + T.reel * self.tug(stick, at, len);
                self.rope = Rope::Stuck {
                    at,
                    len: len.clamp(T.short, T.range),
                    foe,
                    crack,
                    age: age.saturating_add(1),
                };
            }
            Rope::Yank { foe, age } => {
                let up = self.hero.at + vec2(BODY.x * 0.5, -16.);
                let f = &mut self.foes[foe];
                if !f.alive() {
                    self.rope = Rope::Idle;
                    return;
                }
                let k = 0.16 + age as f32 * 0.045;
                let to = up - f.mid();
                f.at += to * k.min(1.);
                f.v = Vec2::ZERO;
                f.mood = Mood::Pulled;
                if age >= 11 || to.length() < 14. {
                    f.mood = Mood::Held;
                    f.age = 0;
                    self.hero.holding = Some(foe);
                    self.rope = Rope::Idle;
                    self.events.push(Event::Grab(up));
                } else {
                    self.rope = Rope::Yank { foe, age: age + 1 };
                }
            }
            Rope::Back { tip } => {
                let d = from - tip;
                self.rope = if d.length() < T.shot {
                    Rope::Idle
                } else {
                    Rope::Back {
                        tip: tip + d.normalize() * T.shot,
                    }
                };
            }
        }
    }
    /// 땅에 선 채 앞으로 끌려가 걸린 자리에 닿았는가. 매달릴 높이가 아니니 줄을 놓고 달리던 대로 간다.
    /// 쥐고 있으면 땅에서 줄에 묶여 되끌려온다.
    fn arrived(&self, at: Vec2) -> bool {
        let d = at - self.hero.chest();
        self.hero.ground && at.y > self.hero.at.y && d.x.abs() < BODY.x * 0.5 + 12.
    }
    /// 걸린 자리에 아직 무엇이 있는가. 벽돌이 부서지면 줄도 풀린다.
    fn near_solid(&self, at: Vec2) -> bool {
        Map::cover(at - Vec2::splat(3.), Vec2::splat(6.)).any(|c| self.map.get(c).hookable())
    }
    fn bite(&mut self, at: Vec2, mark: Mark) {
        let from = self.hero.chest();
        let foe = match mark {
            Mark::Empty | Mark::Bell(_) => {
                self.events.push(Event::Miss(at));
                self.rope = Rope::Back { tip: at };
                return;
            }
            Mark::Crab(i) | Mark::Guard(i) if !self.foes[i].alive() => {
                self.rope = Rope::Back { tip: at };
                return;
            }
            Mark::Crab(i) => {
                self.refresh();
                self.hooks += 1;
                self.events.push(Event::Stick(at));
                self.foes[i].mood = Mood::Pulled;
                self.freeze = 2;
                self.rope = Rope::Yank { foe: i, age: 0 };
                return;
            }
            Mark::Guard(i) => Some(i),
            _ => None,
        };
        let d = at - from;
        let far = d.length().max(1.);
        self.refresh();
        self.hooks += 1;
        self.events.push(Event::Stick(at));
        self.hero.v += d / far * T.kick;
        self.hero.jumping = false;
        self.rope = Rope::Stuck {
            at,
            len: if self.stick.y > 0.5 {
                far
            } else {
                (far * T.slack).max(T.short)
            },
            foe,
            crack: mark == Mark::Crack,
            age: 0,
        };
    }
    fn release(&mut self, hop: bool) {
        if !self.hanging() {
            return;
        }
        self.rope = Rope::Idle;
        if hop {
            // 어느 때 놓아도 위로 차고 나간다. 올라가던 속도는 그대로 얹는다.
            let v = &mut self.hero.v;
            v.y = (v.y - 2.).min(-T.hop);
        }
        if self.hero.v.length() > T.run {
            self.flings += 1;
        }
        self.events.push(Event::Release(self.hero.chest()));
    }
    fn throw(&mut self, i: usize, aim: Aim) {
        let f = &mut self.foes[i];
        let d = aim.at - f.mid();
        let dir = d.normalize_or(vec2(self.hero.face, 0.));
        f.mood = Mood::Flung;
        f.age = 0;
        // 가는 동안 떨어질 만큼 미리 위로 던진다.
        f.v = dir * T.throw - vec2(0., foe::DROP * 0.5 * d.length() / T.throw);
        if dir.x.abs() > 0.2 {
            self.hero.face = dir.x.signum();
        }
        // 공중에서 던지면 몸이 반대로 밀린다.
        if !self.hero.ground {
            self.hero.v -= dir * 3.;
        }
        self.hero.thrown = 14;
        self.throws += 1;
        self.freeze = 2;
        self.events.push(Event::Throw(self.hero.chest()));
    }
    fn tension(&mut self) {
        let x = self.swing;
        let h = &mut self.hero;
        if let Rope::Stuck { at, len, .. } = self.rope {
            let d = at - h.chest();
            let far = d.length().max(1.);
            let n = d / far;
            let side = vec2(-n.y, n.x);
            // 옆으로 미는 힘은 줄에 직각으로만 준다. 줄이 늘어져 있으면 그대로 옆이다.
            let over = far - len;
            if over > 0. {
                h.v += n * T.pull * (over / 36.).min(1.);
                let out = h.v.dot(n);
                if out < 0. {
                    h.v -= n * out * 0.16;
                }
            }
            if x != 0. {
                let dir = if over > -8. && n.y < -0.25 {
                    side * (side.x * x).signum()
                } else {
                    vec2(x.signum(), 0.)
                };
                if h.v.dot(dir) < 13. {
                    h.v += dir * T.pump * x.abs();
                    self.lead.push += dir * T.pump * x.abs();
                }
            }
            if h.ground && h.v.y < -1. {
                h.ground = false;
            }
        }
        let speed = h.v.length();
        if speed > T.top {
            h.v *= 1. - (speed - T.top) / speed * 0.25;
        }
        h.v.y = h.v.y.min(T.fall);
    }
    /// 지금 검이 닿는 네모.
    #[cfg(test)]
    pub fn strike(&self) -> Option<(Vec2, Vec2)> {
        let h = &self.hero;
        let age = h.swing?;
        if !(h.windup()..h.windup() + T.active).contains(&age) {
            return None;
        }
        let mid = h.at + BODY * 0.5;
        Some(if h.ground {
            let size = if h.swing_dir.y == 0. {
                vec2(78., 74.)
            } else {
                vec2(74., 66.)
            };
            let mid = mid + h.swing_dir * vec2(48., 58.) - vec2(0., 4.) * h.swing_dir.x.abs();
            (mid - size * 0.5, size)
        } else {
            // 공중에서는 몸을 돌려 둘레를 모두 벤다.
            let size = vec2(148., 148.);
            let mid = mid + h.swing_dir * 10.;
            (mid - size * 0.5, size)
        })
    }
    /// 금 간 기둥 하나를 통째로 뜯는다. 받치는 것이 없어진 덩어리는 떨어진다.
    fn collapse(&mut self, from: Cell) {
        let near = [
            from,
            Cell(from.0 - 1, from.1),
            Cell(from.0 + 1, from.1),
            Cell(from.0, from.1 - 1),
            Cell(from.0, from.1 + 1),
        ];
        let Some(from) = near.into_iter().find(|&c| self.map.get(c) == Tile::Crack) else {
            return;
        };
        for c in self.map.group(from) {
            self.map.set(c, Tile::Air);
            self.events.push(Event::Crack(c.mid()));
        }
        self.freeze = self.freeze.max(3);
        for s in &mut self.slabs {
            if s.falling || s.landed {
                continue;
            }
            let held = s.cells.iter().any(|c| {
                [(0, -1), (-1, 0), (1, 0), (0, 1)].iter().any(|d| {
                    let t = self.map.get(Cell(c.0 + d.0, c.1 + d.1));
                    t != Tile::Air && t != Tile::Slab
                })
            });
            if !held {
                s.falling = true;
                for c in &s.cells {
                    self.map.set(*c, Tile::Air);
                }
            }
        }
    }
}
