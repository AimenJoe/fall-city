//! Device state is sampled on render frames. Edges are consumed once by simulation ticks.
use macroquad::prelude::*;
#[derive(Clone, Copy, Debug, Default)]
pub struct Actions {
    pub use_near: Option<crate::opening::Target>,
    pub axis: f32,
    pub vertical: i8,
    pub aim: i8,
    pub drop: bool,
    pub jump: bool,
    pub jump_held: bool,
    pub attack: bool,
    pub dodge: bool,
    pub echo: bool,
    pub hook: bool,
    pub hook_held: bool,
    /// 패드 스틱을 기울인 그대로. 갈고리를 겨눌 때 쓴다.
    pub lean: Vec2,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Latch {
    pending: Actions,
}
impl Latch {
    /// 떼지 않고 끊긴 갈고리는 아직 쓰지 않은 누름까지 버린다.
    pub fn cut_hook(&mut self) {
        self.pending.hook = false;
    }
    pub fn push(&mut self, a: Actions) {
        // Continuous steering is independent of the buffered jump edge.
        self.pending.use_near = a.use_near.or(self.pending.use_near);
        self.pending.axis = a.axis;
        if a.hook || !self.pending.hook {
            self.pending.lean = a.lean;
        }
        self.pending.hook |= a.hook;
        self.pending.hook_held = a.hook_held;
        self.pending.vertical = a.vertical;
        if a.attack {
            self.pending.aim = a.aim;
        }
        if a.jump {
            self.pending.drop = a.drop;
        }
        self.pending.jump_held = a.jump_held;
        self.pending.jump |= a.jump;
        self.pending.attack |= a.attack;
        self.pending.dodge |= a.dodge;
        self.pending.echo |= a.echo;
    }
    pub fn take(&mut self) -> Actions {
        let a = self.pending;
        self.pending.use_near = None;
        self.pending.jump = false;
        self.pending.attack = false;
        self.pending.dodge = false;
        self.pending.echo = false;
        self.pending.hook = false;
        a
    }
}
/// 저장되는 탐험을 여는 방법. 연습은 `Ui::reset`과 `Ui::scenario`만 쓴다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Begin {
    /// 옛 진행을 지우고 처음부터.
    Fresh,
    Resume,
    /// 지금 하던 것을 처음부터. 연습 중이면 연습만 다시 한다.
    Again,
}
#[derive(Default)]
pub struct Ui {
    #[cfg(feature = "dev")]
    pub train: bool,
    pub begin: Option<Begin>,
    pub gaze: f32,
    pub up: bool,
    pub down: bool,
    pub accept: bool,
    pub back: bool,
    pub pad: bool,
    pub map: bool,
    pub reset: bool,
    #[cfg(feature = "dev")]
    pub next: bool,
    #[cfg(feature = "dev")]
    pub prev: bool,
    #[cfg(feature = "dev")]
    pub row: bool,
    #[cfg(feature = "dev")]
    pub increase: bool,
    #[cfg(feature = "dev")]
    pub decrease: bool,
    #[cfg(feature = "dev")]
    pub export: bool,
    #[cfg(feature = "dev")]
    pub scenario: Option<crate::scene::Scene>,
}
pub struct Input {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pads: gamepads::Gamepads,
}
impl Input {
    pub fn new() -> Self {
        Self {
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            pads: gamepads::Gamepads::new(),
        }
    }
    pub fn poll(&mut self) -> (Actions, Ui) {
        let mut a = Actions {
            axis: (is_key_down(KeyCode::D) || is_key_down(KeyCode::Right)) as i32 as f32
                - (is_key_down(KeyCode::A) || is_key_down(KeyCode::Left)) as i32 as f32,
            jump: is_key_pressed(KeyCode::Space),
            jump_held: is_key_down(KeyCode::Space),
            attack: is_key_pressed(KeyCode::J),
            dodge: is_key_pressed(KeyCode::K) || is_key_pressed(KeyCode::LeftShift),
            echo: is_key_pressed(KeyCode::L),
            hook: is_key_pressed(KeyCode::I),
            hook_held: is_key_down(KeyCode::I),
            ..Default::default()
        };
        let mut ui = Ui {
            #[cfg(feature = "dev")]
            train: false,
            begin: None,
            gaze: (is_key_down(KeyCode::Down) || is_key_down(KeyCode::S)) as i32 as f32
                - (is_key_down(KeyCode::Up) || is_key_down(KeyCode::W)) as i32 as f32,
            up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W),
            down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S),
            accept: is_key_pressed(KeyCode::Enter),
            back: is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back),
            pad: false,
            map: is_key_pressed(KeyCode::P),
            reset: cfg!(feature = "dev") && is_key_pressed(KeyCode::R),
            #[cfg(feature = "dev")]
            next: is_key_pressed(KeyCode::E),
            #[cfg(feature = "dev")]
            prev: is_key_pressed(KeyCode::Q),
            #[cfg(feature = "dev")]
            row: is_key_pressed(KeyCode::F),
            #[cfg(feature = "dev")]
            increase: is_key_pressed(KeyCode::RightBracket),
            #[cfg(feature = "dev")]
            decrease: is_key_pressed(KeyCode::LeftBracket),
            #[cfg(feature = "dev")]
            export: is_key_pressed(KeyCode::O),
            #[cfg(feature = "dev")]
            scenario: [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
                KeyCode::Key6,
                KeyCode::Key7,
                KeyCode::Key8,
                KeyCode::Key9,
                KeyCode::Key0,
            ]
            .iter()
            .position(|k| is_key_pressed(*k))
            .map(crate::scene::Scene::pick),
        };
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            use gamepads::Button;
            self.pads.poll();
            for pad in self.pads.all() {
                let (lx, ly) = pad.left_stick();
                if pad.is_currently_pressed(Button::DPadUp) {
                    ui.gaze = -1.;
                } else if pad.is_currently_pressed(Button::DPadDown) {
                    ui.gaze = 1.;
                } else if ly.abs() > 0.45 {
                    ui.gaze = -ly.signum();
                }
                {
                    // 십자키를 누르면 스틱이 조금 쏠려 있어도 십자키를 따른다.
                    let cross = [
                        Button::DPadUp,
                        Button::DPadDown,
                        Button::DPadLeft,
                        Button::DPadRight,
                    ]
                    .into_iter()
                    .any(|b| pad.is_currently_pressed(b));
                    let v = if cross { Vec2::ZERO } else { vec2(lx, -ly) };
                    if v.length() > a.lean.length().max(0.25) {
                        a.lean = v;
                    }
                }
                ui.up |= ly > 0.65;
                ui.down |= ly < -0.65;
                let x = if pad.is_currently_pressed(Button::DPadLeft) {
                    -1.0
                } else if pad.is_currently_pressed(Button::DPadRight) {
                    1.0
                } else if lx.abs() > 0.25 {
                    lx
                } else {
                    0.0
                };
                if x.abs() > a.axis.abs() {
                    a.axis = x;
                }
                a.jump |= pad.is_just_pressed(Button::ActionDown);
                a.jump_held |= pad.is_currently_pressed(Button::ActionDown);
                a.attack |= pad.is_just_pressed(Button::ActionLeft);
                a.dodge |= pad.is_just_pressed(Button::ActionRight);
                a.echo |= pad.is_just_pressed(Button::FrontRightLower);
                a.hook |= pad.is_just_pressed(Button::ActionUp);
                a.hook_held |= pad.is_currently_pressed(Button::ActionUp);
                ui.pad |= a.hook;
                ui.map |= pad.is_just_pressed(Button::LeftStick);
                ui.back |= pad.is_just_pressed(Button::RightCenterCluster);
                ui.up |= pad.is_just_pressed(Button::DPadUp);
                ui.down |= pad.is_just_pressed(Button::DPadDown);
                ui.pad |= x.abs() > 0.25
                    || ui.back
                    || ui.up
                    || ui.down
                    || pad.is_just_pressed(Button::ActionDown)
                    || pad.is_just_pressed(Button::ActionLeft)
                    || pad.is_just_pressed(Button::ActionRight)
                    || pad.is_just_pressed(Button::FrontRightLower)
                    || pad.is_just_pressed(Button::LeftStick);
                #[cfg(feature = "dev")]
                {
                    ui.next |= pad.is_just_pressed(Button::FrontRightUpper);
                }
                #[cfg(feature = "dev")]
                {
                    ui.prev |= pad.is_just_pressed(Button::FrontLeftUpper);
                }
                #[cfg(feature = "dev")]
                {
                    ui.row |= pad.is_just_pressed(Button::LeftCenterCluster);
                }
                #[cfg(feature = "dev")]
                {
                    ui.increase |= pad.is_currently_pressed(Button::RightStick)
                        && pad.is_just_pressed(Button::DPadUp);
                }
                #[cfg(feature = "dev")]
                {
                    ui.decrease |= pad.is_currently_pressed(Button::RightStick)
                        && pad.is_just_pressed(Button::DPadDown);
                }
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            use KeyCode::*;
            let axis = macroquad::miniquad::native::joystick_axes();
            let x = if axis[4].abs() > 0.5 {
                axis[4]
            } else {
                axis[0]
            };
            if x.abs() > 0.25 {
                a.axis = x;
            }
            {
                let v = vec2(axis[0], axis[1]);
                if v.length() > 0.25 {
                    a.lean = v;
                }
            }
            let y = if axis[5].abs() > 0.5 {
                axis[5]
            } else {
                axis[1]
            };
            if y.abs() > 0.45 {
                ui.gaze = y.signum();
            }
            ui.up |= axis[5] < -0.5 || axis[1] < -0.65;
            ui.down |= axis[5] > 0.5 || axis[1] > 0.65;
            a.jump |= is_key_pressed(F13);
            a.jump_held |= is_key_down(F13);
            a.dodge |= is_key_pressed(F14);
            a.attack |= is_key_pressed(F15);
            a.echo |= is_key_pressed(F20);
            a.hook |= is_key_pressed(F16);
            a.hook_held |= is_key_down(F16);
            ui.back |= is_key_pressed(F23);
            ui.map |= is_key_pressed(F21);
            ui.pad = x.abs() > 0.25
                || ui.up
                || ui.down
                || ui.back
                || ui.map
                || a.attack
                || a.dodge
                || a.jump
                || a.hook
                || a.echo;
        }
        (a, ui)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edge_survives_no_tick_but_not_two_ticks() {
        let mut l = Latch::default();
        l.push(Actions {
            attack: true,
            ..Default::default()
        });
        l.push(Actions::default());
        assert!(l.take().attack);
        assert!(!l.take().attack);
    }
}
