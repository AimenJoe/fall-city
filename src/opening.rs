//! 첫 장면(docs/story/scenario.md 1막). 장갑을 돌려주고, 줄을 당기고, 집이 따라온다.
//! 사고는 플레이어가 당긴 끝에 일어난다. 그 전에는 어디로 가라고도, 무엇을 구하라고도 하지 않는다.
use crate::{
    hook::Event as Scene,
    input::Actions,
    station::Chapter,
    world::{Event, World},
};
use macroquad::math::vec2;
mod lift;
use lift::Ride;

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
#[derive(Clone, Copy, Debug, Default)]
pub struct Opening {
    pub beat: Beat,
    /// 새 게임의 첫 낙하에서만 입력을 비운다. 저장이나 이어하기에는 쓰지 않는다.
    pub(crate) arriving: bool,
    pub ride: Ride,
    pub claim: Claim,
    /// 대화 중 손님이 창구로 걸어간 거리. 이동과 저장은 대사 재생에 의존하지 않는다.
    pub aside: f32,
    pub speaking: bool,
    /// 이 박자가 시작하고 지난 틱.
    pub age: u16,
    pub signal_age: u16,
    pub dan_left: u16,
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
pub const ENTRY: f32 = 88.;
pub const LIFT_X: f32 = 100.;
pub const INSIDE: f32 = 166.;
pub const DESK: f32 = 212.;
pub const GUEST: f32 = 264.;
/// 창구를 다 돌아 나온 자리. 그 전에는 몸이 창구 뒤로 지난다.
pub const OUT: f32 = DESK + 62.;
/// 줄을 놓고 이만큼 서 있으면 당기는 법을 다시 알린다.
pub const STILL: u16 = 180;
/// 줄이 잘리는 때. 집이 떨어지는 동안이고, 줄을 다 당긴 뒤로 지난 틱이다.
pub const CUT: u16 = 44;
/// 같은 박자에서 램프와 금속음이 시작한다. 마지막 긴 박자에만 걸쇠가 빠진다.
pub const SIGNAL: [(u16, u16); 3] = [(6, 7), (18, 7), (30, 18)];
pub fn latch_motion(o: Option<Opening>, alpha: f32) -> (f32, bool) {
    let Some(o) = o else { return (1., false) };
    let age = o.signal_age;
    let lit = SIGNAL
        .iter()
        .any(|&(start, len)| (start..start + len).contains(&age));
    let t = (age as f32 + alpha - SIGNAL[2].0 as f32) / 16.;
    (
        if t >= 0. {
            t.min(1.)
        } else if lit {
            0.14
        } else {
            0.
        },
        lit,
    )
}
pub const DOWN: u16 = CUT + 53;
/// 목도리가 걸린 자리.
pub const SCARF: f32 = 540.;
pub const PLATFORM: f32 = 1200.;
pub const GALLERY: f32 = 1680.;
pub const OFFSET: f32 = SCARF - 330.;
/// 다 당기면 물러선 거리와, 그만큼 끌려온 집.
pub const BACK: f32 = 112.;
pub const DRAG: f32 = 86.;
const GRIP: f32 = SCARF - 26.;
/// 한 틱에 물러서는 걸음.
const STEP: f32 = 0.9;

pub fn strain(pull: f32) -> f32 {
    -0.035 - 0.16 * (pull * std::f32::consts::PI * 4.).sin().powi(2)
}
impl Opening {
    fn turn(&mut self, beat: Beat) {
        (self.beat, self.age) = (beat, 0);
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
    Basket,
    Report,
    Grab,
    Lower,
    Lift,
    Return,
    Guest,
    Mechanic,
    Device,
    Lever,
    Winch,
    Bag,
    Send,
    Door,
    Ledger,
    Fold,
}
/// 대화 종료 직후 같은 자리에 남은 손가락을 다시 받지 않는다.
pub const RESPONSE: u16 = 18;
/// 하역장 동쪽 벽은 장갑을 찾을 때 지나쳐 버리지 않도록 짐칸 바로 뒤에 선다.
pub const QUAY_END: i32 = 60;
pub const QUAY_START: i32 = 42;
pub const BRIDGE_END: i32 = QUAY_START - 3;
pub const BRIDGE_START: i32 = 30;
pub const BASKET: f32 = QUAY_END as f32 * crate::hook::TILE - 65.;
pub const DOCK: f32 = 1480.;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Claim {
    #[default]
    None,
    Asked = 1,
    Found = 2,
    Paired = 3,
    Returned = 4,
}
impl Claim {
    pub fn has_blue(self) -> bool {
        matches!(self, Self::Found | Self::Paired)
    }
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
            || self.route.hoist.is_some()
        {
            return None;
        }
        if self.telling() {
            return (self.awaiting_report()
                && p.body.bottom() == 2160.
                && (120.0..=336.).contains(&p.body.mid()))
            .then_some(Report);
        }
        if let Some(o) = self.opening() {
            if o.beat == Beat::Scarf
                && p.body.bottom() == GALLERY
                && (SCARF - 40.0..=SCARF + 32.).contains(&p.body.mid())
                && p.vx.abs() < 0.1
            {
                return Some(Grab);
            }
            if o.ride.carrying() {
                return (o.ride == Ride::AtGallery).then_some(Lower);
            }
            if matches!(o.beat, Beat::Walk | Beat::Scarf)
                && p.body.bottom() == 2160.
                && o.ride == Ride::Parked
                && (54.0..=if o.beat == Beat::Scarf {
                    INSIDE + 1.
                } else {
                    116.
                })
                    .contains(&p.body.mid())
            {
                return Some(Lift);
            }
        }
        if self.at_guest() {
            let o = self.route.opening;
            if o.speaking && o.age < RESPONSE {
                return None;
            }
            Some(if self.route.opening.claim == Claim::Paired {
                Return
            } else {
                Guest
            })
        } else if self
            .opening()
            .is_some_and(|o| o.beat == Beat::Walk && !o.claim.has_blue())
            && p.body.bottom() == DOCK
            && (BASKET - 65.0..=BASKET + 51.).contains(&p.body.mid())
        {
            Some(Basket)
        } else if self.by_mechanic() || self.by_lender() {
            Some(Mechanic)
        } else if self.at_device() {
            Some(Device)
        } else if let Some(target) = self.east_target() {
            Some(target)
        } else if self.press_lever() {
            Some(Lever)
        } else if let Some(clue) = self.market_target() {
            use crate::enemy::Phase;
            let threatened = self.enemies.iter().any(|e| {
                e.hp > 0
                    && matches!(e.phase, Phase::Tell | Phase::Attack)
                    && (e.body.mid() - p.body.mid()).abs() < 300.
            });
            (!threatened).then_some(clue)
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
        self.opening().is_some_and(|o| o.beat == Beat::Walk)
            && self.player.body.bottom() == self.line.map.start.y
            && (self.player.body.mid() - GUEST).abs() < 108.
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
    pub fn by_lender(&self) -> bool {
        self.route.lending()
            && self.route.news <= crate::station::LANDED
            && self.player.body.bottom() == self.line.map.start.y
            && (self.player.body.mid() - crate::station::LENDER).abs() < 92.
    }
    pub(crate) fn engage(&mut self, a: Actions) {
        self.route.opening.engage = self.engagement(self.nearby(), a);
    }
    pub(crate) fn engagement(&self, target: Option<Target>, a: Actions) -> Option<u8> {
        let near = target.is_some_and(|target| target != Target::Door);
        let tapped = a.use_near.is_some() && a.use_near == target;
        let hand = self.route.opening.engage;
        if !near || a.attack || a.jump || a.dodge {
            None
        } else if tapped {
            Some(18)
        } else if a.vertical >= 0 {
            Some(0)
        } else if a.axis.abs() > 0.3 {
            // 대각선은 이동이다. 그 자리에서 위로 돌리면 처음부터 다시 센다.
            hand.map(|_| 0)
        } else {
            hand.map(|n| n.saturating_add(1))
        }
    }
    /// 첫 장면의 한 틱. 줄을 쥔 동안에는 몸을 여기서 움직이고 참을 돌려준다.
    pub(crate) fn open_scene(&mut self) -> bool {
        let Some(mut o) = self.opening() else {
            return false;
        };
        o.age = o.age.saturating_add(1);
        // 중층에 처음 발을 디딘 순간부터 센다. 대화와 왕복은 이 시계를 되돌리지 않는다.
        if o.signal_age > 0 || (self.player.grounded && self.player.body.bottom() >= GALLERY) {
            o.signal_age = o.signal_age.saturating_add(1);
        }
        let a = self.pending;
        if self.ride_station(&mut o, a) {
            self.route.opening = o;
            return true;
        }
        let mut held = false;
        match o.beat {
            Beat::Walk => {
                if !self.at_guest() {
                    o.speaking = false;
                }
                self.pending.attack = false;
                let p = &mut self.player;
                o.still = if p.grounded && p.vx.abs() < 0.1 {
                    o.still.saturating_add(1)
                } else {
                    0
                };
                if o.engage == Some(18) {
                    self.pending = Actions::default();
                    p.vx = 0.;
                    p.face = 1.;
                    o.engage = None;
                    match self.nearby() {
                        Some(Target::Basket) => {
                            o.speaking = false;
                            o.claim = if o.claim == Claim::Asked {
                                Claim::Paired
                            } else {
                                Claim::Found
                            };
                            o.age = 0;
                            self.events.push(Event::Unlock);
                        }
                        Some(Target::Guest) => {
                            o.speaking = true;
                            self.player.face = if self.player.body.mid() < GUEST + 28. {
                                1.
                            } else {
                                -1.
                            };
                            o.claim = if o.claim == Claim::Found {
                                Claim::Paired
                            } else {
                                Claim::Asked
                            };
                            o.age = 0;
                        }
                        Some(Target::Return) => o.turn(Beat::Match),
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
                    o.claim = Claim::Returned;
                    self.events.push(Event::Unlock);
                }
                if o.age >= DONE {
                    o.turn(Beat::Scarf);
                }
            }
            Beat::Scarf => {
                self.pending.attack = false;
                if o.engage == Some(18) && self.nearby() == Some(Target::Grab) {
                    let p = &mut self.player;
                    p.face = 1.;
                    o.still = 0;
                    o.dan_left = 0;
                    o.from = p.body.mid();
                    o.turn(Beat::Pull);
                    self.pending = Default::default();
                    held = true;
                }
            }
            Beat::Pull => {
                if o.from != GRIP {
                    o.from += (GRIP - o.from).clamp(-4., 4.);
                    self.player.body.x = o.from - self.player.body.w * 0.5;
                    self.player.face = 1.;
                    self.pending = Default::default();
                    self.route.opening = o;
                    return true;
                }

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
                let house = vec2(OFFSET + 400. - DRAG * o.pull, p.body.bottom());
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
        // 창구에서 멈춘 뒤에는 말을 걸기 전에도 두 얼굴이 보이게 한다.
        // 판정은 원래 창구 위치에 남고, 지나가는 동안에는 손님이 따라오지 않는다.
        let near = self.at_guest() && (self.player.body.mid() - GUEST).abs() < 48.;
        let aim = if o.beat == Beat::Walk && (o.speaking || (near && o.still >= 3)) {
            if self.player.body.mid() < GUEST + 28. {
                80.
            } else {
                -20.
            }
        } else {
            0.
        };
        o.aside += (aim - o.aside).clamp(-4., 4.);
        self.route.opening = o;
        held
    }
    /// 줄이 잘리고, 집이 승강장 끝을 부수며 지나, 구름 밑에서 마지막으로 울린다.
    pub(crate) fn house_falls(&mut self) {
        if !self.telling() || !self.route.continuous {
            return;
        }
        let floor = GALLERY;
        let age = crate::station::FILED - self.route.news;
        for (at, up, jolt) in [(CUT, 210., 0.5), (CUT + 22, 0., 0.9), (CUT + 40, 0., 1.)] {
            if age == at {
                let p = vec2(OFFSET + 455. - DRAG, floor - up);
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
            Some(Beat::Walk | Beat::Scarf) => act == 0 || self.route.opening.ride.carrying(),
            Some(_) => true,
            None => {
                self.route.continuous && self.telling() && (!self.awaiting_report() || act == 0)
            }
        }
    }
}

#[cfg(test)]
mod arrival_tests {
    use super::*;
    #[test]
    fn first_impact_consumes_airborne_edges_but_not_a_new_jump() {
        for held in [false, true] {
            let mut w = World::arrival();
            for _ in 0..60 {
                w.step(
                    Actions {
                        axis: 1.,
                        jump: true,
                        jump_held: true,
                        ..Default::default()
                    },
                    Default::default(),
                );
                if w.player.grounded {
                    break;
                }
            }
            assert!(w.player.grounded);
            assert_eq!(w.player.body.mid(), ENTRY);
            assert_eq!(w.player.body.bottom(), PLATFORM);
            w.step(
                Actions {
                    jump_held: held,
                    ..Default::default()
                },
                Default::default(),
            );
            assert!(w.player.grounded);
            w.step(
                Actions {
                    jump: true,
                    jump_held: true,
                    axis: 1.,
                    ..Default::default()
                },
                Default::default(),
            );
            assert!(w.player.vy < 0. && w.player.vx > 0.);
        }
    }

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
    fn the_latch_opens_before_the_player_touches_the_line() {
        let at = |age| {
            latch_motion(
                Some(Opening {
                    beat: Beat::Walk,
                    signal_age: age,
                    ..Default::default()
                }),
                0.,
            )
        };
        assert_eq!(at(14), (0., false));
        assert_eq!(at(18), (0.14, true));
        assert_eq!(at(27), (0., false));
        assert_eq!(at(47), (1., true));
        assert_eq!(at(48), (1., false));
        let mut w = World::arrival();
        w.stand(vec2(228., 2160.));
        w.player.grounded = true;
        for _ in 0..48 {
            w.step(Actions::default(), Default::default());
        }
        assert_eq!(latch_motion(w.opening(), 0.), (1., false));
        w.step(
            Actions {
                use_near: Some(Target::Guest),
                ..Default::default()
            },
            Default::default(),
        );
        assert_eq!(latch_motion(w.opening(), 0.), (1., false));
    }
    #[test]
    fn the_guest_makes_room_without_moving_the_return_target() {
        for x in [206., 240., 257., 274.] {
            let mut w = World::arrival();
            w.stand(vec2(x, 2160.));
            w.player.grounded = true;
            w.route.opening.claim = Claim::Paired;
            for _ in 0..30 {
                w.step(Actions::default(), Default::default());
            }
            assert_eq!(w.player.body.mid(), x);
            assert!((GUEST + w.route.opening.aside - x).abs() >= 48.);
            assert_eq!(w.nearby(), Some(Target::Return));
        }
    }

    #[test]
    fn arrivals_cross_the_upper_gallery_on_foot() {
        let mut w = World::arrival();
        let mut landed = false;
        let mut turned = false;
        for i in 0..650 {
            let p = &w.player;
            if p.grounded && p.body.bottom() == PLATFORM {
                landed = true;
            }
            if p.grounded && p.body.bottom() == GALLERY {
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
                jump: p.grounded && p.body.mid() > 315. && !turned && p.body.bottom() == PLATFORM,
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
        assert!(beat == Beat::Walk && x > GUEST);
        assert!((0..150).any(|_| go(-1., 0, 1).1 <= 230.));
        assert_eq!(go(0., 0, 60).0, Beat::Walk);
        assert_eq!(go(0., -1, 17).0, Beat::Walk);
        assert_eq!(go(0., 0, 1).0, Beat::Walk);
        assert_eq!(go(0., -1, 18).0, Beat::Walk);
        assert_eq!(go(0., 0, 340).0, Beat::Walk);
    }
}
/// 장갑을 돌려주고 줄을 끝까지 당긴 세계. 집이 막 떨어지려 한다.
#[cfg(test)]
pub(crate) fn dragged() -> World {
    let mut w = World::story();
    for _ in 0..1100 {
        let Some(o) = w.opening() else { break };
        let a = Actions {
            axis: if o.beat == Beat::Pull {
                -1.
            } else if o.beat == Beat::Scarf
                && w.player.body.bottom() == GALLERY
                && w.player.body.mid() < 506.
            {
                1.
            } else {
                0.
            },
            use_near: w
                .nearby()
                .filter(|t| matches!(t, Target::Lift | Target::Grab)),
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
        w.stand(vec2(514., GALLERY));
        go(
            &mut w,
            Actions {
                use_near: Some(Target::Grab),
                ..Default::default()
            },
            1,
        );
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
    #[test]
    fn pull_handoff_absorbs_catch_up_ticks_but_not_fresh_steering() {
        let left = Actions {
            axis: -1.,
            ..Default::default()
        };
        let right = Actions {
            axis: 1.,
            ..Default::default()
        };
        for ticks in [1, 5] {
            for fresh in [left, right] {
                let mut w = World::story();
                go(&mut w, right, 100);
                go(&mut w, Actions::default(), 200);
                w.stand(vec2(514., GALLERY));
                go(
                    &mut w,
                    Actions {
                        use_near: Some(Target::Grab),
                        ..Default::default()
                    },
                    1,
                );
                go(&mut w, left, 124);
                let end = w.opening().unwrap().from - BACK;
                let mut latch = crate::input::Latch::default();
                latch.push(left);
                for _ in 0..ticks {
                    go(&mut w, latch.take(), 1);
                }
                assert_eq!(
                    (w.player.body.mid(), w.player.face, w.player.vx),
                    (end, 1., 0.)
                );
                go(&mut w, right, 156 - ticks);
                assert!(w.telling());
                assert_eq!(
                    (w.player.body.mid(), w.player.face, w.player.vx),
                    (end, 1., 0.)
                );
                w.finish_report();
                go(&mut w, fresh, 1);
                assert_eq!(w.player.face, fresh.axis);
                assert!((w.player.body.mid() - end) * fresh.axis > 0.);
            }
        }
    }
    /// 집은 소리 없이 떨어지지 않는다. 자르고, 부수고, 밑에서 한 번 더 크게 울린다.
    #[test]
    fn the_house_falls_with_three_blows() {
        let mut w = dragged();
        let mut blows = vec![];
        while !w.awaiting_report() {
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
        w.finish_report();
        assert!(!w.unarmed() && !w.deaf(0) && !w.deaf(1));
    }
    /// 반쯤 당기고 멈춘 손에는 당기라는 말이 다시 나온다.
    #[test]
    fn a_hand_that_stops_halfway_is_counted() {
        let mut w = World::story();
        let still = Actions::default();
        go(&mut w, still, 310);
        w.stand(vec2(514., GALLERY));
        go(
            &mut w,
            Actions {
                use_near: Some(Target::Grab),
                ..still
            },
            1,
        );
        go(&mut w, Actions { axis: -1., ..still }, 70);
        let o = w.opening().unwrap();
        assert!(o.pull > 0.4 && o.still == 0);
        go(&mut w, still, usize::from(STILL) + 1);
        assert!(w.opening().unwrap().still > STILL);
        go(&mut w, Actions { axis: -1., ..still }, 1);
        assert_eq!(w.opening().unwrap().still, 0);
    }
    #[test]
    fn crossing_collection_does_not_grab_the_line() {
        let mut w = World::story();
        go(&mut w, Default::default(), 300);
        w.stand(vec2(420., GALLERY));
        go(
            &mut w,
            Actions {
                axis: 1.,
                ..Default::default()
            },
            65,
        );
        assert!(w.player.body.mid() > SCARF);
        assert_eq!(w.opening().unwrap().beat, Beat::Scarf);
        w.stand(vec2(514., GALLERY));
        go(&mut w, Default::default(), 200);
        assert_eq!(w.nearby(), Some(Target::Grab));
    }
}
