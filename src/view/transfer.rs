//! 여객선과 창구 사이. 중앙역 위층의 실제 단과 선로를 구분한다.
use super::*;
#[derive(Clone, Copy)]
struct Part(f32, f32, f32, f32);
include!("parts.rs");

pub(super) fn draw(f: &Frame, left: Vec2, size: Vec2, edge: bool) {
    let w = f.world;
    if !w.route.continuous
        || left.y > 2940.
        || left.x > crate::station::GAP.end as f32 * crate::hook::TILE
        || left.y + size.y < 910.
    {
        return;
    }
    thread_local! {static PARTS: Texture2D=Texture2D::from_file_with_format(include_bytes!("../../assets/painted/transfer.png"),Some(ImageFormat::Png));}
    if edge {
        window::facing(f, left, size);
    }
    let view = Rect::new(left.x, left.y, size.x, size.y);
    if !edge {
        window::print_hall(view);
    }
    iron::frame(view, edge);
    if edge {
        threshold::runoff(f, view);
        threshold::press::draw(f, view);
    }
    PARTS.with(|tex| {
        // 원화의 하단 중앙을 접지점으로 쓴다.
        let painted = |Part(u, v, a, b): Part, x: f32, y: f32, width: f32, tint: Color| {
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
                tint,
                DrawTextureParams {
                    source: Some(Rect::new(u, v, a, b)),
                    dest_size: Some(vec2(width, height)),
                    ..Default::default()
                },
            );
        };
        let tint = if edge {
            color_u8!(212, 212, 203, 255)
        } else {
            color_u8!(182, 187, 185, 255)
        };
        let part = |p, x, y, width| painted(p, x, y, width, tint);
        if !edge && left.x + size.x > 760. && left.y + size.y > 1760. {
            district(w, left, size, &part);
            freight(f, left, size, &part);
        }
        if edge && left.x < 1390. && left.y + size.y > 2100. {
            pump(w, left, size, &part);
        }
        if left.x < crate::opening::BASKET + 100.
            && left.x + size.x > 900.
            && left.y < 1720.
            && left.y + size.y > 1190.
        {
            dock(&part, edge);
            if !edge {
                // 이송 중인 짐은 보행로보다 한 겹 뒤에 있다. 실제 바구니와 발판은 선명하게 남긴다.
                let load = carriage((f.world.ticks % 600) as f32 + f.alpha);
                let distant = color_u8!(139, 159, 178, 175);
                draw_line(
                    load.x,
                    BEAM,
                    load.x,
                    load.y - 55.,
                    3.,
                    color_u8!(44, 43, 54, 175),
                );
                painted(MOTOR, load.x, BEAM + 15., 32., distant);
                painted(CARGO, load.x, load.y, 49., distant);
                super::threshold::baggage_tag(load - vec2(4., 18.), 0.60, distant.a);
            }
        }
        if !edge
            && left.x < 1920.
            && left.x + size.x > 1680.
            && left.y < 1780.
            && left.y + size.y > 1440.
        {
            // 처마 보행로를 양쪽 구조체에 건다. 위 한 단만 정비 선반이다.
            for x in [1740., 1860.] {
                part(RAIL, x, 1720., 120.);
            }
            for x in [1700., 1900.] {
                draw_line(x, 1520., x, 1720., 4., color_u8!(50, 58, 76, 255));
                part(BRACE, x, 1771., 52.);
            }
            part(BRACE, 1900., 1680., 40.);
        }
        if edge && left.y < 2160. && left.y + size.y > 1990. && !w.route.finds.chart {
            part(MOTOR, 1500., 2080., 68.);
        }
        if left.x > 1100. || left.y > 2160. {
            return;
        }
        if edge {
            if left.x + size.x > 620. && left.y + size.y > 2020. {
                let panels = w.shutter_panels();
                if panels.contains(&true) {
                    part(BRACE, 660., 2080., 42.);
                    shutter(tex, panels);
                    if panels[1] {
                        part(RUBBLE, 674., 2160., 24.);
                    }
                }
            }

            part(BRACE, 844., 1770., 70.);
            return;
        }
        // 창턱은 뒤쪽 아치와 분리하고 승강기 쪽 문설주는 승강장에 접지한다.

        // 동편 점검단은 승강기 윗보 위에 얹고, 맨 위 발판을 양쪽에서 받친다.
        part(SPAN, 940., 1382., 200.);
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
        if let Some(o) = w.opening() {
            let shaft = crate::opening::LIFT_X;
            let y = o.ride.height(w.seen_body(f.alpha).bottom());
            part(SIGN, shaft - 42., 1528., 50.);
            for x in [shaft - 42., shaft + 42.] {
                wire(x, 1530., x, 2160.);
                part(PULLEY, x, 1545., 24.);
            }
            // 실제 발판 폭/발 위치는 고정. 기둥의 직선 부분만 연장해 헬멧과 지붕을 띄운다.
            let Part(u, v, w, h) = LIFT;
            let px = 96. / w;
            part(Part(u, v + 138., w, h - 138.), shaft, y, 96.);
            let sill = y - (h - 138.) * px;
            for n in 0..3 {
                part(
                    Part(u, v + 114., w, 24.),
                    shaft,
                    sill - 24. * n as f32 * px,
                    96.,
                );
            }
            part(Part(u, v, w, 138.), shaft, sill - 72. * px, 96.);
            draw_rectangle(shaft - 48., y, 96., 8., color_u8!(124, 85, 50, 255));
            draw_rectangle(shaft - 48., y, 96., 2., color_u8!(255, 215, 135, 255));
        }

        let unloading = w
            .opening()
            .is_some_and(|o| o.beat == crate::opening::Beat::Walk && !o.claim.has_blue());
        let sway = if unloading {
            2.5 * ((w.ticks as f32 + f.alpha) * 0.065).sin()
        } else {
            0.
        };
        part(CARGO, 949. + sway, 1486., 42.);
        part(PULLEY, 949., 1426., 25.);
        use crate::painted::kit::{CHAIN, GEAR, LAMP};
        // 창구 위의 돌 두 칸은 승강로 보에서 매단 평형추다.
        // 위층 바닥 아랫면(43행)에서 돌 윗면(46행)까지만 줄을 보인다.
        if left.y < 1840. && left.y + size.y > 1720. && left.x < 440. {
            for x in [372., 428.] {
                CHAIN.draw(
                    vec2(x, 1720.),
                    0.,
                    Vec2::splat(122. / CHAIN.drop()),
                    color_u8!(144, 157, 175, 255),
                );
            }
        }
        for (x, y) in [(304., 1240.), (762., 1920.)] {
            if left.x > x + 30.
                || left.x + size.x < x - 30.
                || left.y > y + 120.
                || left.y + size.y < y
            {
                continue;
            }
            CHAIN.draw(
                vec2(x, y),
                0.,
                Vec2::splat(1.4),
                color_u8!(161, 174, 192, 255),
            );
            LAMP.draw(vec2(x, y + 66.), 0., Vec2::splat(1.75), WHITE);
        }
        part(MOTOR, 455., 1680., 121.);
        GEAR.draw(
            vec2(455., 1626.),
            w.opening()
                .map_or(0., |o| o.ride.height(w.seen_body(f.alpha).bottom()) * 0.01),
            Vec2::splat(0.73),
            color_u8!(204, 190, 172, 255),
        );

        // 수거대 너머는 세탁소가 내려가는 빈 수직 공간이다.
        for x in [208., 319.] {
            part(RAIL, x, 1680., 110.)
        }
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
        station::{PIPE, SENSOR},
    };
    let near = |a, b| left.x < b && left.x + size.x > a;
    if near(760., 1720.) {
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
        // 다락 빗장을 열면 접히는 관받침. 남아 있는 두 칸만 급기관에 고정한다.
        for row in [50, 51] {
            let shoe = crate::hook::Cell(37, row);
            if w.line.map.get(shoe) == crate::hook::Tile::Stone {
                let y = shoe.mid().y;
                pipe(PIPE.mid(), y - 20., shoe.mid().x, y);
                part(BRACE, PIPE.mid() + 13., y + 16., 31.);
            }
        }
        part(MOTOR, 1528., 2160., 100.);
        // 1층 통로와 아래 인쇄실은 같은 운반대의 양 끝이다.
        crate::painted::kit::LAMP.draw(vec2(1173., 1964.), 0., Vec2::splat(1.42), WHITE);
        part(BRACE, 1312., 2019., 75.);
        part(PULLEY, 1285., 1884., 36.);
        // 반출구 양옆의 사슬을 따라 인쇄실 손잡이가 거리로 연결된다.
        let outlet = crate::station::PRESS;
        part(SEAT, outlet.x - 20., outlet.y, 38.);
        // 서쪽 발권대에서 내려다보이는 동력실. 벨트 뒤로 주축과 모터를 둔다.
        part(MOTOR, 1161., 2400., 106.);
        for x in [outlet.x - 58., outlet.x + 58.] {
            part(PILLAR, x, outlet.y, 28.);
            part(BRACE, x, 2214., 48.);
        }
        part(PILLAR, 1350., 2280., 39.);
        if !w.route.works_open() {
            part(CARGO, 1331., 2280., 45.);
        }

        if w.route.side_paths() {
            if w.route.finds.ticket {
                part(SIGNAL, outlet.x - 55., 2160., 32.);
            }
            let decks = w.route.gantry();
            if !w.route.finds.chart {
                // 판이 걸리면 고리가 감겨 올라간다. 착지한 길잡이의 챙 위를 비운다.
                let (hook, top) = if let Some(&(_, _, row)) = decks.first() {
                    let t = (crate::station::TRANSFER_TICKS.saturating_sub(w.route.transfer_left)
                        as f32
                        / 18.)
                        .min(1.);
                    (1984. - 44. * t, row as f32 * TILE)
                } else {
                    (1984., 2000.)
                };
                draw_line(1396., hook - 10., 1396., top, 3., iron);
                part(PULLEY, 1396., hook, 49.);
                if decks.is_empty() {
                    part(CARGO, 1399., 2052., 52.);
                }
            }
            for &(a, b, y) in decks {
                let (x, end, floor) = (a as f32 * TILE, b as f32 * TILE, y as f32 * TILE);
                part(BRACE, x + 32., floor + 61., 62.);
                part(BRACE, end - 30., floor + 61., 62.);
                let width = (end - x) * 0.5;
                for fraction in [0.25, 0.75] {
                    part(RAIL, x + (end - x) * fraction, floor, width);
                }
            }
        }
    }
    if near(1710., 2580.) {
        // 시장 지붕 아래에서 검표 문틀까지. 신호등은 통과 가능할 때에만 켜진다.

        // 검표등은 동쪽 외벽에서만 내민다. 주거 골목 위는 열어 둔다.
        draw_line(
            SENSOR.mid(),
            1900.,
            2520.,
            1900.,
            7.,
            color_u8!(54, 47, 52, 255),
        );
        draw_line(
            SENSOR.mid(),
            1900.,
            SENSOR.mid(),
            1940.,
            5.,
            color_u8!(54, 47, 52, 255),
        );
        crate::painted::kit::LAMP.draw(vec2(SENSOR.mid(), 1940.), 0., Vec2::splat(1.6), WHITE);
        if w.route.gate {
            part(SIGNAL, 2500., 2060., 48.);
        }
    }
}

