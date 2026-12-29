use crate::{
    route::{Route, BELL, GATE},
    tuning::Tuning,
    world::World,
};
use macroquad::prelude::*;
/// 바닥 밑의 아치. 세로가 긴 태블릿에서도 기둥이 화면 끝까지 내려간다.
pub fn viaduct(left: f32, width: f32) {
    const FOOT: f32 = 740.;
    let ink = color_u8!(6, 16, 29, 255);
    let brass = color_u8!(165, 129, 80, 255);
    let stone = color_u8!(34, 57, 69, 255);
    for n in (left / 96.).floor() as i32..=((left + width) / 96.).ceil() as i32 {
        let x = n as f32 * 96.;
        draw_rectangle(x, 481., 96., 105., stone);
        for (r, c) in [(46., brass), (44., ink), (40., stone), (37., ink)] {
            draw_circle(x + 48., 550., r, c);
            draw_rectangle(x + 48. - r, 549., 2. * r, FOOT - 549., c);
        }
        for j in 0..9 {
            let a = std::f32::consts::PI * j as f32 / 8.;
            let v = vec2(a.cos(), -a.sin());
            let p = vec2(x + 48., 550.) + v * 38.;
            draw_line(p.x, p.y, p.x + v.x * 8., p.y + v.y * 8., 2., ink);
        }
        draw_rectangle(x - 7., 504., 14., FOOT - 504., ink);
        draw_rectangle(x - 4., 508., 8., FOOT - 508., stone);
        draw_line(x, 514., x, 582., 1.5, brass);
        draw_rectangle(x, 492., 96., 6., ink);
        for j in 0..3 {
            let u = x + j as f32 * 32.;
            let shade = (n * 13 + j * 7).rem_euclid(5) as u8 * 5;
            draw_rectangle(
                u,
                481.,
                31.,
                10.,
                color_u8!(55 + shade, 78 + shade, 87 + shade, 255),
            );
            draw_line(u, 482., u + 30., 482., 2., color_u8!(241, 207, 154, 255));
            draw_line(u + 2., 484., u + 5., 487., 1., stone);
        }
        draw_line(x, 499., x + 96., 499., 1.5, brass);
        draw_poly(x, 502., 4, 11., 0., ink);
        draw_poly(x, 502., 4, 8., 0., brass);
        draw_poly(x, 502., 4, 5., 0., stone);
        draw_circle(x, 502., 2., GOLD);
    }
}
pub fn belfry(r: &Route, time: f32, t: Tuning) {
    let ink = color_u8!(8, 18, 30, 255);
    let brass = color_u8!(206, 160, 92, 255);
    let wood = color_u8!(48, 61, 72, 255);
    if !r.gate {
        let l = crate::route::LATCH;
        draw_line(l.mid(), l.y, GATE.x, l.y, 2., brass);
        draw_rectangle(l.x, l.y, l.w, l.h, ink);
        draw_rectangle_lines(l.x, l.y, l.w, l.h, 3., GOLD);
        for dx in [-1., 1.] {
            draw_line(l.mid(), l.y + 13., l.mid() + dx * 9., l.y + 5., 3., GOLD);
        }
    }
    let x = BELL.mid();
    let left = f32::from(r.chime) / f32::from(t.gate.max(1));
    let lit = r.gate || r.chime > 0;
    // 종을 매단 틀. 종은 치면 흔들리다 잦아든다.
    for d in [-34., 34.] {
        draw_rectangle(x + d - 4., 372., 8., 108., wood);
        draw_line(x + d * 0.4, 368., x + d, 392., 4., wood);
    }
    draw_rectangle(x - 44., 362., 88., 10., wood);
    draw_line(x - 44., 362., x + 44., 362., 2., brass);
    let swing = (time * 0.7).sin() * 9. * left;
    let top = vec2(x, 376.);
    let at = |u: f32, v: f32| top + vec2(u + swing * v / 80., v);
    draw_line(top.x, 370., at(0., 28.).x, at(0., 28.).y, 3., ink);
    for (grow, c) in [(3., ink), (0., if lit { GOLD } else { brass })] {
        let (a, b) = (at(-9. - grow, 28. - grow), at(9. + grow, 28. - grow));
        let (d, e) = (at(-17. - grow, 84. + grow), at(17. + grow, 84. + grow));
        draw_triangle(a, b, d, c);
        draw_triangle(b, d, e, c);
        draw_circle(at(0., 29.).x, at(0., 29.).y, 9. + grow, c);
    }
    draw_line(
        at(-15., 74.).x,
        at(0., 74.).y,
        at(15., 74.).x,
        at(0., 74.).y,
        2.,
        ink,
    );
    // 종의 테와 햇빛이 닿은 면도 진자에 붙인다.
    let glint = color_u8!(255, 235, 158, 255);
    let dark = color_u8!(111, 62, 37, 255);
    let stripe = |u, v, s, t, w, c| {
        let a = at(u, v);
        let b = at(s, t);
        draw_line(a.x, a.y, b.x, b.y, w, c);
    };
    stripe(-5., 28., -12., 72., 4., dark);
    stripe(5., 31., 10., 70., 3., glint);
    for (y, r) in [(33., 10.), (38., 11.), (68., 15.), (81., 18.)] {
        stripe(-r, y, r, y, 3., dark);
        stripe(-r, y - 1., r, y - 1., 1., glint);
    }
    let seal = at(0., 53.);
    draw_poly(seal.x, seal.y, 4, 8., 0., dark);
    draw_poly(seal.x, seal.y, 4, 5., 0., glint);
    draw_circle(at(0., 90.).x, at(0., 90.).y, 5., brass);
    if r.chime > 0 {
        let spread = 1. - left;
        draw_circle_lines(
            x,
            434.,
            30. + 60. * spread,
            3.,
            Color::new(1., 0.84, 0.4, left),
        );
    }
    // 빠르게 솟고 천천히 내려온다.
    let gap = if r.gate {
        132.
    } else {
        132. * left.min((1. - left) * 6.)
    };
    let foot = GATE.bottom() - gap;
    let c = if lit { GOLD } else { brass };
    let stone = color_u8!(34, 57, 69, 255);
    // 문이 드나드는 벽.
    let (l, w) = (GATE.x - 14., GATE.w + 28.);
    draw_rectangle(l, -120., w, 446., ink);
    for i in 0..14 {
        let y = 290. - i as f32 * 30.;
        draw_rectangle(l + 3., y, w - 6., 27., stone);
        let seam = l + if i % 2 == 0 { 14. } else { 30. };
        draw_line(seam, y, seam, y + 27., 2., ink);
    }
    for x in [l + 4., l + w - 4.] {
        draw_line(x, -120., x, 318., 3., brass);
        for y in [75., 165., 255., 307.] {
            draw_poly(x, y, 4, 6., 0., ink);
            draw_poly(x, y, 4, 4., 0., brass);
        }
    }
    draw_rectangle(l - 4., 318., w + 8., 10., brass);
    // 통째로 내려오는 무거운 문짝.
    let (l, w) = (GATE.x - 6., GATE.w + 12.);
    draw_rectangle(l, 328., w, foot - 328., ink);
    draw_rectangle(
        l + 3.,
        328.,
        w - 6.,
        foot - 331.,
        color_u8!(74, 60, 58, 255),
    );
    draw_line(GATE.mid(), 328., GATE.mid(), foot - 3., 2., ink);
    for up in [8., 72., 136.] {
        let y = foot - up;
        if y > 334. {
            draw_rectangle(l - 2., y - 5., w + 4., 10., c);
            for d in [-8., 8.] {
                draw_circle(GATE.mid() + d, y, 2., ink);
            }
        }
    }
}

