//! 미술 자료실의 조각들(종, 종틀, 탄). 움직임과 빛은 부르는 쪽이 코드로 얹는다.
//! 표와 그림은 `tools/painted/kit.py`가 굽는다.
use macroquad::prelude::*;
mod table;
pub use table::{BELL, BOLT, FRAME, LIT, RETURN};

/// 한 장에 모은 조각 하나. 자리와 크기는 그림의 점이다.
#[derive(Clone, Copy)]
pub struct Piece {
    at: (f32, f32),
    /// 반으로 줄인 것이 있는 자리.
    half: (f32, f32),
    size: (f32, f32),
    /// 조각 안에서 잡는 점. 종은 고리의 한가운데다.
    pivot: (f32, f32),
}
impl Piece {
    /// 잡는 점에서 아랫변까지. 게임 단위.
    pub const fn drop(&self) -> f32 {
        (self.size.1 - self.pivot.1) / table::DENSE
    }
    fn source(&self, density: f32) -> Rect {
        let (k, (x, y)) = if density > table::DENSE * 0.5 {
            (1., self.at)
        } else {
            (0.5, self.half)
        };
        Rect::new(x, y, self.size.0 * k, self.size.1 * k)
    }
    /// 잡는 점을 `at`에 놓고 그 점을 축으로 돌린다. `scale.x`가 음수면 좌우를 뒤집는다.
    pub fn draw(&self, at: Vec2, turn: f32, scale: Vec2, tint: Color) {
        thread_local!(static ART: &'static Texture2D = {
            let png = include_bytes!("../../assets/painted/kit.png");
            let art = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
            art.set_filter(FilterMode::Linear);
            // 창이 닫힌 뒤에 그림을 돌려주려 하지 않도록 게임이 끝날 때까지 쥔다.
            Box::leak(Box::new(art))
        });
        let flip = scale.x < 0.;
        let size = Vec2::from(self.size) / table::DENSE * scale.abs();
        let mut pivot = Vec2::from(self.pivot) / table::DENSE * scale.abs();
        if flip {
            pivot.x = size.x - pivot.x;
        }
        let density = screen_height() * screen_dpi_scale() / 540.;
        ART.with(|art| {
            draw_texture_ex(
                art,
                at.x - pivot.x,
                at.y - pivot.y,
                tint,
                DrawTextureParams {
                    dest_size: Some(size),
                    source: Some(self.source(density)),
                    rotation: turn,
                    flip_x: flip,
                    pivot: Some(at),
                    ..Default::default()
                },
            );
        });
    }
}
/// 종의 고리에서 몸통 한가운데까지.
pub const BODY: f32 = 34.;
/// 고리의 바깥 반지름.
pub const LOOP: f32 = 9.;

