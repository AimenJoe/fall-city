//! Original Nano Banana cadence. 1 pixel on the original canvas = 1/6 world unit.
//! The camera follows the actor's continuous travel. No per-foot offsets.
use super::*;
const PX: f32 = 6.;
const SAMPLE: usize = 5;
const STOP_SAMPLE: usize = 2;
const RUN_TICKS: usize = 31;
const RUN_FRAMES: usize = 14;
fn run_frame(t: usize) -> usize {
    ((t * RUN_FRAMES + RUN_TICKS / 2) / RUN_TICKS) % RUN_FRAMES
}
// Travel in original pixels, from the bearing boot, changing feet at 7,15,22.
// 26 is the next pass through 12. The exit is not a second held frame.
const X: [u16; 27] = [
    0, 0, 3, 13, 21, 30, 44, 58, 76, 90, 113, 129, 147, 165, 183, 203, 223, 240, 267, 286, 306,
    326, 346, 368, 385, 406, 427,
];

// The rear boot lifts before the other heel lands. Travel between contacts
// continues through the flight phase. Use the full distance of the two steps at a steady speed.
const RUN_DX: [u16; 14] = [34, 34, 26, 28, 44, 27, 37, 36, 36, 39, 28, 47, 26, 35];
const EXIT: [usize; 26] = [
    10, 10, 9, 8, 7, 0, 0, 0, 1, 2, 3, 5, 7, 8, 0, 0, 1, 2, 4, 6, 8, 0, 0, 1, 2, 3,
];
const RUN_PX: f32 = 3.5; // 65px helmet vs 111px in the portrait take

#[derive(Default)]
pub(super) enum Stride {
    #[default]
    Stand,
    Walk(usize),
    Run(usize),
    Brake(usize),
}
impl Stride {
    pub(super) fn fit(hero: &mut Player) {
        let mid = hero.body.mid();
        hero.body.w = 90. / PX;
        hero.body.h = 529. / PX;
        hero.body.x = mid - hero.body.w / 2.;
    }
    fn exit(&self) -> usize {
        match *self {
            Self::Stand => 10,
            Self::Walk(t) => EXIT[((t + SAMPLE / 2) / SAMPLE).min(25)],
            Self::Run(t) => [0, 0, 1, 2, 4, 6, 8][run_frame(t) % 7],
            Self::Brake(t) => t / STOP_SAMPLE,
        }
    }
    pub(super) fn drive(&mut self, axis: f32, h: &Player) -> f32 {
        use Stride::*;
        if axis.abs() < 0.01 {
            if matches!(self, Stand) {
                return 0.;
            }
            let t = match *self {
                Brake(t) => t,
                _ => self.exit() * STOP_SAMPLE,
            };
            // The recovery can keep playing after the feet have stopped.
            // Let Player apply the same release braking as a normal stop.
            *self = Brake((t + 1).min(10 * STOP_SAMPLE));
            return 0.;
        }
        let sign = axis.signum();
        let reverse = h.face != sign;
        let fast = axis.abs() > if matches!(self, Run(_)) { 0.53 } else { 0.64 };
        // Switch on the passing or contact pose of the same leg. An opposite
        // input takes the neutral passing silhouette instead of flipping a split.
        if reverse {
            *self = Stand;
        }
        if fast && !reverse && !matches!(self, Stand | Brake(_) | Walk(0..=10)) {
            let t = match *self {
                Run(t) => t,
                Walk(t) => ((t / SAMPLE + 6) % RUN_FRAMES) * RUN_TICKS / RUN_FRAMES,
                _ => 0,
            };
            *self = Run((t + 1) % RUN_TICKS);
            return sign * f32::from(RUN_DX.iter().sum::<u16>()) / (RUN_TICKS as f32 * RUN_PX);
        }
        let t = match *self {
            Walk(t) => t,
            Run(t) => (12 + (run_frame(t) + 10) % RUN_FRAMES) * SAMPLE,
            _ => SAMPLE,
        };
        *self = Walk(if t + 1 == 26 * SAMPLE {
            12 * SAMPLE
        } else {
            t + 1
        });
        let i = t / SAMPLE;
        sign * f32::from(X[i + 1] - X[i]) / (SAMPLE as f32 * PX)
    }
    pub(super) fn draw(&self, pages: &[Texture2D; 5], foot: Vec2, w: &Walk) {
        let h = &w.hero;
        let (page, slot, cols, cell, scale, anchor) =
            if !h.grounded || (w.land > 0 && h.vx.abs() < 0.01) {
                // The camera zooms during the first six source frames. Only the
                // constant-size flight and landing are used. Register at the belt.
                let i = if h.grounded {
                    9 + (12 - w.land) as usize / 4
                } else if h.vy < -1. {
                    ((w.air.saturating_sub(1) / 5) as usize).min(3)
                } else if h.vy <= 1. {
                    4
                } else {
                    5 + ((h.vy / 4.) as usize).min(3)
                };
                let belt = [176., 167., 162., 159., 157., 158., 163., 172., 183.];
                let y = if i >= 9 { 337. } else { belt[i] + 137. };
                (4, i, 4, vec2(320., 180.), 2. / 3., vec2(310., y) / 3.)
            } else if let Self::Run(t) = *self {
                (
                    3,
                    run_frame(t),
                    4,
                    vec2(320., 180.),
                    2. / RUN_PX,
                    vec2(293., 334.) / RUN_PX,
                )
            } else {
                let i = match *self {
                    Self::Walk(t) => {
                        let n = (t + SAMPLE / 2) / SAMPLE;
                        if n == 26 {
                            12
                        } else {
                            n
                        }
                    }
                    Self::Brake(t) => 30 + (t + STOP_SAMPLE / 2) / STOP_SAMPLE,
                    _ => 0,
                };
                (
                    i / 15,
                    i % 15,
                    5,
                    vec2(90., 160.),
                    4. / PX,
                    vec2(180., 586.) / PX,
                )
            };
        let size = cell * scale;
        let x = if h.face < 0. {
            size.x - anchor.x
        } else {
            anchor.x
        };
        draw_texture_ex(
            &pages[page],
            foot.x - x,
            foot.y - anchor.y,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(
                    (slot % cols) as f32 * cell.x,
                    (slot / cols) as f32 * cell.y,
                    cell.x,
                    cell.y,
                )),
                dest_size: Some(size),
                flip_x: h.face < 0.,
                ..Default::default()
            },
        );
    }
}
