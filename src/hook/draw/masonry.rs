//! 같은 물리 칸에 위치별 재료를 고른다. 배경과 인물은 이 경로를 타지 않는다.
use super::*;

pub(super) fn covers(Cell(x, y): Cell) -> bool {
    // 서쪽 경계 너머의 고정 벽도 같은 석재. 시장·집수장에는 적용하지 않는다.
    (27..=57).contains(&y) && x <= if y < 45 { 26 } else { 20 }
}

pub(super) struct Kit {
    pub stone: Part,
    pub brick: Part,
    pub cap_stone: Part,
    pub cap_brick: Part,
    pub plank: Part,
    pub pillar: Part,
}
const COMMON: Kit = Kit {
    stone: sheet::STONE,
    brick: sheet::BRICK,
    cap_stone: sheet::CAP_STONE,
    cap_brick: sheet::CAP_BRICK,
    plank: sheet::PLANK,
    pillar: sheet::PILLAR,
};
include!("station_kit.rs");
pub(super) struct Surface<'a> {
    pub kit: &'static Kit,
    texture: &'a Texture2D,
    scale: f32,
}
impl Show {
    pub(super) fn surface(&self, station: bool) -> Surface<'_> {
        if station {
            let texture = self.station_tiles.get_or_init(|| {
                Texture2D::from_file_with_format(
                    include_bytes!("../../../assets/painted/station-masonry.png"),
                    Some(ImageFormat::Png),
                )
            });
            Surface {
                kit: &STATION,
                texture,
                scale: 1.,
            }
        } else {
            let (texture, scale) = self.sheet();
            Surface {
                kit: &COMMON,
                texture,
                scale,
            }
        }
    }
}
impl Surface<'_> {
    pub(super) fn strip(&self, p: Part, at: Vec2) {
        let k = self.scale;
        draw_texture_ex(
            self.texture,
            at.x,
            at.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(p.w, p.h) / DENSE),
                source: Some(Rect::new(p.x * k, p.y * k, p.w * k, p.h * k)),
                ..Default::default()
            },
        );
    }
    /// 칸 하나. 무늬가 네 칸마다 이어진다.
    pub(super) fn cell(&self, p: Part, c: Cell, at: Vec2, tint: Color) {
        let u = c.0.rem_euclid(4) as f32 * 96.;
        let v = c.1.rem_euclid(4) as f32 * 96.;
        let (art, k) = (self.texture, self.scale);
        draw_texture_ex(
            art,
            at.x,
            at.y,
            tint,
            DrawTextureParams {
                dest_size: Some(Vec2::splat(TILE + 0.3)),
                source: Some(Rect::new(
                    (p.x + u + 0.5) * k,
                    (p.y + v + 0.5) * k,
                    95. * k,
                    95. * k,
                )),
                ..Default::default()
            },
        );
    }
    pub(super) fn cap(&self, p: Part, c: Cell, at: Vec2, tint: Color) {
        let u = c.0.rem_euclid(4) as f32 * 96.;
        let (art, k) = (self.texture, self.scale);
        draw_texture_ex(
            art,
            at.x - 0.2,
            at.y - 4.,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(TILE + 0.5, p.h / DENSE)),
                source: Some(Rect::new((p.x + u) * k, p.y * k, 96. * k, p.h * k)),
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_station_replaces_the_common_geometry() {
        for c in [Cell(1, 35), Cell(25, 40), Cell(9, 51), Cell(16, 53)] {
            assert!(covers(c));
        }
        for c in [Cell(27, 42), Cell(22, 51), Cell(18, 68)] {
            assert!(!covers(c));
        }
        for (a, b) in [
            (STATION.stone, COMMON.stone),
            (STATION.brick, COMMON.brick),
            (STATION.plank, COMMON.plank),
            (STATION.pillar, COMMON.pillar),
            (STATION.cap_stone, COMMON.cap_stone),
            (STATION.cap_brick, COMMON.cap_brick),
        ] {
            assert_eq!((a.w, a.h, a.px, a.py), (b.w, b.h, b.px, b.py));
            assert!(a.x >= 2. && a.y >= 2. && a.x + a.w <= 1022. && a.y + a.h <= 798.);
        }
    }
}