/// 아직 울리지 않은 종을 두르고 숨 쉬는 가는 고리. 종틀 뒤에 그린다.
pub fn call(top: Vec2, time: f32) {
    let k = 0.5 + 0.5 * (time * 0.07).sin();
    let (y, r) = (top.y + BODY, 50. + 7. * k);
    draw_circle_lines(top.x, y, r + 1., 4.5, Color::new(0.06, 0.09, 0.17, 0.32));
    draw_circle_lines(top.x, y, r, 2.5, Color::new(1., 0.93, 0.72, 0.7));
}
/// 종 하나. `top`은 고리의 한가운데, `time`은 멈추면 함께 멎는 틱.
/// 울리기 전에는 `call`의 고리가 부르고, 울린 뒤에는 마름모가 켜져 둘레가 은은히 밝다.
/// 고리의 있고 없음과 켜진 마름모로 갈리므로 색을 몰라도 읽힌다.
pub fn bell(top: Vec2, turn: f32, rung: bool, time: f32) {
    let mid = top + Vec2::from_angle(turn).rotate(vec2(0., BODY));
    if rung {
        for i in 0..12 {
            let r = 62. - 3.4 * i as f32;
            draw_circle(mid.x, mid.y, r, Color::new(1., 0.86, 0.55, 0.024));
        }
        LIT.draw(top, turn, Vec2::ONE, WHITE);
        // 마름모의 빛. 종이 기울면 함께 기운다.
        let glow = 0.75 + 0.25 * (time * 0.05).sin();
        for (x, y, r) in [(0., 30.3, 11.), (-11.3, 31.5, 7.), (11., 31.5, 7.)] {
            let p = top + Vec2::from_angle(turn).rotate(vec2(x, y));
            draw_poly(
                p.x,
                p.y,
                4,
                r,
                turn.to_degrees(),
                Color::new(1., 0.93, 0.72, 0.28 * glow),
            );
        }
    } else {
        BELL.draw(top, turn, Vec2::ONE, color_u8!(226, 222, 230, 255));
    }
}
/// 날아가는 탄. `face`는 가는 쪽. 그림의 길이는 맞는 자리의 너비와 같다.
/// 날아오는 것은 한 줄로 가늘어지는 꼬리, 되쳐 낸 것은 두 갈래로 벌어지는 꼬리다.
pub fn bolt(mid: Vec2, wide: f32, face: f32, returned: bool, time: f32) {
    let ink = Color::new(0.06, 0.09, 0.17, 0.8);
    let p = |x: f32, y: f32| mid + vec2(x * face, y);
    let tail = |a: Vec2, b: Vec2, end: Vec2, c: Color| draw_triangle(a, b, end, c);
    let beat = (time * 0.9).sin();
    if returned {
        for side in [-1., 1.] {
            let end = p(-27. - 2. * beat, 11. * side);
            tail(
                p(-1., 0.),
                p(-4., 7.5 * side),
                end + vec2(-3. * face, 1.5 * side),
                ink,
            );
            tail(
                p(-1., 1. * side),
                p(-4., 6. * side),
                end,
                color_u8!(214, 246, 255, 235),
            );
        }
    } else {
        // 굵은 꼬리. 점선 위를 지날 때도 둥근 점과 섞이지 않는다.
        let end = p(-36. - 3. * beat, 0.);
        tail(p(-1., -7.5), p(-1., 7.5), end + vec2(-6. * face, 0.), ink);
        tail(p(-2., -5.), p(-2., 5.), end, color_u8!(255, 190, 120, 245));
        tail(p(-2., -2.), p(-2., 2.), end * 0.4 + mid * 0.6, WHITE);
    }
    let piece = if returned { RETURN } else { BOLT };
    let k = wide / (piece.size.0 / table::DENSE);
    // 날아오는 탄은 왼쪽을, 되쳐 낸 탄은 오른쪽을 보고 그려졌다.
    let side = if returned { face } else { -face };
    piece.draw(mid, 0., vec2(k * side.signum(), k), WHITE);
    if !returned {
        // 위험한 끝은 거의 흰 쐐기다. 조준 점처럼 둥글지 않다.
        let nose = p(wide * 0.5 + 2.5 + 0.8 * beat, 0.);
        let root = wide * 0.5 - 7.;
        tail(
            p(root - 1., -6.),
            p(root - 1., 6.),
            nose + vec2(2.5 * face, 0.),
            ink,
        );
        tail(
            p(root, -4.),
            p(root, 4.),
            nose,
            color_u8!(255, 246, 226, 255),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALL: [Piece; 5] = [BELL, LIT, FRAME, BOLT, RETURN];
    /// 구운 그림의 크기가 표와 맞고, 조각끼리 겹치지 않는다.
    #[test]
    fn the_baked_kit_matches_its_table() {
        let png = include_bytes!("../../assets/painted/kit.png");
        let size = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as f32;
        assert_eq!((size(16), size(20)), table::SIZE);
        let spots: Vec<_> = ALL
            .iter()
            .flat_map(|p| [p.source(9.), p.source(0.)])
            .collect();
        for (i, a) in spots.iter().enumerate() {
            assert!(a.right() <= table::SIZE.0 && a.bottom() <= table::SIZE.1);
            assert!(spots[i + 1..].iter().all(|b| !a.overlaps(b)));
        }
    }
    /// 종탑에서 칼빛이 종에 닿아 보이면 울린다. 판정은 그려진 아랫입보다 한 단위 넘게 좁지도 넓지도 않다.
    #[test]
    fn the_belfry_bell_rings_where_it_is_painted() {
        let wide = BELL.size.0 / table::DENSE;
        assert!((crate::route::BELL.w - wide).abs() <= 1., "{wide}");
    }
    /// 울려도 종은 제자리에서 빛만 바뀐다.
    #[test]
    fn both_bells_hang_from_the_same_loop() {
        assert_eq!((BELL.size, BELL.pivot), (LIT.size, LIT.pivot));
        // 종틀에 건 종이 바닥에 끌리지 않는다.
        assert!(BELL.drop() + 4. < FRAME.drop());
    }
}
