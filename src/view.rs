//! 월드를 읽어 한 프레임을 그린다. 여기서는 규칙의 값을 바꾸지 않는다.
use crate::{
    art,
    collision::Aabb,
    combat,
    enemy::{Kind, Phase},
    hook::Show,
    interface::{Page, Panel},
    route::{Room, TO_CITY, TO_HALL},
    tuning::Tuning,
    world::World,
};
#[cfg(feature = "dev")]
use crate::{lab::Lab, scene::Scene};
use macroquad::prelude::*;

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
    if panel.page != Page::Title && world.route.room.open() {
        city(&f, vec2(width, vh));
    } else {
        panel.background(world);
    }
    if panel.page != Page::Title && !world.route.room.open() {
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
        camera.target.y -= offset;
        set_camera(&camera);
        let left = camera.target.x - width * 0.5;
        draw_rectangle(left, 480., width, 260., Color::from_rgba(7, 17, 29, 255));
        art::viaduct(left, width);
        show.street(&world.line, alpha);
        if world.route.active() {
            place(world, t, alpha);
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
        let size = vec2(width, vh);
        people(world, show, alpha, (camera.target - size * 0.5, size));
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
    panel.draw(world);
}
/// 이어진 도시. 카메라가 지도 안에서 주인공을 따라간다.
fn city(f: &Frame, screen: Vec2) {
    let (world, show) = (f.world, f.show);
    let look = |at: Vec2, size: Vec2| {
        let mut camera = Camera2D::from_display_rect(Rect::new(at.x, at.y, size.x, size.y));
        camera.zoom.y *= -1.;
        set_camera(&camera);
    };
    let (mut left, size) = show.view(&world.line, screen, f.alpha);
    left.y += f.look * 52.;
    look(Vec2::ZERO, size);
    show.far(&world.line, &f.panel.sky, (left, size));
    look(left, size);
    show.land(&world.line, (left, size), f.alpha);
    let home = world.line.map.start;
    // 회랑보다 낮게 걸어 들어서자마자 표지가 보이게 한다.
    door(vec2(TO_HALL, home.y), 178., Sign::Up, SKYBLUE);
    people(world, show, f.alpha, (left, size));
    if f.panel.page == Page::Play && !f.panel.hide_tips {
        pointer(f, left, size.x / screen.x);
    }
    if f.flash > 0. {
        let shade = Color::new(1., 1., 1., f.flash * 0.8);
        draw_rectangle(left.x, left.y, size.x, size.y, shade);
    }
}
/// 화면 밖의 가장 가까운 새 종을 가장자리에서 가리킨다. 종이 보이면 사라진다. `k`는 화면 한 점의 크기.
fn pointer(f: &Frame, left: Vec2, k: f32) {
    let Some(bell) = f.show.goal else {
        return;
    };
    let screen = vec2(f.panel.width, 540.);
    let body = f.world.seen_body(f.alpha);
    let me = (vec2(body.mid(), body.y) - left) / k;
    let to = (bell - left) / k;
    // 터치 버튼이 시작하는 곳. 그 밑에 깔린 종은 안 보이는 것으로 친다.
    let wall = if f.panel.touch {
        f.panel.wall()
    } else {
        screen.x
    };
    let half = screen * 0.5;
    let seen = (to - half).abs().cmplt(half - vec2(24., 30.)).all();
    // 위의 안내 글 바로 밑. 거점 알림이 뜬 동안에는 그 밑으로 내린다.
    let top = if f.world.route.notice > 0 { 140. } else { 112. };
    let p = edge(me, to, screen, wall, top);
    // 버튼에 조금 가려도 바로 곁이면 종이 이미 보인다.
    if seen && (to.x < wall || to.y < 130. || (to - p).length() < 130.) {
        return;
    }
    let d = (to - me).normalize_or_zero();
    let side = d.perp();
    let at = |q: Vec2| left + q * k;
    let beat = (f.world.ticks as f32 * 0.09).sin() * 3.;
    let tip = p + d * (34. + beat);
    for (grow, c) in [(5., INK), (0., GOLD)] {
        let (a, b, c0) = (
            tip + d * grow,
            p + d * (17. + beat - grow * 0.4) + side * (13. + grow),
            p + d * (17. + beat - grow * 0.4) - side * (13. + grow),
        );
        draw_triangle(at(a), at(b), at(c0), c);
    }
    let c = at(p);
    draw_circle(c.x, c.y, 21. * k, INK);
    draw_circle_lines(c.x, c.y, 19. * k, 2.2 * k, GOLD);
    // 속이 빈 종. 어깨가 둥글고 입이 벌어졌다.
    let bell = [
        (-10., 6.),
        (-7., 1.),
        (-6., -5.),
        (0., -10.),
        (6., -5.),
        (7., 1.),
        (10., 6.),
        (-10., 6.),
    ];
    for l in bell.windows(2) {
        let [a, b] = [l[0], l[1]].map(|q| at(p + vec2(q.0, q.1)));
        draw_line(a.x, a.y, b.x, b.y, 2.4 * k, GOLD);
    }
    let tongue = at(p + vec2(0., 9.));
    draw_circle(tongue.x, tongue.y, 2.8 * k, GOLD);
}
/// `me`에서 `to`로 그은 선이 화면 안쪽 테두리와 만나는 곳. 위의 글과 터치 버튼은 비켜 간다.
fn edge(me: Vec2, to: Vec2, screen: Vec2, wall: f32, top: f32) -> Vec2 {
    let (low, high) = (
        vec2(48., top),
        vec2(wall.min(screen.x) - 48., screen.y - 48.),
    );
    let me = me.clamp(low, high);
    let d = to - me;
    let span = |a: f32, d: f32, lo: f32, hi: f32| {
        if d > 0. {
            (hi - a) / d
        } else if d < 0. {
            (lo - a) / d
        } else {
            f32::INFINITY
        }
    };
    let t = span(me.x, d.x, low.x, high.x).min(span(me.y, d.y, low.y, high.y));
    let mut p = me + d * t.min(1.);
    // 왼쪽 아래의 조이스틱도 비킨다.
    if wall < screen.x && p.x < 250. && p.y > 310. {
        if d.y.abs() > d.x.abs() {
            p.x = 250.;
        } else {
            p.y = 310.;
        }
    }
    p
}
/// 적과 탄, 그림자, 그리고 주인공. `view`는 보이는 자리의 왼쪽 위와 크기.
fn people(world: &World, show: &Show, alpha: f32, view: (Vec2, Vec2)) {
    let body = world.seen_body(alpha);
    foes(world, show, alpha);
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
            show.ghost(old, false);
        }
    }
    if let Some(ghost) = world.echo.seen_ghost(alpha) {
        show.ghost(ghost, true);
    }
    if world.fight.timer > 30 {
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
    if let Some(back) = world.echo.rewind() {
        let wash = 0.2 * (back.progress() * std::f32::consts::PI).sin();
        let shade = Color::new(0.2, 0.1, 0.42, wash);
        let (at, size) = view;
        // 흔들리는 화면의 가장자리까지 덮는다.
        draw_rectangle(at.x, at.y - 60., size.x, size.y + 120., shade);
        show.rewind(back);
    } else {
        show.actor(&world.line, alpha, view);
    }
    if world.echo.guard > 0 {
        let left = f32::from(world.echo.guard) / f32::from(crate::tuning::RETURN_GUARD);
        show.guard(body, left);
    }
}
fn foes(world: &World, show: &Show, alpha: f32) {
    for (i, e) in world.seen_enemies(alpha).iter().enumerate() {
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
        draw_rectangle(e.body.x, e.body.y - 12., e.body.w, 4., DARKGRAY);
        draw_rectangle(
            e.body.x,
            e.body.y - 12.,
            e.body.w * e.hp as f32 / e.max_hp as f32,
            4.,
            SKYBLUE,
        );
    }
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
/// 회랑의 문 위에 표지를 거는 높이. 터치 버튼이 커도 그 위로 보인다.
const SIGN: f32 = 285.;
const INK: Color = color_u8!(8, 15, 24, 255);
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
    draw_rectangle(x, top, 65., 98., Color::from_rgba(8, 15, 24, 255));
    draw_circle(cx, top, 32.5, color_u8!(8, 15, 24, 255));
    draw_circle_lines(cx, top, 32., 3., color);
    for d in [0., 65.] {
        draw_line(x + d, top, x + d, floor, 3., color)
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
