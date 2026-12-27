//! A room-local queue of poses. Inventory, damage and world time never rewind.
use crate::{
    collision::Aabb,
    tuning::Tuning,
    world::{Event, World, TERRAIN},
};
use std::collections::VecDeque;
pub const DELAY: usize = 90;
#[derive(Copy, Clone)]
pub struct Pose {
    pub body: Aabb,
    pub hit: Option<Aabb>,
    id: u64,
    pub(crate) face: f32,
    grounded: bool,
}
#[derive(Default)]
pub struct Echo {
    history: VecDeque<Pose>,
    replay: VecDeque<Pose>,
    pub ghost: Option<Pose>,
    pub uses: u32,
}
impl Echo {
    pub fn ready(&self) -> bool {
        self.history.len() == DELAY && self.replay.is_empty()
    }
    pub fn anchor(&self) -> Option<Pose> {
        self.history.front().copied().filter(|_| self.ready())
    }
    /// 재현할 기록에 이 자리를 베는 공격이 남아 있는가.
    pub fn will_strike(&self, area: Aabb) -> bool {
        let hit = |p: &Pose| p.hit.is_some_and(|h| h.overlaps(area));
        self.replay.iter().any(hit)
    }
    pub fn charge(&self) -> f32 {
        self.history.len() as f32 / DELAY as f32
    }
}
impl World {
    pub fn recall(&mut self) {
        let Some(old) = self.echo.anchor() else {
            return;
        };
        let p = &mut self.player;
        if p.dash > 0 || TERRAIN.iter().any(|r| r.overlaps(old.body)) {
            return;
        }
        p.body = old.body;
        p.face = old.face;
        p.vx = 0.;
        p.vy = 0.;
        p.grounded = old.grounded;
        p.coyote = 0;
        p.jumping = false;
        p.rising = false;
        p.attack_age = None;
        self.echo.replay = std::mem::take(&mut self.echo.history);
        self.echo.uses += 1;
        self.drop_grip();
        self.events.push(Event::Lift);
    }
    pub fn record(&mut self, t: Tuning) {
        let p = &self.player;
        let e = &mut self.echo;
        if e.history.len() == DELAY {
            e.history.pop_front();
        }
        e.history.push_back(Pose {
            body: p.body,
            hit: p.strike(t),
            id: p.attack_id,
            face: p.face,
            grounded: p.grounded,
        });
        e.ghost = e.replay.pop_front();
        if let Some(frame) = e.ghost {
            if let Some(hit) = frame.hit {
                for enemy in &mut self.enemies {
                    if hit.overlaps(enemy.body) && enemy.last_echo != frame.id && enemy.hp > 0 {
                        enemy.last_echo = frame.id;
                        enemy.damage();
                        self.events.push(Event::Hit);
                        self.freeze = self.freeze.max(t.hitstop);
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Actions;
    #[test]
    fn one_replay_hit_no_heal_or_recursive_copy() {
        let mut w = World::new(0);
        let t = Tuning::default();
        w.player.body.x = 270.;
        for i in 0..90 {
            w.step(
                Actions {
                    attack: i == 15,
                    ..Default::default()
                },
                t,
            );
        }
        while !w.echo.ready() {
            w.step(Actions::default(), t);
        }
        assert_eq!(w.enemies[0].hp, 98);
        w.player.hp = 3;
        w.player.body.x = 80.;
        for i in 0..210 {
            w.step(
                Actions {
                    echo: i == 0 || i == 1,
                    ..Default::default()
                },
                t,
            );
        }
        assert_eq!(w.player.hp, 3);
        assert_eq!(w.player.body.x, 270.);
        assert_eq!(w.enemies[0].hp, 97);
        assert_eq!(w.echo.uses, 1);
    }
    #[test]
    fn room_change_death_and_freeze() {
        let mut w = World::new(7);
        let t = Tuning::default();
        for _ in 0..90 {
            w.step(Actions::default(), t);
        }
        w.freeze = 2;
        w.step(
            Actions {
                echo: true,
                ..Default::default()
            },
            t,
        );
        assert_eq!(w.echo.uses, 0);
        for _ in 0..2 {
            w.step(Actions::default(), t);
        }
        assert_eq!(w.echo.uses, 1);
        w.player.body.x = 925.;
        w.step(
            Actions {
                axis: 1.,
                ..Default::default()
            },
            t,
        );
        assert_eq!(w.route.room, crate::route::Room::B);
        assert!(w.echo.ghost.is_none());
        assert!(!w.echo.ready());
        w.player.hp = 0;
        w.step(Actions::default(), t);
        assert_eq!(w.echo.charge(), 0.);
    }
}
