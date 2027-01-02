//! Material cutouts from the station study. All destinations are world units.
//! The through arches only fill the fascia below a continuous collision run.
use super::*;
use crate::hook::{Cell, Tile};
use crate::opening::{GALLERY, PLATFORM};

thread_local! {
    static MASON: Texture2D = Texture2D::from_file_with_format(
        include_bytes!("../../../assets/painted/section.png"),Some(ImageFormat::Png));
}
const PORCH: Rect = Rect::new(3., 3., 408., 453.);
const STONE: Rect = Rect::new(419., 3., 598., 90.);
const BEAM: Rect = Rect::new(419., 99., 528., 94.);
const PIER: Rect = Rect::new(419., 215., 100., 203.);
const ARCH: Rect = Rect::new(714., 215., 165., 164.);
const LEDGE: Rect = Rect::new(420., 4., 595., 36.);

// 종탑 석대에서 검표구까지 이어지는 교량. 계단 단면과 난간 아래의
// 홍예는 걷는 면과 분리하고, 열리는 동쪽 검표문과 원웨이 선반은 덮지 않는다.
fn market_bridge(f: &Frame, view: Rect) {
    if !view.overlaps(&Rect::new(1680., 2080., 840., 320.)) {
        return;
    }
    let map = &f.world.line.map;
    let solid = |a, b, y| (a..b).all(|x| map.get(Cell(x, y)) == Tile::Stone);
    let stone = color_u8!(216, 210, 207, 255);
    let shadow = color_u8!(97, 113, 142, 255);
    // 거리 아래는 좁은 창을 반복하는 대신 큰 교각 두 경간을 보여 준다.
    if (54..60).all(|y| solid(42, 63, y)) {
        MARKET.with(|tex| {
            backdrop(
                Vec2::ZERO,
                view,
                Rect::new(1680., 2160., 840., 240.),
                tex,
                Rect::new(475., 322., 430., 156.),
                shadow,
            )
        });
    }
    MASON.with(|tex| {
        let put = |src, rect, tint| backdrop(Vec2::ZERO, view, rect, tex, src, tint);
        if solid(44, 48, 52) && solid(44, 48, 53) {
            put(
                Rect::new(432., 265., 73., 140.),
                Rect::new(1760., 2080., 160., 80.),
                shadow,
            );
            put(BEAM, Rect::new(1760., 2080., 160., 80.), stone);
        }
        if solid(48, 51, 53) {
            put(
                Rect::new(419., 99., 175., 94.),
                Rect::new(1920., 2120., 120., 40.),
                stone,
            );
        }
        for (a, b) in [(42, 44), (51, 63)] {
            if solid(a, b, 54) {
                let width = (b - a) as f32 * 40.;
                put(
                    Rect::new(LEDGE.x, LEDGE.y, width, LEDGE.h),
                    Rect::new(a as f32 * 40., 2160., width, 23.),
                    stone,
                );
            }
        }
    });
}

// 인쇄실을 받치는 교각과 아래 정비층은 같은 두 경간을 쓴다.
// 어두운 뒤쪽 아케이드는 발판보다 뒤에, 석재 마감은 실제 벽에만 붙인다.
pub(super) fn undercroft(view: Rect) {
    let bay = Rect::new(640., 2400., 1040., 340.);
    if !view.overlaps(&bay) {
        return;
    }
    MARKET.with(|tex| {
        backdrop(
            Vec2::ZERO,
            view,
            bay,
            tex,
            Rect::new(38., 306., 760., 172.),
            color_u8!(113, 135, 158, 255),
        )
    });
    MASON.with(|tex| {
        let shadow = color_u8!(147, 164, 180, 255);
        for (x, width) in [(960., 280.), (1240., 120.)] {
            backdrop(
                Vec2::ZERO,
                view,
                Rect::new(x, 2440., width, 80.),
                tex,
                ARCH,
                shadow,
            );
        }
        for x in [940., 1340.] {
            backdrop(
                Vec2::ZERO,
                view,
                Rect::new(x, 2520., 40., 200.),
                tex,
                PIER,
                shadow,
            );
        }
    });
}

