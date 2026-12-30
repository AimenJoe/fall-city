//! 화면 안으로 난 길과, 첫 거리에서 앞으로 난 길. 모두 월드 좌표로 그린다.
use super::*;
use crate::{
    guide::Step,
    hook::{Cell, Tile, TILE},
};

const EDGE: Color = color_u8!(9, 18, 33, 255);
const LIGHT: Color = color_u8!(255, 214, 128, 255);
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

pub(super) fn local(f: &Frame) -> bool {
    let w = f.world;
    let b = w.player.body;
    f.panel.page == Page::Play
        && !f.panel.hide_tips
        && !f.panel.practice
        && f.panel.guide.between(w)
        && f.panel.guide.passage(w, f.alpha).is_none()
        && !w.line.sighted()
        && w.echo.rewind().is_none()
        && (3.0..26.).contains(&(b.mid() / TILE))
        && (48.0..55.).contains(&(b.bottom() / TILE))
        && !matches!(f.panel.guide.step(w), Step::Dodge | Step::Return)
}

/// 끊긴 신호줄을 따라가는 표 한 장. 미리 베어도 벽돌이 남아 있으면 위치를 보여 준다.
pub(super) fn lesson(f: &Frame) {
    if !local(f) {
        return;
    }
    let w = f.world;
    let x = w.player.body.mid() / TILE;
    let t = ((w.ticks % 108) as f32 + f.alpha) / 108.;
    let z = (t * std::f32::consts::TAU).sin();
    let p = if x < 12. {
        let at = |u: f32| {
            vec2(
                8.3 + 4.3 * u,
                53.45 - 1.9 * u - 1.55 * (u * std::f32::consts::PI).sin(),
            ) * TILE
        };
        for i in 0..10 {
            let q = at(i as f32 / 10.);
            draw_circle(q.x, q.y, 3.6, EDGE);
            draw_circle(q.x, q.y, 2.1, LIGHT);
        }
        at((t * 1.35).min(1.))
    } else if x < 16.5 && (52..54).any(|y| w.line.map.get(Cell(16, y)) == Tile::Brick) {
        let p = vec2(16.5, 53.) * TILE;
        for (width, c) in [(6., EDGE), (3., LIGHT)] {
            draw_line(p.x - 15., p.y + 14., p.x + 15., p.y - 14., width, c);
        }
        p + vec2(-22., -30. + 5. * z)
    } else if x < 26. && !f.panel.guide.knows(crate::guide::skill::HOOK) && x >= 16.5 {
        vec2((x + 4.).min(27.) * TILE, 53. * TILE + 5. * z)
    } else {
        return;
    };
    draw_rectangle(p.x - 14., p.y - 9., 28., 18., EDGE);
    draw_rectangle(p.x - 12., p.y - 7., 24., 14., LIGHT);
    draw_rectangle(p.x - 6., p.y - 7., 3., 14., RED);
    draw_circle(p.x + 6., p.y, 3., EDGE);
}

