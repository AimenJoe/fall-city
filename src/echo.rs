//! A room-local queue of poses. Inventory, damage and world time never rewind.
use crate::{
    collision::Aabb,
    player::Player,
    tuning::{Tuning, RETURN_GUARD, REWIND},
    world::{Event, World},
};
use macroquad::math::vec2;
use std::collections::VecDeque;
pub const DELAY: usize = 90;
#[derive(Copy, Clone)]
pub struct Pose {
    pub frame: Option<crate::hook::Imprint>,
    pub body: Aabb,
    pub hit: Option<Aabb>,
    pub(crate) pulled: bool,
    pub(crate) id: u64,
    pub(crate) face: f32,
    grounded: bool,
}
/// 되짚어 가는 중인 자취. 오래된 자세가 앞에 있고, 뒤에서 앞으로 간다.
pub struct Rewind {
    pub poses: VecDeque<Pose>,
    pub age: u8,
}
impl Rewind {
    pub fn progress(&self) -> f32 {
        f32::from(self.age) / f32::from(REWIND)
    }
    /// 지금 있는 자취의 번호. 느리게 떠나 빠르게 지나고 느리게 닿는다.
    pub fn index(&self) -> usize {
        let k = self.progress();
        let k = k * k * (3. - 2. * k);
        ((1. - k) * (self.poses.len() - 1) as f32).round() as usize
    }
}
#[derive(Default)]
pub struct Echo {
    rewind: Option<Rewind>,
    /// 돌아온 뒤 남은 무적 틱. 화면이 고리로 보여 준다.
    pub guard: u8,
    history: VecDeque<Pose>,
    replay: VecDeque<Pose>,
    pub ghost: Option<Pose>,
    pub uses: u32,
    pub shade: crate::shade::Shade,
    /// 이번에는 그림자가 적을 쫓으므로 제 박자의 재현은 하지 않는다.
    hunting: bool,
    /// 앞 틱에 그린 돌아갈 자리와 재현하는 잔상. 느려진 동안 틱 사이를 잇는 데만 쓴다.
    was: [Option<Aabb>; 2],
}
impl Echo {
    /// 앱이 틱마다 그린 모습을 맡긴다. 규칙은 자취와 함께 나르기만 하고 읽지 않는다.
    pub fn paint(&mut self, frame: crate::hook::Imprint) {
        if let Some(p) = self.history.back_mut() {
            p.frame = Some(frame);
        }
        self.shade.paint(frame);
    }
    pub fn newest(&self) -> Option<Pose> {
        self.history.back().copied()
    }
    pub fn ready(&self) -> bool {
        self.history.len() == DELAY && self.replay.is_empty()
    }
    /// 남긴 자취나 되짚는 길이 이 네모(왼쪽 위, 오른쪽 아래)를 지나는가.
    pub fn passes(&self, low: macroquad::math::Vec2, high: macroquad::math::Vec2) -> bool {
        // 그림의 키만큼 머리 위까지 본다.
        let area = Aabb::new(low.x, low.y, high.x - low.x, high.y - low.y + 14.);
        let back = self.rewind.iter().flat_map(|r| &r.poses);
        let mut all = self.history.iter().chain(back);
        all.any(|p| p.body.overlaps(area))
    }
    pub fn rewind(&self) -> Option<&Rewind> {
        self.rewind.as_ref()
    }
    /// 되짚어 가는 중이면, 닿을 자세와 거기서부터 이 자리를 마지막으로 베기까지 걸릴 틱.
    pub fn landing(&self, area: Aabb) -> Option<(Pose, usize)> {
        let poses = &self.rewind.as_ref()?.poses;
        Some((*poses.front()?, last_hit(poses, area)?))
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
    pub(crate) fn between(mut self, was: Option<Aabb>, alpha: f32) -> Self {
        if let Some(was) = was {
            let d = vec2(was.x - self.body.x, was.y - self.body.y) * (1. - alpha);
            self.body.x += d.x;
            self.body.y += d.y;
            self.frame = self.frame.map(|f| f.moved(d));
        }
        self
    }
    /// 몸과 검과 그림을 함께 옮긴다.
    pub(crate) fn moved(mut self, d: macroquad::math::Vec2) -> Self {
        let shift = |b: &mut Aabb| {
            b.x += d.x;
            b.y += d.y;
        };
        shift(&mut self.body);
        self.hit.iter_mut().for_each(shift);
        self.frame = self.frame.map(|f| f.moved(d));
        self
    }
}
impl Echo {
    /// 지나온 길이 메워졌을 때 그 길의 기록을 지운다. 잔상은 다시 찬 뒤에 쓴다.
    pub(crate) fn forget(&mut self) {
        self.history.clear();
    }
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
        self.slip = 0;
    }
}
impl World {
    pub fn recall(&mut self) {
        let Some(old) = self.echo.anchor() else {
            return;
        };
        let p = &mut self.player;
        if p.dash > 0 || !self.route.ground(&self.line.map).clear(&old.body) {
            return;
        }
        p.cancel();
        self.drop_grip();
        self.echo.hunting = self.send_shade(old.body);
        self.echo.rewind = Some(Rewind {
            poses: std::mem::take(&mut self.echo.history),
            age: 0,
        });
        self.echo.uses += 1;
        self.events.push(Event::Rewind);
    }
    /// 한 틱 되짚어 간다. 다 닿으면 거짓을 돌려주고, 그 틱부터 다시 움직인다.
    pub fn rewinding(&mut self) -> bool {
        let Some(back) = &mut self.echo.rewind else {
            return false;
        };
        back.age += 1;
        let p = &mut self.player;
        p.resume_pose(&back.poses[back.index()]);
        if back.age < REWIND {
            p.dash_invul = 1;
            return true;
        }
        p.dash_invul = RETURN_GUARD + 1;
        self.echo.guard = RETURN_GUARD + 1;
        self.echo.replay = std::mem::take(&mut back.poses);
        if self.echo.hunting {
            self.echo.replay.clear();
        }
        self.echo.rewind = None;
        false
    }
    pub fn record(&mut self, t: Tuning) {
        let pulled = self.route.opening.engage == Some(18)
            && self.nearby() == Some(crate::opening::Target::Winch);
        let p = &self.player;
        let e = &mut self.echo;
        e.was = [e.anchor(), e.ghost].map(|p| p.map(|p| p.body));
        e.guard = e.guard.saturating_sub(1);
        if e.history.len() == DELAY {
            e.history.pop_front();
        }
        e.history.push_back(Pose {
            pulled,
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
        while w.echo.rewind().is_some() {
            w.step(Actions::default(), t);
        }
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
        for _ in 0..=crate::tuning::FALL {
            w.step(Actions::default(), t);
            assert_eq!(w.echo.charge(), 0.);
        }
        assert_eq!(w.player.hp, 6);
    }
    fn walked(scene: Scene) -> World {
        let mut w = World::new(scene);
        let right = Actions {
            axis: 1.,
            ..Default::default()
        };
        w.player.body.x = 60.;
        for _ in 0..DELAY {
            w.step(right, Tuning::default());
        }
        w
    }
    fn press() -> Actions {
        Actions {
            echo: true,
            ..Default::default()
        }
    }
    /// 순간이동하지 않는다. 지나온 자취를 한 방향으로 되짚어 정한 틱에 처음 자리에 닿는다.
    #[test]
    fn recall_retraces_the_path_and_lands_on_time() {
        let mut w = walked(Scene::Footwork);
        let t = Tuning::default();
        let home = w.echo.anchor().unwrap().body.x;
        let mut last = w.player.body.x;
        let far = last - home;
        w.step(press(), t);
        for _ in 1..REWIND {
            assert!(w.echo.rewind().is_some());
            assert!(w.player.body.x <= last && last - w.player.body.x < far * 0.12);
            last = w.player.body.x;
            w.step(Actions::default(), t);
        }
        assert!(w.echo.rewind().is_none());
        assert_eq!(w.player.body.x, home);
        assert!(w.echo.ghost.is_some());
    }
    /// 되짚는 내내, 그리고 닿은 뒤 정한 틱까지 맞지 않고 그다음에는 맞는다.
    #[test]
    fn recall_cannot_be_hit_until_the_guard_ends() {
        let mut w = walked(Scene::Footwork);
        let t = Tuning::default();
        for n in 0..u32::from(REWIND) + u32::from(RETURN_GUARD) - 1 {
            w.step(if n == 0 { press() } else { Actions::default() }, t);
            assert!(!w.player.can_be_hit(), "{n}");
        }
        w.step(Actions::default(), t);
        assert!(w.player.can_be_hit() && w.echo.guard == 0);
    }
    /// 되짚는 동안 누른 공격은 닿자마자 나간다.
    #[test]
    fn attack_pressed_while_rewinding_waits_for_the_landing() {
        let mut w = walked(Scene::Footwork);
        let t = Tuning::default();
        w.step(press(), t);
        for n in 1..REWIND {
            assert!(w.player.attack_age.is_none());
            w.step(
                Actions {
                    attack: n == 6,
                    ..Default::default()
                },
                t,
            );
        }
        assert!(w.player.attack_age.is_some());
    }
    /// 되짚는 동안에는 겨누느라 느려지지 않는다. 누르고 있으면 닿은 뒤부터 겨눈다.
    #[test]
    fn hook_held_while_rewinding_aims_after_the_landing() {
        let mut w = walked(Scene::Footwork);
        let t = Tuning::default();
        w.step(press(), t);
        let hold = |n: u8| Actions {
            hook: n == 6,
            hook_held: n >= 6,
            ..Default::default()
        };
        for n in 1..REWIND {
            assert!(!w.line.focus.aiming());
            w.step(hold(n), t);
        }
        assert!(w.echo.rewind().is_none() && w.line.focus.aiming());
    }
    /// 왼쪽을 보며 기다리다 오른쪽으로 돌아선다. 왼손 엄지를 뗀 터치에서는 스틱이 0으로 온다.
    fn turned_right() -> (World, Tuning) {
        let (mut w, t) = (World::new(Scene::Dummy), Tuning::default());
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
            while w.echo.rewind().is_some() {
                let lean = Actions {
                    axis,
                    ..Default::default()
                };
                w.step(lean, t);
            }
            assert!((w.player.body.x - back.body.x).abs() <= t.speed);
            // 스틱을 밀고 있으면 민 쪽, 아니면 보던 쪽이다.
            assert_eq!(w.player.face, if axis < 0. { -1. } else { 1. });
        }
    }
    /// 몸이 보던 쪽을 지켜도 잔상은 그때 보던 쪽으로 그때 벤 자리를 벤다.
    #[test]
    fn the_echo_still_faces_and_cuts_as_recorded() {
        let (mut w, t) = turned_right();
        // 쫓을 적이 가까이 없을 때의 이야기다.
        w.enemies[0].body.x = 900.;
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
        while w.echo.rewind().is_some() {
            w.step(Actions::default(), t);
        }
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
    /// 돌아갈 자리가 막혔으면 쓰지 않은 것으로 친다. 적도 맞지 않고 기억한 베기도 남는다.
    #[test]
    fn a_blocked_return_spends_nothing() {
        let (mut w, t) = turned_right();
        w.step(
            Actions {
                attack: true,
                ..Default::default()
            },
            t,
        );
        for _ in 0..20 {
            w.step(Actions::default(), t);
        }
        let (hp, marks) = (w.enemies[0].hp, w.echo.shade.marks());
        assert!(marks > 0);
        let free = w.echo.history[1].body;
        for blocked in [true, false] {
            // 누른 틱에는 아직 기록하기 전이라 맨 앞이 돌아갈 자리다.
            w.echo.history[0].body = if blocked {
                Aabb { y: 460., ..free }
            } else {
                free
            };
            w.step(press(), t);
            assert_eq!(w.echo.uses, u32::from(!blocked));
            assert_eq!(w.echo.rewind().is_none(), blocked);
            if blocked {
                assert_eq!((w.enemies[0].hp, w.echo.shade.marks()), (hp, marks));
            }
        }
    }
}
