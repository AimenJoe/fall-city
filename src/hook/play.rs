//! 갈고리 구간을 게임의 메뉴와 입력과 화면에 잇는다.
use super::{draw::Show, sound::Sounds, Input, Stage};
use crate::{input::Actions, interface::Panel};
use macroquad::prelude::*;
pub struct Play {
    pub stage: Stage,
    show: Show,
    sounds: Sounds,
    acc: f32,
    next: Input,
    open: bool,
}
impl Play {
    pub async fn new() -> Self {
        let stage = Stage::new();
        Self {
            show: Show::new(&stage),
            sounds: Sounds::load().await,
            acc: 0.,
            next: Input::default(),
            open: false,
            stage,
        }
    }
    /// 이번 화면을 이 구간이 그렸으면 참. 메뉴는 `panel`이 그대로 맡는다.
    pub fn frame(&mut self, panel: &mut Panel, a: &Actions, reset: bool) -> bool {
        if !panel.hook {
            self.open = false;
            return false;
        }
        if !self.open || reset {
            self.stage = Stage::new();
            self.show.reset(&self.stage);
            self.next = Input::default();
            self.acc = 0.;
        }
        self.open = true;
        self.show.touch = panel.touch;
        self.show.select(panel.costume);
        let live = panel.playing() && screen_height() <= screen_width();
        if live {
            let n = &mut self.next;
            n.stick = panel.tilt(a);
            n.hook |= a.echo || a.dodge;
            n.jump |= a.jump;
            n.attack |= a.attack;
            n.hook_held = a.hook_held;
            n.jump_held = a.jump_held;
            self.acc += get_frame_time().min(0.1);
        } else {
            self.acc = 0.;
            self.next = Input::default();
        }
        while self.acc >= 1. / 60. {
            self.acc -= 1. / 60.;
            self.stage.step(self.next);
            self.next.hook = false;
            self.next.jump = false;
            self.next.attack = false;
            let mut heard: Vec<std::mem::Discriminant<super::Event>> = vec![];
            for e in std::mem::take(&mut self.stage.events) {
                self.show.feel(e);
                let kind = std::mem::discriminant(&e);
                // 벽돌 열 개가 한꺼번에 부서져도 소리는 하나다.
                if !panel.quiet && !heard.contains(&kind) {
                    heard.push(kind);
                    self.sounds.play(e);
                }
            }
            self.show.tick(&self.stage);
        }
        #[cfg(target_arch = "wasm32")]
        self.publish(panel);
        let width = panel.width;
        let vh = screen_height() * width / screen_width().max(1.);
        clear_background(color_u8!(6, 16, 29, 255));
        // 멈춘 틱에는 지난 자리와 섞지 않는다.
        let alpha = if self.stage.freeze > 0 || !live {
            1.
        } else {
            self.acc * 60.
        };
        self.show
            .world(&self.stage, &panel.sky, vec2(width, vh), alpha);
        let mut screen = Camera2D::from_display_rect(Rect::new(0., (540. - vh) * 0.5, width, vh));
        screen.zoom.y *= -1.;
        set_camera(&screen);
        if panel.playing() {
            self.show.gauges(&self.stage);
        }
        panel.hook_hud(&self.stage, self.show.cheer, self.show.time);
        true
    }
    #[cfg(target_arch = "wasm32")]
    fn publish(&self, panel: &Panel) {
        #[link(wasm_import_module = "env")]
        extern "C" {
            fn fall_city_hook(
                tick: u32,
                x: f32,
                y: f32,
                vx: f32,
                vy: f32,
                ground: u32,
                hanging: u32,
                hooks: u32,
                flings: u32,
                throws: u32,
                bells: u32,
                hp: u32,
                holding: u32,
                paused: u32,
                costume: u32,
                pose: u32,
            );
        }
        let s = &self.stage;
        unsafe {
            fall_city_hook(
                s.ticks as u32,
                s.hero.at.x,
                s.hero.at.y,
                s.hero.v.x,
                s.hero.v.y,
                s.hero.ground as u32,
                s.hanging() as u32,
                s.hooks,
                s.flings,
                s.throws,
                s.rung() as u32,
                s.hero.hp as u32,
                s.hero.holding.is_some() as u32,
                !panel.playing() as u32,
                panel.costume as u32,
                self.show.pose(s, 1.) as u32,
            );
        }
    }
}
