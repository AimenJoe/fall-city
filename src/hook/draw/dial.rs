//! 조준점 둘레의 집중 고리. 규칙은 focus.rs에 있고, 여기서는 남은 만큼만 그린다.
//! 색이 아니라 호의 길이와 굵기로 읽힌다. 다 닳으면 눈금만 남는다.
use super::{fade, BRASS, INK, PALE, TAU};
use macroquad::prelude::*;

/// 고리를 이루는 토막. 네 토막마다 눈금이 하나씩 선다.
const PARTS: usize = 40;

/// `share`는 남은 집중(1이 가득), `open`은 고리가 펼쳐진 정도.
pub(super) fn draw(at: Vec2, radius: f32, share: f32, open: f32) {
    let r = radius + 10. * (1. - open);
    let dir = |k: f32| Vec2::from_angle(k * TAU - TAU * 0.25);
    let arc = |from: f32, to: f32, w: f32, c: Color| {
        let n = ((to - from) * PARTS as f32).ceil().max(1.) as usize;
        for i in 0..n {
            let k = |i: usize| from + (to - from) * i as f32 / n as f32;
            let (a, b) = (at + dir(k(i)) * r, at + dir(k(i + 1)) * r);
            draw_line(a.x, a.y, b.x, b.y, w, c);
            // 토막이 만나는 자리의 틈을 메운다.
            draw_circle(b.x, b.y, w * 0.5, c);
        }
    };
    arc(0., 1., 9., fade(INK, 0.72 * open));
    for i in 0..4 {
        let u = dir(i as f32 * 0.25);
        let (a, b) = (at + u * (r - 4.), at + u * (r + 4.));
        draw_line(a.x, a.y, b.x, b.y, 2., fade(PALE, 0.75 * open));
    }
    if share > 0.004 {
        // 얼마 안 남으면 호가 굵어지며 밝아진다.
        let low = (1. - share / 0.3).clamp(0., 1.);
        let c = if low > 0. { WHITE } else { BRASS };
        arc(0., share, 5. + 2.5 * low, fade(c, open));
        let tip = at + dir(share) * r;
        draw_circle(tip.x, tip.y, 5.5, INK);
        draw_circle(tip.x, tip.y, 3.8, fade(WHITE, open));
    }
}
