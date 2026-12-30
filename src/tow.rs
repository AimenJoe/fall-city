//! 줄을 탄 공격 둘. 끌려오는 적은 후려쳐 온 쪽으로 되날리고, 끌려가는 몸은 적을 꿰뚫고 지나간다.
//! 누름은 일찍 받아 두었다가 닿는 틱에 쓴다. 딱 맞추면 더 세다. docs/decisions/0022-tow-strikes.md
use crate::{
    collision::Aabb,
    combat::{Motion, Move, Weapon},
    enemy::{Enemy, Kind, Phase},
    hook::{Event as Feel, Mark, Rope},
    input::Actions,
    tuning::{Tuning, AIR_POP, TOW as T},
    world::{Event, World},
};
use macroquad::math::{vec2, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trick {
    /// 끌려온 적을 후려쳐 되날린다.
    Swat,
    /// 줄의 속도로 꿰뚫고 지나간다.
    Pierce,
    /// 휘두르는 문지기의 앞에 막혀 튕겨 난다.
    Bounce,
}
/// 지금 보이는 몸짓. 규칙은 이것을 읽지 않는다.
#[derive(Clone, Copy, Debug)]
pub struct Feat {
    pub trick: Trick,
    pub age: u8,
    /// 딱 맞췄는가.
    pub clean: bool,
    pub dir: Vec2,
    /// 닿은 자리.
    pub at: Vec2,
    /// 몸짓마다 다른 번호. 그 베기의 번호와 같다.
    pub id: u64,
}
#[derive(Clone, Copy)]
struct Dash {
    foe: usize,
    v: Vec2,
    left: u8,
}
/// 막 놓친 때. 조금 늦게 눌러도 이것으로 친다.
#[derive(Clone, Copy)]
enum Missed {
    Caught(usize, Vec2),
    Reached(usize, Vec2),
}
#[derive(Default)]
pub struct Tow {
    /// 받아 둔 누름이 지난 틱. 첫 누름만 센다. 마구 두드려서는 딱 맞지 않는다.
    press: Option<u8>,
    /// 끌려오기 시작한 적이 나에게서 있던 쪽.
    from: Vec2,
    yanked: Option<usize>,
    /// 앞 틱까지 줄로 끌려가던 큰 적과 그때의 빠르기.
    towed: Option<(usize, Vec2)>,
    missed: Option<(Missed, u8)>,
    dash: Option<Dash>,
    pub feat: Option<Feat>,
}
impl Tow {
    /// 꿰뚫으며 적의 몸을 지나는 중인가.
    pub fn through(&self) -> bool {
        self.dash.is_some()
    }
}
fn mid(b: Aabb) -> Vec2 {
    vec2(b.mid(), b.y + b.h * 0.5)
}
/// 체력이 다한 가벼운 적은 날아가 부딪힐 때까지 남긴다.
fn wound(e: &mut Enemy, n: u8, id: u64, keep: bool) {
    e.last_attack = id;
    let left = e.hp.saturating_sub(n);
    e.hp = 1;
    e.damage();
    e.hp = left;
    if left == 0 && keep {
        e.hp = 1;
        e.doomed = true;
    }
}
impl World {
    /// 하던 것을 모두 놓는다. 쓰러지거나 되짚을 때 부른다.
    pub(crate) fn let_go(&mut self) {
        if std::mem::take(&mut self.tow).dash.is_some() {
            self.player.tethered = false;
        }
    }
    /// 벽 너머의 적에게는 닿지 않는다.
    fn bare(&self, e: &Enemy) -> bool {
        let ground = self.route.ground(&self.line.map);
        ground.sees(mid(self.player.body), mid(e.body))
    }
    /// 몸이 가는 쪽에서 곧 닿을 적. 줄이 걸린 적이 먼저다.
    fn ahead(&self) -> Option<usize> {
        if let Rope::Stuck { foe: Some(i), .. } = self.line.rope {
            return Some(i);
        }
        let (me, v) = (mid(self.player.body), self.line.hero.v);
        let speed = v.length();
        if speed < 1. {
            return None;
        }
        let n = v / speed;
        let soon = |e: &Enemy| {
            let d = mid(e.body) - me;
            let wide = (vec2(e.body.w, e.body.h) * n.perp().abs()).element_sum() * 0.5;
            let when = d.dot(n) / speed;
            let on = (0. ..f32::from(T.look)).contains(&when);
            (on && d.perp_dot(n).abs() < wide + T.swerve).then_some(when)
        };
        let all = self.enemies.iter().enumerate();
        all.filter(|(_, e)| e.hp > 0 && !matches!(e.motion, Motion::Held | Motion::Pulled))
            .filter_map(|(i, e)| Some((i, soon(e)?)))
            .filter(|&(i, _)| self.bare(&self.enemies[i]))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
    /// 이번 틱에 몸이 닿는 적.
    fn met(&self) -> Option<usize> {
        let b = self.player.body;
        let held = match self.line.rope {
            Rope::Stuck { foe, .. } => foe.is_some(),
            _ => true,
        };
        let far = if held { 6. } else { T.lunge };
        // 마주 달려오는 적은 이번 틱에 그쪽도 다가온다. 맞기 전에 먼저 찌른다.
        let reach = |e: &Enemy| {
            let v = self.line.hero.v - vec2(e.vx, e.vy);
            Aabb::new(
                b.x + v.x.min(0.) - far,
                b.y + v.y.min(0.) - far,
                b.w + v.x.abs() + far * 2.,
                b.h + v.y.abs() + far * 2.,
            )
        };
        let near = |e: &Enemy| mid(e.body).distance_squared(mid(b));
        (0..self.enemies.len())
            .filter(|&i| {
                let e = &self.enemies[i];
                e.hp > 0
                    && !matches!(e.motion, Motion::Held | Motion::Pulled)
                    && reach(e).overlaps(e.body)
                    && self.bare(e)
            })
            .min_by(|&a, &b| near(&self.enemies[a]).total_cmp(&near(&self.enemies[b])))
    }
    /// 줄이 움직이기 전. 누름을 받아 두고, 줄에 끌려가던 몸이 적에 닿으면 꿰뚫기 시작한다.
    pub(crate) fn brace(&mut self, a: &mut Actions, t: Tuning) {
        if let Some(f) = &mut self.tow.feat {
            f.age += 1;
            if f.id != self.player.attack_id || f.age >= T.show || self.player.hurt > 40 {
                self.tow.feat = None;
            }
        }
        if self.tow.dash.is_some() {
            // 지나가는 동안 누른 것은 나온 뒤에 쓴다.
            self.pending.attack |= std::mem::take(&mut a.attack);
            self.pending.aim = a.aim;
            self.pending.jump |= std::mem::take(&mut a.jump);
            self.pending.dodge |= std::mem::take(&mut a.dodge);
            return;
        }
        if a.dodge || a.echo || self.player.hurt > 40 {
            self.tow.press = None;
            self.tow.missed = None;
            return;
        }
        if let Some((m, age)) = self.tow.missed.take() {
            if a.attack && a.aim == 0 {
                a.attack = false;
                match m {
                    Missed::Caught(i, from) => self.send_back(i, from, true, t),
                    Missed::Reached(i, v) => self.run_through(i, v, true, t),
                }
                return;
            }
            if age < T.late {
                self.tow.missed = Some((m, age + 1));
            }
        }
        let target = match self.line.rope {
            Rope::Fly { aim, .. } => match aim.mark {
                Mark::Crab(i) | Mark::Guard(i) => Some(i),
                Mark::Wall | Mark::Crack | Mark::Bell(_) | Mark::Empty => None,
            },
            Rope::Yank { foe, .. } => Some(foe),
            Rope::Stuck { .. } => self.ahead(),
            Rope::Idle | Rope::Back { .. } => None,
        };
        let press = &mut self.tow.press;
        *press = press.map(|n| n.saturating_add(1));
        if target.is_some() && a.attack {
            a.attack = false;
            press.get_or_insert(0);
            self.player.cancel();
        } else if target.is_none() && press.take().is_some() {
            // 받아 두었는데 닿을 것이 없어졌으면 보통 베기로 나간다.
            a.attack = true;
        }
        let riding = matches!(self.line.rope, Rope::Stuck { .. });
        if let Some(age) = self.tow.press.filter(|_| riding) {
            if let Some(i) = self.met() {
                let v = self.line.hero.v;
                self.run_through(i, v, age <= T.clean, t);
            }
        }
        self.line.meet = self.tow.press.is_some();
        self.tow.towed = match self.line.rope {
            Rope::Stuck { foe: Some(i), .. } => Some((i, self.line.hero.v)),
            _ => None,
        };
    }
    /// 줄이 움직인 뒤. 다 끌려온 적을 후려치고, 꿰뚫는 몸을 곧게 나른다.
    pub(crate) fn meet(&mut self, t: Tuning) {
        match self.line.rope {
            Rope::Yank { foe, .. } => {
                if self.tow.yanked != Some(foe) {
                    self.tow.yanked = Some(foe);
                    self.tow.from = mid(self.enemies[foe].body) - mid(self.player.body);
                }
            }
            _ => {
                let gone = self.tow.yanked.take().filter(|i| *i < self.enemies.len());
                if let Some(i) = gone {
                    let from = self.tow.from;
                    let here = self.enemies[i].hp > 0
                        && matches!(self.enemies[i].motion, Motion::Held | Motion::Air);
                    if let Some(age) = self.tow.press.take().filter(|_| here) {
                        self.send_back(i, from, age <= T.clean, t);
                    } else if self.enemies[i].motion == Motion::Held {
                        // 앞에 뜬 나는 적은 늦은 누름을 받지 않는다. 그때의 누름은 이어 베기의 첫 베기다.
                        self.tow.missed = Some((Missed::Caught(i, from), 1));
                    }
                }
            }
        }
        if let Some((i, v)) = self.tow.towed.take() {
            // 큰 적의 앞에 닿아 줄이 풀렸다. 조금 늦은 누름도 꿰뚫는다.
            if matches!(self.line.rope, Rope::Idle) && self.met() == Some(i) {
                self.tow.missed = Some((Missed::Reached(i, v), 1));
            }
        }
        let Some(d) = &mut self.tow.dash else { return };
        let p = &mut self.player;
        (p.vx, p.vy) = (d.v.x, d.v.y - t.gravity);
        p.tethered = true;
        p.rising = true;
        d.left -= 1;
    }
    /// 몸이 움직인 뒤. 적의 뒤로 다 빠져나왔으면 돌아보고 선다.
    pub(crate) fn emerge(&mut self) {
        let Some(d) = self.tow.dash else { return };
        let p = &mut self.player;
        let stopped = p.vx == 0. && d.v.x.abs() > 1.;
        if d.left > 0 && !stopped {
            return;
        }
        self.tow.dash = None;
        p.tethered = false;
        let n = d.v.normalize_or_zero();
        let e = &mut self.enemies[d.foe];
        let up = e.motion == Motion::Air && e.hp > 0;
        p.vx = n.x * 4.;
        p.vy = if p.grounded && !up { 0. } else { -AIR_POP };
        if up {
            // 나란히 떠서 바로 이어 벨 수 있다.
            (e.vx, e.vy) = (n.x * 1.5, -AIR_POP);
            p.grounded = false;
        }
        p.rising = true;
        p.link = true;
        let back = e.body.mid() - p.body.mid();
        if back.abs() > 6. {
            p.face = back.signum();
        }
    }
    fn feat(&mut self, trick: Trick, clean: bool, dir: Vec2, at: Vec2, t: Tuning) {
        let p = &mut self.player;
        p.cancel();
        if dir.x.abs() > 0.2 {
            p.face = dir.x.signum();
        }
        (p.aim, p.dash_cut) = (0, false);
        p.attack_id = p.attack_id.wrapping_add(1);
        p.attack_age = Some(p.windup(t));
        p.link = true;
        self.tow.press = None;
        self.tow.missed = None;
        self.tow.feat = Some(Feat {
            trick,
            age: 0,
            clean,
            dir,
            at,
            id: p.attack_id,
        });
        self.line.events.push(Feel::Feat(at, trick, clean));
        let stop = if clean { T.stop_clean } else { T.stop };
        self.freeze = self.freeze.max(stop);
    }
    fn heft(&self, clean: bool) -> u8 {
        1 + u8::from(clean) + u8::from(self.weapon == Weapon::Hammer)
    }
    /// 온 쪽으로 되날린다.
    fn send_back(&mut self, i: usize, from: Vec2, clean: bool, t: Tuning) {
        let mut dir = from.normalize_or(vec2(self.player.face, 0.));
        if dir.y > 0. && self.player.grounded {
            dir = vec2(self.player.face, 0.);
        }
        let n = self.heft(clean);
        let at = mid(self.enemies[i].body);
        self.feat(Trick::Swat, clean, dir, at, t);
        self.line.hero.holding = None;
        let p = &mut self.player;
        let e = &mut self.enemies[i];
        self.echo.shade.struck(p.body, e.body, i);
        wound(e, n, p.attack_id, true);
        let v = dir * if clean { T.send_clean } else { T.send } - vec2(0., T.lift);
        e.send(Motion::Thrown, v.x, v.y);
        e.bowl = clean;
        if !p.grounded {
            // 되치는 힘에 몸이 잠깐 뜬다.
            p.vy = -AIR_POP;
            p.vx = -dir.x * 2.;
            p.rising = true;
            p.jumping = false;
        }
        self.events.push(Event::Hit);
        self.fight.show(Move::Swat, e.body);
    }
    /// `v`로 끌려가던 몸이 적을 꿰뚫고 뒤로 나간다. 휘두르는 문지기의 앞은 빠르거나 딱 맞춰야 뚫린다.
    fn run_through(&mut self, i: usize, v: Vec2, clean: bool, t: Tuning) {
        let speed = v.length();
        let (me, e) = (mid(self.player.body), &self.enemies[i]);
        let to = mid(e.body) - me;
        let mut dir = to.normalize_or(v.normalize_or(vec2(self.player.face, 0.)));
        if self.player.grounded {
            // 땅에서는 바닥을 따라 곧게 지나간다.
            let ahead = if to.x.abs() > 1. { to.x } else { v.x };
            dir = vec2(if ahead < 0. { -1. } else { 1. }, 0.);
        }
        // 적의 몸에 검끝이 드는 자리.
        let half = (vec2(e.body.w, e.body.h) * dir.abs()).element_sum() * 0.5;
        let at = me + dir * (to.dot(dir) - half * 0.5).max(16.);
        let shut = e.kind == Kind::Boss && e.phase == Phase::Attack && e.face * dir.x < 0.;
        self.line.rope = Rope::Idle;
        if shut && !clean && speed < T.through {
            self.feat(Trick::Bounce, false, dir, at, t);
            // 튕겨 낸 이 공격만 마저 비켜 간다. 두 번 휘두르기의 둘째도 이 공격이다.
            let e = &mut self.enemies[i];
            e.last_attack = self.player.attack_id;
            (e.contacted, e.slipped) = (true, true);
            let p = &mut self.player;
            (p.vx, p.vy) = (-dir.x.signum() * 6., -7.);
            (self.line.hero.v.x, self.line.hero.v.y) = (p.vx, p.vy);
            p.grounded = false;
            p.dash_invul = p.dash_invul.max(T.shield * 2);
            self.events.push(Event::Parry);
            self.fight.show(Move::Parry, self.enemies[i].body);
            return;
        }
        let n = self.heft(clean) + u8::from(speed >= T.rush) + u8::from(speed >= T.fierce);
        self.feat(Trick::Pierce, clean, dir, at, t);
        let (p, e) = (&mut self.player, &mut self.enemies[i]);
        self.echo.shade.struck(p.body, e.body, i);
        // 때리는 중인 적은 뜨지 않으니 그 자리에서 쓰러진다.
        let lifts = (e.light() || e.kind == Kind::Flyer) && e.phase != Phase::Attack;
        wound(e, n, p.attack_id, lifts);
        if lifts {
            // 한 번 뜬 동안 두 번째로 꿰뚫으면 날아가 버린다. 끝없이 띄워 두지 못한다.
            if std::mem::replace(&mut e.pierced, true) {
                e.send(Motion::Thrown, dir.x.signum() * 14., -5.);
            } else {
                e.send(Motion::Air, dir.x * 1.5, -AIR_POP);
            }
        }
        let pace = speed.max(T.pace);
        let far = to.dot(dir).max(0.) + half + T.past;
        let left = (far / pace).ceil() as u8;
        self.tow.dash = Some(Dash {
            foe: i,
            v: dir * pace,
            left,
        });
        p.dash_invul = p.dash_invul.max(left + T.shield);
        self.events.push(Event::Hit);
        self.fight.show(Move::Pierce, e.body);
    }
}
#[cfg(test)]
mod tests;
