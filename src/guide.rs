//! Observe successful actions on simulation ticks. Hints never consume input or block travel.
use crate::{combat::Move, enemy::Enemy, route::Room, world::World};

#[derive(Default)]
pub struct Guide {
    moved: bool,
    jumped: bool,
    attacked: bool,
    dodged: bool,
    echoed: bool,
    /// 위에 걸어 매달려 봤다.
    raised: bool,
    /// 빈손으로 끝난 뒤 높은 곳으로 가는 법을 보일 남은 틱.
    missed: u16,
    /// 별을 보고 쳐내라는 안내가 뜬 뒤 남은 틱. 앞쪽에만 보이고 나머지는 쉰다.
    gleam: u16,
    room: Option<Room>,
    deaths: u32,
    returning: bool,
    elapsed: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u32)]
pub enum Step {
    Route,
    Move,
    Jump,
    Attack,
    Dodge,
    Echo,
    Return,
}

/// 쳐내기 안내를 보이는 틱과, 다른 안내에 자리를 내주고 쉬는 틱.
const GLEAM: u16 = 120;
const REST: u16 = 180;

impl Guide {
    pub fn observe(&mut self, w: &World) {
        if self.room != Some(w.route.room) || self.deaths != w.route.deaths {
            self.elapsed = 0;
            self.returning = self.room.is_some() && self.deaths != w.route.deaths;
            self.room = Some(w.route.room);
            self.deaths = w.route.deaths;
        }
        self.elapsed = self.elapsed.saturating_add(1);
        let p = &w.player;
        self.moved |= p.vx.abs() > 0.1 && p.hurt == 0 && p.dash == 0;
        self.jumped |= p.jumping;
        self.attacked |= p.attack_age.is_some();
        self.dodged |= p.dash > 0;
        self.echoed |= w.echo.uses > 0;
        self.raised |= w.line.anchor().is_some_and(|at| at.y < p.body.y);
        self.missed = if w.line.missed() {
            200
        } else {
            self.missed.saturating_sub(1)
        };
        // 어디서든 처음 쳐내 볼 때까지, 가까운 적이 쳐낼 수 있는 공격을 하면 띄운다.
        let near = |e: &Enemy| {
            let (x, y) = (
                e.body.mid() - p.body.mid(),
                e.body.bottom() - p.body.bottom(),
            );
            e.hp > 0 && e.parries() && x.abs() < 320. && y.abs() < 120.
        };
        self.gleam = if w.fight.seen & (1 << Move::Parry as u32) != 0 {
            0
        } else if self.gleam == 0 && w.enemies.iter().any(near) {
            GLEAM + REST
        } else {
            self.gleam.saturating_sub(1)
        };
    }
    /// 쳐내기 안내를 보일 때인가. 한 번 뜨면 읽을 만큼 남는다.
    pub fn gleams(&self) -> bool {
        self.gleam > REST
    }

