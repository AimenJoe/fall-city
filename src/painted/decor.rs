//! 도시의 꾸밈. 딛는 것보다 뒤에, 밤안개에 물든 채 놓인다. 무엇에도 걸리거나 닿지 않는다.
//! 표와 그림은 `tools/painted/kit.py`가 굽는다.
use macroquad::prelude::*;
mod table;
pub use table::{
    AWNING, BASKET, BOLTS, BOWLS, IRON, KETTLE, LAMP, LINE, MACHINE, MOTOR, ORANGES, RUBBLE, SCALE,
    SEAT, SIGN, SOCK, STALL, TABLE, TANK,
};

#[derive(Clone, Copy, PartialEq)]
pub struct Prop {
    at: (f32, f32),
    size: (f32, f32),
    /// 놓이는 것은 밑변의 가운데, 매다는 것은 고리다.
    pivot: (f32, f32),
}
impl Prop {
    /// 잡는 점을 `at`에 놓는다. `turn`은 그 점을 축으로 기운 각이다.
    pub fn draw(&self, at: Vec2, turn: f32, flip: bool, tint: Color) {
        thread_local!(static ART: &'static Texture2D = {
            let png = include_bytes!("../../assets/painted/decor.png");
            let art = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
            art.set_filter(FilterMode::Linear);
            // 창이 닫힌 뒤에 그림을 돌려주려 하지 않도록 게임이 끝날 때까지 쥔다.
            Box::leak(Box::new(art))
        });
        let size = Vec2::from(self.size) / table::DENSE;
        let mut pivot = Vec2::from(self.pivot) / table::DENSE;
        if flip {
            pivot.x = size.x - pivot.x;
        }
        let set = DrawTextureParams {
            dest_size: Some(size),
            source: Some(Rect::new(self.at.0, self.at.1, self.size.0, self.size.1)),
            rotation: turn,
            flip_x: flip,
            pivot: Some(at),
            ..Default::default()
        };
        ART.with(|art| draw_texture_ex(art, at.x - pivot.x, at.y - pivot.y, tint, set));
    }
}
