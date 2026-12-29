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
    pub(crate) id: u64,
    pub(crate) face: f32,
    pub(crate) grounded: bool,
}
#[derive(Default)]
pub struct Echo {
    history: VecDeque<Pose>,
    replay: VecDeque<Pose>,
    pub ghost: Option<Pose>,
    pub uses: u32,
    /// 앞 틱에 그린 돌아갈 자리와 재현하는 잔상. 느려진 동안 틱 사이를 잇는 데만 쓴다.
    was: [Option<Aabb>; 2],
    pub shade: crate::shade::Shade,
}
impl Echo {
    pub fn paint(&mut self, frame: crate::hook::Imprint) {
        if let Some(p) = self.history.back_mut() {
            p.frame = Some(frame);
        }
        self.shade.paint(frame);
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
    /// 버튼을 밝힐까.
    pub fn lit(&self) -> bool {
        use crate::shade::Style::*;
        match self.shade.style {
            Rewind | Trail => self.ready(),
            _ => self.shade.ready(),
        }
    }
    pub fn charge(&self) -> f32 {
        use crate::shade::Style::*;
        if !matches!(self.shade.style, Rewind | Trail) {
            return self.shade.charge();
        }
        self.history.len() as f32 / DELAY as f32
    }
}
fn last_hit(poses: &VecDeque<Pose>, area: Aabb) -> Option<usize> {
    let hit = |p: &Pose| p.hit.is_some_and(|h| h.overlaps(area));
    poses.iter().rposition(hit).map(|i| i + 1)
}
impl Echo {
    pub fn newest(&self) -> Option<Pose> {
        self.history.back().copied()
    }
    pub fn lagged(&self, n: usize) -> Option<Pose> {
        self.history.iter().rev().nth(n).copied()
    }
}
impl Pose {
    pub(crate) fn moved(mut self, d: macroquad::math::Vec2) -> Self {
        let shift = |b: Aabb| Aabb::new(b.x + d.x, b.y + d.y, b.w, b.h);
        self.body = shift(self.body);
        self.hit = self.hit.map(shift);
        self.frame = self.frame.map(|f| f.moved(d));
        self
    }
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
    /// 기록한 자리로 돌아간다. 속도와 하던 동작은 잇지 않고, 지금 보던 쪽은 그대로 둔다.
    pub fn resume_pose(&mut self, old: &Pose) {
        self.body = old.body;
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
        if self.call_shade() {
            return;
        }
        let Some(old) = self.echo.anchor() else {
            return;
        };
        let p = &mut self.player;
        if p.dash > 0 || TERRAIN.iter().any(|r| r.overlaps(old.body)) {
            return;
        }
        if self.echo.shade.style == crate::shade::Style::Rewind {
            p.resume_pose(&old);
        }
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
                if e.shade.replayed != frame.id {
                    e.shade.replayed = frame.id;
                    e.shade.tries += 1;
                    e.shade.landed = false;
                }
                for enemy in &mut self.enemies {
                    if hit.overlaps(enemy.body) && enemy.last_echo != frame.id && enemy.hp > 0 {
                        enemy.last_echo = frame.id;
                        enemy.damage();
                        if !std::mem::replace(&mut e.shade.landed, true) {
                            e.shade.lands += 1;
                        }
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
    /// 왼쪽을 보며 기다리다 오른쪽으로 돌아선다. 왼손 엄지를 뗀 터치에서는 스틱이 0으로 온다.
    fn turned_right() -> (World, Tuning) {
        let (mut w, t) = (World::new(0), Tuning::default());
        w.player.body.x = 400.;
        let lean = |axis| Actions {
            axis,
            ..Default::default()
        };
        w.step(lean(-1.), t);
        w.step(
            Actions {
                attack: true,
                ..Default::default()
            },
            t,
        );
        while !w.echo.ready() {
            w.step(lean(0.), t);
        }
        w.step(lean(1.), t);
        w.step(lean(0.), t);
        assert_eq!(w.player.face, 1.);
        (w, t)
    }
    #[test]
    fn recall_keeps_the_way_i_am_looking() {
        for axis in [0., 1., -1.] {
            let (mut w, t) = turned_right();
            let back = w.echo.anchor().unwrap();
            assert_eq!(back.face, -1.);
            w.step(
                Actions {
                    echo: true,
                    axis,
                    ..Default::default()
                },
                t,
            );
            assert_eq!(w.echo.uses, 1);
            assert!((w.player.body.x - back.body.x).abs() <= t.speed);
            // 스틱을 밀고 있으면 민 쪽, 아니면 보던 쪽이다.
            assert_eq!(w.player.face, if axis < 0. { -1. } else { 1. });
        }
    }
    /// 몸이 보던 쪽을 지켜도 잔상은 그때 보던 쪽으로 그때 벤 자리를 벤다.
    #[test]
    fn the_echo_still_faces_and_cuts_as_recorded() {
        let (mut w, t) = turned_right();
        let told: Vec<_> = w
            .echo
            .history
            .iter()
            .map(|p| (p.face, p.hit.map(|h| h.x)))
            .collect();
        w.step(
            Actions {
                echo: true,
                ..Default::default()
            },
            t,
        );
        for (face, hit) in told {
            let g = w.echo.ghost.unwrap();
            assert_eq!((g.face, g.hit.map(|h| h.x)), (face, hit));
            w.step(Actions::default(), t);
            while w.halted {
                w.step(Actions::default(), t);
            }
        }
        assert!(w.echo.ghost.is_none());
    }
}