    /// 위로 걸어 보기 전까지 높은 곳으로 가는 법을 보인다. 첫 방에서는 다른 안내와 번갈아,
    /// 도시의 첫 자리에서는 줄곧, 어디서나 헛쏜 바로 뒤에.
    pub fn high(&self, w: &World) -> bool {
        let turn = w.ticks.checked_sub(100).is_some_and(|t| t % 480 < 240);
        let first = turn || w.ticks >= 100 && self.step(w) == Step::Route;
        let new = w.route.fresh(&w.line) || w.route.room == Room::A && first;
        !self.raised && !self.returning && (self.missed > 0 || new)
    }
    pub fn step(&self, w: &World) -> Step {
        use Step::*;
        let r = &w.route;
        if self.returning && self.elapsed < 75 {
            return Return;
        }
        match r.room {
            Room::A
                if !r.ability
                    && w.player.body.x < 820.
                    && w.player.body.x > 56.
                    && w.visited == 1 << (Room::A as u8) =>
            {
                if !self.moved {
                    Move
                } else if !self.jumped && w.player.body.x < 650. {
                    Jump
                } else if !self.attacked {
                    Attack
                } else {
                    Route
                }
            }
            Room::B if w.enemies.iter().any(|e| e.hp > 0) => {
                if !self.attacked {
                    Attack
                } else if !self.dodged && self.elapsed < 300 {
                    Dodge
                } else if !self.echoed && w.echo.ready() {
                    Echo
                } else {
                    Route
                }
            }
            _ => Route,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{input::Actions, scene::Scene, tuning::Tuning};
    #[test]
    fn follows_actions_without_gating_the_exit() {
        let mut g = Guide::default();
        let mut w = World::new(Scene::Explore);
        assert_eq!(g.step(&w), Step::Move);
        for (a, expected) in [
            (
                Actions {
                    axis: 1.,
                    ..Default::default()
                },
                Step::Jump,
            ),
            (
                Actions {
                    jump: true,
                    ..Default::default()
                },
                Step::Attack,
            ),
            (
                Actions {
                    attack: true,
                    ..Default::default()
                },
                Step::Route,
            ),
        ] {
            w.step(a, Tuning::default());
            g.observe(&w);
            assert_eq!(g.step(&w), expected);
        }
        w.player.body.x = 905.;
        assert_eq!(Guide::default().step(&w), Step::Route);
        w.route.shortcut = true;
        w.route.ability = true;
        w.player.body.x = 140.;
        assert_eq!(Guide::default().step(&w), Step::Route);
    }

    #[test]
    fn combat_and_return_follow_the_world() {
        let mut g = Guide::default();
        let mut w = World::new(Scene::Explore);
        w.route.checkpoint = Room::B;
        w.wake();
        g.observe(&w);
        assert_eq!(g.step(&w), Step::Attack);
        w.step(
            Actions {
                attack: true,
                ..Default::default()
            },
            Tuning::default(),
        );
        g.observe(&w);
        assert_eq!(g.step(&w), Step::Dodge);
        w.respawn();
        g.observe(&w);
        assert_eq!(g.step(&w), Step::Return);
        for _ in 0..75 {
            w.step(Actions::default(), Tuning::default());
            g.observe(&w);
        }
        assert_eq!(g.step(&w), Step::Dodge);
        w.step(
            Actions {
                dodge: true,
                ..Default::default()
            },
            Tuning::default(),
        );
        g.observe(&w);
        for _ in 0..20 {
            w.step(Actions::default(), Tuning::default());
            g.observe(&w);
        }
        assert_eq!(g.step(&w), Step::Echo);
        w.step(
            Actions {
                echo: true,
                ..Default::default()
            },
            Tuning::default(),
        );
        g.observe(&w);
        assert_eq!(g.step(&w), Step::Route);
    }
    /// 높은 곳으로 가는 법은 위에 걸어 보기 전까지 남고, 다른 안내와 번갈아 보인다.
    #[test]
    fn the_way_up_stays_until_a_hook_holds_me_up() {
        let mut g = Guide::default();
        let mut w = World::new(Scene::Explore);
        let wait = |g: &mut Guide, w: &mut World, n: u32, a: Actions| {
            let mut seen = 0;
            for _ in 0..n {
                w.step(a, Tuning::default());
                g.observe(w);
                seen += u32::from(g.high(w));
            }
            seen
        };
        let none = Actions::default;
        assert_eq!(wait(&mut g, &mut w, 99, none()), 0);
        // 1분을 서 있어도 절반은 보이고, 나머지 절반은 걷기 안내다.
        assert!((1700..=2100).contains(&wait(&mut g, &mut w, 3600, none())));
        // 앞으로 한 번 쳐서 땅을 끌려간 것으로는 사라지지 않는다.
        let tap = |up: f32| Actions {
            hook: true,
            lean: macroquad::math::vec2(0., up),
            ..none()
        };
        wait(&mut g, &mut w, 1, tap(0.));
        assert!(wait(&mut g, &mut w, 480, none()) > 200);
        assert!(w.line.hooks > 0);
        // 다른 방에서도, 공중에서 헛쏘면 바로 뒤에 보인다.
        w.route.room = Room::C;
        wait(&mut g, &mut w, 90, none());
        assert_eq!(wait(&mut g, &mut w, 30, none()), 0);
        w.player.body.x = 300.;
        w.player.body.y -= 200.;
        w.player.grounded = false;
        wait(&mut g, &mut w, 1, tap(0.));
        assert!(wait(&mut g, &mut w, 260, none()) > 180);
        assert_eq!(wait(&mut g, &mut w, 60, none()), 0);
        w.route.room = Room::A;
        wait(&mut g, &mut w, 1, tap(-1.));
        wait(&mut g, &mut w, 60, none());
        assert!(w.line.hanging());
        assert_eq!(wait(&mut g, &mut w, 600, none()), 0);
    }
    /// 쳐내기 안내는 문지기와 도시에서도 뜨고, 읽을 만큼 남았다가 쉬고, 한 번 쳐내면 다시 뜨지 않는다.
    #[test]
    fn the_deflect_tip_lingers_until_the_first_deflect() {
        use crate::enemy::{Enemy, Kind, Phase};
        for scene in [Scene::Boss, Scene::City] {
            let mut w = World::new(scene);
            let b = w.player.body;
            let mut e = Enemy::at(
                Kind::Patrol,
                macroquad::math::vec2(b.mid() + 80., b.bottom()),
            );
            e.phase = Phase::Tell;
            w.enemies = vec![e];
            let mut g = Guide::default();
            let mut seen = vec![];
            for n in 0..600 {
                // 순찰자는 1.2초마다 0.6초쯤 예고하고 친다.
                w.enemies[0].phase = if n % 72 < 38 {
                    Phase::Tell
                } else {
                    Phase::Recover
                };
                g.observe(&w);
                seen.push(g.gleams());
            }
            let runs: Vec<_> = seen.chunk_by(|a, b| a == b).map(<[bool]>::len).collect();
            assert!(seen[0] && runs.len() >= 4, "{runs:?}");
            for n in &runs[..runs.len() - 1] {
                assert!(*n >= 118, "{runs:?}");
            }
            w.fight.seen |= 1 << crate::combat::Move::Parry as u32;
            g.observe(&w);
            assert!(!g.gleams());
        }
    }
}
