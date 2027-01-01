//! The room owns health, collision and saves. The tether owns aim, flight,
//! tension and the articulated CEL pose. Both advance on the same clock.
use super::*;
fn shifted(b: crate::collision::Aabb, d: Vec2) -> crate::collision::Aabb {
    crate::collision::Aabb::new(b.x + d.x, b.y + d.y, b.w, b.h)
}
use crate::{
    combat::{Motion, Weapon},
    enemy::{Enemy, Phase},
    input::Actions,
    player::Player,
    route::Route,
    tuning::{Tuning, AIR_HITS},
    world::World,
};

impl Stage {
    pub fn street() -> Self {
        let mut s =
            Self::with(&("........................\n".repeat(12) + "########################"));
        // Overhead cables are one-way targets, never invisible solid ceilings.
        for x in 0..24 {
            s.map.set(Cell(x, 4), Tile::Plank);
        }
        s
    }
    /// 문 없이 이어진 도시. 들어설 때 한 번 다 읽고, 안에서는 다시 읽지 않는다.
    pub fn city() -> Self {
        let mut s = Self::with(include_str!("open.txt"));
        s.foes.clear();
        s.ruin = Some(super::crumble::Ruin::new(&s.map));
        s
    }
    /// 발치에 가까이 온 종.
    pub fn bell_near(&self, body: crate::collision::Aabb) -> Option<usize> {
        let mid = vec2(body.mid(), body.y + body.h * 0.5);
        self.bells
            .iter()
            .position(|b| (b.at - mid).abs().cmplt(vec2(46., 50.)).all())
    }
    /// 지도에 적힌 자리의 적. 게와 뛰는 것을 번갈아 세우고, 틈 위에는 나는 것을 띄운다.
    pub fn dwellers(&self) -> Vec<Enemy> {
        let kinds = [crate::enemy::Kind::Patrol, crate::enemy::Kind::Leaper];
        let foot = self.map.crabs.iter().chain(&self.map.guards);
        foot.enumerate()
            .map(|(i, &p)| Enemy::at(kinds[i % 2], p))
            .chain(
                self.map
                    .flyers
                    .iter()
                    .map(|&p| Enemy::at(crate::enemy::Kind::Flyer, p)),
            )
            .collect()
    }
    /// 방금 놓인 자리에서 그림이 끌려오지 않게 한다.
    pub fn start(&mut self, p: &Player) {
        self.hero.at = vec2(p.body.mid() - BODY.x / 2., p.body.bottom() - BODY.y);
        self.hero.was = self.hero.at;
    }
    pub fn toll(&mut self, i: usize) {
        if !std::mem::replace(&mut self.bells[i].rung, true) {
            self.events.push(Event::Bell(self.bells[i].at));
        }
    }
    /// 바닥 없는 하늘. 첫 화면에 매달린 몸이 허공에 그림자를 드리우지 않는다.
    pub fn sky() -> Self {
        let mut s = Self::street();
        for x in 0..24 {
            s.map.set(Cell(x, 12), Tile::Air);
        }
        // 첫 화면에는 가로줄이 그려지지 않는다. 한 칸을 비워 바늘이 처진 줄이 아니라 기둥에 걸리게 한다.
        s.map.set(Cell(0, 4), Tile::Air);
        s
    }
    fn project(&mut self, p: &Player, enemies: &[Enemy], route: &Route) {
        let h = &mut self.hero;
        h.at = vec2(p.body.mid() - BODY.x / 2., p.body.bottom() - BODY.y);
        h.v = vec2(p.vx, p.vy);
        h.face = p.face;
        h.hp = p.hp;
        h.ground = p.grounded;
        h.hurt = p.hurt;
        h.holding = None;
        self.ledge = route.ledge();
        for y in 0..if route.room.open() { 0 } else { 12 } {
            self.map.set(
                Cell(17, y),
                if route.room == crate::route::Room::F && !route.gate && route.chime == 0 {
                    Tile::Stone
                } else if y == 4 {
                    Tile::Plank
                } else {
                    Tile::Air
                },
            );
        }
        let ground = route.ground(&self.map);
        self.foes.truncate(enemies.len());
        for (i, e) in enemies.iter().enumerate() {
            let foot = vec2(e.body.mid(), e.body.bottom());
            let light = e.light();
            let wings = e.kind == crate::enemy::Kind::Flyer;
            let kind = if light || wings {
                Kind::Crab
            } else {
                Kind::Guard
            };
            if i == self.foes.len() {
                self.foes.push(Foe::new(kind, foot));
            }
            let f = &mut self.foes[i];
            f.kind = kind;
            f.wings = wings;
            f.at = foot - f.size() * vec2(0.5, 1.);
            f.face = e.face;
            f.v = vec2(e.vx, e.vy);
            f.ground = ground.stands(&e.body);
            f.age = e.age.into();
            f.mood = if e.hp == 0 || e.kind == crate::enemy::Kind::Dummy {
                Mood::Dead
            } else if e.motion == Motion::Held {
                h.holding = Some(i);
                Mood::Held
            } else if e.motion == Motion::Pulled {
                Mood::Pulled
            } else if e.flung() {
                Mood::Flung
            } else {
                match e.phase {
                    Phase::Tell => Mood::Tell,
                    Phase::Attack => Mood::Strike,
                    Phase::Recover => Mood::Rest,
                    Phase::Stagger => Mood::Stunned,
                    _ => Mood::Walk,
                }
            };
        }
    }
    /// 한 틱을 마친 모습. 규칙이 스스로 적으므로 시험도 게임과 같은 상태를 본다.
    pub(crate) fn dress(&mut self, enemies: &[Enemy], freeze: u8) {
        self.freeze = freeze;
        for (f, e) in self.foes.iter_mut().zip(enemies) {
            f.dress(e);
        }
    }
    /// 맞고 때린 멈춤 동안. 아무것도 움직이지 않는다.
    pub(crate) fn hold(&mut self, freeze: u8) {
        self.freeze = freeze.max(1);
        self.hero.was = self.hero.at;
        for f in &mut self.foes {
            f.was = f.at;
        }
    }
    pub fn sync(
        &mut self,
        p: &Player,
        enemies: &[Enemy],
        route: &Route,
        weapon: Weapon,
        t: Tuning,
    ) {
        self.weapon = weapon;
        self.project(p, enemies, route);
        let h = &mut self.hero;
        h.chain = p.chain;
        if h.attack != p.attack_id {
            h.attack = p.attack_id;
            h.flurry = flurry(p, enemies, weapon, t);
        } else if p.grounded && p.aim == 0 && !h.rolls() {
            // 내려앉아 선 몸이 다시 뜨면 그 몸에서 이어 벤다.
            h.flurry = h.flurry.max(1);
        }
        h.swing_dir = if p.aim == 0 {
            vec2(p.face, 0.)
        } else {
            vec2(0., p.aim as f32)
        };
        // Keep each weapon's actual hit window aligned with the painted arc.
        h.swing = p.attack_age.map(|age| {
            let wind = p.windup(t);
            if age < wind {
                age * h.windup() / wind
            } else if age < wind + t.active {
                h.windup() + (age - wind) * T.active / t.active
            } else {
                let end = h.windup() + T.active;
                end + (age - wind - t.active) * (h.duration() - end) / p.recovery(t)
            }
        });
    }
}
/// 이번에 베기 시작한 칼을 공중에서 보일 타. 띄운 적의 몇 번째인가를 따르고, 마지막 타는 적을 날린다.
/// 판정과 같은 네모로 보되, 칼이 나가는 동안 적이 들어올 만큼 넓게 본다.
fn flurry(p: &Player, enemies: &[Enemy], weapon: Weapon, t: Tuning) -> u8 {
    if p.tethered || p.aim > 0 {
        return 0;
    }
    if p.grounded {
        return if p.aim < 0 { 2 } else { p.chain.max(1) };
    }
    let b = p.around(t);
    let around = crate::collision::Aabb::new(b.x - 40., b.y - 40., b.w + 80., b.h + 80.);
    let up = enemies
        .iter()
        .filter(|e| e.motion == Motion::Air && e.light() && around.overlaps(e.body))
        .map(|e| e.juggled + 1)
        .max();
    match (up, weapon) {
        (None, _) => 0,
        // 망치는 첫 대에 날린다.
        (_, Weapon::Hammer) => AIR_HITS,
        (Some(n), _) => n.min(AIR_HITS),
    }
}
impl World {
    /// 도시가 부서지고 무너지는 한 틱. 몸과 적과 줄이 모두 움직인 뒤에 부른다.
    pub fn crumble(&mut self, t: Tuning) {
        let shelter = self.unarmed();
        let s = &mut self.line;
        let Some(mut ruin) = s.ruin.take() else {
            return;
        };
        for q in &mut s.slabs {
            q.was = q.at;
        }
        // 되짚거나 쓰러지는 몸은 아무것도 딛지 않는다. 그동안에도 돌은 마저 떨어진다.
        let away = self.echo.rewind().is_some() || s.hero.down > 0;
        if let Some(b) = self.player.strike(t).filter(|_| !away) {
            s.carve();
            let edge = Map::cover(vec2(b.x, b.y), vec2(b.w, b.h));
            if let Some(c) = edge.into_iter().find(|&c| s.map.get(c) == Tile::Crack) {
                s.collapse(c);
            }
        }
        let echo = &self.echo;
        let blow = ruin.tick(s, away, shelter, &|a, b| echo.passes(a, b));
        let blow = blow.with(s.slabs_fall());
        s.ruin = Some(ruin);
        for i in blow.rung {
            s.toll(i);
        }
        for i in blow.crushed {
            let e = &mut self.enemies[i];
            if e.hp > 0 {
                e.hp = 0;
                s.events.push(Event::Burst(s.foes[i].mid(), !e.light()));
            }
        }
        let p = &mut self.player;
        if blow.hurt.is_some_and(|at| p.hurt_by(at.x)) {
            s.rope = Rope::Idle;
            self.events.push(crate::world::Event::Hurt);
            self.freeze = self.freeze.max(4);
        } else if let Some(v) = blow.toss {
            p.lift(v);
        }
        self.freeze = self.freeze.max(std::mem::take(&mut self.line.freeze));
        self.unbury();
    }
    /// 돌무더기가 덮쳤거나, 되짚어 간 자리가 막혔으면 가장 가까운 빈자리로 꺼낸다.
    pub fn unbury(&mut self) {
        let s = &mut self.line;
        let b = &mut self.player.body;
        if s.ruin.is_none() {
            return;
        }
        let at = vec2(b.mid() - BODY.x / 2., b.bottom() - BODY.y);
        if s.map.free(at, BODY) {
            return;
        }
        s.hero.at = at;
        s.unstick();
        b.x = s.hero.at.x + (BODY.x - b.w) / 2.;
        b.y = s.hero.at.y + BODY.y - b.h;
    }
    /// 화면 한 장만큼 갈고리의 손을 읽고, 그동안 세상이 갈 시간을 돌려준다.
    pub fn heed(&mut self, a: &Actions, dt: f32, cut: bool) -> f32 {
        self.route.rest_look(a.vertical);
        if cut {
            self.pending.hook = false;
        }
        let still = self.freeze > 0;
        // 빌린 것은 앞으로만 쏜다(`lesson_input`). 눌러도 겨누느라 느려지지 않는다.
        let own = self.route.chapter.permits(4);
        self.line.heed(a.lean, a.hook_held && own, dt, cut, still)
    }
    /// 앞 틱과 이번 틱 사이의 어디를 그릴까. 제 속도에서는 늘 이번 틱(1)이고, 느려진 만큼만 사이를 잇는다.
    /// 멈춘 동안과 멈춤이 막 풀린 때에는 지난 자리로 되돌아가지 않는다.
    pub fn alpha(&self, part: f32) -> f32 {
        if self.freeze > 0 || self.halted {
            1.
        } else {
            1. - self.line.focus.depth() * (1. - part.clamp(0., 1.))
        }
    }
    /// 틱 사이를 이은 몸과 적과 탄. 그리기만 쓴다.
    pub fn seen_body(&self, alpha: f32) -> crate::collision::Aabb {
        let d = (self.line.hero.at - self.line.hero.was) * (alpha - 1.);
        shifted(self.player.body, d)
    }
    pub fn seen_enemies(&self, alpha: f32) -> Vec<Enemy> {
        let mut all = self.enemies.clone();
        for (e, f) in all.iter_mut().zip(&self.line.foes) {
            e.body = shifted(e.body, (f.at - f.was) * (alpha - 1.));
        }
        all
    }
    pub fn tether(&mut self, a: &mut Actions) {
        let s = &mut self.line;
        s.events.clear();
        // The last tick left its hit stop here for display. Only new rope impacts can stop time.
        s.freeze = 0;
        let p = &mut self.player;
        s.project(p, &self.enemies, &self.route);
        let fire = s.trigger(&Input {
            stick: a.lean,
            hook: a.hook,
            hook_held: a.hook_held,
            #[cfg(test)]
            jump: false,
            #[cfg(test)]
            jump_held: false,
            #[cfg(test)]
            attack: false,
        });
        s.hero.was = s.hero.at;
        s.hero.thrown = s.hero.thrown.saturating_sub(1);
        for f in &mut s.foes {
            f.was = f.at;
        }
        let yanking = matches!(s.rope, Rope::Yank { .. });
        // 회피하거나 맞은 동안에는 줄을 못 건다. 그 사이의 누름은 버리지 않고 풀릴 때까지 받아 둔다.
        let busy = a.dodge || a.echo || p.dash > 0 || p.hurt > 40;
        if (a.dodge || a.echo) && !a.hook {
            // 몸을 빼는 것이 먼저다. 겨누던 것은 쏘지 않고 거두고, 시간도 바로 돌아온다.
            s.focus.cancel();
            s.hero.hook_buffer = 0;
        } else if fire {
            s.hero.hook_aim = s.stick;
            s.hero.hook_buffer = T.buffer;
        } else if !yanking && !busy {
            s.hero.hook_buffer = s.hero.hook_buffer.saturating_sub(1);
        }
        // 겨누는 동안 스틱은 겨누기만 한다. 몸과 줄과 시선은 하던 대로 둔다.
        let rest = s.resting();
        if rest {
            a.axis = 0.;
            a.vertical = 0;
            if s.stick.x.abs() > 0.2 && p.attack_age.is_none() && p.dash == 0 {
                p.face = s.stick.x.signum();
                s.hero.face = p.face;
            }
        }
        if busy {
            s.rope = Rope::Idle;
        } else {
            let live = s.stick;
            let shot = s.hero.hook_buffer > 0 && !yanking;
            if shot {
                p.cancel();
                a.attack = false;
                s.stick = s.hero.hook_aim;
            }
            let hung = s.hanging();
            s.hooks_tick(if rest { Vec2::ZERO } else { live });
            s.stick = live;
            // 날아가는 동안이나 걸리는 틱에 누른 점프가 새 줄을 놓게 하지 않는다.
            if hung && s.hanging() && a.jump {
                s.release(true);
                s.drops += 1;
                p.cancel();
                a.jump = false;
                p.grounded = false;
                p.coyote = 0;
                p.rising = true;
            }
            if s.hanging() {
                s.tension();
                p.rising = true;
            }
            p.vx = s.hero.v.x;
            p.vy = s.hero.v.y;
            if shot {
                p.face = s.hero.face;
            }
            self.freeze = self.freeze.max(std::mem::take(&mut s.freeze));
        }
        p.tethered = s.hanging();
        let ground = self.route.ground(&s.map);
        for (i, e) in self.enemies.iter_mut().enumerate() {
            let f = &s.foes[i];
            if matches!(s.rope, Rope::Yank { foe, .. } if foe == i) {
                if e.motion != Motion::Pulled {
                    e.send(Motion::Pulled, 0., 0.);
                }
                let (left, right) = ground.span();
                e.body.x = (f.mid().x - e.body.w / 2.).clamp(left, right - e.body.w);
                e.body.y = f.at.y + f.size().y - e.body.h;
                ground.settle(&mut e.body, &p.body);
            } else if e.motion == Motion::Pulled {
                if s.hero.holding == Some(i) {
                    e.send(Motion::Held, 0., 0.);
                    self.fight.show(crate::combat::Move::Grip, e.body);
                } else {
                    // 다 끌려온 나는 적은 살짝 떠올라 검을 기다린다. 도중에 놓친 적은 그대로 떨어진다.
                    e.send(Motion::Air, f.v.x, f.v.y);
                    e.reeled = f.v.y < 0.;
                    if f.v.y < 0. && !p.grounded {
                        p.jumping = false;
                        p.rising = true;
                        p.link = true;
                    }
                }
            } else if e.motion == Motion::Held && f.mood == Mood::Flung {
                e.send(Motion::Thrown, f.v.x, f.v.y);
                self.fight.show(crate::combat::Move::Throw, e.body);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Scene;
    fn tick(w: &mut World, a: Actions) {
        w.step(a, Tuning::default());
    }
    fn fire() -> Actions {
        Actions {
            hook: true,
            ..Default::default()
        }
    }
    /// 앞 위로 겨눠 톡 친다.
    fn fire_up() -> Actions {
        Actions {
            lean: vec2(0.72, -0.69),
            ..fire()
        }
    }
    #[test]
    fn first_room_swing_release_and_exit() {
        let mut w = World::new(Scene::Explore);
        tick(&mut w, fire_up());
        for _ in 0..25 {
            tick(&mut w, Default::default());
        }
        assert!(w.line.hanging() && !w.player.grounded);
        assert_eq!(w.player.dash, 0);
        assert_eq!(w.echo.uses, 0);
        tick(
            &mut w,
            Actions {
                jump: true,
                ..Default::default()
            },
        );
        assert!(!w.line.hanging() && w.player.vy < 0.);
        for _ in 0..270 {
            tick(
                &mut w,
                Actions {
                    axis: 1.,
                    ..Default::default()
                },
            );
            if w.route.room == crate::route::Room::B {
                break;
            }
        }
        assert_eq!(w.route.room, crate::route::Room::B);
        assert_eq!(w.line.rope, Rope::Idle);
        assert_eq!(w.line.hero.at.x + 15., w.player.body.mid());
    }
    /// 매달리거나 겨누거나 적을 쥔 채 쓰러져도 줄과 적은 그 틱에 놓이고 시간은 제 속도로 간다.
    #[test]
    fn a_fall_lets_go_of_everything_at_once() {
        let aim = |first| Actions {
            hook: first,
            hook_held: true,
            ..Default::default()
        };
        for case in 0..3 {
            let mut w = World::new(Scene::Explore);
            match case {
                0 | 1 => {
                    let up = Actions {
                        lean: vec2(0.72, -0.69),
                        ..fire()
                    };
                    tick(&mut w, up);
                    for _ in 0..25 {
                        tick(&mut w, Default::default());
                    }
                    assert!(w.line.hanging());
                    for i in 0..case * 20 {
                        tick(&mut w, aim(i == 0));
                    }
                    assert_eq!(w.line.focus.aiming(), case == 1);
                }
                _ => {
                    w = World::new(Scene::Patrol);
                    w.route = crate::route::Route::new(crate::route::Room::B);
                    w.enemies[0].body.x = w.player.body.x + 130.;
                    tick(&mut w, fire());
                    for _ in 0..40 {
                        if w.enemies[0].motion == Motion::Held {
                            break;
                        }
                        tick(&mut w, Default::default());
                    }
                    assert_eq!(w.enemies[0].motion, Motion::Held);
                }
            }
            w.player.hp = 1;
            w.player.hurt = 0;
            w.projectiles.push(crate::enemy::Projectile {
                body: w.player.body,
                vx: 0.,
                life: 9,
                reflected: false,
            });
            let stays = w.player.body;
            while w.player.hp > 0 {
                tick(&mut w, aim(false));
            }
            while w.line.hero.down == 0 {
                w.heed(&aim(false), 1. / 60., false);
                tick(&mut w, aim(false));
            }
            for left in (1..=crate::tuning::FALL).rev() {
                assert_eq!((w.line.hero.down, w.player.hp), (left, 0));
                assert_eq!(w.line.rope, Rope::Idle);
                assert_eq!(w.line.hero.holding, None);
                assert!(!w.player.tethered && !w.line.focus.aiming());
                assert_eq!(w.heed(&aim(false), 1. / 60., false), 1. / 60.);
                assert!((w.player.body.x - stays.x).abs() < 20.);
                // 이미 쥔 채로 누르고 있던 손도, 새로 누른 손도 시간을 늦추지 못한다.
                tick(&mut w, aim(left % 7 == 0));
            }
            assert_eq!((w.line.hero.down, w.player.hp, w.route.deaths), (0, 6, 1));
            assert!(!w.line.focus.aiming());
        }
    }
    #[test]
    fn a_hook_does_not_bypass_the_belfry_or_outlive_recall() {
        let mut w = World::new(Scene::EchoGate);
        for i in 0..160 {
            tick(
                &mut w,
                Actions {
                    axis: 1.,
                    lean: Vec2::X,
                    hook: i % 40 == 0,
                    ..Default::default()
                },
            );
            assert!(w.player.body.right() <= crate::route::GATE.x);
            assert!(!w.route.gate);
        }
        tick(
            &mut w,
            Actions {
                echo: true,
                ..Default::default()
            },
        );
        assert_eq!(w.echo.uses, 1);
        assert_eq!(w.line.rope, Rope::Idle);
    }
    #[test]
    fn airborne_cut_and_dodge_breakout() {
        let mut w = World::new(Scene::Explore);
        tick(&mut w, fire_up());
        for _ in 0..23 {
            tick(&mut w, Default::default());
        }
        tick(
            &mut w,
            Actions {
                attack: true,
                aim: 1,
                ..Default::default()
            },
        );
        assert!(w.line.hanging());
        assert_eq!(w.line.hero.swing_dir, Vec2::Y);
        for _ in 0..23 {
            tick(&mut w, Default::default());
        }
        tick(
            &mut w,
            Actions {
                dodge: true,
                ..Default::default()
            },
        );
        assert_eq!(w.line.rope, Rope::Idle);
        assert!(w.player.dash > 0);
    }
    #[test]
    fn hit_stop_expires_with_the_presentation_clock_running() {
        let mut w = World::new(Scene::Dummy);
        w.player.body.x = 275.;
        let advance = |w: &mut World, attack| {
            tick(
                w,
                Actions {
                    attack,
                    ..Default::default()
                },
            );
        };
        for n in 0..15 {
            advance(&mut w, n == 0);
            if w.enemies[0].hp < 99 {
                break;
            }
        }
        assert_eq!(w.enemies[0].hp, 98);
        assert!(w.freeze > 0);
        let hit = w.ticks;
        for _ in 0..60 {
            advance(&mut w, false);
        }
        assert!(w.ticks - hit > 50, "advanced {}", w.ticks - hit);
    }

    #[test]
    fn interrupted_yank_lands_inside_the_room() {
        for delay in 0..=3 {
            for dodge in [true, false] {
                let mut w = World::new(Scene::Patrol);
                w.enemies[0].body.x = 370.;
                tick(&mut w, fire());
                for _ in 0..30 {
                    if w.enemies[0].motion == Motion::Pulled {
                        break;
                    }
                    tick(&mut w, Default::default());
                }
                let start = w.ticks;
                for _ in 0..15 {
                    if w.ticks == start + delay && w.freeze == 0 {
                        break;
                    }
                    tick(&mut w, Default::default());
                }
                assert_eq!(w.ticks, start + delay);
                assert_eq!(w.enemies[0].motion, Motion::Pulled);
                if !dodge {
                    assert!(w.player.hurt_by(370.));
                }
                tick(
                    &mut w,
                    Actions {
                        dodge,
                        ..Default::default()
                    },
                );
                assert_ne!(w.enemies[0].motion, Motion::Pulled);
                for _ in 0..30 {
                    let b = w.enemies[0].body;
                    assert!(
                        b.x >= 0. && b.right() <= 960. && b.bottom() <= 480.,
                        "delay {delay} dodge {dodge} foot {}",
                        b.bottom()
                    );
                    tick(&mut w, Default::default());
                }
                assert_eq!(w.enemies[0].body.bottom(), 480.);
            }
        }
    }

    #[test]
    fn market_yank_throw_or_escape() {
        for throw in [true, false] {
            let mut w = World::new(Scene::Patrol);
            w.enemies[0].body.x = 370.;
            tick(&mut w, fire());
            for _ in 0..40 {
                tick(&mut w, Default::default());
                if w.holding() {
                    break;
                }
            }
            assert!(w.holding());
            while w.enemies[0].age < 107 {
                tick(&mut w, Default::default());
                assert!(w.holding());
            }
            tick(&mut w, if throw { fire() } else { Default::default() });
            assert!(!w.holding());
            assert_eq!(w.line.throws, u32::from(throw));
            assert_eq!(w.enemies[0].flung(), throw);
        }
    }
    #[test]
    fn three_buffered_cuts_align_with_painted_frames() {
        for weapon in crate::combat::Weapon::ALL {
            let mut w = World::new(Scene::Explore);
            w.weapon = weapon;
            let t = weapon.tune(Tuning::default());
            for n in 1..=3 {
                tick(
                    &mut w,
                    Actions {
                        attack: true,
                        ..Default::default()
                    },
                );
                for _ in 0..30 {
                    let p = &w.player;
                    let h = &w.line.hero;
                    if p.chain == n {
                        let age = h.swing.unwrap();
                        assert_eq!(
                            p.strike(t).is_some(),
                            age >= h.windup() && age < h.windup() + T.active
                        );
                        if p.attack_age == Some(p.windup(t) + t.active) {
                            break;
                        }
                    }
                    tick(&mut w, Default::default());
                }
                assert_eq!(w.line.hero.chain, n);
            }
        }
    }
}
