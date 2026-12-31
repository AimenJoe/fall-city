//! 화면 안으로 난 길과, 첫 거리에서 앞으로 난 길. 모두 월드 좌표로 그린다.
use super::*;
use crate::{
    guide::{skill, Step, POST},
    hook::{Cell, Tile, TILE},
};

const EDGE: Color = color_u8!(9, 18, 33, 255);
const LIGHT: Color = color_u8!(255, 214, 128, 255);
const WOOD: Color = color_u8!(150, 98, 58, 255);
const RED: Color = color_u8!(217, 54, 36, 255);

pub(super) fn hall(p: Vec2, light: Color) {
    // 문 안의 두 번째 아치와 멀어질수록 좁아지는 계단.
    for (r, h, c) in [
        (23., 90., color_u8!(26, 47, 65, 255)),
        (16., 77., EDGE),
        (12., 74., Color { a: 0.25, ..light }),
    ] {
        draw_circle(p.x, p.y - h, r, c);
        draw_rectangle(p.x - r, p.y - h, r * 2., h - 10., c);
    }
    for (w, y) in [(24., 7.), (20., 18.), (16., 26.), (12., 32.)] {
        draw_rectangle(p.x - w, p.y - y, w * 2., 4., EDGE);
        draw_rectangle(p.x - w, p.y - y, w * 2., 1.5, Color { a: 0.62, ..light });
    }
}