/// 한 걸음마다 지지하는 다리를 바꾸고 반대 어깨를 내민다. 문턱에서만 보이는 앞·뒷모습.
pub(super) fn walk(w: &World, out: bool, t: f32) {
    let b = w.player.body;
    let gate = if w.route.room.open() {
        TO_HALL
    } else {
        TO_CITY
    };
    let depth = if out { 1. - t } else { t };
    let k = 1. - 0.36 * depth;
    // 이미 지나온 아치의 황동 못을 순서대로 밝힌다.
    if !out {
        for i in 0..=8 {
            let angle = std::f32::consts::PI * i as f32 / 8.;
            let pin = vec2(gate, b.bottom() - 98.) - Vec2::from_angle(angle) * 35.;
            if i as f32 <= t * 9. {
                draw_poly(pin.x, pin.y, 4, 5., 0., LIGHT);
            }
        }
    }
    let stride = t * std::f32::consts::TAU;
    let sway = stride.sin();
    let foot = vec2(b.mid() + (gate - b.mid()) * depth, b.bottom() - 32. * depth);
    let ink = EDGE;
    let blue = color_u8!(42, 65, 83, 255);
    let sky = color_u8!(102, 147, 160, 255);
    let brass = color_u8!(179, 116, 57, 255);
    let shade = color_u8!(115, 33, 34, 255);
    let point = |x: f32, y: f32| foot + vec2(x, -y) * k;
    let line = |a: Vec2, b: Vec2, r: f32, c: Color| {
        draw_line(a.x, a.y, b.x, b.y, r * k, c);
        for p in [a, b] {
            draw_circle(p.x, p.y, r * k * 0.5, c);
        }
    };
    draw_ellipse(
        foot.x,
        foot.y,
        22. * k,
        4. * k,
        0.,
        Color { a: 0.65, ..ink },
    );
    let hip = point(2. * sway, 26. + 2. * sway.abs());
    let neck = hip + vec2(-sway, 23.) * vec2(k, -k);
    let scarf = || {
        for i in 0..2 {
            let bend = neck + vec2(-15. + 4. * (stride - 0.6).sin(), 10. + 5. * i as f32) * k;
            let tail = bend + vec2(-10. + 8. * sway, 12. + 9. * i as f32) * k;
            line(neck, bend, 8., shade);
            line(bend, tail, 6., RED);
            line(bend, tail, 2., color_u8!(255, 119, 49, 255));
        }
    };
    if out {
        scarf();
    }
    for side in [-1., 1.] {
        let step = side * sway;
        let boot = point(side * 8., 4. + step.max(0.) * 9.);
        let knee = point(side * (7. + step * 2.), 16. + step.max(0.) * 7.);
        let toe = boot + vec2(side * 3., 1.) * k;
        let elbow = hip + vec2(side * 14., -14. + step * 4.) * k;
        let glove = hip + vec2(side * 16., 1. + step * 5.) * k;
        for (r, c) in [(13., ink), (9., blue)] {
            line(hip, knee, r, c);
            line(knee, boot, r - 1., c);
            line(neck, elbow, r, c);
            line(elbow, glove, r - 2., c);
        }
        line(boot, toe, 9., ink);
        line(boot, toe, 4., brass);
        line(glove, glove - vec2(0., 4. * k), 7., brass);
        line(knee, knee + vec2(2., 0.) * k, 3., sky);
    }
    line(hip, neck, 25., ink);
    line(hip, neck, 20., blue);
    line(hip - vec2(7., 2.) * k, neck + vec2(7., 4.) * k, 4., brass);
    line(hip - vec2(9., 0.) * k, hip + vec2(9., 0.) * k, 4., brass);
    if !out {
        scarf();
    }
    let head = neck - vec2(0., 12.) * k;
    for (r, c) in [(15., ink), (13., blue), (10., sky)] {
        draw_circle(head.x, head.y, r * k, c);
    }
    let bar = |y: f32, width: f32, height: f32, c: Color| {
        line(
            head + vec2(-width, y) * k,
            head + vec2(width, y) * k,
            height,
            c,
        )
    };
    bar(-3., 10., 4., brass);
    bar(-5., 9., 2., LIGHT);
    if out {
        bar(4., 8., 10., ink);
        for x in [-4., 4.] {
            draw_circle(head.x + x * k, head.y + 3. * k, 2. * k, LIGHT);
        }
    } else {
        bar(4., 8., 7., blue);
        bar(3., 3., 3., brass);
    }
    bar(12., 11., 8., shade);
    bar(11., 10., 5., RED);
    // 안으로 갈수록 아치 그늘이 짙어진다.
    draw_rectangle(
        gate - 26.,
        foot.y - 88.,
        52.,
        92.,
        Color {
            a: 0.68 * depth * depth,
            ..EDGE
        },
    );
}