pub(super) fn dress(f: &Frame, view: Rect) {
    market_bridge(f, view);
    if view.overlaps(&Rect::new(640., 2280., 1040., 280.)) {
        MASON.with(|tex| {
            let put = |src, dst, tint| backdrop(Vec2::ZERO, view, dst, tex, src, tint);
            let stone = color_u8!(144, 156, 173, 255);
            // 서쪽 옹벽의 재료 경계와 추 왼쪽을 받치는 부벽.
            put(PIER, Rect::new(640., 2400., 40., 160.), stone);
            put(PIER, Rect::new(760., 2400., 40., 160.), stone);
            put(BEAM, Rect::new(1360., 2280., 320., 120.), stone);
            put(PIER, Rect::new(1360., 2280., 52., 120.), stone);
            put(LEDGE, Rect::new(1080., 2520., 280., 40.), stone);
        });
    }
    if !view.overlaps(&Rect::new(-480., 880., 1880., 1560.)) {
        return;
    }
    let map = &f.world.line.map;
    MASON.with(|tex| {
        let put = |src, dst, tint| backdrop(Vec2::ZERO, view, dst, tex, src, tint);
        let sun = color_u8!(255, 249, 236, 255);
        let shade = color_u8!(184, 196, 212, 255);
        let deep = color_u8!(121, 137, 161, 255);
        if view.y < PLATFORM + 100. {
            // The west wall catches the morning light. Leave the train and
            // crane visible between the hanging flag and the eastern spring.
            put(LEDGE, Rect::new(0., 880., 840., 40.), shade);
            put(PORCH, Rect::new(-86., 884., 285., PLATFORM - 884.), sun);
            put(ARCH, Rect::new(685., 890., 155., 154.), sun);
            put(PIER, Rect::new(800., 1034., 40., 166.), shade);
            put(STONE, Rect::new(40., PLATFORM, 600., 90.), sun);
        }
        // The lower gallery is a narrower working deck. Both lift and
        // broken lip keep their exposed moving parts in front of the beam.
        if view.bottom() > 1600. && view.y < GALLERY + 120. {
            put(BEAM, Rect::new(160., GALLERY, 720., 94.), shade);
            for (x, y) in [(880., 1640.), (960., 1600.)] {
                put(LEDGE, Rect::new(x, y, 80., 40.), shade);
            }
        }
        if view.bottom() < 1800. {
            return;
        }
        // Two spans above the press. Keep the west hatch and east drop clear.
        let mut span = crate::station::PRESS_WELL;
        if span.all(|x| map.get(Cell(x, 54)) == Tile::Stone) {
            put(BEAM, Rect::new(960., 2160., 280., 40.), shade);
        }
        // The two landings flank the lower roller floor. Leave the east
        // maintenance shaft clear once the service grates open.
        for (first, end) in [(19, 24), (31, 34)] {
            if (first..end).all(|x| map.get(Cell(x, 57)) == Tile::Stone) {
                let left = first as f32 * 40.;
                let width = (end - first) as f32 * 40.;
                put(ARCH, Rect::new(left, 2314., width, 126.), deep);
                put(
                    PIER,
                    Rect::new(if first == 19 { 922. } else { left }, 2314., 38., 126.),
                    shade,
                );
            }
        }
        // The lintel stops above the destructible three-cell jamb.
        put(PIER, Rect::new(640., 1920., 40., 120.), shade);
        // Cut the masonry at every real opening, including the breakable wall.
        for (row, start, end) in [
            (46, 8, 10),
            (47, 14, 21),
            (48, 12, 21),
            (52, 17, 26),
            (54, 3, 24),
            (57, 19, 34),
            (crate::station::PRESS_FLOOR, 24, 31),
        ] {
            let y = row as f32 * 40.;
            if view.bottom() < y || view.y > y + 40. {
                continue;
            }
            let mut run = start;
            for x in start..=end {
                if x == end || map.get(Cell(x, row)) != Tile::Stone || (row == 48 && x == 16) {
                    if x > run {
                        let width = (x - run) as f32 * 40.;
                        let src = if row == 48 && run > 16 {
                            Rect::new(435., 358., 68., 52.)
                        } else {
                            Rect::new(LEDGE.x, LEDGE.y, width.min(LEDGE.w), LEDGE.h)
                        };
                        let tint = if row == 54 { shade } else { deep };
                        put(src, Rect::new(run as f32 * 40., y, width, 40.), tint);
                    }
                    run = x + 1;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masonry_ends_at_the_drop_lift_and_fracture() {
        let world = World::arrival();
        let map = &world.line.map;
        for (x, end, y) in [(1, 16, 30), (4, 22, 42), (22, 24, 41), (24, 26, 40)] {
            for i in x..end {
                assert_eq!(map.get(Cell(i, y)), Tile::Stone);
            }
        }
        for x in 16..20 {
            assert_eq!(map.get(Cell(x, 30)), Tile::Air);
        }
        assert_eq!(map.get(Cell(3, 42)), Tile::Air);
        for y in 48..51 {
            assert_eq!(map.get(Cell(16, y)), Tile::Stone);
        }
        assert_ne!(map.get(Cell(16, 51)), Tile::Stone);
    }
}
