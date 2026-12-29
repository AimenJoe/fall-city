//! A room-local queue of poses. Inventory, damage and world time never rewind.
use crate::{
    collision::Aabb,
    player::Player,
    tuning::Tuning,
    world::{Event, World, TERRAIN},
};
use macroquad::math::vec2;
use std::collections::VecDeque;
pub const DELAY: usize = 90;
#[derive(Copy, Clone)]
pub struct Pose {
    pub frame: Option<crate::hook::Imprint>,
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
    /// 앞 틱에 그린 돌아갈 자리와 재현하는 잔상. 느려진 동안 틱 사이를 잇는 데만 쓴다.
    was: [Option<Aabb>; 2],
}
impl Echo {
    pub fn paint(&mut self, frame: crate::hook::Imprint) {
        if let Some(p) = self.history.back_mut() {
            p.frame = Some(frame);
        }
    }
    pub fn ready(&self) -> bool {
        self.history.len() == DELAY && self.replay.is_empty()
    }
    pub fn anchor(&self) -> Option<Pose> {
        self.history.front().copied().filter(|_| self.ready())
    }
    /// 재현하는 잔상이 이 자리를 마지막으로 베기까지 남은 틱.
    pub fn last_strike(&self, area: Aabb) -> Option<usize> {
        last_hit(&self.replay, area)
    }
    /// 지금 잔상을 쓰면 돌아갈 자세와, 거기서부터 이 자리를 마지막으로 베기까지 걸릴 틱.
    pub fn next_strike(&self, area: Aabb) -> Option<(Pose, usize)> {
        Some((self.anchor()?, last_hit(&self.history, area)?))
    }
    pub fn charge(&self) -> f32 {
        self.history.len() as f32 / DELAY as f32
    }
}
fn last_hit(poses: &VecDeque<Pose>, area: Aabb) -> Option<usize> {
    let hit = |p: &Pose| p.hit.is_some_and(|h| h.overlaps(area));
    poses.iter().rposition(hit).map(|i| i + 1)
}
impl Pose {
    /// 앞 틱의 자리에서 이 자세로 오는 길의 `alpha`만큼. 규칙에는 쓰지 않는다.
    fn between(mut self, was: Option<Aabb>, alpha: f32) -> Self {
        if let Some(was) = was {
            let d = vec2(was.x - self.body.x, was.y - self.body.y) * (1. - alpha);
            self.body.x += d.x;
            self.body.y += d.y;
            self.frame = self.frame.map(|f| f.moved(d));
        }
        self
    }
}
impl Echo {
    pub fn seen_anchor(&self, alpha: f32) -> Option<Pose> {
        Some(self.anchor()?.between(self.was[0], alpha))
    }
    pub fn seen_ghost(&self, alpha: f32) -> Option<Pose> {
        Some(self.ghost?.between(self.was[1], alpha))
    }
}
impl Player {
    /// 기록한 자세로 돌아간다. 속도와 하던 동작은 잇지 않는다.
    pub fn resume_pose(&mut self, old: &Pose) {
        self.body = old.body;
        self.face = old.face;
        self.vx = 0.;
        self.vy = 0.;
        self.grounded = old.grounded;
        self.coyote = 0;
        self.jumping = false;
        self.rising = false;
        self.cancel();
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
        p.resume_pose(&old);
        self.echo.replay = std::mem::take(&mut self.echo.history);
        self.echo.uses += 1;
        self.drop_grip();
        self.events.push(Event::Lift);
    }
    pub fn record(&mut self, t: Tuning) {
        let p = &self.player;
        let e = &mut self.echo;
        e.was = [e.anchor(), e.ghost].map(|p| p.map(|p| p.body));
        if e.history.len() == DELAY {
            e.history.pop_front();
        }
        e.history.push_back(Pose {
            frame: None,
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
    use crate::{input::Actions, scene::Scene};
    #[test]
    fn one_replay_hit_no_heal_or_recursive_copy() {
        let mut w = World::new(Scene::Dummy);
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
        let mut w = World::new(Scene::Explore);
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
