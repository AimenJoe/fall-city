//! 줄의 물결. 규칙의 줄은 두 점 사이의 곧은 선이다. 여기서는 쏠 때 풀려 나가는 물결,
//! 걸린 순간의 떨림, 놓은 뒤 손으로 되감기는 줄만 더한다. 규칙은 읽지도 바꾸지도 않는다.
use super::{mix, PI};
use crate::hook::Rope;
use macroquad::prelude::*;

/// 걸린 순간의 떨림이 한 틱마다 남는 몫.
const RING: f32 = 0.8;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Idle,
    Fly,
    Taut,
    Back,
}
#[derive(Clone, Copy)]
pub(super) struct Loose {
    /// 벽에서 막 빠진 바늘 끝과 그 각도.
    from: Vec2,
    pub turn: f32,
    age: f32,
    life: f32,
    /// 빠질 때 늘어져 있던 길이.
    slack: f32,
    /// 놓는 순간 줄을 쥔 손. 몸에서 잰 자리다.
    grip: Vec2,
}
pub(super) struct Line {
    state: State,
    age: f32,
    /// 걸린 순간부터 잦아드는 떨림.
    hum: f32,
    /// 앞 틱의 바늘 끝, 각도, 늘어진 길이.
    last: (Vec2, f32, f32),
    grip: Vec2,
    loose: Option<Loose>,
    /// 앞 틱에 바늘이 손에서 나가 있던 거리.
    out: f32,
}
impl Default for Line {
    fn default() -> Self {
        Self {
            state: State::Idle,
            age: 0.,
            hum: 0.,
            last: (Vec2::ZERO, 0., 0.),
            grip: Vec2::ZERO,
            loose: None,
            out: 0.,
        }
    }
}
impl Line {
    /// `end`는 이번 틱의 손, 바늘 끝, 각도, 늘어진 길이, `body`는 몸의 자리다.
    pub fn tick(
        &mut self,
        rope: &Rope,
        end: (Vec2, Vec2, f32, f32),
        body: Vec2,
        dropped: bool,
        still: bool,
    ) {
        let state = match rope {
            Rope::Idle => State::Idle,
            Rope::Fly { .. } => State::Fly,
            Rope::Back { .. } => State::Back,
            Rope::Stuck { .. } | Rope::Yank { .. } => State::Taut,
        };
        let (hand, tip, turn, slack) = end;
        if state != self.state {
            // 쏘았던 줄이 아직 되감기는 중이면 새 바늘에 자리를 내준다.
            self.loose = (state == State::Idle && self.state != State::Back && !dropped)
                .then(|| {
                    let (from, turn, slack) = self.last;
                    let far = (from - hand).length();
                    Loose {
                        from,
                        turn,
                        age: 0.,
                        life: (far / 44.).clamp(7., 10.),
                        slack,
                        grip: self.grip,
                    }
                })
                .filter(|l| (l.from - hand).length() > 40.);
            if state == State::Taut {
                self.hum = ((tip - hand).length() * 0.045).clamp(5., 18.);
            }
            (self.state, self.age) = (state, 0.);
        } else if state == State::Fly && (tip - hand).length() + 20. < self.out {
            // 날아가던 바늘을 거두고 다시 쏘았다.
            self.age = 0.;
        } else if !still || state == State::Taut {
            self.age += 1.;
        }
        self.out = (tip - hand).length();
        if state == State::Taut {
            self.hum *= RING;
        }
        if state != State::Idle {
            self.last = (tip, turn, slack);
            self.grip = hand - body;
        } else if !still {
            self.loose = self.loose.and_then(|l| {
                let age = l.age + 1.;
                (age < l.life).then_some(Loose { age, ..l })
            });
        }
        if dropped {
            self.loose = None;
        }
    }
    /// 줄의 `k`(손이 0, 바늘이 1) 자리가 곧은 선에서 옆으로 벗어난 만큼.
    pub fn bow(&self, k: f32, far: f32, alpha: f32) -> f32 {
        let age = self.age + alpha;
        let ends = (k * PI).sin();
        match self.state {
            // 손에서 풀려 나간 줄이 바늘을 따라 물결친다. 멀리 갈수록 펴진다.
            State::Fly => {
                let deep = (far * 0.05).min(11.) * (1. - (age * 0.05).min(0.5));
                ends * deep * (k * (4. + far * 0.012) - age * 0.9).sin()
            }
            State::Back => {
                let deep = (far * 0.06).min(13.);
                ends * deep * (k * (5. + far * 0.01) + age * 0.8).sin()
            }
            // 당겨진 줄은 가운데가 가장 크게 떤다.
            State::Taut => self.hum * ends * (age * 2.1).cos(),
            State::Idle => 0.,
        }
    }
    /// 걸려 있던 바늘의 끝.
    pub fn bitten(&self) -> Option<Vec2> {
        (self.state == State::Taut).then_some(self.last.0)
    }
    pub fn loose(&self) -> Option<&Loose> {
        self.loose.as_ref()
    }
}
impl Loose {
    fn share(&self, alpha: f32) -> f32 {
        ((self.age + alpha) / self.life).min(1.)
    }
    /// 줄의 뿌리. 쥐었던 손에서 등 뒤로 미끄러진다. 자세가 바뀌었으면 옛 손까지 가지 않고 몸 앞에서 시작한다.
    pub fn root(&self, at: Vec2, back: Vec2, moved: bool, alpha: f32) -> Vec2 {
        let far = if moved { 24. } else { 90. };
        let grip = back + (at + self.grip - back).clamp_length_max(far);
        mix(grip, back, self.slide(alpha))
    }
    /// 줄 뿌리가 손에서 등 뒤로 옮겨 간 몫.
    fn slide(&self, alpha: f32) -> f32 {
        let k = ((self.age + alpha) / 5.).min(1.);
        k * k * (3. - 2. * k)
    }
    /// 되감기는 바늘 끝. 처음에는 머뭇거리다 손으로 빨려 든다.
    pub fn tip(&self, hand: Vec2, alpha: f32) -> Vec2 {
        let k = self.share(alpha);
        let far = (self.from - hand).length();
        mix(self.from, hand, k.powf(1.7)) + vec2(0., (k * PI).sin() * (far * 0.08).min(26.))
    }
    /// `k`(손이 0, 바늘이 1) 자리가 옆으로 벗어난 만큼과 아래로 처진 만큼.
    pub fn bow(&self, k: f32, far: f32, alpha: f32) -> (f32, f32) {
        let t = self.share(alpha);
        let ends = (k * PI).sin();
        let wave = (k * (5. + far * 0.012) + (self.age + alpha) * 1.1).sin();
        let deep = (far * 0.08).min(15.) * (t * 5.).min(1.);
        (
            ends * deep * wave,
            ends * (self.slack * 0.4).min(60.).max(far * 0.12 * t),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::{Aim, Mark};

    fn stuck(at: Vec2) -> Rope {
        Rope::Stuck {
            at,
            len: 200.,
            foe: None,
            crack: false,
            age: 0,
        }
    }
    #[test]
    fn a_line_hums_after_the_bite_and_goes_straight() {
        let mut l = Line::default();
        let (hand, tip) = (Vec2::ZERO, vec2(300., -200.));
        let aim = Aim {
            at: tip,
            mark: Mark::Wall,
            shot: Default::default(),
            time: 9.,
        };
        for _ in 0..4 {
            l.tick(
                &Rope::Fly { tip, aim, age: 0 },
                (hand, tip, 0., 0.),
                hand,
                false,
                false,
            );
        }
        l.tick(&stuck(tip), (hand, tip, 0., 0.), hand, false, false);
        let deep = |l: &Line| {
            (0..4)
                .map(|a| l.bow(0.5, 360., a as f32))
                .fold(0., f32::max)
        };
        assert!(deep(&l) > 5.);
        for _ in 0..16 {
            l.tick(&stuck(tip), (hand, tip, 0., 0.), hand, false, false);
        }
        assert!(deep(&l) < 0.5);
        assert!([0., 1.].iter().all(|k| l.bow(*k, 360., 0.).abs() < 0.01));
    }
    #[test]
    fn a_dropped_line_is_wound_back_to_the_hand() {
        let mut l = Line::default();
        let (hand, tip) = (Vec2::ZERO, vec2(300., -200.));
        l.tick(&stuck(tip), (hand, tip, 0., 0.), hand, false, false);
        let mut far = vec![];
        for _ in 0..20 {
            l.tick(&Rope::Idle, (hand, hand, 0., 0.), hand, false, false);
            far.extend(l.loose().map(|w| (w.tip(hand, 0.) - hand).length()));
        }
        assert!(far.len() >= 6 && l.loose().is_none());
        assert!(far.is_sorted_by(|a, b| a >= b), "{far:?}");
        // 새로 쏘면 옛 줄은 바로 비킨다.
        l.tick(&stuck(tip), (hand, tip, 0., 0.), hand, false, false);
        l.tick(&Rope::Idle, (hand, hand, 0., 0.), hand, false, false);
        assert!(l.loose().is_some());
        l.tick(&stuck(tip), (hand, tip, 0., 0.), hand, false, false);
        assert!(l.loose().is_none());
    }
    /// 매달려 뻗었던 손에서 줄을 놓고 적을 치면, 멈춘 동안에도 줄의 뿌리는 바뀐 몸에 붙어 있다.
    #[test]
    fn a_line_let_go_for_a_strike_starts_at_the_body() {
        let mut l = Line::default();
        // 주먹은 등에서 여든쯤 위에 있었다.
        let (body, back, hand) = (vec2(500., 300.), vec2(502., 320.), vec2(520., 242.));
        let tip = vec2(700., 60.);
        l.tick(&stuck(tip), (hand, tip, 0., 0.), body, false, false);
        for still in [true; 9].into_iter().chain([false; 5]) {
            l.tick(&Rope::Idle, (hand, hand, 0., 0.), body, false, still);
            let w = l.loose().unwrap();
            let far = |moved| (w.root(body, back, moved, 0.) - back).length();
            assert!(far(true) <= 24.01, "{}", far(true));
            // 매달린 자세 그대로 놓으면 그 주먹에서 빠진다.
            assert!(!still || far(false) > 70., "{}", far(false));
        }
    }
}