// 급기관 아래로 이어지는 점검 수직갱과 문짝. 추는 충돌면 바로 앞에 단다.
fn pump(w: &World, left: Vec2, size: Vec2, part: &impl Fn(Part, f32, f32, f32)) {
    use crate::station::pump::{DEVICE, HATCH, WALK, WEIGHT};
    let r = &w.route;
    let face = WEIGHT.mid().x + 20.;
    let iron = color_u8!(45, 54, 64, 255);
    let brass = color_u8!(248, 183, 84, 255);
    // 서쪽 뚜껑과 추에 같은 황동 고리를 단다. 열린 뚜껑은 왼쪽으로 접힌다.
    let ring = |x, y| {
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
    // 동쪽 두 점검판이 열린 동안만 서쪽 수직갱을 드러낸다.
    // 발판의 실제 윗선과 휘어짐은 land가 담당한다.
    if r.works_open() {
        let tile = crate::hook::TILE;
        let lower = WALK + 3. * tile;
        // 가로로 보이는 부재는 실제로 밟고 내려갈 수 있는 두 점검판뿐이다.
        for x in [HATCH.start as f32 * tile + 5., HATCH.end as f32 * tile - 5.] {
            for (top, bottom) in [
                (WALK - 2. * tile, WALK),
                (WALK + 12., lower),
                (lower + 12., lower + 2. * tile),
            ] {
                draw_line(x, top, x, bottom, 7., iron);
                draw_line(
                    x - 2.,
                    top,
                    x - 2.,
                    bottom,
                    1.5,
                    color_u8!(151, 142, 110, 255),
                );
            }
        }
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

// 집게와 짐은 권양대에 매달리고 난간은 실제로 발이 닿는 점검교에서만 이어진다.
const BEAM: f32 = 1260.;
fn dock(part: &impl Fn(Part, f32, f32, f32), edge: bool) {
    use crate::opening::{BASKET, DOCK};
    if edge {
        part(BRACE, 1228., 1545., 65.);
        part(BRACE, 1534., 1545., 65.);
        return;
    }
    let dark = color_u8!(44, 43, 54, 255);
    let center = BASKET - 12.;
    part(SPAN, 1340., 1800., 280.);
    let beam = BEAM;
    draw_line(1040., beam, center + 76., beam, 11., dark);
    for x in [1210., 1550.] {
        draw_line(x, beam, x, 1480., 3., dark);
        part(PULLEY, x, beam + 54., 23.);
    }
    part(LIFT, center, DOCK, 138.);
    for x in [center - 34., center + 34.] {
        draw_line(x, beam, x, DOCK - 130., 3., dark);
        part(PULLEY, x, beam + 60., 25.);
    }
}

fn carriage(tick: f32) -> Vec2 {
    use crate::{
        hook::TILE,
        opening::{BASKET, QUAY_START},
    };
    let elapsed = tick.min(600. - tick);
    // 양 끝에서만 잠깐 내리고, 운반 중에는 길잡이 머리 위를 비운다.
    let ease = |u: f32| {
        let t = u.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let west = QUAY_START as f32 * TILE + 68.;
    let east = BASKET - 135.;
    vec2(
        west + (east - west) * ease((elapsed - 40.) / 220.),
        1356. + 34. * (1. - ease(elapsed.min(300. - elapsed) / 40.)),
    )
}

// 검표판은 보행로 뒤쪽의 하역기를 부른다. 보행로의 높이와 통행 시점은
// station::concourse가 전담한다. 대여 중인 옛 경로에는 다른 틈이 있다.
fn freight(f: &Frame, left: Vec2, size: Vec2, part: &impl Fn(Part, f32, f32, f32)) {
    use crate::{
        hook::TILE,
        station::{Chapter, GAP},
    };
    let r = &f.world.route;
    let x = GAP.start as f32 * TILE + 148.;
    let floor = f.world.line.map.start.y;
    if left.x > x + 128.
        || left.x + size.x < x - 128.
        || left.y > floor
        || left.y + size.y < floor - 400.
        || r.ability
        || r.chapter >= Chapter::Hook
    {
        return;
    }
    let iron = color_u8!(53, 52, 62, 255);
    let brass = color_u8!(161, 126, 81, 255);
    let beam = floor - 264.;
    for dx in [-112., 112.] {
        draw_line(x + dx, beam, x + dx, floor, 7., iron);
        draw_line(x + dx + 2., beam, x + dx + 2., floor, 1.8, brass);
    }
    draw_line(x - 115., beam, x + 115., beam, 11., iron);
    part(MOTOR, x, beam + 9., 58.);
    let lift = r.freight_rise(f.alpha);
    let y = floor + 7. + 232. * (1. - lift);
    for dx in [-5., 5.] {
        draw_line(x + dx, beam, x + dx, y - 208., 3., iron);
    }
    if lift <= 0. {
        return;
    }
    // 고리는 천장에 붙이고, 문턱은 타일 뒤로 숨긴다. 시장 집게와 같은 두 땀.
    part(LIFT, x, y, 191.);
    part(CARGO, x - 40., y - 15., 71.);
    part(CARGO, x + 33., y - 15., 60.);
    let tick = f.world.ticks as f32 + f.alpha;
    super::threshold::caught(vec2(x + 80., y - 139.), 43., tick);
    for dx in [-108., 108.] {
        draw_rectangle(x + dx - 8., y - 50., 16., 30., iron);
        draw_circle(x + dx, y - 37., 5., brass);
    }
}

// 승강기 원화의 마룻장과 놋쇠 이음쇠. 위아래 칸 중 베고 남은 판만 보인다.
fn shutter(tex: &Texture2D, panels: [bool; 2]) {
    let plank = |source: Rect, at: Vec2, size: Vec2, turn: f32, tint: Color| {
        draw_texture_ex(
            tex,
            at.x,
            at.y,
            tint,
            DrawTextureParams {
                source: Some(source),
                dest_size: Some(size),
                rotation: turn,
                ..Default::default()
            },
        );
    };
    let iron = color_u8!(39, 39, 45, 255);
    let brass = Rect::new(260., 184., 13., 62.);
    for (row, closed) in panels.into_iter().enumerate() {
        if !closed {
            continue;
        }
        let y = 2080. + 40. * row as f32;
        draw_rectangle(639., y, 42., 40., iron);
        for i in 0..4 {
            let skew = [-0.03, 0.06, -0.08, 0.01][i];
            plank(
                Rect::new(292. + (i % 2) as f32 * 53., 218., 82., 22.),
                vec2(640., y + i as f32 * 10.),
                vec2(40., 9.5),
                skew,
                [color_u8!(241, 218, 198, 255), color_u8!(196, 190, 181, 255)][(i + row) % 2],
            );
        }
        for x in [639., 675.] {
            plank(brass, vec2(x, y), vec2(6., 40.), 0., WHITE);
        }
        // 비틀린 가로 빗장의 왼쪽 걸쇠에 빨랫줄이 물린다.
        let latch = if row == 0 { y + 3. } else { y + 22. };
        plank(
            Rect::new(272., 237., 140., 12.),
            vec2(635., latch),
            vec2(46., 7.),
            0.10,
            WHITE,
        );
        plank(
            Rect::new(259., 157., 21., 18.),
            vec2(633., latch - 5.),
            vec2(11., 11.),
            0.,
            WHITE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carriage_hoists_before_traversing_and_returns_without_a_jump() {
        let start = carriage(0.);
        let end = carriage(300.);
        assert_eq!(start, carriage(600.));
        assert_eq!(start.x, carriage(40.).x);
        assert_eq!(end.x, carriage(260.).x);
        assert!(start.x < end.x);
        for tick in 0..600 {
            let load = carriage(tick as f32);
            assert!(load.y < crate::opening::DOCK - 80.);
            if load.x != carriage(tick as f32 + 1.).x {
                assert_eq!(load.y, carriage(40.).y);
            }
        }
    }
}
