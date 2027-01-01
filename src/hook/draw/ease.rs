//! 몸짓이 바뀌는 틱을 잇는다. 새 그림을 앞 몸짓의 목 자리와 기울기에 맞춰 놓고
//! 몇 틱에 걸쳐 제자리로 보낸다. 규칙은 읽지도 바꾸지도 않는다.
use super::cel::{self, Pose};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// 한 틱마다 남는 몫.
const KEEP: f32 = 0.6;
/// 재주를 넘다 만 몸이 한 틱에 도는 몫과 그 끝. 넘던 빠르기를 넘지 않아서 네 틱쯤이면 바로 선다.
const SPIN: f32 = 0.55;
const WHIRL: f32 = 1.;
fn whirl(turn: f32) -> f32 {
    turn - (turn * SPIN).clamp(-WHIRL, WHIRL)
}
/// 공중 베기의 갈래.
const FLIP: [u8; 2] = [22, 25];

#[derive(Default)]
pub(super) struct Ease {
    /// 발에서 잰 목이 제자리에서 벗어난 만큼.
    off: Vec2,
    /// 윗몸이 제 기울기에서 벗어난 만큼.
    turn: f32,
    /// 넘다 만 재주를 마저 도는 중인가.
    spins: bool,
    /// 공중에서 돌아선 뒤 남은 틱.
    flip: u8,
    /// 멀리 뻗은 무기를 든 채 돌아섰는가. 무기를 늘어뜨린 도는 칸을 거치지 않는다.
    reaches: bool,
    /// 앞 틱에 그린 목과 기울기에서, 이번 틱의 몸을 앞 틱의 자리에 놓았을 때까지의 차이.
    /// 시간이 느려진 동안 틱 사이의 몸이 이만큼 물러났다가 제자리로 온다.
    slip: (Vec2, f32),
    /// 이번 틱에 땅에 내려섰다. 틱 사이의 몸은 아직 떠 있다.
    lands: bool,
    /// 앞 틱에 그린 몸짓, 보는 쪽, 목, 기울기.
    last: Option<(u8, f32, Vec2, f32)>,
}

