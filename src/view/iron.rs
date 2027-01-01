//! 상층 유리 지붕의 주철. 그림 안의 받침점에 맞춰 두고 충돌면은 지형에 맡긴다.
use super::*;

#[derive(Clone, Copy)]
struct Fitting(Rect, Vec2);

const COLUMN: Fitting = Fitting(Rect::new(4., 4., 134., 355.), vec2(67., 352.));
const BRACKET: Fitting = Fitting(Rect::new(140., 4., 346., 353.), vec2(2., 350.));
const RAIL: Fitting = Fitting(Rect::new(608., 4., 349., 146.), vec2(174., 143.));
const LAMP: Fitting = Fitting(Rect::new(492., 4., 106., 286.), vec2(53., 2.));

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
pub(super) fn frame(view: Rect) {
    if !view.overlaps(&Rect::new(-20., 910., 1760., 785.)) {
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
                WHITE,
                DrawTextureParams {
                    source: Some(part.0),
                    dest_size: Some(vec2(area.w, area.h)),
                    flip_x: flip,
                    ..Default::default()
                },
            )
        });
    };
    for (x, mirror) in [(36., false), (812., true)] {
        place(BRACKET, x, 1042., 0.35, mirror);
        place(COLUMN, x, 1200., 280. / 352., mirror);
    }
    place(LAMP, 131., 921., 0.22, false);
    place(COLUMN, 1518., 1600., 340. / 352., false);
    // 점검교의 난간은 실제 건널 수 있는 일곱 칸과 같은 폭이다.
    for x in [1270., 1410.] {
        place(RAIL, x, 1480., 140. / 349., false);
    }
    for (x, mirror) in [(1200., false), (1480., true)] {
        place(BRACKET, x, 1550., 0.20, mirror);
        place(COLUMN, x, 1600., 120. / 352., mirror);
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
        let column = COLUMN.bounds(vec2(36., 1200.), 280. / 352., false);
        assert_eq!(column.y, 920.);
        assert!(column.bottom() < 1203.);
    }
}
