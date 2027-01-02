//! 시장 아래 인쇄실. 보관표 인출은 기존 손잡이 입력으로만 일어난다.
use super::*;
use crate::painted::kit;

// 꺼내는 동작이 끝나면 저장된 발견 사실만으로 같은 정지 화면을 복원한다.
fn feed(tick: Option<u64>, now: u64, alpha: f32) -> f32 {
    tick.map_or(1., |start| {
        ((now.saturating_sub(start) as f32 + alpha) / 24.).min(1.)
    })
}

pub(crate) fn draw(f: &Frame, view: Rect) {
    let floor = crate::station::PRESS_FLOOR as f32 * crate::hook::TILE;
    if !view.overlaps(&Rect::new(760., 2160., 600., floor - 2160.)) {
        return;
    }
    let r = &f.world.route;
    let out = r.finds.ticket;
    let cycle = if out {
        feed(r.press_tick, f.world.ticks, f.alpha)
    } else {
        0.
    };
    let iron = color_u8!(56, 67, 76, 255);
    let bronze = color_u8!(165, 118, 70, 255);

    // 롤러 중심은 다리 위에 얹고, 뒤쪽 전등은 천장 안쪽 홈에 단다.
    // 기계실의 주축에서 위쪽 카드 이송 롤러까지 한 쌍의 벨트가 돈다.
    let trestle = kit::FRAME;
    let axle = vec2(1048., floor - 72.);
    trestle.draw(
        axle,
        0.,
        vec2(1.22, (floor - axle.y) / trestle.drop()),
        color_u8!(166, 163, 157, 255),
    );
    for sign in [-1., 1.] {
        let a = axle + vec2(sign * 31., 0.);
        let b = vec2(1028. + sign * 13., 2235.);
        line(a, b, 6., EDGE);
        line(a, b, 2., bronze);
    }
    kit::GEAR.draw(
        axle,
        cycle * 1.18,
        Vec2::splat(0.94),
        color_u8!(164, 143, 116, 255),
    );
    for x in [985., 1129.] {
        let lamp = vec2(x, 2200.);
        for radius in [16., 31., 46.] {
            draw_circle(x, 2217., radius, color_u8!(255, 182, 82, 14));
        }
        kit::LAMP.draw(lamp, 0., Vec2::splat(0.87), WHITE);
    }
    // 서쪽과 동쪽 출입구 사이. 천장에 매달린 축받이의 아래로 종이가 통과한다.
    for x in [1028., 1100.] {
        line(vec2(x, 2200.), vec2(x, 2235.), 8., EDGE);
        line(vec2(x, 2200.), vec2(x, 2235.), 4., bronze);
        kit::GEAR.draw(
            vec2(x, 2235.),
            cycle * 2.8,
            Vec2::splat(0.34),
            color_u8!(183, 171, 152, 255),
        );
    }
    let a = vec2(957., 2223.);
    let b = vec2(1176., 2223.);
    for (y, width, c) in [
        (10., 8., iron),
        (0., 14., EDGE),
        (0., 9., color_u8!(211, 181, 137, 255)),
    ] {
        line(a + vec2(0., y), b + vec2(0., y), width, c);
    }
    for i in 0..7 {
        let at = b - vec2((i as f32 + cycle) * 31., 0.);
        line(at - vec2(0., 4.), at + vec2(0., 4.), 2., WOOD);
    }
    for x in [1028., 1100.] {
        draw_circle(x, 2235., 6., EDGE);
        draw_circle(x, 2235., 3., bronze);
    }
    // 동쪽 원지대 아래의 보관함. 이미 찍힌 표가 맨 앞 칸에 꽂혀 있다.
    draw_rectangle(1110., 2201., 101., 41., EDGE);
    for x in [1114., 1162.] {
        draw_rectangle(x, 2204., 45., 35., WOOD);
        for y in [2207., 2212., 2217.] {
            draw_rectangle(x + 3., y, 39., 15., color_u8!(174, 145, 107, 255));
            draw_rectangle(x + 3., y + 2., 39., 12., color_u8!(98, 73, 56, 255));
        }
    }
    kit::GEAR.draw(vec2(1176., 2248.), -cycle * 4., Vec2::splat(0.53), WHITE);
    prop_to(18, LEVER.x, LEVER.y, LEVER_SIZE, 1., out, WHITE);
    // 조작 범위의 가장 동쪽에서도 투구에 가리지 않는 별도 배출구.
    let slot = vec2(a.x, 2245.);
    line(slot - vec2(25., 0.), slot + vec2(25., 0.), 11., EDGE);
    line(slot - vec2(24., 4.), slot + vec2(24., -4.), 2., bronze);
    // 날짜 도장과 구멍은 이동 전부터 같은 카드에 있다. 특정 날짜를 새로 정하지 않는다.
    let x = 1136. + (slot.x - 1136.) * cycle;
    let y = 2213. + 3. * cycle;
    draw_rectangle(x - 22., y - 2., 44., 29., EDGE);
    draw_rectangle(x - 20., y, 40., 25., color_u8!(244, 208, 147, 255));
    draw_rectangle(x - 14., y, 3., 25., RED);
    draw_rectangle_lines(x - 8., y + 3., 24., 10., 2., WOOD);
    for dx in [-5., 2., 8.] {
        draw_rectangle(x + dx, y + 6., 4., 4., WOOD);
    }
    draw_circle(x + 11., y + 19., 3.6, EDGE);
    if !out {
        draw_rectangle(1113., 2237., 46., 5., WOOD);
        draw_rectangle(1128., 2238., 16., 3., bronze);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ticket_feeds_once_and_is_already_out_on_resume() {
        assert_eq!(feed(Some(50), 50, 0.), 0.);
        assert_eq!(feed(Some(50), 62, 0.), 0.5);
        assert_eq!(feed(Some(50), 75, 0.), 1.);
        assert_eq!(feed(None, 0, 0.), 1.);
    }
}