impl Ease {
    /// 돌아서는 틱에 무기를 멀리 뻗고 있었는가.
    pub(super) fn reaches(&mut self, far: bool) {
        self.reaches = far;
    }
    /// `pose`는 손대지 않은 자세다.
    pub(super) fn step(&mut self, body: &cel::Body, air: bool, still: bool) {
        // 맞고 때린 순간 멈춘 동안에도 돌아서던 몸은 마저 돈다.
        self.flip = self.flip.saturating_sub(1);
        if still {
            // 맞은 몸짓은 멈춘 첫 틱에 다 보인다. 풀릴 때 앞 몸짓으로 되돌아가지 않는다.
            if self.last.is_some_and(|(kind, ..)| kind != body.kind) {
                (self.off, self.turn) = (Vec2::ZERO, 0.);
                self.last = Some((body.kind, body.face, body.neck, body.lean));
            }
            return;
        }
        self.off *= KEEP;
        self.turn = if self.spins {
            whirl(self.turn)
        } else {
            self.turn * KEEP
        };
        if let Some((kind, face, neck, lean)) = self.last {
            if kind != body.kind {
                let gap = neck - body.neck;
                let mut bend = lean - body.lean;
                // 넘다 만 몸이 줄을 던지며 몸짓을 또 바꿔도 마저 돈다.
                let on = self.spins && self.turn.abs() > 0.3;
                self.spins = on || FLIP.contains(&kind) && bend.abs() >= 1.2;
                // 재주를 넘는 중에는 이을 기울기가 없다.
                let near = bend.abs() < 1.2;
                self.off = gap.clamp_length_max(14.) * 0.7;
                self.turn = if self.spins {
                    // 돌던 쪽으로 남은 만큼을 돈다. 막 넘기 시작했으면 되돌아온다.
                    bend = (bend * face).rem_euclid(TAU);
                    if bend > 2. {
                        bend -= TAU;
                    }
                    bend * face - (bend * face).clamp(-WHIRL, WHIRL)
                } else if near {
                    bend.clamp(-0.5, 0.5) * 0.7
                } else {
                    0.
                };
            }
            if face != body.face && air {
                self.flip = 3;
            }
        }
        self.last = Some((
            body.kind,
            body.face,
            body.neck + self.off,
            body.lean + self.turn,
        ));
    }
    /// 다음 틱부터 세 틱에 걸쳐 돌아선다. 되짚어 온 몸이 보던 쪽으로 돌 때 쓴다.
    pub(super) fn spin(&mut self) {
        self.flip = 4;
    }
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }
    /// 앞 틱에 그린 몸에서 새 틱의 몸까지 틱 사이를 채운다. 기울기를 먼저 맞추고, 그 몸에서
    /// 다시 잰 목으로 자리를 맞춘다. 틱마다 한 번씩 그리는 제 속도에서는 쓰이지 않는다.
    pub(super) fn slip_turn(&mut self, gap: f32) {
        let gap = (gap + PI).rem_euclid(TAU) - PI;
        self.slip = (Vec2::ZERO, gap.clamp(-1.6, 1.6));
    }
    /// `room`은 발에서 바닥까지, `lands`는 이번 틱에 내려섰는가다. 발은 바닥 밑으로 가지 않는다.
    pub(super) fn slip_neck(&mut self, gap: Vec2, room: f32, lands: bool) {
        let gap = gap.clamp_length_max(26.);
        self.slip.0 = vec2(gap.x, gap.y.min(room));
        self.lands = lands;
    }
    /// 틱 사이의 `alpha`에서 몸이 벗어난 자리와 기울기.
    fn drift(&self, alpha: f32) -> (Vec2, f32) {
        let left = 1. - alpha;
        (
            self.off + self.slip.0 * left,
            self.turn + self.slip.1 * left,
        )
    }
    /// 공중에서는 몸을 옮기고, 땅에서는 발을 붙인 채 굽히고 기울인다.
    /// `hung`는 머리 위의 줄에 매달려 있는가다.
    pub(super) fn apply(&self, pose: &mut Pose, air: bool, hung: bool, alpha: f32) {
        let (off, turn) = self.drift(alpha);
        if air {
            pose.foot += off;
            pose.pivot = pose.foot + cel::CORE;
            pose.swing += turn;
        } else {
            let tall = 54.;
            let high = if self.lands { self.off.y } else { off.y };
            pose.stretch.y *= (1. - high / tall).clamp(0.82, 1.14);
            if self.lands {
                pose.foot.y += self.slip.0.y.min(0.) * (1. - alpha);
            }
            pose.pivot = pose.foot;
            pose.swing += (off.x / tall).clamp(-0.16, 0.16);
            if self.spins {
                // 재주를 넘다 내려앉은 몸은 바닥을 스치며 마저 돈다. 머리가 바닥에 묻히지 않게 뜬다.
                pose.foot.y -= 14. * (turn * 0.5).sin().abs();
                pose.pivot = pose.foot + cel::CORE;
                pose.swing += turn;
            }
        }
        self.about(pose, air, hung);
    }
    /// 공중에서 돌아설 때는 비껴선 몸, 앞을 보는 몸, 반대로 비껴선 몸을 거친다.
    fn about(&self, pose: &mut Pose, air: bool, hung: bool) {
        // 줄을 쥔 팔은 도는 동안에도 줄이 있는 곳에 있다. 팔을 옮기던 칸은 그대로 두고 좁히기만 한다.
        let first = match self.last.filter(|_| pose.held.is_none()) {
            Some((2 | 4 | 12, ..)) if hung => 199,
            Some((2 | 4, ..)) if !self.reaches => 197,
            Some((12, ..)) => 199,
            _ => {
                pose.stretch.x *= [1., 0.94, 0.88, 0.82][usize::from(self.flip.min(3))];
                return;
            }
        };
        if !air || self.flip == 0 {
            return;
        }
        pose.turn = Some(first + usize::from(self.flip == 2));
        if self.flip == 3 {
            pose.face = -pose.face;
        }
    }
    /// 몸에 쥔 것도 몸을 따라간다. 발에서 잰 자리다.
    pub(super) fn carry(&self, at: Vec2, alpha: f32) -> Vec2 {
        let (off, turn) = self.drift(alpha);
        off + cel::CORE + Vec2::from_angle(turn).rotate(at - cel::CORE)
    }
}

