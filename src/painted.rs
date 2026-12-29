//! 코드로 그린 그림을 받은 그림으로 바꾸는 자리. 그림이 있으면 그림을, 없으면 도형을 그린다.
//! 표와 그림은 `tools/painted`의 `paint.py`(움직이는 적)와 `kit.py`(소품)가 굽는다. 차례와 목록은 `docs/painted-art.md`에 있다.
//! 여기는 읽기만 한다. 규칙은 어느 쪽이 그려지는지 모른다.
pub mod decor;
pub mod flyer;
pub mod kit;
mod sheet;

use macroquad::prelude::*;

/// 자세를 가로로 늘어놓은 그림 한 장. 윗줄은 제 크기, 아랫줄은 반이다.
// 받은 그림이 하나도 없는 동안에는 아무도 만들지 않는다.
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct Sheet {
    png: &'static [u8],
    cell: (f32, f32),
    /// 칸 안에서 몸통의 가운데.
    pivot: (f32, f32),
    gap: f32,
    /// 게임 한 단위에 든 점의 수.
    dense: f32,
    /// 그림이 보는 쪽. 왼쪽이면 -1.
    faces: f32,
    /// 예고 자세에서 몸통 가운데로부터 눈까지. 게임 단위.
    eye: (f32, f32),
}
/// 한 자세를 놓는 법.
#[derive(Clone, Copy)]
struct Stance {
    pose: usize,
    at: Vec2,
    face: f32,
    turn: f32,
    scale: Vec2,
    /// 비치는 정도. 1이면 다 보인다.
    solid: f32,
}
impl Sheet {
    fn load(&self) -> &'static Texture2D {
        let art = Texture2D::from_file_with_format(self.png, Some(ImageFormat::Png));
        art.set_filter(FilterMode::Linear);
        // 창이 닫힌 뒤에 그림을 돌려주려 하지 않도록 게임이 끝날 때까지 쥔다.
        Box::leak(Box::new(art))
    }
    /// 화면 밀도에 맞는 줄에서 자세 하나가 있는 자리와, 줄인 몫.
    fn source(&self, pose: usize, density: f32) -> Rect {
        let (w, h) = self.cell;
        let (k, top) = if density > self.dense * 0.5 {
            (1., 0.)
        } else {
            (0.5, h + self.gap)
        };
        Rect::new(pose as f32 * (w * k + self.gap), top, w * k, h * k)
    }
    fn draw(&self, art: &Texture2D, s: Stance) {
        let flip = s.face * self.faces < 0.;
        let size = Vec2::from(self.cell) / self.dense * s.scale;
        let mut pivot = Vec2::from(self.pivot) / self.dense * s.scale;
        if flip {
            pivot.x = size.x - pivot.x;
        }
        let corner = s.at - pivot;
        let density = screen_height() * screen_dpi_scale() / 540.;
        draw_texture_ex(
            art,
            corner.x,
            corner.y,
            Color::new(1., 1., 1., s.solid),
            DrawTextureParams {
                dest_size: Some(size),
                source: Some(self.source(s.pose, density)),
                rotation: s.turn,
                flip_x: flip,
                pivot: Some(s.at),
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SHEET: Sheet = Sheet {
        png: &[],
        cell: (240., 160.),
        pivot: (100., 80.),
        gap: 4.,
        dense: 3.,
        faces: -1.,
        eye: (-10., 0.),
    };
    #[test]
    fn small_screens_read_the_half_row() {
        assert_eq!(SHEET.source(2, 3.), Rect::new(488., 0., 240., 160.));
        assert_eq!(SHEET.source(2, 1.), Rect::new(248., 164., 120., 80.));
    }
    /// 구운 그림의 크기가 표와 맞는다. 표만 고치거나 그림만 바꾸면 여기서 걸린다.
    #[test]
    fn baked_sheets_match_their_table() {
        for (sheet, poses) in [(sheet::FLYER, flyer::POSES)] {
            let Some(s) = sheet else { continue };
            let size = |at: usize| u32::from_be_bytes(s.png[at..at + 4].try_into().unwrap()) as f32;
            let last = s.source(poses - 1, s.dense);
            assert_eq!(size(16), last.right());
            assert_eq!(size(20), s.source(0, 0.).bottom());
        }
    }
}
