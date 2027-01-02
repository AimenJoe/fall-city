//! The promenade has its own topography and one lost-property case. It never
//! constructs an old city or reads / writes a player's campaign save.
use super::lens::{Lens, Subject};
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
mod source_walk;
const SCALE: f32 = 1.12;
const TOP: f32 = 450.;
const EAST: f32 = 5320.;
const HIGH: f32 = 1460.;
const RUN: f32 = 22.;
const RISE: f32 = 12.;
const FLIGHT: f32 = RUN * 10.;
const SECOND: f32 = HIGH + FLIGHT + 140.;
const FOOT: f32 = SECOND + FLIGHT;
const QUAY: f32 = TOP + 240.;
const DESK: f32 = 1150.;
const ROPE: f32 = 2370.;
const THIRD: f32 = 2930.;
const FOURTH: f32 = THIRD + FLIGHT + 180.;
const LOWER: f32 = QUAY + 240.;
const TRAIN: f32 = 3760.;
const WAYBILL: f32 = 4550.;
const SPLICER: f32 = 4730.;
const CHUTE: f32 = 4030.;
const SIDING: f32 = LOWER + 120.;
const MARKET: f32 = LOWER - 168.;
const ARCH: f32 = 5180.;
const MOUTH: f32 = 3600.;
const FLIGHTS: [f32; 5] = [HIGH, SECOND, THIRD, FOURTH, CHUTE];
// A west flight from the platform and two staggered receiving docks at the east end.
// Each can be crossed from below. Walking off the stall returns to the rail siding.
const LANDINGS: [(f32, f32, f32); 4] = [
    (4140., 4790., MARKET),
    (3900., 4200., LOWER - 84.),
    (4810., 5050., MARKET + 92.),
    (4970., EAST, SIDING - 112.),
];
// One clock drives both the axle animation and the instant the paper comes to rest.
const ARRIVAL: u32 = 90;
struct Terrace;
impl Terrace {
    // The boot follows the pitch line through the centres of the treads.
    // Neither direction needs a jump or loses ground on a riser.
    fn steps(x: f32) -> f32 {
        FLIGHTS
            .into_iter()
            .map(|start| ((x - start) / RUN).clamp(0., 10.))
            .sum()
    }
    fn floor(x: f32) -> f32 {
        TOP + RISE * Self::steps(x)
    }
    fn surface(&self, x: f32, bottom: f32) -> f32 {
        for (left, right, y) in LANDINGS {
            if (left..=right).contains(&x) && bottom <= y + 0.01 {
                return y;
            }
        }
        Self::floor(x)
    }
}
impl Ground for Terrace {
    fn carry(&self, b: &mut Aabb, v: Vec2) -> Hit {
        let old = self.surface(b.mid(), b.bottom());
        let (l, r) = self.span();
        let x = b.x + v.x;
        b.x = x.clamp(l, r - b.w);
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

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Case {
    Counter,
    Laundry,
    Pull,
    Collapse,
    Missing,
    Filed,
}
struct Walk {
    stride: source_walk::Stride,
    hero: Player,
    lens: Lens,
    was: Vec2,
    tick: u32,
    case: Case,
    since: u32,
    pull: f32,
    train: u32,
    read: Option<u32>,
    conversation: Option<Target>,
    portal: u8,
    strain: u8,
    catch: u8,
    scarf: super::cloth::Cloth,
    airspace: super::super::map::Map,
    air: u8,
    land: u8,
}
impl Walk {
    fn new(width: f32) -> Self {
        let mut hero = Player::new();
        hero.body.x = 382.;
        source_walk::Stride::fit(&mut hero);
        hero.body.y = TOP - hero.body.h;
        let was = vec2(hero.body.mid(), TOP);
        Self {
            stride: source_walk::Stride::default(),
            hero,
            lens: Lens::new(vec2(width / 2., TOP - 104.) - super::BODY / 2.),
            was,
            tick: 0,
            case: Case::Counter,
            since: 0,
            pull: 0.,
            train: 0,
            read: None,
            conversation: None,
            portal: 0,
            strain: 0,
            catch: 0,
            scarf: super::cloth::Cloth::new(),
            // Only the scarf samples this open air, never the controller.
            airspace: super::super::map::Map::load("."),
            air: 0,
            land: 0,
        }
    }
    fn feet(&self) -> Vec2 {
        vec2(self.hero.body.mid(), self.hero.body.bottom())
    }
    fn near(&self) -> Option<Target> {
        if !self.hero.grounded || self.portal > 0 {
            return None;
        }
        let x = self.feet().x;
        let y = self.feet().y;
        if y == SIDING - 112. && (x - ARCH).abs() < 90. {
            return Some(Target::Door);
        }
        // Neither witness depends on the slip or the other branch.
        if self.case >= Case::Missing {
            if y == MARKET && (x - WAYBILL).abs() < 104. {
                return Some(Target::Ledger);
            }
            if y == SIDING && (x - SPLICER).abs() < 105. {
                return Some(Target::Mechanic);
            }
        }
        match self.case {
            Case::Counter if (x - DESK).abs() < 110. => Some(Target::Return),
            Case::Laundry if (x - ROPE).abs() < 86. => Some(Target::Grab),
            Case::Missing if (x - DESK).abs() < 110. && self.naru() <= DESK + 94. => {
                Some(Target::Report)
            }
            Case::Filed
                if self.train >= ARRIVAL && (x - TRAIN).abs() <= 114. && self.feet().y == LOWER =>
            {
                Some(Target::Basket)
            }
            _ => None,
        }
    }
    fn age(&self) -> u32 {
        self.tick - self.since
    }
    fn naru(&self) -> f32 {
        (ROPE - 140. - self.age() as f32 * 6.).max(DESK + 88.)
    }
    fn enter(&mut self, next: Case) {
        self.since = self.tick;
        self.case = next;
    }
    fn close(&mut self, sfx: &crate::sfx::Sfx) {
        match self.conversation.take() {
            Some(Target::Return) => {
                self.enter(Case::Laundry);
                sfx.play(Event::Hit);
            }
            Some(Target::Grab) => {
                self.hero.vx = 0.;
                self.enter(Case::Pull)
            }
            Some(Target::Report) => {
                self.enter(Case::Filed);
                sfx.play(Event::Unlock);
            }
            _ => {}
        }
    }
    fn step(&mut self, mut a: Actions, width: f32, sfx: &crate::sfx::Sfx) {
        self.tick += 1;
        if self.portal > 0 {
            self.portal -= 1;
            if self.portal == 10 {
                self.hero.body.x = MOUTH - self.hero.body.w / 2.;
                self.hero.body.y = LOWER - self.hero.body.h;
                self.hero.vx = 0.;
                self.hero.vy = 0.;
                self.was = self.feet();
                self.scarf.drop();
                self.lens = Lens::new(self.was - vec2(0., 108.) - super::BODY / 2.);
                self.stride = Default::default();
            }
            a = Actions::default();
        }
        if self.feet().x > ROPE - 230. || self.catch > 0 {
            self.catch = self.catch.saturating_add(1);
        }
        if self.case == Case::Collapse {
            if self.age() == u32::from(crate::opening::CUT) {
                sfx.play(Event::Parry)
            }
            if self.age() >= u32::from(crate::opening::DOWN) + 15 {
                self.enter(Case::Missing)
            }
        }
        if self.case >= Case::Filed && (self.train > 0 || self.feet().x >= TRAIN - 460.) {
            self.train = (self.train + 1).min(112);
            if self.train == 1 {
                sfx.play(Event::Lift)
            }
        }
        self.was = self.feet();
        let before = self.hero.grounded;
        if self.case == Case::Pull && (a.jump || a.axis > 0.1) {
            self.enter(Case::Laundry);
        }
        if self.case == Case::Laundry {
            self.pull = (self.pull - 0.025).max(0.);
        }
        if matches!(self.case, Case::Pull | Case::Collapse) {
            a.axis = if self.case == Case::Pull && a.axis < -0.1 {
                -0.32
            } else {
                0.
            };
            a.jump = false;
            if a.axis == 0. {
                self.hero.vx = 0.;
            }
        }
        // Let the body settle back onto the support foot when the stick is released.
        self.strain = if self.case == Case::Pull && a.axis < 0. {
            (self.strain + 1).min(8)
        } else {
            self.strain.saturating_sub(1)
        };
        let haul = matches!(self.case, Case::Pull | Case::Collapse);
        let mut tuning = Tuning::default();
        // Air steering uses the normal control range, independent of the
        // ground animation. Release likewise uses Player's native brake.
        if !haul && before && !a.jump {
            let speed = self.stride.drive(a.axis, &self.hero);
            if speed != 0. {
                tuning.speed = speed.abs();
            }
            a.axis = if speed == 0. { 0. } else { speed.signum() };
        }
        self.hero.tick(
            Actions {
                axis: a.axis,
                jump: a.jump,
                jump_held: a.jump_held,
                ..Default::default()
            },
            tuning,
            &Terrace,
        );
        if self.case == Case::Pull {
            self.pull = (self.pull + (self.was.x - self.feet().x).max(0.) / 110.).min(1.);
            if self.pull >= 1. {
                self.enter(Case::Collapse);
            }
        }
        if matches!(self.case, Case::Pull | Case::Collapse) {
            self.hero.face = 1.;
        }
        let foot = self.feet();
        let h = &self.hero;
        if h.grounded {
            self.air = 0;
            if !before && !haul {
                self.land = 14;
                self.stride = if h.vx.abs() > 1. {
                    source_walk::Stride::touchdown()
                } else {
                    source_walk::Stride::Stand
                };
            } else if haul || h.vx == 0. && a.axis != 0. {
                self.stride = Default::default();
                self.land = 0;
            } else if self.land > 0 {
                self.land -= 1;
                // Once a running support foot has taken over, releasing the
                // stick must not resurrect a half-finished landing.
                match self.stride {
                    source_walk::Stride::Run(_) if self.land >= 9 => (),
                    source_walk::Stride::Stand => (),
                    source_walk::Stride::Brake(_) => self.stride = source_walk::Stride::Stand,
                    _ => self.land = 0,
                }
            }
        } else {
            self.air = self.air.saturating_add(1);
            self.land = 0;
        }
        if self.case >= Case::Missing {
            self.scarf.tick(&super::cloth::Pull {
                neck: foot + self.collar(),
                face: h.face,
                lean: h.vx.abs() * 0.065,
                map: &self.airspace,
                still: false,
                back: false,
            });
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
                vec2(EAST + 96. - width / 2., SIDING - 84.),
            ),
            540.,
            12.,
        );
    }
    fn collar(&self) -> Vec2 {
        let v = self.hero.vx;
        let lift = if self.hero.grounded && v.abs() > 2.3 {
            5.
        } else {
            0.
        };
        vec2(v * 1.3, -56. + lift) * SCALE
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
        panel.nearby = w.near();
        let reading = panel.report.open;
        panel.poll(&mut a, &mut ui);
        if panel.page != Page::Play {
            panel.open(Page::Play);
        }
        let width = panel.width.min(1440.);
        if ui.next || ui.accept || a.attack {
            a.use_near = w.near();
        }
        let portrait = screen_width() <= screen_height();
        let use_now = w.near().filter(|t| a.use_near == Some(*t));
        if reading || portrait || rotated || use_now.is_some() {
            if reading && !panel.report.open {
                w.close(&sfx);
                panel.empty_hands = w.case < Case::Filed;
            } else if !reading && !portrait && !rotated {
                if let Some(target) = use_now {
                    if target == Target::Basket {
                        w.read = Some(w.tick);
                    } else if target == Target::Door {
                        w.portal = 20;
                        w.hero.vx = 0.;
                    } else {
                        w.conversation = Some(target);
                        panel.station_dialogue(target);
                    }
                }
            }
            w.was = w.feet();

            latch = Latch::default();
            acc = 0.;
            if !panel.report.open {
                panel.clear();
            }
        } else {
            latch.push(a);
            acc += get_frame_time().min(0.1) * 60.;
            while acc >= 1. {
                w.step(latch.take(), width, &sfx);
                acc -= 1.;
            }
        }
        rotated = portrait;
        panel.nearby = w.near();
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
                w.case as u32 + u32::from(w.read.is_some()),
            );
        }
        next_frame().await;
    }
}
