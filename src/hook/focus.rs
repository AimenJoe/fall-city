//! 누르면 겨누고 떼면 쏜다. 겨누는 동안에는 집중이 닳으며 시간이 느려진다.
//! 규칙은 고정 틱 그대로 돌고, 틱이 가는 빠르기만 바뀐다. 그래서 적과 탄과 잔상도 같은 몫으로 느려진다. 여기서 "실제"는 화면 밖의 시간을 1/60초로 센 것이다.
//! 까닭과 잰 값은 docs/decisions/0010, 수치는 tuning.rs의 `HOOK`.
use super::{Aim, Event, Input, Mark, Rope, Shot, Stage, T};
use macroquad::math::Vec2;
#[derive(Clone, Copy, Debug)]
pub struct Focus {
    aiming: bool,
    /// 누른 뒤 지난 실제 시간.
    age: f32,
    /// 남은 집중. 1이면 가득. `was`는 앞 틱의 값.
    pub(super) left: f32,
    was: f32,
    /// 겨누다 스틱을 놓은 뒤 지난 실제 시간.
    idle: f32,
    /// 이번 틱의 스틱은 화면마다 이미 읽었다.
    seen: bool,
    /// 겨누는 동안 마지막으로 고른 자리. 몸이 흔들려도 표시가 이웃한 자리로 뛰지 않게 붙든다.
    kept: Option<Aim>,
    /// 땅에서 옆으로 민 것으로 읽어 수평으로 겨누고 있는가.
    level: bool,
    /// 땅에 내려서지 않고 이어 건 수.
    pub(super) run: u8,
    /// 이번 틱이 걸린 실제 시간과, 시계에 아직 더하지 않은 우수리.
    #[cfg(test)]
    real: f32,
    #[cfg(test)]
    owed: f32,
}
impl Default for Focus {
    fn default() -> Self {
        Self {
            aiming: false,
            age: 0.,
            left: 1.,
            was: 1.,
            idle: 0.,
            seen: false,
            kept: None,
            level: false,
            run: 0,
            #[cfg(test)]
            real: 1.,
            #[cfg(test)]
            owed: 0.,
        }
    }
}
impl Focus {
    pub fn aiming(&self) -> bool {
        self.aiming
    }
    /// 톡 친 것이 아니라 눌러 겨누고 있는가.
    pub fn steady(&self) -> bool {
        self.aiming && self.age >= T.quick
    }
    /// 그리는 순간에 남은 집중.
    pub fn share(&self, alpha: f32) -> f32 {
        self.was + (self.left - self.was) * alpha
    }
    /// 집중 고리가 펼쳐진 정도. 톡 치는 동안에는 나오지 않는다.
    pub fn shown(&self) -> f32 {
        if self.aiming {
            ((self.age - T.quick) / T.ramp).clamp(0., 1.)
        } else {
            0.
        }
    }
    /// 쏘지 않고 거둔다. 메뉴를 열거나 앱을 벗어나거나 손가락이 끊겼을 때 부른다.
    pub fn cancel(&mut self) {
        self.aiming = false;
        self.kept = None;
        self.level = false;
    }
    /// 느려진 정도. 제 속도면 0, 가장 느리면 1. 화면을 틱 사이로 얼마나 이을지 정한다.
    pub fn depth(&self) -> f32 {
        (1. - self.pace()) / (1. - T.slow)
    }
    /// 누른 직후와 집중이 다 닳을 무렵에는 제 속도와 매끄럽게 이어진다.
    fn pace(&self) -> f32 {
        if !self.aiming {
            return 1.;
        }
        let k = ((self.age - T.quick) / T.ramp).clamp(0., 1.);
        let end = (self.left / T.fade).min(1.);
        1. - (1. - T.slow) * k * k * (3. - 2. * k) * end
    }
}
/// 화면마다 읽은 손을 고정 틱에 나눠 준다. 누름은 다음 틱까지 받아 둔다.
/// 탐험에서는 main의 고리가 같은 일을 하고, 이것은 옛 구간의 회귀 시험만 쓴다.
#[cfg(test)]
#[derive(Default)]
pub struct Feed {
    acc: f32,
    next: Input,
}
pub(super) const TICK: f32 = 1. / 60.;
#[cfg(test)]
impl Feed {
    /// 화면 한 장. `now`의 누름은 이 화면에서 새로 눌린 것만이고, `cut`은 떼지 않고 끊긴 누름이다.
    pub fn frame(&mut self, stage: &mut Stage, now: Input, dt: f32, cut: bool) {
        let n = &mut self.next;
        if cut {
            n.hook = now.hook && now.hook_held;
        }
        *n = Input {
            hook: n.hook || now.hook && !cut,
            jump: n.jump || now.jump,
            attack: n.attack || now.attack,
            ..now
        };
        let still = stage.freeze > 0;
        self.acc += stage.heed(now.stick, now.hook_held, dt, cut, still);
    }
    /// 돌릴 틱이 있으면 그 틱의 입력.
    pub fn tick(&mut self) -> Option<Input> {
        if self.acc < TICK {
            return None;
        }
        self.acc -= TICK;
        let now = self.next;
        self.next = Input {
            hook: false,
            jump: false,
            attack: false,
            ..now
        };
        Some(now)
    }
}
impl Stage {
    /// 화면 한 장만큼 손을 읽고, 그동안 세상의 시간이 얼마나 가는지 돌려준다.
    /// `cut`은 떼지 않고 끊긴 누름, `still`은 맞고 때려 멈춘 동안이다.
    pub fn heed(&mut self, stick: Vec2, held: bool, dt: f32, cut: bool, still: bool) -> f32 {
        if cut {
            self.focus.cancel();
        }
        if self.focus.aiming() {
            self.look(stick, dt / TICK);
            self.keep();
        }
        // 떼는 순간 제 속도로 돌아와 바로 나간다. 멈춘 동안은 늘이지 않는다.
        dt * if held && !still {
            self.focus.pace()
        } else {
            1.
        }
    }
    /// 시간이 가는 빠르기. 맞고 때린 순간의 멈춤은 늘이지 않는다.
    pub(super) fn pace(&self) -> f32 {
        if self.freeze > 0 {
            1.
        } else {
            self.focus.pace()
        }
    }
    /// 스틱을 읽는다. 느려진 동안에는 화면마다 불러 표시가 손을 바로 따르게 한다.
    /// 작은 떨림만 거르고, 새로 튕기거나 놓은 것은 늦추지 않는다.
    pub fn look(&mut self, raw: Vec2, real: f32) {
        self.focus.seen = true;
        let old = self.stick;
        let (now, before) = (raw.length() >= 0.35, old.length() >= 0.35);
        // 두 엄지를 함께 떼도 겨누던 쪽으로 나간다.
        self.focus.idle = if self.focus.aiming && before && !now {
            self.focus.idle + real
        } else {
            0.
        };
        if self.focus.idle > 0. && self.focus.idle < T.linger {
            return;
        }
        self.stick = if before && now && old.angle_between(raw).abs() < 0.2 {
            old.lerp(raw, 1. - 0.58f32.powf(real)).normalize_or_zero() * raw.length()
        } else {
            raw
        };
    }
    /// 지금 고른 자리를 다음 화면까지 붙든다. 쏠 때까지 남아 있어 보이던 자리로 나간다.
    fn keep(&mut self) {
        let aim = self.aim();
        self.focus.level = self.sideways();
        self.focus.kept = (aim.mark != Mark::Empty).then_some(aim);
    }
    /// 붙들어 둔 표시. 겨누는 동안과 쏘기를 기다리는 동안에만 쓴다.
    fn held(&self) -> Option<Aim> {
        let waits = self.focus.aiming || self.hero.hook_buffer > 0;
        self.focus.kept.filter(|_| waits)
    }
    /// 앞 화면에서 잡고 있던 것인가. 적은 움직이므로 자리가 아니라 누구인지로 견준다.
    pub(super) fn holds(&self, mark: Mark) -> bool {
        self.held().is_some_and(|a| a.mark == mark)
    }
    /// 붙들어 둔 벽의 자리가 아직 보이고 닿으면 그 자리.
    pub(super) fn kept(&self, from: Vec2) -> Option<Aim> {
        let aim = self
            .held()
            .filter(|a| matches!(a.mark, Mark::Wall | Mark::Crack))?;
        let now = self.fly(Shot::toward(from, aim.at)?);
        // 금 간 기둥의 자리는 겉에서 12px 안쪽이다.
        (now.mark == aim.mark && (now.at - aim.at).length() < 14.).then_some(now)
    }
    /// 옆으로 민 것으로 읽는 범위를 넓히는 각도. 경계에서 엄지가 떨려도 겨누는 쪽이 오가지 않는다.
    pub(super) fn leeway(&self) -> f32 {
        let waits = self.focus.aiming || self.hero.hook_buffer > 0;
        if waits && self.focus.level {
            T.level
        } else {
            0.
        }
    }
    /// 스틱이 겨누기만 하는 때인가. 매달렸으면 누르자마자, 땅에서는 톡 치는 때를 넘기고부터다.
    pub(super) fn resting(&self) -> bool {
        self.focus.steady() || self.focus.aiming() && self.hanging()
    }
    /// 조준 표시가 보이는가. 갈고리를 누른 틱부터 떼거나 거둘 때까지다.
    pub fn sighted(&self) -> bool {
        self.focus.aiming() && self.hero.down == 0 && !matches!(self.rope, Rope::Yank { .. })
    }
    /// 이번 틱에 쏘는가. 멈춘 틱에도 누름과 뗌은 받는다.
    pub(super) fn trigger(&mut self, input: &Input) -> bool {
        let real = 1. / self.pace();
        if !self.focus.seen {
            self.look(input.stick, real);
        }
        let down = self.hero.down > 0;
        let f = &mut self.focus;
        f.seen = false;
        #[cfg(test)]
        {
            f.real = real;
        }
        f.was = f.left;
        f.aiming &= !down;
        // 겨누는 중에 새로 누름이 오면 그 사이에 한 번 뗀 것이다.
        let mut fire = f.aiming && (input.hook || !input.hook_held);
        if fire {
            f.aiming = false;
        }
        if input.hook && !down {
            self.take_back();
            let f = &mut self.focus;
            // 누름과 뗌이 한 틱에 들어오면 바로 쏜다.
            fire |= !input.hook_held;
            self.events.push(Event::Ready);
            f.aiming = input.hook_held;
            f.kept = None;
            f.level = false;
            (f.age, f.idle) = (0., 0.);
        } else if f.aiming {
            f.age += real;
            if f.age > T.quick {
                f.left = (f.left - real / T.focus).max(0.);
            }
        }
        fire
    }
    /// 이번 틱에 시계가 갈 만큼. 걸린 시간은 실제로 잰다.
    #[cfg(test)]
    pub(super) fn spent(&mut self) -> u32 {
        let f = &mut self.focus;
        f.owed += f.real;
        let whole = f.owed as u32;
        f.owed -= whole as f32;
        whole
    }
    /// 공중에서 새로 걸면 조금 찬다. 땅에 내려서지 않고 이어 걸면 둘째부터 더 찬다.
    pub(super) fn refresh(&mut self) {
        let f = &mut self.focus;
        if !self.hero.ground {
            let more = if f.run > 0 { T.bonus } else { 0. };
            f.left = (f.left + T.regain + more).min(1.);
        }
        f.run = f.run.saturating_add(1);
    }
    /// 땅에 내려서면 가득 찬다. 땅에 선 채로는 겨누지 않을 때만 찬다.
    pub fn rest(&mut self, was_ground: bool) {
        if self.hero.ground && !(was_ground && self.focus.aiming) {
            self.focus.left = 1.;
        }
        // 땅에서 걸어 막 떠오르는 줄은 이어 건 첫째다.
        if self.hero.ground && !self.hanging() {
            self.focus.run = 0;
        }
        // 몸이 움직인 자리에서 다시 골라, 화면에 보인 것을 붙든다.
        if self.focus.aiming {
            self.keep();
        }
    }
}

