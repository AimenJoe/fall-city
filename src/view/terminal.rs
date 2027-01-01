//! 중앙역 단면. 기존 구역 아틀라스의 채광창과 벽면을 재사용한다.
use super::*;
use crate::hook::{Cell, Tile, TILE};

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
        Color::new(1., 1., 1., a),
    );
    let shade = ((c.y - 1590.) / 440.).clamp(0., 1.);
    if shade > 0. {
        piece(
            tex,
            Rect::new(2., 514., 1020., 508.),
            dst,
            Color::new(1., 1., 1., a * shade),
        );
    }
}
pub(super) fn masonry(f: &Frame, left: Vec2, size: Vec2, tex: &Texture2D) {
    if !f.world.route.continuous || left.x > 1720. || left.y > 2320. || left.y + size.y < 1080. {
        return;
    }
    let map = &f.world.line.map;
    // 같은 아틀라스 안의 조각만 연달아 그린다. 널빤지의 휨과 파손 가능한 벽은 원래 연출을 따른다.
    let lo = Cell::at(left);
    let hi = Cell::at(left + size);
    for j in lo.1.max(27)..=hi.1.min(57) {
        for i in lo.0..=hi.0.min(42) {
            if map.get(Cell(i, j)) != Tile::Stone {
                continue;
            }
            let x = i as f32 * TILE;
            let y = j as f32 * TILE;
            let light = map.get(Cell(i, j - 1)) == Tile::Air;
            let side = [i - 1, i + 1]
                .iter()
                .any(|&n| map.get(Cell(n, j)) == Tile::Air);
            let soffit = map.get(Cell(i, j + 1)) == Tile::Air;
            let dst = Rect::new(x, y, TILE, TILE);
            if side && !light {
                piece(
                    tex,
                    Rect::new(20., 48. + j.rem_euclid(3) as f32 * 47., 42., 47.),
                    dst,
                    color_u8!(140, 145, 159, 255),
                );
            } else {
                // 그늘진 내부는 원래 석벽을 남기고 모서리만 석회암으로 덮는다.
                if !light && !soffit {
                    piece(
                        tex,
                        Rect::new(20., 78., 32., 26.),
                        dst,
                        color_u8!(25, 30, 46, 151),
                    );
                    continue;
                }
                piece(
                    tex,
                    Rect::new(12., 8., 55., 24.),
                    dst,
                    color_u8!(123, 124, 142, 255),
                );
            }
            if soffit {
                piece(
                    tex,
                    Rect::new(9., 226., 62., 20.),
                    Rect::new(x, y + TILE - 10., TILE, 10.),
                    color_u8!(90, 87, 93, 255),
                );
            }
            if light {
                piece(
                    tex,
                    Rect::new(8., 5., 64., 35.),
                    Rect::new(x, y, TILE, 13.),
                    WHITE,
                );
            }
        }
    }
}
