//! 화면 안으로 난 길과, 첫 거리에서 앞으로 난 길. 모두 월드 좌표로 그린다.
mod rain;
use super::*;
use crate::{
    guide::{skill, Step, POST},
    hook::TILE,
};
pub(super) use rain::runoff;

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
    if w.telling() {
        return None;
    }
    if w.route.continuous && (!g.lingering() || w.route.chapter != crate::station::Chapter::Filed) {
        return None;
    }
    if !w.route.chapter.permits(4)
        && (w.route.chapter != crate::station::Chapter::Filed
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
    let brick = w.bricked();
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
    baggage_tag(p, 1., 1.);
}
pub(super) fn baggage_tag(p: Vec2, scale: f32, alpha: f32) {
    let fade = |c: Color| Color {
        a: c.a * alpha,
        ..c
    };
    let panel = |x: f32, y: f32, w: f32, h: f32, color| {
        draw_rectangle(
            p.x + x * scale,
            p.y + y * scale,
            w * scale,
            h * scale,
            color,
        );
    };
    panel(-14., -9., 28., 18., fade(EDGE));
    panel(-12., -7., 24., 14., fade(LIGHT));
    panel(-6., -7., 3., 14., fade(RED));
    draw_circle(p.x + 6. * scale, p.y, 3. * scale, fade(EDGE));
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

/// 첫 장면의 소품. `tools/painted/opening.py`가 묶은 칸의 차례다.
#[derive(Clone, Copy)]
enum Piece {
    Shelf = 0,
    Desk = 1,
    Stamp = 2,
    Bricks = 3,
    Red = 4,
    Blue = 5,
    Lining = 6,
    Near = 7,
    Far = 8,
    Arm = 9,
}
/// 소품 하나. 가운데를 `at`에 두고 그 자리를 축으로 돌린다.
fn piece(kind: Piece, at: Vec2, size: Vec2, turn: f32, flip: bool) {
    thread_local! {
        static SHEET:Texture2D=Texture2D::from_file_with_format(include_bytes!("../../assets/painted/opening.png"),Some(ImageFormat::Png));
    }
    let i = kind as u8;
    SHEET.with(|sheet| {
        draw_texture_ex(
            sheet,
            at.x - size.x * 0.5,
            at.y - size.y * 0.5,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(
                    f32::from(i % 4) * 192.,
                    f32::from(i / 4) * 192.,
                    192.,
                    192.,
                )),
                dest_size: Some(size),
                rotation: turn,
                flip_x: flip,
                ..Default::default()
            },
        )
    });
}
/// 바닥에 드리운 그림자.
fn shade(x: f32, floor: f32, half: f32, a: f32) {
    for k in [1., 0.7] {
        let c = Color { a: a * 0.5, ..EDGE };
        draw_ellipse(x, floor, half * k, 6. * k, 0., c);
    }
}
/// 장갑 한 짝. `turn`이 0이면 겉, 1이면 뒤집은 안감이다. 꽃은 안감에만 있고, 짝끼리 똑같다.
/// 대화에서 확인하는 실물. 인도 동작과 같은 안감을 쓰고 도장은 실제 창구에서만 찍는다.
pub(crate) fn compare_pair(at: Vec2, open: bool) {
    for (side, cloth) in [(-1., Piece::Red), (1., Piece::Blue)] {
        piece(
            if open { Piece::Lining } else { cloth },
            at + vec2(side * 56., 0.),
            Vec2::splat(116.),
            0.,
            side < 0.,
        );
    }
}
fn mitten(p: Vec2, side: f32, cloth: Piece, turn: f32) {
    let wide = (turn * std::f32::consts::PI).cos().abs().max(0.12);
    let cloth = if turn > 0.5 { Piece::Lining } else { cloth };
    piece(cloth, p, vec2(46. * wide, 46.), 0., side < 0.);
}
/// 발이 `foot`에 놓인 나루. 길잡이가 오는 왼쪽을 본다.
fn courier(f: &Frame, foot: Vec2) {
    shade(foot.x, foot.y, 22., 0.8);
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
    } else if w.route.chapter != crate::station::Chapter::Dodge {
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
/// 신고할 나루가 화면에 드는 때. 집이 다 떨어진 뒤다.
const ARRIVES: u16 = crate::station::FILED - crate::opening::DOWN - 3;
/// 나루가 창구 앞에 와 선 때.
const STOPS: u16 = 178;
pub(super) fn counter(f: &Frame, home: Vec2) {
    use crate::opening::DESK;
    use crate::station::Chapter::*;
    let w = f.world;
    let r = &w.route;
    if r.chapter == Hook && !r.continuous {
        return;
    }
    let floor = home.y;
    if r.continuous {
        piece(
            Piece::Shelf,
            vec2(125., floor - 56.),
            Vec2::splat(112.),
            0.,
            false,
        );
        guest(f, home);
        if r.chapter == Filed && (w.player.body.mid() - 560.).abs() < 1100. {
            let age = laundry_age(f);
            if age >= SNAG {
                let k = unspool(f);
                let end = trail(age, k, floor);
                // 덧문을 베면 난간에 남은 줄은 늘어지고 빨래를 문 끝만 아치 쪽으로 당겨진다.
                let length = ((end.y - PIN.y) / 420.).min(1.);
                let bow = PIN.lerp(end, 0.59) - vec2(length * 96. * (1. - k), 0.);
                let mid = PIN.lerp(bow, 0.5) - vec2(length * 15., 0.);
                for (width, c) in [(4., EDGE), (1.8, LIGHT)] {
                    line(PIN, mid, width, c);
                    line(mid, bow, width, c);
                    line(bow, end, width, c);
                }
                peg(mid);
                peg(bow);
                if k == 0. {
                    washing(end, w.ticks as f32 + f.alpha);
                }
            }
        }
    }
    // 집이 떨어진 뒤에야 열린 대합실을 가로질러 창구로 달려온다.
    if r.chapter >= Filed && !(r.chapter == Filed && r.news > ARRIVES) {
        let away = if r.chapter == Filed {
            (f32::from(r.news.saturating_sub(STOPS)) - f.alpha).max(0.) / f32::from(ARRIVES - STOPS)
        } else {
            0.
        };
        let at = home.x + 70. + 235. * away;
        let bob = if away > 0. {
            4. * (at * 0.09).sin().abs()
        } else {
            0.
        };
        courier(f, vec2(at, floor - bob));
    }
    let x = if r.continuous { DESK } else { home.x - 83. };
    if !behind(f) {
        desk(f, vec2(x, floor));
    }
}
/// 길잡이가 아직 창구 안쪽에 있는가. 그동안은 창구가 몸을 가린다.
fn behind(f: &Frame) -> bool {
    let w = f.world;
    w.opening()
        .is_some_and(|o| o.beat == crate::opening::Beat::Match)
        && w.player.body.mid() < crate::opening::OUT
}
/// 몸 앞에 놓이는 창구.
pub(super) fn before(f: &Frame, home: Vec2) {
    if behind(f) {
        desk(f, vec2(crate::opening::DESK, home.y));
    }
}
/// 나루가 신고서에 그리는 집과 창구에 남겨 둔 그림은 같은 선이다.
type Strokes<const N: usize> = [(Vec2, Vec2); N];
pub(crate) fn report_sketch(c: Vec2, scale: f32) -> (Strokes<8>, Strokes<4>) {
    let at = |x: f32, y: f32| c + vec2(x, y) * scale;
    let house = [
        (at(-46., 36.), at(-46., -10.)),
        (at(-46., -10.), at(0., -40.)),
        (at(0., -40.), at(46., -10.)),
        (at(46., -10.), at(46., 36.)),
        (at(46., 36.), at(-46., 36.)),
        (at(24., -26.), at(24., -64.)),
        (at(24., -64.), at(38., -64.)),
        (at(38., -64.), at(38., -16.)),
    ];
    let window = [
        (at(-30., 2.), at(-4., 2.)),
        (at(-4., 2.), at(-4., 26.)),
        (at(-4., 26.), at(-30., 26.)),
        (at(-30., 26.), at(-30., 2.)),
    ];

    (house, window)
}
fn desk(f: &Frame, foot: Vec2) {
    shade(foot.x, foot.y, 54., 1.);
    piece(
        Piece::Desk,
        foot - vec2(0., 46.),
        Vec2::splat(92.),
        0.,
        false,
    );
    tag(foot - vec2(22., 21.));
    if f.world.report_filed() {
        // 선반 쪽 서류꽂이에 올려 둔다. 창의 점은 길잡이가 바로 앞에 서도 투구 위에 남는다.
        let c = foot + vec2(16., -88.);
        for (width, color) in [(8., EDGE), (4., WOOD)] {
            line(c + vec2(0., 14.), foot + vec2(16., -32.), width, color);
        }
        draw_rectangle(c.x - 21., c.y - 28., 42., 48., EDGE);
        draw_rectangle(
            c.x - 19.,
            c.y - 26.,
            38.,
            44.,
            color_u8!(243, 229, 198, 255),
        );
        line(c + vec2(-20., 19.), c + vec2(20., 19.), 3., WOOD);
        let (house, window) = report_sketch(c, 0.34);
        for (a, b) in house.into_iter().chain(window) {
            line(a, b, 2.3, EDGE);
        }
        draw_circle(c.x - 5.8, c.y + 5.4, 2.6, RED);
    }
    if let Some(o) = f.world.opening() {
        pairing(o, f.alpha, foot - vec2(0., 44.));
    }
}
/// 장갑을 찾으러 온 손님. 도장을 받으면 회랑의 계단으로 돌아간다.
fn guest(f: &Frame, home: Vec2) {
    use crate::opening::{Beat, GUEST};
    let Some(o) = f.world.opening() else {
        return;
    };
    let age = f32::from(o.age) + f.alpha;
    let gone = match o.beat {
        Beat::Walk | Beat::Match => 0.,
        Beat::Scarf => (age / 80.).min(1.),
        Beat::Pull => 1.,
    };
    if gone >= 1. {
        return;
    }
    let walk = (gone / 0.35).min(1.);
    let up = ((gone - 0.35) / 0.65).max(0.);
    let at = vec2(
        GUEST + o.aside + (home.x - GUEST) * walk,
        home.y - 26. * up - 3. * (gone * 28.).sin().abs(),
    );
    let size = 89. * (1. - 0.3 * up);
    if up == 0. {
        shade(at.x, home.y, 20., 0.8);
    }
    prop_to(
        12,
        at.x,
        at.y - size * 0.42,
        size,
        1. - up * up,
        true,
        WHITE,
    );
    if o.claim == crate::opening::Claim::Returned {
        for (side, cloth) in [(-1., Piece::Red), (1., Piece::Blue)] {
            piece(
                cloth,
                at + vec2(side * 17., -31.) * (size / 89.),
                Vec2::splat(19. * size / 89.),
                side * 0.3,
                side < 0.,
            );
        }
    }
}
/// 승강장 끝. 노란 선이 있고, 집이 지나간 자리는 부서져 있다.
fn platform(f: &Frame, floor: f32) {
    use crate::opening::{CUT, DOWN};
    use crate::station::{Chapter::*, FILED};
    const FROM: f32 = 232. + crate::opening::OFFSET;
    const HOLE: std::ops::Range<f32> =
        (322. + crate::opening::OFFSET)..(440. + crate::opening::OFFSET);
    const TO: f32 = 626. + crate::opening::OFFSET;
    let r = &f.world.route;
    let broken = match r.chapter {
        Search => false,
        Filed => FILED - r.news >= CUT + 22,
        Dodge | Echo | Hook => true,
    };
    let paint = |from: f32, to: f32| {
        draw_rectangle(from, floor - 1., to - from, 8., EDGE);
        draw_rectangle(from, floor, to - from, 6., color_u8!(232, 180, 58, 255));
        draw_rectangle(from, floor, to - from, 1.5, LIGHT);
        let mut x = from + 7.;
        while x < to - 4. {
            draw_rectangle(x, floor + 2.5, 5., 2., WOOD);
            x += 13.;
        }
    };
    // 계단이 놓인 자리는 비운다.
    if !broken {
        paint(FROM, HOLE.end);
        paint(562. + crate::opening::OFFSET, TO);
        return;
    }
    paint(FROM, HOLE.start - 6.);
    paint(562. + crate::opening::OFFSET, TO);
    // 끊긴 끝은 꺾여 매달린다.
    let end = vec2(HOLE.start - 6., floor + 3.);
    line(end, end + vec2(13., 11.), 8., EDGE);
    line(end, end + vec2(12., 10.), 5., color_u8!(232, 180, 58, 255));
    // 뜯긴 턱과 돌 속으로 번진 금. 깊이가 고르지 않은 한 줄로 이어, 가시로 보이지 않는다.
    let lip = [
        (0., 0.),
        (5., 9.),
        (17., 7.),
        (24., 13.),
        (41., 12.),
        (52., 8.),
        (63., 14.),
        (80., 11.),
        (92., 15.),
        (106., 8.),
        (118., 0.),
    ];
    for w in lip.windows(2) {
        let (a, b) = (vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1));
        let at = |p: Vec2| vec2(HOLE.start + p.x, floor - 1. + p.y);
        let (top_a, top_b) = (at(vec2(a.x, 0.)), at(vec2(b.x, 0.)));
        draw_triangle(top_a, top_b, at(a), EDGE);
        draw_triangle(top_b, at(b), at(a), EDGE);
        line(at(a), at(b), 1.5, color_u8!(108, 134, 156, 255));
    }
    for (x, path) in [
        (344., [(6., 24.), (-4., 41.), (5., 60.)]),
        (383., [(-7., 27.), (4., 46.), (-3., 71.)]),
        (418., [(5., 22.), (12., 38.), (6., 52.)]),
    ] {
        let x = x + crate::opening::OFFSET;
        let mut a = vec2(x, floor + 8.);
        for (i, (dx, dy)) in path.into_iter().enumerate() {
            let b = vec2(x + dx, floor + dy);
            line(a, b, 3.4 - i as f32, EDGE);
            a = b;
        }
    }
    piece(
        Piece::Bricks,
        vec2(337. + crate::opening::OFFSET, floor - 17.),
        Vec2::splat(40.),
        0.,
        false,
    );
    piece(
        Piece::Bricks,
        vec2(424. + crate::opening::OFFSET, floor - 13.),
        Vec2::splat(31.),
        0.,
        true,
    );
    // 바닥이 뜯긴 뒤 안개가 틈으로 솟아 굴뚝을 삼키고 흩어진다.
    if r.chapter == Filed && FILED - r.news < DOWN + 40 {
        let t = f32::from(FILED - r.news - CUT - 22) + f.alpha;
        let k = t / f32::from(DOWN + 40 - CUT - 22);
        let rise = (t / 15.).min(1.);
        for i in 0..7 {
            let u = i as f32 / 6.;
            let p = vec2(
                HOLE.start + 118. * u + (u - 0.5) * 68. * k,
                floor + 20. - (30. + 58. * k + 12. * (i as f32 * 2.1).sin()) * rise,
            );
            crate::hook::cloud(
                p,
                34. + 46. * k,
                floor + 36.,
                Color::new(0.75, 0.82, 0.88, 0.61 * rise * (1. - k)),
            );
        }
    }
}
/// 창구 위에서 장갑의 짝을 맞춘다. 손님 쪽을 먼저 뒤집고, 같은 꽃이 나오면 도장을 찍는다.
fn pairing(o: crate::opening::Opening, alpha: f32, top: Vec2) {
    use crate::opening::{Beat, STAMP, TURN};
    if o.beat == Beat::Walk
        && (o.speaking
            || matches!(
                o.claim,
                crate::opening::Claim::Asked | crate::opening::Claim::Paired
            ))
    {
        mitten(
            top + vec2(12., -24.),
            -1.,
            Piece::Red,
            ((f32::from(o.age) - 60.) / 24.).clamp(0., 1.),
        );
    }
    if o.beat != Beat::Match {
        return;
    }
    let age = f32::from(o.age) + alpha;

    // 맞대 보려고 가까이 모은다.
    let near = ((age - f32::from(TURN) - 30.) / 20.).clamp(0., 1.);
    for (side, cloth) in [(-1., Piece::Red), (1., Piece::Blue)] {
        let start = f32::from(TURN) - if side > 0. { 38. } else { 0. };
        let turn = ((age - start) / 22.).clamp(0., 1.);
        let lift = 24. + 7. * (turn * std::f32::consts::PI).sin();
        mitten(
            top + vec2(side * (27. - 8. * near), -lift),
            side,
            cloth,
            turn,
        );
    }
    let fall = age - f32::from(STAMP);
    if fall < -14. {
        return;
    }
    // 묵직한 도장이 내려와 찍고 들린다.
    let high = if fall < 0. {
        (fall / 14.).powi(2) * 70.
    } else {
        ((fall - 14.) / 14.).clamp(0., 1.).powi(2) * 90.
    };
    if fall > 14. {
        // 도장이 뜬 뒤에 찍힌 표가 보인다.
        let p = top + vec2(0., -12.);
        draw_rectangle(p.x - 19., p.y - 13., 38., 26., EDGE);
        draw_rectangle(
            p.x - 17.,
            p.y - 11.,
            34.,
            22.,
            color_u8!(246, 226, 188, 255),
        );
        draw_circle_lines(p.x, p.y, 8.5, 2.5, RED);
        line(p + vec2(-4., 0.), p + vec2(-1., 3.5), 2.5, RED);
        line(p + vec2(-1., 3.5), p + vec2(5., -4.), 2.5, RED);
    }
    let p = top - vec2(0., 28. + high);
    stamp(p);
}

