use crate::{
    route::{Route, BELL, GATE},
    tuning::Tuning,
    world::World,
};
use macroquad::prelude::*;
pub fn viaduct(left: f32, width: f32) {
    let ink = color_u8!(6, 16, 29, 255);
    let brass = color_u8!(165, 129, 80, 255);
    let stone = color_u8!(34, 57, 69, 255);
    for n in (left / 96.).floor() as i32..=((left + width) / 96.).ceil() as i32 {
        let x = n as f32 * 96.;
        draw_rectangle(x, 481., 96., 105., stone);
        for (r, c) in [(46., brass), (44., ink), (40., stone), (37., ink)] {
            draw_circle(x + 48., 550., r, c);
            draw_rectangle(x + 48. - r, 549., 2. * r, 72., c);
        }
        for j in 0..9 {
            let a = std::f32::consts::PI * j as f32 / 8.;
            let v = vec2(a.cos(), -a.sin());
            let p = vec2(x + 48., 550.) + v * 38.;
            draw_line(p.x, p.y, p.x + v.x * 8., p.y + v.y * 8., 2., ink);
        }
        draw_rectangle(x - 7., 504., 14., 110., ink);
        draw_rectangle(x - 4., 508., 8., 95., stone);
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
pub fn runner(w: &World, t: Tuning, c: Color, stride: f32, look: f32) {
    let p = &w.player;
    let time = (w.ticks % 3600) as f32;
    let x = p.body.mid();
    let y = p.body.y;
    let d = p.face;
    let ink = color_u8!(8, 25, 42, 255);
    let cream = color_u8!(255, 235, 190, 255);
    let run = (p.vx.abs() / 4.5).min(1.);
    let phase = stride * std::f32::consts::TAU / 60.;
    let beat = phase.sin();
    let dash = p.dash > 0;
    let bob = if dash {
        9.
    } else if p.grounded {
        beat.abs() * run * 1.6 + (time * std::f32::consts::TAU / 90.).sin() * (1. - run)
    } else {
        0.
    };
    let lean = if dash { 11. } else { run * 4. };
    let h = vec2(x + d * lean, y + bob);
    let at = |u: f32, v: f32| h + vec2(d * u, v);
    let line = |a: Vec2, b: Vec2, size: f32, col: Color| draw_line(a.x, a.y, b.x, b.y, size, col);
    if p.grounded {
        draw_ellipse(x, y + 47., 19., 3., 0., Color::new(0., 0., 0., 0.45));
    }
    if dash {
        for i in 0..4 {
            let j = i as f32;
            line(
                at(-10., 7. + j * 7.),
                at(-60. - j * 8., 8. + j * 7.),
                2.,
                Color::new(0.45, 0.92, 1., 0.48),
            );
        }
    }
    for k in [-1., 1.] {
        let foot = if dash {
            vec2(x - d * (12. + k * 6.), y + 45.)
        } else if p.grounded {
            vec2(
                x + d * k * (5. * (1. - run) + beat * 11. * run),
                y + 46. - (k * phase.cos()).max(0.) * run * 8.,
            )
        } else {
            vec2(x + d * k * 9., y + 41. + k * p.vy.clamp(-5., 5.))
        };
        let knee = (foot + at(0., 29.)) * 0.5 + vec2(d * 4., -1.);
        line(at(0., 29.), knee, 7., ink);
        line(knee, foot, 6., ink);
        line(foot, foot + vec2(d * 5., 0.), 4., cream);
    }
    let flutter = (time * std::f32::consts::TAU / 30.).sin();
    let back = at(-16. - run * 7., 38. + flutter * 2. - bob);
    draw_triangle(at(0., 10.), back, at(13., 39. - bob), ink);
    draw_triangle(at(0., 12.), back, at(-3., 36. - bob), c);
    draw_triangle(at(0., 14.), at(1., 33. - bob), at(12., 36. - bob), c);
    line(back, at(-3., 36. - bob), 2., cream);
    let tail = at(-35. - run * 14., 24. + flutter * 5. - p.vy.clamp(-8., 8.));
    let fold = at(-20., 19. - flutter * 3.);
    draw_triangle(at(2., 17.), fold, at(-12., 25.), GOLD);
    draw_triangle(fold, at(-12., 25.), tail, ORANGE);
    line(fold, tail, 2., GOLD);
    draw_circle(h.x, h.y + 10., 15., ink);
    draw_circle(h.x, h.y + 10., 13.5, cream);
    draw_triangle(at(-5., 11.), at(-18., -5.), at(5., -3.), cream);
    draw_circle(h.x + d * 4., h.y + 11. + look * 4., 10., ink);
    for u in [3., 10.] {
        line(at(u, 8. + look * 6.), at(u, 13. + look * 6.), 2.5, WHITE);
    }
    line(at(-10., 21.), at(10., 21.), 4., GOLD);
    draw_poly(h.x, h.y + 24., 4, 3., 0., WHITE);
    if w.holding() {
        for dx in [-1., 1.] {
            let a = at(dx * 8., 23.);
            let b = vec2(x + dx * 16., y - 5.);
            line(a, b, 8., ink);
            line(a, b, 4., c);
            draw_circle(b.x, b.y, 4., cream);
        }
        return;
    }
    let hand = at(9., 28.);
    let mut tip = at(28., 38.);
    if let Some(r) = p.strike(t) {
        let progress = (p.attack_age.unwrap() - t.windup + 1) as f32 / t.active as f32;
        let arc = |a: f32, s: f32| {
            if p.aim != 0 {
                let base = if p.aim < 0 { r.bottom() } else { r.y };
                return vec2(
                    r.mid() + d * r.w * 0.5 * a.sin() * s,
                    base + p.aim as f32 * r.h * (0.16 + 0.84 * a.cos()) * s,
                );
            }
            vec2(
                x + d * (p.body.w * 0.5 + r.w * (0.16 + 0.84 * a.cos()) * s),
                r.y + r.h * (0.5 + 0.5 * a.sin() * s),
            )
        };
        for i in 0..20 {
            let a = (i as f32 - 10.) * 0.15;
            let b = a + 0.15;
            let fade = 1. - (i as f32 / 20. - progress).abs();
            line(
                arc(a, 0.93),
                arc(b, 0.93),
                3. + fade * 9.,
                Color::new(0.32, 0.96, 0.93, 0.24 + fade * 0.4),
            );
            line(arc(a, 1.), arc(b, 1.), 1. + fade * 3., WHITE);
        }
        tip = arc((progress - 0.5) * 2.6, 0.91);
        if w.freeze > 0 {
            for j in 0..8 {
                let v = Vec2::from_angle(j as f32 * std::f32::consts::FRAC_PI_4 + 0.2);
                let o = arc(0., 0.75);
                line(o + v * 3., o + v * (10. + (j % 3) as f32 * 5.), 2., GOLD);
            }
        }
    } else if let Some(age) = p.attack_age {
        if age < t.windup {
            tip = if p.aim == 0 {
                at(-17., 3.)
            } else {
                at(18., 24. + p.aim as f32 * 24.)
            };
        } else {
            tip = at(37., 39.);
        }
    }
    match w.weapon {
        crate::combat::Weapon::Spear => {
            if p.attack_age.is_none() {
                tip = at(48., 18.);
            }
            let v = (tip - hand).normalize_or_zero();
            let side = vec2(-v.y, v.x) * 4.;
            line(hand - v * 20., tip, 4., cream);
            draw_triangle(
                tip + v * 6.,
                tip - v * 8. + side,
                tip - v * 8. - side,
                SKYBLUE,
            );
        }
        crate::combat::Weapon::Hammer => {
            if p.attack_age.is_none() {
                tip = at(21., 7.);
            }
            draw_poly(tip.x, tip.y, 6, 12., 0., ink);
            draw_poly(tip.x, tip.y, 6, 10., 0., ORANGE);
            draw_poly(tip.x, tip.y, 4, 5., 0., cream);
        }
        _ => {}
    }
    line(hand, tip, 6., ink);
    line(hand, tip, 3., WHITE);
    draw_circle(hand.x, hand.y, 4., GOLD);
}
/// 종탑의 종과 문. 문이 내려오는 높이가 곧 남은 시간이다.
pub fn belfry(r: &Route, ticks: u64, t: Tuning) {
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
    let swing = (ticks as f32 * 0.7).sin() * 9. * left;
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
    let tint = Color::new(0.67, 0.48, 1., if replay { 0.78 } else { 0.44 });
    let rim = Color::new(0.9, 0.78, 1., if replay { 1. } else { 0.83 });
    let line = |a: Vec2, b: Vec2, w: f32, c: Color| draw_line(a.x, a.y, b.x, b.y, w, c);
    for dir in [-1., 1.] {
        line(at(dir * 5., 34.), at(dir * 7., 46.), 5., tint);
    }
    draw_triangle(at(0., 9.), at(-16., 38.), at(13., 38.), tint);
    draw_triangle(at(3., 18.), at(-15., 25.), at(-38., 20.), tint);
    line(at(-10., 18.), at(-38., 20.), 1.8, rim);
    draw_circle(b.mid(), b.y + 10., 13., tint);
    draw_circle_lines(b.mid(), b.y + 10., 13., 2., rim);
    draw_triangle(at(-4., 10.), at(-20., -4.), at(3., -3.), tint);
    for x in [3., 9.] {
        line(at(x, 7.), at(x, 12.), 2., rim);
    }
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
            for i in 0..=18 {
                let x = i as f32 * 54.;
                let y = 149. + 84. * (x / 960. * std::f32::consts::PI).sin();
                let next = 149. + 84. * ((x + 54.) / 960. * std::f32::consts::PI).sin();
                draw_line(x, y, x + 54., next, 3., iron);
                if i % 2 == 0 {
                    draw_line(x, y, x, y + 24., 2., iron);
                    lamp(x, y + 24.);
                } else {
                    draw_triangle(
                        vec2(x - 13., y),
                        vec2(x + 13., y),
                        vec2(x, y + 29.),
                        color_u8!(157, 58, 58, 212),
                    );
                }
            }
            for (x, y) in [(205., 331.), (487., 308.), (758., 324.)] {
                draw_rectangle(x - 108., y, 216., 480. - y, shade);
                for i in 0..9 {
                    let col = if i % 2 == 0 {
                        color_u8!(135, 53, 56, 255)
                    } else {
                        color_u8!(211, 150, 88, 255)
                    };
                    let xx = x - 108. + i as f32 * 24.;
                    draw_rectangle(xx, y - 22., 24., 25., col);
                    draw_circle(xx + 12., y + 3., 12., col);
                }
                draw_rectangle(x - 110., y - 25., 220., 5., iron);
                for dx in [-100., 100.] {
                    draw_rectangle(x + dx, y + 10., 7., 480. - y - 10., iron);
                }
                for j in 0..7 {
                    let xx = x - 85. + j as f32 * 26.;
                    draw_rectangle(xx, y + 46., 15., 20., bronze);
                    draw_rectangle(xx + 3., y + 40., 9., 8., iron);
                }
                draw_rectangle(x - 96., y + 66., 195., 5., iron);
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
