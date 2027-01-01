use crate::{
    collision::Aabb,
    enemy::{Enemy, Projectile},
    input::Actions,
    player::Player,
    scene::Scene,
    tuning::Tuning,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Hit,
    Hurt,
    Parry,
    Win,
    Lift,
    Unlock,
    /// 잔상으로 되돌아가기 시작했다.
    Rewind,
}
pub const TERRAIN: [Aabb; 3] = [
    Aabb::new(0., 480., 960., 60.),
    Aabb::new(-20., 0., 20., 540.),
    Aabb::new(960., 0., 20., 540.),
];
pub struct World {
    pub line: crate::hook::Stage,
    pub visited: u16,
    pub echo: crate::echo::Echo,
    pub route: crate::route::Route,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub freeze: u8,
    /// 맞고 때린 멈춤이 끝났지만 다음 틱이 아직 오지 않았다.
    pub(crate) halted: bool,
    pub events: Vec<Event>,
    pub ticks: u64,
    pub(crate) pending: Actions,
    pub cleared: bool,
    pub weapon: crate::combat::Weapon,
    pub fight: crate::combat::Fight,
    pub training: bool,
    pub tow: crate::tow::Tow,
}
impl World {
    pub fn new(scene: Scene) -> Self {
        let spec = scene.spec();
        let mut player = Player::new();
        if let Some(x) = spec.start {
            player.body.x = x;
        }
        let mut w = Self {
            line: crate::hook::Stage::street(),
            route: crate::route::Route::new(spec.room),
            visited: if scene == Scene::Explore {
                1 << spec.room as u16
            } else {
                0
            },
            echo: Default::default(),
            player,
            enemies: Enemy::squad(spec.foes),
            projectiles: vec![],
            freeze: 0,
            halted: false,
            events: vec![],
            ticks: 0,
            pending: Actions::default(),
            cleared: false,
            weapon: Default::default(),
            fight: Default::default(),
            training: scene == Scene::Training,
            tow: Default::default(),
        };
        if spec.room.open() {
            w.enter(spec.room, 0.);
        }
        w
    }
    /// 몸에서 그 아래 첫 바닥이나 발판까지의 높이. 가로줄은 지나 떨어진다. 바닥이 없으면 끝없이 깊다.
    fn drop(&self) -> f32 {
        use crate::hook::{Cell, Tile, TILE};
        let b = self.player.body;
        let (foot, map) = (b.bottom(), &self.line.map);
        let columns = (b.x / TILE).floor() as i32..(b.right() / TILE).ceil() as i32;
        let first = ((foot - 1.) / TILE).ceil() as i32;
        // 도시에서는 널빤지도 눕는 바닥이다.
        let open = self.route.room.open();
        let lies = |t: Tile| t.blocks() || open && t == Tile::Plank;
        let floor = (first..map.h).find(|y| columns.clone().any(|x| lies(map.get(Cell(x, *y)))));
        let shelf = |s: &Aabb| s.x < b.right() && b.x < s.right() && s.y >= foot - 1.;
        let shelf = self.line.ledge.filter(shelf).map(|s| s.y);
        let tops = floor.map(|y| y as f32 * TILE).into_iter().chain(shelf);
        (tops.fold(f32::INFINITY, f32::min) - foot).max(0.)
    }
    /// 새 탐험. 방을 거치지 않고 도시의 첫 거리에 선다.
    pub fn fresh() -> Self {
        let mut w = Self::new(Scene::City);
        w.route.checkpoint = w.route.room;
        // 처음 서는 곳은 닿은 거점이 아니다. 첫 안내와 겹치지 않는다.
        w.route.notice = 0;
        w
    }
    /// 배우는 거리에서는 마지막 체력을 잃지 않는다.
    fn spare(&mut self) {
        let b = &self.player.body;
        let mid = macroquad::math::vec2(b.mid(), b.y + b.h * 0.5);
        if self.route.room.open() && self.line.map.nursery(mid) {
            self.player.hp = self.player.hp.max(1);
        }
    }
    /// 쓰러지는 한 틱. 다 쓰러졌으면 거짓. 규칙의 몸은 맞은 자리에 멈추고, 날아가 눕는 몸은 그림이 움직인다.
    /// 줄과 쥔 적은 놓고, 적과 탄은 멈추지 않는다. 문과 종은 살아 있는 몸을 기다린다.
    /// `rise`는 이 틱에 공격이나 점프를 새로 눌렀는가다. 다 누운 몸은 그 누름에 바로 일어난다.
    fn fall(&mut self, t: Tuning, rise: bool) -> bool {
        use crate::tuning::{FALL, LAID, SINK};
        let laid = LAID + (self.drop() / SINK).ceil().min(f32::from(FALL - LAID)) as u8;
        let left = match self.line.hero.down {
            0 => {
                // 돌아갈 자취와 재현하던 잔상은 쓰러지는 순간 사라진다.
                self.echo = Default::default();
                self.let_go();
                FALL
            }
            n if rise && FALL - n + 1 >= laid => 0,
            n => n - 1,
        };
        if left == 0 {
            return false;
        }
        self.line.hero.down = left;
        self.ticks += 1;
        self.halted = false;
        self.fight.timer = self.fight.timer.saturating_sub(1);
        let t = self.weapon.tune(t);
        self.player.hurt = self.player.hurt.saturating_sub(1);
        self.tether(&mut Actions {
            echo: true,
            ..Default::default()
        });
        self.enemies_step();
        self.resolve_combat(t);
        self.line.ticks = self.ticks;
        self.line
            .sync(&self.player, &self.enemies, &self.route, self.weapon, t);
        self.crumble(t);
        true
    }
    /// 고정 틱 하나. 그림이 읽을 모습까지 여기서 끝낸다. 앱은 읽기만 한다.
    pub fn step(&mut self, a: Actions, t: Tuning) {
        let before = self.ticks;
        // 첫 접지까지 누른 입력은 선입력 큐에 넣지 않는다. 착지 다음 틱부터 정상 처리한다.
        let landing = self.route.opening.arriving && !self.player.grounded;
        let input = if landing {
            self.pending = Default::default();
            self.player.clear_jump_buffer();
            Actions::default()
        } else {
            a
        };
        self.advance(input, t);
        if self.route.opening.arriving {
            self.route.opening.arriving = landing && !self.player.grounded;
        }
        // 발판 끝, 반동, 갈고리는 플레이어 입력을 처리한 뒤에도 발을 뗄 수 있다.
        if !self.player.grounded {
            self.player.look_ticks = 0;
        }
        if self.ticks == before {
            self.line.hold(self.freeze);
        } else {
            self.line.dress(&self.enemies, self.freeze);
        }
    }
    fn advance(&mut self, a: Actions, t: Tuning) {
        let a = self.lesson_input(a);
        if a.hook || !self.pending.hook {
            self.pending.lean = a.lean;
        }
        self.pending.hook |= a.hook;
        self.pending.hook_held = a.hook_held;
        self.pending.vertical = a.vertical;
        if a.attack {
            self.pending.aim = a.aim;
        }
        if a.jump {
            self.pending.drop = a.drop;
        }
        self.pending.axis = a.axis;
        self.pending.jump_held = a.jump_held;
        self.pending.jump |= a.jump;
        self.pending.attack |= a.attack;
        self.pending.dodge |= a.dodge;
        self.pending.echo |= a.echo;
        if self.freeze > 0 {
            self.freeze -= 1;
            self.halted = true;
            return;
        }
        if self.player.hp == 0 && self.route.active() {
            if !self.fall(t, a.attack || a.jump) {
                let axis = self.pending.axis;
                self.respawn();
                self.land(axis);
            }
            return;
        }
        if self.player.hp == 0 || self.cleared {
            self.line.focus.cancel();
            return;
        }
        self.ticks += 1;
        self.halted = false;
        self.fight.timer = self.fight.timer.saturating_sub(1);
        let t = self.weapon.tune(t);
        if self.pending.echo {
            self.pending.echo = false;
            if self.echo.rewind().is_none() {
                self.let_go();
                self.recall();
            }
        }
        // 되짚는 동안 누른 것은 남겨 두었다가 닿는 틱에 쓴다. 적과 문은 멈추지 않는다.
        if self.rewinding() {
            self.tether(&mut Actions {
                echo: true,
                ..Default::default()
            });
            self.enemies_step();
            self.shade_step(t, true);
            self.toll(t);
            self.resolve_combat(t);
            self.line.ticks = self.ticks;
            self.line
                .sync(&self.player, &self.enemies, &self.route, self.weapon, t);
            self.crumble(t);
            self.spare();
            return;
        }
        // 감아올려지는 동안도 되짚는 동안과 같다.
        if self.hoist() {
            self.pending = Actions::default();
            self.enemies_step();
            self.line.ticks = self.ticks;
            self.line
                .sync(&self.player, &self.enemies, &self.route, self.weapon, t);
            return;
        }
        // 버튼을 떼는 순간 한 번만 처리한다. 정지시키는 동안에도 왼손 포인터는 유지한다.
        if a.use_near.is_some()
            && a.use_near == self.nearby()
            && !(self.pending.jump
                || self.pending.attack
                || self.pending.dodge
                || self.pending.hook
                || self.pending.echo)
        {
            self.pending.use_near = a.use_near;
            self.pending.axis = 0.;
            self.pending.vertical = 0;
            self.player.vx = 0.;
        }
        self.engage(self.pending);
        if self.open_scene() {
            // 창구로 걷거나 줄을 당길 때는 일반 이동 틱을 건너뛴다.
            // 이때도 직전 틱의 위치에서만 보간한다.
            self.line.hero.was = self.line.hero.at;
            self.line.ticks = self.ticks;
            self.line
                .sync(&self.player, &self.enemies, &self.route, self.weapon, t);
            return;
        }
        self.unbury();
        let mut a = self.pending;
        self.pending = Actions::default();
        // Cross only a one-way ledge, never the floor or a wall.
        if a.jump
            && a.drop
            && self.player.grounded
            && self.player.dash == 0
            && !a.dodge
            && (self.route.ledge().is_some_and(|s| {
                self.player.body.bottom() == s.y
                    && self.player.body.right() > s.x
                    && self.player.body.x < s.right()
            }) || self.route.ground(&self.line.map).thin(&self.player.body))
        {
            self.player.drop_through();
            a.jump = false;
        }
        // 겨누는 동안 몸은 스틱을 따르지 않지만, 문은 손을 떼었는지를 알아야 한다.
        let steer = a.axis;
        let stood = self.player.grounded;
        self.brace(&mut a, t);
        self.tether(&mut a);
        self.meet(t);
        if self.route.chapter >= crate::station::Chapter::Echo {
            self.grip(&mut a);
        }
        self.chase(&mut a, t);
        self.watch_threat(&a);
        let (was, cut) = (self.player.body, self.player.attack_id);
        self.player.tick(a, t, self.route.ground(&self.line.map));
        if self.route.chapter < crate::station::Chapter::Dodge {
            self.player.end_chain();
        }
        self.emerge();
        self.turn_to_foe(t);
        if self.player.attack_id != cut {
            self.turn_back(t);
        }
        if self.route.active() {
            self.surface(t, was.bottom());
        }
        if stood {
            self.player.stay_on(was);
        }
        self.steam(was);
        // Enemy state and motion are updated before hit resolution so telegraphs and danger share the same phase.
        self.enemies_step();
        if self.route.permits(3) {
            self.record(t);
        }
        self.shade_step(t, false);
        self.toll(t);
        self.resolve_combat(t);
        self.line.ticks = self.ticks;
        self.line.hero.feat = self.tow.feat;
        self.line.hero.through = self.tow.through();
        self.line
            .sync(&self.player, &self.enemies, &self.route, self.weapon, t);
        self.line.rest(stood);
        self.touch_down();
        self.give_back();
        self.crumble(t);
        self.spare();
        if self.route.active() {
            if self.player.hp > 0 {
                self.travel(a, steer);
            }
            return;
        }
        if self.enemies.iter().all(|e| e.hp == 0) {
            self.cleared = true;
            self.projectiles.clear();
            self.events.push(Event::Win);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::enemy::{Pattern, Phase};
    #[test]
    fn attack_id_hits_enemy_only_once() {
        let mut w = World::new(Scene::Dummy);
        let t = Tuning::default();
        w.player.body.x = 275.;
        w.step(
            Actions {
                attack: true,
                ..Default::default()
            },
            t,
        );
        for _ in 0..28 {
            w.step(Actions::default(), t);
        }
        assert_eq!(w.enemies[0].hp, 98);
    }
    /// 예고를 보고도 그 자리에 서 있으면 맞아야 예고를 믿게 된다.
    #[test]
    fn patrol_reaches_someone_who_stands_still() {
        for i in 0..90 {
            let mut w = World::new(Scene::Patrol);
            w.player.body.x = i as f32 * 4.;
            w.enemies[0].body.x = 560. + (i % 7) as f32 * 0.37;
            for _ in 0..600 {
                w.step(Actions::default(), Tuning::default());
            }
            assert!(w.player.hp < 6, "{i}");
        }
    }
    /// 연습을 시작하고 3초는 가만히 안내를 읽어도 맞지 않는다.
    #[test]
    fn training_leaves_time_to_read() {
        let mut w = World::new(Scene::Training);
        for i in 0..180 {
            w.step(Actions::default(), Tuning::default());
            assert_eq!(w.player.hp, 6, "{i}");
        }
        for _ in 0..180 {
            w.step(Actions::default(), Tuning::default());
        }
        assert!(w.player.hp < 6);
    }
    #[test]
    fn hitstop_keeps_pending_attack() {
        let mut w = World::new(Scene::Dummy);
        let t = Tuning::default();
        w.freeze = 3;
        w.step(
            Actions {
                attack: true,
                ..Default::default()
            },
            t,
        );
        for _ in 0..3 {
            w.step(Actions::default(), t);
        }
        assert_eq!(w.player.attack_age, Some(0));
        assert_eq!(w.ticks, 1);
    }
    #[test]
    fn held_jump_goes_higher() {
        fn apex(held: bool) -> f32 {
            let mut w = World::new(Scene::Dummy);
            let mut high = 480_f32;
            for i in 0..55 {
                w.step(
                    Actions {
                        jump: i == 0,
                        jump_held: held,
                        ..Default::default()
                    },
                    Tuning::default(),
                );
                high = high.min(w.player.body.y);
            }
            high
        }
        assert!(apex(true) < apex(false) - 30.);
    }
    #[test]
    fn dash_invulnerability_expires() {
        let mut w = World::new(Scene::Dummy);
        let t = Tuning::default();
        w.step(
            Actions {
                dodge: true,
                ..Default::default()
            },
            t,
        );
        assert!(!w.player.can_be_hit());
        for _ in 0..t.dash_invul {
            w.step(Actions::default(), t);
        }
        assert!(w.player.can_be_hit());
    }
    #[test]
    fn damage_immunity_prevents_duplicates() {
        let mut p = Player::new();
        assert!(p.hurt_by(0.));
        assert!(!p.hurt_by(0.));
        assert_eq!(p.hp, 5);
    }
    #[test]
    fn attacks_are_readable_and_boss_cycles() {
        let mut w = World::new(Scene::Boss);
        w.player.body.x = 520.;
        w.player.hurt = 250;
        let mut seen = [false; 3];
        for _ in 0..400 {
            w.player.hurt = 250;
            w.step(Actions::default(), Tuning::default());
            let e = &w.enemies[0];
            if e.phase == Phase::Tell {
                assert!(e.telegraph().is_some());
                seen[match e.pattern {
                    Pattern::Rush => 0,
                    Pattern::Slam => 1,
                    Pattern::Double => 2,
                    _ => panic!("boss pattern"),
                }] = true;
            }
        }
        assert!(seen.into_iter().all(|v| v));
    }
    #[test]
    fn reset_is_clean() {
        let mut w = World::new(Scene::Mixed);
        w.player.hp = 0;
        w.freeze = 9;
        let reset = World::new(Scene::Mixed);
        assert_eq!(reset.player.hp, 6);
        assert_eq!(reset.freeze, 0);
        assert_eq!(reset.enemies.len(), 3);
    }
    #[test]
    fn slam_warning_matches_ground_damage() {
        let mut w = World::new(Scene::Boss);
        w.player.body.x = 520.;
        let t = Tuning::default();
        let mut warned = None;
        let mut matched = false;
        for _ in 0..360 {
            w.player.hurt = 250;
            w.step(Actions::default(), t);
            let e = &w.enemies[0];
            if e.phase == Phase::Tell && e.pattern == Pattern::Slam {
                warned = e.telegraph();
            }
            if e.phase == Phase::Attack && e.pattern == Pattern::Slam {
                if let (Some(tell), Some(danger)) = (warned, e.danger()) {
                    assert!(
                        (tell.x - danger.x).abs() < 0.01,
                        "tell {} danger {}",
                        tell.x,
                        danger.x
                    );
                    assert_eq!(tell.w, danger.w);
                    assert_eq!(tell.y, danger.y);
                    matched = true;
                }
            }
        }
        assert!(matched);
    }
    #[test]
    fn basic_moves_can_defeat_gatekeeper_without_upgrades() {
        fight(World::new(Scene::Boss));
    }
    #[test]
    fn shaft_boss_without_lift() {
        let mut w = World::new(Scene::Explore);
        for _ in 0..800 {
            w.step(
                Actions {
                    axis: 1.,
                    ..Default::default()
                },
                Tuning::default(),
            );
            if w.route.room == crate::route::Room::F {
                break;
            }
        }
        crate::route::cross(&mut w, |_| {});
        assert_eq!(w.route.room, crate::route::Room::D);
        fight(w);
    }
    fn fight(mut w: World) {
        let t = Tuning::default();
        let mut holding = false;
        for _ in 0..8000 {
            let e = &w.enemies[0];
            let p = &w.player;
            let dx = e.body.mid() - p.body.mid();
            let dir = dx.signum();
            let d = dx.abs();
            let mut a = Actions::default();
            match e.phase {
                Phase::Tell | Phase::Attack => match e.pattern {
                    Pattern::Rush => {
                        if e.phase == Phase::Tell && e.age >= 19 && !holding && p.grounded {
                            a.jump = true;
                            holding = true;
                        }
                        a.jump_held = holding;
                        if e.phase == Phase::Attack
                            && p.can_be_hit()
                            && e.danger().is_some_and(|b| b.overlaps(p.body))
                        {
                            a.dodge = true;
                            a.axis = dir;
                        }
                    }
                    Pattern::Slam => {
                        let away = p.body.mid() - e.target;
                        if away.abs() < 120. {
                            a.axis = if away.abs() < 5. {
                                if p.body.mid() < 480. {
                                    1.
                                } else {
                                    -1.
                                }
                            } else {
                                away.signum()
                            };
                        }
                    }
                    Pattern::Double if d < 140. && (p.body.mid() - e.body.mid()) * e.face > 0. => {
                        a.axis = -dir;
                    }
                    _ => {}
                },
                Phase::Recover | Phase::Approach | Phase::Stagger => {
                    holding = false;
                    if d > 58. {
                        a.axis = dir;
                    } else if d < 43. {
                        a.axis = -dir;
                    } else if p.face != dir {
                        a.axis = dir;
                    }
                    if e.phase == Phase::Recover
                        && d > 43.
                        && d < 79.
                        && p.face == dir
                        && p.attack_age.is_none()
                    {
                        a.attack = true;
                    }
                }
            }
            if w.route.room == crate::route::Room::D
                && !p.grounded
                && (290. ..=490.).contains(&p.body.mid())
            {
                a.axis = if p.body.mid() < 390. { -1. } else { 1. };
            }
            w.step(a, t);
            if w.cleared || w.route.boss || w.player.hp == 0 {
                break;
            }
        }
        assert!(
            (w.cleared || w.route.boss) && w.route.lifts == 0,
            "HP {} boss {} tick {}",
            w.player.hp,
            w.enemies[0].hp,
            w.ticks
        );
    }
    #[test]
    fn counter_walk_interpolates_only_the_last_step() {
        let mut w = World::story();
        w.player.body.x = 222.;
        w.line.start(&w.player);
        for _ in 0..48 {
            let before = w.player.body.x;
            w.step(Default::default(), Default::default());
            assert!((w.seen_body(0.).x - before).abs() < 0.01);
            assert!((w.seen_body(0.5).x - (w.player.body.x + before) * 0.5).abs() < 0.01);
        }
        assert!((w.player.body.mid() - crate::opening::INSIDE).abs() <= 1.);
    }
}
