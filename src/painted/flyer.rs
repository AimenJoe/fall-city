//! 나는 적. 날개를 젓다가, 쏘기 전에 날개를 접어 화살처럼 가늘어진다.
//! 예고는 색이 아니라 가늘어진 몸과 눈으로 조여드는 고리로 읽힌다.
use super::{sheet, Sheet, Stance};
use crate::enemy::{Enemy, Phase};
use macroquad::prelude::*;

/// `tools/painted/pieces.json`의 차례.
const HIGH: usize = 0;
const LEVEL: usize = 1;
const LOW: usize = 2;
const AIM: usize = 3;
const HURT: usize = 4;
#[cfg(test)]
pub const POSES: usize = 5;

/// 날갯짓 한 번. 내려칠 때는 빠르고 들어 올릴 때는 느리다.
const BEAT: [(usize, f32); 4] = [(HIGH, 9.), (LEVEL, 4.), (LOW, 7.), (LEVEL, 6.)];
const CYCLE: f32 = 26.;
/// 접고 펴는 데 드는 틱.
const FOLD: f32 = 5.;
/// 쏜 뒤 날개를 접은 채 밀려나 있는 틱.
const SPENT: f32 = 8.;

fn beat(time: f32) -> usize {
    let mut t = time.rem_euclid(CYCLE);
    for (pose, long) in BEAT {
        if t < long {
            return pose;
        }
        t -= long;
    }
    HIGH
}
/// 지금 자세와, 몸통 가운데에서 비킨 자리, 기울기, 가로세로 늘임. 앞이 +x다.
fn stance(phase: Phase, age: f32, tell: f32, time: f32) -> (usize, Vec2, f32, Vec2) {
    let bob = vec2(0., (time / CYCLE * std::f32::consts::TAU).sin() * 1.6);
    match phase {
        Phase::Tell => {
            // 조준선이 뜨는 틱에 날개가 닫힌다. 덜 닫힌 만큼 몸이 짧고 두껍다.
            let open = (1. - age / FOLD).clamp(0., 1.);
            // 쏘기 직전까지 조금씩 뒤로 당긴다.
            let k = (age / tell).clamp(0., 1.);
            let off = bob * open - vec2(5. * k * k, 0.);
            (AIM, off, 0., vec2(1. - 0.22 * open, 1. + 0.55 * open))
        }
        Phase::Attack => {
            let k = (1. - age / 8.).clamp(0., 1.);
            (AIM, vec2(-9. * k, 0.), -0.10 * k, Vec2::ONE)
        }
        Phase::Recover if age < SPENT => (AIM, Vec2::ZERO, 0., Vec2::ONE),
        Phase::Recover if age < SPENT + FOLD => (LEVEL, Vec2::ZERO, 0., vec2(1., 0.8)),
        Phase::Stagger => {
            let k = (1. - age / 12.).clamp(0., 1.);
            (HURT, vec2(-6. * k, 0.), -0.22 * k, Vec2::ONE)
        }
        Phase::Approach | Phase::Recover => (beat(time), bob, 0.05, Vec2::ONE),
    }
}
/// `time`은 멈추면 함께 멎는 틱. 여럿이 한꺼번에 젓지 않게 부르는 쪽이 어긋나게 준다.
pub fn draw(e: &Enemy, tint: Color, time: f32) {
    thread_local!(static ART: Option<(Sheet, &'static Texture2D)> = sheet::FLYER.map(|s| (s, s.load())));
    if !ART.with(|art| match art {
        Some((sheet, art)) => {
            painted(sheet, art, e, time);
            true
        }
        None => false,
    }) {
        shape(e, tint);
    }
}
fn painted(sheet: &Sheet, art: &Texture2D, e: &Enemy, time: f32) {
    let (age, tell) = (f32::from(e.age) + time.fract(), f32::from(e.tell_ticks()));
    let (pose, off, turn, scale) = stance(e.phase, age, tell, time);
    let face = if e.face < 0. { -1. } else { 1. };
    let mid = vec2(e.body.mid(), e.body.y + e.body.h * 0.5);
    let at = mid + vec2(off.x * face, off.y);
    sheet.draw(
        art,
        Stance {
            pose,
            at,
            face,
            turn: turn * face,
            scale,
        },
    );
    if e.phase == Phase::Tell {
        // 고리가 눈으로 조여들어 닿는 순간 쏜다.
        let left = (1. - age / tell).clamp(0., 1.);
        let eye = at + vec2(sheet.eye.0 * sheet.faces * face, sheet.eye.1) * scale;
        let r = 5. + 22. * left;
        draw_circle_lines(eye.x, eye.y, r + 1., 4., color_u8!(8, 18, 30, 220));
        draw_circle_lines(eye.x, eye.y, r, 2., color_u8!(255, 246, 214, 255));
        draw_circle(eye.x, eye.y, 2. + 2.6 * (1. - left), WHITE);
    }
}
/// 그림이 없을 때의 도형. 연습용 허수아비도 이 모습이다.
pub fn shape(e: &Enemy, tint: Color) {
    let b = e.body;
    let x = b.mid();
    let bot = b.bottom();
    let glow = if e.phase == Phase::Tell { YELLOW } else { tint };
    draw_triangle(
        vec2(x, bot - b.h),
        vec2(b.x - 4., bot),
        vec2(b.right() + 4., bot),
        color_u8!(18, 16, 34, 255),
    );
    draw_poly(x, b.y + b.h * 0.34, 6, b.w * 0.55, 30., glow);
    draw_circle(x, b.y + b.h * 0.34, b.w * 0.4, color_u8!(29, 21, 35, 255));
    for d in [-1., 1.] {
        draw_triangle(
            vec2(x + d * b.w * 0.25, b.y + b.h * 0.32),
            vec2(x + d * b.w * 0.53, b.y - 5.),
            vec2(x + d * b.w * 0.49, b.y + b.h * 0.41),
            glow,
        );
    }
    draw_line(x - 7., b.y + b.h * 0.36, x + 7., b.y + b.h * 0.36, 4., RED);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_beat_uses_every_wing_pose_and_comes_back() {
        assert_eq!(BEAT.iter().map(|b| b.1).sum::<f32>(), CYCLE);
        for pose in [HIGH, LEVEL, LOW] {
            assert!((0..26).any(|t| beat(t as f32) == pose));
        }
        assert_eq!(beat(3.), beat(3. + CYCLE * 7.));
    }
    /// 조준선이 뜨는 첫 틱부터 접은 자세만 남고, 다른 때의 날갯짓과 섞이지 않는다.
    #[test]
    fn the_warning_has_a_shape_of_its_own() {
        for age in 0..36 {
            assert_eq!(stance(Phase::Tell, age as f32, 36., 500.).0, AIM);
        }
        for t in 0..200 {
            assert_ne!(stance(Phase::Approach, 0., 36., t as f32).0, AIM);
        }
    }
    /// 그림은 판정에서 멀어지지 않는다.
    #[test]
    fn the_body_stays_near_its_box() {
        for phase in [
            Phase::Approach,
            Phase::Tell,
            Phase::Attack,
            Phase::Recover,
            Phase::Stagger,
        ] {
            for age in 0..60 {
                let (_, off, turn, _) = stance(phase, age as f32, 36., age as f32);
                assert!(off.length() < 10. && turn.abs() < 0.3);
            }
        }
    }
}