/// 첫 거리에서 다음에 할 곳.
#[derive(Clone, Copy, PartialEq)]
enum Lesson {
    /// 돌계단을 뛰어넘는다.
    Over,
    /// 벽돌을 벤다.
    Cut,
    /// 기둥까지 가서 갈고리를 던진다.
    Post,
}
/// 지금 짚어 줄 곳. 짚을 것이 없으면 종을 가리키는 화살표가 나온다.
fn next(f: &Frame) -> Option<Lesson> {
    let (w, g) = (f.world, &f.panel.guide);
    let b = w.player.body;
    if w.route.continuous && (!g.lingering() || w.route.chapter != crate::station::Chapter::Search)
    {
        return None;
    }
    if !w.route.chapter.permits(4)
        && (w.route.chapter != crate::station::Chapter::Search
            || !w.player.grounded
            || !g.teaching(w))
    {
        return None;
    }
    let step = g.step(w);
    let on = f.panel.page == Page::Play
        && !f.panel.hide_tips
        && !f.panel.practice
        && (g.between(w) || step == Step::Hook)
        && g.passage(w, f.alpha).is_none()
        && !w.line.sighted()
        && w.echo.rewind().is_none()
        && (48.0..55.).contains(&(b.bottom() / TILE))
        && !matches!(step, Step::Dodge | Step::Return);
    let x = b.mid() / TILE;
    // 미리 베어 봤어도 벽돌이 남아 있으면 자리를 보여 준다.
    let brick = (52..54).any(|y| w.line.map.get(Cell(16, y)) == Tile::Brick);
    match x {
        _ if !on || !(3. ..28.).contains(&x) => None,
        ..12. => Some(Lesson::Over),
        ..16.5 if brick => Some(Lesson::Cut),
        _ if w.route.chapter.permits(4) && (step == Step::Hook || !g.knows(skill::HOOK)) => {
            Some(Lesson::Post)
        }
        _ => None,
    }
}
pub(super) fn local(f: &Frame) -> bool {
    next(f).is_some()
}
/// 가는 쪽을 가리키는 화살촉. 줍는 동전으로 보이지 않게 둥근 점을 찍지 않는다.
fn dart(p: Vec2, dir: Vec2, k: f32) {
    for (r, c) in [(1.25, EDGE), (0.75, LIGHT)] {
        let at = |x: f32, y: f32| p + (dir * x + dir.perp() * y) * r;
        let c = Color { a: k, ..c };
        let tip = at(13., 0.);
        let notch = at(-5., 0.);
        for side in [-1., 1.] {
            draw_triangle(tip, notch, at(-13., 11. * side), c);
        }
    }
}
/// 갈 문의 표지 `at`을 양옆에서 가리킨다. 버튼에 가리지 않게 문이 아니라 표지 곁에 둔다.
pub(super) fn beckon(at: Vec2, time: f32) {
    let push = 5. * (time * 0.09).sin();
    for side in [-1., 1.] {
        for i in 0..2 {
            let far = 50. + 38. * i as f32 + push;
            dart(at + vec2(far * side, 0.), vec2(-side, 0.), 1.);
        }
    }
}
/// 구멍 뚫린 유실물 표. 끈에 매달려 있다.
fn tag(p: Vec2) {
    draw_rectangle(p.x - 14., p.y - 9., 28., 18., EDGE);
    draw_rectangle(p.x - 12., p.y - 7., 24., 14., LIGHT);
    draw_rectangle(p.x - 6., p.y - 7., 3., 14., RED);
    draw_circle(p.x + 6., p.y, 3., EDGE);
}
/// 다음에 할 곳을 땅에 그려 둔 표시.
pub(super) fn lesson(f: &Frame) {
    let Some(lesson) = next(f) else {
        return;
    };
    let w = f.world;
    let t = ((w.ticks % 108) as f32 + f.alpha) / 108.;
    let z = (t * std::f32::consts::TAU).sin();
    match lesson {
        Lesson::Over => {
            let at = |u: f32| {
                vec2(
                    8.3 + 4.3 * u,
                    53.45 - 1.9 * u - 1.55 * (u * std::f32::consts::PI).sin(),
                ) * TILE
            };
            let head = (t * 1.35).min(1.);
            for i in 0..5 {
                let u = (i as f32 + 0.5) / 5.;
                let dir = (at(u + 0.02) - at(u - 0.02)).normalize();
                dart(at(u), dir, if u < head { 1. } else { 0.5 });
            }
            tag(at(head));
        }
        Lesson::Cut => {
            let p = vec2(16.5, 53.) * TILE;
            for (width, c) in [(6., EDGE), (3., LIGHT)] {
                draw_line(p.x - 15., p.y + 14., p.x + 15., p.y - 14., width, c);
            }
            tag(p + vec2(0., -45. + 5. * z));
        }
        Lesson::Post => {
            let foot = vec2(POST, 52.) * TILE;
            let top = foot - vec2(0., 78.);
            for (wide, c) in [(9., EDGE), (5., WOOD)] {
                draw_line(foot.x, foot.y, top.x, top.y, wide, c);
                draw_line(top.x - 4., top.y + 4., top.x + 26., top.y + 4., wide, c);
            }
            let hung = top + vec2(20. + 1.5 * z, 22.);
            draw_line(top.x + 20., top.y + 6., hung.x, hung.y - 8., 2., RED);
            tag(hung);
            // 발치의 화살촉이 앞의 틈을 가리킨다.
            for i in 0..3 {
                let k = ((t * 2. - i as f32 * 0.16).fract() * std::f32::consts::PI).sin();
                let p = foot + vec2(34. + 26. * i as f32, -16.);
                dart(p, Vec2::X, 0.5 + 0.5 * k);
            }
        }
    }
}
/// 발걸음과 미닫이문의 시간을 맞춘다.
pub(super) fn walk(f: &Frame, _view: (Vec2, Vec2), depth: f32) {
    let w = f.world;
    let b = w.seen_body(f.alpha);
    let open = w.route.room.open();
    let gate = if open { TO_HALL } else { TO_CITY };
    // 이미 지나온 아치의 황동 못을 순서대로 밝힌다.
    if let Some((false, t)) = f.panel.guide.passage(w, f.alpha) {
        for i in 0..=8 {
            let angle = std::f32::consts::PI * i as f32 / 8.;
            let pin = vec2(gate, b.bottom() - 98.) - Vec2::from_angle(angle) * 35.;
            if i as f32 <= t * 9. {
                draw_poly(pin.x, pin.y, 4, 5., 0., LIGHT);
            }
        }
    }
    let leaving = matches!(f.panel.guide.passage(w, f.alpha), Some((true, _)));
    let t = depth.clamp(0., 1.);
    let x = b.mid() + (gate - b.mid()) * t + 11. * (std::f32::consts::PI * t).sin();
    let lift = |step: f32| {
        let k = (t * 2. - step).clamp(0., 1.);
        k * k * (3. - 2. * k)
    };
    let foot = vec2(x, b.bottom() - 10. * (lift(0.) + lift(1.)));
    draw_ellipse(x, foot.y, 16., 4., 0., Color { a: 0.65, ..EDGE });
    draw_circle(
        gate,
        b.bottom() - 77.,
        23.,
        Color {
            a: 0.28 * t,
            ..LIGHT
        },
    );
    f.show
        .stairs(&w.line, f.alpha, foot, if leaving { 1. - t } else { t }, t);
    let shut = ((t - 0.54) / 0.46).clamp(0., 1.);
    if shut > 0. {
        for side in [-1., 1.] {
            let edge = gate + side * 36. * (1. - shut);
            let left = if side < 0. { gate - 36. } else { edge };
            draw_rectangle(left, b.bottom() - 96., 36. * shut, 96., EDGE);
            draw_rectangle(edge - 1.5, b.bottom() - 96., 3., 94., WOOD);
            draw_circle(edge + side * 4., b.bottom() - 48., 2.5, LIGHT);
        }
    }
}

