//! The promenade has its own topography and one lost-property case. It never
//! constructs an old city or reads / writes a player's campaign save.
use super::{
    cel, keep_walk,
    lens::{Lens, Subject},
    recover, striding,
};
use crate::{
    collision::Aabb,
    ground::{Ground, Hit},
    input::{Actions, Input, Latch},
    interface::{Page, Panel},
    opening::Target,
    player::Player,
    station::Chapter,
    tuning::Tuning,
    world::Event,
};
use macroquad::prelude::*;
mod scenery;
const SCALE: f32 = 1.12;
const TOP: f32 = 450.;
const EAST: f32 = 2460.;
const HIGH: f32 = 1120.;
const RUN: f32 = 22.;
const RISE: f32 = 12.;
const MID: f32 = HIGH + 10. * RUN;
const SECOND: f32 = MID + 140.;
const FOOT: f32 = SECOND + 10. * RUN;
const QUAY: f32 = TOP + 20. * RISE;
const DESK: f32 = 235.;
const BAG: f32 = EAST - 90.;

// Jump onto the express footbridge or keep walking down both stair flights.
const BRIDGE: f32 = 348.;
const ENTRY: f32 = HIGH - 60.;
const SHAFT: f32 = 1840.;
const HALF: f32 = 80.;
const TRIP: u8 = 104;
struct Lift {
    from: f32,
    to: f32,
    age: u8,
    rider: bool,
}
impl Lift {
    fn at(&self, alpha: f32) -> f32 {
        let k = (self.age as f32 + alpha - 1.).clamp(0., TRIP as f32) / TRIP as f32;
        self.from + (self.to - self.from) * k * k * (3. - 2. * k)
    }
    fn moving(&self) -> bool {
        self.age < TRIP
    }
    fn level(&self) -> f32 {
        self.at(1.)
    }
    fn control(&self, foot: Vec2) -> Option<Target> {
        let dx = foot.x - SHAFT;
        if self.moving() || (foot.y != BRIDGE && foot.y != QUAY) {
            return None;
        }
        if self.to == foot.y {
            if dx.abs() <= HALF - 14. {
                Some(if self.to == QUAY {
                    Target::Lift
                } else {
                    Target::Lower
                })
            } else {
                None
            }
        } else if (-172. ..=-HALF).contains(&dx) {
            Some(Target::Lever)
        } else {
            None
        }
    }
    fn dispatch(&mut self, target: Target) {
        self.from = self.to;
        self.to = if self.to == BRIDGE { QUAY } else { BRIDGE };
        self.age = 0;
        self.rider = target != Target::Lever;
    }
}
struct Terrace<'a>(&'a Lift);
impl Terrace<'_> {
    // The boot follows the pitch line through the centres of the treads.
    // Neither direction needs a jump or loses ground on a riser.
    fn steps(x: f32) -> f32 {
        [HIGH, SECOND]
            .into_iter()
            .map(|start| ((x - start) / RUN).clamp(0., 10.))
            .sum()
    }
    fn floor(x: f32) -> f32 {
        TOP + RISE * Self::steps(x)
    }
    fn surface(&self, x: f32, bottom: f32) -> f32 {
        if (ENTRY..SHAFT - HALF).contains(&x) && bottom <= BRIDGE + 0.01 {
            BRIDGE
        } else if (x - SHAFT).abs() <= HALF && bottom <= self.0.level() + 0.01 {
            self.0.level()
        } else {
            Self::floor(x)
        }
    }
}
impl Ground for Terrace<'_> {
    fn carry(&self, b: &mut Aabb, v: Vec2) -> Hit {
        let old = self.surface(b.mid(), b.bottom());
        let (l, r) = self.span();
        let x = b.x + v.x;
        b.x = x.clamp(l, r - b.w);
        // A closed landing gate stops walking into the empty shaft.
        if old == BRIDGE && b.bottom() == BRIDGE && v.y >= 0. {
            let end = if self.0.level() == BRIDGE {
                SHAFT + HALF
            } else {
                SHAFT - HALF
            };
            b.x = b.x.min(end - b.w);
        }
        let y = self.surface(b.mid(), b.bottom());
        // Boots follow each tread both ways. A rising jump leaves it freely.
        let land = (v.y >= 0. && y - old <= RISE && (b.bottom() - old).abs() < 0.01)
            || b.bottom() + v.y >= y;
        b.y = if land { y - b.h } else { b.y + v.y };
        (b.x != x, land, land)
    }
    fn span(&self) -> (f32, f32) {
        (120., EAST)
    }
    fn stands(&self, b: &Aabb) -> bool {
        (self.surface(b.mid(), b.bottom()) - b.bottom()).abs() < 0.01
    }
    fn clear(&self, b: &Aabb) -> bool {
        b.bottom() <= Self::floor(b.mid())
    }
    fn settle(&self, b: &mut Aabb, _: &Aabb) {
        b.y = b.y.min(Self::floor(b.mid()) - b.h);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Case {
    Lost,
    Found,
    Returned,
}
struct Walk {
    hero: Player,
    lens: Lens,
    was: Vec2,
    tick: u32,
    case: Case,
    slip: bool,
    since: u32,
    unloading: u32,
    walk: bool,
    lift: Lift,
    pivot: u8,
    brake: u8,
    launch: u8,
    stride: f32,
    advance: f32,
    air: u8,
    land: u8,
}
impl Walk {
    fn new(width: f32) -> Self {
        let mut hero = Player::new();
        hero.body.x = 382.;
        hero.body.y = TOP - hero.body.h;
        let was = vec2(hero.body.mid(), TOP);
        Self {
            hero,
            lens: Lens::new(vec2(width / 2., TOP - 104.) - super::BODY / 2.),
            was,
            tick: 0,
            case: Case::Lost,
            slip: false,
            since: 0,
            unloading: 0,
            walk: false,
            lift: Lift {
                from: QUAY,
                to: QUAY,
                age: TRIP,
                rider: false,
            },
            pivot: 0,
            brake: 0,
            launch: 0,
            stride: 0.25,
            advance: 0.,
            air: 0,
            land: 0,
        }
    }
    fn feet(&self) -> Vec2 {
        vec2(self.hero.body.mid(), self.hero.body.bottom())
    }
    fn near(&self) -> Option<Target> {
        if !self.hero.grounded {
            return None;
        }
        if let Some(control) = self.lift.control(self.feet()) {
            return Some(control);
        }
        let x = self.feet().x;
        match self.case {
            Case::Lost if (x - DESK).abs() <= 101. => Some(Target::Report),
            Case::Lost if (x - BAG).abs() <= 95. => Some(Target::Basket),
            Case::Found if (x - DESK).abs() <= 101. => Some(Target::Return),
            _ => None,
        }
    }
    fn step(&mut self, a: Actions, width: f32, sfx: &crate::sfx::Sfx) {
        self.tick += 1;
        // A single sling arrives as we descend. Even at full speed it settles
        // before we can reach the rack. It does not reset on the return trip.
        if self.feet().x >= FOOT || self.unloading > 0 {
            self.unloading = (self.unloading + 1).min(72);
        }
        if let Some(target) = self.near().filter(|t| a.use_near == Some(*t)) {
            if matches!(target, Target::Lift | Target::Lower | Target::Lever) {
                self.lift.dispatch(target);
                sfx.play(Event::Lift);
            } else if target == Target::Report {
                self.slip = true;
            } else {
                self.case = if target == Target::Basket {
                    Case::Found
                } else {
                    Case::Returned
                };
                self.since = self.tick;
                sfx.play(if target == Target::Basket {
                    Event::Lift
                } else {
                    Event::Hit
                });
            }
        }
        self.was = self.feet();
        let before = self.hero.grounded;
        let old_face = self.hero.face;
        let speed = self.hero.vx.abs();
        let ran = !self.walk && speed > 2.3;
        let riding = self.lift.moving() && self.lift.rider;
        if self.lift.moving() {
            self.lift.age += 1;
        }
        if riding {
            self.hero.body.y = self.lift.level() - self.hero.body.h;
            self.hero.vx = 0.;
            self.hero.vy = 0.;
            self.pivot = 0;
            self.brake = 0;
        } else {
            self.hero.tick(
                Actions {
                    axis: a.axis,
                    jump: a.jump,
                    jump_held: a.jump_held,
                    ..Default::default()
                },
                Tuning::default(),
                &Terrace(&self.lift),
            );
        }
        self.slip &= self.near() == Some(Target::Report);
        let foot = self.feet();
        let h = &self.hero;
        self.advance = 0.;
        self.walk = keep_walk(h.vx.abs(), self.walk);
        if h.grounded {
            self.air = 0;
            self.land = recover(
                if before {
                    self.land.saturating_sub(1)
                } else {
                    8
                },
                true,
                h.vx,
                self.walk,
            );
            self.launch = self.launch.saturating_sub(1);
            self.brake = self.brake.saturating_sub(1);
            self.pivot = self.pivot.saturating_sub(1);
            if h.face != old_face && before && !riding {
                self.pivot = 7;
                self.launch = 0;
                self.stride = 0.25;
            }
            if striding(h.vx, self.walk) {
                if speed < 0.08 && before && self.pivot == 0 && self.brake == 0 {
                    self.launch = 6;
                }
                self.brake = 0;
                // The rig's planted boot travels 60/24 or 120/32 pixels per
                // sample. Carry fractional phase through pace changes.
                let cycle = if self.walk { 60. } else { 120. };
                self.advance = (foot.x - self.was.x).abs() / (cycle * SCALE);
                self.stride = (self.stride + self.advance).fract();
            } else {
                self.launch = 0;
                if speed > 0.08 && before && !riding {
                    self.brake = self.brake.max(6);
                }
                self.stride = 0.25;
            }
            if ran && a.axis.abs() < 0.01 && !riding {
                self.brake = 10;
                self.launch = 0;
            }
        } else {
            self.launch = 0;
            self.pivot = 0;
            self.brake = 0;
            self.air = self.air.saturating_add(1);
        }
        let s = Subject {
            at: foot - vec2(15., 135.),
            v: vec2(h.vx, h.vy),
            ground: h.grounded,
            loose: false,
            below: None,
            mark: (0., false),
            aiming: false,
            brow: 0.,
        };
        self.lens.tick(
            &s,
            (
                vec2(width / 2., TOP - 168.),
                vec2(EAST + 96. - width / 2., QUAY - 84.),
            ),
            540.,
            12.,
        );
    }
    fn pose(&self, distance: f32) -> (bool, usize) {
        let h = &self.hero;
        if !h.grounded || self.land > 0 {
            let gap = Terrace(&self.lift).surface(h.body.mid(), h.body.bottom()) - h.body.bottom();
            let remaining = if h.vy > 0. {
                (gap / h.vy).ceil() as u8
            } else {
                255
            };
            let i = if !h.grounded {
                67
            } else if self.land > 5 {
                90
            } else {
                95
            };
            return (
                false,
                cel::Flight {
                    age: self.air,
                    remaining,
                }
                .slot(i, None, h.vy)
                .unwrap(),
            );
        }
        if self.pivot > 0 {
            (true, 63 - self.pivot.abs_diff(4) as usize)
        } else if self.launch > 0 {
            (true, 64 + (6 - self.launch) as usize * 4 / 6)
        } else if self.brake > 0 {
            (true, 59 - (self.brake / 3) as usize)
        } else if striding(h.vx, self.walk) {
            let (first, count) = if self.walk { (0, 24) } else { (24, 32) };
            (
                true,
                first + ((distance.rem_euclid(1.) * count as f32).round() as usize) % count,
            )
        } else {
            (false, cel::breath_cell(self.tick))
        }
    }
}
pub(crate) async fn run() {
    simulate_mouse_with_touch(false);
    let mut panel = Panel::new();
    panel.open(Page::Play);
    panel.empty_hands = true;
    panel.chapter = Chapter::Search;
    panel.echo_open = false;
    let mut input = Input::new();
    let mut latch = Latch::default();
    let art = scenery::Art::load();
    let sfx = crate::sfx::Sfx::load().await;
    let mut w = Walk::new((540. * screen_width() / screen_height()).clamp(960., 1440.));
    let mut acc = 0.;
    let mut rotated = false;
    loop {
        let (mut a, mut ui) = input.poll();
        panel.nearby = w.near().filter(|_| !w.slip);
        panel.poll(&mut a, &mut ui);
        if panel.page != Page::Play {
            panel.open(Page::Play);
        }
        let width = panel.width.min(1440.);
        if ui.next || ui.accept || a.attack {
            a.use_near = w.near();
        }
        let portrait = screen_width() <= screen_height();
        if portrait || rotated {
            latch = Latch::default();
            acc = 0.;
            panel.clear();
        } else {
            latch.push(a);
            acc += get_frame_time().min(0.1) * 60.;
            while acc >= 1. {
                w.step(latch.take(), width, &sfx);
                acc -= 1.;
            }
        }
        rotated = portrait;
        panel.nearby = w.near().filter(|_| !w.slip);
        art.draw(&w, &panel, width, acc);
        #[cfg(target_arch = "wasm32")]
        unsafe {
            extern "C" {
                fn concourse_state(tick: u32, x: f32, y: f32, ground: u32, case: u32);
            }
            concourse_state(
                w.tick,
                w.feet().x,
                w.feet().y,
                w.hero.grounded as u32,
                w.case as u32,
            );
        }
        next_frame().await;
    }
}
