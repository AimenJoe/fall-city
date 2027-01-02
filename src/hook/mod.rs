//! 탐험의 갈고리 규칙. 예전 시험 지형은 물리 회귀 시험에서만 불러온다.
//! 규칙만 있고 그리지 않는다. 그리기는 draw/, 소리는 sound.rs.
mod cel_map;
mod city;
pub mod crumble;
mod debris;
mod draw;
#[cfg(feature = "concourse")]
pub(crate) use draw::concourse;
pub(crate) use draw::{air, cloud, Imprint, Show};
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
mod shot;
mod sound;
pub use draw::LINE;
pub use play::Play;
pub(crate) use sound::{wav, Noise};
#[cfg(test)]
mod city_tests;
#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod open_tests;
#[cfg(test)]
mod pilot;
#[cfg(test)]
mod roam_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wing_tests;
use crate::tuning::{AIR_POP, HOOK as T};
use focus::Focus;
use foe::{Foe, Kind, Mood};
use macroquad::math::{vec2, Vec2};
pub use map::{Cell, Map, Tile, TILE};
use shot::Shot;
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
    /// 줄을 탄 공격이 닿은 자리와, 딱 맞췄는가.
    Feat(Vec2, crate::tow::Trick, bool),
    Grab(Vec2),
    Throw(Vec2),
    Hurt(Vec2),
    Tell(Vec2),
    /// 지금 쳐내라는 별이 번쩍였다.
    Glint(Vec2),
    /// 쳐내지 못하는 공격을 준비하며 테가 뛰었다.
    Dread(Vec2),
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
    /// 거기까지 날아가는 길과 걸리는 틱.
    pub shot: Shot,
    pub time: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rope {
    Idle,
    /// 날아가는 갈고리.
    Fly {
        tip: Vec2,
        aim: Aim,
        age: u8,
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
    /// 공중에서 보일 타. 0은 혼자 도는 베기, 1은 가로, 2는 올려, 3은 날려 베기다. 띄운 적을
    /// 몇 번째로 베는가를 따르고, 땅에서 베다 뜨면 윗몸이 같은 타로 잇는다. 그림에만 쓴다.
    pub flurry: u8,
    /// 위의 타를 셈한 베기.
    attack: u64,
    // Ground chain. A single buffered edge can advance exactly one cut.
    chain: u8,
    grace: u8,
    #[cfg(test)]
    pub swing_id: u32,
    pub swing_dir: Vec2,
    pub holding: Option<usize>,
    pub thrown: u8,
    /// 줄을 탄 공격의 몸짓.
    pub feat: Option<crate::tow::Feat>,
    /// 꿰뚫으며 적의 몸을 지나는 중인가. 그림에만 쓴다.
    pub through: bool,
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
            flurry: 0,
            attack: 0,
            #[cfg(test)]
            swing_id: 0,
            chain: 0,
            grace: 0,
            swing_dir: Vec2::X,
            holding: None,
            thrown: 0,
            feat: None,
            through: false,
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
    /// 공중제비로 베다 머리가 아래인 채 내려앉으면, 바로 설 때까지 마저 도는 그림을 쓴다.
    fn rolls(&self) -> bool {
        let front = self.swing_dir.y == 0. && self.chain == 0;
        let over = self.swing.is_some_and(|age| (4..9).contains(&age));
        self.ground && front && over && matches!(self.flurry, 0 | 3)
    }
    /// 베는 몸을 공중의 칸으로 그리는가.
    fn aloft(&self) -> bool {
        !self.ground || self.rolls()
    }
    /// 땅에서 앞을 벨 때 그릴 타. 공중에서 베다 내려앉으면 그 타와 윗몸이 같은 타로 잇는다.
    fn tier(&self) -> u8 {
        match (self.chain, self.flurry) {
            (0, 2) => 2,
            (n, _) => n.max(1),
        }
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
    /// 도시에서만 있다. 떠 있는 돌이 어디까지 금이 갔는가.
    pub ruin: Option<crumble::Ruin>,
    /// 방에 떠 있는 발판. 칸에 맞지 않아 지형과 따로 둔다.
    pub ledge: Option<crate::collision::Aabb>,
    pub events: Vec<Event>,
    pub ticks: u64,
    /// 첫 움직임부터 세 종을 울릴 때까지.
    #[cfg(test)]
    pub clock: u32,
    #[cfg(test)]
    pub done: Option<u32>,
    weapon: crate::combat::Weapon,
    pub freeze: u8,
    /// 끌려오는 적을 손으로 잡지 않고 검 앞으로 맞는가.
    pub meet: bool,
    pub stick: Vec2,
    /// 매달려 옆으로 미는 힘.
    swing: f32,
    lead: focus::Lead,
    pub focus: Focus,
    /// 해 본 것. 안내를 거두는 데 쓴다.
    pub hooks: u32,
    /// 점프로 줄을 놓은 수.
    pub drops: u32,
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
            ruin: None,
            ledge: None,
            events: vec![],
            ticks: 0,
            #[cfg(test)]
            clock: 0,
            #[cfg(test)]
            done: None,
            weapon: Default::default(),
            freeze: 0,
            meet: false,
            stick: Vec2::ZERO,
            swing: 0.,
            lead: Default::default(),
            focus: Focus::default(),
            hooks: 0,
            drops: 0,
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
    /// 빈손으로 끝난 줄이 돌아오는 중인가.
    pub fn missed(&self) -> bool {
        matches!(self.rope, Rope::Back { .. })
    }
    /// 줄이 걸린 자리.
    pub fn anchor(&self) -> Option<Vec2> {
        match self.rope {
            Rope::Stuck { at, .. } => Some(at),
            _ => None,
        }
    }
    pub fn hanging(&self) -> bool {
        matches!(self.rope, Rope::Stuck { .. })
    }
    /// 스틱이 가리키는 쪽. 스틱을 놓거나 땅에서 옆으로 밀면 손 높이에서 수평이다. 톡 치든 누르고 있든 같다.
    /// 둘째 값은 앞으로 수평하게 쏜다는 뜻이다. 걸 데를 찾아 기울이지 않고, 길 가까이의 적은 너그럽게 잡는다.
    fn heading(&self) -> (Vec2, bool) {
        let s = self.stick;
        if s.length() < 0.35 {
            (vec2(self.hero.face, 0.), true)
        } else if self.sideways() {
            // 엄지가 조금 처지거나 들려도 앞이다.
            (vec2(s.x.signum(), 0.), true)
        } else {
            (s.normalize(), false)
        }
    }
    /// 땅에서 스틱을 옆으로 밀고 있는가. 달리며 누르는 일이 많고 발밑을 겨눌 일은 없어서, 엄지가 조금 처지거나 들려도 봐준다.
    /// 공중에서는 옆도 아래도 겨눈 그대로 나간다.
    fn sideways(&self) -> bool {
        let s = self.stick;
        let tilt = (s.y / s.x.abs().max(1e-4)).atan().to_degrees();
        let more = self.leeway();
        self.hero.ground
            && s.length() >= 0.35
            && (-T.flat_up - more..=T.flat_down + more).contains(&tilt)
    }
    pub fn aim(&self) -> Aim {
        self.aim_at(self.hero.chest())
    }
    /// 가슴이 `from`에 있다면 어디에 걸리는가. 그릴 때 틱 사이의 자리에서 다시 물을 수 있다.
    fn aim_at(&self, from: Vec2) -> Aim {
        let (dir, wide) = self.heading();
        // 몸에 닿은 벽에 막혔는가. 위로 쏜 것이 되떨어져 발밑에 닿은 것은 막힌 것이 아니다.
        let blocked = |a: &Aim| {
            a.mark == Mark::Empty
                && (a.at - from).length() < T.climb
                && a.time * T.shot < T.climb * 1.5
        };
        if self.hero.holding.is_some() {
            return self.throw_at(from, dir, wide);
        }
        if wide {
            // 앞으로 쏠 때는 걸 데를 찾아 줄을 기울이지 않는다. 바닥에는 떨어져 닿을 때만 걸린다.
            // 벽에 붙어 스틱을 그쪽으로 밀고 있을 때만 벽 위를 찾는다. 그러지 않으면 밀고 가는 손이 벽에서 막힌다.
            let ahead = self.fly(Shot::ahead(from, dir));
            if self.stick.length() < 0.35 || !blocked(&ahead) {
                return ahead;
            }
        }
        let direct = self.fly(Shot::new(from, dir));
        if matches!(direct.mark, Mark::Crab(_) | Mark::Guard(_)) {
            return direct;
        }
        // 조금 빗나가게 겨눈 적은 길을 굽혀 맞힌다. 그 길에 다른 것이 먼저 닿으면 잡지 않는다.
        let mut best: Option<(f32, Aim)> = None;
        for (i, f) in self
            .foes
            .iter()
            .enumerate()
            .filter(|(_, f)| f.alive() && f.mood != Mood::Flung)
        {
            let d = f.mid() - from;
            let (far, mut angle) = (d.length(), dir.angle_between(d).abs());
            // 앞 화면에서 잡고 있던 적은 조금 더 벗어나야 놓는다. 끝에서 벽과 번갈아 잡히지 않게 한다.
            let mark = match f.kind {
                Kind::Crab => Mark::Crab(i),
                Kind::Guard => Mark::Guard(i),
            };
            if self.holds(mark) {
                angle = (angle - T.clutch).max(0.);
            }
            if !(1. ..=T.range).contains(&far) || angle >= NEAR {
                continue;
            }
            let score = angle * 300. + far * 0.35;
            if best.is_some_and(|b| score >= b.0) {
                continue;
            }
            let Some(aim) = Shot::toward(from, f.mid()).map(|shot| self.fly(shot)) else {
                continue;
            };
            if matches!(aim.mark, Mark::Crab(_) | Mark::Guard(_)) && aim.at == f.mid() {
                best = Some((score, aim));
            }
        }
        if let Some((_, aim)) = best {
            return aim;
        }
        // 겨눈 쪽부터 조금씩 벌려 가며 걸릴 데를 찾는다. 정확히 겨눈 자리에 걸리면 늘 그 자리다.
        // 금 간 기둥은 가늘어서, 거의 맞게 겨누면 옆의 돌보다 먼저 잡는다.
        let toward = |a: f32| self.fly(Shot::new(from, Vec2::from_angle(a).rotate(dir)));
        for k in 0..=3 {
            for side in [-1., 1.] {
                let aim = toward(k as f32 * 0.06 * side);
                if aim.mark == Mark::Crack {
                    return aim;
                }
            }
        }
        // 몸에 닿은 벽을 겨누면 걸려도 제자리다. 그때는 위로 더 벌려, 벽 저 위나 벽 너머를 찾는다.
        let blocked = blocked(&direct);
        for k in 0..=if blocked { 36 } else { 13 } {
            for side in [-1., 1.] {
                let a = k as f32 * 0.07 * side * dir.x.signum();
                // 막혔을 때만 위로 더 벌리되, 등 뒤까지는 돌리지 않는다.
                let x = Vec2::from_angle(a).rotate(dir).x * dir.x.signum();
                if k > 13 && (side > 0. || x < -0.35) {
                    continue;
                }
                let aim = toward(a);
                // 높이 던진 것이 떨어져 엉뚱한 쪽의 바닥에 걸리는 길은 고르지 않는다.
                let astray = dir.dot((aim.at - from).normalize_or_zero()) < 0.5;
                if aim.mark == Mark::Empty || !blocked && k > 0 && astray {
                    continue;
                }
                // 바로 가리킨 곳이 아니라 옆에서 찾은 자리면, 앞 화면에서 고른 자리를 먼저 지킨다.
                // 새 자리가 스틱에 뚜렷이 더 가까울 때만 옮긴다.
                let off = |a: &Aim| dir.angle_between(a.shot.v).abs();
                return self
                    .kept(from)
                    .filter(|a| k > 0 && off(a) < off(&aim) + T.cling)
                    .unwrap_or(aim);
            }
        }
        let wide = 14. * 0.07;
        self.kept(from)
            .filter(|a| dir.angle_between(a.shot.v).abs() < wide)
            .unwrap_or(direct)
    }
    /// 든 적을 던질 곳. 적과 종을 넉넉히 찾고, 없으면 앞이다.
    fn throw_at(&self, from: Vec2, dir: Vec2, wide: bool) -> Aim {
        let mut best: Option<(f32, Vec2, Mark)> = None;
        let mut offer = |at: Vec2, mark: Mark, cone: f32| {
            let d = at - from;
            let far = d.length();
            let angle = dir.angle_between(d).abs();
            let score = angle * 300. + far * 0.35;
            if (1. ..=T.range).contains(&far)
                && angle < cone
                && best.is_none_or(|b| score < b.0)
                && self.map.sees(from, at)
            {
                best = Some((score, at, mark));
            }
        };
        for (i, f) in self.foes.iter().enumerate() {
            if !f.alive() || self.hero.holding == Some(i) {
                continue;
            }
            match f.kind {
                Kind::Crab if f.mood == Mood::Flung => {}
                Kind::Crab => offer(f.mid(), Mark::Crab(i), 0.6),
                Kind::Guard => offer(f.mid(), Mark::Guard(i), 0.6),
            }
        }
        for (i, b) in self.bells.iter().enumerate() {
            if !b.rung {
                offer(b.at, Mark::Bell(i), 0.4);
            }
        }
        let ahead = if wide {
            vec2(dir.x.signum(), -0.12)
        } else {
            dir
        };
        let (at, mark) = best.map_or((from + ahead * 230., Mark::Empty), |b| (b.1, b.2));
        Aim {
            at,
            mark,
            shot: Shot::straight(from, at),
            time: (at - from).length() / T.shot,
        }
    }
    fn hooks_tick(&mut self, stick: Vec2) {
        let from = self.hero.chest();
        if self.hero.hook_buffer > 0 && !matches!(self.rope, Rope::Yank { .. }) {
            self.hero.cancel_cut();
            let aim = self.aim();
            self.hero.hook_buffer = 0;
            if let Some(i) = self.hero.holding.take() {
                self.throw(i, aim);
            } else if self.hanging() && self.heading().1 && aim.mark == Mark::Empty {
                // 매달린 채 앞으로 톡 쳤는데 걸 데가 없으면 쥔 줄을 지킨다. 줄은 점프로만 놓는다.
                self.events.push(Event::Miss(aim.shot.at(1.)));
            } else {
                self.rope = Rope::Fly {
                    tip: from,
                    aim,
                    age: 0,
                };
                self.events.push(Event::Shoot);
                let dx = aim.at.x - from.x;
                if dx.abs() > 12. {
                    self.hero.face = dx.signum();
                }
            }
        }
        match self.rope {
            Rope::Idle => {}
            Rope::Fly { tip, aim, age } => self.soar(tip, aim, age),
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
                if !crack && self.arrived(at, foe) {
                    // 큰 적은 지나치지 않고 앞에 선다. 바로 벨 수 있다.
                    if foe.is_some() {
                        self.hero.v.x *= 0.25;
                    }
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
                let ahead = self.serve(self.foes[foe].size().x);
                let f = &mut self.foes[foe];
                let up = self.hero.at
                    + if f.wings || self.meet {
                        BODY * 0.5 + vec2(ahead, -4.)
                    } else {
                        vec2(BODY.x * 0.5, -16.)
                    };
                if !f.alive() {
                    self.rope = Rope::Idle;
                    return;
                }
                let k = 0.16 + age as f32 * 0.045;
                let to = up - f.mid();
                f.at += to * k.min(1.);
                f.v = Vec2::ZERO;
                f.mood = Mood::Pulled;
                let here = age >= 11 || to.length() < 14.;
                if here && self.meet {
                    self.rope = Rope::Idle;
                } else if here && f.wings {
                    // 검이 닿는 앞에서 함께 살짝 떠오른다. 벤 뒤에 함께 떠 있는 것과 같은 세기라 바로 이어 벨 수 있다.
                    // 땅에 서 있으면 검이 지나는 높이를 벗어나지 않게 조금만 뜬다.
                    if self.hero.ground {
                        f.v.y = -AIR_POP * 0.5;
                    } else {
                        f.v.y = -AIR_POP;
                        self.hero.v.y = -AIR_POP;
                    }
                    self.rope = Rope::Idle;
                    self.events.push(Event::Grab(up));
                } else if here {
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
    /// 끌려온 적을 놓을 검 앞자리. 벽 속이면 벽 앞까지만 간다. 그러지 않으면 벽과 몸 사이를 오가며 떤다.
    fn serve(&self, wide: f32) -> f32 {
        let h = &self.hero;
        let free = |d: &f32| {
            let x = h.at.x + (BODY.x - wide) * 0.5 + h.face * d;
            self.map.free(vec2(x, h.at.y), vec2(wide, BODY.y - 2.))
        };
        // 넓은 적은 벽에 붙은 몸보다 조금 뒤에서부터 재야 든다.
        let back = ((BODY.x - wide) * 0.5).min(0.);
        let steps = (T.serve - back) as i32 / 4;
        let ahead = (0..=steps).map(|n| T.serve - n as f32 * 4.).find(free);
        h.face * ahead.unwrap_or(T.serve)
    }
    /// 끌려가던 끝에 닿았는가. 닿으면 줄을 놓는다.
    /// 큰 적에게는 몸이 닿을 때고, 땅에서는 매달릴 높이가 아닌 자리에 닿을 때다.
    /// 쥐고 있으면 적의 칼 앞에 묶이거나, 지나쳤다가 땅에서 되끌려온다.
    /// 땅에서는 줄이 가팔라지기 조금 앞에서 놓아, 끝까지 수평으로 미끄러져 나간다.
    fn arrived(&self, at: Vec2, foe: Option<usize>) -> bool {
        let d = (at - self.hero.chest()).abs();
        if let Some(i) = foe {
            let reach = (self.foes[i].size() + BODY) * 0.5;
            return d.x < reach.x + 4. && d.y < reach.y;
        }
        self.hero.ground && at.y > self.hero.at.y && d.x < T.shed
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
