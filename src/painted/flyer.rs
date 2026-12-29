//! 나는 적. 날개를 젓다가, 쏘기 전에 날개를 접어 화살처럼 가늘어진다.
//! 예고는 색이 아니라 가늘어진 몸과 눈으로 조여드는 쐐기 넷으로 읽힌다.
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
/// 쏜 뒤 날개를 접은 채 늘어져 있는 틱. 벨 틈이다. 편 날개는 맞는 자리보다 크게 나와 헛베게 한다.
const SPENT: f32 = 24.;
/// 몸을 돌리는 데 드는 틱. 접기 전에 끝나야 돌기와 접기가 한꺼번에 뒤집히지 않는다.
const TURN: f32 = 6.;
/// 쓰러져 떨어지며 사라지는 틱.
const GONE: u8 = 16;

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
fn stance(phase: Phase, was: Phase, age: f32, tell: f32, time: f32) -> (usize, Vec2, f32, Vec2) {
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
        Phase::Recover if age < SPENT => {
            // 앞으로 숙이고 처진다. 겨누는 자세와 헷갈리지 않는다.
            let k = (age / 8.).clamp(0., 1.);
            (AIM, bob * k + vec2(0., 2. * k), 0.3 * k, Vec2::ONE)
        }
        Phase::Recover => {
            let k = ((age - SPENT) / FOLD).clamp(0., 1.);
            // 치켜들며 편다. 옆으로 펴면 맞는 자리 앞으로 두 배쯤 더 나온다.
            (HIGH, bob, 0.05, vec2(1., 0.8 + 0.2 * k))
        }
        // 맞거나 쉰 뒤 다시 겨누기까지의 한 틱. 앞 자세를 이어 깜박이지 않는다.
        Phase::Approach if age < 1. && was == Phase::Stagger => (HURT, Vec2::ZERO, 0., Vec2::ONE),
        Phase::Approach if age < 1. && was == Phase::Recover => (HIGH, bob, 0.05, Vec2::ONE),
        Phase::Stagger => {
            let k = (1. - age / 12.).clamp(0., 1.);
            (HURT, vec2(-6. * k, 0.), -0.22 * k, Vec2::ONE)
        }
        Phase::Approach => (beat(time), bob, 0.05, Vec2::ONE),
    }
}
/// 보는 쪽과 그때의 가로 폭. 규칙은 다음에 겨눌 때 돌아보지만, 그림은 쉬거나 맞은 끝에 미리 돈다.
fn facing(phase: Phase, was: Phase, age: f32, face: f32, toward: f32) -> (f32, f32) {
    let start = match phase {
        Phase::Recover => SPENT,
        Phase::Stagger => 12. - TURN,
        // 규칙은 이 한 틱 뒤에야 돌아본다. 그림이 옛 쪽으로 되돌아가 보이지 않게 한다.
        Phase::Approach if age < 1. && was != Phase::Approach => return (toward, 1.),
        _ => return (face, 1.),
    };
    if face == toward || age < start {
        return (face, 1.);
    }
    let k = ((age - start) / TURN).clamp(0., 1.);
    let wide = (1. - 2. * k).abs().max(0.2);
    (if k < 0.5 { face } else { toward }, wide)
}
/// 쓰러진 뒤 `t`틱의 자리, 기울기, 비치는 정도. 앞이 +x다.
fn fall(t: f32) -> (Vec2, f32, f32) {
    let k = (t / f32::from(GONE)).clamp(0., 1.);
    let solid = ((1. - k) / 0.55).clamp(0., 1.);
    (vec2(-1.2 * t, 0.16 * t * t), -0.22 - 0.9 * k, solid)
}
/// 눈으로 조여드는 쐐기 넷 가운데 하나. 비스듬히 돌며 들어와 눈에 닿는 순간 쏜다.
/// 갈고리의 동그란 표적과도, 모서리만 있는 꺾쇠와도 다르게 속이 찬 조각이다.
fn shutter(left: f32, i: u8, grow: f32) -> [Vec2; 3] {
    let turn = (f32::from(i) + 0.5) * std::f32::consts::FRAC_PI_2 - 0.45 * left;
    let (out, side) = (Vec2::from_angle(turn), Vec2::from_angle(turn).perp());
    let near = 5.5 + 19. * left;
    let far = near + 13. + grow;
    [
        out * (near - grow * 1.6),
        out * far + side * (6. + grow),
        out * far - side * (6. + grow),
    ]
}
/// 규칙에는 없는, 그림만의 기억. 적마다 하나.
#[derive(Clone, Copy)]
pub struct Wing {
    was: Phase,
    now: Phase,
    /// 쓰러진 뒤로 지난 틱.
    gone: u8,
}
impl Wing {
    /// 처음 볼 때 이미 쓰러져 있으면 다시 쓰러지지 않는다.
    pub fn new(e: &Enemy) -> Self {
        Self {
            was: e.phase,
            now: e.phase,
            gone: if e.hp == 0 { GONE } else { 0 },
        }
    }
    pub fn tick(&mut self, e: &Enemy) {
        if e.phase != self.now {
            (self.was, self.now) = (self.now, e.phase);
        }
        self.gone = if e.hp == 0 {
            (self.gone + 1).min(GONE)
        } else {
            0
        };
    }
}
/// `time`은 멈추면 함께 멎는 틱. 여럿이 한꺼번에 젓지 않게 부르는 쪽이 어긋나게 준다.
/// `target`은 바라볼 사람의 가로 자리.
pub fn draw(e: &Enemy, wing: Wing, tint: Color, time: f32, target: f32) {
    if e.hp == 0 && wing.gone >= GONE {
        return;
    }
    thread_local!(static ART: Option<(Sheet, &'static Texture2D)> = sheet::FLYER.map(|s| (s, s.load())));
    if !ART.with(|art| match art {
        Some((sheet, art)) => {
            painted(sheet, art, e, wing, time, target);
            true
        }
        None => false,
    }) && e.hp > 0
    {
        shape(e, tint);
    }
}
fn painted(sheet: &Sheet, art: &Texture2D, e: &Enemy, wing: Wing, time: f32, target: f32) {
    if e.hp == 0 {
        let mid = vec2(e.body.mid(), e.body.y + e.body.h * 0.5);
        let face = sign(e.face);
        let (off, turn, solid) = fall(f32::from(wing.gone.saturating_sub(1)) + time.fract());
        sheet.draw(
            art,
            Stance {
                pose: HURT,
                at: mid + vec2(off.x * face, off.y),
                face,
                turn: turn * face,
                scale: Vec2::ONE,
                solid,
            },
        );
        return;
    }
    let (pose, at, face, turn, scale) = posed(e, wing, time, target);
    sheet.draw(
        art,
        Stance {
            pose,
            at,
            face,
            turn: turn * face,
            scale,
            solid: 1.,
        },
    );
    if pose == AIM && e.phase == Phase::Recover {
        // 쏘고 난 렌즈는 꺼진다. 하얀 렌즈는 겨눌 때만의 신호다.
        let eye = vec2(sheet.eye.0 * sheet.faces * face, sheet.eye.1) * scale;
        let eye = at + Vec2::from_angle(turn * face).rotate(eye);
        let tilt = (turn * face).to_degrees();
        draw_ellipse(eye.x, eye.y, 3.8, 5.4, tilt, color_u8!(74, 30, 34, 255));
        draw_ellipse(eye.x, eye.y, 1.6, 2.4, tilt, color_u8!(24, 20, 34, 255));
    }
}
fn sign(x: f32) -> f32 {
    if x < 0. {
        -1.
    } else {
        1.
    }
}
/// 서 있는 몸의 자세, 자리, 보는 쪽, 기울기, 가로세로 늘임.
fn posed(e: &Enemy, wing: Wing, time: f32, target: f32) -> (usize, Vec2, f32, f32, Vec2) {
    let (age, tell) = (f32::from(e.age) + time.fract(), f32::from(e.tell_ticks()));
    let mid = vec2(e.body.mid(), e.body.y + e.body.h * 0.5);
    let (pose, off, turn, mut scale) = stance(e.phase, wing.was, age, tell, time);
    let (face, wide) = facing(e.phase, wing.was, age, sign(e.face), sign(target - mid.x));
    scale.x *= wide;
    (pose, mid + vec2(off.x * face, off.y), face, turn, scale)
}
/// 쏘기 직전의 쐐기 넷. 갈고리의 조준점이 덮지 않게 몸과 따로, 조준점을 그린 뒤에 그린다.
pub fn warn(e: &Enemy, wing: Wing, time: f32, target: f32) {
    let Some(sheet) = sheet::FLYER.filter(|_| e.hp > 0 && e.phase == Phase::Tell) else {
        return;
    };
    let (_, at, face, _, scale) = posed(e, wing, time, target);
    let age = f32::from(e.age) + time.fract();
    let left = (1. - age / f32::from(e.tell_ticks())).clamp(0., 1.);
    let eye = at + vec2(sheet.eye.0 * sheet.faces * face, sheet.eye.1) * scale;
    for (grow, c) in [
        (2.2, color_u8!(8, 18, 30, 235)),
        (0., color_u8!(255, 246, 214, 255)),
    ] {
        for i in 0..4 {
            let [tip, l, r] = shutter(left, i, grow).map(|p| eye + p);
            draw_triangle(tip, l, r, c);
        }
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
            let tell = stance(Phase::Tell, Phase::Approach, age as f32, 36., 500.);
            assert_eq!((tell.0, tell.2), (AIM, 0.));
        }
        for t in 0..200 {
            assert_ne!(
                stance(Phase::Approach, Phase::Approach, 0., 36., t as f32).0,
                AIM
            );
        }
        // 쏘고 쉬는 몸도 날개를 접지만, 앞으로 숙여 겨누는 몸과 다르다.
        assert!(stance(Phase::Recover, Phase::Attack, 10., 36., 0.).2 > 0.25);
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
                let (_, off, turn, _) = stance(phase, phase, age as f32, 36., age as f32);
                assert!(off.length() < 10. && turn.abs() <= 0.3);
            }
        }
    }
    /// 벨 틈의 대부분에서 날개가 접혀 있다. 편 날개는 맞는 자리 밖까지 나온다.
    #[test]
    fn wings_are_folded_for_most_of_the_opening() {
        let rest = |t| stance(Phase::Recover, Phase::Attack, t as f32, 36., t as f32).0;
        assert_eq!((0..32).filter(|&t| rest(t) == AIM).count(), 24);
    }
    #[test]
    fn a_hurt_body_goes_straight_into_the_next_aim() {
        for (was, pose) in [(Phase::Stagger, HURT), (Phase::Recover, HIGH)] {
            for t in 0..26 {
                assert_eq!(stance(Phase::Approach, was, 0., 36., t as f32).0, pose);
            }
        }
    }
    /// 뒤로 돌아간 사람을 겨눌 때, 접기 전에 이미 돌아서 있다.
    #[test]
    fn it_has_turned_before_it_folds() {
        let turn = |phase, was, age| facing(phase, was, age, 1., -1.);
        let (rest, hurt) = (Phase::Recover, Phase::Stagger);
        assert_eq!(turn(rest, Phase::Attack, 10.), (1., 1.));
        assert!(turn(rest, Phase::Attack, SPENT + TURN * 0.5).1 < 0.3);
        assert_eq!(turn(rest, Phase::Attack, SPENT + TURN), (-1., 1.));
        assert_eq!(turn(hurt, rest, 12.), (-1., 1.));
        for was in [rest, hurt] {
            assert_eq!(turn(Phase::Approach, was, 0.), (-1., 1.));
        }
    }
    #[test]
    fn the_fallen_drop_fade_and_stay_gone() {
        let mut e = Enemy::new(crate::enemy::Kind::Flyer, 300.);
        let mut w = Wing::new(&e);
        e.hp = 0;
        w.tick(&e);
        assert_eq!((w.gone, fall(0.).2), (1, 1.));
        for _ in 0..40 {
            w.tick(&e);
        }
        assert_eq!((w.gone, fall(f32::from(GONE)).2), (GONE, 0.));
        assert!(fall(12.).0.y > fall(6.).0.y * 2.);
        assert_eq!(Wing::new(&e).gone, GONE);
    }
    /// 예고는 조각 넷으로 끊겨 있고, 조여들며, 쏠 때 눈에 닿는다.
    #[test]
    fn four_wedges_close_on_the_lens() {
        let tip = |left, i| shutter(left, i, 0.)[0].length();
        for i in 0..4 {
            assert!(tip(1., i) > tip(0.5, i) && tip(0.5, i) > tip(0., i));
            assert!(tip(0., i) < 6.);
        }
        // 바깥 둘레의 절반 넘게 비어 있어 동그라미로 이어져 보이지 않는다.
        for left in [0., 0.5, 1.] {
            let [_, a, b] = shutter(left, 0, 2.2);
            assert!(a.angle_between(b).abs() * 4. < std::f32::consts::PI);
        }
    }
}
