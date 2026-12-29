mod art;
mod combat;
mod guide;
mod interface;
use interface::Page;

mod collision;
mod echo;
mod enemy;
mod hook;
mod input;
#[cfg(feature = "dev")]
mod lab;
mod player;
mod route;
mod save;
mod tuning;
mod world;
use collision::Aabb;
use enemy::{Kind, Phase};
use input::{Begin, Input, Latch};
use macroquad::audio::{load_sound_from_bytes, play_sound_once};
use macroquad::prelude::*;
#[cfg(not(feature = "dev"))]
use tuning::Tuning;
#[cfg(feature = "dev")]
use world::SCENARIOS;
use world::{Event, World};
fn rect(r: Aabb, c: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, c);
}
fn border(r: Aabb, c: Color) {
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., c);
}
fn text(s: &str, x: f32, y: f32, size: f32, c: Color) {
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font_size: 24,
            font_scale: size / 24.,
            color: c,
            ..Default::default()
        },
    );
}
fn config() -> Conf {
    Conf {
        window_title: "FALL CITY | Return Loop".into(),
        window_width: 960,
        window_height: 540,
        window_resizable: true,
        // 개발판에서 먼저 폰의 촘촘한 화면을 그대로 쓴다.
        high_dpi: cfg!(feature = "dev"),
        ..Default::default()
    }
}
fn tone(lift: bool) -> Vec<u8> {
    let n = 2205u32;
    let mut b = b"RIFF".to_vec();
    b.extend((36 + n * 2).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(22050u32.to_le_bytes());
    b.extend(44100u32.to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend((n * 2).to_le_bytes());
    for i in 0..n {
        let k = i as f32 / n as f32;
        let a = (1. - k).powi(3) * 0.28;
        let v = ((i as f32
            * if lift {
                0.09 + 0.11 * k
            } else {
                0.12 + 0.07 * (1. - k)
            })
        .sin()
            * a
            * 32767.) as i16;
        b.extend(v.to_le_bytes());
    }
    b
}
#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn fall_city_probe_crate_version() -> u32 {
    1
}
#[cfg(target_arch = "wasm32")]
fn publish_state(scenario: usize, world: &World, t: tuning::Tuning, panel: &interface::Panel) {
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
            scenario as u32,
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
#[macroquad::main(config)]
async fn main() {
    let size = (24. * screen_dpi_scale()).ceil() as u16;
    macroquad::text::get_default_font().populate_font_cache(&Font::ascii_character_list(), size);
    let mut input = Input::new();
    let mut latch = Latch::default();
    let mut scenario = 7usize;
    let mut world = World::new(scenario);
    #[cfg(feature = "dev")]
    let mut lab = lab::Lab::new();
    simulate_mouse_with_touch(false);
    let mut panel = interface::Panel::new();
    let mut saves = save::Saves::load(save::Device);
    panel.apply(saves.settings());
    // 첫 화면에서 연 탐험만 저장한다. 연습실과 개발용 키로 바꾼 장면은 저장을 건드리지 않는다.
    let mut real = false;
    let mut modern = true;
    let mut acc = 0.;
    let mut flash = 0.;

    let mut rotated = false;
    let mut look = 0_f32;
    let mut hook = hook::Play::new(&world.line).await;
    let hit = load_sound_from_bytes(&tone(false)).await.ok();
    let chime = load_sound_from_bytes(&tone(true)).await.ok();
    loop {
        let (mut a, mut ui) = input.poll();
        let steer = a.axis;
        let old = panel.page;
        panel.resume = saves.resume_room();
        panel.poll(&mut a, &mut ui);
        // 손가락이 끊기거나 화면을 벗어나면 갈고리를 쏘지 않고 거둔다.
        let cut = std::mem::take(&mut panel.cut);
        if cut {
            latch.cut_hook();
            a.hook &= a.hook_held;
        }
        let mut stored = saves.choose(panel.settings());
        // 탐험은 늘 장면 7이다.
        let opened = match ui.begin {
            Some(Begin::Resume) => saves.resume(),
            Some(Begin::Again) if !real => {
                ui.reset = true;
                None
            }
            Some(_) => {
                stored &= saves.restart();
                Some(World::new(7))
            }
            None => None,
        };
        if old != panel.page {
            latch = Latch::default();
            acc = 0.;
            world.pending = Default::default();
            world.line.focus.cancel();
        }
        if ui.motion && cfg!(feature = "dev") {
            modern = !modern;
        }
        let prev = scenario;
        if ui.train {
            scenario = 10;
            ui.reset = true;
        }
        #[cfg(feature = "dev")]
        {
            if ui.next {
                scenario = (scenario + 1) % SCENARIOS.len()
            }
            if ui.prev {
                scenario = (scenario + SCENARIOS.len() - 1) % SCENARIOS.len()
            }
            if let Some(s) = ui.scenario {
                scenario = s;
            }
            lab.apply(&ui);
            lab.tuning = lab.tuning.motion(modern);
        }
        if panel.page == Page::Title {
            scenario = 7;
        }
        if let Some(w) = opened {
            scenario = 7;
            world = w;
            // 메뉴에서부터 누르던 방향이다. 방에 내릴 때처럼 곁의 문은 뗄 때까지 받지 않는다.
            a.axis = steer;
            world.land(steer);
            panel.guide = Default::default();
            real = true;
            panel.practice = false;
            latch = Latch::default();
            acc = 0.;
        } else if ui.reset || scenario != prev {
            world = World::new(scenario);
            panel.guide = Default::default();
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
        } else {
            look += (world.player.look() - look) * (1. - (-10. * get_frame_time().min(0.1)).exp());
        }
        let paused = panel.page != Page::Play || portrait;
        if !paused {
            latch.push(a);
        }
        #[cfg(feature = "dev")]
        let t = lab.tuning;
        #[cfg(not(feature = "dev"))]
        let t = Tuning::default().motion(modern);
        world.extras = !panel.simple;
        if world.player.attack_age.is_none() {
            world.weapon = panel.weapon;
        }
        if !paused && !rotated {
            acc += world.heed(&a, get_frame_time().min(0.1), cut);
        }
        rotated = portrait;
        while acc >= 1. / 60. {
            let tick = world.ticks;
            world.step(latch.take(), t);
            if tick != world.ticks {
                hook.tick(&mut world, panel.quiet);
            } else {
                hook.still(&mut world);
            }
            panel.guide.observe(&world);
            acc -= 1. / 60.;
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
            publish_state(scenario, &world, t, &panel);
            if panel.page != Page::Title {
                hook.publish(&world.line, &panel);
            }
        }
        for e in world.events.drain(..) {
            if !panel.quiet && matches!(e, Event::Lift | Event::Unlock | Event::Parry) {
                if let Some(s) = &chime {
                    play_sound_once(s);
                }
            }
            if e == Event::Hit {
                flash = 0.09;
                if let Some(s) = hit.as_ref().filter(|_| !panel.quiet) {
                    play_sound_once(s);
                }
            }
            if e == Event::Hurt {
                flash = 0.12;
            }
        }
        flash = (flash - get_frame_time()).max(0.);
        if !paused && (world.cleared || (world.player.hp == 0 && !world.route.active())) {
            panel.open(Page::End);
        }
        clear_background(Color::from_rgba(6, 16, 29, 255));
        let width = panel.width;
        let vh = screen_height() * width / screen_width().max(1.);
        let view = Rect::new(0., (540. - vh) * 0.5, width, vh);
        let mut screen = Camera2D::from_display_rect(view);
        screen.zoom.y *= -1.;
        set_camera(&screen);
        panel.background(&world);
        if panel.page != Page::Title {
            let body = world.seen_body(alpha);
            let mut camera = Camera2D::from_display_rect(view);
            camera.zoom.y *= -1.;
            camera.target.x = 480.;
            if panel.touch {
                camera.target.y += 84.;
                // Reserve thumb space at the room exits without shrinking the player.
                camera.target.x += panel.thumb_shift(body.mid());
            }
            let offset = if world.route.active() && scenario != 8 {
                t.camera * ((432. - body.y) / 300.).clamp(0., 1.)
            } else {
                0.
            };
            camera.target.y += look * 52.;
            camera.target += hook.show.shake(alpha);
            camera.target.y = camera.target.y.min(body.y + vh * 0.5 - 90.);
            camera.target.y -= offset;
            set_camera(&camera);
            let left = camera.target.x - width * 0.5;
            draw_rectangle(left, 480., width, 260., Color::from_rgba(7, 17, 29, 255));
            art::viaduct(left, width);
            hook.show.street(&world.line, alpha);
            if world.route.active() {
                scene(&world, t, alpha);
            }
            for x in (0..960).step_by(40) {
                draw_line(
                    x as f32,
                    197.,
                    x as f32 + 40.,
                    197.,
                    4.,
                    Color::from_rgba(12, 28, 44, 220),
                );
                draw_circle(x as f32 + 20., 197., 3., GOLD);
            }
            for (i, e) in world.seen_enemies(alpha).iter().enumerate() {
                if e.hp == 0 {
                    // 쓰러지는 몸은 규칙이 지운 뒤에도 마저 쓰러진다.
                    if e.kind == Kind::Boss {
                        hook.show.city_foe(&world.line, i, alpha);
                    }
                    continue;
                }
                if let Some(r) = e.telegraph() {
                    rect(r, Color::new(1., 0.72, 0.25, 0.10));
                    border(r, ORANGE);
                }
                if let Some(r) = e.danger() {
                    rect(r, Color::new(1., 0.3, 0.3, 0.22));
                    border(r, RED);
                }
                let c = match e.kind {
                    Kind::Dummy => GRAY,
                    Kind::Patrol => Color::from_rgba(192, 105, 90, 255),
                    Kind::Leaper => VIOLET,
                    Kind::Flyer => GOLD,
                    Kind::Boss => Color::from_rgba(170, 91, 105, 255),
                };
                let b = e.body;
                if e.flung() {
                    for i in 1..=3 {
                        let a = i as f32;
                        draw_line(
                            b.mid(),
                            b.y + 9. * a,
                            b.mid() - e.vx * 3.,
                            b.y + 9. * a - e.vy * 3.,
                            2.,
                            GOLD,
                        );
                    }
                }
                if matches!(e.kind, Kind::Patrol | Kind::Leaper | Kind::Boss) {
                    hook.show.city_foe(&world.line, i, alpha);
                } else {
                    let x = b.mid();
                    let bot = b.bottom();
                    let glow = if e.phase == Phase::Tell { YELLOW } else { c };
                    draw_triangle(
                        vec2(x, bot - b.h),
                        vec2(b.x - 4., bot),
                        vec2(b.right() + 4., bot),
                        color_u8!(18, 16, 34, 255),
                    );
                    draw_poly(x, b.y + b.h * 0.34, 6, b.w * 0.55, 30., glow);
                    draw_circle(x, b.y + b.h * 0.34, b.w * 0.4, color_u8!(29, 21, 35, 255));
                    for d in [-1., 1.] {
                        draw_triangle(
                            vec2(x + d * b.w * 0.25, b.y + b.h * 0.32),
                            vec2(x + d * b.w * 0.53, b.y - 5.),
                            vec2(x + d * b.w * 0.49, b.y + b.h * 0.41),
                            glow,
                        );
                    }
                    draw_line(x - 7., b.y + b.h * 0.36, x + 7., b.y + b.h * 0.36, 4., RED);
                }
                if e.motion == combat::Motion::Held {
                    continue;
                }
                // 문지기는 몸이 커서 머리 위에 띄운다.
                let bar = if e.kind == Kind::Boss {
                    e.body.y - 104.
                } else {
                    e.body.y - 12.
                };
                draw_rectangle(e.body.x, bar, e.body.w, 4., DARKGRAY);
                draw_rectangle(
                    e.body.x,
                    bar,
                    e.body.w * e.hp as f32 / e.max_hp as f32,
                    4.,
                    SKYBLUE,
                );
            }
            for p in &world.projectiles {
                let body = Aabb {
                    x: p.body.x - p.vx * (1. - alpha),
                    ..p.body
                };
                rect(body, if p.reflected { SKYBLUE } else { ORANGE });
                border(body, YELLOW);
            }
            if let Some(old) = world.echo.seen_anchor(alpha) {
                if (old.body.x - body.x).abs() > 8. || (old.body.y - body.y).abs() > 10. {
                    hook.show.ghost(old, false);
                }
            }
            if let Some(ghost) = world.echo.seen_ghost(alpha) {
                hook.show.ghost(ghost, true);
            }
            if world.fight.timer > 30 {
                let f = &world.fight;
                let col = if matches!(f.last, combat::Move::Parry | combat::Move::Reflect) {
                    SKYBLUE
                } else {
                    GOLD
                };
                draw_circle_lines(f.x, f.y, 20. + (43 - f.timer) as f32 * 2., 3., col);
            }
            #[cfg(feature = "dev")]
            let p = &world.player;
            let size = vec2(width, vh);
            hook.show
                .actor(&world.line, alpha, (camera.target - size * 0.5, size));
            camera.target.y += offset;
            set_camera(&camera);
            if flash > 0. {
                draw_rectangle(0., 0., 960., 540., Color::new(1., 1., 1., flash * 0.8));
            }
            #[cfg(feature = "dev")]
            {
                if lab.enabled && scenario < 7 {
                    if scenario == 6 {
                        let r = &world.route;
                        text(
                            &format!(
                            "Impact {:.1}   Launch {:.1}   Rise {:.0}px   Floor {}   Camera {:.0}",
                            r.impact, r.speed, r.apex, p.grounded, offset
                        ),
                            16.,
                            152.,
                            17.,
                            WHITE,
                        );
                        camera.target.y -= offset;
                        set_camera(&camera);
                        border(p.body, GOLD);
                        if let Some(s) = r.ledge() {
                            border(s, GOLD);
                        }
                        camera.target.y += offset;
                        set_camera(&camera);
                    }

                    draw_rectangle(684., 88., 266., 228., Color::from_rgba(12, 18, 26, 220));
                    text(
                        &format!("Preset {}   Precision tuning", lab.preset),
                        695.,
                        110.,
                        18.,
                        WHITE,
                    );
                    for (i, (name, v)) in lab.rows().iter().enumerate() {
                        let y = 131. + i as f32 * 17.;
                        text(
                            &format!("{} {name}: {v}", if i == lab.row { ">" } else { " " }),
                            695.,
                            y,
                            17.,
                            if i == lab.row { YELLOW } else { LIGHTGRAY },
                        );
                    }
                    text(
                        "1-6 combat   7 lift   8 loop    Q/E or LB/RB cycle    Tab/Y A/B",
                        12.,
                        101.,
                        17.,
                        LIGHTGRAY,
                    );
                    text(
                        "F/Select: row  [] or R3+pad: tune  O: export",
                        12.,
                        122.,
                        17.,
                        LIGHTGRAY,
                    );
                }
            }
        }
        set_camera(&screen);
        panel.draw(&world, modern);
        set_default_camera();
        next_frame().await;
    }
}
fn scene(w: &World, t: tuning::Tuning, alpha: f32) {
    use route::Room::*;
    let r = &w.route;
    art::district(w);
    let color = match r.room {
        A => SKYBLUE,
        B => ORANGE,
        C => GOLD,
        D => VIOLET,
        E => PINK,
        F => GOLD,
        _ => LIME,
    };
    for (x, label) in [
        (
            12.,
            match r.room {
                A if r.shortcut => "D",
                A => "LOCKED",
                B => "A",
                C => "B",
                D => "F",
                F => "C",
                E => "BEACON",
                _ => "",
            },
        ),
        (
            882.,
            match r.room {
                A => "B",
                B => "C",
                C => "F",
                F => "D",
                E => "EXIT",
                _ => "",
            },
        ),
    ] {
        if label.is_empty() {
            continue;
        }
        draw_rectangle(x, 382., 65., 98., Color::from_rgba(8, 15, 24, 255));
        draw_circle(x + 32.5, 382., 32.5, color_u8!(8, 15, 24, 255));
        draw_circle_lines(x + 32.5, 382., 32., 3., color);
        for d in [0., 65.] {
            draw_line(x + d, 382., x + d, 480., 3., color)
        }
        // Keep wayfinding above the mobile controls, even with large buttons.
        let cx = x + 32.5;
        draw_line(cx, 218., cx, 350., 2., color_u8!(35, 46, 58, 255));
        draw_poly(cx, 195., 4, 24., 0., color);
        draw_poly(cx, 195., 4, 21., 0., color_u8!(8, 15, 24, 255));
        if label == "LOCKED" {
            draw_circle_lines(cx, 192., 5., 3., color);
            draw_rectangle(cx - 7., 193., 14., 9., color);
        } else if label == "BEACON" {
            draw_poly(cx, 195., 4, 9., 0., if r.reward { GOLD } else { PINK });
        } else {
            let d = if x > 400. { 1. } else { -1. };
            for k in [-1., 1.] {
                draw_line(cx + 5. * d, 195., cx - 4. * d, 195. + k * 9., 3., color);
            }
        }
        if label == "LOCKED" {
            for i in 0..4 {
                draw_line(
                    x + 10. + 14. * i as f32,
                    383.,
                    x + 10. + 14. * i as f32,
                    480.,
                    3.,
                    GRAY,
                );
            }
        }
    }
    if let Some(s) = r.ledge() {
        rect(s, color_u8!(18, 34, 52, 255));
        for j in 0..(s.w / 32.) as i32 {
            let x = s.x + j as f32 * 32.;
            draw_triangle(
                vec2(x, s.y + 10.),
                vec2(x + 32., s.y + 10.),
                vec2(x + 16., s.y + 22.),
                color_u8!(18, 34, 52, 255),
            );
            draw_rectangle(x + 1., s.y + 2., 30., 5., color_u8!(58, 91, 99, 255));
            draw_poly(x + 16., s.y + 10., 4, 3., 0., GOLD);
        }
        draw_line(s.x, s.y, s.right(), s.y, 3., color);
        for x in [s.x + 6., s.right() - 6.] {
            draw_line(x, -5., x, s.y, 3., color_u8!(17, 30, 41, 255));
            for n in 0..20 {
                let y = s.y - n as f32 * 16.;
                draw_circle_lines(x, y, 4., 1.5, color_u8!(169, 148, 104, 255));
            }
            draw_circle(x, s.y + 6., 6., GOLD);
        }
        if matches!(r.room, D) || r.room == A && r.shortcut {
            text("<", s.x + 15., s.y - 14., 32., GOLD);
        }
    }
    if r.room == Drill {
        for x in [145., 815.] {
            draw_line(x, 420., x, 480., 3., SKYBLUE);
            draw_triangle(vec2(x, 420.), vec2(x + 24., 429.), vec2(x, 438.), GOLD);
        }
        for i in 0..19 {
            let x = 30. + 50. * i as f32;
            draw_line(x, 473., x, 480., 2., GRAY);
        }
        text("HOLD TO CLEAR", 390., 310., 22., WHITE);
        text("M / LT   SWITCH OLD + NEW", 329., 181., 22., GOLD);
    }
    if r.pad() {
        let c = if r.ability { GOLD } else { GRAY };
        for i in 0..12 {
            let x = 300. + i as f32 * 15.;
            draw_line(x, 485., x + 9., 477., 5., c);
        }
        if r.ability {
            for j in 0..3 {
                for d in [-1., 1.] {
                    let y = 442. + 10. * j as f32;
                    draw_line(390., y, 390. + 12. * d, y + 8., 3., GOLD);
                }
            }
        }
        if w.player.rising {
            let p = w.player.body;
            for x in [p.x + 4., p.right() - 4.] {
                draw_line(x, p.bottom(), x, p.bottom() + 26., 2., GOLD);
            }
        }
    }
    if r.room == C && !r.ability {
        draw_poly(226., 438., 4, 21., 0., GOLD);
        draw_circle_lines(226., 438., 30., 2., GOLD);
    }
    if r.room == F {
        art::belfry(r, w.ticks as f32 - 1. + alpha, t);
    }
    if r.room == E {
        draw_circle(
            55.,
            420.,
            if r.reward { 24. } else { 9. },
            if r.reward { GOLD } else { PINK },
        );
        if r.reward {
            draw_circle_lines(55., 420., 35., 3., GOLD);
        }
    }
}

#[cfg(test)]
mod motion_tests;