/// The faint silhouette marks the return point. The brighter one replays the recorded attack.
pub fn afterimage(pose: crate::echo::Pose, replay: bool) {
    let b = pose.body;
    let d = pose.face;
    let at = |x: f32, y: f32| vec2(b.mid() + x * d, b.y + y);

    let rim = Color::new(0.9, 0.78, 1., if replay { 1. } else { 0.83 });
    let line = |a: Vec2, b: Vec2, w: f32, c: Color| draw_line(a.x, a.y, b.x, b.y, w, c);
    if replay {
        if let Some(h) = pose.hit {
            let tip = vec2(h.mid(), h.y + h.h / 2.);
            line(at(8., 26.), tip, 4., rim);
            draw_rectangle(h.x, h.y, h.w, h.h, Color::new(0.76, 0.56, 1., 0.22));
            draw_rectangle_lines(h.x, h.y, h.w, h.h, 2., rim);
        }
    } else {
        draw_line(b.x, b.bottom(), b.right(), b.bottom(), 2.5, rim);
    }
}

/// Landmarks sit behind enemies and never participate in platform collisions.
pub fn district(w: &World) {
    use crate::route::Room::*;
    let iron = color_u8!(12, 33, 47, 248);
    let bronze = color_u8!(156, 116, 68, 220);
    let gold = color_u8!(255, 203, 117, 245);
    let shade = color_u8!(11, 28, 49, 170);
    let theta = (w.ticks % 3600) as f32 * std::f32::consts::TAU / 3600.;
    let lamp = |x: f32, y: f32| {
        for i in 1..5 {
            draw_circle(x, y, 9. * i as f32, color_u8!(255, 151, 32, 12));
        }
        draw_poly(x, y, 6, 12., 0., iron);
        draw_poly(x, y, 6, 9., 0., gold);
        draw_line(x, y - 10., x, y + 11., 2., bronze);
        draw_rectangle(x - 6., y - 12., 12., 4., bronze);
        draw_poly(x, y + 14., 4, 3., 0., gold);
    };
    let wheel = |x: f32, y: f32, r: f32, angle: f32, c: Color| {
        for scale in [1., 0.91, 0.45] {
            draw_circle_lines(x, y, r * scale, 3., c);
        }
        for i in 0..24 {
            let d = Vec2::from_angle(angle + i as f32 * std::f32::consts::TAU / 24.);
            let at = |s: f32| vec2(x, y) + d * r * s;
            let a = at(if i % 3 == 0 { 0.12 } else { 0.87 });
            let b = at(0.98);
            draw_line(a.x, a.y, b.x, b.y, if i % 3 == 0 { 5. } else { 2. }, c);
        }
        draw_poly(x, y, 8, r * 0.16, 0., iron);
        draw_circle_lines(x, y, r * 0.14, 3., bronze);
    };
    match w.route.room {
        B => {
            // 젖은 돌 사이에서 등불이 비친다.
            for i in 0..14 {
                let x = 80. + 62. * i as f32;
                let glint = (theta * 58. + i as f32 * 9.).sin();
                draw_line(
                    x,
                    479.,
                    x + 11. + 9. * glint,
                    479.,
                    1.6,
                    color_u8!(158, 224, 255, 160),
                );
            }
        }
        C => {
            for (x, y, r, d) in [
                (751., 247., 128., 1.),
                (590., 345., 58., -2.2),
                (863., 397., 54., -2.37),
            ] {
                draw_circle(x, y, r, shade);
                wheel(
                    x,
                    y,
                    r,
                    if w.route.ability { theta * d * 6. } else { 0. },
                    bronze,
                );
                if w.route.ability {
                    lamp(x, y);
                }
            }
        }
        D => {
            for x in [144., 645., 828.] {
                draw_rectangle(x - 10., -100., 20., 580., shade);
                for dx in [-11., 11.] {
                    draw_line(x + dx, -100., x + dx, 480., 3., bronze);
                }
                for i in 0..15 {
                    let y = (i as f32 * 42. + theta * 920.).rem_euclid(630.) - 142.;
                    draw_line(x - 11., y, x + 11., y, 4., iron);
                }
                draw_circle(x, 174., 42., iron);
                wheel(x, 174., 41., theta * 22., bronze);
            }
        }
        E => {
            let c = if w.route.reward { gold } else { bronze };
            wheel(479., 257., 143., theta, c);
            wheel(479., 257., 87., -theta * 2., shade);
            for n in 0..8 {
                let v = Vec2::from_angle(theta + n as f32 * std::f32::consts::FRAC_PI_4);
                draw_poly(479. + v.x * 143., 257. + v.y * 143., 4, 8., 0., c);
            }
            if w.route.reward {
                draw_triangle(
                    vec2(55., 412.),
                    vec2(400., -80.),
                    vec2(590., -80.),
                    color_u8!(255, 229, 147, 53),
                );
                lamp(479., 257.);
            }
        }
        _ => {}
    }
}