/// 맞은 순간의 눌림. 화면이 멈춘 동안에는 눌린 채 떨고, 풀리면 몇 틱에 돌아온다.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Flinch {
    flash: u8,
    was: f32,
    now: f32,
    /// 밀리는 쪽.
    side: f32,
    buzz: f32,
}
impl Flinch {
    /// `flash`는 규칙이 맞은 틱에 올리고 틱마다 하나씩 내리는 값이다.
    pub(super) fn tick(&mut self, flash: u8, side: f32, still: bool) {
        self.was = self.now;
        if flash > self.flash {
            (self.was, self.now, self.side, self.buzz) = (1., 1., side, 1.);
        } else if still {
            self.buzz = -self.buzz;
        } else {
            self.buzz = 0.;
            self.now = if self.now < 0.05 { 0. } else { self.now * 0.68 };
        }
        self.flash = flash;
    }
    /// 눌린 정도(0~1).
    pub(super) fn press(&self, alpha: f32) -> f32 {
        self.was + (self.now - self.was) * alpha
    }
    /// 맞은 쪽의 반대로 밀린 정도(-1~1).
    pub(super) fn shove(&self, alpha: f32) -> f32 {
        self.press(alpha) * self.side
    }
    /// 멈춘 동안의 떨림.
    pub(super) fn buzz(&self) -> f32 {
        self.buzz * 1.4
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_new_pose_starts_near_the_old_neck_and_settles_in_four_ticks() {
        let body = |kind, x, y, lean| cel::Body {
            kind,
            face: 1.,
            neck: vec2(x, y),
            lean,
            ahead: false,
        };
        let mut e = Ease::default();
        e.step(&body(1, 0., -56., 0.4), true, false);
        assert_eq!((e.off, e.turn), (Vec2::ZERO, 0.));
        let new = body(12, 6., -46., -0.1);
        e.step(&new, true, false);
        let jump = (new.neck + e.off - vec2(0., -56.)).length();
        assert!(jump < 4., "{jump}");
        for _ in 0..4 {
            e.step(&new, true, false);
        }
        assert!(e.off.length() < 1.2 && e.turn.abs() < 0.06);
        // 거꾸로 선 몸에는 기울기를 잇지 않는다.
        e.step(&body(22, 6., -10., 3.), true, false);
        assert_eq!(e.turn, 0.);
    }
    #[test]
    fn a_flip_cut_short_turns_the_rest_of_the_way() {
        // 거꾸로 선 채 줄을 던졌다. 돌던 쪽으로 마저 돌아 바로 선다. 한 틱에 넘던 빠르기보다
        // 많이 돌지 않는다.
        for (face, flip) in [-1., 1.].into_iter().flat_map(|f| FLIP.map(|k| (f, k))) {
            let body = |kind, lean: f32| cel::Body {
                kind,
                face,
                neck: vec2(0., -50.),
                lean: lean * face,
                ahead: false,
            };
            let mut e = Ease::default();
            e.step(&body(flip, -2.47), true, false);
            let turns: Vec<_> = (0..5)
                .map(|_| {
                    e.step(&body(12, 0.1), true, false);
                    e.turn * face
                })
                .collect();
            assert!((-2.2..-1.2).contains(&turns[0]), "{turns:?}");
            assert!(turns[0] + 2.57 <= WHIRL + 0.01);
            assert!(turns
                .windows(2)
                .all(|w| w[0] < w[1] && w[1] - w[0] <= WHIRL));
            assert!(turns[2] > -0.5 && turns[4] > -0.12);
        }
    }
    /// 재주를 넘다 줄을 던진 몸은 팔을 올리느라 몸짓이 또 바뀌어도 한 장에 바로 서지 않는다.
    #[test]
    fn a_flip_goes_on_through_the_throw() {
        let body = |kind, lean| cel::Body {
            kind,
            face: 1.,
            neck: vec2(0., -50.),
            lean,
            ahead: false,
        };
        let mut e = Ease::default();
        e.step(&body(22, 2.71), true, false);
        let mut last = 2.71 - TAU;
        for (kind, lean) in [(13, 0.02), (12, 0.3), (12, 0.3), (12, 0.3), (12, 0.3)] {
            let new = body(kind, lean);
            e.step(&new, true, false);
            let now = lean + e.turn;
            assert!(now > last - 0.01 && now - last < 1.35, "{last} {now}");
            last = now;
        }
        assert!((last - 0.3).abs() < 0.3, "{last}");
    }
    #[test]
    fn a_hanging_body_turns_with_its_arm_up() {
        let body = |kind, face| cel::Body {
            kind,
            face,
            neck: vec2(0., -50.),
            lean: 0.,
            ahead: false,
        };
        for (hung, cell) in [(true, 199), (false, 197)] {
            // 스스로 돌아설 때도, 되짚어 온 뒤 보던 쪽으로 돌 때도 같은 칸을 지난다.
            let mut e = Ease::default();
            e.step(&body(2, 1.), true, false);
            let mut back = Ease::default();
            back.spin();
            back.step(&body(2, -1.), true, false);
            e.step(&body(2, -1.), true, false);
            assert_eq!(e.flip, back.flip);
            let mut pose = Pose {
                backstep: None,
                walk: false,
                index: 64,
                legs: 0,
                turn: None,
                pass: None,
                hold: cel::Hold::Hang,
                held: None,
                stride: None,
                face: -1.,
                own: None,
                foot: Vec2::ZERO,
                pivot: Vec2::ZERO,
                size: Vec2::ONE,
                coast: None,
                rewind: None,
                lift: 0,
                clasp: Vec2::ZERO,
                grip: (0., false, Vec2::ONE),
                stretch: Vec2::ONE,
                swing: 0.,
                tint: WHITE,
            };
            e.about(&mut pose, true, hung);
            assert!(pose.turn.is_some_and(|c| (cell..=cell + 1).contains(&c)));
        }
    }
    #[test]
    fn a_blow_presses_at_once_and_lets_go_in_a_few_ticks() {
        let mut f = Flinch::default();
        f.tick(7, -1., true);
        assert_eq!((f.press(0.), f.shove(1.)), (1., -1.));
        for _ in 0..6 {
            f.tick(7, -1., true);
        }
        assert_eq!(f.press(1.), 1.);
        for t in 1..=5 {
            f.tick(7 - t, -1., false);
        }
        assert!(f.press(1.) < 0.2 && f.buzz() == 0.);
        // 이어 맞으면 다시 눌린다.
        f.tick(6, 1., true);
        assert_eq!(f.shove(1.), 1.);
    }
}
