use crate::{
    collision::Aabb,
    enemy::{Enemy, Kind},
    input::Actions,
    player::Player,
    tuning::Tuning,
    world::{Event, World},
};
pub const PAD: Aabb = Aabb::new(300., 480., 180., 6.);
#[derive(Default, Copy, Clone, PartialEq, Debug)]
#[repr(u8)]
pub enum Room {
    #[default]
    Arena,
    Lab,
    A,
    B,
    C,
    D,
    E,
    Drill,
}
use Room::*;
#[derive(Default, Clone, Debug)]
pub struct Route {
    pub room: Room,
    pub ability: bool,
    pub shortcut: bool,
    pub reward: bool,
    pub boss: bool,
    pub wins: u8,
    pub deaths: u32,
    pub lifts: u32,
    pub speed: f32,
    pub apex: f32,
    pub impact: f32,
    spent: bool,
    pub checkpoint: Room,
    pub notice: u8,
    pub unlock_tick: u64,
    pub return_tick: u64,
    pub beacon_tick: u64,
}
impl Route {
    pub fn new(s: usize) -> Self {
        Self {
            room: match s {
                6 => Lab,
                7 => A,
                8 => Drill,
                _ => Arena,
            },
            ability: s == 6,
            checkpoint: if s == 6 { Lab } else { A },
            ..Self::default()
        }
    }
    pub fn active(&self) -> bool {
        self.room != Arena
    }
    pub fn pad(&self) -> bool {
        matches!(self.room, Lab | A | C | D)
    }
    pub fn ledge(&self) -> Option<Aabb> {
        match self.room {
            A | D | Lab => Some(Aabb::new(185., 290., 385., 12.)),
            Drill => Some(Aabb::new(350., 390., 260., 10.)),
            C => Some(Aabb::new(265., 320., 260., 12.)),
            _ => None,
        }
    }
    pub fn title(&self) -> &'static str {
        match self.room {
            A => "A   /   BROKEN LANDING",
            B => "B   /   LOW ARCADE",
            C => "C   /   RELAY WORKSHOP",
            D => "D   /   RETURN SHAFT",
            E => "E   /   LOOKOUT",
            Lab => "LAB   /   LIFT TRIAL",
            Drill => "09   /   FOOTWORK",
            Arena => "",
        }
    }
    pub fn hint(&self) -> &'static str {
        match self.room {
            A if !self.ability => "Balcony too high. Power pads in C.    /    B",
            A if !self.shortcut => "Seal locked. Reach the upper link in D.",
            A => "Link open. The old balcony is in reach.",
            B => "< A    Evade or fight both guards.    C >",
            C if !self.ability => "Walk through the gold relay to power pads.",
            C => "< B    Land on gold stripes.    D >",
            D => "Upper link to A. Keeper fight optional.",
            E if !self.reward => "< Optional beacon     |     Next exit >",
            E => "Beacon lit. Take the right exit to finish.",
            Drill => "Tap / hold. Turn between the flags.",
            Lab => "Jump and land on gold stripes to bounce.",
            _ => "",
        }
    }
}
impl World {
    fn enter(&mut self, room: Room, x: f32) {
        self.echo = Default::default();
        self.visited |= 1 << room as u8;
        let r = &mut self.route;
        r.room = room;
        r.notice = 0;
        r.spent = false;
        self.pending = Actions::default();
        self.freeze = 0;
        self.projectiles.clear();
        self.enemies.clear();
        let hp = self.player.hp;
        self.player = Player::new();
        self.player.body.x = x;
        self.player.face = if x > 500. { -1. } else { 1. };
        self.player.hp = hp;
        if r.checkpoint != room && matches!(room, B | D | E) {
            r.checkpoint = room;
            self.player.hp = 6;
            r.notice = 90;
        }
        if r.wins & (1 << room as u8) == 0 {
            let mob: &[(Kind, f32)] = match room {
                B => &[(Kind::Patrol, 460.), (Kind::Leaper, 760.)],
                C => &[(Kind::Flyer, 770.)],
                D => &[(Kind::Boss, 640.)],
                _ => &[],
            };
            self.enemies
                .extend(mob.iter().map(|&(k, x)| Enemy::new(k, x)));
        }
    }
    pub fn respawn(&mut self) {
        self.route.deaths += 1;
        self.player.hp = 6;
        self.enter(self.route.checkpoint, 140.);
        self.route.notice = 90;
    }
    pub fn surface(&mut self, t: Tuning, before: f32) {
        let r = &mut self.route;
        let p = &mut self.player;
        r.notice = r.notice.saturating_sub(1);
        if let Some(s) = r.ledge() {
            if before <= s.y
                && p.body.bottom() >= s.y
                && p.body.x < s.right()
                && p.body.right() > s.x
                && p.vy >= 0.
            {
                p.body.y = s.y - p.body.h;
                p.grounded = true;
                p.jumping = false;
                p.vy = 0.;
            }
        }
        let over = (PAD.x..=PAD.right()).contains(&p.body.mid());
        if p.grounded && (!over || p.body.bottom() < 480.) {
            r.spent = false;
        }
        if p.grounded
            && p.body.bottom() == 480.
            && r.pad()
            && r.ability
            && before < 480.
            && p.impact > 0.
            && !r.spent
            && p.dash == 0
            && over
        {
            r.impact = p.impact.max(0.);
            r.speed = (t.launch
                + if t.variable {
                    (r.impact - 1.).max(0.) * 0.18
                } else {
                    0.
                })
            .min(18.);
            p.lift(r.speed);
            r.lifts += 1;
            r.spent = true;
            r.apex = 0.;
            self.events.push(Event::Lift);
        }
        if p.rising {
            r.apex = r.apex.max(480. - p.body.bottom());
        }
    }
    pub fn travel(&mut self, a: Actions) {
        let p = &self.player;
        let x = p.body.mid();
        let r = &mut self.route;
        if !self.enemies.is_empty()
            && self.enemies.iter().all(|e| e.hp == 0)
            && r.wins & (1 << r.room as u8) == 0
        {
            r.wins |= 1 << r.room as u8;
            self.projectiles.clear();
            r.boss |= r.room == D;
            self.events.push(Event::Win);
        }
        if r.room == C && !r.ability && x >= 226. {
            r.unlock_tick = self.ticks;
            r.ability = true;
            r.checkpoint = C;
            r.notice = 90;
            self.player.hp = 6;
            self.events.push(Event::Unlock);
        }
        let upper =
            self.player.grounded && self.player.body.bottom() == 290. && x < 290. && a.axis < 0.;
        let left = x <= 22. && a.axis < 0.;
        let right = x >= 938. && a.axis > 0.;
        match r.room {
            D if upper => {
                r.shortcut = true;
                r.checkpoint = A;
                if r.return_tick == 0 {
                    r.return_tick = self.ticks;
                }
                self.events.push(Event::Unlock);
                self.enter(A, 140.);
                self.route.notice = 100;
            }
            A if upper && r.shortcut => self.enter(E, 360.),
            A if left && r.shortcut => self.enter(D, 140.),
            A if right => self.enter(B, 80.),
            B if left => self.enter(A, 850.),
            B if right => self.enter(C, 80.),
            C if left => self.enter(B, 850.),
            C if right && r.ability => self.enter(D, 140.),
            D if left => self.enter(C, 850.),
            E if x < 110. && !r.reward => {
                r.beacon_tick = self.ticks;
                r.reward = true;
                self.events.push(Event::Unlock);
            }
            E if right => {
                self.cleared = true;
                self.events.push(Event::Win);
            }
            _ => {}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn drive(w: &mut World, x: f32, v: bool, done: impl Fn(&World) -> bool) {
        for _ in 0..840 {
            w.step(
                Actions {
                    axis: x,
                    jump: v && w.player.body.x >= 320. && w.player.grounded,
                    ..Default::default()
                },
                Tuning::default(),
            );
            if done(w) {
                return;
            }
        }
        panic!("stalled {:?} {:?}", w.route, w.player);
    }
    #[test]
    fn route_from_inputs_and_optional_reward() {
        for reward in [false, true] {
            let mut w = World::new(7);
            drive(&mut w, -1., false, |w| w.player.body.x == 0.);
            assert_eq!(w.route.room, A);
            drive(&mut w, 1., false, |w| w.route.room == B);
            drive(&mut w, 1., false, |w| w.route.room == C);
            assert!(!w.route.ability);
            drive(&mut w, 1., false, |w| w.route.room == D);
            assert!(w.route.ability);
            for room in [A, E] {
                drive(&mut w, 1., true, |w| w.player.rising);
                drive(&mut w, 0., false, |w| w.player.grounded);
                assert_eq!(w.player.body.bottom(), 290.);
                drive(&mut w, -1., false, |w| w.route.room == room);
            }
            if reward {
                drive(&mut w, -1., false, |w| w.route.reward);
            }
            drive(&mut w, 1., false, |w| w.cleared);
            assert_eq!(w.route.reward, reward);
            assert_eq!(w.route.deaths, 0);
            assert_eq!(w.route.lifts, 2);
            assert!(w.route.shortcut);
        }
    }
    #[test]
    fn two_curves_minimum_and_swept_landing() {
        for variable in [false, true] {
            let mut rises = vec![];
            for impact in [1., 8., 18.] {
                let mut w = World::new(6);
                w.player.body.x = 360.;
                w.player.body.y -= impact;
                w.player.vy = impact;
                let t = Tuning {
                    variable,
                    launch: 15.,
                    ..Tuning::default()
                };
                for _ in 0..80 {
                    w.step(
                        Actions {
                            ..Default::default()
                        },
                        t,
                    );
                }
                assert_eq!(w.route.lifts, 1);
                assert!(w.route.apex >= 210.);
                assert_eq!(w.player.body.bottom(), 290.);
                rises.push(w.route.apex);
            }
            assert_eq!(rises[2] > rises[0], variable);
        }
    }
    #[test]
    fn top_only_once() {
        let mut w = World::new(6);
        let t = Tuning::default();
        drive(&mut w, 1., false, |w| w.player.body.x > 330.);
        assert_eq!(w.route.lifts, 0);
        w.step(
            Actions {
                jump: true,
                ..Default::default()
            },
            t,
        );
        assert_eq!(w.route.lifts, 0);
        drive(&mut w, 0., false, |w| w.player.rising);
        for _ in 0..200 {
            w.step(Actions::default(), t);
        }
        assert_eq!(w.route.lifts, 1);
        assert_eq!(w.player.body.bottom(), 290.);
        w.player.dash = 3;
        w.player.impact = 3.;
        w.player.body.y = 432.;
        w.surface(t, 479.);
        assert_eq!(w.route.lifts, 1);
    }
    #[test]
    fn locked_and_ordinary_ground_ignore_lift() {
        for (s, x) in [(7, 360.), (6, 100.), (0, 360.)] {
            let mut w = World::new(s);
            w.player.body.x = x;
            for i in 0..60 {
                w.step(
                    Actions {
                        jump: i == 0,
                        jump_held: true,
                        ..Default::default()
                    },
                    Tuning::default(),
                );
                assert!(w.player.body.bottom() > 290.);
            }
            assert_eq!(w.route.lifts, 0);
        }
    }
    #[test]
    fn auto_landing_keeps_attack() {
        let mut w = World::new(6);
        w.player.body.x = 330.;
        w.player.body.y -= 10.;
        w.player.vy = 2.;
        for i in 0..5 {
            w.step(
                Actions {
                    attack: i == 0,
                    ..Default::default()
                },
                Tuning::default(),
            );
        }
        assert!(w.player.rising);
        assert_eq!(w.player.attack_id, 1);
        assert_eq!(w.route.lifts, 1);
    }
    #[test]
    fn respawn_keeps_progress_clears_damage_and_inputs() {
        let mut w = World::new(7);
        drive(&mut w, 1., false, |w| w.route.room == D);
        w.player.hp = 1;
        assert!(w.player.hurt_by(0.));
        w.step(
            Actions {
                attack: true,
                ..Default::default()
            },
            Tuning::default(),
        );
        assert!(w.route.ability);
        assert_eq!(w.route.room, D);
        assert_eq!(w.player.hp, 6);
        assert_eq!(w.route.deaths, 1);
        assert!(w.projectiles.is_empty());
        assert_eq!(w.player.body.x, 140.);
        w.step(Actions::default(), Tuning::default());
        assert_eq!(w.player.attack_age, None);
        assert!(!World::new(7).route.ability);
    }
    #[test]
    fn deterministic_route_trace() {
        fn run() -> Vec<(Room, u32, u32, u8)> {
            let mut w = World::new(7);
            (0..850)
                .map(|i| {
                    w.step(
                        Actions {
                            axis: if i < 620 { 1. } else { -1. },
                            attack: i % 21 == 0,
                            ..Default::default()
                        },
                        Tuning::default(),
                    );
                    (
                        w.route.room,
                        w.player.body.x.to_bits(),
                        w.player.body.y.to_bits(),
                        w.player.hp,
                    )
                })
                .collect()
        }
        assert_eq!(run(), run());
    }

    #[test]
    fn quick_tap_survives_zero_tick_and_hitstop() {
        let mut l = crate::input::Latch::default();
        l.push(Actions {
            attack: true,
            ..Default::default()
        });
        l.push(Actions::default());
        let mut w = World::new(6);
        w.player.body.x = 365.;
        w.player.body.y -= 1.;
        w.player.vy = 2.;
        w.freeze = 3;
        for _ in 0..4 {
            w.step(l.take(), Tuning::default());
        }
        assert!(!l.take().attack);
        assert!(w.player.attack_age.is_some());
        assert_eq!(w.route.lifts, 1);
    }
    #[test]
    fn upper_link_persists_after_respawn_and_opens_reverse_route() {
        let mut w = World::new(7);
        drive(&mut w, 1., false, |w| w.route.room == D);
        drive(&mut w, 1., true, |w| w.player.rising);
        drive(&mut w, 0., false, |w| w.player.grounded);
        drive(&mut w, -1., false, |w| w.route.room == A);
        w.player.hp = 0;
        w.step(Actions::default(), Tuning::default());
        assert!(w.route.shortcut && w.route.ability);
        drive(&mut w, -1., false, |w| w.route.room == D);
        assert!(w.route.return_tick > w.route.unlock_tick);
    }
}
