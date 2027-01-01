use super::*;

// 한 지주를 따라 흐르는 빗물. 승강장과 수거대의 보 앞에는 홈통만,
// 창구 뒤의 기운 처마에는 물을 받는 끝단만 둔다. 승강기와 빨랫줄은 건드리지 않는다.
pub(crate) fn runoff(f: &Frame, view: Rect) {
    use crate::opening::{GALLERY, PLATFORM};
    const X: f32 = 199.;
    if !view.overlaps(&Rect::new(160., PLATFORM, 210., 2160. - PLATFORM)) {
        return;
    }
    let patina = color_u8!(56, 83, 84, 255);
    let brass = color_u8!(183, 143, 87, 255);
    let pipe = |a: Vec2, b: Vec2, c| {
        line(a, b, 14., EDGE);
        line(a, b, 10., c);
        let offset = (b - a).normalize().perp() * 2.7;
        line(a + offset, b + offset, 1.7, color_u8!(201, 192, 155, 180));
    };
    let collar = |y| {
        draw_rectangle(X - 10., y - 4., 20., 9., EDGE);
        draw_rectangle(X - 9., y - 3., 18., 6., brass);
        draw_rectangle(X - 8., y - 3., 16., 1.6, LIGHT);
    };
    if view.y < GALLERY {
        pipe(vec2(X, PLATFORM + 19.), vec2(X, GALLERY), patina);
        for y in [PLATFORM + 66., 1455., GALLERY - 17.] {
            collar(y);
        }
        // 매립된 그레이팅은 실제 보행면 위로 솟지 않는다.
        draw_rectangle(X - 31., PLATFORM + 2., 62., 18., EDGE);
        for i in 0..10 {
            draw_rectangle(X - 29. + i as f32 * 6., PLATFORM + 4., 3., 13., brass);
        }
        collar(PLATFORM + 23.);
    }
    if view.bottom() < GALLERY {
        return;
    }
    let bend = vec2(X, 1855.);
    pipe(vec2(X, GALLERY), bend, patina);
    pipe(bend, vec2(237., 1871.), WOOD);
    pipe(vec2(237., 1867.), vec2(237., 1883.), patina);
    for y in [GALLERY + 17., GALLERY + 77., 1848.] {
        collar(y);
    }
    // 하부 이음은 새 황동 고리 대신 철사로 묶여 있다.
    for dy in [0., 5., 10.] {
        line(
            vec2(X - 10., 1796. + dy),
            vec2(X + 10., 1790. + dy),
            3.,
            EDGE,
        );
    }
    if view.bottom() < 1880. {
        return;
    }
    let tin = color_u8!(173, 185, 199, 255);
    let roof = Rect::new(175., 1979., 177., 61.);
    let frame = crate::painted::kit::FRAME;
    let scale = (2160. - roof.y - 62.) / frame.drop();
    frame.draw(
        vec2(roof.center().x, 2160. - frame.drop() * scale),
        0.,
        Vec2::splat(scale),
        color_u8!(109, 126, 144, 255),
    );
    // 같은 골목의 창틀과 골함석. 세탁소와 텍스처를 공유하고 출입구 위만 가린다.
    HOUSE.with(|tex| {
        draw_texture_ex(
            tex,
            roof.x,
            roof.y,
            tin,
            DrawTextureParams {
                source: Some(Rect::new(12., 176., 177., 61.)),
                dest_size: Some(roof.size()),
                ..Default::default()
            },
        )
    });
    let tick = (f.world.ticks % 48) as f32 + f.alpha;
    let water = color_u8!(171, 219, 227, 205);
    let edge = vec2(342., 2007.);
    let gutter = vec2(246., 2001.);
    line(gutter, edge, 4., EDGE);
    line(gutter, edge, 1.5, patina);
    let flow = ((tick + 22.) % 48.) / 18.;
    if flow < 1. {
        line(
            gutter.lerp(edge, flow),
            gutter.lerp(edge, (flow + 0.15).min(1.)),
            2.,
            water,
        );
    }
    for (x, from, to, delay) in [(237., 1883., 1984., 0.), (edge.x, edge.y, 2159., 44.)] {
        for phase in [0., 5., 13.] {
            let t = ((tick + 96. - delay - phase) % 48.) / 26.;
            if t < 1. {
                let y = from + (to - from) * t * t;
                line(vec2(x, y), vec2(x, (y + 4. + t * 9.).min(to)), 2.6, water);
            } else if t < 1.28 {
                let r = 2. + (t - 1.) * 22.;
                line(vec2(x - r, to), vec2(x + r, to), 1.6, water);
            }
        }
    }
}
