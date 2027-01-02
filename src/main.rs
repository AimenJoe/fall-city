mod art;
mod combat;
mod district;
mod guide;
mod interface;
use interface::Page;

mod collision;
mod cue;
#[cfg(test)]
mod deflect_tests;
mod echo;
mod enemy;
#[cfg(test)]
mod evade_tests;
mod ground;
mod hook;
mod input;
#[cfg(feature = "dev")]
mod lab;
mod opening;
mod painted;
mod player;
mod route;
mod save;
mod scene;
mod sfx;
mod shade;
mod station;
#[cfg(target_arch = "wasm32")]
mod telemetry;
mod text;
mod tow;
mod tuning;
mod view;
mod way;
mod words;
mod world;
use input::{Begin, Input, Latch};
use macroquad::prelude::*;
use scene::Scene;
#[cfg(not(feature = "dev"))]
use tuning::Tuning;
use world::{Event, World};
fn config() -> Conf {
    Conf {
        window_title: "FALL CITY | Return Loop".into(),
        window_width: 960,
        window_height: 540,
        window_resizable: true,
        // 개발판에서 먼저 폰의 촘촘한 화면을 그대로 쓴다.
        // Keep the standalone mobile walk at CSS resolution even on 3x screens.
        high_dpi: cfg!(feature = "dev")
            && !cfg!(all(feature = "concourse", target_arch = "wasm32")),
        // Android의 내비게이션 막대를 숨긴다. Cargo.toml의 fullscreen은 상태 막대만 맡는다.
        fullscreen: cfg!(target_os = "android"),
        ..Default::default()
    }
}
#[macroquad::main(config)]
async fn main() {
    #[cfg(feature = "concourse")]
    return hook::concourse::run().await;
    #[cfg(not(feature = "concourse"))]
    campaign().await;
}

