//! 중앙역 단면. 기존 구역 아틀라스의 채광창과 벽면을 재사용한다.
use super::*;

fn piece(tex: &Texture2D, src: Rect, dst: Rect, tint: Color) {
    draw_texture_ex(
        tex,
        dst.x,
        dst.y,
        tint,
        DrawTextureParams {
            source: Some(src),
            dest_size: Some(dst.size()),
            ..Default::default()
        },
    );
}

// 열차 뒤로 보이는 권양탑. 창밖은 느리게, 내부의 아치는 월드 좌표 그대로.
pub(super) fn sky(f: &Frame, left: Vec2, size: Vec2) {
    if !f.world.route.continuous {
        return;
    }
    let c = left + size * 0.5;
    let a = ((1550. - c.x) / 460.).clamp(0., 1.) * ((2530. - c.y) / 420.).clamp(0., 1.);
    if a <= 0. {
        return;
    }
    let tex = &f.panel.district.sheet;
    let span = size.x.max(2. * size.y);
    let x = (size.x - span) * 0.5 - (c.x - 540.).clamp(-540., 540.) * 0.14;
    let y = (size.y - span * 0.5) * 0.5 - (c.y - 1420.).clamp(-400., 400.) * 0.11;
    let dst = Rect::new(x - 90., y - 48., span + 180., span * 0.5 + 96.);
    piece(
        tex,
        Rect::new(2., 2., 1020., 508.),
        dst,
        Color::new(0.79, 0.88, 0.96, a),
    );
    let shade = ((c.y - 1590.) / 440.).clamp(0., 1.);
    if shade > 0. {
        piece(
            tex,
            Rect::new(2., 514., 1020., 508.),
            dst,
            Color::new(0.83, 0.91, 1., a * shade),
        );
    }
    draw_rectangle(
        0.,
        0.,
        size.x,
        size.y,
        Color::new(0.23, 0.33, 0.43, a * 0.28),
    );
}
