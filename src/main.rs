mod city;
mod collision;
mod echo;
mod enemy;
mod input;
#[cfg(feature = "dev")]
mod lab;
mod player;
mod route;
mod tuning;
mod world;
use collision::Aabb;
use enemy::{Kind, Phase};
use input::{Input, Latch};
use macroquad::audio::{load_sound_from_bytes, play_sound_once};
use macroquad::prelude::*;
#[cfg(not(feature = "dev"))]
use tuning::Tuning;
use world::{Event, World, SCENARIOS, TERRAIN};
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
fn publish_state(scenario: usize, world: &World, t: tuning::Tuning, paused: bool) {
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
            u32::from(t.windup),
            world.enemies.first().map_or(0, |e| e.phase as u32),
            world.route.room as u32,
            u32::from(world.route.ability)
                + 2 * u32::from(world.route.shortcut)
                + 4 * u32::from(world.route.reward)
                + 8 * u32::from(world.cleared),
            world.route.lifts,
            world.route.deaths,
            u32::from(t.modern),
            world.player.vx,
            world.player.vy,
            u32::from(world.player.grounded),
            world.echo.uses,
            world.echo.ready() as u32,
            paused as u32,
            cfg!(feature = "dev") as u32,
        );
    }
}
#[macroquad::main(config)]
async fn main() {
    macroquad::text::get_default_font().populate_font_cache(&Font::ascii_character_list(), 24);
    let mut input = Input::new();
    let mut latch = Latch::default();
    #[cfg(feature = "dev")]
    let mut scenario = 8usize;
    #[cfg(not(feature = "dev"))]
    let scenario = 7usize;
    let mut world = World::new(scenario);
    #[cfg(feature = "dev")]
    let mut lab = lab::Lab::new();
    let mut paused = false;
    let mut modern = true;
    let mut acc = 0.;
    let mut flash = 0.;
    let hit = load_sound_from_bytes(&tone(false)).await.ok();
    let chime = load_sound_from_bytes(&tone(true)).await.ok();
    let rt = render_target(960, 540);
    rt.texture.set_filter(FilterMode::Linear);
    loop {
        let (a, ui) = input.poll();
        if ui.map {
            paused = !paused;
            latch = Latch::default();
            acc = 0.;
        }
        if ui.motion && cfg!(feature = "dev") {
            modern = !modern;
        }
        let prev = scenario;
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
        if ui.reset || scenario != prev {
            world = World::new(scenario);
            paused = false;
            latch = Latch::default();
            acc = 0.;
        }
        if !paused {
            latch.push(a);
        }
        #[cfg(feature = "dev")]
        let t = lab.tuning;
        #[cfg(not(feature = "dev"))]
        let t = Tuning::default().motion(modern);
        if !paused {
            acc += get_frame_time().min(0.1);
        }
        while acc >= 1. / 60. {
            world.step(latch.take(), t);
            acc -= 1. / 60.;
        }
        #[cfg(target_arch = "wasm32")]
        publish_state(scenario, &world, t, paused);
        for e in world.events.drain(..) {
            if matches!(e, Event::Lift | Event::Unlock) {
                if let Some(s) = &chime {
                    play_sound_once(s);
                }
            }
            if e == Event::Hit {
                flash = 0.09;
                if let Some(s) = &hit {
                    play_sound_once(s);
                }
            }
            if e == Event::Hurt {
                flash = 0.12;
            }
        }
        flash = (flash - get_frame_time()).max(0.);
        let mut camera = Camera2D::from_display_rect(Rect::new(0., 0., 960., 540.));
        let offset = if world.route.active() && scenario != 8 {
            t.camera * ((432. - world.player.body.y) / 300.).clamp(0., 1.)
        } else {
            0.
        };
        camera.target.y -= offset;
        camera.render_target = Some(rt.clone());
        set_camera(&camera);
        clear_background(Color::from_rgba(17, 23, 33, 255));
        city::skyline(world.route.room as u8);
        for r in TERRAIN {
            rect(r, Color::from_rgba(51, 61, 70, 255));
        }
        draw_line(0., 480., 960., 480., 3., SKYBLUE);
        if world.route.active() {
            scene(&world);
        }
        for e in &world.enemies {
            if e.hp == 0 {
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
            rect(e.body, c);
            border(
                e.body,
                if e.phase == Phase::Tell {
                    YELLOW
                } else {
                    LIGHTGRAY
                },
            );
            draw_circle(e.body.mid() + e.face * 10., e.body.y + 13., 4., BLACK);
            draw_rectangle(e.body.x, e.body.y - 12., e.body.w, 4., DARKGRAY);
            draw_rectangle(
                e.body.x,
                e.body.y - 12.,
                e.body.w * e.hp as f32 / e.max_hp as f32,
                4.,
                SKYBLUE,
            );
            text(
                &format!("{:?}", e.phase),
                e.body.x - 6.,
                e.body.y - 18.,
                16.,
                LIGHTGRAY,
            );
        }
        for p in &world.projectiles {
            rect(p.body, ORANGE);
            border(p.body, YELLOW);
        }
        if let Some(old) = world.echo.anchor() {
            border(old.body, VIOLET);
        }
        if let Some(ghost) = world.echo.ghost {
            rect(ghost.body, Color::new(0.7, 0.44, 1., 0.6));
            if let Some(h) = ghost.hit {
                border(h, VIOLET);
            }
        }
        let p = &world.player;
        let c = if p.hurt > 0 && p.hurt % 8 < 4 {
            PINK
        } else if p.dash_invul > 0 {
            SKYBLUE
        } else {
            Color::from_rgba(87, 202, 196, 255)
        };
        rect(p.body, c);
        draw_rectangle(
            p.body.x + 3.,
            p.body.y + 6.,
            p.body.w - 6.,
            12.,
            Color::from_rgba(13, 26, 44, 255),
        );
        draw_line(
            p.body.mid(),
            p.body.y + 20.,
            p.body.mid() - p.face * 26.,
            p.body.y + 25. + (world.ticks as f32 * 0.12).sin() * 3.,
            5.,
            GOLD,
        );
        border(p.body, WHITE);
        draw_circle(p.body.mid() + p.face * 7., p.body.y + 12., 3., WHITE);
        if let Some(r) = p.strike(t) {
            rect(r, Color::new(0.65, 0.96, 0.9, 0.48));
            border(r, WHITE);
        } else if let Some(age) = p.attack_age {
            if age < t.windup {
                draw_line(
                    p.body.mid(),
                    p.body.y + 13.,
                    p.body.mid() - p.face * 20.,
                    p.body.y + 28.,
                    4.,
                    SKYBLUE,
                );
            }
        }
        camera.target.y += offset;
        set_camera(&camera);
        if flash > 0. {
            draw_rectangle(0., 0., 960., 540., Color::new(1., 1., 1., flash * 0.8));
        }
        draw_rectangle(0., 0., 960., 82., Color::from_rgba(10, 15, 23, 230));
        text(
            if scenario >= 7 {
                "FALL CITY   /   0.1.0"
            } else if cfg!(feature = "dev") {
                "FALL CITY / COMBAT LAB"
            } else {
                "FALL CITY / COMBAT POC"
            },
            20.,
            26.,
            24.,
            WHITE,
        );
        if world.route.active() {
            let r = &world.route;
            text(r.title(), 20., 53., 20., SKYBLUE);
            text(r.hint(), 311., 30., 17., WHITE);
            if scenario == 8 {
                text(
                    &format!(
                        "VX {:+.1}   VY {:+.1}   {}",
                        p.vx,
                        p.vy,
                        if p.grounded { "GROUND" } else { "AIR" }
                    ),
                    311.,
                    58.,
                    18.,
                    GOLD,
                );
            } else {
                text(
                    &format!(
                        "PADS {}    LINK {}    BOSS {}    FALLS {}",
                        if r.ability { "ON" } else { "-" },
                        if r.shortcut { "ON" } else { "-" },
                        if r.boss { "OK" } else { "-" },
                        r.deaths
                    ),
                    311.,
                    58.,
                    16.,
                    GOLD,
                );
            }
            if r.notice > 0 {
                let cue = match r.room {
                    route::Room::A => "LINK OPEN   /   A",
                    route::Room::C => "PADS ONLINE",
                    _ => "CHECKPOINT",
                };
                text(cue, 375., 145., 20., GOLD);
            }
        } else {
            text(SCENARIOS[scenario], 20., 52., 21., SKYBLUE);
        }
        for i in 0..6 {
            draw_rectangle(
                725. + i as f32 * 34.,
                20.,
                24.,
                24.,
                if i < p.hp {
                    Color::from_rgba(236, 121, 115, 255)
                } else {
                    DARKGRAY
                },
            );
        }
        text(
            &format!(
                "DASH {:02}   ECHO {}",
                p.cooldown,
                if world.echo.ready() { "OK" } else { "..." }
            ),
            721.,
            64.,
            18.,
            LIGHTGRAY,
        );
        text(
            "A/D move   Space jump   J strike   K dodge   L echo   P map",
            18.,
            511.,
            19.,
            WHITE,
        );
        text(
            "Stick   A jump   X strike   B dodge   RT echo   L3 map   Start restart",
            18.,
            532.,
            17.,
            LIGHTGRAY,
        );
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
                    "F/Select: row  Up/Down: tune  P: export",
                    12.,
                    122.,
                    17.,
                    LIGHTGRAY,
                );
            }
        }
        #[cfg(feature = "dev")]
        if scenario >= 7 {
            text(
                "1-6 Combat    7 Lift    8 Loop    9 Footwork    Q/E or LB/RB",
                20.,
                104.,
                16.,
                LIGHTGRAY,
            );
        }
        if cfg!(feature = "dev") {
            text(
                if modern {
                    "v0.1.0 NEW   M / LT"
                } else {
                    "v0.1.0 OLD   M / LT"
                },
                700.,
                518.,
                20.,
                if modern { GOLD } else { WHITE },
            );
        }
        draw_rectangle(727., 70., 192. * world.echo.charge(), 4., VIOLET);
        if p.hp == 0 || world.cleared {
            draw_rectangle(270., 191., 420., 114., Color::from_rgba(8, 12, 18, 230));
            let msg = if p.hp == 0 {
                "DOWN - try another response"
            } else {
                if scenario == 7 {
                    "EXIT   /   LOOP COMPLETE"
                } else {
                    "CLEAR - try another arena"
                }
            };
            text(msg, 296., 238., 27., WHITE);
            if scenario == 7 {
                let r = &world.route;
                text(
                    &format!(
                        "Lift {}s   Return +{}s   Beacon {}",
                        r.unlock_tick / 60,
                        r.return_tick.saturating_sub(r.unlock_tick) / 60,
                        if r.reward {
                            format!("{}s", r.beacon_tick / 60)
                        } else {
                            "skipped".into()
                        }
                    ),
                    295.,
                    300.,
                    18.,
                    GOLD,
                );
            }
            text("R / Start: retry", 380., 273., 21., SKYBLUE);
        }
        if paused {
            city::map(&world);
        }
        set_default_camera();
        clear_background(BLACK);
        let k = (screen_width() / 960.).min(screen_height() / 540.);
        let w = 960. * k;
        let h = 540. * k;
        draw_texture_ex(
            &rt.texture,
            (screen_width() - w) / 2.,
            (screen_height() - h) / 2.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                flip_y: true,
                ..Default::default()
            },
        );
        next_frame().await;
    }
}
fn scene(w: &World) {
    use route::Room::*;
    let r = &w.route;
    let color = match r.room {
        A => SKYBLUE,
        B => ORANGE,
        C => GOLD,
        D => VIOLET,
        E => PINK,
        _ => LIME,
    };
    // District silhouettes stay behind the collision layer.
    let faded = Color::new(color.r, color.g, color.b, 0.22);
    let ink = Color::from_rgba(17, 23, 33, 255);
    match r.room {
        A | E => {
            let x = 720.;
            let y = 205.;
            draw_circle(x, y, 61., faded);
            draw_circle(x, y, 54., ink);
            draw_circle_lines(x, y, 49., 2., faded);
            for j in 0..12 {
                let a = j as f32 * std::f32::consts::PI / 6.;
                draw_line(
                    x + 39. * a.cos(),
                    y + 39. * a.sin(),
                    x + 48. * a.cos(),
                    y + 48. * a.sin(),
                    3.,
                    faded,
                );
            }
            draw_line(x - 20., y - 27., x, y, 3., color);
            draw_line(x, y, x + 27., y, 2., color);
            if r.room == E {
                for j in 0..7 {
                    draw_line(
                        0.,
                        180. + j as f32 * 8.,
                        960.,
                        126. + j as f32 * 8.,
                        1.,
                        faded,
                    );
                }
            }
        }
        B => {
            for i in 0..5 {
                let x = 96. + 192. * i as f32;
                draw_circle_lines(x, 242., 90., 8., faded);
                draw_rectangle(x - 92., 242., 184., 180., ink);
                draw_line(x - 90., 242., x - 90., 480., 7., faded);
            }
        }
        C => {
            for i in 0..5 {
                let x = 125. + 174. * i as f32;
                let y = 163. + (i % 2) as f32 * 40.;
                draw_line(x, 82., x, y, 2., faded);
                draw_poly(x, y, 4, 14., 0., faded);
                draw_poly(x, y, 4, 6., 0., GOLD);
            }
        }
        D => {
            for x in [85., 600., 845.] {
                draw_line(x, 82., x, 480., 5., faded);
                for i in 0..12 {
                    draw_rectangle_lines(x - 10., 93. + 32. * i as f32, 20., 26., 3., faded);
                }
            }
        }
        _ => {}
    }
    for i in 0..16 {
        let x = i as f32 * 64.;
        let y = 180. + ((i * 73 + r.room as i32 * 21) % 174) as f32;
        draw_rectangle(x, y, 56., 480. - y, Color::from_rgba(18, 25, 36, 255));
        for j in 0..4 {
            draw_rectangle(
                x + 12.,
                y + 10. + j as f32 * 24.,
                4.,
                9.,
                Color::new(color.r, color.g, color.b, 0.26),
            );
        }
    }
    for (x, label) in [
        (
            12.,
            match r.room {
                A if r.shortcut => "D",
                A => "LOCKED",
                B => "A",
                C => "B",
                D => "C",
                E => "BEACON",
                _ => "",
            },
        ),
        (
            882.,
            match r.room {
                A => "B",
                B => "C",
                C => "D",
                E => "EXIT",
                _ => "",
            },
        ),
    ] {
        if label.is_empty() {
            continue;
        }
        draw_rectangle(x, 382., 65., 98., Color::from_rgba(8, 15, 24, 255));
        draw_rectangle_lines(x, 382., 65., 98., 3., color);
        text(label, x + 4., 373., 17., color);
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
        rect(s, Color::from_rgba(58, 73, 89, 255));
        draw_line(s.x, s.y, s.right(), s.y, 3., color);
        for x in [s.x + 6., s.right() - 6.] {
            draw_line(x, 82., x, s.y, 2., DARKGRAY);
        }
        text(
            match r.room {
                A if r.shortcut => "E   LOOKOUT / WALK LEFT",
                A => "E   SEALED / D",
                D => "A   LINK / WALK LEFT",
                C => "PRACTICE",
                Drill => "90 PX",
                _ => "190 PX",
            },
            s.x + 4.,
            s.y - 12.,
            18.,
            color,
        );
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
        text(
            if r.ability { "AUTO PAD" } else { "PAD OFF" },
            320.,
            463.,
            18.,
            c,
        );
        if w.player.rising {
            let p = w.player.body;
            for x in [p.x + 4., p.right() - 4.] {
                draw_line(x, p.bottom(), x, p.bottom() + 26., 2., GOLD);
            }
        }
    }
    if r.room == C && !r.ability {
        draw_poly(226., 438., 4, 21., 0., GOLD);
        text("POWER", 208., 402., 18., WHITE);
    }
    if r.room == E {
        draw_circle(
            55.,
            420.,
            if r.reward { 24. } else { 9. },
            if r.reward { GOLD } else { PINK },
        );
        if r.reward {
            text("VIEW FOUND", 120., 400., 21., GOLD);
        }
    }
}

#[cfg(test)]
mod motion_tests;
