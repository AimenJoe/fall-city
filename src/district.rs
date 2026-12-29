//! 먼 도시는 화면을 채우고, 줄과 출구는 판정의 자리를 따라간다.
use crate::route::Room;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Light {
    Sun,
    Rain,
    Bell,
}

fn light(room: Room) -> Option<(Light, Color)> {
    use Light::*;
    use Room::*;
    Some(match room {
        A => (Sun, color_u8!(23, 49, 82, 30)),
        B => (Rain, color_u8!(12, 22, 55, 25)),
        C => (Rain, color_u8!(3, 55, 68, 85)),
        D => (Bell, color_u8!(28, 19, 70, 84)),
        E => (Sun, color_u8!(255, 154, 91, 53)),
        F => (Bell, color_u8!(48, 19, 38, 33)),
        Arena | Lab | Drill => return None,
    })
}

// 보간할 때 옆 그림이 섞이지 않게 두 픽셀 이상 남긴다.
fn plate(light: Light, view: Vec2, travel: f32) -> Rect {
    let top = match light {
        Light::Sun => 0.,
        Light::Rain => 512.,
        Light::Bell => 1024.,
    };
    let scale = (view.x / 980.).max(view.y / 508.);
    let size = view / scale;
    Rect::new(
        (1024. - size.x) * 0.5 + travel.clamp(-1., 1.) * 18.,
        top + 2. + (508. - size.y) * 0.32,
        size.x,
        size.y,
    )
}

pub fn draw(sheet: &Texture2D, room: Room, view: Vec2, travel: f32, time: f32) -> bool {
    let Some((light, dusk)) = light(room) else {
        return false;
    };
    let top = (540. - view.y) * 0.5;
    draw_texture_ex(
        sheet,
        0.,
        top,
        WHITE,
        DrawTextureParams {
            source: Some(plate(light, view, travel)),
            dest_size: Some(view),
            ..Default::default()
        },
    );
    if crate::hook::air::LIVELY {
        crate::hook::air::veil(view, view.x * 0.5, 0.5, time, dusk);
    } else {
        draw_rectangle(0., top, view.x, view.y, dusk);
    }
    // 비와 낙엽은 게임을 멈추면 함께 멎는다.
    for i in 0..if light == Light::Rain { 106 } else { 32 } {
        let n = i as f32;
        let seed = n * 137.51;
        let drift = (time * 0.035 + seed).sin();
        match light {
            Light::Sun => {
                let x = (n * 227. + time * (0.48 + 0.03 * (i % 5) as f32) + drift * 21.)
                    .rem_euclid(view.x);
                let y = (seed + time * (0.36 + 0.03 * (i % 7) as f32) + drift * 7.)
                    .rem_euclid(view.y)
                    + top;
                let d = Vec2::from_angle(drift * 1.3) * (2. + n % 4.);
                let p = vec2(x, y);
                draw_triangle(
                    p - d,
                    p + d,
                    p + d.perp() * 0.65,
                    color_u8!(197, 68, 17, 190),
                );
                draw_triangle(
                    p + d,
                    p - d,
                    p - d.perp() * 0.38,
                    color_u8!(255, 185, 44, 220),
                );
            }
            Light::Rain => {
                let y = (seed + time * (4. + n % 5.)).rem_euclid(view.y + 24.) - 18. + top;
                let x = (n * 311. - y * 0.12).rem_euclid(view.x);
                draw_line(x, y, x - 1.6, y + 13., 1., color_u8!(183, 217, 255, 62));
            }
            Light::Bell => {
                let x = (n * 317. + drift * 13.).rem_euclid(view.x);
                let y = (seed - time * 0.27).rem_euclid(view.y) + top;
                draw_circle(
                    x,
                    y,
                    1.5 + drift,
                    Color::new(1., 0.84, 0.45, 0.52 + drift * 0.32),
                );
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_never_samples_next_room() {
        for (w, h) in [
            (844., 390.),
            (568., 320.),
            (1024., 768.),
            (2560., 1080.),
            (1920., 1080.),
        ] {
            for (i, room) in [Room::A, Room::B, Room::F].into_iter().enumerate() {
                let top = i as f32 * 512.;
                for side in [-2., 0., 2.] {
                    let r = plate(light(room).unwrap().0, vec2(w, h), side);
                    assert!(r.x >= 2. && r.right() <= 1022.);
                    assert!(r.y >= top + 1.9 && r.bottom() <= top + 510.1);
                    assert!((r.w / r.h - w / h).abs() < 0.001);
                }
            }
        }
        assert!(light(Room::Drill).is_none());
    }
}
