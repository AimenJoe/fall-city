use super::{draw::Show, sound::Sounds, Event, Stage};
use crate::world::World;
pub struct Play {
    pub show: Show,
    sounds: Sounds,
}
impl Play {
    pub async fn new(s: &Stage) -> Self {
        Self {
            show: Show::new(s),
            sounds: Sounds::load().await,
        }
    }
    pub fn tick(&mut self, w: &mut World, quiet: bool) {
        // 온 도시의 길을 재므로 1초에 세 번만 한다.
        if w.ticks.is_multiple_of(20) || !w.route.room.open() {
            self.show.goal = w.next_bell(self.show.goal);
        }
        let s = &mut w.line;
        s.freeze = w.freeze;
        if s.ticks == 0 {
            self.show.reset(s);
        }
        self.show.follow(s);
        let h = &s.hero;
        // 앞 틱에 바닥을 딛고 있었는가.
        let was = crate::collision::Aabb::new(h.was.x + 1., h.was.y + 14., 28., 48.);
        let stood = w.route.ground(&s.map).stands(&was);
        let feet = h.at + macroquad::math::vec2(15., 62.);
        // 되짚어 가는 것은 뛰거나 내려앉는 것이 아니다.
        let rewinding = w.echo.rewind().is_some();
        if !rewinding && h.ground && h.was.y < h.at.y {
            s.events.push(Event::Land(feet, w.player.impact));
        }
        if !rewinding && !h.ground && h.was.y > h.at.y && stood {
            s.events.push(Event::Jump(feet));
        }
        if w.player.attack_age == Some(0) {
            s.events.push(Event::Slash);
        }
        if h.hurt == 45 {
            s.events.push(Event::Hurt(h.chest()));
        }
        for e in s.events.drain(..) {
            self.show.feel(e);
            if !quiet {
                self.sounds.play(e);
            }
        }
        self.show.tick(s);
        self.show.crumbs(s);
        w.echo.paint(self.show.imprint(s));
    }
    #[cfg(target_arch = "wasm32")]
    pub fn publish(&self, s: &Stage, panel: &crate::interface::Panel) {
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
                pose: u32,
                chain: u32,
            );
        }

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
                (panel.page != crate::interface::Page::Play
                    || macroquad::prelude::screen_height() > macroquad::prelude::screen_width())
                    as u32,
                self.show.pose(s, 1.) as u32,
                s.hero.chain as u32,
            );
        }
    }
}
