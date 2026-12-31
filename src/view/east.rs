//! 압력관의 주머니와 승강 거울. 화면 전환 없이 조작한 자리에서 결과를 본다.
use super::*;
use crate::station::east::{East, BOX_X, BRAKE, WINCH};
const INK: Color = color_u8!(25, 31, 43, 255);
const GOLD: Color = color_u8!(247, 192, 96, 255);
const LIGHT: Color = color_u8!(255, 235, 136, 255);
const GLASS: Color = color_u8!(138, 216, 211, 215);
fn rod(a: Vec2, b: Vec2, width: f32, color: Color) {
    draw_line(a.x, a.y, b.x, b.y, width + 4., INK);
    draw_line(a.x, a.y, b.x, b.y, width, color);
}
fn plate(x: f32, y: f32, i: i32) {
    draw_rectangle(x - 12., y - 8., 24., 16., INK);
    draw_rectangle(x - 10., y - 6., 20., 12., GOLD);
    for k in 0..i {
        draw_rectangle(x - 6. + k as f32 * 5., y - 3., 2., 6., INK);
    }
}
pub(super) fn draw(w: &World) {
    let r = &w.route;
    let stage = r.finds.east;
    let s = r.service;
    let raised = match stage {
        East::Down => 0.,
        East::Lit => 1. - f32::from(s.motion) / 36.,
        _ => 1.,
    };
    let beam = raised >= 1.;
    // 항상 보이는 관. 시장으로 꺾이는 구간은 분기함 바로 위다.
    let elbow = vec2(BOX_X, 2640.);
    let fork = vec2(BOX_X, 2788.);
    let socket = vec2(WINCH, 2640.);
    for (a, b) in [
        (fork, elbow),
        (elbow, socket),
        (socket, vec2(WINCH, 2744.)),
        (elbow, vec2(BOX_X, 2520.)),
    ] {
        rod(a, b, 13., color_u8!(66, 102, 121, 255));
        draw_line(a.x - 3., a.y - 3., b.x - 3., b.y - 3., 2., GLASS);
    }
    for p in [elbow, socket, fork] {
        draw_circle(p.x, p.y, 13., INK);
        draw_circle_lines(p.x, p.y, 10., 3., GOLD);
    }
    // 서쪽 분기함 지붕에 시장 차양 무늬.
    draw_rectangle(BOX_X - 26., 2770., 52., 68., INK);
    for i in 0..6 {
        draw_rectangle(
            BOX_X - 27. + i as f32 * 9.,
            2770.,
            9.,
            12.,
            if i % 2 == 0 { GOLD } else { MAROON },
        );
    }
    draw_rectangle_lines(
        BOX_X - 21.,
        2795.,
        42.,
        14.,
        3.,
        if stage == East::Bag { LIGHT } else { GRAY },
    );
    if stage == East::Sent && s.motion > 94 {
        let y = 2788. - (144. - f32::from(s.motion)) * 5.3;
        draw_circle(BOX_X, y, 8., INK);
        draw_circle(BOX_X, y, 3., LIGHT);
    }
    if stage == East::Lit {
        draw_circle_lines(WINCH, 2668., 10., 3., GOLD);
        draw_rectangle(WINCH - 24., 2673., 48., 57., INK);
        draw_rectangle_lines(WINCH - 24., 2673., 48., 57., 3., GLASS);
        for i in 1..=3 {
            plate(WINCH, 2670. + i as f32 * 16., i);
        }
        draw_rectangle(WINCH + 8., 2712., 10., 26., WHITE);
        draw_line(WINCH + 10., 2719., WINCH + 16., 2717., 2., MAROON);
    }
    // 좌우 레일을 따라 거울이 올라가며 뒤의 주머니를 드러낸다.
    for dx in [-39., 39.] {
        rod(
            vec2(WINCH + dx, 2590.),
            vec2(WINCH + dx, 2738.),
            3.,
            color_u8!(121, 105, 79, 255),
        );
    }
    let y = 2700. - 90. * raised;
    if beam {
        draw_line(WINCH, y, 562., 2500., 20., color_u8!(255, 220, 111, 57));
        draw_line(WINCH, y, 562., 2500., 3., LIGHT);
    }
    draw_circle(WINCH, y, 39., INK);
    draw_circle(WINCH, y, 32., if beam { LIGHT } else { GLASS });
    draw_circle_lines(WINCH, y, 36., 3., GOLD);
    draw_line(WINCH - 19., y + 6., WINCH + 7., y - 20., 5., WHITE);
    draw_line(WINCH - 13., y + 13., WINCH + 13., y - 13., 2., WHITE);
    if stage == East::Down {
        let pressed = w.on_brake();
        let dy = if pressed { 4. } else { 0. };
        let color = if pressed || s.latch > 0 { LIGHT } else { GOLD };
        draw_rectangle(
            BRAKE.start,
            2792. + dy,
            BRAKE.end - BRAKE.start,
            8. - dy,
            color,
        );
        let pivot = vec2(WINCH + 20., 2768.);
        let handle = vec2(
            WINCH - 14.,
            if s.latch > 0 || s.pull > 70 {
                2783.
            } else {
                2740.
            },
        );
        rod(vec2(BRAKE.end, 2794.), pivot, 3., color);
        rod(pivot, handle, 5., if s.latch > 0 { GLASS } else { GOLD });
        draw_circle(handle.x, handle.y, 10., INK);
        draw_circle(
            handle.x,
            handle.y,
            7.,
            if s.latch > 0 { GLASS } else { LIGHT },
        );
    }
}
