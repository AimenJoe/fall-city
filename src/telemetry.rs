//! 브라우저 시험이 읽는 상태. 게임은 이 값을 다시 읽지 않는다.
//! 칸을 바꾸면 web/touch.js의 이름과 tests/의 확인도 함께 바꾼다.
use crate::{
    interface::{Page, Panel},
    scene::Scene,
    tuning::Tuning,
    world::World,
};
use macroquad::prelude::{screen_height, screen_width};
#[no_mangle]
pub extern "C" fn fall_city_probe_crate_version() -> u32 {
    1
}
pub fn publish(scene: Scene, world: &World, t: Tuning, panel: &Panel) {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn fall_city_state(
            scenario: u32,
            tick: u32,
            x: f32,
            y: f32,
            hp: u32,
            enemy_hp: u32,
            attack: u32,
            dash: u32,
            windup: u32,
            phase: u32,
            room: u32,
            flags: u32,
            lifts: u32,
            deaths: u32,
            modern: u32,
            vx: f32,
            vy: f32,
            grounded: u32,
            uses: u32,
            ready: u32,
            paused: u32,
            dev: u32,
            menu: u32,
            touch: u32,
            swap: u32,
            size: u32,
            gaze: f32,
            aim: i32,
            look: f32,
            dash_cut: u32,
            lesson: u32,
            tips: u32,
            weapon: u32,
            holding: u32,
            moves: u32,
            extras: u32,
            enemy_age: u32,
        );
    }
    unsafe {
        fall_city_state(
            scene as u32,
            world.ticks as u32,
            world.player.body.x,
            world.player.body.y,
            u32::from(world.player.hp),
            world.enemies.iter().map(|e| u32::from(e.hp)).sum(),
            world.player.attack_age.map_or(255, u32::from),
            u32::from(world.player.dash),
            u32::from(world.player.windup(t)),
            world.enemies.first().map_or(0, |e| e.phase as u32),
            world.route.room as u32,
            u32::from(world.route.ability)
                + 2 * u32::from(world.route.shortcut)
                + 4 * u32::from(world.route.reward)
                + 8 * u32::from(world.cleared)
                + 16 * u32::from(world.route.gate),
            world.route.lifts,
            world.route.deaths,
            u32::from(t.modern),
            world.player.vx,
            world.player.vy,
            u32::from(world.player.grounded),
            world.echo.uses,
            world.echo.ready() as u32,
            (panel.page != Page::Play || screen_height() > screen_width()) as u32,
            cfg!(feature = "dev") as u32,
            panel.page as u32,
            panel.touch as u32,
            panel.swapped as u32,
            panel.large as u32,
            panel.gaze,
            world.player.aim as i32,
            world.player.look(),
            world.player.dash_cut as u32,
            panel.guide.step(world) as u32,
            (!panel.hide_tips) as u32,
            panel.weapon as u32,
            world.holding() as u32,
            world.fight.seen,
            world.extras as u32,
            world.enemies.first().map_or(0, |e| e.age as u32),
        );
    }
}