/// 엄지가 버튼보다 조금 먼저 돌아간 것을 가려내는 셈. 겨누려고 민 스틱이 그 사이 줄을 감고 몸을 민 것을 물린다.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Lead {
    /// 지금의 손짓. 스틱을 새로 밀거나 크게 돌리면 새 손짓이다.
    dir: Vec2,
    age: u8,
    /// 손짓이 시작될 때의 줄 길이와, 줄 쪽으로 가던 속도.
    len: f32,
    along: f32,
    /// 이 손짓이 옆으로 민 만큼.
    pub push: Vec2,
}
impl Stage {
    /// 매달려 민 스틱을 옆으로 미는 힘과 줄 감기로 나눈다. 돌려주는 값은 줄을 감거나 푸는 쪽이다.
    /// 비스듬히 민 것은 겨누는 손이니 감지 않고, 거의 곧게 위아래로 밀 때만 감는다.
    pub(super) fn tug(&mut self, stick: Vec2, at: Vec2, len: f32) -> f32 {
        let l = &mut self.lead;
        let idle = stick.length() < 0.35;
        if idle || l.dir == Vec2::ZERO || l.dir.angle_between(stick).abs() > 0.6 {
            let n = (at - self.hero.chest()).normalize_or_zero();
            *l = Lead {
                dir: if idle { Vec2::ZERO } else { stick },
                age: 0,
                len,
                along: self.hero.v.dot(n),
                push: Vec2::ZERO,
            };
        }
        l.age = l.age.saturating_add(1);
        let (x, y) = (stick.x.abs(), stick.y.abs());
        self.swing = if x > 0.2 { stick.x.clamp(-1., 1.) } else { 0. };
        if y > 0.5 && x < T.steep * y {
            stick.y.signum()
        } else {
            0.
        }
    }
    /// 버튼을 누른 때. 방금 민 스틱은 겨누려던 것이니, 그새 감긴 줄과 붙은 속도를 물린다.
    /// 오래 밀고 있던 것은 일부러 감거나 흔든 것이라 그대로 둔다.
    fn take_back(&mut self) {
        let (l, h) = (&mut self.lead, &mut self.hero);
        let Rope::Stuck { at, len, .. } = &mut self.rope else {
            return;
        };
        if l.dir == Vec2::ZERO || l.age > T.early {
            return;
        }
        h.v -= std::mem::take(&mut l.push);
        let reeled = l.len - *len;
        if reeled.abs() < 1. {
            return;
        }
        *len = l.len;
        let n = (*at - h.chest()).normalize_or_zero();
        let gain = h.v.dot(n) - l.along;
        if gain * reeled > 0. {
            h.v -= n * gain;
        }
    }
}
