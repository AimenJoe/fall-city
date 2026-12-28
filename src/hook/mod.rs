//! 문 없이 이어진 구간에서 갈고리로 노는 시험판. 기준과 까닭은 docs/decisions/0010.
//! 규칙만 있고 그리지 않는다. 그리기는 draw.rs, 소리는 sound.rs.
mod cel_map;
mod draw;
const CUT_STOP: u8 = 5;
const RUSH_STOP: u8 = 8;
mod foe;
mod map;
mod play;
mod sheet;
mod sound;
pub use play::Play;
#[cfg(test)]
mod pilot;
#[cfg(test)]
mod tests;
use crate::tuning::HOOK as T;
use foe::{Foe, Kind, Mood};
use macroquad::math::{vec2, Vec2};
use map::{Cell, Map, Tile, TILE};
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// 스틱. 오른쪽과 아래가 양수.
    pub stick: Vec2,
    pub hook: bool,
    pub hook_held: bool,
    pub jump: bool,
    pub jump_held: bool,
    pub attack: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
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
    pub swing_id: u32,
    pub swing_dir: Vec2,
    pub holding: Option<usize>,
    pub thrown: u8,
    coyote: u8,
    jump_aim: Vec2,
    hook_aim: Vec2,
    cut_aim: Vec2,
    jump_buffer: u8,
    attack_buffer: u8,
    hook_buffer: u8,
    hook_age: u16,
    hook_down: bool,
    jumping: bool,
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
            swing_id: 0,
            chain: 0,
            grace: 0,
            swing_dir: Vec2::X,
            holding: None,
            thrown: 0,
            coyote: 0,
            jump_aim: Vec2::ZERO,
            hook_aim: Vec2::ZERO,
            cut_aim: Vec2::ZERO,
            jump_buffer: 0,
            attack_buffer: 0,
            hook_buffer: 0,
            hook_age: 0,
            hook_down: false,
            jumping: false,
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
    pub was: Vec2,
    pub size: Vec2,
    pub v: f32,
    pub falling: bool,
    pub landed: bool,
    cells: Vec<Cell>,
    hit: bool,
}
#[derive(Clone, Debug)]
pub struct Bell {
    pub at: Vec2,
    pub rung: bool,
    /// 울린 뒤 흔들리는 시간.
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
    pub clock: u32,
    pub done: Option<u32>,
    pub freeze: u8,
    pub stick: Vec2,
    /// 해 본 것. 안내를 거두는 데 쓴다.
    pub hooks: u32,
    pub flings: u32,
    pub throws: u32,
    home: Vec2,
    moved: bool,
}
/// 적에게 끌리는 각도. 스틱을 정확히 겨누면 그 자리가 먼저다.
const NEAR: f32 = 0.26;
/// 60 Hz, excluding freezes.
pub const BREAK_FREE: u16 = 108;
impl Stage {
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
                    was: at,
                    size: vec2((x1 - x + 1) as f32, (y1 - y + 1) as f32) * TILE,
                    v: 0.,
                    falling: false,
                    landed: false,
                    cells,
                    hit: false,
                });
            }
        }
        let bells = map.bells.iter().map(|&at| Bell {
            at,
            rung: false,
            sway: 0,
        });
        Self {
            hero: Hero::new(map.start),
            home: map.start,
            rope: Rope::Idle,
            foes,
            slabs,
            bells: bells.collect(),
            events: vec![],
            ticks: 0,
            clock: 0,
            done: None,
            freeze: 0,
            stick: Vec2::ZERO,
            hooks: 0,
            flings: 0,
            throws: 0,
            moved: false,
            map,
        }
    }
    pub fn rung(&self) -> usize {
        self.bells.iter().filter(|b| b.rung).count()
    }
    pub fn hanging(&self) -> bool {
        matches!(self.rope, Rope::Stuck { .. })
    }
    /// 스틱이 가리키는 쪽. 스틱을 놓았거나, 땅에서 옆으로 밀면 앞 위 대각선이다.
    /// 둘째 값은 정확히 겨눈 것이 아니라는 뜻이라, 앞의 적을 더 너그럽게 잡는다.
    fn heading(&self) -> (Vec2, bool) {
        let s = self.stick;
        let n = s.length();
        let front = |x: f32| (vec2(x * 0.72, -0.69), true);
        if n < 0.35 {
            return front(self.hero.face);
        }
        // 땅에서는 옆으로 달리며 누르는 일이 많고 발밑을 겨눌 일은 없어서, 엄지가 조금 처지거나 들려도 봐준다.
        // 공중에서는 옆도 아래도 겨눈 그대로 나간다.
        let tilt = (s.y / s.x.abs().max(1e-4)).atan().to_degrees();
        if self.hero.ground && (-T.flat_up..=T.flat_down).contains(&tilt) {
            front(s.x.signum())
        } else {
            (s / n, false)
        }
    }
    /// 지금 누르면 어디에 걸리는가. 화면의 표시와 실제 갈고리가 같은 답을 쓴다.
    pub fn aim(&self) -> Aim {
        let from = self.hero.chest();
        let (dir, loose) = self.heading();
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
        let flat = if loose { vec2(dir.x.signum(), 0.) } else { dir };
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
            if guard && loose {
                continue;
            }
            let reach = if loose && hold.is_none() {
                330.
            } else {
                T.range
            };
            offer(f.mid(), mark, flat, cone, reach);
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
                    return Aim { at, mark };
                }
            }
        }
        Aim {
            at: from + dir * T.range * 0.8,
            mark: Mark::Empty,
        }
    }
    pub fn step(&mut self, input: Input) {
        let h = &mut self.hero;
        // 멈춘 동안에도 누름은 받아 둔다.
        let arm = |on: bool, left: &mut u8, busy: bool| {
            if on {
                *left = T.buffer
            } else if !busy {
                *left = left.saturating_sub(1)
            }
        };
        let busy = self.freeze > 0;
        // Keep a flick with its own button. A live direction wins on execution.
        if input.jump {
            h.jump_aim = input.stick;
        }
        if input.hook {
            h.hook_aim = input.stick;
        }
        if input.attack {
            h.cut_aim = input.stick;
        }
        arm(input.jump, &mut h.jump_buffer, busy);
        arm(input.attack, &mut h.attack_buffer, busy);
        if input.attack && h.linkable() && h.swing.is_some() {
            h.attack_buffer = 12;
        }
        arm(input.hook, &mut h.hook_buffer, busy);
        // Filter small directional tremors, never delay a fresh flick or release.
        let old = self.stick;
        let raw = input.stick;
        self.stick =
            if old.length() >= 0.35 && raw.length() >= 0.35 && old.angle_between(raw).abs() < 0.2 {
                old.lerp(raw, 0.42).normalize_or_zero() * raw.length()
            } else {
                raw
            };
        // On the last frozen tick alpha resumes. Never interpolate back
        // to the position just before contact.
        self.hero.was = self.hero.at;
        for f in &mut self.foes {
            f.was = f.at;
        }
        for s in &mut self.slabs {
            s.was = s.at;
        }
        if self.freeze > 0 {
            self.freeze -= 1;
            return;
        }
        self.ticks += 1;
        for b in &mut self.bells {
            b.sway = b.sway.saturating_sub(1);
        }
        self.moved |= input.stick != Vec2::ZERO || input.hook || input.jump || input.attack;
        if self.moved && self.done.is_none() {
            self.clock += 1;
        }
        if self.hero.down > 0 {
            self.hero.down -= 1;
            if self.hero.down == 0 {
                let (face, id) = (self.hero.face, self.hero.swing_id);
                self.hero = Hero::new(self.home);
                self.hero.face = face;
                self.hero.swing_id = id;
                self.hero.hurt = 60;
                self.events.push(Event::Wake(self.hero.chest()));
            }
        } else {
            let neutral = input.stick.length() <= 0.2;
            let live = self.stick;
            if neutral && self.hero.hook_buffer > 0 {
                self.stick = self.hero.hook_aim;
            }
            self.hooks_tick(input);
            self.stick = live;
            let mut motion = input;
            if neutral
                && self.hero.jump_buffer > 0
                && (self.hero.ground || self.hero.coyote > 1 || self.hanging())
            {
                motion.stick = self.hero.jump_aim;
            }
            self.hero_tick(motion);
            let cut = if neutral && self.hero.attack_buffer > 0 {
                self.hero.cut_aim
            } else {
                input.stick
            };
            self.blade(cut);
            self.escape_tick();
            self.touch_bells();
        }
        self.foes_tick();
        self.slabs_tick();
    }
    fn escape_tick(&mut self) {
        let Some(i) = self.hero.holding else {
            return;
        };
        if self.foes[i].age < BREAK_FREE {
            return;
        }
        self.hero.holding = None;
        let f = &mut self.foes[i];
        let size = f.size();
        let base = self.hero.at + (BODY - size) * 0.5;
        let side = -self.hero.face;
        let sites = [
            f.at,
            base,
            base + vec2(side * 12., 0.),
            base - vec2(side * 12., 0.),
        ];
        if let Some(at) = sites.into_iter().find(|p| self.map.free(*p, size)) {
            f.at = at;
            f.v = vec2(side * 8., -5.);
            f.mood = Mood::Rest;
            f.age = 0;
            f.ground = false;

            self.events.push(Event::Release(f.mid()));
        } else {
            // A narrow shaft must not lock an enemy inside the wall.
            let hp = f.hp;
            f.reset();
            f.hp = hp;
        }
    }
    fn hooks_tick(&mut self, input: Input) {
        let from = self.hero.chest();
        // 오래 누르고 있었다면 떼는 순간 놓는다. 톡 치면 매달린 채 남는다.
        let let_go = self.hero.hook_down && !input.hook_held && self.hero.hook_age >= T.hold;
        self.hero.hook_age = if input.hook {
            0
        } else {
            self.hero.hook_age.saturating_add(1)
        };
        self.hero.hook_down = input.hook_held;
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
                if gone || let_go {
                    self.release(false);
                    return;
                }
                if crack && age >= T.strain as u16 {
                    self.release(false);
                    self.collapse(Cell::at(at));
                    return;
                }
                let mut len = len;
                if input.stick.y < -0.5 {
                    len -= T.reel;
                } else if input.stick.y > 0.5 {
                    len += T.reel;
                }
                self.rope = Rope::Stuck {
                    at,
                    len: len.clamp(T.short, T.range),
                    foe,
                    crack,
                    age: age + 1,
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
    fn hero_tick(&mut self, input: Input) {
        let hanging = self.hanging();
        let wind = self.map.wind;
        let plank = self.on_plank();
        let h = &mut self.hero;
        h.hurt = h.hurt.saturating_sub(1);
        h.thrown = h.thrown.saturating_sub(1);
        h.drop = h.drop.saturating_sub(1);
        h.coyote = if h.ground {
            T.coyote
        } else {
            h.coyote.saturating_sub(1)
        };
        let x = if input.stick.x.abs() > 0.2 {
            input.stick.x.clamp(-1., 1.)
        } else {
            0.
        };
        // Rejecting an impossible midair jump must not erase an air slash.
        if h.jump_buffer > 0
            && (hanging || h.coyote > 0 || (h.ground && input.stick.y > 0.6 && plank))
        {
            h.cancel_cut();
        }
        if x != 0. && h.swing.is_none() {
            h.face = x.signum();
        }
        // 점프는 줄부터 놓는다. 땅에 서 있었다면 이어서 보통 점프가 된다.
        let hop = h.jump_buffer > 0 && hanging;
        if hop && !h.ground {
            h.jump_buffer = 0;
        } else if h.jump_buffer > 0 {
            if h.ground && input.stick.y > 0.6 && plank {
                h.jump_buffer = 0;
                h.drop = 12;
                h.ground = false;
            } else if h.coyote > 0 {
                h.jump_buffer = 0;
                h.coyote = 0;
                h.v.y = -T.jump;
                h.jumping = true;
                h.ground = false;
                self.events
                    .push(Event::Jump(h.at + vec2(BODY.x * 0.5, BODY.y)));
            }
        }
        if hop {
            self.release(true);
        }
        let hanging = self.hanging();
        let h = &mut self.hero;
        if h.jumping && !input.jump_held && h.v.y < -T.jump * T.jump_cut {
            h.v.y = -T.jump * T.jump_cut;
        }
        // 좌우
        if h.ground && !hanging {
            // Plant the foot for the cut. Never brake a launch, jump or grapple.
            let plant =
                h.swing.is_some_and(|age| age <= h.windup()) && h.v.length() <= T.run + 0.01;
            let want = x * T.run * if plant { 0.68 } else { 1. };
            let rate = if plant {
                T.run / 3.
            } else if x == 0. || h.v.x.abs() > T.run {
                T.run_brake
            } else {
                T.run_accel
            };
            h.v.x += (want - h.v.x).clamp(-rate, rate);
        } else if !hanging && x != 0. {
            // 스틱은 미는 힘만 더한다. 같은 쪽으로 더 빠르면 그대로 둔다.
            let along = h.v.x * x.signum();
            if along < T.air * x.abs() {
                h.v.x += x.signum() * T.air_accel.min(T.air * x.abs() - along);
            }
        }
        h.v.y += if h.v.y < 0. {
            T.gravity_up
        } else {
            T.gravity_down
        };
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
        if let Some((l, r, top)) = wind {
            let c = h.chest();
            if c.x > l && c.x < r && c.y > top - 150. {
                h.v.y = (h.v.y - 2.4).max(-16.5);
            }
        }
        self.move_hero();
        // 바람을 놓쳐 아래로 빠지면 쉬던 자리로 돌아간다.
        if self.hero.at.y > self.map.size().y + 200. {
            self.fallen();
        }
        if let Some(i) = self.hero.holding {
            let h = &self.hero;
            let f = &mut self.foes[i];
            let size = f.size();
            f.at = vec2(h.at.x + (BODY.x - size.x) * 0.5, h.at.y - size.y - 6.);
            f.v = h.v;
            f.mood = Mood::Held;
        }
    }
    fn on_plank(&self) -> bool {
        let foot = self.hero.at + vec2(0., BODY.y);
        let mut all = Map::cover(foot, vec2(BODY.x, 1.));
        !all.any(|c| self.map.get(c).blocks())
    }
    fn move_hero(&mut self) {
        let was_ground = self.hero.ground;
        let v = self.hero.v;
        let planks = self.hero.drop == 0;
        let mut at = self.hero.at;
        let (hx, hy, ground) = self.map.slide(&mut at, BODY, v, planks);
        // 모서리에 살짝 걸린 것은 비켜 준다. 줄을 탈 때 흐름이 끊기지 않는다.
        if hx && !hy {
            for up in [6., 12., 18., 24.] {
                let mut p = self.hero.at - vec2(0., up);
                if self.map.free(p, BODY)
                    && self.map.free(p + vec2(v.x.signum() * 6., 0.), BODY)
                    && (v.y >= 0. || self.hanging())
                {
                    self.map.slide(&mut p, BODY, vec2(v.x, 0.), planks);
                    self.hero.at = p;
                    self.hero.v.y = v.y.min(0.);
                    self.hero.ground = false;
                    return;
                }
            }
        }
        if hy && v.y < -2. {
            for dx in [6., -6., 12., -12., 18., -18.] {
                let mut p = self.hero.at + vec2(dx, 0.);
                if self.map.free(p, BODY) && self.map.free(p - vec2(0., 8.), BODY) {
                    self.map.slide(&mut p, BODY, vec2(0., v.y), planks);
                    self.hero.at = p;
                    self.hero.ground = false;
                    return;
                }
            }
        }
        let hanging = self.hanging();
        let h = &mut self.hero;
        h.at = at;
        h.ground = ground;
        let mid = h.at + BODY * 0.5;
        if hx {
            if v.x.abs() > 9. {
                self.events
                    .push(Event::Bump(mid + vec2(v.x.signum() * BODY.x * 0.5, 0.)));
            }
            // 매달렸을 때는 벽을 차고 튄다.
            h.v.x = if v.x.abs() > 5. && !ground {
                -v.x * 0.3
            } else {
                0.
            };
        }
        if hy {
            if ground {
                if !was_ground && v.y > 4. {
                    self.events
                        .push(Event::Land(mid + vec2(0., BODY.y * 0.5), v.y));
                }
                h.jumping = false;
                h.v.y = 0.;
            } else {
                if v.y < -9. {
                    self.events.push(Event::Bump(mid - vec2(0., BODY.y * 0.5)));
                }
                h.v.y = if hanging { -v.y * 0.15 } else { 0. };
            }
        }
    }
    fn fallen(&mut self) {
        self.hero.hp = 0;
        self.rope = Rope::Idle;
        self.drop_held();
        self.hero.down = 50;
    }
    fn drop_held(&mut self) {
        if let Some(i) = self.hero.holding.take() {
            self.foes[i].mood = Mood::Stunned;
            self.foes[i].age = 0;
        }
        if let Rope::Yank { foe, .. } = self.rope {
            self.foes[foe].mood = Mood::Stunned;
            self.foes[foe].age = 0;
            self.rope = Rope::Idle;
        }
    }
    fn hurt(&mut self, from: Vec2) {
        let h = &mut self.hero;
        if h.hurt > 0 || h.down > 0 {
            return;
        }
        h.hp = h.hp.saturating_sub(1);
        h.hurt = 80;
        h.cancel_cut();
        h.attack_buffer = 0;
        h.jumping = false;
        h.v = vec2(if h.chest().x < from.x { -7. } else { 7. }, -7.);
        h.ground = false;
        let at = h.chest();
        self.events.push(Event::Hurt(at));
        self.freeze = 5;
        self.rope = match self.rope {
            Rope::Yank { .. } => self.rope,
            _ => Rope::Idle,
        };
        self.drop_held();
        if self.hero.hp == 0 {
            self.hero.down = 60;
        }
    }
    /// 지금 검이 닿는 네모.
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
    fn blade(&mut self, stick: Vec2) {
        let h = &mut self.hero;
        let grounded = h.ground && h.holding.is_none() && matches!(self.rope, Rope::Idle);
        let vertical = stick.y.abs() > 0.6 && stick.y.abs() > stick.x.abs();
        if !grounded {
            h.grace = 0;
        }
        let mut link = grounded && !vertical && h.linkable() && h.grace > 0;
        if let Some(age) = h.swing {
            let next = age + 1;
            if next >= h.duration() {
                h.swing = None;
                if grounded && h.linkable() {
                    h.grace = 6;
                    link = !vertical;
                }
            } else if h.attack_buffer > 0
                && grounded
                && !vertical
                && h.linkable()
                && next >= h.windup() + T.active + 2
            {
                h.swing = None;
                link = true;
            } else {
                h.swing = Some(next);
            }
        } else {
            h.grace = h.grace.saturating_sub(1);
        }
        if h.attack_buffer > 0 && h.swing.is_none() {
            h.attack_buffer = 0;
            h.chain = if link {
                h.chain + 1
            } else if grounded && !vertical {
                1
            } else {
                0
            };
            h.grace = 0;
            if let Some(i) = h.holding.take() {
                let aim = {
                    self.hero.holding = Some(i);
                    let a = self.aim();
                    self.hero.holding = None;
                    a
                };
                self.throw(i, aim);
                return;
            }
            if !vertical && stick.x.abs() > 0.2 && grounded {
                h.face = stick.x.signum();
            }
            h.swing = Some(0);
            h.swing_id += 1;
            h.swing_dir = if vertical {
                vec2(0., stick.y.signum())
            } else {
                vec2(h.face, 0.)
            };
            self.events.push(Event::Slash);
        }
        let Some((at, size)) = self.strike() else {
            return;
        };
        let rush = self.hero.v.length() > T.rush;
        let id = self.hero.swing_id;
        let mid = self.hero.at + BODY * 0.5;
        // 벽돌은 겨눈 쪽만 판다. 빠르게 날면 지나는 쪽을 뚫는다.
        let dir = if rush {
            self.hero.v.normalize()
        } else {
            self.hero.swing_dir
        };
        let dig = if dir.y.abs() > dir.x.abs() {
            vec2(BODY.x + 14., 56.)
        } else {
            vec2(56., BODY.y + 6.)
        };
        let reach = if rush { 40. } else { 34. };
        self.dig(mid + dir * reach - dig * 0.5, dig, 9.);
        let overlap = |p: Vec2, s: Vec2| {
            at.x < p.x + s.x && at.x + size.x > p.x && at.y < p.y + s.y && at.y + size.y > p.y
        };
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            if !f.solid() || f.last_hit == id || !overlap(f.at, f.size()) {
                continue;
            }
            let p = f.mid();
            let from_front = (mid.x - p.x) * f.face > 0.;
            let block = f.kind == Kind::Guard && from_front && f.mood != Mood::Stunned;
            self.foes[i].last_hit = id;
            if block {
                // 앞치마 갑옷. 검은 튕기고 곧바로 되받아친다.
                self.events.push(Event::Clang((p + mid) * 0.5));
                self.freeze = self.freeze.max(4);
                self.hero.v.x = (mid.x - p.x).signum() * 8.;
                self.foes[i].provoke();
                continue;
            }
            let finish = self.hero.chain == 3 && self.hero.ground;
            let hard = rush || finish;
            let hit = if hard { 2 } else { 1 };
            self.freeze = self.freeze.max(if finish {
                10
            } else if rush {
                RUSH_STOP
            } else if self.hero.chain == 2 {
                6
            } else {
                CUT_STOP
            });
            self.events.push(Event::Hit(p, hard));
            // Catch the light enemy before it launches. An active charge
            // and the guard's armored tell remain dangerous.
            if self.hero.linkable() && self.hero.ground && !hard {
                self.foes[i].interrupt_windup();
            }
            let push = (p.x - mid.x).signum()
                * if hard {
                    7.
                } else if self.hero.linkable() && self.hero.ground {
                    1.4
                } else {
                    3.5
                };
            if self.foes[i].wound(hit, push) {
                self.burst(i);
            }
        }
        for c in Map::cover(at, size) {
            if self.map.get(c) == Tile::Crack {
                self.collapse(c);
                break;
            }
        }
    }
    fn touch_bells(&mut self) {
        let c = self.hero.at + BODY * 0.5;
        let fast = self.hero.v.length() > 2.;
        let blade = self.strike();
        for i in 0..self.bells.len() {
            let p = self.bells[i].at;
            let near = (p - c).abs();
            let cut = blade.is_some_and(|(at, size)| {
                let q = p.clamp(at, at + size);
                (q - p).length() < 26.
            });
            if cut || fast && near.x < 48. && near.y < 56. {
                self.ring(i);
            }
        }
    }
    fn ring(&mut self, i: usize) {
        let b = &mut self.bells[i];
        if b.sway > 0 && b.rung {
            return;
        }
        b.sway = 120;
        self.events.push(Event::Bell(b.at));
        if b.rung {
            return;
        }
        b.rung = true;
        self.freeze = self.freeze.max(6);
        self.hero.hp = HP;
        if self.rung() == self.bells.len() {
            self.done = Some(self.clock);
            self.events.push(Event::Win);
        }
    }
    /// 네모에 `edge`보다 깊이 걸친 벽돌을 부순다.
    fn dig(&mut self, at: Vec2, size: Vec2, edge: f32) -> bool {
        let e = Vec2::splat(edge);
        let mut any = false;
        for c in Map::cover(at + e, size - e * 2.) {
            if self.map.get(c) == Tile::Brick {
                self.map.set(c, Tile::Air);
                self.events.push(Event::Brick(c.mid()));
                any = true;
            }
        }
        any
    }
    fn blast(&mut self, at: Vec2, r: f32) {
        for c in Map::cover(at - Vec2::splat(r), Vec2::splat(r * 2.)) {
            if (c.mid() - at).length() > r {
                continue;
            }
            match self.map.get(c) {
                Tile::Brick => {
                    self.map.set(c, Tile::Air);
                    self.events.push(Event::Brick(c.mid()));
                }
                Tile::Crack => self.collapse(c),
                _ => {}
            }
        }
        for i in 0..self.bells.len() {
            if (self.bells[i].at - at).length() < r + 20. {
                self.ring(i);
            }
        }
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
    fn slabs_tick(&mut self) {
        for k in 0..self.slabs.len() {
            if !self.slabs[k].falling {
                continue;
            }
            let (at, size) = (self.slabs[k].at, self.slabs[k].size);
            let v = (self.slabs[k].v + 0.75).min(18.);
            self.slabs[k].v = v;
            let next = at + vec2(0., v);
            let inside = |p: Vec2, s: Vec2| {
                p.x < next.x + size.x
                    && p.x + s.x > next.x
                    && p.y < next.y + size.y
                    && p.y + s.y > at.y
            };
            for i in 0..self.foes.len() {
                if self.foes[i].solid() && inside(self.foes[i].at, self.foes[i].size()) {
                    self.freeze = self.freeze.max(4);
                    self.burst(i);
                }
            }
            for i in 0..self.bells.len() {
                if inside(self.bells[i].at - Vec2::splat(20.), Vec2::splat(40.)) {
                    self.ring(i);
                }
            }
            if self.hero.down == 0 && !self.slabs[k].hit && inside(self.hero.at, BODY) {
                self.slabs[k].hit = true;
                self.hurt(next + size * 0.5);
            }
            // 벽돌은 뚫고, 돌에 닿으면 멈춰 파이는 돌무더기가 된다.
            let (mut stone, mut brick) = (false, vec![]);
            for c in Map::cover(vec2(next.x, at.y), size + vec2(0., v)) {
                match self.map.get(c) {
                    Tile::Brick => brick.push(c),
                    Tile::Stone | Tile::Slab => stone = true,
                    _ => {}
                }
            }
            if !brick.is_empty() {
                for c in brick {
                    self.map.set(c, Tile::Air);
                    self.events.push(Event::Brick(c.mid()));
                }
                self.slabs[k].v *= 0.86;
                self.events.push(Event::Crash(next + size * 0.5, 0.4));
            }
            if next.y > self.map.size().y + 300. {
                self.slabs[k].falling = false;
                self.slabs[k].landed = true;
                continue;
            }
            if !stone {
                self.slabs[k].at = next;
                continue;
            }
            let row = (at.y / TILE).round();
            let y = [row + 1., row, row - 1.]
                .into_iter()
                .find(|y| {
                    Map::cover(vec2(at.x, y * TILE), size)
                        .all(|c| !matches!(self.map.get(c), Tile::Stone | Tile::Slab))
                })
                .unwrap_or(row);
            let rest = vec2(at.x, y * TILE);
            self.slabs[k].at = rest;
            self.slabs[k].falling = false;
            self.slabs[k].landed = true;
            for c in Map::cover(rest, size) {
                if self.map.get(c) == Tile::Air {
                    self.map.set(c, Tile::Brick);
                }
            }
            self.events
                .push(Event::Crash(rest + size * vec2(0.5, 1.), 1.));
            for i in 0..self.foes.len() {
                let p = self.foes[i].at;
                if self.foes[i].solid() && !self.map.free(p, self.foes[i].size()) {
                    self.burst(i);
                }
            }
            self.unstick();
        }
    }
    /// 돌무더기에 묻히면 가장 가까운 빈자리로 꺼낸다.
    fn unstick(&mut self) {
        if self.map.free(self.hero.at, BODY) {
            return;
        }
        for r in 1..60 {
            for (x, y) in [
                (0., -1.),
                (1., 0.),
                (-1., 0.),
                (1., -1.),
                (-1., -1.),
                (0., 1.),
            ] {
                let p = self.hero.at + vec2(x, y) * r as f32 * 8.;
                if self.map.free(p, BODY) {
                    self.hero.at = p;
                    self.hero.was = p;
                    return;
                }
            }
        }
    }
    /// 적이 부서진다. 던진 적이면 둘레의 벽돌도 함께 터진다.
    fn burst(&mut self, i: usize) {
        let f = &mut self.foes[i];
        let (p, big) = (f.mid(), f.kind == Kind::Guard);
        let flung = f.mood == Mood::Flung;
        f.die();
        if self.hero.holding == Some(i) {
            self.hero.holding = None;
        }
        self.events.push(Event::Burst(p, big));
        if flung {
            self.blast(p, 78.);
        }
    }
}
