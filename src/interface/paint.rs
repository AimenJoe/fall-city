//! 자리표에 적힌 붓질을 엔진으로 그린다. 놀이 화면에 붙은 것을 그리는 길은 여기뿐이다(tests/test_layers.py).
use super::{
    board::Loom,
    cover,
    letters::Letters,
    pen,
    seats::{Seat, Sheet, Stroke},
    signs, Panel, BRASS, ICE,
};
use crate::{text::Scroll, world::World};
use macroquad::prelude::*;

pub(super) fn diamond(x: f32, y: f32, r: f32, c: Color) {
    draw_poly(x, y, 4, r, 0., c)
}
pub(super) fn line(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c)
}
pub(super) fn circle(p: Vec2, r: f32, c: Color) {
    draw_circle(p.x, p.y, r, c)
}
pub(super) fn ring(p: Vec2, r: f32, w: f32, c: Color) {
    draw_circle_lines(p.x, p.y, r, w, c)
}
/// 귀를 둥글린 바탕.
fn pill(r: Rect, round: f32, c: Color) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let k = round.min(r.h * 0.5);
    let corners = [
        (vec2(r.x + k, r.y + k), PI),
        (vec2(r.right() - k, r.y + k), PI + FRAC_PI_2),
        (vec2(r.right() - k, r.bottom() - k), 0.),
        (vec2(r.x + k, r.bottom() - k), FRAC_PI_2),
    ];
    let path: Vec<Vec2> = corners
        .into_iter()
        .flat_map(|(p, a)| pen::bow(p, Vec2::splat(k), a, a + FRAC_PI_2))
        .collect();
    pen::Pen::new().shape(&path, c);
}
pub(super) fn stroke(s: &Stroke, letters: &Letters) {
    match s {
        Stroke::Disc(p, r, c) => circle(*p, *r, *c),
        Stroke::Ring(p, r, w, c) => ring(*p, *r, *w, *c),
        Stroke::Half(p, r, w, from, c) => draw_arc(p.x, p.y, 24, *r, *from, *w, 180., *c),
        Stroke::Line(a, b, w, c) => line(*a, *b, *w, *c),
        Stroke::Wedge([a, b, d], c) => draw_triangle(*a, *b, *d, *c),
        Stroke::Diamond(p, r, c) => diamond(p.x, p.y, *r, *c),
        Stroke::Slab(r, c) => draw_rectangle(r.x, r.y, r.w, r.h, *c),
        // 엔진은 굵기의 절반만 안쪽에 그린다.
        Stroke::Frame(r, w, c) => draw_rectangle_lines(r.x, r.y, r.w, r.h, *w * 2., *c),
        Stroke::Pill(r, k, c) => pill(*r, *k, *c),
        Stroke::Text(l, c) => letters.write(l, *c, true),
    }
}
/// 글이 자리를 넘은 곳이나 서로 덮은 자리를 개발판에서 눈에 띄게 한다. 게임은 멈추지 않는다.
pub(super) fn flag(on: bool, r: Rect) {
    if on && cfg!(feature = "dev") {
        draw_rectangle_lines(r.x - 3., r.y - 3., r.w + 6., r.h + 6., 6., RED);
    }
}
impl Panel {
    /// 자리표에서 `which`가 고른 것만 그린다.
    pub(super) fn lay(&self, sheet: &Sheet, which: impl Fn(&Seat) -> bool) {
        for seat in sheet.seats().iter().filter(|s| which(s)) {
            for s in &seat.ink {
                stroke(s, &self.letters);
            }
        }
    }
    /// 세로로 든 폰에 돌려 달라고 한다.
    pub(super) fn turned(&self, loom: &Loom) {
        draw_rectangle(0., -3000., self.width, 6540., color_u8!(5, 18, 29, 243));
        let pane = signs::turned(self.width, loom);
        let still = Scroll::default();
        if let Some((r, _)) = pane.spots(still).find(|s| *s.1) {
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 7., BRASS);
            diamond(r.right() - 23., r.center().y, 7., ICE);
        }
        for (l, title) in pane.lines(still) {
            self.letters
                .write(&l, if *title { WHITE } else { ICE }, true);
        }
    }
    pub fn background(&self, w: &World, show: &crate::hook::Show, alpha: f32, height: f32) {
        if self.at_title() {
            self.backdrop(show);
            return;
        }
        if crate::district::draw(
            &self.district,
            w.route.room,
            vec2(self.width, height),
            (w.seen_body(alpha).mid() - 480.) / 480.,
            w.ticks as f32 + alpha,
        ) {
            return;
        }
        let width = self.width;
        let sky = cover(vec2(width, height), vec2(16., 9.));
        draw_texture_ex(
            &self.sky,
            sky.x,
            sky.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(sky.size()),
                ..Default::default()
            },
        );
        let shade = [
            (5, 22, 35),
            (57, 18, 43),
            (7, 52, 45),
            (63, 21, 11),
            (37, 17, 68),
        ][(w.route.room as usize).saturating_sub(2) % 5];
        let dusk = Color::from_rgba(shade.0, shade.1, shade.2, 88);
        if crate::hook::air::LIVELY {
            // Use the room tint as the veil base. The room viewport is fixed.
            crate::hook::air::veil(vec2(width, height), width * 0.5, 0.5, w.ticks as f32, dusk);
        } else {
            draw_rectangle(0., (540. - height) * 0.5, width, height, dusk);
        }
        for i in 0..62 {
            let t = w.ticks as f32 * 0.01 + i as f32;
            let x = ((i * 173) as f32 + 14. * t.sin()) % width;
            let y = 500. - ((i * 97) as f32 + t * 9.) % 435.;
            draw_circle(x, y, 1. + t.cos() * 0.6, Color::new(1., 0.85, 0.54, 0.62));
        }
    }
}
