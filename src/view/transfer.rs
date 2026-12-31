//! 여객선과 창구 사이. 중앙역 위층의 실제 단과 선로를 구분한다.
use super::*;
#[derive(Clone, Copy)]
struct Part(f32, f32, f32, f32);
include!("parts.rs");

pub(super) fn draw(f: &Frame, left: Vec2, size: Vec2, edge: bool) {
    let w = f.world;
    if !w.route.continuous
        || w.route.chapter >= crate::station::Chapter::Hook
        || left.y > 2160.
        || left.x > 1100.
        || left.y + size.y < 1110.
    {
        return;
    }
    thread_local! {static PARTS: Texture2D=Texture2D::from_file_with_format(include_bytes!("../../assets/painted/transfer.png"),Some(ImageFormat::Png));}
    PARTS.with(|tex| {
        // 원화의 하단 중앙을 접지점으로 쓴다.
        let part = |Part(u, v, a, b): Part, x: f32, y: f32, width: f32| {
            let height = width * b / a;
            let start = vec2(x - width * 0.5, y - height);
            if start.x > left.x + size.x
                || start.x + width < left.x
                || y < left.y
                || start.y > left.y + size.y
            {
                return;
            }
            draw_texture_ex(
                tex,
                start.x,
                start.y,
                if edge {
                    color_u8!(212, 212, 203, 255)
                } else {
                    color_u8!(136, 166, 187, 255)
                },
                DrawTextureParams {
                    source: Some(Rect::new(u, v, a, b)),
                    dest_size: Some(vec2(width, height)),
                    ..Default::default()
                },
            );
        };
        if edge {
            // 실제 걸을 수 있는 모서리에만 밝은 띠를 둔다.
            for (a, b, y) in [
                (40., 640., 1400.),
                (160., 880., 1680.),
                (880., 960., 1640.),
                (960., 1040., 1600.),
            ] {
                draw_rectangle(a, y, b - a, 7., color_u8!(115, 81, 58, 255));
                draw_rectangle(a, y, b - a, 2., color_u8!(252, 203, 119, 255));
            }
            part(RUBBLE, 380., 1385., 87.);
            part(BRACE, 592., 1510., 95.);
            part(BRACE, 844., 1770., 70.);
            return;
        }
        // 대기석의 기둥이 대합실 아치의 받침으로 이어진다.
        for x in [65., 308., 553.] {
            part(PILLAR, x, 1400., 90.);
            part(PILLAR, x, 1680., 57.);
        }
        for x in [187., 431.] {
            part(SPAN, x, 1615., 248.)
        }
        for x in [149., 245., 458., 552.] {
            part(RAIL, x, 1400., 96.)
        }
        part(SEAT, 228., 1400., 50.);
        part(SIGNAL, 592., 1400., 38.);
        // 끊긴 계단 위쪽의 경사 난간. 하단은 내려가는 방향으로 휘었다.
        for i in 0..4 {
            let a = vec2(640. + 32. * i as f32, 1410. + 33. * i as f32);
            draw_line(
                a.x,
                a.y,
                a.x + 32.,
                a.y + 33.,
                7.,
                color_u8!(41, 50, 64, 255),
            );
            draw_line(a.x, a.y, a.x, a.y - 35., 4., color_u8!(65, 56, 50, 255));
        }
        let wire = |x, y, u, v| draw_line(x, y, u, v, 4., color_u8!(59, 50, 53, 255));
        for x in [928., 1000.] {
            wire(x, 1390., x, 1750.)
        }
        wire(455., 1580., 960., 1458.);
        // 승강기 레일을 받치는 들보와 파손된 벽 끝의 버팀대.
        for y in [1370., 1382.] {
            wire(812., y, 1072., y);
        }
        for x in [850., 928., 1000.] {
            wire(x, 1370., x + 60., 1382.);
            part(PULLEY, x, 1410., 19.);
        }
        part(BRACE, 851., 1460., 90.);
        part(LIFT, 966., 1600., 142.);
        part(CARGO, 975., 1594., 48.);
        part(PULLEY, 921., 1510., 25.);
        part(MOTOR, 455., 1680., 121.);
        part(SIGN, 288., 1584., 70.);
        for x in [208., 319., 610., 721.] {
            part(RAIL, x, 1680., 110.)
        }
        for x in [206., 520., 840.] {
            part(PILLAR, x, 1930., 82.)
        }
        // 창구의 창틀은 환승참 기둥에서 이어진다. 가운데는 집이 떨어질 공간이다.
        for x in [178., 634.] {
            part(PILLAR, x, 2160., 70.);
        }
        part(SPAN, 296., 2075., 234.);
        part(SPAN, 524., 2075., 234.);
        part(SIGN, 123., 2020., 72.);
        // 아래쪽 두 줄은 세탁소의 실제 견인·절단 연출에서 이어진다.
        for x in [426.65, 483.35] {
            part(PULLEY, x, 1760., 23.)
        }
    });
}