// 꽃의 색과 모양은 짝이 같고 겉감만 다르다.
fn mitten(p: Vec2, side: f32, cloth: Color) {
    for (extra, c) in [(2., EDGE), (0., cloth)] {
        draw_circle(p.x, p.y - 5., 10. + extra, c);
        draw_circle(p.x + side * 9., p.y, 5. + extra, c);
        draw_rectangle(p.x - 9. - extra, p.y - 5., 18. + 2. * extra, 17. + extra, c);
    }
    draw_rectangle(p.x - 10., p.y + 7., 20., 5., LIGHT);
    for i in 0..5 {
        let petal =
            p + vec2(0., -3.) + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 5.) * 4.;
        draw_circle(petal.x, petal.y, 2.5, WHITE);
    }
    draw_circle(p.x, p.y - 3., 2.5, LIGHT);
}
/// 발이 `foot`에 놓인 나루. 길잡이가 오는 왼쪽을 본다.
fn courier(f: &Frame, foot: Vec2) {
    draw_texture_ex(
        &f.panel.courier,
        foot.x - 48.,
        foot.y - 82.,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(96., 96.)),
            flip_x: true,
            ..Default::default()
        },
    );
}
/// 시장 입구. 나루가 새는 증기 앞에서 회피를 일러 준다.
pub(super) fn market(f: &Frame) {
    use crate::station::{Chapter, NARU, STEAM};
    let w = f.world;
    if w.route.room != Room::B || w.route.chapter > Chapter::Dodge {
        return;
    }
    courier(f, vec2(NARU, STEAM.bottom()));
    jet(f, STEAM);
}
fn jet(f: &Frame, area: Aabb) {
    let w = f.world;
    let (x, floor) = (area.mid(), area.bottom());
    // 바닥의 창살. 증기가 멎은 뒤에도 남는다.
    draw_rectangle(x - 24., floor - 4., 48., 8., EDGE);
    for i in 0..5 {
        draw_rectangle(x - 20. + 9. * i as f32, floor - 3., 4., 6., WOOD);
    }
    // 지나고 나면 위로 걷히며 옅어진다.
    let left = if w.steamed() {
        1.
    } else if w.route.chapter > crate::station::Chapter::Dodge {
        // 그 뒤에 켜지는 알림을 증기가 걷히는 때로 읽지 않는다.
        0.
    } else {
        (f32::from(w.route.news.saturating_sub(110)) - f.alpha).max(0.) / 40.
    };
    if left <= 0. {
        return;
    }
    let time = w.ticks as f32 + f.alpha;
    // 비치는 기둥 하나가 천장까지 닿고, 그 안에서 김이 뭉게뭉게 오른다.
    let mist = |a: f32| Color::new(0.86, 0.93, 0.97, a * left);
    draw_rectangle(x - 17., area.y, 34., area.h, mist(0.34));
    draw_rectangle(x - 8., area.y, 16., area.h, mist(0.3));
    for i in 0..26 {
        let k = (i as f32 / 26. + time * 0.012).fract();
        let sway = (i as f32 * 2.4 + time * 0.05).sin();
        let p = vec2(x + sway * (5. + 11. * k), floor - 6. - k * area.h);
        draw_circle(p.x, p.y, 9. + 13. * k, mist(0.3 * (1. - 0.4 * k)));
    }
}
pub(super) fn counter(f: &Frame, home: Vec2) {
    use crate::station::{Chapter::*, GLOVE};
    let w = f.world;
    let r = &w.route;
    if r.chapter == Hook && !r.continuous {
        return;
    }
    let x = home.x - 83.;
    let y = home.y;
    if r.chapter >= Filed {
        let offset = if r.chapter == Filed {
            65. * (r.news.saturating_sub(170).min(60) as f32 / 60.).powi(2)
        } else {
            0.
        };
        courier(f, vec2(home.x + 70. + offset, y));
    }
    draw_rectangle(x - 39., y - 41., 78., 41., EDGE);
    draw_rectangle(x - 36., y - 35., 72., 32., WOOD);
    draw_rectangle(x - 42., y - 41., 84., 4., LIGHT);
    tag(vec2(x, y - 20.));
    mitten(vec2(x - 15., y - 55.), 1., RED);
    if r.chapter == Search {
        let bob = (w.ticks as f32 * 0.07).sin() * 3.;
        let p = vec2(GLOVE, y - 22. + bob);
        draw_circle(p.x, p.y, 24., Color { a: 0.22, ..LIGHT });
        mitten(p, -1., BLUE);
        dart(p - vec2(0., 44.), Vec2::Y, 1.);
    } else if r.chapter == Carry {
        dart(vec2(x, y - 101.), Vec2::Y, 1.);
    } else {
        mitten(vec2(x + 15., y - 55.), -1., BLUE);
    }
}