#[cfg_attr(feature = "concourse", allow(dead_code))]
async fn campaign() {
    let size = (24. * screen_dpi_scale()).ceil() as u16;
    macroquad::text::get_default_font().populate_font_cache(&Font::ascii_character_list(), size);
    let mut input = Input::new();
    let mut latch = Latch::default();
    let mut scene = Scene::Explore;
    let mut world = World::new(scene);
    #[cfg(feature = "dev")]
    let mut lab = lab::Lab::new();
    simulate_mouse_with_touch(false);
    let mut panel = interface::Panel::new();
    panel.chime = interface::Chime::load().await;
    let mut saves = save::Saves::load(save::Device);
    panel.apply(saves.settings());
    // 첫 화면에서 연 탐험만 저장한다. 연습실과 개발용 키로 바꾼 장면은 저장을 건드리지 않는다.
    let mut real = false;
    let mut acc = 0.;
    let mut flash = 0.;

    let mut rotated = false;
    let mut look = 0_f32;
    let mut hook = hook::Play::new(&world.line).await;
    let sfx = sfx::Sfx::load().await;
    loop {
        let (mut a, mut ui) = input.poll();
        let filing = panel.page == Page::Play && world.route.continuous && world.telling();
        let reading = panel.report.open;
        let steer = a.axis;
        let old = panel.page;
        panel.resume = saves.resume_room();
        panel.town.here = world.route.room.open();
        panel.town.next = hook.show.goal.map(|g| g.bell);
        panel.chapter = world.route.chapter;
        panel.lent = world.lent_here();
        panel.echo_open = world.route.permits(3);
        panel.empty_hands = world.unarmed();
        panel.teaching = panel.guide.teaching(&world);
        panel.nearby = world.nearby();
        panel.poll(&mut a, &mut ui);
        let mut reply = if reading && !panel.report.open {
            panel.finish_conversation(&mut world, filing)
        } else {
            None
        };
        if filing && !world.awaiting_report() {
            a = Default::default();
            panel.clear();
            latch = Default::default();
        }
        // 손가락이 끊기거나 화면을 벗어나면 갈고리를 쏘지 않고 거둔다.
        let cut = std::mem::take(&mut panel.cut);
        if cut {
            latch.cut_hook();
            a.hook &= a.hook_held;
        }
        let mut stored = saves.choose(panel.settings());
        let opened = match ui.begin {
            Some(Begin::Resume) => saves.resume(),
            Some(Begin::Again) if !real => {
                ui.reset = true;
                None
            }
            Some(_) => {
                stored &= saves.restart();
                Some(World::arrival())
            }
            None => None,
        };
        if old != panel.page {
            latch = Latch::default();
            acc = 0.;
            world.pending = Default::default();
            world.line.focus.cancel();
        }
        let prev = scene;
        #[cfg(feature = "dev")]
        {
            if ui.train {
                scene = Scene::Training;
                ui.reset = true;
            }
            if ui.next {
                scene = scene.next()
            }
            if ui.prev {
                scene = scene.prev()
            }
            if let Some(s) = ui.scenario {
                scene = s;
            }
            lab.apply(&ui);
        }
        if panel.page == Page::Title {
            scene = Scene::Explore;
        }
        if let Some(w) = opened {
            scene = Scene::Explore;
            world = w;
            // 메뉴에서부터 누르던 방향이다. 방에 내릴 때처럼 곁의 문은 뗄 때까지 받지 않는다.
            a.axis = steer;
            world.land(steer);
            panel.guide.restart();
            real = true;
            panel.practice = false;
            latch = Latch::default();
            acc = 0.;
        } else if ui.reset || scene != prev {
            world = World::new(scene);
            panel.guide.restart();
            real = false;
            panel.practice = panel.page != Page::Title;
            if panel.page != Page::Title {
                panel.open(Page::Play);
            }
            latch = Latch::default();
            acc = 0.;
        }
        if world.ticks == 0 && panel.page != Page::Title {
            world.line.sync(
                &world.player,
                &world.enemies,
                &world.route,
                world.weapon,
                world.weapon.tune(Default::default()),
            );
            hook.show.reset(&world.line);
        }
        let portrait = screen_height() > screen_width();
        if portrait || rotated {
            latch = Latch::default();
            acc = 0.;
            world.pending = Default::default();
            world.line.focus.cancel();
            panel.clear();
        }
        if panel.page != Page::Play || portrait || ui.reset {
            look = 0.;
            world.player.look_ticks = 0;
        }
        let paused = panel.page != Page::Play || portrait || reading;
        if !paused {
            latch.push(a);
        }
        #[cfg(feature = "dev")]
        let t = lab.tuning;
        #[cfg(not(feature = "dev"))]
        let t = Tuning::default();
        if world.player.attack_age.is_none() {
            world.weapon = if world.route.chapter >= station::Chapter::Echo {
                panel.weapon
            } else {
                Default::default()
            };
        }
        if !paused && !rotated {
            acc += world.heed(&a, get_frame_time().min(0.1), cut);
        }
        rotated = portrait;
        // 닫은 프레임 안에서 한 틱만 소비해야 다음 메뉴 입력보다 저장이 앞선다.
        // 신고와 일기 재열람은 상호작용 결과가 없으므로 시간을 진행하지 않는다.
        if reply.is_some() {
            acc = 1. / 60.;
        }
        while acc >= 1. / 60. {
            let tick = world.ticks;
            // 대화가 끝나야 원래 상호작용을 한 번 실행한다. 닫은 입력은 물리로 넘기지 않는다.
            let mut action = latch.take();
            if let Some(target) = reply.take() {
                action = input::Actions {
                    use_near: Some(target),
                    ..Default::default()
                };
            } else if panel.converse(&world, action) {
                world.pending = Default::default();
                latch = Default::default();
                acc = 0.;
                break;
            }
            world.step(action, t);
            if tick != world.ticks {
                let seen = hook.tick(&world, panel.quiet);
                world.echo.paint(seen);
            } else {
                hook.still(&world);
            }
            panel.guide.observe(&world);
            acc -= 1. / 60.;
        }
        // 이륙한 프레임부터 이전 시선 오프셋을 서서히 놓는다.
        look += (world.player.look() - look) * (1. - (-10. * get_frame_time().min(0.1)).exp());
        hook.show.touch = panel.touch;
        hook.show.sign = panel.brow();
        if paused {
            hook.show.unsight();
        }
        let alpha = world.alpha(acc * 60.);
        let t = world.weapon.tune(t);
        if real {
            stored &= saves.keep(&world);
        }
        panel.warning = if stored {
            (panel.warning - get_frame_time()).max(0.)
        } else {
            4.
        };
        #[cfg(target_arch = "wasm32")]
        {
            telemetry::publish(scene, &world, t, &panel);
            if panel.page != Page::Title {
                hook.publish(&world.line, &panel);
            }
        }
        for e in world.events.drain(..) {
            match e {
                Event::Hit => flash = 0.09,
                Event::Hurt => flash = 0.12,
                Event::Parry | Event::Win | Event::Lift | Event::Unlock | Event::Rewind => {}
            }
            if !panel.quiet {
                sfx.play(e);
            }
        }
        flash = (flash - get_frame_time()).max(0.);
        panel.heed(&world, get_frame_time().min(0.1));
        if !paused && (world.cleared || (world.player.hp == 0 && !world.route.active())) {
            panel.open(Page::End);
        }
        panel.idle(&mut hook, get_frame_time());
        view::frame(view::Frame {
            world: &world,
            tuning: t,
            panel: &panel,
            show: &hook.show,
            look,
            alpha,
            flash,
            #[cfg(feature = "dev")]
            lab: scene.spec().tuning.then_some((&lab, scene)),
        });
        set_default_camera();
        next_frame().await;
    }
}
#[cfg(test)]
mod motion_tests;

#[cfg(test)]
mod crumble_tests;
#[cfg(test)]
mod first_tests;
#[cfg(test)]
mod golden;
#[cfg(test)]
mod open_fight_tests;
#[cfg(test)]
mod open_tests;
#[cfg(test)]
mod texture_tests;
