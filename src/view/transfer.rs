//! 여객선과 창구 사이. 중앙역 위층의 실제 단과 선로를 구분한다.
use super::*;
#[derive(Clone, Copy, PartialEq)]
struct Part(f32, f32, f32, f32);
include!("parts.rs");

pub(super) fn draw(f: &Frame, left: Vec2, size: Vec2, edge: bool) {
    let w = f.world;
    if !w.route.continuous || left.y > 2940. || left.x > 2580. || left.y + size.y < 1110. {
        return;
    }
    thread_local! {static PARTS: Texture2D=Texture2D::from_file_with_format(include_bytes!("../../assets/painted/transfer.png"),Some(ImageFormat::Png));}
    PARTS.with(|tex| {
        // 원화의 하단 중앙을 접지점으로 쓴다.
        let part = |item @ Part(u, v, a, b): Part, x: f32, y: f32, width: f32| {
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
                } else if x < 1100. && y < 1995. && (item == SPAN || item == PILLAR || item == RAIL)
                {
                    color_u8!(100, 129, 156, 242)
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
        if !edge && left.x + size.x > 900. && left.y + size.y > 1760. {
            district(w, left, size, &part);
        }
        if edge && left.x < 1390. && left.y + size.y > 2100. {
            pump(w, left, size, &part);
        }
        if left.x > 1100. || left.y > 2160. {
            return;
        }
        if edge {
            part(RUBBLE, 380., 1385., 87.);
            part(BRACE, 592., 1510., 95.);
            part(BRACE, 844., 1770., 70.);
            return;
        }
        // 대기석의 기둥이 대합실 아치의 받침으로 이어진다.
        // 큰 채광창의 양 끝은 바닥이 끊기지 않은 부재에 앉힌다.
        part(SPAN, 344., 1476., 606.);
        // 승강기의 벽은 아래로 열린 아치를 통해 하역장의 지붕까지 내려간다.
        for x in [159., 481., 691.] {
            part(SPAN, x, 1577., 211.);
        }
        for x in [62., 250., 390., 583., 785.] {
            part(PILLAR, x, 1680., 52.);
        }
        part(SPAN, 930., 1500., 248.);
        part(PILLAR, 814., 1680., 81.);
        part(PILLAR, 1043., 1590., 63.);
        for x in [62., 618.] {
            part(PILLAR, x, 1400., 77.);
        }

        for x in [149., 458., 552.] {
            part(RAIL, x, 1400., 96.)
        }
        // 교대 승강기. 안개가 풀릴 때 길잡이의 발과 같은 속도로 정차한다.
        {
            let y = if w.opening().is_some_and(|o| o.age < 30) {
                w.seen_body(f.alpha).bottom().min(1400.)
            } else {
                1400.
            };
            for x in [49., 128.] {
                draw_line(x, 1080., x, y, 3., color_u8!(67, 51, 40, 255));
                part(PULLEY, x, 1180., 18.);
            }
            part(LIFT, 90., y, 97.);
        }
        part(SEAT, 490., 1400., 50.);
        part(SIGN, 171., 1352., 71.);
        part(SIGNAL, 210., 1400., 39.);
        for (x, y) in [(400., 2040.), (380., 1920.), (480., 1800.)] {
            part(RAIL, x, y, if y == 2040. { 80. } else { 150. });
            part(BRACE, x + 51., y + 55., 48.);
        }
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
        // 운반 바구니는 대합실 뒤편 선로에서 왕복한다. 발판은 아니다.
        let phase = ((w.ticks % 720) as f32 + f.alpha) * std::f32::consts::TAU / 720.;
        let t = 0.50 - 0.32 * phase.cos();
        let x = 455. + 505. * t;
        let y = 1580. - 122. * t;
        wire(x, y, x, y + 39.);
        part(PULLEY, x, y + 29., 13.);
        part(CARGO, x, y + 74., 31.);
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
        for x in [330., 650., 970.] {
            part(SPAN, x, 1925., 322.);
        }
        for x in [174., 490., 810., 1130.] {
            part(PILLAR, x, 1990., 89.)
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

// 창구의 건축 부재를 재사용한다. 실제 발판은 지형이 마지막에 덮도록 둔다.
fn district(w: &World, left: Vec2, size: Vec2, part: &impl Fn(Part, f32, f32, f32)) {
    use crate::{
        hook::TILE,
        station::{GANTRY, PIPE, SENSOR},
    };
    let near = |a, b| left.x < b && left.x + size.x > a;
    if near(900., 1720.) {
        // 창구 쪽 분류대에서 동쪽 정비관까지 이어지는 두 개의 급기관.
        let iron = color_u8!(43, 53, 65, 255);
        let pipe = |x, y, a, b| {
            draw_line(x, y, a, b, 11., iron);
            draw_line(x, y, a, b, 5., color_u8!(119, 100, 78, 255));
        };
        for y in [1834., 1852.] {
            pipe(940., y, PIPE.mid(), y);
        }
        pipe(PIPE.mid(), 1834., PIPE.mid(), 2158.);
        for y in [1852., 1978., 2096.] {
            draw_rectangle(PIPE.mid() - 11., y - 5., 22., 10., iron);
        }
        part(PILLAR, 946., 2160., 77.);
        part(PILLAR, 1348., 2160., 75.);
        part(MOTOR, 1528., 2160., 100.);
        // 1층 통로와 아래 인쇄실은 같은 운반대의 양 끝이다.
        part(BRACE, 989., 2019., 75.);
        part(BRACE, 1312., 2019., 75.);
        part(PULLEY, 1285., 1884., 36.);
        part(PILLAR, 1050., 2280., 39.);
        part(PILLAR, 1350., 2280., 39.);
        part(CARGO, 1331., 2280., 45.);
        part(SIGN, 1090., 2240., 54.);
        if w.route.side_paths() {
            if w.route.finds.ticket {
                part(SIGNAL, 1054., 2160., 32.);
            }
            if w.route.finds.chart {
                for (a, b, y) in GANTRY {
                    let (x, end, floor) = (a as f32 * TILE, b as f32 * TILE, y as f32 * TILE);
                    part(BRACE, x + 32., floor + 61., 62.);
                    part(BRACE, end - 30., floor + 61., 62.);
                    let width = (end - x) * 0.5;
                    for fraction in [0.25, 0.75] {
                        part(RAIL, x + (end - x) * fraction, floor, width);
                    }
                }
            } else {
                part(PULLEY, 1396., 1984., 49.);
                part(CARGO, 1399., 2052., 52.);
            }
        }
    }
    if near(1710., 2580.) {
        // 시장 지붕 아래에서 검표 문틀까지. 신호등은 통과 가능할 때에만 켜진다.
        part(PILLAR, 1860., 2080., 63.);
        part(SPAN, 2028., 2080., 289.);
        part(PILLAR, 2190., 2160., 93.);
        part(CARGO, 2245., 2160., 51.);
        part(PILLAR, 2520., 2160., 97.);
        draw_line(2170., 1900., 2520., 1900., 8., color_u8!(54, 47, 52, 255));
        draw_line(
            SENSOR.mid(),
            1900.,
            SENSOR.mid(),
            1940.,
            5.,
            color_u8!(54, 47, 52, 255),
        );
        part(SIGN, SENSOR.mid(), 1985., 91.);
        if w.route.gate {
            part(SIGNAL, 2500., 2060., 48.);
        }
    }
}

// 급기관 아래로 이어지는 점검 사다리와 문짝. 추는 충돌면 바로 앞에 단다.
fn pump(w: &World, left: Vec2, size: Vec2, part: &impl Fn(Part, f32, f32, f32)) {
    use crate::station::pump::{DEVICE, WEIGHT};
    let r = &w.route;
    let face = WEIGHT.mid().x + 20.;
    let iron = color_u8!(45, 54, 64, 255);
    let brass = color_u8!(248, 183, 84, 255);
    // 서쪽 뚜껑과 추에 같은 황동 고리를 단다. 열린 뚜껑은 왼쪽으로 접힌다.
    let ring = |x, y| {
        // 장식 도르래와 달리 귀환 설비는 가로대와 양쪽 걸림턱을 갖는다.
        for dx in [-14., 10.] {
            draw_rectangle(x + dx, y - 7., 4., 14., brass);
        }
        draw_circle(x, y, 11., iron);
        draw_circle_lines(x, y, 9., 3., brass);
        draw_line(x - 5., y, x + 5., y, 2., brass);
    };
    if left.x < 152. && left.y < 2800. {
        let grip = if r.finds.drained { 42. } else { 80. };
        for x in [47., 113.] {
            draw_line(x, 2170., x, 2780., 5., iron);
            draw_line(x, 2170., x, 2780., 1.5, color_u8!(177, 136, 71, 255));
        }
        if !r.finds.drained {
            draw_rectangle(40., 2160., 80., 12., iron);
        }
        ring(grip, 2166.);
        ring(113., 2768.);
    }
    if r.works_open() {
        part(SIGNAL, 1321., 2160., 32.);
    }
    // 지하의 불투명한 뒷벽 위, 인물 아래에 그린다.
    if left.y + size.y < 2300. {
        return;
    }
    let travel = if r.finds.drained {
        r.sluice_tick.map_or(1., |start| {
            (w.ticks.saturating_sub(start) as f32 / 24.).min(1.)
        })
    } else {
        0.
    };
    if left.x < 910. {
        let sill = 2800. - 80. * (travel * 2.).min(1.);
        part(CARGO, face - 20., sill, 40.);
        if !r.finds.drained {
            part(PULLEY, face - 18., 2718., 32.);
            ring(face, 2688.);
        }
    }
    part(MOTOR, 1298., 2400., 75.);
    for x in [978., 1062.] {
        draw_line(x, 2375., x, 2720., 7., iron);
    }
    for j in 0..14 {
        let y = 2388. + j as f32 * 24.;
        draw_line(978., y, 1062., y, 3., iron);
    }
    if left.y + size.y < 2510. || left.x > 1020. {
        return;
    }
    part(PULLEY, face + 24., 2650., 50.);
    part(BRACE, 961., 2786., 91.);
    part(MOTOR, 721., 2800., 98.);
    let water = color_u8!(72, 171, 177, 120);
    if travel < 1. {
        let surface = 2710. + 90. * travel * travel;
        draw_rectangle(400., surface, 400., 2800. - surface, water);
        draw_line(400., surface, 800., surface, 3., water);
    } else {
        for y in [2680., 2710., 2770., 2790.] {
            draw_line(490., y, 595., 2720., 4., color_u8!(116, 145, 132, 255));
        }
        draw_circle(595., 2720., 5., brass);
    }
    if r.finds.drained && left.x < 810. && left.y + size.y > 2530. {
        super::east::draw(w);
    }
    if left.x > 460. {
        return;
    }
    draw_line(172., 2732., 458., 2732., 8., iron);
    for i in 0..7 {
        let x = DEVICE.x + ((i - 4) * 40) as f32;
        draw_rectangle(x - 11., 2724., 22., 12., brass);
        draw_line(x, 2734., x, 2751., 4., iron);
        draw_line(x, 2751., x + 5., 2746., 4., iron);
    }
    if !r.ability {
        for radius in [7., 12., 17.] {
            draw_circle_lines(DEVICE.x, 2766., radius, 2., brass);
        }
    }
}