const TEAL: Color = color_u8!(25, 66, 76, 255);
const LINEN: Color = color_u8!(255, 192, 81, 255);
fn line(a: Vec2, b: Vec2, width: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, width, c);
}
fn sleeve(at: Vec2, sway: f32) {
    let wrist = at + vec2(sway, 32.);
    line(at, wrist, 15., EDGE);
    line(at, wrist, 11., LINEN);
    for y in [23., 28.] {
        let p = at.lerp(wrist, y / 32.);
        line(p - vec2(7., 0.), p + vec2(7., 0.), 2., WHITE);
    }
}
// 디자인 자료실 원화를 한 장으로 묶어, 보이는 거리만 그린다.
fn prop(i: u8, x: f32, y: f32, size: f32, alpha: f32) {
    thread_local! {
        static STREET:Texture2D=Texture2D::from_file_with_format(include_bytes!("../../assets/painted/concourse.png"),Some(ImageFormat::Png));
    }
    STREET.with(|sheet| {
        draw_texture_ex(
            sheet,
            x - size * 0.5,
            y - size * 0.5,
            Color { a: alpha, ..WHITE },
            DrawTextureParams {
                source: Some(Rect::new(
                    f32::from(i % 4) * 192.,
                    f32::from(i / 4) * 192.,
                    192.,
                    192.,
                )),
                dest_size: Some(Vec2::splat(size)),
                ..Default::default()
            },
        )
    });
}
/// 세탁소와 신호줄은 발판보다 한 층 뒤에 놓인다.
fn laundry(f: &Frame, floor: f32) {
    use crate::station::{Chapter::*, FILED};
    let r = &f.world.route;
    let age = match r.chapter {
        Search | Carry => 0.,
        Filed => f32::from(FILED - r.news) + f.alpha,
        _ => f32::from(FILED),
    };
    let fall = ((age - 44.) / 53.).clamp(0., 1.);
    let start = vec2(138., floor - 133.);
    let x = 455. + 48. * fall;
    let y = floor - 105. + fall * fall * 420.;
    line(start, start + vec2(0., 105.), 6., EDGE);
    if y < floor + 175. {
        for dx in [-81., 81.] {
            let anchor = vec2(x + dx, y - 119.);
            let wire = anchor - vec2(dx * 0.65, if age < 44. { 315. } else { 54. });
            line(wire, anchor, 6., EDGE);
            line(wire, anchor, 2., WOOD);
        }
        draw_rectangle(x - 92., y - 119., 184., 187., EDGE);
        draw_rectangle(x - 92., y + 62., 184., 13., EDGE);
        for dx in [-42., 42.] {
            draw_rectangle(x + dx - 37., y - 108., 74., 120., TEAL);
            for i in 0..3 {
                let left = x + dx - 30. + i as f32 * 21.;
                draw_rectangle(left, y - 93., 17., 47., LIGHT);
                draw_rectangle(left, y - 65., 17., 4., WOOD);
            }
            draw_rectangle(x + dx - 37., y - 38., 74., 5., EDGE);
        }
        for dy in [-120., -20.] {
            // 벽 안쪽의 어두운 띠. 밖으로 내밀거나 윗면이 밝으면 디딜 발판으로 보인다.
            draw_rectangle(x - 92., y + dy, 184., 12., EDGE);
        }
        prop(5, x, y - 96., 234., 1.);
        prop(2, x - 61., y + 31., 76., 1.);
        prop(6, x + 23., y + 34., 103., 1.);
        prop(1, x + 23., y - 12., 102., 1.);
        prop(0, x - 49., y - 47., 90., 1.);
        draw_rectangle(x + 49., y - 164., 17., 44., EDGE);
        draw_rectangle(x + 45., y - 165., 25., 5., WOOD);
    }
    let end = if age < 65. {
        vec2(x - 52., y - 34.)
    } else {
        start + vec2(15. + 10. * (age * 0.1).sin(), 102.)
    };
    let mid = start.lerp(end, 0.5) + vec2(0., if age < 65. { 18. } else { 0. });
    line(start, mid, 2., LIGHT);
    line(mid, end, 2., LIGHT);
    if age < 65. {
        sleeve(
            end.lerp(mid, 0.33),
            5. * (f.world.ticks as f32 * 0.07).sin(),
        );
    }
}
pub(super) fn district(f: &Frame, left: Vec2, size: Vec2) {
    use crate::station::{GAP, LENDER, PIPE, SENSOR};
    let w = f.world;
    let floor = w.line.map.start.y;
    let near = |x: f32| (left.x - 250. ..left.x + size.x + 250.).contains(&x);
    if near(440.) {
        laundry(f, floor);
        prop(12, 92., floor - 37., 89., 1.);
    }
    let time = w.ticks as f32 + f.alpha;
    if near(1060.) {
        prop(14, 1100., floor - 141., 290., 0.88);
        let post = vec2(1040., floor - 216.);
        if !w.route.shortcut {
            sleeve(post + vec2(12., 41.), 6. * (time * 0.05).sin());
            tag(post + vec2(52., 52.));
            for dx in [12., 52.] {
                line(post + vec2(dx, 0.), post + vec2(dx, 45.), 2., LIGHT);
            }
            if w.route.bell.is_some() {
                draw_circle_lines(
                    1092.,
                    floor - 164.,
                    16. + (time * 0.12).sin() * 3.,
                    2.,
                    LIGHT,
                );
            }
        }
        prop(8, 1195., floor - 101., 74., 1.);
        for i in 0..5 {
            let x = 1040. + i as f32 * 64.;
            draw_rectangle(x, floor - 10., 61., 9., TEAL);
            draw_rectangle(x + 4., floor - 10., 53., 2., LIGHT);
        }
    }
    if near(PIPE.x) {
        if !w.route.gate {
            prop(10, 1310., floor - 45., 96., 1.);
        }
        prop(13, 1468., floor - 14., 88., 1.);
        jet(f, PIPE);
    }
    if near(1870.) {
        prop(11, 1916., floor - 116., 164., 1.);
        prop(5, 2075., floor - 173., 187., 1.);
        prop(7, 2108., floor - 100., 122., 1.);
        prop(6, 2035., floor - 71., 93., 1.);
        prop(3, 1961., floor - 60., 100., 1.);
    }
    if near(LENDER) || near(GAP.end as f32 * TILE) {
        loan(f, floor);
    }
    if near(SENSOR.mid()) {
        let color = if w.route.gate {
            SKYBLUE
        } else {
            color_u8!(222, 174, 255, 255)
        };
        draw_rectangle(SENSOR.x, floor - 6., SENSOR.w, 6., color);
        for i in 0..2 {
            let x = SENSOR.mid() - 28. + i as f32 * 58.;
            let y = floor - 28. + (time * 0.06 + i as f32).sin() * 4.;
            draw_poly_lines(x, y, 4, 12., 0., 3., color);
        }
        if !w.route.gate {
            line(
                vec2(2513., floor - 7.),
                vec2(2513., floor - 230.),
                5.,
                color,
            );
            // 울리는 종으로 보이지 않게, 발판의 무늬와 같은 자물쇠를 단다.
            draw_poly(2513., floor - 118., 4, 17., 0., EDGE);
            draw_poly_lines(2513., floor - 118., 4, 15., 0., 3., color);
        }
    }
}
/// 끊긴 자리에서 갈고리를 빌려주는 올과, 톡 쏘아 걸 기둥의 표시.
fn loan(f: &Frame, floor: f32) {
    use crate::station::{Chapter, GAP, LENDER};
    let r = &f.world.route;
    if !r.gate || r.chapter != Chapter::Echo {
        return;
    }
    prop(10, LENDER, floor - 45., 96., 1.);
    if r.lending() {
        let push = 5. * (f.world.ticks as f32 * 0.09).sin();
        let face = vec2(GAP.end as f32 * TILE, floor - 40.);
        draw_circle_lines(face.x, face.y, 17. + push, 3., LIGHT);
        dart(face - vec2(32. + push, 0.), Vec2::X, 1.);
        dart(face - vec2(60. + push, 0.), Vec2::X, 0.6);
    }
}
/// 기둥을 지나는 동안 발과 목도리가 서로 다른 시각에 가려진다.
pub(super) fn foreground(f: &Frame) {
    let p = f.world.player.body.mid();
    if (p - 1100.).abs() > 900. {
        return;
    }
    let floor = f.world.line.map.start.y;
    let light = (1. - (p - 1100.).abs() / 165.).clamp(0., 1.);
    for x in [980., 1220.] {
        let a = 0.92 - 0.68 * (1. - (p - x).abs() / 68.).clamp(0., 1.);
        prop(4, x, floor - 101., 213., a);
    }
    for i in 0..4 {
        let x = 1010. + i as f32 * 60.;
        draw_rectangle(
            x,
            floor - 167.,
            58.,
            164.,
            Color {
                a: 0.08 + light * 0.08,
                ..TEAL
            },
        );
    }
}
