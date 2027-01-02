//! 상층 유리 지붕의 주철. 그림 안의 받침점에 맞춰 두고 충돌면은 지형에 맡긴다.
use super::*;

#[derive(Clone, Copy)]
struct Fitting(Rect, Vec2);

const COLUMN: Fitting = Fitting(Rect::new(4., 4., 134., 355.), vec2(67., 352.));
const BRACKET: Fitting = Fitting(Rect::new(140., 4., 346., 353.), vec2(2., 350.));
const RAIL: Fitting = Fitting(Rect::new(608., 4., 349., 146.), vec2(174., 143.));

impl Fitting {
    fn bounds(self, at: Vec2, scale: f32, flip: bool) -> Rect {
        let Self(src, p) = self;
        let x = if flip { src.w - p.x } else { p.x };
        Rect::new(
            at.x - x * scale,
            at.y - p.y * scale,
            src.w * scale,
            src.h * scale,
        )
    }
}
pub(super) fn frame(view: Rect, edge: bool) {
    if !view.overlaps(&Rect::new(-20., 910., 2840., 1500.)) {
        return;
    }
    thread_local! {
        static IRON: Texture2D = Texture2D::from_file_with_format(
            include_bytes!("../../tools/nano_banana/opening_environment/station-props-atlas.png"), Some(ImageFormat::Png));
    }
    let place = |part: Fitting, x, y, scale, flip| {
        let area = part.bounds(vec2(x, y), scale, flip);
        if !view.overlaps(&area) {
            return;
        }
        IRON.with(|tex| {
            draw_texture_ex(
                tex,
                area.x,
                area.y,
                if y > 1700. || (y == 1680. && x < 640.) {
                    color_u8!(171, 188, 194, 255)
                } else {
                    WHITE
                },
                DrawTextureParams {
                    source: Some(part.0),
                    dest_size: Some(vec2(area.w, area.h)),
                    flip_x: flip,
                    ..Default::default()
                },
            )
        });
    };
    if edge {
        // 벽의 세로 이음쇠는 지형 앞, 길잡이와 작동 부품 뒤에 둔다.
        for (x, bottom, height) in [
            (820., 1200., 280.),
            (820., 1440., 240.),
            (1700., 1600., 120.),
            (2600., 1400., 200.),
            (2600., 1600., 200.),
            (180., 1860., 140.),
            (180., 2000., 140.),
            (18., 1440., 240.),
            (18., 1680., 240.),
            (18., 1920., 240.),
            (18., 2160., 240.),
        ] {
            place(COLUMN, x, bottom, height / 352., false);
        }

        return;
    }
    // The rail terminates before the broken lip. Its gaps frame the train.
    for x in [182., 519.] {
        place(RAIL, x, 1200., 0.30, false);
    }
    // 위층의 이음은 채광창 끝에, 아래층 지주는 세탁소가 빠진 빈자리 밖에 둔다.
    for (x, y, h) in [
        // 석교의 녹청 받침 아래에서 수거대까지 이어지는 두 기둥.
        (178., 1680., 400.),
        (608., 1680., 400.),
        (799., 1680., 240.),
        (1080., 1600., 340.),
        (180., 2160., 160.),
        (812., 2160., 240.),
        (946., 2160., 320.),
        (1348., 2160., 320.),
        (1680., 2160., 400.),
        (2070., 2000., 240.),
        (2520., 2160., 400.),
    ] {
        place(COLUMN, x, y, h / 352., false);
    }
    // 다락 보를 받친 신호소 주철이 지하의 발권기와 인쇄기 사이 축을 받친다.
    for (x, mirror) in [(958., false), (1220., true)] {
        place(COLUMN, x, 2160., 200. / 352., mirror);
        place(BRACKET, x, 2089., 0.36, mirror);
        place(COLUMN, x, 2400., 240. / 352., mirror);
        place(BRACKET, x, 2270., 0.32, mirror);
    }
    // 인방 양쪽 받침은 아래의 파손 경계를 비운다.
    for mirror in [false, true] {
        place(BRACKET, 660., 2019., 0.17, mirror);
    }
    // 동쪽 승강기 점검단의 실제 아랫면을 보에 연결한다.
    for (x, mirror) in [(880., false), (960., true)] {
        place(BRACKET, x, 1239., 0.214, mirror);
    }
    place(BRACKET, 1680., 1876., 0.32, false);
    // 검표 전선이 걸린 시장 쪽 지지각. 나루와 안내판의 높이를 비운다.
    place(BRACKET, 2520., 1900., 0.4, true);

    // 동쪽 외벽의 점검발판은 하역 회랑 안쪽과 분리되어 있다.
    place(COLUMN, 2580., 1720., 120. / 352., false);
    place(BRACKET, 2580., 1705., 0.30, false);
    place(BRACKET, 2640., 1500., 0.40, false);
    place(RAIL, 2720., 1360., 160. / 349., false);
    // 천막 아래까지 지나갈 수 있도록 직물 가게를 서로 다른 높이의 두 보에 얹는다.
    let y = crate::station::FABRIC.y;
    for (x, foot, mirror) in [(1930., 2120., false), (2070., 2160., true)] {
        place(COLUMN, x, foot, (foot - y) / 352., mirror);
        place(BRACKET, x, y + 70., 0.2, mirror);
    }
    // 거주 구역과 채광창이 만나는 보에서 직물을 내린다.
    place(BRACKET, 2070., 1876., 0.32, true);
    place(BRACKET, 2070., 1876., 0.32, false);
    place(RAIL, 2000., y, 160. / 349., false);
    // 아래 분류로에서 올려다보이는 점검교는 동쪽 하역 회랑과 수평을 이룬다.
    use crate::opening::{BRIDGE_END, BRIDGE_START, DOCK, QUAY_END, QUAY_START};
    let west = BRIDGE_START as f32 * crate::hook::TILE;
    let join = BRIDGE_END as f32 * crate::hook::TILE;
    let east = QUAY_END as f32 * crate::hook::TILE;
    for n in 0..3 {
        let width = (join - west) / 3.;
        place(
            RAIL,
            west + (n as f32 + 0.5) * width,
            DOCK,
            width / 349.,
            false,
        );
    }
    for (x, mirror) in [(west, false), (join, true)] {
        place(BRACKET, x, DOCK + 70., 0.20, mirror);
        place(COLUMN, x, 1600., 120. / 352., mirror);
    }
    let mouth = QUAY_START as f32 * crate::hook::TILE;
    for (x, mirror) in [(mouth, false), (east, true)] {
        place(COLUMN, x, DOCK, (DOCK - 1240.) / 352., mirror);
        place(BRACKET, x, 1360., 0.35, mirror);
    }
    // 시장 처마 위에는 회랑을 지탱하는 보의 아래쪽만 보인다.
    for (x, mirror) in [(mouth + 40., false), (east, true)] {
        place(BRACKET, x, DOCK + 164., 0.36, mirror);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mirrored_iron_meets_the_same_beam_and_keeps_the_floor() {
        let a = BRACKET.bounds(vec2(0., 0.), 0.35, false);
        let b = BRACKET.bounds(vec2(0., 0.), 0.35, true);
        assert!((a.x + b.right()).abs() < 0.001);
        assert_eq!(a.y, b.y);
        let column = COLUMN.bounds(vec2(820., 1200.), 280. / 352., false);
        assert_eq!(column.y, 920.);
        assert!(column.bottom() < 1203.);
    }
}
