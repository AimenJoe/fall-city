//! 첫 장면(docs/story/scenario.md 1막). 장갑을 돌려주고, 줄을 당기고, 집이 따라온다.
//! 사고는 플레이어가 당긴 끝에 일어난다. 그 전에는 어디로 가라고도, 무엇을 구하라고도 하지 않는다.
use crate::{
    hook::Event as Scene,
    input::Actions,
    station::Chapter,
    world::{Event, World},
};
use macroquad::math::vec2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Beat {
    Walk,
    /// 창구에서 장갑의 짝을 맞추고 도장을 찍는다. 보는 장면이다.
    #[default]
    Match,
    /// 세탁소에서 목도리를 빨랫줄에 걸어 보낸다. 가서 잡는다.
    Scarf,
    /// 잡은 줄을 왼쪽으로 당긴다.
    Pull,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Claim {
    #[default]
    Waiting,
    Asked,
    Found,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Opening {
    pub beat: Beat,
    pub claim: Claim,
    pub roster: bool,
    pub inspected: bool,
    pub note: u16,
    /// 손님이 비키는 걸음의 이전·현재 위치. 접수 판정은 창구에 고정한다.
    aside: (f32, f32),
    /// 이 박자가 시작하고 지난 틱.
    pub age: u16,
    /// 줄을 당긴 몫(0~1).
    pub pull: f32,
    /// 당기지 않고 줄만 쥐고 선 틱.
    pub still: u16,
    // 대상 앞에서 위 입력을 새로 시작한다. 수평 이동에서 바로 위로 돌려도 된다.
    pub(crate) engage: Option<u8>,
    /// 줄을 잡은 자리.
    from: f32,
}
/// 장갑을 뒤집는 때, 도장을 찍는 때, 손님이 물러나는 때.
pub const TURN: u16 = 110;
pub const STAMP: u16 = 210;
const DONE: u16 = 270;
/// 눌러서 다음 때로 넘길 수 있기까지. 메뉴를 고른 손이 첫 줄을 지우지 않는다.
const HOLD: u16 = 30;
/// 길잡이가 창구 안쪽에 선 자리와, 창구, 장갑을 찾으러 온 손님이 선 자리.
pub const INSIDE: f32 = 88.;
pub const DESK: f32 = 142.;
pub const GUEST: f32 = 228.;
/// 창구를 다 돌아 나온 자리. 그 전에는 몸이 창구 뒤로 지난다.
pub const OUT: f32 = DESK + 62.;
/// 줄을 놓고 이만큼 서 있으면 당기는 법을 다시 알린다.
pub const STILL: u16 = 180;
/// 줄이 잘리는 때. 집이 떨어지는 동안이고, 줄을 다 당긴 뒤로 지난 틱이다.
pub const CUT: u16 = 44;
pub const DOWN: u16 = CUT + 53;
/// 목도리가 걸린 자리.
pub const SCARF: f32 = 330.;
/// 다 당기면 물러선 거리와, 그만큼 끌려온 집.
pub const BACK: f32 = 112.;
pub const DRAG: f32 = 86.;
/// 손이 목도리에 닿는 거리.
const GRASP: f32 = 26.;
/// 한 틱에 물러서는 걸음.
const STEP: f32 = 0.9;

pub fn strain(pull: f32) -> f32 {
    -0.035 - 0.16 * (pull * std::f32::consts::PI * 4.).sin().powi(2)
}
impl Opening {
    fn turn(&mut self, beat: Beat) {
        (self.beat, self.age) = (beat, 0);
    }
    fn make_room(&mut self, dx: f32, stopped: bool) {
        let last = self.aside.1;
        // 지나가는 사람을 따라가지 않는다. 가운데서 조금 움직여도 방향을 유지한다.
        let goal = if stopped && dx.abs() < 60. {
            let side = if dx.abs() < 10. && last != 0. {
                last.signum()
            } else if dx > 0. {
                -1.
            } else {
                1.
            };
            side * ((60. - dx.abs()) / 20.).min(1.)
        } else {
            0.
        };
        self.aside = (last, last + (goal - last).clamp(-0.1, 0.1));
    }
    pub fn greeting(&self, alpha: f32) -> f32 {
        let (prev, now) = self.aside;
        let u = prev + (now - prev) * alpha;
        u * u.abs() * (3. - 2. * u.abs())
    }
    /// 줄을 쥐고 물러선 자리.
    pub fn stood(&self) -> f32 {
        self.from - BACK * self.pull
    }
    /// 다음 때.
    fn mark(&self) -> u16 {
        [TURN, STAMP, DONE]
            .into_iter()
            .find(|&m| m > self.age)
            .unwrap_or(DONE)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Guest,
    Roster,
    Freight,
    Mechanic,
    Device,
    Lever,
    Winch,
    Bag,
    Send,
    Door,
}
impl World {
    /// 터치 표시와 틱에서 같은 거리·층·사건 조건을 검사한다.
    pub fn nearby(&self) -> Option<Target> {
        use Target::*;
        let p = &self.player;
        if !p.grounded
            || p.hp == 0
            || p.hurt != 0
            || p.attack_age.is_some()
            || p.dash != 0
            || self.telling()
            || self.route.hoist.is_some()
        {
            return None;
        }
        if self
            .opening()
            .is_some_and(|o| o.beat == Beat::Walk && !o.roster)
            && p.body.bottom() == 1400.
            && (p.body.mid() - 172.).abs() < 62.
        {
            Some(Roster)
        } else if self.opening().is_some_and(|o| {
            o.beat == Beat::Walk
                && o.claim != Claim::Found
                && (!o.inspected || o.claim == Claim::Asked)
        }) && p.body.bottom() == 1600.
            && (p.body.mid() - 991.).abs() < 54.
        {
            Some(Freight)
        } else if self.at_guest() {
            Some(Guest)
        } else if self.by_mechanic() {
            Some(Mechanic)
        } else if self.at_device() {
            Some(Device)
        } else if let Some(target) = self.east_target() {
            Some(target)
        } else if self.press_lever() {
            Some(Lever)
        } else if self.route.gate_armed() && self.route.can_enter(&p.body, &self.line) {
            Some(Door)
        } else {
            None
        }
    }

    /// 첫 장면이 아직 끝나지 않았는가.
    pub fn opening(&self) -> Option<Opening> {
        let r = &self.route;
        (r.continuous && r.room.open() && r.chapter == Chapter::Search).then_some(r.opening)
    }
    pub fn at_guest(&self) -> bool {
        self.opening()
            .is_some_and(|o| o.beat == Beat::Walk && o.claim != Claim::Asked)
            && self.player.body.bottom() == self.line.map.start.y
            && (self.player.body.mid() - GUEST).abs() < 76.
    }
    pub fn by_mechanic(&self) -> bool {
        self.route.continuous
            && self.route.room.open()
            && self.route.chapter == Chapter::Filed
            && !self.telling()
            && (1230. ..1460.).contains(&self.player.body.mid())
            && self.player.body.bottom() == self.line.map.start.y
    }
    pub fn at_device(&self) -> bool {
        let r = &self.route;
        r.continuous
            && r.room.open()
            && r.chapter == Chapter::Hook
            && r.boss
            && !r.ability
            && r.finds.drained
            && self.player.grounded
            && self.player.body.bottom() > 2700.
            && self.player.body.mid() < 440.
            && self.line.bell_near(self.player.body).is_some()
    }
    pub(crate) fn engage(&mut self, a: Actions) {
        let near = self.nearby().is_some_and(|target| target != Target::Door);
        let hand = &mut self.route.opening.engage;
        *hand = if !near || a.attack || a.jump || a.dodge {
            None
        } else if a.use_near.is_some() {
            Some(18)
        } else if a.vertical >= 0 {
            Some(0)
        } else if a.axis.abs() > 0.3 {
            // 대각선은 이동이다. 그 자리에서 위로 돌리면 처음부터 다시 센다.
            hand.map(|_| 0)
        } else {
            hand.map(|n| n.saturating_add(1))
        };
    }
    /// 첫 장면의 한 틱. 줄을 쥔 동안에는 몸을 여기서 움직이고 참을 돌려준다.
    pub(crate) fn open_scene(&mut self) -> bool {
        let Some(mut o) = self.opening() else {
            return false;
        };
        o.age = o.age.saturating_add(1);
        let a = self.pending;
        let mut held = false;
        let target = self.nearby();
        let p = &self.player;
        o.make_room(
            p.body.mid() - GUEST,
            o.beat == Beat::Walk && p.body.bottom() == self.line.map.start.y && p.vx.abs() < 0.5,
        );
        match o.beat {
            Beat::Walk => {
                self.pending.attack = false;
                o.note = o.note.saturating_sub(1);
                let p = &mut self.player;
                o.still = if p.grounded && p.vx.abs() < 0.1 {
                    o.still.saturating_add(1)
                } else {
                    0
                };
                if o.engage == Some(18) {
                    self.pending = Actions::default();
                    p.vx = 0.;
                    o.engage = None;
                    o.note = 240;
                    match target {
                        Some(Target::Roster) => {
                            o.roster = true;
                            self.events.push(Event::Lift);
                        }
                        Some(Target::Freight) if o.claim == Claim::Asked => {
                            o.claim = Claim::Found;
                            self.events.push(Event::Unlock);
                        }
                        Some(Target::Freight) => o.inspected = true,
                        Some(Target::Guest) if o.claim == Claim::Found => {
                            p.face = 1.;
                            o.turn(Beat::Match);
                        }
                        Some(Target::Guest) => {
                            o.claim = Claim::Asked;
                            p.face = if p.body.mid() > GUEST { -1. } else { 1. };
                        }
                        _ => {}
                    }
                }
            }
            Beat::Match => {
                self.pending = Actions::default();
                // 말을 건 자리에서 창구 안으로 걸어간다.
                let p = &mut self.player;
                let left = INSIDE - p.body.mid();
                if left.abs() > 1. {
                    p.face = left.signum();
                    p.vx = left.clamp(-4., 4.);
                    p.body.x += p.vx;
                    o.age = 0;
                    self.route.opening = o;
                    return true;
                }
                p.vx = 0.;
                // 창구 너머 손님을 본다.
                self.player.face = 1.;
                let since = o.age
                    - [0, TURN, STAMP]
                        .into_iter()
                        .rfind(|&m| m <= o.age)
                        .unwrap_or(0);
                if (a.attack || a.jump) && since >= HOLD {
                    o.age = o.mark();
                }
                if o.age == STAMP {
                    self.events.push(Event::Unlock);
                }
                if o.age >= DONE {
                    o.turn(Beat::Scarf);
                }
            }
            Beat::Scarf => {
                self.pending.attack = false;
                let p = &mut self.player;
                // 손이 닿을 만큼 다가서면 잡는다. 지나쳐 가지는 못한다.
                if p.body.mid() >= SCARF - GRASP {
                    p.body.x = p.body.x.min(SCARF - p.body.w * 0.5);
                    self.pending.axis = self.pending.axis.min(0.);
                    p.vx = p.vx.min(0.);
                    if p.grounded {
                        // 걷던 몸은 손이 줄에 닿은 그 자리에서 멎는다.
                        o.from = p.body.mid();
                        o.turn(Beat::Pull);
                        self.pending = Actions::default();
                    }
                }
            }
            Beat::Pull => {
                held = true;
                // 이 틱은 줄의 규칙을 거치지 않으므로, 지난 틱에 울린 것을 여기서 비운다.
                self.line.events.clear();
                self.pending = Actions::default();
                let before = o.pull;
                let on = a.axis < -0.3;
                o.still = if on { 0 } else { o.still.saturating_add(1) };
                if on {
                    o.pull = (o.pull + STEP / BACK).min(1.);
                }
                let p = &mut self.player;
                p.body.x = o.stood() - p.body.w * 0.5;
                (p.vx, p.vy, p.face, p.grounded) = (if on { -STEP } else { 0. }, 0., 1., true);
                // 돌을 긁으며 끌려온다. 뒤로 갈수록 크게 울린다.
                let house = vec2(400. - DRAG * o.pull, p.body.bottom());
                for (at, jolt) in [(0.1, 0.25), (0.35, 0.35), (0.6, 0.5), (0.85, 0.7)] {
                    if before < at && o.pull >= at {
                        self.line.events.push(Scene::Crash(house, jolt));
                    }
                }
                if o.pull >= 1. {
                    self.route.chapter = Chapter::Filed;
                    self.route.news = crate::station::FILED;
                    self.player.vx = 0.;
                    self.player.look_ticks = 0;
                }
            }
        }
        self.route.opening = o;
        held
    }
    /// 줄이 잘리고, 집이 승강장 끝을 부수며 지나, 구름 밑에서 마지막으로 울린다.
    pub(crate) fn house_falls(&mut self) {
        if !self.telling() || !self.route.continuous {
            return;
        }
        let floor = self.line.map.start.y;
        let age = crate::station::FILED - self.route.news;
        for (at, up, jolt) in [(CUT, 210., 0.5), (CUT + 22, 0., 0.9), (CUT + 40, 0., 1.)] {
            if age == at {
                let p = vec2(455. - DRAG, floor - up);
                self.line.events.push(Scene::Crash(p, jolt));
            }
        }
    }
    /// 아직 칼을 쥐지 않은 접수원인가. 신고를 다 듣고 나서야 쥐고 나선다.
    pub fn unarmed(&self) -> bool {
        self.opening().is_some() || self.route.continuous && self.telling()
    }
    /// 이 장면에서 듣지 않는 조작인가. 버튼을 흐리게 두어, 켜져 있는데 안 듣는 일이 없게 한다.
    pub fn deaf(&self, act: usize) -> bool {
        match self.opening().map(|o| o.beat) {
            Some(Beat::Walk | Beat::Scarf) => act == 0,
            Some(_) => true,
            None => self.route.continuous && self.telling(),
        }
    }
}

#[cfg(test)]
mod arrival_tests {
    use super::*;
    #[test]
    fn turn_from_running_into_the_pipe_to_up_without_a_neutral_tick() {
        for diagonal in [false, true] {
            let mut w = World::story();
            w.route.chapter = Chapter::Filed;
            w.stand(vec2(1300., 2160.));
            w.player.grounded = true;
            let mut step = |axis, vertical| {
                w.step(
                    Actions {
                        axis,
                        vertical,
                        ..Default::default()
                    },
                    Default::default(),
                );
                (w.route.chapter, w.player.body.x)
            };
            for _ in 0..60 {
                assert_eq!(step(1., 0).0, Chapter::Filed);
            }
            assert_eq!(step(1., 0).1, 1432.);
            if diagonal {
                for _ in 0..30 {
                    assert_eq!(step(1., -1).0, Chapter::Filed);
                }
            }
            for _ in 0..17 {
                assert_eq!(step(0., -1).0, Chapter::Filed);
            }
            assert_eq!(step(0., -1).0, Chapter::Dodge);
        }
    }

    #[test]
    fn guest_steps_aside_then_returns_to_the_counter() {
        for aside in [-1., 1.] {
            let mut o = Opening::default();
            for _ in 0..10 {
                o.make_room(-12. * aside, true);
            }
            assert_eq!(o.greeting(1.), aside);
            o.make_room(2. * aside, true);
            assert_eq!(o.greeting(1.), aside);
            for _ in 0..10 {
                o.make_room(0., false);
            }
            assert_eq!(o.greeting(1.), 0.);
        }
    }
    #[test]
    fn arrivals_cross_the_upper_gallery_on_foot() {
        let mut w = World::arrival();
        let mut landed = false;
        let mut turned = false;
        for i in 0..650 {
            let p = &w.player;
            if p.grounded && p.body.bottom() == 1400. {
                landed = true;
            }
            if p.grounded && p.body.bottom() == 1680. {
                turned = true;
            }
            let a = Actions {
                axis: if i < 100 {
                    0.
                } else if turned {
                    -1.
                } else {
                    1.
                },
                jump: p.grounded && p.body.mid() > 315. && !turned && p.body.bottom() == 1400.,
                jump_held: true,
                attack: true,
                dodge: true,
                echo: true,
                hook: true,
                ..Default::default()
            };
            w.step(a, Default::default());
            assert!(w.player.attack_age.is_none() && !w.line.hanging() && w.echo.uses == 0);
            if w.player.body.bottom() == 2160. && w.player.grounded {
                break;
            }
        }
        assert!(
            landed && turned && w.route.opening.beat == Beat::Walk,
            "{:?} {:?}",
            w.route.opening,
            w.player.body
        );
        assert!(w.player.grounded && w.player.body.mid() < DESK);
        let mut go = |axis, vertical, n| {
            for _ in 0..n {
                w.step(
                    Actions {
                        axis,
                        vertical,
                        ..Default::default()
                    },
                    Default::default(),
                );
            }
            (w.route.opening.beat, w.player.body.mid())
        };
        let (beat, x) = go(1., -1, 120);
        assert!(beat == Beat::Walk && x > SCARF);
        assert!((0..150).any(|_| go(-1., 0, 1).1 <= 230.));
        assert_eq!(go(0., 0, 60).0, Beat::Walk);
        assert_eq!(go(0., -1, 17).0, Beat::Walk);
        assert_eq!(go(0., 0, 1).0, Beat::Walk);
        assert_eq!(go(0., -1, 18).0, Beat::Walk);
        assert_eq!(go(0., -1, 120).0, Beat::Walk);
        assert_eq!(w.route.opening.claim, Claim::Asked);
        assert_eq!(w.nearby(), None);
        fn run(w: &mut World, axis: f32, jump: bool, n: usize) {
            for i in 0..n {
                w.step(
                    Actions {
                        axis,
                        jump: jump && i == 0,
                        jump_held: jump,
                        ..Default::default()
                    },
                    Default::default(),
                );
            }
        }
        let walk = |w: &mut World, x: f32| {
            let d = (x - w.player.body.mid()).signum();
            for _ in 0..300 {
                if (x - w.player.body.mid()) * d < 3. {
                    break;
                }
                run(w, d, false, 1);
            }
            run(w, 0., false, 12);
            assert!(
                (x - w.player.body.mid()).abs() < 25.,
                "walk to {x} {:?}",
                w.player.body
            );
        };
        walk(&mut w, 414.);
        for floor in [2040., 1920., 1800., 1680.] {
            run(&mut w, 0., true, 60);
            assert_eq!(w.player.body.bottom(), floor, "{:?}", w.player.body);
        }
        walk(&mut w, 840.);
        run(&mut w, 1., true, 45);
        walk(&mut w, 993.);
        assert_eq!(w.nearby(), Some(Target::Freight));
        run(&mut w, 0., false, 20);
        assert_eq!(w.route.opening.claim, Claim::Asked);
        for target in [Target::Freight, Target::Guest] {
            if target == Target::Guest {
                run(&mut w, -1., false, 310);
                walk(&mut w, GUEST);
            }
            assert_eq!(w.nearby(), Some(target));
            w.step(
                Actions {
                    use_near: Some(target),
                    ..Default::default()
                },
                Default::default(),
            );
            assert_eq!(w.route.opening.claim, Claim::Found);
        }
        assert_eq!(w.route.opening.beat, Beat::Match);
        run(&mut w, 0., false, 340);
        assert_eq!(w.route.opening.beat, Beat::Scarf);
    }
}
/// 장갑을 돌려주고 줄을 끝까지 당긴 세계. 집이 막 떨어지려 한다.
#[cfg(test)]
pub(crate) fn dragged() -> World {
    let mut w = World::story();
    for _ in 0..900 {
        let Some(o) = w.opening() else { break };
        let a = Actions {
            axis: if o.beat == Beat::Pull { -1. } else { 1. },
            ..Default::default()
        };
        w.step(a, Default::default());
    }
    assert!(w.opening().is_none());
    w
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::Tuning;

    fn go(w: &mut World, a: Actions, n: usize) {
        for _ in 0..n {
            w.step(a, Tuning::default());
        }
    }
    /// 가만히 있어도 장갑은 돌아가지만, 줄은 당기는 손이 있어야 온다. 놓으면 그 자리에 멎는다.
    #[test]
    fn the_house_comes_only_as_far_as_it_is_pulled() {
        let mut w = World::story();
        let still = Actions::default();
        let left = Actions { axis: -1., ..still };
        let right = Actions { axis: 1., ..still };
        assert!(w.player.grounded || w.line.map.start.y == w.player.body.bottom());
        go(&mut w, right, 100);
        assert_eq!(w.player.body.mid(), INSIDE);
        go(&mut w, still, 200);
        assert_eq!(w.opening().unwrap().beat, Beat::Scarf);
        go(&mut w, still, 300);
        assert_eq!(w.opening().unwrap().beat, Beat::Scarf);
        go(&mut w, right, 150);
        assert_eq!(w.opening().unwrap().beat, Beat::Pull);
        go(&mut w, still, 200);
        assert_eq!(w.opening().unwrap().pull, 0.);
        go(&mut w, left, 60);
        let half = w.opening().unwrap().pull;
        go(&mut w, still, 60);
        assert!(half > 0.3 && w.opening().unwrap().pull == half);
        go(&mut w, left, 120);
        assert!(w.opening().is_none() && w.telling());
        assert_eq!((w.player.hp, w.player.grounded), (6, true));
    }
    /// 집은 소리 없이 떨어지지 않는다. 자르고, 부수고, 밑에서 한 번 더 크게 울린다.
    #[test]
    fn the_house_falls_with_three_blows() {
        let mut w = dragged();
        let mut blows = vec![];
        while w.telling() {
            assert!(w.unarmed() && w.deaf(0) && w.deaf(1));
            go(&mut w, Actions::default(), 1);
            blows.extend(w.line.events.iter().filter_map(|e| match e {
                Scene::Crash(_, k) => Some((crate::station::FILED - w.route.news, *k)),
                _ => None,
            }));
        }
        let when: Vec<_> = blows.iter().map(|b| b.0).collect();
        assert_eq!(when, [CUT, CUT + 22, CUT + 40]);
        assert!(blows.windows(2).all(|b| b[0].1 < b[1].1));
        // 신고를 들은 손은 칼을 쥐고, 버튼도 다시 듣는다.
        assert!(!w.unarmed() && !w.deaf(0) && !w.deaf(1));
    }
    /// 반쯤 당기고 멈춘 손에는 당기라는 말이 다시 나온다.
    #[test]
    fn a_hand_that_stops_halfway_is_counted() {
        let mut w = World::story();
        let still = Actions::default();
        while w.opening().is_some_and(|o| o.beat != Beat::Pull) {
            go(&mut w, Actions { axis: 1., ..still }, 1);
        }
        go(&mut w, Actions { axis: -1., ..still }, 70);
        let o = w.opening().unwrap();
        assert!(o.pull > 0.4 && o.still == 0);
        go(&mut w, still, usize::from(STILL) + 1);
        assert!(w.opening().unwrap().still > STILL);
        go(&mut w, Actions { axis: -1., ..still }, 1);
        assert_eq!(w.opening().unwrap().still, 0);
    }
    /// 연타하는 손도 줄마다 반 초는 본다. 뛰어서 목도리를 넘어가지 못한다.
    #[test]
    fn a_mashing_hand_reaches_the_rope_without_passing_it() {
        let mut w = World::story();
        let mut ticks = 0;
        while w.opening().is_some_and(|o| o.beat != Beat::Pull) {
            let a = Actions {
                axis: 1.,
                jump: ticks % 7 == 0,
                jump_held: true,
                attack: ticks % 5 == 0,
                dodge: ticks % 11 == 0,
                ..Default::default()
            };
            w.step(a, Tuning::default());
            assert!(w.player.body.mid() <= SCARF + 9., "{}", w.player.body.mid());
            ticks += 1;
            assert!(ticks < 900);
        }
        assert!(ticks > 3 * i32::from(HOLD));
    }
}