pub(crate) fn stamp(p: Vec2) {
    draw_rectangle(p.x - 18., p.y + 18., 36., 4., RED);
    piece(Piece::Stamp, p, Vec2::splat(46.), 0., false);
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
pub(crate) fn prop(i: u8, x: f32, y: f32, size: f32, alpha: f32) {
    prop_to(i, x, y, size, alpha, false, WHITE);
}
thread_local! {
    static STREET:Texture2D=Texture2D::from_file_with_format(include_bytes!("../../assets/painted/concourse.png"),Some(ImageFormat::Png));
}
fn prop_to(i: u8, x: f32, y: f32, size: f32, alpha: f32, flip: bool, dye: Color) {
    STREET.with(|sheet| {
        draw_texture_ex(
            sheet,
            x - size * 0.5,
            y - size * 0.5,
            Color { a: alpha, ..dye },
            DrawTextureParams {
                source: Some(Rect::new(
                    f32::from(i % 4) * 192.,
                    f32::from(i / 4) * 192.,
                    192.,
                    192.,
                )),
                dest_size: Some(Vec2::splat(size)),
                flip_x: flip,
                ..Default::default()
            },
        )
    });
}
/// 집이 매달린 굵은 줄이 잘리는 때. 사고가 시작하고 지난 틱이다.
const CUT: f32 = crate::opening::CUT as f32;
/// 세탁소와 신호줄은 발판보다 한 층 뒤에 놓인다.
fn haul(o: crate::opening::Opening, floor: f32) -> [Vec2; 3] {
    let turn = crate::opening::strain(o.pull);
    let k = (-turn - 0.035) / 0.16;
    let at = |x, y| vec2(o.stood(), floor) + Vec2::from_angle(turn).rotate(vec2(x, y));
    [
        at(-7., -49.),
        at(-2. - 10. * k, -35. - 5. * k),
        at(25. - 10. * k, -48. + 4. * k),
    ]
}
/// 고정된 벽의 도르래와 집의 연결점. 당김을 멈춰도 줄과 집은 같은 위치에 남는다.
fn load_points(floor: f32, pull: f32) -> [Vec2; 3] {
    let wall = vec2(crate::opening::OFFSET + 576., floor - 190.);
    let hook = vec2(
        crate::opening::OFFSET + 455. - crate::opening::DRAG * pull + 82.,
        floor - 149.,
    );
    let bend = wall.lerp(hook, 0.52) + vec2(0., 26. * (1. - pull).powi(2));
    [wall, bend, hook]
}

/// 고정 테의 이를 벗어난 걸쇠와 하중을 받는 역 쪽 완충기.
/// 집의 이동과 똑같이 손을 놓으면 멈추고, 절단 후에는 역 쪽만 복귀한다.
fn brake_shift(pull: f32, age: f32) -> f32 {
    let load = ((pull - 0.55) / 0.45).clamp(0., 1.);
    let release = ((age - CUT) / 10.).clamp(0., 1.);
    14. * load * (1. - release).powi(2)
}
// 집의 맞춤쇠, 하중선의 잘린 끝과 창은 같은 낙하 궤적을 쓴다.
fn descent(fall: f32) -> Vec2 {
    vec2(48. * fall, 420. * fall * fall)
}

fn load_line(floor: f32, pull: f32, age: f32, fall: f32, (released, lit): (f32, bool)) {
    let [wall, bend, hook] = load_points(floor, pull);
    let shift = brake_shift(pull, age);
    let shoe = wall + vec2(-shift, 0.);
    let post = wall + vec2(44., 0.);
    // 황동 축은 역 기둥에 고정. 당겨진 완충기의 붉은 띠가 끊는 순간 사라진다.
    for (width, dye) in [(16., EDGE), (10., WOOD)] {
        line(post, shoe, width, dye);
        line(post - vec2(0., 19.), post + vec2(0., 21.), width, dye);
    }
    line(wall, shoe, 8., RED);
    for j in 1..=3 {
        let p = wall + vec2(10. * j as f32, 0.);
        line(p - vec2(0., 7.), p + vec2(0., 7.), 4., EDGE);
    }
    // 풀린 걸쇠 아래로 집과 함께 미끄러지는 톱니. 바닥과 닿지 않는 세로 고정부.
    if hook.y + descent(fall).y < floor {
        let moving = hook + descent(fall);
        for j in 0..3 {
            let mut p = moving + vec2(4., 16. + 10. * j as f32);
            // 걸쇠가 밀릴 때 이 하나가 들렸다가 절단 충격으로 빠진다.
            if j == 0 {
                p.y -= shift;
                if age >= CUT {
                    let t = age - CUT;
                    p = hook + vec2(4. + 2.2 * t, 2. - 3. * t + 0.24 * t * t);
                }
            }
            line(p, p + vec2(11., -3.), 7., EDGE);
            line(p, p + vec2(10., -3.), 3., WOOD);
        }
    }
    let catch = wall + vec2(0., 66.);
    let tip = catch + vec2(-30. + 25. * released, -5. - 26. * released);
    // 마지막 박자에 받침이 내려가고 톱니 밑의 빈틈이 남는다.
    let seat = catch + vec2(-33., 18. + 27. * released);
    for (width, c) in [(13., EDGE), (7., WOOD)] {
        line(seat - vec2(16., 0.), seat + vec2(16., 0.), width, c);
        line(seat + vec2(16., 0.), catch, width, c);
    }
    // 기둥은 배경, 받침과 리벳만 충돌면 바로 아래 앞쪽에 놓는다.
    let base = vec2(post.x - brake_shift(pull, 0.), floor);
    line(post, base, 12., EDGE);
    line(post, base, 6., WOOD);
    for (width, dye) in [(12., EDGE), (7., WOOD)] {
        line(post, catch, width, dye);
        line(catch, tip, width, dye);
    }
    line(tip, tip + vec2(-7., 3.), 5., LIGHT);
    // 목도리 줄과 달리 이 줄은 역의 완충기를 당긴다. 절단점은
    // 두 끝이 공유하다가 역 쪽만 튕겨 돌아가고 반대쪽은 집을 따른다.
    let section = |a, b| {
        line(a, b, 10., EDGE);
        line(a, b, 6., WOOD);
        line(a, b, 2. + 2. * shift / 14., LIGHT);
    };
    let release = ((age - CUT) / 12.).clamp(0., 1.);
    let snap = 1. - (1. - release).powi(3);
    let recoil = vec2(22., -34.) * (4. * release * (1. - release));
    section(shoe, bend.lerp(wall + vec2(-13., 57.), snap) + recoil);
    let moving = hook + descent(fall);
    if moving.y < floor + 12. {
        section(
            moving,
            moving + (bend - hook).lerp(vec2(28., -8.), snap) - recoil,
        );
    }
    let rivet = |p: Vec2| {
        draw_circle(p.x, p.y, 8., EDGE);
        draw_circle(p.x, p.y, 5., WOOD);
        draw_circle(p.x, p.y, 2., LIGHT);
    };
    rivet(shoe);
    rivet(catch);
    if lit {
        draw_circle(catch.x, catch.y, 8., LINEN);
        draw_circle_lines(catch.x, catch.y, 13., 3., LIGHT);
    }
    if moving.y < floor + 8. {
        rivet(moving);
    }
    if age < CUT + 40. && pull >= 1. {
        shears(bend, age);
    }
}

fn laundry_age(f: &Frame) -> f32 {
    use crate::station::{Chapter::*, FILED};
    let r = &f.world.route;
    match r.chapter {
        Search => 0.,
        Filed => f32::from(FILED - r.news) + f.alpha,
        _ => f32::from(FILED),
    }
}
// 단의 옷은 창 안에 남는다. 난간에 물린 빨랫줄에서 집게 하나가 아래 덧문까지 미끄러진다.
const SNAG: f32 = CUT + 22.;
const SLIDE: f32 = 40.;
const PIN: Vec2 = vec2(crate::opening::OFFSET + 340., crate::opening::GALLERY - 7.);
fn unspool(f: &Frame) -> f32 {
    if f.world.route.chapter >= crate::station::Chapter::Dodge {
        1.
    } else if f.world.bricked() || f.world.telling() {
        0.
    } else {
        ((f.world.route.unspool as f32 + f.alpha) / 36.).min(1.)
    }
}
fn shutter(floor: f32, k: f32) -> Vec2 {
    vec2(637. + 180. * k, floor - 82. - 42. * k)
}
fn trail(age: f32, k: f32, floor: f32) -> Vec2 {
    let t = ((age - SNAG) / SLIDE).clamp(0., 1.);
    let drop = t * t;
    let end =
        PIN.lerp(shutter(floor, 0.), drop) - vec2(85. * (drop * std::f32::consts::PI).sin(), 0.);
    end - vec2(87. * k + 55. * (k * std::f32::consts::PI).sin(), -18. * k)
}
fn peg(at: Vec2) {
    for (width, c) in [(9., EDGE), (5., WOOD), (2., LIGHT)] {
        line(at + vec2(4., -8.), at + vec2(-4., 11.), width, c);
    }
}
fn washing(at: Vec2, time: f32) {
    caught(at, 42., time);
    peg(at);
}

/// 빗장 너머에 남은 옷과 같은 두 땀. 플레이 안내를 꺼도 사건의 흔적은 남는다.
pub(super) fn caught(at: Vec2, length: f32, time: f32) {
    let tip = at + vec2(length, -length * 0.34 + 4. * (time * 0.08).sin());
    let fold = at.lerp(tip, 0.52) + vec2(0., 4.);
    for (width, c) in [(16., EDGE), (12., LINEN)] {
        line(at, fold, width, c);
        line(fold, tip, width, c);
    }
    let d = (tip - fold).normalize();
    for n in [5., 11.] {
        let p = tip - d * n;
        line(p - d.perp() * 6., p + d.perp() * 6., 4., WOOD);
        line(p - d.perp() * 6., p + d.perp() * 6., 2.5, WHITE);
    }
}

fn laundry(f: &Frame, floor: f32, view: Rect) {
    use crate::opening::{Beat, DRAG, SCARF};
    let r = &f.world.route;
    let open = f.world.opening();
    let age = laundry_age(f);
    let time = f.world.ticks as f32 + f.alpha;
    let pull = open.map_or(1., |o| o.pull);
    let fall = ((age - CUT) / f32::from(crate::opening::DOWN - crate::opening::CUT)).clamp(0., 1.);
    let start = vec2(crate::opening::OFFSET + 138., floor - 133.);
    let rub = if open.is_some_and(|o| o.beat == Beat::Pull) && f.world.player.vx != 0. {
        1.5 * (time * 1.9).sin()
    } else {
        0.
    };
    let shift = descent(fall);
    let x = crate::opening::OFFSET + 455. - DRAG * pull + shift.x;
    let y = floor - 105. + shift.y + rub;
    line(start, start + vec2(0., 133.), 6., EDGE);
    if !open.is_some_and(|o| matches!(o.beat, Beat::Walk | Beat::Match)) {
        let board = vec2(crate::opening::OFFSET + 240., floor - 178.);
        line(board, board + vec2(0., 70.), 5., EDGE);
        delay(board, if age < 60. { 1 } else { 2 });
    }
    // 갑판 아래 홍예의 구멍으로 집이 다시 나타나지 않게 한다.
    // 카메라가 흔들릴 때도 화면의 같은 지점이 아닌 실제 갑판선에서 가린다.
    let sinking = fall > 0. && fall < 1.;
    if sinking {
        let height = screen_height() * screen_dpi_scale();
        let edge = ((floor - view.y) / view.h).clamp(0., 1.);
        let width = screen_width() * screen_dpi_scale();
        unsafe { get_internal_gl() }.quad_gl.scissor(Some((
            0,
            0,
            width.round() as i32,
            (height * edge).ceil() as i32,
        )));
    }
    if y - 162. < floor {
        if fall == 0. {
            shade(x, floor, 75., 0.58);
        }
        // 오른쪽 맞춤쇠만 역 하중선에 닿는다. 왼쪽 도르래는 창틀에 남는다.
        line(vec2(x + 64., y - 44.), vec2(x + 82., y - 44.), 13., EDGE);
        let here = !open.is_some_and(|o| matches!(o.beat, Beat::Walk | Beat::Match));
        keeper(vec2(x - 4., y + 14.), time, pull, fall, here);
    }
    if r.continuous {
        load_line(
            floor,
            pull,
            age,
            fall,
            crate::opening::latch_motion(open, f.alpha),
        );
    }
    if sinking {
        unsafe { get_internal_gl() }.quad_gl.scissor(None);
    }
    // 빨랫줄. 당기는 동안에는 손에서 창까지 팽팽하고, 잘리면 창구 쪽에 늘어진다.
    let window = vec2(x - 52., y - 34.);
    let slack = |a: Vec2, b: Vec2, sag: f32| {
        let mid = a.lerp(b, 0.5) + vec2(0., sag);
        line(a, mid, 2., LIGHT);
        line(mid, b, 2., LIGHT);
    };
    if age < SNAG {
        let tip = window + vec2(5., 74.);
        line(window, tip, 2., LIGHT);
        let t = ((age - CUT) / (SNAG - CUT)).clamp(0., 1.);
        washing(tip.lerp(PIN, t * t), time);
    }
    if open.is_some() || age < 65. {
        // 가는 줄의 도르래는 굵은 하중선보다 작고, 당긴 거리로만 돈다.
        draw_circle(window.x, window.y, 10., EDGE);
        draw_circle_lines(window.x, window.y, 9., 3., LIGHT);
        let spoke = Vec2::from_angle(pull * 11.) * 6.;
        line(window - spoke, window + spoke, 2.5, WOOD);
    }
    let sway = 5. * (time * 0.07).sin();
    match open {
        Some(o) if o.beat == Beat::Pull => {
            let hand = haul(o, floor)[2];
            slack(start, hand, 26.);
            slack(hand, window, 4. * (1. - o.pull));
            scarf(hand, 3. * (o.pull * 12.).sin());
        }
        Some(o) => {
            slack(start, window, 18.);
            if o.beat == Beat::Scarf {
                // 창가에서 이쪽으로 밀려와 멎는다.
                let k = ((f32::from(o.age) + f.alpha) / 45.).clamp(0., 1.);
                let k = 1. - (1. - k).powi(3);
                let at =
                    (SCARF + (window.x - 20. - SCARF) * (1. - k) - start.x) / (window.x - start.x);
                let p = start.lerp(window, at) + vec2(0., 36. * at.min(1. - at));
                scarf(p, sway);
            }
        }
        None if age < 65. => {
            let snag = haul(r.opening, floor)[2];
            slack(start, snag, 14.);
            slack(snag, window, 2. + fall * 18.);
            scarf(snag, 3. * 12_f32.sin());
        }
        None => {
            let end = start + vec2(15. + 10. * (age * 0.1).sin(), 102.);
            slack(start, end, 0.);
        }
    }
}
/// 빨랫줄에 집게로 걸린 붉은 목도리.
fn scarf(p: Vec2, sway: f32) {
    // 줄에 접어 널었다. 뒤로 넘어간 자락은 짧고 어둡고, 앞자락은 길고 끝에 술이 있다.
    let cloth = color_u8!(201, 37, 38, 255);
    let back = color_u8!(128, 24, 34, 255);
    for (x, long, wide, c) in [(8., 34., 13., back), (-4., 50., 17., cloth)] {
        let top = p + vec2(x, -1.);
        let mid = top + vec2(sway * 0.3, long * 0.55);
        let low = top + vec2(sway, long);
        for (w, c) in [(wide + 4., EDGE), (wide, c)] {
            line(top, mid, w, c);
            line(mid, low + vec2(0., if w > wide { 2. } else { 0. }), w, c);
            draw_circle(mid.x, mid.y, w * 0.5, c);
        }
        for k in [-0.36, 0., 0.36] {
            let at = low + vec2(k * wide, 0.);
            line(at, at + vec2(sway * 0.3, 6.), 2.5, c);
        }
        let band = low - vec2(sway * 0.15, 7.);
        line(
            band - vec2(wide * 0.5, 0.),
            band + vec2(wide * 0.5, 0.),
            3.,
            LINEN,
        );
        line(
            top + vec2(wide * 0.2, 4.),
            mid + vec2(wide * 0.2, 4.),
            2.,
            back,
        );
    }
    line(p + vec2(-12., -2.), p + vec2(14., -2.), 6., EDGE);
    line(p + vec2(-11., -2.), p + vec2(13., -2.), 3., cloth);
    draw_rectangle(p.x - 3., p.y - 9., 6., 14., EDGE);
    draw_rectangle(p.x - 1.5, p.y - 8., 3., 12., WOOD);
}
pub(crate) fn laundry_window(at: Vec2, time: f32) {
    keeper(at, time, 0., 0., true);
}

thread_local! {
    static HOUSE: Texture2D = Texture2D::from_file_with_format(
        include_bytes!("../../assets/painted/laundry.png"), Some(ImageFormat::Png));
}
// 원화의 열린 창 왼쪽 위 (48,84)를 단의 작업 공간에 맞춘다.
fn facade(at: Vec2) {
    HOUSE.with(|tex| draw_texture(tex, at.x - 92., at.y - 176., WHITE));
}

/// 불 켜진 창 안의 단. 집이 끌려오면 창틀을 붙들고, 떨어질 때는 두 팔을 든다.
fn keeper(at: Vec2, time: f32, pull: f32, fall: f32, called: bool) {
    facade(at);
    let (left, top) = (at.x - 44., at.y - 92.);
    // 단이 부르기 전에도 작업자는 보이되, 수거 창구 등은 장갑을 인도한 뒤 켜진다.
    let (base, pane, lamp) = if called {
        (
            color_u8!(149, 93, 61, 255),
            color_u8!(197, 137, 80, 255),
            color_u8!(250, 206, 133, 255),
        )
    } else {
        (
            color_u8!(62, 75, 82, 255),
            color_u8!(90, 113, 122, 255),
            color_u8!(148, 158, 146, 255),
        )
    };
    draw_rectangle(left, top, 88., 92., base);
    draw_rectangle(left, top, 88., 60., pane);
    draw_circle(at.x + 14., at.y - 40., 32., lamp);
    let dark = color_u8!(36, 24, 34, 255);
    let sway = (time * 0.05).sin() * 1.5
        + if pull > 0. && fall == 0. {
            (time * 0.9).sin()
        } else {
            0.
        };
    let head = vec2(at.x + 24. + sway, at.y - 41.);
    // 머릿수건의 매듭이 뒤로 삐친다.
    draw_circle(head.x, head.y, 9., dark);
    draw_circle(head.x + 9., head.y - 6., 4.5, dark);
    line(head + vec2(8., -5.), head + vec2(17., 0.), 3.5, dark);
    let neck = head + vec2(0., 13.);
    draw_ellipse(neck.x, neck.y + 9., 14., 11., 0., dark);
    draw_rectangle(neck.x - 14., neck.y + 9., 28., 19., dark);
    let up = if fall > 0. { 1. } else { pull * 0.55 };
    for side in [-1., 1.] {
        // 창틀 밖으로는 나가지 않는다.
        let inside = |p: Vec2| vec2(p.x.min(left + 83.), p.y);
        let from = neck + vec2(12. * side, 5.);
        let elbow = inside(from + vec2(9. * side, 11. - 14. * up));
        let hand = inside(elbow + vec2(5. * side, 10. - 27. * up));
        line(from, elbow, 7., dark);
        line(elbow, hand, 6., dark);
        draw_circle(elbow.x, elbow.y, 3.5, dark);
        draw_circle(hand.x, hand.y, 4., dark);
    }
    // 단의 소매는 창 안에서 팔과 함께 내려간다.
    {
        let cloth = vec2(at.x - 14., at.y - 46. - 7. * (time * 0.08).sin());
        let cloth = cloth.lerp(at - vec2(9., 58.), (fall * 10.).min(1.));
        sleeve(cloth, 2. * (time * 0.08).cos());
        line(neck - vec2(10., -6.), cloth, 6., dark);
    }
    for dy in [0., 92.] {
        line(vec2(left, top + dy), vec2(left + 88., top + dy), 7., EDGE);
        line(vec2(left, top + dy), vec2(left + 88., top + dy), 3., WOOD);
    }
    // 창살.
    line(vec2(left + 88., top), vec2(left + 88., at.y), 4., EDGE);
    line(vec2(left, top), vec2(left, at.y), 4., EDGE);
}
/// 화면 귀퉁이에서 들어온 황동 손가락 둘이 굵은 줄을 집어 자르고 물러난다.
fn shears(at: Vec2, age: f32) {
    /// 원화의 못에서 손가락 끝, 팔꿈치까지.
    const REACH: f32 = 60.;
    const LINK: f32 = 66.;
    /// 원화가 놓인 각도.
    const FINGER: f32 = -2.12;
    const FOREARM: f32 = 1.91;
    let k = if age < CUT {
        1. - (1. - (age / 34.).min(1.)).powi(3)
    } else {
        1. - ((age - CUT - 6.) / 26.).clamp(0., 1.).powi(2)
    };
    let shut = ((age - CUT + 6.) / 6.).clamp(0., 1.);
    let (big, aim, arm) = (1.7, 2.5_f32, -0.72_f32);
    let size = Vec2::splat(192. * big);
    let palm = at - Vec2::from_angle(aim) * REACH * big + vec2(260., -230.) * (1. - k);
    let elbow = palm + Vec2::from_angle(arm) * LINK * big;
    piece(Piece::Arm, elbow, size, arm - FOREARM, false);
    piece(Piece::Arm, palm, size, arm - FOREARM, false);
    let open = 0.26 * (1. - shut) - 0.1 * shut;
    piece(Piece::Far, palm, size, aim - FINGER + open, false);
    piece(Piece::Near, palm, size, aim - FINGER - open, false);
    if (0. ..7.).contains(&(age - CUT)) {
        for i in 0..6 {
            let d = Vec2::from_angle(i as f32 * 1.05 + 0.3);
            let r = 6. + 5. * (age - CUT);
            line(at + d * r, at + d * (r + 12.), 3., LIGHT);
        }
    }
}
/// 지연 전광판. 시계와 숫자 한 자리만 있다.
fn delay(at: Vec2, minutes: u8) {
    draw_rectangle(at.x - 35., at.y - 17., 70., 34., EDGE);
    draw_rectangle(at.x - 32., at.y - 14., 64., 28., TEAL);
    let c = at - vec2(15., 0.);
    draw_circle_lines(c.x, c.y, 9., 2., LIGHT);
    line(c, c - vec2(0., 6.), 2., LIGHT);
    line(c, c + vec2(4., 2.), 2., LIGHT);
    line(at + vec2(1., 0.), at + vec2(9., 0.), 2.5, LIGHT);
    line(at + vec2(5., -4.), at + vec2(5., 4.), 2.5, LIGHT);
    let q = |x: f32, y: f32| at + vec2(15. + x * 9., y * 9.);
    let strokes: &[(Vec2, Vec2)] = &match minutes {
        1 => vec![(q(0.6, -1.), q(0.6, 1.)), (q(0.6, -1.), q(0.1, -0.5))],
        _ => vec![
            (q(0., -1.), q(1., -1.)),
            (q(1., -1.), q(1., 0.)),
            (q(1., 0.), q(0., 0.)),
            (q(0., 0.), q(0., 1.)),
            (q(0., 1.), q(1., 1.)),
        ],
    };
    for (a, b) in strokes {
        line(*a, *b, 3., LIGHT);
    }
}
/// 빗장이 선 자리. 벽 앞에 다 보인다.
const LATCH: f32 = 2495.;
pub(super) fn district(f: &Frame, left: Vec2, size: Vec2) {
    use crate::station::{GAP, LENDER, PIPE, SENSOR};
    let w = f.world;
    let floor = w.line.map.start.y;
    let near = |x: f32| (left.x - 250. ..left.x + size.x + 250.).contains(&x);
    if w.opening()
        .is_some_and(|o| o.beat == crate::opening::Beat::Walk)
    {
        // 승강장 끝의 끊어진 노란 선과 아래층의 불빛이 내려가는 길을 잇는다.
        for (x, y, dir) in [(620., crate::opening::PLATFORM, -1.), (180., 1680., 1.)] {
            for i in 0..6 {
                let at = x + dir * i as f32 * 34.;
                draw_rectangle(at - 12., y - 3., 24., 3., LIGHT);
            }
            let lamp = vec2(x, y - 88.);
            line(lamp, vec2(x, y), 4., EDGE);
            for radius in [35., 23., 12.] {
                draw_circle(x, lamp.y, radius, Color { a: 0.09, ..LIGHT });
            }
            draw_circle(x, lamp.y, 7., LIGHT);
        }
    }
    if near(crate::opening::BASKET) && w.route.continuous {
        // 동쪽 짐칸의 수하물. 집이 떨어진 뒤에도 같은 자리에 남는다.
        let floor = crate::opening::DOCK;
        let bin = vec2(crate::opening::BASKET, floor);
        shade(bin.x, floor, 30., 0.8);
        if let Some(o) = w.opening().filter(|o| o.beat == crate::opening::Beat::Walk) {
            if !o.claim.has_blue() {
                // 하역기 앞에서만 파란 손끝을 본다. 안감은 직접 조사해 확인한다.
                let feet = w.seen_body(f.alpha);
                let above = ((floor - feet.bottom()) / 120.).clamp(0., 1.);
                let approach = ((feet.mid() - (bin.x - 400.)) / 200.).clamp(0., 1.);
                mitten(
                    bin - vec2(56., 61. + 14. * above * approach),
                    1.,
                    Piece::Blue,
                    0.,
                );
            } else if !o.speaking && o.age < 180 && (w.player.body.mid() - bin.x).abs() < 80. {
                mitten(
                    bin - vec2(42., 86.),
                    1.,
                    Piece::Blue,
                    (o.age as f32 / 22.).min(1.),
                );
            }
        }
        for (y, width) in [(8., 48.), (17., 52.), (26., 56.)] {
            line(
                bin + vec2(-width / 2., -y),
                bin + vec2(width / 2., -y),
                10.,
                EDGE,
            );
            line(
                bin + vec2(-width / 2., -y),
                bin + vec2(width / 2., -y),
                7.,
                WOOD,
            );
        }
        tag(bin - vec2(0., 15.));
    }
    if near(650.) && left.y < 1850. {
        laundry(
            f,
            crate::opening::GALLERY,
            Rect::new(left.x, left.y, size.x, size.y),
        );
    }
    let time = w.ticks as f32 + f.alpha;
    if w.route.side_paths() {
        // 종이 운반대를 올린 뒤 남은 빨래집게와 천. 재진입해도 줄의 끝은 권양기에 남는다.
        if near(1550.) {
            let pulley = vec2(1396., 1920.);
            let peg = vec2(crate::station::CHIME - 48., 1960.);
            let bend = pulley.lerp(peg, 0.5) + vec2(0., 24.);
            for (width, c) in [(4., EDGE), (1.6, WOOD)] {
                line(pulley, bend, width, c);
                line(bend, peg, width, c);
            }
            for (i, point) in [bend.lerp(peg, 0.86), bend, pulley.lerp(bend, 0.13)]
                .into_iter()
                .enumerate()
            {
                let tip = point + vec2(-4., 10.);
                if i != 1 {
                    caught(tip, -34., time + i as f32 * 7.);
                }
                for (width, c) in [(8., EDGE), (4., LIGHT)] {
                    line(point + vec2(3., -6.), tip, width, c);
                }
            }
        }
        if near(1160.) {
            let finds = w.route.finds;
            prop(17, 1180., 1900., 120., 1.);
            if !finds.chart {
                prop(18, 1300., 1927., 96., 1.);
            }
        }
        if near(2760.) {
            prop(15, 2760., 2025., 64., 1.);
        }
    }
    if near(1060.) {
        prop_to(
            14,
            1100.,
            floor - 129.,
            260.,
            0.85,
            false,
            color_u8!(176, 194, 206, 255),
        );
    }
    if near(1000.) && left.y + size.y > 2150. {
        // 같은 종이 길이 인쇄기에서 서쪽 발권대로 이어진다. 손잡이를 당긴 뒤에만 표가 나온다.
        let press = crate::station::PRESS;
        let out = w.route.finds.ticket;
        let a = press - vec2(0., 64.);
        let b = vec2(1152., a.y);
        let fold = a.lerp(b, 0.5) + vec2(0., 16.);
        for (width, c) in [(13., EDGE), (8., color_u8!(187, 159, 126, 255))] {
            line(a, fold, width, c);
            line(fold, b, width, c);
        }
        for (i, (from, to)) in [(a, fold), (fold, b)].into_iter().enumerate() {
            for j in 0..4 {
                let n = (j as f32 + 0.4) / 4.;
                let q = from.lerp(to, n);
                line(q - vec2(0., 3.), q + vec2(0., 3.), 2., WOOD);
            }
            if i == 0 {
                draw_circle(to.x, to.y + 5., 7., EDGE);
                draw_circle(to.x, to.y + 5., 3., WOOD);
            }
        }
        prop(19, 1190., 2225., 115., 0.85);
        prop_to(18, LEVER.x, LEVER.y, LEVER_SIZE, 1., out, WHITE);
        if out {
            tag(a - vec2(25., 0.));
        }
    }
    if near(850.) && !w.route.finds.transfer && laundry_age(f) >= SNAG + SLIDE {
        // 덧문에 물려 있던 줄의 풀린 끝이 먼저 보이고, 다음 아치에 같은 두 땀이 걸려 있다.
        let k = unspool(f);
        let slack: f32 = if w.route.shortcut {
            15.
        } else if w.route.side_paths() {
            -14.
        } else {
            0.
        };
        let arch = vec2(1072., floor - 181. + slack.max(0.));
        let loose = shutter(floor, k);
        let bend = vec2(900., floor - 90. - k * 19. + slack);
        for (width, c) in [(5., EDGE), (2., LIGHT)] {
            line(loose, bend, width, c);
            line(bend, arch, width, c);
        }
        if k > 0. {
            washing(loose, time);
        }
    }
    if near(1060.) {
        if w.route.side_paths() && w.route.finds.ticket && w.route.finds.chart {
            prop(17, 1135., 2043., 70., 1.);
        }
        let post = vec2(1040., floor - 216.);
        if w.route.finds.transfer {
            tag(vec2(1090., floor - 94.));
            for dx in [30., 35.] {
                line(post + vec2(dx, 0.), post + vec2(dx - 3., 24.), 2., WHITE);
            }
        } else {
            let knot = post + vec2(32., if w.route.shortcut { 50. } else { 35. });
            line(post + vec2(32., 0.), knot, 3., LIGHT);
            line(knot, knot + vec2(20., 16.), 2., LIGHT);
            sleeve(knot + vec2(-12., 6.), 6. * (time * 0.05).sin());
            tag(knot + vec2(20., 16.));
            if w.route.bell.is_some() {
                draw_circle_lines(
                    1092.,
                    knot.y + 16.,
                    16. + (time * 0.12).sin() * 3.,
                    2.,
                    LIGHT,
                );
            }
        }
        prop(8, 1195., floor - 101., 74., 1.);
        for i in 0..5 {
            if w.route.side_paths() && i >= 3 {
                continue;
            }
            let x = 1040. + i as f32 * 64.;
            draw_rectangle(x, floor - 10., 61., 9., TEAL);
            draw_rectangle(x + 4., floor - 10., 53., 2., LIGHT);
        }
    }
    if near(PIPE.x) {
        if !w.route.gate {
            prop(
                10,
                if w.route.side_paths() { 1360. } else { 1310. },
                floor - 45.,
                96.,
                1.,
            );
        }
        prop(13, 1468., floor - 14., 88., 1.);
        jet(f, PIPE);
    }
    // 모루가 젖은 장부를 펼치는 직물층은 종의 동쪽 위, 지도는 검표 전 거리.
    // 서로 다른 층에서만 해당 증언을 듣는다.
    let stall = crate::station::MAP_STALL;
    if near(stall.x) {
        let x = stall.x;
        for post in [x - 76., x + 76.] {
            line(vec2(post, 1900.), vec2(post, stall.y), 4., EDGE);
        }
        prop(5, x, stall.y - 148., 190., 1.);
        prop(6, x - 42., stall.y - 30., 90., 1.);
        if w.route.side_paths() {
            prop_to(16, x + 56., stall.y - 50., 106., 1., true, WHITE);
            prop(17, x - 42., stall.y - 68., 52., 1.);
        }
    }
    let shop = crate::station::FABRIC;
    if near(shop.x) {
        prop(2, shop.x - 48., shop.y - 36., 92., 1.);
        prop(11, shop.x + 44., shop.y - 47., 112., 1.);
        prop(3, shop.x - 21., shop.y - 20., 80., 1.);
        if w.route.side_paths() {
            let page = shop + vec2(-21., -44.);
            draw_rectangle(page.x - 19., page.y - 14., 38., 18., EDGE);
            draw_rectangle(page.x - 16., page.y - 11., 32., 12., LINEN);
            draw_circle(page.x + 7., page.y - 6., 4.5, RED);
            line(page - vec2(1., 4.), page + vec2(16., -5.), 2., WHITE);
            let drop = (time / 96.).fract();
            draw_ellipse(
                page.x - 9.,
                page.y - 75. + drop * drop * 62.,
                2.3,
                4.,
                0.,
                SKYBLUE,
            );
        }
    }
    if near(LENDER) || near(GAP.end as f32 * TILE) {
        loan(f, floor);
    }
    if !w.route.ability && near(SENSOR.mid()) {
        if !w.route.gate {
            tag(vec2(SENSOR.mid(), floor - 32.));
        }
        draw_rectangle(SENSOR.x, floor - 5., SENSOR.w, 5., LIGHT);
    } else if near(SENSOR.mid()) {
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
                vec2(LATCH, floor - 7.),
                vec2(LATCH, floor - 230.),
                5.,
                color,
            );
            // 울리는 종으로 보이지 않게, 발판의 무늬와 같은 자물쇠를 단다.
            draw_poly(LATCH, floor - 118., 4, 17., 0., EDGE);
            draw_poly_lines(LATCH, floor - 118., 4, 15., 0., 3., color);
        }
    }
}
/// 끊긴 자리에서 갈고리를 빌려주는 올과, 톡 쏘아 걸 기둥의 표시.
fn loan(f: &Frame, floor: f32) {
    use crate::station::{Chapter, Hoist, GAP, LANDED, LENDER, OPENED};
    let r = &f.world.route;
    if !r.ability || !r.gate || r.chapter != Chapter::Echo {
        return;
    }
    // 빗장이 열리면 위에서 줄을 타고 내려온다. 아직 움직이는 잔상과 겹치지 않는다.
    let left = f32::from(r.news.saturating_sub(LANDED)) - f.alpha;
    let high = if r.lending() {
        420. * (left / f32::from(OPENED - LANDED)).clamp(0., 1.).powi(2)
    } else {
        0.
    };
    let hand = vec2(LENDER + 14., floor - 58. - high);
    if high > 0. {
        line(hand, vec2(hand.x, floor - 900.), 5., EDGE);
        line(hand, vec2(hand.x, floor - 900.), 2.5, LIGHT);
    }
    prop(10, LENDER, floor - 45. - high, 96., 1.);
    // 감아올리는 줄. 턱을 돌아 몸에 닿는다.
    if let Some(side) = r.hoist {
        let b = f.world.seen_body(f.alpha);
        let body = vec2(b.mid(), b.y + 14.);
        let (from, lip) = match side {
            Hoist::Back => (hand, vec2(GAP.start as f32 * TILE + 4., floor - 6.)),
            Hoist::Over => {
                let post = vec2(GAP.end as f32 * TILE, floor - 40.);
                (post, post)
            }
        };
        // 턱 위로 올라선 뒤에는 곧게 당긴다.
        let bend = if body.y < lip.y { from } else { lip };
        for (w, c) in [(5., EDGE), (2.5, LIGHT)] {
            line(from, bend, w, c);
            line(bend, body, w, c);
        }
    }
    if r.lending() && r.news <= LANDED {
        let push = 5. * (f.world.ticks as f32 * 0.09).sin();
        let face = vec2(GAP.end as f32 * TILE, floor - 40.);
        draw_circle_lines(face.x, face.y, 17. + push, 3., LIGHT);
        dart(face - vec2(32. + push, 0.), Vec2::X, 1.);
        dart(face - vec2(60. + push, 0.), Vec2::X, 0.6);
    }
}
/// 기둥을 지나는 동안 발과 목도리가 서로 다른 시각에 가려진다.
// 발권대는 종이 띠 왼쪽 끝에 고정한다. 작동 전에는 손잡이 끝만 길잡이 앞으로 나온다.
const LEVER: Vec2 = vec2(crate::station::PRESS.x - 20., crate::station::PRESS.y - 52.);
const LEVER_SIZE: f32 = 148.;
pub(super) fn foreground(f: &Frame) {
    let body = f.world.seen_body(f.alpha);
    if !f.world.route.finds.ticket
        && (body.mid() - LEVER.x).abs() < 59.
        && (body.bottom() - LEVER.y).abs() < 70.
    {
        // 18번 셀의 손잡이와 황동 목 부분. 몸통, 기어, 받침은 뒤에 남긴다.
        let k = LEVER_SIZE / 192.;
        STREET.with(|tex| {
            draw_texture_ex(
                tex,
                LEVER.x - 31. * k,
                LEVER.y - 30. * k,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(384. + 65., 768. + 66., 24., 23.)),
                    dest_size: Some(vec2(24., 23.) * k),
                    ..Default::default()
                },
            )
        });
    }
    platform(f, crate::opening::GALLERY);
    if f.world.route.chapter == crate::station::Chapter::Filed && laundry_age(f) >= SNAG {
        let p = PIN - vec2(0., 7.);
        let tail = p + vec2(27., -17. + 4. * (f.world.ticks as f32 * 0.09).sin());
        line(p, tail, 10., EDGE);
        line(p, tail, 6., LINEN);
        peg(PIN);
    }
    // 절단 뒤 완충기만 되돌아오고 역 바닥은 마지막 위치에서 멎는다.
    if f.world.route.chapter <= crate::station::Chapter::Filed {
        let floor = crate::opening::GALLERY;
        let pull = f.world.opening().map_or(1., |o| o.pull);
        let x = load_points(floor, pull)[0].x + 44.;
        let at = vec2(x - brake_shift(pull, 0.), floor + 15.);
        draw_rectangle(x - 54., floor + 2., 74., 25., EDGE);
        draw_rectangle(at.x - 36., at.y - 9., 52., 18., WOOD);
        draw_rectangle(at.x - 36., at.y - 9., 52., 3., LIGHT);
        for dx in [-28., -10., 8.] {
            draw_circle(at.x + dx, at.y, 5., EDGE);
            draw_circle(at.x + dx, at.y, 3., LIGHT);
        }
    }

    if let Some(o) = f
        .world
        .opening()
        .filter(|o| o.beat == crate::opening::Beat::Pull)
    {
        let [shoulder, elbow, hand] = haul(o, crate::opening::GALLERY);
        for (width, dye) in [(11., EDGE), (7., color_u8!(43, 53, 80, 255))] {
            line(shoulder, elbow, width, dye);
            line(elbow, hand, width, dye);
            draw_circle(elbow.x, elbow.y, width * 0.5, dye);
        }
        let cuff = elbow.lerp(hand, 0.68);
        line(cuff, hand, 8., WOOD);
        draw_circle(cuff.x, cuff.y, 3., LIGHT);
        draw_circle(hand.x, hand.y, 5., EDGE);
    }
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

