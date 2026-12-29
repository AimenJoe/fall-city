//! 미술 자료실의 조각들(종, 종틀, 탄). 움직임과 빛은 부르는 쪽이 코드로 얹는다.
//! 표와 그림은 `tools/painted/kit.py`가 굽는다.
use macroquad::prelude::*;
mod table;
use table::{ARCH, BOARD, CHAIN, GATE, SWAG};
pub use table::{BELL, BOLT, FRAME, LIT, RETURN};

thread_local!(static ART: &'static Texture2D = {
    let png = include_bytes!("../../assets/painted/kit.png");
    let art = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
    art.set_filter(FilterMode::Linear);
    // 창이 닫힌 뒤에 그림을 돌려주려 하지 않도록 게임이 끝날 때까지 쥔다.
    Box::leak(Box::new(art))
});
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
    /// 조각의 `from`부터 `to`까지(그림의 점)를 잘라 왼쪽 위 `at`에 너비 `wide`로 놓는다. 높이는 `tall`점까지다.
    fn strip(&self, (from, to): (f32, f32), tall: f32, flip: bool, at: Vec2, wide: f32) {
        let density = screen_height() * screen_dpi_scale() / 540.;
        let mut r = self.source(density);
        let k = r.w / self.size.0;
        r = Rect::new(r.x + from * k, r.y, (to - from) * k, tall * k);
        let set = DrawTextureParams {
            dest_size: Some(vec2(wide, tall / table::DENSE)),
            source: Some(r),
            flip_x: flip,
            ..Default::default()
        };
        ART.with(|art| draw_texture_ex(art, at.x, at.y, WHITE, set));
    }
    /// 잡는 점을 `at`에 놓고 그 점을 축으로 돌린다. `scale.x`가 음수면 좌우를 뒤집는다.
    pub fn draw(&self, at: Vec2, turn: f32, scale: Vec2, tint: Color) {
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

/// 널의 양 끝을 감싼 쇠의 너비와, 되풀이할 널 한 장이 그림에서 놓인 자리.
const CLASP: f32 = 36.;
const PLANK: (f32, f32) = (241., 298.);
/// 천이 늘어진 세 폭. 폭마다 통째로 움직여 천이 잘려 보이지 않는다.
const FOLDS: [(f32, f32); 3] = [(40., 130.), (130., 226.), (226., 344.)];
/// 왼쪽 위가 `at`이고 너비가 `wide`인 널. 양 끝의 쇠는 그대로 두고 사이를 널로 채운다.
/// `off`는 그 자리의 널이 처지거나 떨리는 만큼이다. 넓은 널에는 기운 천을 단다.
pub fn board(at: Vec2, wide: f32, off: impl Fn(f32) -> Vec2) {
    let side = CLASP / table::DENSE;
    let inner = wide - 2. * side;
    // 천은 널 뒤에서 늘어진다.
    let cloth = SWAG.size.0 / table::DENSE;
    let hung = (inner / 98.) as i32;
    for i in 0..hung {
        let mid = at.x + side + inner * (i as f32 + 0.5) / hung as f32;
        for (a, b) in FOLDS {
            let p = vec2(mid + a / table::DENSE - cloth * 0.5, at.y + 12.);
            let w = (b - a) / table::DENSE;
            SWAG.strip((a, b), SWAG.size.1, false, p + off(p.x + w * 0.5), w);
        }
    }
    let n = (inner / 18.).round().max(1.);
    let w = inner / n;
    for i in 0..n as usize {
        let p = at + vec2(side + i as f32 * w, 0.);
        BOARD.strip(PLANK, 43., i % 2 == 1, p + off(p.x + w * 0.5), w);
    }
    for (x, from) in [(0., 0.), (wide - side, BOARD.size.0 - CLASP)] {
        let p = at + vec2(x, 0.);
        BOARD.strip(
            (from, from + CLASP),
            BOARD.size.1,
            false,
            p + off(p.x + side * 0.5),
            side,
        );
    }
}
/// 발치 가운데가 `foot`인 문. 안쪽 테의 색은 표지와 같다. 막히면 창살이 닫힌다.
pub fn door(foot: Vec2, shut: bool, color: Color) {
    const BIG: f32 = 1.15;
    let size = Vec2::splat(BIG);
    ARCH.draw(foot, 0., size, WHITE);
    // 열린 자리의 반 너비와, 둥근 윗부분이 시작하는 높이.
    let (r, high) = (21. * BIG, 59. * BIG);
    let top = foot - vec2(0., high);
    for d in [-1., 1.] {
        draw_line(foot.x + r * d, foot.y, foot.x + r * d, top.y, 2.5, color);
    }
    let at = |i: i32| top + Vec2::from_angle(std::f32::consts::PI * (1. + i as f32 / 12.)) * r;
    for i in 0..12 {
        let (a, b) = (at(i), at(i + 1));
        draw_line(a.x, a.y, b.x, b.y, 2.5, color);
    }
    if shut {
        GATE.draw(foot, 0., size * vec2(0.86, 1.1), WHITE);
    }
}
/// `foot`에서 위로 `high`만큼 이어지는 사슬.
pub fn chain(foot: Vec2, high: f32) {
    // 위아래 끝 고리가 겹치며 이어진다.
    let step = (CHAIN.size.1 - 2. * CHAIN.pivot.1) / table::DENSE;
    for i in 1..=(high / step).ceil() as i32 {
        let top = foot - vec2(0., i as f32 * step);
        CHAIN.draw(top, 0., Vec2::ONE, WHITE);
    }
}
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
        let end = p(-30. - 3. * beat, 0.);
        tail(p(-3., -5.), p(-3., 5.), end + vec2(-4. * face, 0.), ink);
        tail(
            p(-3., -3.4),
            p(-3., 3.4),
            end,
            color_u8!(255, 190, 120, 235),
        );
    }
    let piece = if returned { RETURN } else { BOLT };
    let k = wide / (piece.size.0 / table::DENSE);
    // 날아오는 탄은 왼쪽을, 되쳐 낸 탄은 오른쪽을 보고 그려졌다.
    let side = if returned { face } else { -face };
    piece.draw(mid, 0., vec2(k * side.signum(), k), WHITE);
    if !returned {
        // 위험한 끝은 거의 흰 빛이다.
        let tip = p(wide * 0.5 - 4., 0.);
        draw_circle(
            tip.x,
            tip.y,
            2.2 + 0.4 * beat,
            color_u8!(255, 246, 226, 255),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALL: [Piece; 10] = [
        BOARD, SWAG, CHAIN, ARCH, GATE, BELL, LIT, FRAME, BOLT, RETURN,
    ];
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
    /// 울려도 종은 제자리에서 빛만 바뀐다.
    #[test]
    fn both_bells_hang_from_the_same_loop() {
        assert_eq!((BELL.size, BELL.pivot), (LIT.size, LIT.pivot));
        // 종틀에 건 종이 바닥에 끌리지 않는다.
        assert!(BELL.drop() + 4. < FRAME.drop());
    }
}
