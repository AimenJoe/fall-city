//! 집게(작다, 끌려와 던져진다)와 문지기(크다, 앞에서는 검이 튕긴다).
#[cfg(test)]
use super::{map::Map, Event, Stage, BODY, T};
use crate::{
    combat::Motion,
    enemy::{Enemy, Pattern},
};
use macroquad::math::{vec2, Vec2};
/// 맞은 틱의 `flash`.
const STRUCK: u8 = 7;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Crab,
    Guard,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    Walk,
    Tell,
    Strike,
    Rest,
    Stunned,
    Pulled,
    Held,
    Flung,
    Dead,
}
/// 방의 적이 어떤 박자로 치는가. 언제 아픈지는 `enemy.rs`가 정하고, 그림만 이것을 읽는다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// 알림이 끝나는 틱에 내리친다.
    Smash,
    /// 선 자리에서 짧게 문다.
    Bite,
    /// 뛰어 덮친다.
    Leap,
    /// 몸으로 밀고 달린다.
    Rush,
    /// 뛰었다가 내려앉으며 내리친다.
    Drop,
    /// 두 번 내리친다.
    Twice,
}
/// 알림이 끝난 뒤, 뛰어올랐던 문지기가 바닥을 치기까지.
pub const DROPS: u16 = 20;
/// 두 번 치기에서 둘째 타가 아프기 시작하는 틱.
pub const AGAIN: u16 = 17;
#[derive(Clone, Debug)]
pub struct Foe {
    pub kind: Kind,
    pub at: Vec2,
    pub was: Vec2,
    pub v: Vec2,
    pub face: f32,
    pub mood: Mood,
    pub age: u16,
    pub hp: u8,
    pub flash: u8,
    /// 앞 틱에 본 체력. 막 나타난 적은 없다.
    known: Option<u8>,
    /// 쓰러진 뒤로 지난 틱.
    fallen: u16,
    pub way: Way,
    /// 알림의 길이. 0이면 제 종류의 길이다.
    pub notice: u16,
    pub ground: bool,
    /// 뛰어 덮치는 집게인가. 그림만 갈린다.
    pub springs: bool,
    /// 나는 적인가. 끌어오면 쥐지 않고 검이 닿는 앞에 띄워 둔다.
    pub wings: bool,
    #[cfg(test)]
    pub last_hit: u32,
    /// 돌아서기까지 남은 시간. 문지기는 굼떠서 등 뒤를 내준다.
    turn: u8,
    home: Vec2,
}
/// 던진 적이 처지는 정도.
pub const DROP: f32 = 0.22;
/// 집게가 다시 나올 때까지. 던질 것이 떨어지지 않게 한다.
#[cfg(test)]
const RETURN: u16 = 420;
impl Foe {
    pub fn new(kind: Kind, foot: Vec2) -> Self {
        let mut f = Self {
            kind,
            at: foot,
            was: foot,
            v: Vec2::ZERO,
            face: -1.,
            mood: Mood::Walk,
            age: 0,
            hp: 0,
            flash: 0,
            known: None,
            fallen: 0,
            way: Way::Smash,
            notice: 0,
            ground: true,
            springs: false,
            wings: false,
            #[cfg(test)]
            last_hit: 0,
            turn: 0,
            home: foot,
        };
        f.reset();
        f
    }
    pub(super) fn reset(&mut self) {
        let s = self.size();
        self.at = self.home - vec2(s.x * 0.5, s.y);
        self.was = self.at;
        self.v = Vec2::ZERO;
        self.mood = Mood::Walk;
        self.age = 0;
        self.hp = self.full();
    }
    /// 규칙이 한 틱을 마친 적에게서 그림이 읽을 것을 옮긴다. 틱마다 한 번만 부른다.
    pub(super) fn dress(&mut self, e: &Enemy) {
        self.notice = e.tell_ticks().into();
        self.springs = e.kind == crate::enemy::Kind::Leaper;
        self.way = match e.pattern {
            Pattern::Rush => Way::Rush,
            Pattern::Slam => Way::Drop,
            Pattern::Double => Way::Twice,
            Pattern::Leap => Way::Leap,
            Pattern::Swipe | Pattern::Shot => Way::Bite,
        };
        let before = self.known.replace(e.hp);
        if before.is_none() {
            // 들어서기 전에 쓰러진 적은 다시 쓰러지지 않는다.
            self.fallen = if e.hp == 0 { u16::MAX } else { 0 };
        }
        let struck = before.is_some_and(|hp| e.hp < hp);
        self.flash = if struck {
            STRUCK
        } else {
            self.flash.saturating_sub(1)
        };
        if !e.crawls() {
            // 허수아비와 나는 적은 제 그림이 따로 있다.
            self.age = u16::MAX;
        } else if e.hp == 0 {
            if !struck {
                self.fallen = self.fallen.saturating_add(1);
            }
            (self.mood, self.age) = (Mood::Dead, self.fallen);
        }
        if self.mood == Mood::Stunned && e.motion == Motion::Free && e.light() {
            // 한 대 맞고 움찔한 것이다. 뒤집히는 것은 떠오른 몸뿐이다.
            self.mood = Mood::Rest;
        }
    }
    /// 이 틱에 맞았는가.
    pub fn struck(&self) -> bool {
        self.flash == STRUCK
    }
    pub fn full(&self) -> u8 {
        match self.kind {
            Kind::Crab => 3,
            Kind::Guard => 8,
        }
    }
    pub fn size(&self) -> Vec2 {
        match self.kind {
            Kind::Crab => vec2(46., 34.),
            Kind::Guard => vec2(80., 104.),
        }
    }
    pub fn mid(&self) -> Vec2 {
        self.at + self.size() * 0.5
    }
    pub fn alive(&self) -> bool {
        self.mood != Mood::Dead
    }
    /// 부딪치고 맞을 수 있는가.
    pub fn solid(&self) -> bool {
        !matches!(self.mood, Mood::Dead | Mood::Held | Mood::Pulled)
    }
    #[cfg(test)]
    fn go(&mut self, mood: Mood) {
        self.mood = mood;
        self.age = 0;
    }
    #[cfg(test)]
    pub fn die(&mut self) {
        self.go(Mood::Dead);
        self.hp = 0;
    }
    /// 피해를 준다. 죽으면 참. 예고와 돌진은 맞아도 멈추지 않는다.
    #[cfg(test)]
    pub fn wound(&mut self, n: u8, push: f32) -> bool {
        self.hp = self.hp.saturating_sub(n);
        self.flash = STRUCK;
        if self.kind == Kind::Crab && !matches!(self.mood, Mood::Tell | Mood::Strike) {
            self.v.x = push;
        }
        self.hp == 0
    }
    #[cfg(test)]
    pub fn interrupt_windup(&mut self) {
        if self.kind == Kind::Crab && self.mood == Mood::Tell {
            self.go(Mood::Walk);
        }
    }
    /// 막힌 검에는 곧바로 되받아친다.
    #[cfg(test)]
    pub fn provoke(&mut self) {
        if matches!(self.mood, Mood::Walk | Mood::Rest) {
            self.go(Mood::Tell);
            self.age = 22;
        }
    }
    /// 등 뒤의 상대에게 돌아서기까지 얼마나 왔는지(0~1). 그림만 읽는다.
    pub fn turning(&self) -> f32 {
        if self.mood == Mood::Walk {
            self.turn as f32 / 34.
        } else {
            0.
        }
    }
    pub fn tell(&self) -> u16 {
        match self.kind {
            _ if self.notice > 0 => self.notice,
            Kind::Crab => 26,
            Kind::Guard => 44,
        }
    }
}
#[cfg(test)]
impl Stage {
    pub(super) fn foes_tick(&mut self) {
        for i in 0..self.foes.len() {
            let f = &mut self.foes[i];
            f.age = f.age.saturating_add(1);
            f.flash = f.flash.saturating_sub(1);
            match f.mood {
                Mood::Dead => {
                    let far = (f.home - self.hero.at).length() > 420.;
                    if f.kind == Kind::Crab && f.age > RETURN && far {
                        f.reset();
                    }
                }
                Mood::Held | Mood::Pulled => {}
                Mood::Flung => self.flying(i),
                _ => self.think(i),
            }
        }
    }
    fn flying(&mut self, i: usize) {
        let f = &mut self.foes[i];
        f.v.y += DROP;
        let (size, v) = (f.size(), f.v);
        let (hx, hy, _) = self.map.slide(&mut f.at, size, v, false);
        let (p, age) = (f.mid(), f.age);
        if hx || hy || age > 90 || p.y > self.map.size().y + 100. {
            self.freeze = self.freeze.max(3);
            self.burst(i);
            return;
        }
        for j in 0..self.bells.len() {
            if (self.bells[j].at - p).length() < 46. {
                self.ring(j);
                self.burst(i);
                return;
            }
        }
        for c in Map::cover(self.foes[i].at, size) {
            if self.map.get(c) == super::Tile::Crack {
                self.collapse(c);
            }
        }
        for j in 0..self.foes.len() {
            let (a, b) = (&self.foes[i], &self.foes[j]);
            if i == j || !b.solid() || b.mood == Mood::Flung {
                continue;
            }
            let d = (a.mid() - b.mid()).abs();
            let s = (a.size() + b.size()) * 0.5 + Vec2::splat(6.);
            if d.x > s.x || d.y > s.y {
                continue;
            }
            let at = b.mid();
            self.events.push(Event::Smash(at));
            if b.kind == Kind::Crab {
                // 작은 것은 줄줄이 뚫고 간다.
                self.freeze = self.freeze.max(4);
                self.burst(j);
                continue;
            }
            self.freeze = 9;
            let g = &mut self.foes[j];
            g.go(Mood::Stunned);
            if g.wound(4, 0.) {
                self.burst(j);
            }
            self.burst(i);
            return;
        }
    }
    fn think(&mut self, i: usize) {
        let hero = self.hero.at + BODY * 0.5;
        let up = self.hero.down == 0;
        let f = &mut self.foes[i];
        let size = f.size();
        let to = hero - f.mid();
        let mut events = vec![];
        match (f.kind, f.mood) {
            (_, Mood::Stunned) => {
                f.v.x *= 0.85;
                let long = if f.kind == Kind::Guard { 130 } else { 70 };
                if f.age > long {
                    f.go(Mood::Walk);
                }
            }
            (Kind::Crab, Mood::Walk) => {
                // A walking crab absorbs the blow before it can step back in.
                if f.flash > 0 {
                    f.v.x *= 0.88;
                } else {
                    let near = up && to.x.abs() < 230. && to.y.abs() < 70.;
                    if near && to.x * f.face < 0. {
                        f.face = to.x.signum();
                    }
                    if near && f.ground && f.age > 30 && self.map.sees(f.mid(), hero) {
                        f.go(Mood::Tell);
                        events.push(Event::Tell(f.mid()));
                    } else if f.ground {
                        let want = f.face * if near { 2.1 } else { 1.1 };
                        f.v.x += (want - f.v.x).clamp(-0.4, 0.4);
                    }
                }
            }
            (Kind::Crab, Mood::Tell) => {
                f.v.x *= 0.7;
                if f.age >= f.tell() {
                    f.go(Mood::Strike);
                    f.v = vec2(f.face * 9., -5.2);
                }
            }
            (Kind::Crab, Mood::Strike) => {
                if f.ground && f.age > 6 {
                    f.go(Mood::Rest);
                }
            }
            (Kind::Crab, _) => {
                f.v.x *= 0.8;
                if f.age > 34 {
                    f.go(Mood::Walk);
                }
            }
            (Kind::Guard, Mood::Walk) => {
                let near = up && to.x.abs() < 420. && to.y.abs() < 230.;
                if near && to.x * f.face < 0. {
                    f.turn += 1;
                    if f.turn > 34 {
                        f.face = -f.face;
                        f.turn = 0;
                    }
                } else {
                    f.turn = 0;
                }
                let ahead = to.x * f.face;
                if near && (0. ..170.).contains(&ahead) && f.age > 40 && to.y > -90. {
                    f.go(Mood::Tell);
                    events.push(Event::Tell(f.mid()));
                }
                let want = if near && ahead > 110. {
                    f.face * 1.5
                } else {
                    0.
                };
                f.v.x += (want - f.v.x).clamp(-0.2, 0.2);
            }
            (Kind::Guard, Mood::Tell) => {
                f.v.x *= 0.6;
                if f.age >= f.tell() {
                    f.go(Mood::Strike);
                    let foot = f.at + vec2(size.x * (0.5 + 0.9 * f.face), size.y);
                    events.push(Event::Slam(foot));
                }
            }
            (Kind::Guard, Mood::Strike) => {
                if f.age > 12 {
                    f.go(Mood::Rest);
                }
            }
            (Kind::Guard, _) => {
                if f.age > 46 {
                    f.go(Mood::Walk);
                }
            }
        }
        // 걷다가 낭떠러지와 벽에서 돌아선다.
        if f.ground && f.mood == Mood::Walk && f.v.x != 0. {
            let ahead = f.at + vec2(if f.v.x > 0. { size.x + 4. } else { -8. }, size.y + 4.);
            let edge = Map::cover(ahead, vec2(4., 4.)).all(|c| {
                let t = self.map.get(c);
                !t.blocks() && t != super::Tile::Plank
            });
            if edge {
                f.v.x = 0.;
                if f.kind == Kind::Crab {
                    f.face = -f.face;
                }
            }
        }
        f.v.y = (f.v.y + 0.6).min(16.);
        let v = f.v;
        let (hx, hy, ground) = self.map.slide(&mut f.at, size, v, true);
        if hx {
            f.v.x = 0.;
            if f.kind == Kind::Crab && f.mood == Mood::Walk {
                f.face = -f.face;
            }
        }
        if hy {
            f.v.y = 0.;
        }
        f.ground = ground;
        let (at, mood, kind, face, age, mid) = (f.at, f.mood, f.kind, f.face, f.age, f.mid());
        self.events.extend(events);
        if at.y > self.map.size().y + 100. {
            self.foes[i].die();
            return;
        }
        // 닿으면 아픈 것은 돌진과 내려찍기뿐이다. 스치기만 해서는 다치지 않는다.
        let harm = match (kind, mood) {
            (Kind::Crab, Mood::Strike) => Some((at, size)),
            (Kind::Guard, Mood::Strike) if age < 9 => {
                let reach = 150.;
                let x = if face > 0. {
                    at.x + size.x * 0.6
                } else {
                    at.x + size.x * 0.4 - reach
                };
                // 바닥을 타는 충격. 뛰거나 매달리면 피한다.
                Some((vec2(x, at.y + size.y - 46.), vec2(reach, 46.)))
            }
            _ => None,
        };
        if let Some((p, s)) = harm {
            let h = self.hero.at;
            if p.x < h.x + BODY.x && p.x + s.x > h.x && p.y < h.y + BODY.y && p.y + s.y > h.y {
                self.hurt(mid);
            }
        }
        let _ = T.top;
    }
}
