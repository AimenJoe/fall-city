//! Fixed-tick combat. Only the live player's inputs can initiate a technique.
use crate::{
    collision::Aabb,
    enemy::{Enemy, Kind, Pattern, Phase},
    input::Actions,
    player::{Evade, Player},
    tuning::{Tuning, AIR_HITS, AIR_POP, BRUSH, CLASH, DAZE, FLAP, SPRING},
    world::{Event, World},
};
use macroquad::math::vec2;
#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum Weapon {
    #[default]
    Sword = 0,
    Spear = 1,
    Hammer = 2,
}
impl Weapon {
    pub const ALL: [Self; 3] = [Self::Sword, Self::Spear, Self::Hammer];
    pub fn tune(self, mut t: Tuning) -> Tuning {
        match self {
            Self::Sword => {}
            Self::Spear => {
                t.reach += 34.;
                t.windup += 2;
                t.recovery += 3;
            }
            Self::Hammer => {
                t.reach = (t.reach - 10.).max(26.);
                t.windup += 4;
                t.recovery += 7;
            }
        }
        t
    }
}
#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub enum Motion {
    #[default]
    Free,
    Pulled,
    Held,
    Air,
    Thrown,
    Spike,
}
#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum Move {
    #[default]
    None = 0,
    Launch = 1,
    Follow = 2,
    Bounce = 3,
    Parry = 4,
    Reflect = 5,
    Grip = 6,
    Throw = 7,
    Crash = 8,
    Wall = 9,
    Slam = 10,
    Shade = 11,
    Swat = 12,
    Pierce = 13,
}
#[derive(Default)]
pub struct Fight {
    pub last: Move,
    pub timer: u8,
    pub seen: u32,
    pub x: f32,
    pub y: f32,
}
/// 싸움의 표시가 떠 있는 틱.
const SHOWN: u8 = 43;
impl Fight {
    /// 이번 틱에 `m`을 했는가.
    pub fn just(&self, m: Move) -> bool {
        self.timer == SHOWN && self.last == m
    }
    pub(crate) fn show(&mut self, m: Move, b: Aabb) {
        self.timer = SHOWN;
        self.last = m;
        self.seen |= 1 << m as u32;
        self.x = b.mid();
        self.y = b.y + b.h * 0.5;
    }
    /// 한 번이라도 써 본 기술인가.
    pub fn knows(&self, m: Move) -> bool {
        self.seen & (1 << m as u32) != 0
    }
}
impl Enemy {
    pub(crate) fn light(&self) -> bool {
        self.kind.spec().light || self.loose
    }
    fn stagger(&mut self) {
        self.stun(crate::enemy::FLINCH);
        self.vx = 0.;
        self.motion = Motion::Free;
    }
    pub(crate) fn send(&mut self, m: Motion, vx: f32, vy: f32) {
        self.stagger();
        self.loose = true;
        self.reeled = false;
        self.motion = m;
        self.vx = vx;
        self.vy = vy;
    }
    /// 갈고리에 끌려와 `p`의 앞에서 검을 기다리는가.
    pub fn waits(&self, p: &Player) -> bool {
        let gap = (self.body.mid() - p.body.mid()) * p.face;
        // 땅에 닿았다가 다시 떠올라도, 몸 높이에 있는 동안은 벨 수 있다.
        let level = self.body.bottom() > p.body.y;
        self.reeled && self.loose && level && (0. ..70.).contains(&gap)
    }
    pub fn flung(&self) -> bool {
        matches!(self.motion, Motion::Thrown | Motion::Spike)
    }
}
/// 검표구의 예고와 실제 쳐내기가 공유하는 검의 앞쪽 범위.
pub(crate) fn front_guard(body: Aabb, face: f32) -> Aabb {
    Aabb::new(
        if face > 0. {
            body.mid()
        } else {
            body.mid() - 50.
        },
        body.y - 4.,
        50.,
        body.h + 8.,
    )
}
/// 마주 보는 적인가. 덮치는 적은 이미 머리 위에 있어서, 날아온 쪽을 보고 있으면 된다.
fn faces(p: &Player, e: &Enemy) -> bool {
    (e.body.mid() - p.body.mid()) * p.face > 0.
        || e.pattern == Pattern::Leap && e.face * p.face < 0.
}
impl World {
    pub fn holding(&self) -> bool {
        self.enemies
            .iter()
            .any(|e| e.motion == Motion::Held && e.hp > 0)
    }
    pub fn drop_grip(&mut self) {
        for e in &mut self.enemies {
            if e.motion == Motion::Held {
                e.stagger();
            }
        }
    }
    pub fn grip(&mut self, a: &mut Actions) {
        let p = &self.player;
        if let Some(e) = self
            .enemies
            .iter_mut()
            .find(|e| e.hp > 0 && e.motion == Motion::Held)
        {
            if a.attack {
                let s = if a.axis.abs() > 0.1 {
                    a.axis.signum()
                } else {
                    p.face
                };
                match a.aim {
                    -1 => e.send(Motion::Air, s * 1.15, -10.),
                    1 => e.send(Motion::Spike, s * 2., 15.),
                    _ => e.send(Motion::Thrown, s * 14., -1.5),
                }
                self.fight
                    .show(if a.aim < 0 { Move::Launch } else { Move::Throw }, e.body);
                self.line.hero.thrown = 14;
                self.line.throws += 1;
                self.line
                    .events
                    .push(crate::hook::Event::Throw(self.line.hero.chest()));
                a.attack = false;
            }
            return;
        }
        if !a.attack
            || a.aim != 1
            || !p.grounded
            || a.jump
            || a.dodge
            || p.dash > 0
            || p.attack_age.is_some()
        {
            return;
        }
        if let Some(e) = self
            .enemies
            .iter_mut()
            .filter(|e| {
                let gap = (e.body.mid() - p.body.mid()) * p.face;
                e.hp > 0
                    && e.light()
                    && e.phase != Phase::Attack
                    && e.motion == Motion::Free
                    && (-15.0..=72.).contains(&gap)
                    && (e.body.bottom() - p.body.bottom()).abs() < 36.
            })
            .min_by(|a, b| {
                (a.body.mid() - p.body.mid())
                    .abs()
                    .total_cmp(&(b.body.mid() - p.body.mid()).abs())
            })
        {
            self.line
                .events
                .push(crate::hook::Event::Grab(self.line.hero.chest()));
            e.send(Motion::Held, 0., 0.);
            self.fight.show(Move::Grip, e.body);
            a.attack = false;
        }
    }
    // A thrown body spends its momentum on the first impact. An ordinary launch
    // remains available for a follow-up without dealing passive contact damage.
    pub fn enemies_step(&mut self) {
        // 증기 너머의 적도, 끊긴 자리 건너의 문지기도 아직 나를 보지 못한다.
        if self.steamed() {
            return;
        }
        let p = self.player.body;
        let ground = self.route.ground(&self.line.map);
        let (left, right) = ground.span();
        for e in &mut self.enemies {
            if e.hp == 0 || (self.route.hushed() && !e.posted) {
                continue;
            }
            match e.motion {
                Motion::Pulled => {
                    e.age = e.age.wrapping_add(1);
                    continue;
                }
                Motion::Held => {
                    e.age += 1;
                    if e.age as u16 >= crate::hook::BREAK_FREE {
                        e.send(Motion::Air, -self.player.face * 6., -4.);
                        continue;
                    }
                    e.body.x = (p.mid() - e.body.w / 2.).clamp(left, right - e.body.w);
                    // 천장이 낮으면 들어 올린 적을 그만큼 내려 든다.
                    e.body.y = p.y - e.body.h - 5.;
                    ground.settle(&mut e.body, &p);
                }
                Motion::Free => {
                    e.juggled = 0;
                    (e.pierced, e.bowl) = (false, false);
                    // 떨어지든, 부딪히든, 갈고리에서 놓이든 다시 설 힘은 없다.
                    if e.doomed {
                        e.hp = 0;
                        continue;
                    }
                    if let Some(shot) = e.tick(p, ground) {
                        self.projectiles.push(shot)
                    }
                }
                _ => {
                    e.age = e.age.wrapping_add(1);
                    e.vy = (e.vy + 0.5).min(18.);
                    let (wall, _, floor) = ground.carry(&mut e.body, vec2(e.vx, e.vy));
                    if wall {
                        e.vx = 0.;
                    }
                    let flaps = e.kind == Kind::Flyer && e.age >= FLAP;
                    if (floor || flaps) && e.motion == Motion::Air {
                        e.stagger();
                        e.vy = 0.;
                        if e.doomed {
                            e.hp = 0;
                        }
                    }
                }
            }
        }
        let mut burst = vec![];
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if e.hp == 0 || !e.flung() {
                continue;
            }
            let b = e.body;
            let landed = ground.stands(&b);
            let slam = e.motion == Motion::Spike && landed;
            let wall = e.vx == 0.;
            let other = self.enemies.iter().enumerate().find_map(|(j, o)| {
                (j != i && o.hp > 0 && o.motion != Motion::Held && o.body.overlaps(b)).then_some(j)
            });
            if !slam && !wall && other.is_none() && !landed {
                continue;
            }
            let e = &mut self.enemies[i];
            let bowl = std::mem::take(&mut e.bowl);
            e.stagger();
            e.vy = 0.;
            e.damage();
            for extra in [slam || wall, bowl] {
                e.hp = e.hp.saturating_sub(extra.into());
            }
            for (j, o) in self.enemies.iter_mut().enumerate() {
                if j == i || o.hp == 0 || o.motion == Motion::Held {
                    continue;
                }
                if (slam
                    && (o.body.mid() - b.mid()).abs() < 106.
                    && (o.body.bottom() - b.bottom()).abs() < 40.)
                    || Some(j) == other
                {
                    o.damage();
                    if bowl {
                        o.hp = o.hp.saturating_sub(1);
                    }
                    if o.light() {
                        o.stagger();
                    }
                }
            }
            self.fight.show(
                if slam {
                    Move::Slam
                } else if other.is_some() {
                    Move::Crash
                } else if wall {
                    Move::Wall
                } else {
                    Move::Throw
                },
                b,
            );
            self.events.push(Event::Hit);
            self.freeze = self.freeze.max(4);
            burst.push(vec2(b.mid(), b.y + b.h / 2.));
        }
        // 도시의 벽돌은 던진 적에 터진다.
        if self.line.ruin.is_none() {
            return;
        }
        for at in burst {
            for bell in self.line.blast(at, 78.) {
                self.line.toll(bell);
            }
        }
    }
    /// 띄우는 베기가 닿을 참이면 먼저 누른 점프를 맡아 두었다가, 닿은 다음 틱에 따라 뛴다.
    /// 띄울 적이 없으면 점프는 늘 누른 틱에 나간다.
    pub(crate) fn chase(&mut self, a: &mut Actions, t: Tuning) {
        let p = &mut self.player;
        let swinging = p.attack_age.is_some_and(|age| age < p.windup(t) + t.active);
        let scoop = p.scoop(t);
        let near = self.enemies.iter().any(|e| {
            e.hp > 0
                && e.light()
                && matches!(e.motion, Motion::Free | Motion::Air)
                && e.phase != Phase::Attack
                && scoop.overlaps(e.body)
        });
        if swinging && near && p.aim < 0 && p.grounded && !p.link && !a.dodge {
            p.leap |= std::mem::take(&mut a.jump);
        } else if std::mem::take(&mut p.leap) {
            a.jump = true;
            p.spring = SPRING;
        }
        // 기다리는 사이 손을 떼었어도 짧은 톡이 낮은 점프가 되지 않는다.
        a.jump_held |= p.spring > 0;
        p.spring = p.spring.saturating_sub(1);
    }
    /// 뜬 적이 옆에 있으면 스틱이 위여도 그쪽으로 벤다. 그림과 맞는 자리가 어긋나지 않는다.
    pub(crate) fn turn_to_foe(&mut self, t: Tuning) {
        let p = &mut self.player;
        if p.attack_age != Some(0) || p.grounded || p.aim >= 0 {
            return;
        }
        let around = p.around(t);
        let side = self
            .enemies
            .iter()
            .filter(|e| {
                e.hp > 0
                    && e.motion == Motion::Air
                    && around.overlaps(e.body)
                    && e.body.bottom() > p.body.y + 12.
            })
            .map(|e| e.body.mid() - p.body.mid())
            .min_by(|a, b| a.abs().total_cmp(&b.abs()));
        if let Some(side) = side.filter(|x| x.abs() > 6.) {
            p.aim = 0;
            p.face = side.signum();
        }
    }
    /// 스틱 없이 피할 때 등 뒤의 적만 때리려 하면, 그 적을 보며 물러난다.
    pub(crate) fn watch_threat(&mut self, a: &Actions) {
        let p = &mut self.player;
        let foes = || self.enemies.iter().filter(|e| e.hp > 0);
        let level = |e: &Enemy| e.body.y < p.body.bottom() && e.body.bottom() > p.body.y;
        let side = |e: &Enemy| (e.body.mid() - p.body.mid()) * p.face;
        // 파고들 때는 누구 앞에서든, 쳐내려 할 때는 곧 칠 적 앞에서만 멈춘다.
        let brace = p.brace;
        let stops = |e: &&Enemy| {
            brace == 0
                || e.parries()
                    && match e.phase {
                        Phase::Tell => e.tell_ticks().saturating_sub(e.age) < brace,
                        _ => !e.contacted,
                    }
        };
        p.leash = foes()
            .filter(|e| level(e) && side(e) > 0.)
            .filter(stops)
            .map(|e| (side(e) - (e.body.w + p.body.w) * 0.5 - 12.).max(0.))
            .fold(f32::INFINITY, f32::min);
        // 덩치 큰 적의 공격이 아직 남았으면 그 속으로 파고들지 않는다.
        p.wary = (p.slips() || p.evade == Evade::Lunge && p.dash > 0)
            && foes().any(|e| {
                e.kind == Kind::Boss
                    && level(e)
                    && side(e) > 0.
                    && e.striking(p.body, self.route.ground(&self.line.map))
            });
        // 위에서 덮치는 적은 그 자리에 서서 받는다.
        let falls = |e: &Enemy| {
            let me = p.body;
            e.pattern == Pattern::Leap
                && faces(p, e)
                && e.due(me, brace, self.route.ground(&self.line.map))
                    .is_some()
        };
        if brace > 0 && foes().any(falls) {
            p.leash = 0.;
        }
        if a.axis.abs() > 0.01 || !p.evades(a) {
            return;
        }
        let near = Aabb::new(p.body.x - 30., p.body.y, p.body.w + 60., p.body.h);
        let (mut ahead, mut behind) = (false, false);
        for e in foes().filter(|e| e.motion == Motion::Free) {
            if e.telegraph()
                .or(e.danger())
                .is_some_and(|r| r.overlaps(near))
            {
                ahead |= side(e) >= 0.;
                behind |= side(e) < 0.;
            }
        }
        if behind && !ahead {
            p.face = -p.face;
        }
    }
    /// 피하며 지나친 적은 돌아서서 파고들며 벤다. 스틱을 아직 밀고 있어도 허공을 베지 않는다.
    pub(crate) fn turn_back(&mut self, t: Tuning) {
        let p = &mut self.player;
        if !p.slips() || p.aim != 0 || !matches!(p.evade, Evade::Ahead | Evade::Carry) {
            return;
        }
        let near = |sign: f32, reach: f32| {
            self.enemies.iter().any(|e| {
                let gap = (e.body.mid() - p.body.mid()) * p.face * sign;
                e.hp > 0
                    && e.motion == Motion::Free
                    && e.body.y < p.body.bottom()
                    && e.body.bottom() > p.body.y
                    && gap > 0.
                    && gap < reach + (e.body.w + p.body.w) * 0.5
            })
        };
        if near(-1., t.reach + t.lunge) && !near(1., t.reach) {
            p.face = -p.face;
            p.lunge(t);
        }
        p.slip = 0;
    }
    pub fn resolve_combat(&mut self, t: Tuning) {
        let ground = self.route.ground(&self.line.map);
        let (left, right) = ground.span();
        let p = &mut self.player;
        let parry =
            !p.dash_cut && p.aim == 0 && p.attack_age.is_some_and(|age| age <= t.windup.min(6));
        let guard = front_guard(p.body, p.face);
        // 앞으로 피하며 쳐내거나, 막 휘두른 검으로 맞부딪친다.
        let deflect = p.brace > 0;
        if parry || deflect {
            for e in &mut self.enemies {
                if e.hp > 0
                    && !e.contacted
                    && e.parries()
                    && faces(p, e)
                    && e.danger().is_some_and(|d| d.overlaps(guard))
                {
                    e.stagger();
                    e.stun(if deflect { DAZE } else { CLASH });
                    if deflect {
                        p.deflected();
                    }
                    self.events.push(Event::Parry);
                    let mid = |b: Aabb| vec2(b.mid(), b.y + b.h * 0.4);
                    let at = (mid(e.body) + mid(p.body)) * 0.5;
                    self.line.events.push(crate::hook::Event::Clang(at));
                    self.freeze = self.freeze.max(if deflect { 6 } else { 9 });
                    self.fight.show(Move::Parry, e.body);
                }
            }
        }
        if let Some(hit) = p.strike(t) {
            let up = p.grounded && p.aim < 0;
            let scoop = p.scoop(t);
            let around = p.around(t);
            for (i, e) in self.enemies.iter_mut().enumerate() {
                let follow = e.motion == Motion::Air && !p.grounded;
                if !(hit.overlaps(e.body)
                    || up && scoop.overlaps(e.body)
                    || follow && around.overlaps(e.body))
                    || matches!(e.motion, Motion::Held | Motion::Pulled)
                    || !e.take_strike(p.attack_id)
                {
                    continue;
                }
                self.echo.shade.struck(p.body, e.body, i);
                self.events.push(Event::Hit);
                self.line.events.push(crate::hook::Event::Hit(
                    vec2(e.body.mid(), e.body.y + e.body.h / 2.),
                    p.chain == 3,
                ));
                self.freeze = self.freeze.max(t.hitstop);
                if p.evade == Evade::Lunge && p.dash > 0 {
                    (p.dash, p.vx) = (0, p.face * 2.);
                }
                if self.weapon == Weapon::Hammer {
                    e.hp = e.hp.saturating_sub(1);
                }
                // 띄운 적은 체력이 다해도 콤보가 끝날 때까지 남았다가, 부딪히거나 떨어지며 쓰러진다.
                // 때리는 중인 적은 뜨지 않으니 그 자리에서 쓰러진다.
                if (up || follow) && e.light() && e.hp == 0 && e.phase != Phase::Attack {
                    e.hp = 1;
                    e.doomed = true;
                }
                // 망치는 한 대로 날린다. 검과 창은 띄운 채로 벤다.
                let juggle = follow
                    && p.aim <= 0
                    && e.light()
                    && self.weapon != Weapon::Hammer
                    && e.juggled + 1 < AIR_HITS;
                if follow {
                    let side = e.body.mid() - p.body.mid();
                    if side.abs() > 6. {
                        p.face = side.signum();
                    }
                    self.fight.show(Move::Follow, e.body);
                }
                if juggle {
                    e.juggled += 1;
                    e.send(Motion::Air, p.face * 0.8, -AIR_POP);
                    p.vy = -AIR_POP;
                    p.jumping = false;
                    p.rising = true;
                    p.link = true;
                    continue;
                }
                if p.aim > 0 && !p.grounded && e.kind != Kind::Dummy {
                    p.vy = -9.;
                    p.jumping = false;
                    p.rising = true;
                    self.fight.show(Move::Bounce, e.body);
                }
                if !e.light() || e.hp == 0 || e.phase == Phase::Attack {
                    continue;
                }
                if up {
                    e.send(Motion::Air, p.face * 0.55, -11.5);
                    p.link = true;
                    self.fight.show(Move::Launch, e.body);
                } else if p.aim > 0 {
                    e.send(Motion::Spike, p.face * 2., 14.);
                } else if p.dash_cut || p.chain == 3 || follow || self.weapon == Weapon::Hammer {
                    e.send(Motion::Thrown, p.face * 14., -5.);
                    if !follow {
                        self.fight.show(Move::Throw, e.body);
                    }
                }
            }
        }
        for enemy in &mut self.enemies {
            // 피하는 몸을 스친 공격은 그것으로 끝난다. 물러난 몸을 돌진이 마저 따라와도 맞지 않는다.
            let brush = Aabb::new(p.body.x - BRUSH, p.body.y, p.body.w + BRUSH * 2., p.body.h);
            // 아직 쳐낼 수 있는 공격은 끝까지 기다린다.
            let waits = p.brace > 0 && enemy.parries() && faces(p, enemy);
            if p.slides(t) && !waits && enemy.danger().is_some_and(|d| d.overlaps(brush)) {
                enemy.contacted = true;
                enemy.slipped |= p.cornered;
            }
            if enemy.hp > 0
                && !enemy.contacted
                && enemy.danger().is_some_and(|d| d.overlaps(p.body))
                && p.hurt_by(enemy.body.mid())
            {
                enemy.contacted = true;
                self.events.push(Event::Hurt);
                self.freeze = self.freeze.max(2);
            }
        }
        self.projectiles.retain_mut(|shot| {
            shot.body.x += shot.vx;
            shot.life = shot.life.saturating_sub(1);
            if !shot.reflected
                && (parry || deflect)
                && shot.vx * p.face < 0.
                && shot.body.overlaps(guard)
            {
                shot.reflected = true;
                shot.vx *= -1.5;
                self.fight.show(Move::Reflect, shot.body);
                self.events.push(Event::Parry);
                self.freeze = self.freeze.max(4);
                if deflect {
                    p.deflected();
                }
            }
            if shot.reflected {
                if let Some(e) = self
                    .enemies
                    .iter_mut()
                    .find(|e| e.hp > 0 && e.body.overlaps(shot.body))
                {
                    e.damage();
                    self.events.push(Event::Hit);
                    return false;
                }
            } else if shot.body.overlaps(p.body) && p.hurt_by(shot.body.mid()) {
                self.events.push(Event::Hurt);
                self.freeze = self.freeze.max(2);
                return false;
            }
            shot.life > 0 && shot.body.x > left && shot.body.x < right && ground.clear(&shot.body)
        });
        if p.hurt == 45 {
            self.drop_grip();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{enemy::Projectile, scene::Scene};
    fn swing(aim: i8) -> Actions {
        Actions {
            attack: true,
            aim,
            ..Default::default()
        }
    }
    fn step(w: &mut World, a: Actions) {
        w.step(a, Tuning::default())
    }
    fn wait(w: &mut World, n: usize) {
        for _ in 0..n {
            step(w, Actions::default())
        }
    }
    fn spar() -> World {
        let mut w = World::new(Scene::Training);
        w.enemies.truncate(2);
        w.enemies[0].body.x = 190.;
        w.enemies[1].body.x = 408.;
        w
    }
    #[test]
    fn launcher_into_jump_and_air_hit_for_all_weapons() {
        for weapon in Weapon::ALL {
            let mut w = spar();
            w.weapon = weapon;
            step(&mut w, swing(-1));
            wait(&mut w, weapon.tune(Tuning::default()).windup as usize);
            assert_eq!(w.enemies[0].motion, Motion::Air);
            step(
                &mut w,
                Actions {
                    jump: true,
                    jump_held: true,
                    attack: true,
                    ..Default::default()
                },
            );
            for _ in 0..15 {
                step(
                    &mut w,
                    Actions {
                        jump_held: true,
                        ..Default::default()
                    },
                );
            }
            assert!(!w.player.grounded);
            assert_ne!(w.fight.seen & (1 << Move::Follow as u32), 0, "{weapon:?}");
        }
    }
    /// 위로 띄우고 따라 뛴 뒤 `gap`틱마다 공격을 누른다.
    fn air_combo(weapon: Weapon, gap: usize) -> World {
        let mut w = spar();
        w.weapon = weapon;
        w.enemies[0].hp = 9;
        step(&mut w, swing(-1));
        wait(&mut w, weapon.tune(Tuning::default()).windup as usize);
        for n in 0..90 {
            let mut a = swing(0);
            a.attack = n % gap == 0;
            a.jump = n == 0;
            a.jump_held = true;
            step(&mut w, a);
            if w.enemies[0].motion == Motion::Thrown {
                break;
            }
        }
        w
    }
    /// 서두르든 박자를 두든, 띄운 적을 땅에 닿기 전에 세 번 베고 세 번째에 날린다.
    #[test]
    fn a_launched_foe_takes_three_air_cuts_and_the_last_throws() {
        for weapon in [Weapon::Sword, Weapon::Spear] {
            for gap in [5, 8, 12, 16, 20] {
                let w = air_combo(weapon, gap);
                assert_eq!(
                    (w.enemies[0].motion, w.enemies[0].hp, w.player.grounded),
                    (Motion::Thrown, 5, false),
                    "{weapon:?} {gap}"
                );
            }
        }
        // 망치는 첫 대에 날린다. 띄우기와 한 대가 저마다 두 배다.
        assert_eq!(air_combo(Weapon::Hammer, 12).enemies[0].hp, 5);
    }
    /// 공중의 세 타는 저마다 다른 그림이다. 마지막 그림은 적을 날리는 그 한 대에만 나온다.
    #[test]
    fn every_air_cut_of_a_combo_shows_its_own_pose() {
        for (weapon, want) in [
            (Weapon::Sword, &[1, 2, 3][..]),
            (Weapon::Spear, &[1, 2, 3]),
            (Weapon::Hammer, &[3]),
        ] {
            for gap in [5, 12, 20] {
                let mut w = spar();
                w.weapon = weapon;
                w.enemies[0].hp = 9;
                step(&mut w, swing(-1));
                wait(&mut w, weapon.tune(Tuning::default()).windup as usize);
                let (mut last, mut shown) = (w.player.attack_id, vec![]);
                for n in 0..90 {
                    let mut a = swing(0);
                    a.attack = n % gap == 0;
                    a.jump = n == 0;
                    a.jump_held = true;
                    step(&mut w, a);
                    if w.player.attack_id != last {
                        last = w.player.attack_id;
                        shown.push(w.line.hero.flurry);
                    }
                    if w.enemies[0].motion == Motion::Thrown {
                        break;
                    }
                }
                assert_eq!(shown, want, "{weapon:?} {gap}");
            }
        }
        // 띄운 적이 없으면 혼자 도는 베기다.
        let mut w = spar();
        for n in 0..8 {
            let mut a = swing(0);
            (a.jump, a.jump_held, a.attack) = (n == 0, true, n == 7);
            step(&mut w, a);
        }
        assert!(!w.player.grounded && w.player.attack_age.is_some());
        assert_eq!(w.line.hero.flurry, 0);
    }
    /// 땅에서 두 번 베고 띄운 순찰자를 공중에서 세 번 더 벤다. 체력이 먼저 다해도 콤보는 끊기지 않는다.
    #[test]
    fn ground_cuts_flow_into_a_launch_and_a_full_air_combo() {
        for weapon in [Weapon::Sword, Weapon::Spear] {
            let mut w = spar();
            w.weapon = weapon;
            w.enemies.truncate(1);
            let (mut launched, mut cuts) = (None, 0);
            for n in 0..150 {
                let up = w.player.chain == 2 && launched.is_none();
                let mut a = swing(if up { -1 } else { 0 });
                a.attack = n % 6 == 0;
                a.jump_held = true;
                let was = w.enemies[0].juggled;
                let e = &w.enemies[0];
                if launched.is_none() && e.motion == Motion::Air {
                    launched = Some(n);
                    a.jump = true;
                }
                step(&mut w, a);
                cuts += u8::from(w.enemies[0].juggled > was);
                if w.enemies[0].motion == Motion::Thrown {
                    cuts += 1;
                    break;
                }
            }
            assert!(launched.is_some_and(|n| n < 60), "{weapon:?} {launched:?}");
            assert_eq!(cuts, AIR_HITS, "{weapon:?}");
            wait(&mut w, 60);
            assert_eq!(w.enemies[0].hp, 0);
        }
    }
    /// 체력이 다한 채 띄우고 따라가지 않으면 떨어지며 쓰러진다.
    #[test]
    fn a_doomed_foe_dies_on_landing() {
        let mut w = spar();
        w.enemies.truncate(1);
        w.enemies[0].hp = 1;
        step(&mut w, swing(-1));
        wait(&mut w, 8);
        assert!(w.enemies[0].hp == 1 && w.enemies[0].motion == Motion::Air);
        wait(&mut w, 70);
        assert_eq!(w.enemies[0].hp, 0);
    }
    /// 체력이 다한 적을 공중에서 붙잡았다가 어떻게 놓아도 다시 일어서지 않는다.
    #[test]
    fn a_doomed_foe_never_stands_up_again() {
        for motion in [
            Motion::Held,
            Motion::Pulled,
            Motion::Thrown,
            Motion::Spike,
            Motion::Air,
        ] {
            let mut w = spar();
            w.enemies.truncate(1);
            w.enemies[0].hp = 1;
            step(&mut w, swing(-1));
            wait(&mut w, 8);
            assert!(w.enemies[0].doomed);
            w.enemies[0].send(motion, 0., 0.);
            let mut stood = 0;
            for _ in 0..200 {
                step(&mut w, Actions::default());
                let e = &w.enemies[0];
                stood += u8::from(e.hp > 0 && e.motion == Motion::Free);
            }
            assert!(stood < 2, "{motion:?}");
            assert_eq!(w.enemies[0].hp, 0, "{motion:?}");
        }
    }
    /// 스틱을 `aim`으로 둔 채 띄우고, 점프하고, 박자대로 벤다. 세 번 베고 날리면 참.
    fn chase(weapon: Weapon, hand: Hand, seed: u32) -> bool {
        let mut r = seed.wrapping_mul(2654435761) | 1;
        let mut roll = |lo: u32, hi: u32| {
            r ^= r << 13;
            r ^= r >> 17;
            r ^= r << 5;
            lo + r % (hi - lo + 1)
        };
        let mut w = spar();
        w.weapon = weapon;
        w.enemies.truncate(1);
        w.enemies[0].hp = 9;
        w.enemies[0].body.x = 172. + roll(0, 40) as f32;
        let jump = roll(hand.jump.0, hand.jump.1);
        let hold = roll(hand.hold.0, hand.hold.1);
        let mut next = 0;
        for n in 0..140 {
            let a = Actions {
                attack: n == next,
                aim: if n == 0 { -1 } else { hand.aim },
                axis: hand.axis,
                jump: n == jump,
                jump_held: (jump..jump + hold).contains(&n),
                ..Default::default()
            };
            if n == next {
                let from = n.max(jump);
                next = from + roll(hand.gap.0, hand.gap.1);
            }
            let cuts = w.enemies[0].juggled;
            step(&mut w, a);
            if w.enemies[0].motion == Motion::Thrown {
                return cuts + 1 == AIR_HITS;
            }
        }
        false
    }
    #[derive(Clone, Copy)]
    struct Hand {
        aim: i8,
        axis: f32,
        jump: (u32, u32),
        /// 점프를 누르고 있는 틱.
        hold: (u32, u32),
        gap: (u32, u32),
    }
    /// 띄우느라 위로 둔 스틱을 놓지 않아도, 앞으로 밀고 있어도 세 번이 이어진다.
    #[test]
    fn a_stick_held_up_still_lands_the_air_combo() {
        let (fast, usual) = (((3, 9), (6, 10)), ((8, 16), (11, 17)));
        // (무기, 손, 스틱을 가만히 둘 때와 앞으로 밀 때 200번에 적어도 몇 번)
        for (weapon, (jump, gap), least) in [
            (Weapon::Sword, fast, [140, 190]),
            (Weapon::Sword, usual, [80, 130]),
            (Weapon::Spear, fast, [190, 190]),
            (Weapon::Spear, usual, [190, 190]),
        ] {
            for aim in [-1, 0] {
                for (axis, least) in [0., 0.7].into_iter().zip(least) {
                    let hand = Hand {
                        aim,
                        axis,
                        jump,
                        hold: (6, 20),
                        gap,
                    };
                    let n = (0..200).filter(|s| chase(weapon, hand, *s)).count();
                    assert!(n >= least, "{weapon:?} {jump:?} {aim} {axis}: {n}");
                }
            }
        }
    }
    /// 때리는 중인 적을 위로 베어 이기면 맞지 않는다.
    #[test]
    fn a_foe_beaten_mid_attack_does_not_hit_back() {
        for weapon in [Weapon::Sword, Weapon::Spear] {
            for wait_for in 0..48 {
                let mut w = spar();
                w.weapon = weapon;
                w.enemies.truncate(1);
                w.enemies[0].body.x = 178.;
                w.enemies[0].hp = 1;
                let mut was = w.player.hp;
                for n in 0..wait_for + 60 {
                    let a = if n == wait_for {
                        swing(-1)
                    } else {
                        Actions::default()
                    };
                    let beaten = w.enemies[0].hp == 0 || w.enemies[0].doomed;
                    step(&mut w, a);
                    if beaten || w.enemies[0].hp == 0 || w.enemies[0].doomed {
                        assert_eq!(w.player.hp, was, "{weapon:?} {wait_for}");
                    }
                    was = w.player.hp;
                }
            }
        }
    }
    /// 먼저 누른 점프는 띄울 적이 앞에 있을 때만 기다린다.
    #[test]
    fn a_jump_waits_only_for_a_launch_about_to_land() {
        for near in [true, false] {
            let mut w = spar();
            w.enemies.truncate(1);
            w.enemies[0].body.x = if near { 190. } else { 700. };
            step(&mut w, swing(-1));
            wait(&mut w, 1);
            step(
                &mut w,
                Actions {
                    jump: true,
                    jump_held: true,
                    ..Default::default()
                },
            );
            assert_eq!(w.player.grounded, near);
            for _ in 0..12 {
                step(
                    &mut w,
                    Actions {
                        jump_held: true,
                        ..Default::default()
                    },
                );
            }
            assert!(!w.player.grounded);
            assert_eq!(w.enemies[0].motion == Motion::Air, near);
        }
    }
    /// 띄우기를 기다리는 점프는 톡 쳐도 길게 누른 것과 똑같이 이어진다.
    #[test]
    fn a_tapped_jump_that_waited_chases_like_a_held_one() {
        for weapon in [Weapon::Sword, Weapon::Spear] {
            for (aim, axis) in [(-1, 0.), (-1, 0.7), (0, 0.), (0, 0.7)] {
                let [tap, held] = [(1, 3), (12, 20)].map(|hold| {
                    let hand = Hand {
                        aim,
                        axis,
                        jump: (2, 5),
                        hold,
                        gap: (8, 13),
                    };
                    (0..200).filter(|s| chase(weapon, hand, *s)).count()
                });
                assert_eq!(tap, held, "{weapon:?} {aim} {axis}");
            }
        }
    }
    /// 기다리지 않은 점프는 톡 치면 전처럼 낮다. 띄울 적이 없을 때도, 이미 띄운 뒤에도 그렇다.
    #[test]
    fn an_ordinary_tap_still_jumps_low() {
        let apex = |near: bool, press: u32, tap: u32| {
            let mut w = spar();
            w.enemies.truncate(1);
            w.enemies[0].body.x = if near { 190. } else { 700. };
            let floor = w.player.body.y;
            let mut top = 0f32;
            for n in 0..press + 60 {
                let a = Actions {
                    attack: n == 0,
                    aim: -1,
                    jump: n == press,
                    jump_held: (press..press + tap).contains(&n),
                    ..Default::default()
                };
                step(&mut w, a);
                top = top.max(floor - w.player.body.y);
            }
            top
        };
        for (near, press) in [(false, 2), (false, 30), (true, 14)] {
            let (tap, held) = (apex(near, press, 2), apex(near, press, 30));
            assert!(tap < 80. && held > 120., "{near} {press}: {tap} {held}");
        }
        // 같은 톡이라도 띄우기를 기다렸다면 높이 뜬다.
        assert!(apex(true, 2, 2) > 110.);
    }
    /// 이어 때리지 않으면 떨어져 처음으로 돌아간다. 공중에 가둬 둘 수 없다.
    #[test]
    fn juggling_ends_on_the_ground() {
        let mut w = air_combo(Weapon::Sword, 200);
        w.enemies.truncate(1);
        assert_eq!(w.enemies[0].motion, Motion::Free);
        assert_eq!(w.enemies[0].juggled, 0);
        assert_eq!(w.enemies[0].hp, 7);
    }
    /// 체력이 다한 적도 마지막 한 대에 날아가, 부딪힌 적까지 때리고 쓰러진다.
    #[test]
    fn the_last_air_cut_sends_a_dying_foe_into_the_next() {
        let mut w = spar();
        w.enemies[1].body.x = 330.;
        let hp = w.enemies[1].hp;
        step(&mut w, swing(-1));
        wait(&mut w, 5);
        for n in 0..90 {
            let mut a = swing(0);
            a.attack = n % 8 == 0 && w.enemies[0].motion == Motion::Air;
            a.jump = n == 0;
            a.jump_held = true;
            // 기다리는 적은 바닥이 아니라 날아오는 길에 둔다.
            w.enemies[1].body.y = w.enemies[0].body.y;
            step(&mut w, a);
        }
        assert_eq!(w.enemies[0].hp, 0);
        assert_eq!(w.enemies[1].hp, hp - 1);
        assert_ne!(w.fight.seen & (1 << Move::Crash as u32), 0);
    }
    #[test]
    fn grab_carry_throw_hits_both_once() {
        let mut w = spar();
        step(&mut w, swing(1));
        assert!(w.holding());
        wait(&mut w, 5);
        step(&mut w, swing(0));
        assert!(!w.holding());
        wait(&mut w, 23);
        assert_eq!(w.fight.last, Move::Crash);
        assert_eq!((w.enemies[0].hp, w.enemies[1].hp), (3, 3));
    }
    #[test]
    fn directional_throws_and_no_boss_grab() {
        let mut w = spar();
        step(&mut w, swing(1));
        step(&mut w, swing(-1));
        assert_eq!(w.enemies[0].motion, Motion::Air);
        let mut w = spar();
        w.enemies[1].body.x = 222.;
        step(&mut w, swing(1));
        step(&mut w, swing(1));
        wait(&mut w, 10);
        assert_eq!(w.fight.last, Move::Slam);
        assert_eq!(w.enemies[1].hp, 3);
        let mut w = World::new(Scene::Boss);
        w.enemies[0].body.x = 190.;
        step(&mut w, swing(1));
        assert!(!w.holding());
        assert_eq!(w.player.aim, 0);
    }
    #[test]
    fn launch_momentum_cannot_cross_wall_or_repeat_wall_hit() {
        let mut w = spar();
        w.player.body.x = 40.;
        w.player.face = -1.;
        w.enemies[0].body.x = 0.;
        step(&mut w, swing(1));
        step(&mut w, swing(0));
        wait(&mut w, 12);
        assert_eq!(w.enemies[0].hp, 2);
        assert_eq!(w.fight.last, Move::Wall);
        assert!(w.enemies[0].body.x >= 0.);
    }
    #[test]
    fn parry_requires_front_and_timing_and_excludes_slam() {
        for (face, age, pattern, success) in [
            (1., 0, Pattern::Swipe, true),
            (-1., 0, Pattern::Swipe, false),
            (1., 9, Pattern::Swipe, false),
            (1., 0, Pattern::Slam, false),
        ] {
            let mut w = spar();
            w.player.face = face;
            let e = &mut w.enemies[0];
            e.pattern = pattern;
            e.phase = Phase::Attack;
            e.age = if pattern == Pattern::Slam { 20 } else { 0 };
            e.face = -1.;
            let a = if age > 0 {
                w.player.attack_age = Some(age);
                Actions::default()
            } else {
                swing(0)
            };
            step(&mut w, a);
            assert_eq!(w.player.hp, if success { 6 } else { 5 });
            assert_eq!(w.fight.last == Move::Parry, success);
        }
    }
    #[test]
    fn reflection_and_interrupted_grip() {
        for attack in [false, true] {
            let mut w = spar();
            w.projectiles.push(Projectile {
                body: Aabb::new(186., 440., 12., 10.),
                vx: -7.,
                life: 40,
                reflected: false,
            });
            step(&mut w, swing(if attack { 0 } else { 1 }));
            if attack {
                assert_eq!(w.fight.last, Move::Reflect);
                assert_eq!(w.enemies[0].hp, 3);
            }
            wait(&mut w, 5);
            assert_eq!(w.player.hp, if attack { 6 } else { 5 });
            assert!(!w.holding());
        }
    }
    /// 감시자의 탄은 선 자리에서는 아무 때나 베어도 안 닿고, 안내대로 뛰어올라 베면 튕긴다.
    #[test]
    fn flyer_shot_is_parried_only_by_jumping_at_it() {
        for weapon in Weapon::ALL {
            for jump in [false, true] {
                let mut parried = 0;
                for wait in 0..60 {
                    let mut w = World::new(Scene::Flyer);
                    w.weapon = weapon;
                    w.player.body.x = 300.;
                    for i in 0..400 {
                        let p = w.player.body;
                        let gap = w.projectiles.first().map(|s| s.body.mid() - p.mid());
                        let near = |d: f32| gap.is_some_and(|g| (0.0..d).contains(&g));
                        let a = Actions {
                            jump: jump && w.player.grounded && near(150.),
                            jump_held: true,
                            attack: if jump {
                                !w.player.grounded && near(70.)
                            } else {
                                i % 60 == wait
                            },
                            ..Default::default()
                        };
                        step(&mut w, a);
                        if w.fight.last == Move::Reflect {
                            parried += 1;
                            break;
                        }
                    }
                }
                assert_eq!(parried, if jump { 60 } else { 0 }, "{weapon:?}");
            }
        }
    }
    #[test]
    fn downward_strike_rebounds() {
        let mut w = spar();
        w.player.body.x = 194.;
        w.player.body.y = 350.;
        w.player.grounded = false;
        step(&mut w, swing(1));
        wait(&mut w, 5);
        assert!(w.player.vy < 0.);
    }
    #[test]
    fn each_weapon_can_open_latch_without_echo() {
        for weapon in Weapon::ALL {
            let mut w = World::new(Scene::EchoGate);
            w.weapon = weapon;
            for _ in 0..160 {
                if w.player.body.x > 570. {
                    break;
                }
                step(
                    &mut w,
                    Actions {
                        axis: 1.,
                        ..Default::default()
                    },
                );
            }
            for i in 0..38 {
                step(
                    &mut w,
                    Actions {
                        jump: i == 0,
                        jump_held: true,
                        attack: i == 10,
                        aim: 1,
                        ..Default::default()
                    },
                );
            }
            assert!(w.route.gate, "{weapon:?}");
            assert_eq!(w.echo.uses, 0);
        }
    }
}
