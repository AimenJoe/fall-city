//! 월드를 읽어 한 프레임을 그린다. 여기서는 규칙의 값을 바꾸지 않는다.
mod east;
mod express;
mod iron;
pub(crate) mod threshold;
mod transfer;
mod window;
use crate::{
    art,
    collision::Aabb,
    combat, cue,
    enemy::{Enemy, Kind},
    hook::Show,
    interface::{Lead, Page, Panel},
    painted,
    route::{Room, PAD, TO_CITY, TO_HALL},
    tuning::Tuning,
    world::World,
};
#[cfg(feature = "dev")]
use crate::{lab::Lab, scene::Scene};
use macroquad::prelude::*;
pub(crate) use threshold::{
    compare_pair, laundry_window, prop as station_portrait, report_sketch, stamp,
};

pub struct Frame<'a> {
    pub world: &'a World,
    pub tuning: Tuning,
    pub panel: &'a Panel,
    pub show: &'a Show,
    /// 위아래로 살피는 정도.
    pub look: f32,
    /// 지난 틱과 이번 틱 사이에서 지금 그릴 때.
    pub alpha: f32,
    pub flash: f32,
    #[cfg(feature = "dev")]
    pub lab: Option<(&'a Lab, Scene)>,
}
pub fn frame(f: Frame) {
    let (world, panel, show) = (f.world, f.panel, f.show);
    let (t, look, flash, alpha) = (f.tuning, f.look, f.flash, f.alpha);
    clear_background(Color::from_rgba(6, 16, 29, 255));
    let width = panel.width;
    let vh = screen_height() * width / screen_width().max(1.);
    let view = Rect::new(0., (540. - vh) * 0.5, width, vh);
    let mut screen = Camera2D::from_display_rect(view);
    screen.zoom.y *= -1.;
    set_camera(&screen);
    let (mut mark, mut way) = (None, None);
    let mut street = None;
    let town = !panel.at_title() && world.route.room.open();
    if town {
        let seen = city(&f, vec2(width, vh));
        street = Some(seen);
        mark = under_thumb(&f, seen).then_some(seen);
        way = lead(&f, seen);
    } else {
        panel.background(world, show, alpha, vh);
    }
    if !panel.at_title() && !town {
        let body = world.seen_body(alpha);
        let mut camera = Camera2D::from_display_rect(view);
        camera.zoom.y *= -1.;
        camera.target.x = 480.;
        if panel.touch {
            camera.target.y += 84.;
            // Reserve thumb space at the room exits without shrinking the player.
            camera.target.x += panel.thumb_shift(body.mid());
        }
        let offset = if world.route.active() && world.route.room != Room::Drill {
            t.camera * ((432. - body.y) / 300.).clamp(0., 1.)
        } else {
            0.
        };
        camera.target.y += look * 52.;
        camera.target += show.shake(alpha);
        camera.target.y = camera.target.y.min(body.y + vh * 0.5 - 90.);
        camera.target.y -= offset + panel.arrival();
        set_camera(&camera);
        let left = camera.target.x - width * 0.5;
        draw_rectangle(left, 480., width, 260., Color::from_rgba(7, 17, 29, 255));
        art::viaduct(left, width);
        show.street(&world.line, alpha);
        if world.route.active() {
            place(world, t, alpha);
            threshold::market(&f);
        }
        show.cable(&world.line, alpha);
        let size = vec2(width, vh);
        let seen = (camera.target - size * 0.5, size);
        people(&f, seen);
        mark = under_thumb(&f, seen).then_some(seen);
        camera.target.y += offset;
        set_camera(&camera);
        if flash > 0. {
            draw_rectangle(0., 0., 960., 540., Color::new(1., 1., 1., flash * 0.8));
        }
        #[cfg(feature = "dev")]
        if let Some((lab, scene)) = f.lab {
            overlay(world, lab, scene, &mut camera, offset);
        }
    }
    set_camera(&screen);
    let aimed = mark.map(|seen| on_panel(&f, seen, world.line.aim().at));
    let paper = street
        .filter(|_| panel.touch && world.route.continuous && world.route.side_paths())
        .map(|seen| on_panel(&f, seen, crate::station::MAP_STALL + vec2(26., -62.)));
    let mut sheet = panel.sheet(world, aimed, way, paper);
    if let Some(seen) = street.filter(|_| world.route.continuous && panel.page == Page::Play) {
        panel.street_words(&mut sheet, |x, y| on_panel(&f, seen, vec2(x, y)));
    }
    panel.draw(world, &sheet);
    if let Some(seen) = mark {
        look_at(seen);
        show.sight(&world.line, alpha, seen);
        warnings(world, show, alpha);
        set_camera(&screen);
    }
    // 글이 맨 나중이다. 이 뒤에는 아무것도 그리지 않는다.
    panel.tell(&sheet);
}
const INK: Color = Color::new(0.03, 0.04, 0.09, 0.85);
const LIT: Color = Color::new(1., 0.93, 0.72, 1.);
/// 그림만의 기억과 시각.
fn beat(
    world: &World,
    show: &Show,
    i: usize,
    e: &Enemy,
    alpha: f32,
) -> (painted::flyer::Wing, f32) {
    // 첫 틱이 가기 전의 한 장에는 아직 기억이 없다.
    let wing = show.wings.get(i).copied();
    let wing = wing.unwrap_or_else(|| painted::flyer::Wing::new(e));
    // 여럿이 함께 젓지 않게 어긋나게 준다.
    (wing, world.ticks as f32 + alpha + i as f32 * 11.)
}
fn flyer(world: &World, show: &Show, i: usize, e: &Enemy, alpha: f32) {
    let (wing, time) = beat(world, show, i, e, alpha);
    painted::flyer::draw(e, wing, GOLD, time, world.seen_body(alpha).mid());
}
/// 조준점보다 위에 그리는 예고.
fn warnings(world: &World, show: &Show, alpha: f32) {
    for (i, e) in world.seen_enemies(alpha).iter().enumerate() {
        if e.kind == Kind::Flyer {
            let (wing, time) = beat(world, show, i, e, alpha);
            painted::flyer::warn(e, wing, time, world.seen_body(alpha).mid());
        }
    }
}
/// 탄이 지날 길. 줄은 탄과 렌즈의 한가운데를 지난다.
fn aim_line(r: Aabb, near: f32) {
    let c = Color::new(1., 0.8, 0.4, 0.1 + 0.16 * near);
    draw_rectangle(r.x, r.y, r.w, r.h, c);
    let y = r.y + r.h * 0.5;
    draw_rectangle(r.x, y - 3.5, r.w, 7., INK);
    draw_rectangle(r.x, y - 1.5, r.w, 3., LIT);
}
/// 도시에서는 탄이 벽에서 멈춘다. 예고도 거기까지만 긋는다.
fn clip(world: &World, e: &Enemy, r: Aabb) -> Aabb {
    let ground = world.route.ground(&world.line.map);
    let from = e.body.mid();
    let bit = |n: f32| Aabb::new(from + e.face * n - 2., r.y, 4., r.h);
    let mut far = 0.;
    while far < r.w && ground.clear(&bit(far)) {
        far += 4.;
    }
    let x = if e.face > 0. { from } else { from - far };
    Aabb::new(x, r.y, far, r.h)
}
/// 곧 맞을 자리. 바닥에 밝은 받침을 깔고 그 위를 옅게 채운다. 색을 빼고 봐도 갈리게 어두운 테를 두른다.
/// 뛰어넘을 높이가 읽히게 네 모서리를 깎아 두른다. 위를 다 이으면 디딜 바닥처럼 보이고,
/// 꺾쇠로 짚으면 겨눈 자리와 섞인다.
fn omen(r: Aabb, near: f32) {
    let c = Color::new(1., 0.8, 0.4, 0.1 + 0.16 * near);
    draw_rectangle(r.x, r.y, r.w, r.h, c);
    let (tick, foot) = (r.h.min(12.), r.y + r.h);
    // 납작한 자리는 받침만으로 높이가 다 보인다.
    let cut = if r.h > 40. { 10. } else { 0. };
    for (out, c) in [(2., INK), (0., LIT)] {
        let wide = 3. + out * 2.;
        let base = r.w + (out - cut) * 2.;
        draw_rectangle(r.x + cut - out, foot - 3. - out, base, wide, c);
        for (x, side) in [(r.x + 1.5, 1.), (r.right() - 1.5, -1.)] {
            if cut == 0. {
                draw_rectangle(x - wide * 0.5, foot - tick - out, wide, tick + out * 2., c);
                continue;
            }
            for (y, down) in [(r.y + 1.5, 1.), (foot - 1.5, -1.)] {
                let bend = [(0., 24. + out), (0., cut), (cut, 0.), (24. + out, 0.)];
                let bend = bend.map(|(a, b)| vec2(x + a * side, y + b * down));
                for (i, a) in bend.into_iter().enumerate().take(3) {
                    let b = bend[i + 1];
                    draw_line(a.x, a.y, b.x, b.y, wide, c);
                    if i > 0 {
                        draw_circle(a.x, a.y, wide * 0.5, c);
                    }
                }
            }
        }
    }
}
/// 지금 맞는 자리.
fn strike(r: Aabb) {
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1., 0.62, 0.52, 0.34));
    for (out, wide, c) in [(2., 9., INK), (0., 5., LIT)] {
        let (w, h) = (r.w + out * 2., r.h + out * 2.);
        draw_rectangle_lines(r.x - out, r.y - out, w, h, wide * 2., c);
    }
}
/// 세계의 `at`부터 `size`만큼을 화면에 채운다.
fn look_at((at, size): (Vec2, Vec2)) {
    let mut camera = Camera2D::from_display_rect(Rect::new(at.x, at.y, size.x, size.y));
    camera.zoom.y *= -1.;
    set_camera(&camera);
}
/// 겨눈 자리가 터치 버튼 밑에 드는가. 그러면 버튼을 그린 뒤 그 위에 다시 그린다.
fn under_thumb(f: &Frame, seen: (Vec2, Vec2)) -> bool {
    let s = &f.world.line;
    let shown = f.world.echo.rewind().is_none() && s.sighted();
    shown && f.panel.covers(on_panel(f, seen, s.aim().at))
}
/// 세계의 `p`가 메뉴와 버튼을 그리는 화면(너비 `width`, 높이 540)의 어디인가. 태블릿은 위아래가 더 보인다.
fn on_panel(f: &Frame, (left, size): (Vec2, Vec2), p: Vec2) -> Vec2 {
    let k = size.x / f.panel.width;
    (p - left) / k - vec2(0., (size.y / k - 540.) * 0.5)
}
fn home_camera(floor: f32, height: f32, hero: f32, top: f32) -> f32 {
    // 착지 직전 렌즈가 창구의 기준선에 가까워지면 96 단위에 걸쳐 감속한다.
    let cap = floor - height * 0.61;
    let overlap = (1. - (cap - top).abs() / 96.).max(0.);
    (cap.min(top) - 24. * overlap * overlap).min(hero - height * 0.18)
}
/// 거리 밑에서는 이미 보간된 렌즈 중심을 따라 하한을 내린다.
/// 점프 중 몸의 높이를 다시 추적하지 않고 거리 경계 40단위에서 완만하게 잇는다.
fn street_limit(street: f32, lens_center: f32) -> f32 {
    let depth = (lens_center - street + 24.).max(0.);
    let lead = depth.min(40.);
    street + depth - lead + lead * lead / 80.
}
/// 이어진 도시. 카메라가 지도 안에서 주인공을 따라간다.
/// 보이는 자리를 돌려준다.
fn city(f: &Frame, screen: Vec2) -> (Vec2, Vec2) {
    let (world, show) = (f.world, f.show);
    let (mut left, size) = show.view(&world.line, screen, f.alpha);
    // 첫 거리에서는 발밑 빈 공간보다 지붕과 착지할 바닥을 보인다.
    // 갈고리를 얻으면 도시의 틀로 천천히 옮긴다.
    let settled = crate::station::settled(&world.route, f.alpha);
    let body = world.seen_body(f.alpha);
    let street = world.line.map.start.y;
    let floor = if world.route.side_paths() {
        street_limit(street, left.y + size.y * 0.5)
    } else {
        street
    };
    let home = home_camera(floor, size.y, body.y, left.y);
    left.y = home + (left.y - home) * settled;
    let x = body.mid();
    left.x += 290. * (1. - settled) * crate::station::lookout(&world.route, x);
    left.y += f.look * 52.;
    look_at((Vec2::ZERO, size));
    show.far(&world.line, &f.panel.sky, (left, size), || {
        if world.route.continuous {
            window::layer(left, size, false);
        }
    });
    if world.route.continuous {
        window::layer(left, size, true);
        express::draw(world, left, size, f.alpha);
        window::glass(Rect::new(left.x, left.y, size.x, size.y));
    }
    look_at((left, size));
    if world.route.continuous {
        transfer::draw(f, left, size, false);
        threshold::district(f, left, size);
    }
    show.land(&world.line, (left, size), f.alpha, world.route.continuous);
    transfer::draw(f, left, size, true);
    let home = world.line.map.start;
    // 회랑보다 낮게 걸어 들어서자마자 표지가 보이게 한다.
    if !world.route.continuous && world.route.chapter >= crate::station::Chapter::Filed {
        door(vec2(TO_HALL, home.y), 178., Sign::Up, SKYBLUE);
    } else {
        threshold::hall(home, SKYBLUE);
    }
    threshold::counter(f, home);
    threshold::lesson(f);
    people(f, (left, size));
    if world.route.continuous {
        threshold::before(f, home);
        threshold::foreground(f);
    }
    if f.flash > 0. {
        let shade = Color::new(1., 1., 1., f.flash * 0.8);
        draw_rectangle(left.x, left.y, size.x, size.y, shade);
    }
    (left, size)
}
/// 다음 새 종이 있는 쪽을 화면의 자리로 옮긴다. 화살표를 어디에 둘지는 자리표가 정한다.
fn lead(f: &Frame, seen: (Vec2, Vec2)) -> Option<Lead> {
    let on = f.panel.page == Page::Play && !f.panel.hide_tips;
    let goal = f.show.goal.filter(|_| {
        on && f.world.route.chapter.permits(4)
            && !threshold::local(f)
            && f.panel.guide.passage(f.world, f.alpha).is_none()
    })?;
    let body = f.world.seen_body(f.alpha);
    Some(Lead {
        me: on_panel(f, seen, vec2(body.mid(), body.y)),
        bell: on_panel(f, seen, goal.bell),
        way: f.show.point,
    })
}
/// 적과 탄, 그림자, 그리고 주인공. `view`는 보이는 자리의 왼쪽 위와 크기.
fn people(f: &Frame, view: (Vec2, Vec2)) {
    let (world, show, alpha) = (f.world, f.show, f.alpha);
    let body = world.seen_body(alpha);
    foes(world, show, alpha);
    for p in &world.projectiles {
        let body = Aabb {
            x: p.body.x - p.vx * (1. - alpha),
            ..p.body
        };
        let mid = vec2(body.mid(), body.y + body.h * 0.5);
        let time = world.ticks as f32 + alpha;
        painted::kit::bolt(mid, body.w, p.vx.signum(), p.reflected, time);
    }
    if let Some(old) = world.echo.seen_anchor(alpha) {
        if (old.body.x - body.x).abs() > 8. || (old.body.y - body.y).abs() > 10. {
            show.ghost(old, false);
        }
    }
    if let Some(ghost) = world.echo.seen_ghost(alpha) {
        show.ghost(ghost, true);
    }
    // 줄을 탄 공격은 제 빛이 있다.
    let own = matches!(world.fight.last, combat::Move::Swat | combat::Move::Pierce);
    if world.fight.timer > 30 && !own {
        let fight = &world.fight;
        let col = if matches!(fight.last, combat::Move::Parry | combat::Move::Reflect) {
            SKYBLUE
        } else {
            GOLD
        };
        draw_circle_lines(
            fight.x,
            fight.y,
            20. + (43 - fight.timer) as f32 * 2.,
            3.,
            col,
        );
    }
    let (at, size) = view;
    show.dusk(Rect::new(at.x, at.y - 60., size.x, size.y + 120.));
    if let Some(back) = world.echo.rewind() {
        let wash = 0.2 * (back.progress() * std::f32::consts::PI).sin();
        let shade = Color::new(0.2, 0.1, 0.42, wash);
        // 흔들리는 화면의 가장자리까지 덮는다.
        draw_rectangle(at.x, at.y - 60., size.x, size.y + 120., shade);
        show.rewind(&world.line, back);
    } else if f.panel.guide.depth(alpha) > 0. {
        threshold::walk(f, view, f.panel.guide.depth(alpha));
    } else {
        show.actor(&world.line, alpha, view);
    }
    warnings(world, show, alpha);
    show.shade(&world.echo.shade, alpha);
    if world.echo.guard > 0 {
        let left = f32::from(world.echo.guard) / f32::from(crate::tuning::RETURN_GUARD);
        show.guard(body, left);
    }
}
fn foes(world: &World, show: &Show, alpha: f32) {
    for (i, e) in world.seen_enemies(alpha).iter().enumerate() {
        if e.hp == 0 {
            // 쓰러지는 몸은 규칙이 지운 뒤에도 마저 쓰러진다.
            if e.kind == Kind::Boss {
                show.city_foe(&world.line, i, alpha);
            } else if e.kind == Kind::Flyer {
                flyer(world, show, i, e, alpha);
            }
            continue;
        }
        // 이미 쓰러진 몸에는 맞는 자리를 알리지 않는다.
        let live = world.line.hero.down == 0;
        if let Some(r) = e.telegraph().filter(|_| live) {
            // 때가 가까울수록 안이 밝아진다.
            let near = (f32::from(e.age) / 24.).min(1.);
            if e.kind == Kind::Flyer {
                aim_line(clip(world, e, r), near);
            } else if cue::dread(e).is_none() {
                omen(r, near);
            }
        }
        let dread = cue::dread(e).filter(|_| live);
        if let Some(t) = dread {
            cue::draw_doom(e.landing(), t);
            cue::draw_dread(e, t);
        }
        if let Some(r) = e.danger().filter(|_| live) {
            strike(r);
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
            show.city_foe(&world.line, i, alpha);
        } else if e.kind == Kind::Flyer {
            flyer(world, show, i, e, alpha);
        } else {
            painted::flyer::shape(e, c);
        }
        if e.motion == combat::Motion::Held {
            continue;
        }
        cue::draw_daze(e, world.ticks as f32 + alpha);
        if let Some(t) = dread {
            cue::draw_cross(e, t);
        }
        let near = cue::glint(e, world.player.body, world.route.ground(&world.line.map));
        if let Some(t) = near.filter(|_| live && e.motion == combat::Motion::Free) {
            cue::draw_glint(e, t);
        }
        // 문지기는 몸이 커서 머리 위에 띄운다.
        let bar = if e.kind == Kind::Boss {
            e.body.y - 62.
        } else if e.kind == Kind::Flyer {
            // 치켜든 날개 위로 띄우고, 밝은 하늘에 묻히지 않게 두른다.
            let y = e.body.y - 28.;
            draw_rectangle(e.body.x - 2., y - 2., e.body.w + 4., 8., INK);
            y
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
}
/// 바닥의 바람에 떠밀려 오르는 세기. 느려지며 옅어지고, 줄을 잡거나 바람을 벗어나면 없다.
fn draft(w: &World) -> Option<f32> {
    let p = &w.player;
    let over = (p.body.mid() - PAD.x - PAD.w * 0.5).abs() < PAD.w * 0.5 + 40.;
    let lifted = over && w.route.spent && p.rising && !w.line.hanging();
    let k = ((-p.vy - 2.) / 8.).clamp(0., 1.);
    (lifted && k > 0.).then_some(k)
}
#[cfg(feature = "dev")]
fn overlay(world: &World, lab: &Lab, scene: Scene, camera: &mut Camera2D, offset: f32) {
    let p = &world.player;
    if scene == Scene::Shaft {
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
        set_camera(camera);
        border(p.body, GOLD);
        if let Some(s) = r.ledge() {
            border(s, GOLD);
        }
        camera.target.y += offset;
        set_camera(camera);
    }

    draw_rectangle(684., 88., 266., 228., Color::from_rgba(12, 18, 26, 220));
    text("Precision tuning", 695., 110., 18., WHITE);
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
        "1-6 combat   7 lift   8 loop    Q/E or LB/RB cycle",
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
fn rect(r: Aabb, c: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, c);
}
#[cfg(feature = "dev")]
fn border(r: Aabb, c: Color) {
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2., c);
}
/// 연습 장면의 표지와 개발용 숫자판의 영어. 옮기지 않는 글이라 배치를 거치지 않는다.
#[allow(clippy::disallowed_methods)]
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
/// 회랑의 문 위에 표지를 거는 높이. 터치 버튼이 커도 그 위로 보인다.
const SIGN: f32 = 285.;
/// 문 위의 표지.
#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Left,
    Right,
    /// 위를 누르고 있으면 들어가는 문.
    Up,
    Locked,
    Lamp(bool),
}
/// 발치 가운데가 `foot`인 문. 표지는 바닥에서 `high`만큼 위에 건다.
fn door(foot: Vec2, high: f32, sign: Sign, color: Color) {
    let (cx, floor) = (foot.x, foot.y);
    let (x, top) = (cx - 32.5, floor - 98.);
    art::portal(foot, color);
    if sign == Sign::Up {
        threshold::hall(foot, color);
    }
    // Keep wayfinding above the mobile controls, even with large buttons.
    let y = floor - high;
    let hung = floor - 130.;
    draw_line(cx, y + 23., cx, hung, 2., color_u8!(35, 46, 58, 255));
    draw_poly(cx, y, 4, 24., 0., color);
    draw_poly(cx, y, 4, 21., 0., color_u8!(8, 15, 24, 255));
    match sign {
        Sign::Locked => {
            draw_circle_lines(cx, y - 3., 5., 3., color);
            draw_rectangle(cx - 7., y - 2., 14., 9., color);
            for i in 0..4 {
                let bar = x + 10. + 14. * i as f32;
                draw_line(bar, top + 1., bar, floor, 3., GRAY);
            }
        }
        Sign::Lamp(lit) => {
            draw_poly(cx, y, 4, 9., 0., if lit { GOLD } else { PINK });
        }
        Sign::Up => {
            for k in [-1., 1.] {
                draw_line(cx, y - 5., cx + k * 9., y + 4., 3., color);
            }
        }
        Sign::Left | Sign::Right => {
            let d = if sign == Sign::Right { 1. } else { -1. };
            for k in [-1., 1.] {
                draw_line(cx + 5. * d, y, cx - 4. * d, y + k * 9., 3., color);
            }
        }
    }
}
fn place(w: &World, t: Tuning, alpha: f32) {
    use Room::*;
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
        let sign = match label {
            "LOCKED" => Sign::Locked,
            "BEACON" => Sign::Lamp(r.reward),
            _ if x > 400. => Sign::Right,
            _ => Sign::Left,
        };
        door(vec2(x + 32.5, 480.), SIGN, sign, color);
    }
    if r.room == A {
        door(vec2(TO_CITY, 480.), SIGN, Sign::Up, color);
        if w.city_waits() {
            threshold::beckon(vec2(TO_CITY, 480. - SIGN), w.ticks as f32 + alpha);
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
        if let Some(k) = draft(w) {
            let p = w.seen_body(alpha);
            for x in [p.x + 4., p.right() - 4.] {
                let c = Color::new(GOLD.r, GOLD.g, GOLD.b, k);
                draw_line(x, p.bottom(), x, p.bottom() + 8. + 22. * k, 2., c);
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
mod tests {
    use super::*;

    /// 바람의 두 줄은 떠밀려 오르는 동안만 보인다. 바람 밖의 점프와 멈춘 끝에는 없다.
    #[test]
    fn the_draft_shows_only_while_the_wind_lifts() {
        let mut w = World::new(crate::scene::Scene::Shaft);
        w.player.body.x = PAD.x + PAD.w * 0.5 - w.player.body.w * 0.5;
        (w.player.rising, w.player.vy) = (true, -12.);
        assert_eq!(draft(&w), None);
        w.route.spent = true;
        assert_eq!(draft(&w), Some(1.));
        w.player.vy = -6.;
        assert!(draft(&w).is_some_and(|k| k < 0.6));
        w.player.vy = -1.;
        assert_eq!(draft(&w), None);
        w.player.vy = -12.;
        w.player.body.x += PAD.w + 60.;
        assert_eq!(draft(&w), None);
    }
    /// 예고선은 탄이 가는 데까지다. 탄이 뚫는 금 간 기둥에서 끊기지도, 막히는 벽을 넘지도 않는다.
    #[test]
    fn the_aim_line_ends_where_the_bolt_does() {
        let w = World::new(crate::scene::Scene::City);
        let all = w.enemies.clone();
        for mut e in all.into_iter().filter(|e| e.kind == Kind::Flyer) {
            (e.pattern, e.phase) = (crate::enemy::Pattern::Shot, crate::enemy::Phase::Tell);
            for face in [-1., 1.] {
                e.face = face;
                let r = clip(&w, &e, e.telegraph().unwrap());
                let mut b = Aabb::new(e.body.mid(), e.body.y + 12., 16., 10.);
                let mut far = 0.;
                let mut stopped = false;
                for _ in 0..105 {
                    b.x += face * 6.8;
                    if !w.route.ground(&w.line.map).clear(&b) {
                        stopped = true;
                        break;
                    }
                    far += 6.8;
                }
                assert!(
                    stopped == (r.w < 700.) || far > 660.,
                    "{:?} {far} {}",
                    e.body,
                    r.w
                );
                assert!(
                    !stopped || (far - r.w).abs() < 30.,
                    "{:?} {far} {}",
                    e.body,
                    r.w
                );
            }
        }
    }
    #[test]
    fn the_press_floor_stays_above_the_touch_strip() {
        for height in [540., 604.] {
            let street = 2160.;
            assert_eq!(street_limit(street, street - 24.), street);
            let floor = crate::station::PRESS_FLOOR as f32 * crate::hook::TILE;
            let lens = floor - 24.;
            let top = home_camera(
                street_limit(street, lens),
                height,
                floor - 48.,
                lens - height / 2.,
            );
            assert!(floor - top < height * 0.71);
        }
    }
    #[test]
    fn the_counter_dead_zone_brakes_before_the_limit() {
        let at = |n: i32| home_camera(2160., 540., 2112., 1650. + n as f32 * 16.);
        for i in 1..20 {
            assert!(at(i) >= at(i - 1));
            assert!((at(i + 1) - 2. * at(i) + at(i - 1)).abs() < 1.4);
        }
    }
}
