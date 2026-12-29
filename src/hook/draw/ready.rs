//! 갈고리를 눌러 겨누는 동안의 몸짓. 고리를 꺼내 겨눈 쪽으로 들고, 떼면 그 자세에서 바로 던진다.
//! 겨눈 쪽은 규칙의 답(`Stage::aim`)을 읽기만 한다. 규칙이 바뀌면 몸도 따라 바뀐다.
use super::cel::{self, Spot};
use crate::hook::{Rope, Stage};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// 꺼내는 데와 거두는 데 드는 틱.
const DRAWN: u8 = 3;
/// 줄을 쥔 채 겨눌 때, 다른 손에서 고리까지 늘어진 끈.
const CORD: f32 = 12.;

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
    /// 손에서 고리까지의 끈. 없으면 고리를 바로 쥐고 있다.
    pub cord: bool,
    /// 거두는 중이라 몸 뒤로 들어가는가.
    pub stowed: bool,
}
impl Ready {
    /// `free`는 두 손이 고리를 들 틈이 있는가다. 톡 치는 동안에는 자세를 바꾸지 않는다.
    pub(super) fn step(&mut self, s: &Stage, free: bool) {
        self.time += 1.;
        let rope = matches!(s.rope, Rope::Idle | Rope::Stuck { .. });
        if !(free && rope && s.focus.steady()) {
            let fired = matches!(s.rope, Rope::Fly { .. } | Rope::Yank { .. });
            self.back = match self.age {
                0 => self.back.saturating_sub(1),
                _ if fired => 0,
                _ => DRAWN,
            };
            self.age = 0;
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
    }
    pub(super) fn on(&self) -> bool {
        self.age > 0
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
    /// 줄에 매달린 채 겨누면 줄을 쥔 손은 그대로 두고, 검을 쥔 손을 앞으로 가져온다.
    pub(super) fn hung(&self) -> Option<usize> {
        self.on().then_some(150)
    }
    /// 땅에 서서 겨누는 동안에도 숨을 쉰다.
    pub(super) fn breath(&self, ground: bool, alpha: f32) -> f32 {
        if self.on() && ground {
            1. + 0.014 * ((self.time + alpha) * 0.17).sin()
        } else {
            1.
        }
    }
    /// 손에 든 고리. `spot`은 그 칸에서 고리를 든 손이다.
    pub(super) fn held(&self, spot: Option<Spot>, belt: Vec2, alpha: f32) -> Option<Held> {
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
                cord: false,
                stowed: true,
            });
        }
        let Spot { at: hand, other } = spot?;
        let k = ((f32::from(self.age) - 1. + alpha) / f32::from(DRAWN)).min(1.);
        let k = k * k * (3. - 2. * k);
        // 고리가 손에서 천천히 까딱인다. 끈에 달린 고리는 조금 더 크게 흔들린다.
        let sway = if other { 0.17 } else { 0.08 } * (t * 0.21).sin();
        let turn = self.was + near(self.turn - self.was) * alpha + sway;
        // 손에서 자라듯 나온다. 고리는 처음부터 쥔 손에 있다.
        let size = 0.45 + 0.55 * k;
        let far = if other { CORD * k } else { 0. } + 33. * size;
        Some(Held {
            hand,
            tip: hand + Vec2::from_angle(turn) * far,
            turn,
            size,
            belt,
            sag: 13. + 3. * (t * 0.13).sin(),
            cord: other,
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
            r.step(&s, true);
            assert!(!r.on() && r.cell(&s, 0, None).is_none());
        }
    }
    #[test]
    fn the_hand_follows_the_rule_and_puts_the_hook_away() {
        let (mut s, mut r) = aiming(Vec2::X);
        for _ in 0..12 {
            r.step(&s, true);
        }
        let d = s.aim().at - s.hero.chest();
        assert!(near(r.turn - d.y.atan2(d.x)).abs() < 0.02);
        assert_eq!(r.cell(&s, 0, None), Some(100));
        // 겨누는 동안에도 고리는 조금씩 흔들린다.
        let spot = || {
            Some(Spot {
                at: Vec2::ZERO,
                other: false,
            })
        };
        let a = r.held(spot(), Vec2::ZERO, 0.).unwrap().turn;
        let b = r.held(spot(), Vec2::ZERO, 1.).unwrap().turn;
        assert!(a != b && (a - b).abs() < 0.05);
        // 다른 몸짓이 끼어들면 고리는 몸 뒤로 들어간다.
        r.step(&s, false);
        assert!(!r.on() && r.held(None, Vec2::ZERO, 0.).unwrap().stowed);
        for _ in 0..DRAWN {
            r.step(&s, false);
        }
        assert!(r.held(None, Vec2::ZERO, 0.).is_none());
        // 던지면 거두지 않는다.
        r.step(&s, true);
        let aim = s.aim();
        s.rope = Rope::Fly {
            tip: s.hero.chest(),
            aim,
        };
        r.step(&s, true);
        assert!(r.held(None, Vec2::ZERO, 0.).is_none());
    }
}
