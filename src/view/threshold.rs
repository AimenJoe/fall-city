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
/// 문턱을 지나는 길잡이. 여느 때의 그림 그대로 문 쪽으로 물러나며 작아지고 어두워진다.
pub(super) fn walk(f: &Frame, view: (Vec2, Vec2), depth: f32) {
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
    let foot = vec2(b.mid(), b.bottom());
    let step = (depth * std::f32::consts::TAU).sin().abs() * 2.5;
    let to = foot + vec2((gate - foot.x) * depth, -32. * depth - step);
    let k = 1. - 0.36 * depth;
    // 발이 `to`에 오고 몸이 `k`배로 보이게 보는 자리를 옮겨 그린다.
    let far = (foot - (to - view.0) / k, view.1 / k);
    look_at(far);
    f.show.actor(&w.line, f.alpha, far);
    look_at(view);
    // 안으로 갈수록 아치 그늘이 짙어진다.
    let shade = Color {
        a: 0.68 * depth * depth,
        ..EDGE
    };
    draw_rectangle(gate - 26., to.y - 88., 52., 92., shade);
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
    let (x, floor) = (STEAM.mid(), STEAM.bottom());
    // 바닥의 창살. 증기가 멎은 뒤에도 남는다.
    draw_rectangle(x - 24., floor - 4., 48., 8., EDGE);
    for i in 0..5 {
        draw_rectangle(x - 20. + 9. * i as f32, floor - 3., 4., 6., WOOD);
    }
    // 지나고 나면 위로 걷히며 옅어진다.
    let left = if w.steamed() {
        1.
    } else {
        (f32::from(w.route.news.saturating_sub(110)) - f.alpha).max(0.) / 40.
    };
    if left <= 0. {
        return;
    }
    let time = w.ticks as f32 + f.alpha;
    // 비치는 기둥 하나가 천장까지 닿고, 그 안에서 김이 뭉게뭉게 오른다.
    let mist = |a: f32| Color::new(0.86, 0.93, 0.97, a * left);
    draw_rectangle(x - 17., 0., 34., floor, mist(0.34));
    draw_rectangle(x - 8., 0., 16., floor, mist(0.3));
    for i in 0..26 {
        let k = (i as f32 / 26. + time * 0.012).fract();
        let sway = (i as f32 * 2.4 + time * 0.05).sin();
        let p = vec2(x + sway * (5. + 11. * k), floor - 6. - k * floor);
        draw_circle(p.x, p.y, 9. + 13. * k, mist(0.3 * (1. - 0.4 * k)));
    }
}
pub(super) fn counter(f: &Frame, home: Vec2) {
    use crate::station::{Chapter::*, GLOVE};
    let w = f.world;
    let r = &w.route;
    if r.chapter == Hook {
        return;
    }
    let x = home.x - 83.;
    let y = home.y;
    if r.chapter >= Filed {
        let offset = 34. * (r.news.saturating_sub(120) as f32 / 70.).powi(2);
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
