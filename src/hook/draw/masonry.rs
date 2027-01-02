//! 같은 물리 칸에 위치별 재료를 고른다. 배경과 인물은 이 경로를 타지 않는다.
use super::*;

pub(super) fn covers(Cell(x, y): Cell) -> bool {
    // 급기관 아래 인쇄실 교각까지 역 석재를 쓴다. 집수장과 추는 기존 재료.
    ((26..=60).contains(&x) && (26..30).contains(&y))
        || ((16..42).contains(&x) && (57..=63).contains(&y))
        || ((64..66).contains(&x) && (27..40).contains(&y))
        || ((66..70).contains(&x) && (y == 34 || y == 42))
        || ((42..48).contains(&x) && (41..=43).contains(&y))
        || ((44..52).contains(&x) && (49..54).contains(&y))
        || ((22..=57).contains(&y) && x <= if y < 45 { 26 } else { 20 })
        || ((30..=42).contains(&y) && (26..=crate::opening::QUAY_START).contains(&x))
        || ((30..=37).contains(&y)
            && (crate::opening::QUAY_START..=crate::opening::QUAY_END).contains(&x))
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
// 원본과 아틀라스는 보존하고 처음 GPU에 올리는 사본의 몸통만 압축한다.
// 여백까지 같은 식을 쓴다. 황동 윗면과 점검판의 밝기는 유지한다.
fn limestone([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    let y = (u16::from(r) * 54 + u16::from(g) * 183 + u16::from(b) * 19) / 256;
    let channel = |v: u8, base: u16| (base + ((y + u16::from(v)) * 3) / 16) as u8;
    [channel(r, 58), channel(g, 53), channel(b, 49), a]
}
fn station_texture() -> Texture2D {
    let mut image = Image::from_file_with_format(
        include_bytes!("../../../assets/painted/station-masonry.png"),
        Some(ImageFormat::Png),
    )
    .expect("station atlas");
    let width = image.width as usize;
    let pixels = image.get_image_data_mut();
    let p = STATION.stone;
    for y in p.y as usize - 2..(p.y + p.h) as usize + 2 {
        for c in &mut pixels[y * width + p.x as usize - 2..y * width + (p.x + p.w) as usize + 2] {
            *c = limestone(*c);
        }
    }
    // 중앙역 시트 오른쪽 아래의 빈 여백. 테두리도 타일과 같은 텍스처로 묶는다.
    for row in pixels.chunks_exact_mut(width).rev().take(4) {
        row[width - 4..].fill([255; 4]);
    }
    Texture2D::from_image(&image)
}

// 잘리는 적벽 한 덩이에 가로 이음과 구분되는 어긋난 파단선을 낸다.
pub(super) fn fracture(at: Vec2, c: Cell) {
    let turn = if c.1.rem_euclid(2) == 0 { 1. } else { -1. };
    let p = |x: f32, y: f32| at + vec2(20. + turn * x, y);
    for (a, b) in [
        (p(0., 0.), p(-8., 17.)),
        (p(-8., 17.), p(6., 22.)),
        (p(6., 22.), p(0., 40.)),
        (p(6., 22.), p(14., 16.)),
    ] {
        draw_line(
            a.x + 1.5,
            a.y,
            b.x + 1.5,
            b.y,
            3.,
            color_u8!(230, 172, 122, 255),
        );
        draw_line(a.x, a.y, b.x, b.y, 3., INK);
    }
}
impl Show {
    pub(super) fn surface(&self, station: bool) -> Surface<'_> {
        if station {
            let texture = self.station_tiles.get_or_init(station_texture);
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
    pub(super) fn edge(&self, x: f32, y: f32, w: f32, h: f32, tint: Color) {
        draw_texture_ex(
            self.texture,
            x,
            y,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                source: Some(Rect::new(
                    self.texture.width() - 3.,
                    self.texture.height() - 3.,
                    2.,
                    2.,
                )),
                ..Default::default()
            },
        );
    }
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
    fn limestone_keeps_the_rim_brighter_than_the_wall() {
        let black = limestone([0, 0, 0, 0]);
        let white = limestone([255; 4]);
        assert_eq!(black[3], 0);
        assert_eq!(white[3], 255);
        assert!(white[0] < 160 && white[0] - black[0] < 100);
    }
    #[test]
    fn only_station_replaces_the_common_geometry() {
        for c in [
            Cell(1, 30),
            Cell(20, 62),
            Cell(31, 60),
            Cell(25, 40),
            Cell(9, 51),
            Cell(16, 53),
            Cell(crate::opening::QUAY_END, 37),
            Cell(66, 34),
            Cell(66, 42),
        ] {
            assert!(covers(c));
        }
        for c in [
            // 시장 지붕 밖의 빈 칸과 하역장 동쪽 경계. 외벽의 두 점검판 사이도 비운다.
            Cell(48, 42),
            Cell(crate::opening::QUAY_END + 1, 37),
            Cell(66, 41),
            Cell(70, 42),
            Cell(22, 51),
            Cell(18, 68),
        ] {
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
