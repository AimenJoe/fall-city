//! Fixed-tick combat. Only the live player's inputs can initiate a technique.
use crate::{
    collision::Aabb,
    enemy::{Enemy, Kind, Pattern, Phase},
    input::Actions,
    tuning::Tuning,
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
}
#[derive(Default)]
pub struct Fight {
    pub last: Move,
    pub timer: u8,
    pub seen: u32,
    pub x: f32,
    pub y: f32,
}
impl Fight {
    pub(crate) fn show(&mut self, m: Move, b: Aabb) {
        self.timer = 43;
        self.last = m;
        self.seen |= 1 << m as u32;
        self.x = b.mid();
        self.y = b.y + b.h * 0.5;
    }
}
impl Enemy {
    pub(crate) fn light(&self) -> bool {
        self.kind.spec().light
    }
    fn stagger(&mut self) {
        self.phase = Phase::Stagger;
        self.age = 0;
        self.vx = 0.;
        self.motion = Motion::Free;
    }
    pub(crate) fn send(&mut self, m: Motion, vx: f32, vy: f32) {
        self.stagger();
        self.motion = m;
        self.vx = vx;
        self.vy = vy;
    }
    pub fn flung(&self) -> bool {
        matches!(self.motion, Motion::Thrown | Motion::Spike)
    }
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
        let p = self.player.body;
        let ground = self.route.ground(&self.line.map);
        let (left, right) = ground.span();
        for e in &mut self.enemies {
            if e.hp == 0 {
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
                    if floor && e.motion == Motion::Air {
                        e.stagger();
                        e.vy = 0.;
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
            e.stagger();
            e.vy = 0.;
            e.damage();
            if slam || wall {
                e.hp = e.hp.saturating_sub(1);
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
    pub fn resolve_combat(&mut self, t: Tuning) {
        let ground = self.route.ground(&self.line.map);
        let (left, right) = ground.span();
        let p = &mut self.player;
        let parry =
            !p.dash_cut && p.aim == 0 && p.attack_age.is_some_and(|age| age <= t.windup.min(6));
        let guard = Aabb::new(
            if p.face > 0. {
                p.body.mid()
            } else {
                p.body.mid() - 50.
            },
            p.body.y - 4.,
            50.,
            p.body.h + 8.,
        );
        if parry {
            for e in &mut self.enemies {
                if e.hp > 0
                    && !e.contacted
                    && e.pattern != Pattern::Slam
                    && (e.body.mid() - p.body.mid()) * p.face > 0.
                    && e.danger().is_some_and(|d| d.overlaps(guard))
                {
                    e.stagger();
                    self.events.push(Event::Parry);
                    self.freeze = self.freeze.max(5);
                    self.fight.show(Move::Parry, e.body);
                }
            }
        }
        if let Some(hit) = p.strike(t) {
            let up = p.grounded && p.aim < 0;
            let scoop = Aabb::new(
                if p.face > 0. {
                    p.body.mid()
                } else {
                    p.body.mid() - t.reach - 14.
                },
                p.body.y,
                t.reach + 14.,
                p.body.h,
            );
            for e in &mut self.enemies {
                let follow = e.motion == Motion::Air && !p.grounded;
                if !(hit.overlaps(e.body) || up && scoop.overlaps(e.body))
                    || matches!(e.motion, Motion::Held | Motion::Pulled)
                    || !e.take_strike(p.attack_id)
                {
                    continue;
                }
                self.events.push(Event::Hit);
                self.line.events.push(crate::hook::Event::Hit(
                    vec2(e.body.mid(), e.body.y + e.body.h / 2.),
                    p.chain == 3,
                ));
                self.freeze = self.freeze.max(t.hitstop);
                if self.weapon == Weapon::Hammer {
                    e.hp = e.hp.saturating_sub(1);
                }
                if follow {
                    self.fight.show(Move::Follow, e.body);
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
            if !shot.reflected && parry && shot.vx * p.face < 0. && shot.body.overlaps(guard) {
                shot.reflected = true;
                shot.vx *= -1.5;
                self.fight.show(Move::Reflect, shot.body);
                self.events.push(Event::Parry);
                self.freeze = self.freeze.max(4);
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