/// 발치 가운데가 `foot`인 출구의 석조 아치와 황동 빗장. 유효한 출구를 알리는 색은 표지와 공유한다.
pub fn portal(foot: Vec2, color: Color) {
    let (cx, top) = (foot.x, foot.y - 98.);
    let ink = color_u8!(7, 15, 27, 255);
    let stone = color_u8!(32, 48, 64, 255);
    let bronze = color_u8!(187, 132, 69, 255);
    for (r, tint) in [
        (41., ink),
        (39., bronze),
        (37., stone),
        (31., ink),
        (28., color),
        (26., ink),
    ] {
        draw_circle(cx, top, r, tint);
        draw_rectangle(cx - r, top, 2. * r, 98., tint);
    }
    for n in 0..=8 {
        let dir = Vec2::from_angle(std::f32::consts::PI * n as f32 / 8.);
        let p = vec2(cx, top) - dir * 35.;
        draw_poly(p.x, p.y, 4, 3.5, 0., bronze);
    }
    for d in [-1., 1.] {
        let u = cx + d * 35.;
        for y in [1., 39., 82.] {
            draw_rectangle(u - 9., top + y, 18., 7., ink);
            draw_rectangle(u - 8., top + y + 1., 16., 3., bronze);
        }
        draw_line(cx, top + 89., cx + 16. * d, top + 94., 2., bronze);
    }
    draw_poly(cx, top - 36., 4, 11., 0., ink);
    draw_poly(cx, top - 36., 4, 7., 0., bronze);
    draw_poly(cx, top - 36., 4, 4., 0., color);
}
