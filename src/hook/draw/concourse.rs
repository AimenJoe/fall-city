//! The promenade has its own topography and one lost-property case. It never
//! constructs an old city or reads / writes a player's campaign save.
use super::{
    cel, keep_walk,
    lens::{Lens, Subject},
    recover, striding, PUSH, STRIDE,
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

struct Terrace;
impl Terrace {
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
}
impl Ground for Terrace {
    fn carry(&self, b: &mut Aabb, v: Vec2) -> Hit {
        let old = Self::floor(b.mid());
        let (l, r) = self.span();
        let x = b.x + v.x;
        b.x = x.clamp(l, r - b.w);
        let y = Self::floor(b.mid());
        // Boots follow each tread both ways. A rising jump leaves it freely.
        let land = (v.y >= 0. && (b.bottom() - old).abs() < 0.01) || b.bottom() + v.y >= y;
        b.y = if land { y - b.h } else { b.y + v.y };
        (b.x != x, land, land)
    }
    fn span(&self) -> (f32, f32) {
        (120., EAST)
    }
    fn stands(&self, b: &Aabb) -> bool {
        (Self::floor(b.mid()) - b.bottom()).abs() < 0.01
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
            stride: PUSH,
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
            if target == Target::Report {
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
        self.hero.tick(
            Actions {
                axis: a.axis,
                jump: a.jump,
                jump_held: a.jump_held,
                ..Default::default()
            },
            Tuning::default(),
            &Terrace,
        );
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
            if striding(h.vx, self.walk) {
                self.advance =
                    (foot.x - self.was.x).abs() / SCALE * if self.walk { 2. } else { 1. };
                self.stride = (self.stride + self.advance) % STRIDE;
            } else {
                self.stride = PUSH;
            }
        } else {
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
            let gap = Terrace::floor(h.body.mid()) - h.body.bottom();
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
        if striding(h.vx, self.walk) {
            (
                true,
                if self.walk { 32 } else { 48 } + super::body::stride_phase(distance, STRIDE) / 2,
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
