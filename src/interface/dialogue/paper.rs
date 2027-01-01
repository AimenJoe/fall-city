//! 조사한 물건만 대화 중 가까이 본다. 정지한 월드 대신 대화 시간을 쓴다.
use macroquad::prelude::*;

const INK: Color = color_u8!(43, 40, 47, 255);
const PAPER: Color = color_u8!(246, 225, 178, 255);
const RULE: Color = color_u8!(151, 121, 88, 255);
const SEAL: Color = color_u8!(170, 52, 33, 255);
const WATER: Color = color_u8!(80, 128, 137, 255);
fn line(a: Vec2, b: Vec2, width: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, width, c);
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn ledger(c: Vec2, age: f32) {
    // 무거운 장부가 떨어져 멎은 뒤 물방울만 아래로 흐른다.
    let c = c - vec2(0., 36. * (1. - smooth(age / 0.26)));
    let at = |x, y| c + vec2(x, y);
    draw_rectangle(c.x - 164., c.y - 98., 328., 201., INK);
    draw_rectangle(c.x - 157., c.y - 92., 314., 185., WATER);
    draw_rectangle(c.x - 136., c.y - 88., 284., 176., PAPER);
    for i in 0..5 {
        let y = -69. + 34. * i as f32;
        line(at(-136., y), at(146., y), 2., RULE);
        line(at(-153., y), at(-125., y), 6., INK);
        line(at(-151., y - 1.), at(-125., y - 1.), 2., PAPER);
    }
    for x in [-91., 49.] {
        line(at(x, -88.), at(x, 88.), 2., RULE);
    }
    for y in [-54., 52.] {
        for x in [-67., -17., 66.] {
            line(at(x, y), at(x + 32., y), 5., RULE);
        }
    }
    for (x, y, r) in [(-109., 64., 23.), (-80., 78., 18.), (126., -67., 20.)] {
        draw_circle(c.x + x, c.y + y, r, Color { a: 0.32, ..WATER });
    }
    for x in [-56., 7.] {
        let knot = at(x, 0.);
        for d in [-1., 1.] {
            draw_triangle(knot, at(x + d * 21., -14.), at(x + d * 20., 6.), INK);
            draw_triangle(knot, at(x + d * 17., -8.), at(x + d * 16., 1.), PAPER);
            line(knot, at(x + d * 11., 21.), 7., SEAL);
        }
        draw_circle(knot.x, knot.y, 5., INK);
    }
    draw_circle(c.x + 96., c.y, 32., SEAL);
    draw_circle_lines(c.x + 96., c.y, 26., 3., PAPER);
    for x in [85., 95., 105.] {
        line(at(x, -13.), at(x, 12.), 4., PAPER);
    }
    // 실은 인주가 묻은 부분에서 납작해진다.
    let thread = [
        at(26., 29.),
        at(44., 6.),
        at(72., 9.),
        at(113., 7.),
        at(138., 18.),
        at(159., 14.),
    ];
    for (i, pair) in thread.windows(2).enumerate() {
        line(pair[0], pair[1], 8., INK);
        line(pair[0], pair[1], if i == 2 { 3. } else { 5. }, WHITE);
    }
    let t = (age / 1.6).fract();
    draw_ellipse(
        c.x - 102.,
        c.y + 92. + t * t * 45.,
        4.,
        7.,
        0.,
        Color {
            a: 1. - t * t,
            ..SKYBLUE
        },
    );
}

// 접힌 종이의 가로 투영. 같은 골목이 다시 나타날 때까지 양쪽 끝에서 잠시 멈춘다.
fn fold(age: f32) -> f32 {
    let t = age.rem_euclid(3.8);
    1. - 2. * (smooth((t - 0.65) / 0.65) - smooth((t - 2.3) / 0.65))
}
pub(super) fn chart(c: Vec2, age: f32) {
    let p = fold(age);
    let at = |x, y| c + vec2(x, y);
    draw_rectangle(c.x - 176., c.y - 97., 248., 194., INK);
    draw_rectangle(c.x - 171., c.y - 92., 240., 184., PAPER);
    for x in [-155., -96.] {
        for y in [-66., 23.] {
            draw_rectangle_lines(c.x + x, c.y + y, 40., 39., 6., RULE);
            draw_rectangle(c.x + x + 9., c.y + y + 8., 17., 16., INK);
        }
    }
    line(at(-171., -8.), at(67., -8.), 8., WATER);
    line(at(-105., -92.), at(-105., 91.), 6., WATER);
    line(at(-171., 6.), at(67., 6.), 4., INK);
    // 집과 이웃한 두 골목은 접힌 귀퉁이의 뒷면에도 이어져야 한다.
    for y in [-52., 52.] {
        line(at(-50., y), at(68., y), 3., RULE);
    }
    let hinge = at(68., 0.);
    let corner = |x: f32, y: f32| hinge + vec2(x * p, y * (1. + 0.08 * (1. - p.abs()) * x / 108.));
    let [a, b, d, e] = [
        corner(0., -92.),
        corner(108., -92.),
        corner(108., 92.),
        corner(0., 92.),
    ];
    let side = if p > 0. {
        PAPER
    } else {
        color_u8!(206, 179, 130, 255)
    };
    draw_triangle(a, b, d, side);
    draw_triangle(a, d, e, side);
    for (u, v) in [(a, b), (b, d), (d, e)] {
        line(u, v, 4., INK);
    }
    if p < 0. {
        for y in [-52., 52.] {
            line(corner(0., y), corner(108., y), 3., RULE);
        }
        line(corner(0., -8.), corner(108., -8.), 8., WATER);
        line(corner(0., 6.), corner(108., 6.), 4., INK);
    }
    if p > 0.04 {
        let (house, window) = crate::view::report_sketch(Vec2::ZERO, 0.8);
        for (v, w) in house.into_iter().chain(window) {
            line(
                corner(54. + v.x, 6. + v.y),
                corner(54. + w.x, 6. + w.y),
                3.8,
                SEAL,
            );
        }
        line(corner(0., 6.), corner(17., 6.), 4., INK);
    }
    for i in 0..12 {
        let y = -90. + i as f32 * 15.;
        line(at(68., y), at(68., y + 9.), 3., INK);
    }
}
#[test]
fn a_fold_hides_and_returns_the_house() {
    assert_eq!(fold(0.), 1.);
    assert_eq!(fold(1.6), -1.);
    assert_eq!(fold(3.2), 1.);
    assert_eq!(fold(3.8), fold(0.));
}
