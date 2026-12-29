//! Observe successful actions on simulation ticks. Hints never consume input or block travel.
use crate::{route::Room, world::World};

#[derive(Default)]
pub struct Guide {
    moved: bool,
    jumped: bool,
    attacked: bool,
    dodged: bool,
    echoed: bool,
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
}
