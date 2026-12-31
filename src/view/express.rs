//! 중앙역 위층 창밖. 선로와 열차는 안개 뒤에 있고 월드에 몸을 만들지 않는다.
use super::*;
use crate::opening::Beat;

const CAR: f32 = 230.;
const SLOPE: f32 = -0.12;
const CARS: usize = 5;

// 같은 이동 기록에서 같은 시각에 통과한다. 두 번째부터 긴 간격 두 가지를 번갈아 쓴다.
fn nose(ticks: u64, alpha: f32) -> Option<f32> {
    let t = ticks.checked_sub(144)? % 5520;
    let t = if t >= 2220 { t - 2220 } else { t };
    let x = (t as f32 + alpha) * 8.8;
    (x < 880. + CAR * CARS as f32).then_some(x)
}

pub(super) fn draw(w: &World, left: Vec2, size: Vec2, alpha: f32) {
    if left.y > 1430. || left.x > 880. || !w.opening().is_some_and(|o| o.beat == Beat::Walk) {
        return;
    }
    thread_local! {static TRAIN:Texture2D=Texture2D::from_file_with_format(include_bytes!("../../assets/express.png"),Some(ImageFormat::Png));}
    TRAIN.with(|tex| {
        let dir = Vec2::from_angle(SLOPE);
        let origin = vec2(0., 1300.) - left;
        let paint = |x: f32, y: f32, src: Rect| {
            let p = origin + dir * x + dir.perp() * y;
            draw_texture_ex(
                tex,
                p.x,
                p.y,
                color_u8!(180, 202, 212, 210),
                DrawTextureParams {
                    dest_size: Some(src.size() * (CAR / 280.)),
                    source: Some(src),
                    rotation: SLOPE,
                    pivot: Some(p),
                    ..Default::default()
                },
            );
        };
        for x in [0., 2. * CAR] {
            paint(x, 0., Rect::new(0., 129., 560., 143.));
        }
        if let Some(front) = nose(w.ticks, alpha) {
            for i in 0..CARS {
                let x = front - CAR * (i + 1) as f32;
                if x > 880. || x > left.x + size.x + 30. || x + CAR < left.x {
                    continue;
                }
                paint(
                    x,
                    -111. * CAR / 280.,
                    Rect::new(if i == 0 { 0. } else { 280. }, 0., 280., 128.),
                );
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quiet_landing_then_three_separated_passes() {
        let mut starts = Vec::new();
        for t in 1..6000 {
            match (nose(t - 1, 1.), nose(t, 0.)) {
                (None, Some(_)) => starts.push(t),
                (Some(a), Some(b)) => assert_eq!(a, b),
                _ => {}
            }
        }
        assert_eq!(starts, [144, 2364, 5664]);
        assert!(nose(390, 0.).is_none());
    }
}
