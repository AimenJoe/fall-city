//! 갈고리를 눌러 겨누는 동안의 몸짓. 고리를 꺼내 겨눈 쪽으로 들고, 떼면 그 자세에서 바로 던진다.
//! 겨눈 쪽은 규칙의 답(`Stage::aim`)을 읽기만 한다. 규칙이 바뀌면 몸도 따라 바뀐다.
use super::cel::{self, STOWED};
use crate::hook::{Rope, Stage};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// 꺼내는 데와 거두는 데 드는 틱.
const DRAWN: u8 = 3;
/// 매달려 겨누고 나서 등의 검을 다시 쥐는 칸. 자루를 잡고, 뒤로 뽑아, 아래로 내린다.
const DRAW: [usize; 3] = [STOWED, 157, 158];

#[derive(Clone, Copy, Default)]
pub(super) struct Ready {
    /// 겨누는 자세로 지낸 틱.
    age: u8,
    /// 쏘지 않고 거두는 중이면 남은 틱.
    back: u8,
    /// 겨눈 각도와 앞 틱의 각도. 표시가 옮겨 가도 고리는 몇 틱에 걸쳐 돌아간다.
    turn: f32,
    was: f32,
    time: f32,
    /// 매달린 채 고리를 내민 팔. 바로 위에서 앞으로 40도씩 돌고, 매달리지 않았으면 0이다.
    arm: u8,
    /// 검을 다시 쥐기까지 남은 틱.
    draw: u8,
    /// 앞 틱에 고리를 들었던 손과, 매달린 채 던진 틱에 바늘이 떠나는 손. 몸에서 잰 자리다.
    hand: Option<Vec2>,
    loosed: Option<Vec2>,
}
/// 고리를 그릴 자리.
pub(super) struct Held {
    pub hand: Vec2,
    /// 바늘 끝과 각도.
    pub tip: Vec2,
    pub turn: f32,
    /// 꺼내고 거두는 동안의 크기.
    pub size: f32,
    /// 남은 줄이 걸린 허리.
    pub belt: Vec2,
    /// 손과 허리 사이에 늘어진 줄이 처진 만큼.
    pub sag: f32,
    /// 손에서 허리로 남은 줄이 이어지는가. 매달렸을 때는 다른 손이 줄을 쥐고 있어 없다.
    pub coil: bool,
    /// 거두는 중이라 몸 뒤로 들어가는가.
    pub stowed: bool,
}
impl Ready {
    /// `free`는 두 손이 고리를 들 틈이 있는가다. 톡 치는 동안에는 자세를 바꾸지 않는다.
    /// `hung`은 줄에 매달려 있으면 그 몸의 기울기다.
    pub(super) fn step(&mut self, s: &Stage, free: bool, hung: Option<f32>) {
        self.time += 1.;
        self.loosed = None;
        self.draw = if free { self.draw.saturating_sub(1) } else { 0 };
        let rope = matches!(s.rope, Rope::Idle | Rope::Stuck { .. });
        if !(free && rope && s.focus.steady()) {
            let fired = matches!(s.rope, Rope::Fly { .. } | Rope::Yank { .. });
            self.back = match self.age {
                0 => self.back.saturating_sub(1),
                _ if fired => 0,
                _ => DRAWN,
            };
            if self.arm > 0 {
                self.draw = if free { DRAW.len() as u8 } else { 0 };
                self.loosed = self.hand.filter(|_| fired);
            }
            (self.age, self.arm) = (0, 0);
            return;
        }
        let d = s.aim().at - s.hero.chest();
        let goal = d.y.atan2(d.x);
        if self.age == 0 {
            // 앞 아래에서 겨눈 쪽으로 들어 올린다.
            self.turn = if s.hero.face > 0. { 0.9 } else { PI - 0.9 };
        }
        self.was = self.turn;
        self.turn += near(goal - self.turn) * 0.5;
        self.age = self.age.saturating_add(1);
        self.back = 0;
        self.arm = hung.map_or(0, |lean| self.point(s.hero.face, lean));
    }
    /// 고리를 내밀 팔. 두 칸의 사이에서 몸이 흔들려도 팔이 오가지 않는다.
    fn point(&self, face: f32, lean: f32) -> u8 {
        let d = Vec2::from_angle(self.turn) * vec2(face, 1.);
        let a = (d.x.atan2(-d.y) - lean * face).to_degrees();
        let near = |n: u8| ((a - f32::from(n) * 40. + 180.).rem_euclid(360.) - 180.).abs();
        if self.arm > 0 && near(self.arm) < 27. {
            return self.arm;
        }
        (1..=8).fold(1, |b, n| if near(n) < near(b) { n } else { b })
    }
    /// 이번 틱에 고리를 든 손을 적어 둔다.
    pub(super) fn keep(&mut self, hand: Option<Vec2>) {
        self.hand = hand;
    }
    /// 매달린 채 던진 틱에 바늘이 떠나는 손.
    pub(super) fn loosed(&self) -> Option<Vec2> {
        self.loosed
    }
    pub(super) fn on(&self) -> bool {
        self.age > 0
    }
    /// 막 겨누기 시작한 틱인가.
    pub(super) fn fresh(&self) -> bool {
        self.age == 1
    }
    /// 손을 머리 앞까지 들었는가.
    pub(super) fn high(&self) -> bool {
        -self.turn.sin() > 0.8
    }
    /// 겨누는 몸의 칸. 던진 첫 틱의 자세와 같거나 바로 옆의 칸이라 떼는 순간 이어진다.
    pub(super) fn cell(&self, s: &Stage, legs: u8, stride: Option<usize>) -> Option<usize> {
        if !self.on() {
            return None;
        }
        Some(if s.hero.ground {
            cel::tow_cell(stride)
        } else {
            // 위를 겨눌수록 손을 높이 든다.
            match -self.turn.sin() {
                _ if self.high() => 187,
                up if up > 0.35 => 188,
                _ => 32 + usize::from(legs.min(5)),
            }
        })
    }
    /// 줄에 매달린 채 겨누면 줄을 쥔 손은 그대로 두고, 검은 등에 메고 오른손으로 고리를 내민다.
    pub(super) fn hung(&self) -> Option<usize> {
        match (self.arm, self.age, self.draw) {
            (0, _, 0) => None,
            (0, _, left) => Some(DRAW[DRAW.len() - usize::from(left)]),
            (_, 1, _) => Some(STOWED),
            (arm, ..) => Some(STOWED + usize::from(arm)),
        }
    }
    /// 땅에 서서 겨누는 동안에도 숨을 쉰다.
    pub(super) fn breath(&self, ground: bool, alpha: f32) -> f32 {
        if self.on() && ground {
            1. + 0.014 * ((self.time + alpha) * 0.17).sin()
        } else {
            1.
        }
    }
    /// 손에 든 고리. `hand`는 그 칸에서 고리를 든 손이다.
    pub(super) fn held(&self, hand: Option<Vec2>, belt: Vec2, alpha: f32) -> Option<Held> {
        let t = self.time + alpha;
        if !self.on() {
            // 거둔 고리는 허리로 돌아간다.
            let left = (f32::from(self.back) - alpha) / f32::from(DRAWN);
            return (self.back > 0 && left > 0.).then(|| Held {
                hand: belt,
                tip: belt + Vec2::from_angle(self.turn) * 33. * left,
                turn: self.turn,
                size: left,
                belt,
                sag: 0.,
                coil: false,
                stowed: true,
            });
        }
        let hand = hand?;
        let k = ((f32::from(self.age) - 1. + alpha) / f32::from(DRAWN)).min(1.);
        let k = k * k * (3. - 2. * k);
        // 고리가 손에서 천천히 까딱인다.
        let sway = 0.08 * (t * 0.21).sin();
        let turn = self.was + near(self.turn - self.was) * alpha + sway;
        // 손에서 자라듯 나온다. 고리는 처음부터 쥔 손에 있다.
        let size = 0.45 + 0.55 * k;
        let far = 33. * size;
        Some(Held {
            hand,
            tip: hand + Vec2::from_angle(turn) * far,
            turn,
            size,
            belt,
            sag: 13. + 3. * (t * 0.13).sin(),
            coil: self.arm == 0,
            stowed: false,
        })
    }
}
fn near(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::Input;

    /// 누른 채 `t`번째 틱.
    fn press(s: &mut Stage, stick: Vec2, t: u32) {
        s.trigger(&Input {
            stick,
            hook: t == 0,
            hook_held: true,
            ..Default::default()
        });
    }
    fn aiming(stick: Vec2) -> (Stage, Ready) {
        let mut s = Stage::street();
        s.hero.at = vec2(300., 418.);
        s.hero.ground = true;
        for t in 0..20 {
            press(&mut s, stick, t);
        }
        assert!(s.focus.steady());
        (s, Ready::default())
    }
    #[test]
    fn a_tap_never_changes_the_body() {
        let mut s = Stage::street();
        let mut r = Ready::default();
        for t in 0..3 {
            press(&mut s, Vec2::X, t);
            r.step(&s, true, None);
            assert!(!r.on() && r.cell(&s, 0, None).is_none());
        }
    }
    #[test]
    fn the_hand_follows_the_rule_and_puts_the_hook_away() {
        let (mut s, mut r) = aiming(Vec2::X);
        for _ in 0..12 {
            r.step(&s, true, None);
        }
        let d = s.aim().at - s.hero.chest();
        assert!(near(r.turn - d.y.atan2(d.x)).abs() < 0.02);
        assert_eq!(r.cell(&s, 0, None), Some(100));
        // 겨누는 동안에도 고리는 조금씩 흔들린다.
        let spot = || Some(Vec2::ZERO);
        let a = r.held(spot(), Vec2::ZERO, 0.).unwrap().turn;
        let b = r.held(spot(), Vec2::ZERO, 1.).unwrap().turn;
        assert!(a != b && (a - b).abs() < 0.05);
        // 다른 몸짓이 끼어들면 고리는 몸 뒤로 들어간다.
        r.step(&s, false, None);
        assert!(!r.on() && r.held(None, Vec2::ZERO, 0.).unwrap().stowed);
        for _ in 0..DRAWN {
            r.step(&s, false, None);
        }
        assert!(r.held(None, Vec2::ZERO, 0.).is_none());
        // 던지면 거두지 않는다.
        r.step(&s, true, None);
        let aim = s.aim();
        s.rope = Rope::Fly {
            tip: s.hero.chest(),
            aim,
            age: 0,
        };
        r.step(&s, true, None);
        assert!(r.held(None, Vec2::ZERO, 0.).is_none());
    }
    /// 매달려 겨누면 검을 등에 메고 겨눈 쪽으로 팔을 뻗고, 던진 뒤 세 틱에 걸쳐 다시 쥔다.
    #[test]
    fn a_hanging_arm_points_at_the_catch_and_draws_the_sword_again() {
        for face in [1., -1.] {
            let (mut s, mut r) = aiming(vec2(face, -1.));
            s.hero.face = face;
            r.step(&s, true, Some(0.));
            assert_eq!(r.hung(), Some(STOWED));
            for _ in 0..12 {
                r.step(&s, true, Some(0.));
            }
            // 그 칸의 팔은 겨눈 쪽에서 스무 도 넘게 벗어나지 않는다.
            let arm = f32::from(r.arm) * 40f32.to_radians();
            let d = Vec2::from_angle(r.turn) * vec2(face, 1.);
            assert!(near(arm - d.x.atan2(-d.y)).abs() < 21f32.to_radians());
            assert_eq!(r.hung(), Some(STOWED + usize::from(r.arm)));
            // 두 칸의 가운데에서 조금 흔들려도 팔은 그대로다.
            let kept = r.arm;
            for lean in [0.06, -0.06, 0.06] {
                r.step(&s, true, Some(lean));
                assert_eq!(r.arm, kept);
            }
            let hand = Some(vec2(20., -40.));
            r.keep(hand);
            let aim = s.aim();
            s.rope = Rope::Fly {
                tip: s.hero.chest(),
                aim,
                age: 0,
            };
            r.step(&s, true, Some(0.));
            assert_eq!((r.loosed(), r.hung()), (hand, Some(DRAW[0])));
            for cell in [Some(DRAW[1]), Some(DRAW[2]), None] {
                r.step(&s, true, Some(0.));
                assert_eq!((r.loosed(), r.hung()), (None, cell));
            }
        }
    }
}