#[cfg(test)]
mod load_tests {
    use super::*;
    #[test]
    fn washing_reaches_the_shutter_before_the_report_and_leaves_from_the_same_seam() {
        let floor = 2160.;
        assert_eq!(trail(SNAG, 0., floor), PIN);
        let snag = trail(SNAG + SLIDE, 0., floor);
        assert!(snag.distance(shutter(floor, 0.)) < 0.01);
        assert!(snag.y <= floor - 2. * TILE);
        assert_eq!(
            trail(
                f32::from(crate::station::FILED - crate::station::HEARD),
                0.,
                floor
            ),
            snag
        );
        assert!(trail(310., 1., floor).x < snag.x);
        assert!(shutter(floor, 1.).x > snag.x);
    }
    #[test]
    fn letting_go_keeps_the_hand_and_load_at_the_same_point() {
        use crate::{input::Actions, opening::Beat, world::World};
        let mut w = World::story();
        let sample = |w: &World| {
            let o = w.opening().unwrap();
            (
                haul(o, crate::opening::GALLERY),
                load_points(crate::opening::GALLERY, o.pull),
                w.player.body.mid(),
            )
        };
        for _ in 0..900 {
            let o = w.opening().unwrap();
            if o.pull > 0.4 {
                break;
            }
            if o.beat == Beat::Scarf {
                w.stand(vec2(514., crate::opening::GALLERY));
            }
            let axis = if o.beat == Beat::Pull { -1. } else { 0. };
            w.step(
                Actions {
                    axis,
                    use_near: w.nearby(),
                    ..Default::default()
                },
                Default::default(),
            );
        }
        let paused = sample(&w);
        assert!(w.opening().unwrap().pull > 0.4);
        for _ in 0..90 {
            w.step(Default::default(), Default::default());
            assert_eq!(sample(&w), paused);
        }
        w.step(
            Actions {
                axis: -1.,
                ..Default::default()
            },
            Default::default(),
        );
        let resumed = sample(&w);
        assert_ne!(paused.0[2], resumed.0[2]);
        assert!(resumed.1[2].x < paused.1[2].x && resumed.2 < paused.2);
    }
    #[test]
    fn laundry_has_an_open_window_and_solid_fasteners() {
        let shell = Image::from_file_with_format(
            include_bytes!("../../assets/painted/laundry.png"),
            Some(ImageFormat::Png),
        )
        .unwrap();
        assert_eq!((shell.width, shell.height), (192, 256));
        for y in 84..176 {
            for x in 48..136 {
                assert_eq!(shell.get_pixel(x, y).a, 0.);
            }
        }
        // Left pulley and the foot of the right brace relative to (96,162).
        assert_eq!(shell.get_pixel(96 - 52, 162 - 34).a, 1.);
        assert_eq!(shell.get_pixel(96 + 64, 162 - 44).a, 1.);
    }
    #[test]
    fn released_catch_only_loads_the_station_late_and_relaxes_after_the_cut() {
        assert_eq!(brake_shift(0.5, 0.), 0.);
        assert!(brake_shift(0.8, 0.) > 0.);
        assert_eq!(brake_shift(1., 0.), brake_shift(1., CUT));
        assert!(brake_shift(1., CUT + 1.) < brake_shift(1., CUT));
        assert_eq!(brake_shift(1., CUT + 10.), 0.);
    }
    #[test]
    fn brake_is_fixed_while_the_house_moves_and_the_line_tightens() {
        let [fixed, _, initial] = load_points(2160., 0.);
        let mut sag = f32::MAX;
        for step in 0..=100 {
            let pull = step as f32 / 100.;
            let [wall, bend, hook] = load_points(2160., pull);
            assert_eq!(wall, fixed);
            assert!((initial.x - hook.x - crate::opening::DRAG * pull).abs() < 0.001);
            let slack = bend.y - wall.lerp(hook, 0.52).y;
            assert!(slack <= sag);
            assert_eq!(load_points(2160., pull), [wall, bend, hook]);
            sag = slack;
        }
        assert_eq!(sag, 0.);
    }
}
