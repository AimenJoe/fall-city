//! 중앙역 위층 창. tools/nano_banana/placement.json의 원화 좌표와 월드 좌표를 분리한다.
mod section;
use super::*;
use std::cell::RefCell;

// 원화의 배치 기준은 유지하고, 창이 보이는 1000 단위에서 하늘이 왼쪽을 덮도록 한다.
const SKY: f32 = 0.80;
const TOWER: f32 = 0.90;
const TRANSOM: Rect = Rect::new(840., 920., 840., 280.);
const OPENING: Rect = Rect::new(40., 920., 760., 316.);
const FADE: f32 = 1180.;
const END: f32 = 1236.;

const HALL: Rect = Rect::new(40., 1200., 1640., 480.);
const STREET: Rect = Rect::new(40., 1680., 2460., 480.);
const CLOUD: Rect = Rect::new(4., 4., 1008., 336.);
const WHEEL: Rect = Rect::new(612., 348., 400., 410.);
const ARCH: Rect = Rect::new(4., 348., 600., 377.);

/// Lower windows end in the stone floor. Fade the sky at the jambs so
/// the city beyond stays visible through the broken outer walls.
fn bay(mesh: &mut Mesh, left: Vec2, area: Rect, src: Rect, dst: Rect, tint: Color) {
    let Some(r) = dst.intersect(area) else { return };
    let fade = |x: f32| ((x - area.x).min(area.right() - x) / 96.).clamp(0., 1.);
    let mut start = r.x;
    for end in [area.x + 96., area.right() - 96., r.right()] {
        let end = end.min(r.right());
        if start >= end {
            continue;
        }
        let first = mesh.vertices.len() as u16;
        for y in [r.y, r.bottom()] {
            for x in [start, end] {
                let uv =
                    (src.point() + (vec2(x, y) - dst.point()) / dst.size() * src.size()) / 1024.;
                mesh.vertices.push(Vertex::new(
                    x - left.x,
                    y - left.y,
                    0.,
                    uv.x,
                    uv.y,
                    Color {
                        a: tint.a * fade(x),
                        ..tint
                    },
                ));
            }
        }
        mesh.indices
            .extend([first, first + 1, first + 2, first + 2, first + 1, first + 3]);
        start = end;
    }
}

fn append(mesh: &mut Mesh, src: Rect, dst: Rect, tint: Color, left: Vec2) {
    let Some(r) = dst.intersect(OPENING) else {
        return;
    };
    let first = mesh.vertices.len() as u16;
    for (row, y) in [r.y, FADE, r.bottom()].into_iter().enumerate() {
        if row == 1 && (r.y >= FADE || r.bottom() <= FADE) {
            continue;
        }
        for x in [r.x, r.right()] {
            let uv = (src.point() + (vec2(x, y) - dst.point()) / dst.size() * src.size()) / 1024.;
            let alpha = ((END - y) / (END - FADE)).clamp(0., 1.);
            mesh.vertices.push(Vertex::new(
                x - left.x,
                y - left.y,
                0.,
                uv.x,
                uv.y,
                Color {
                    a: tint.a * alpha,
                    ..tint
                },
            ));
        }
    }
    for i in (first..mesh.vertices.len() as u16 - 2).step_by(2) {
        mesh.indices.extend([i, i + 1, i + 2, i + 2, i + 1, i + 3]);
    }
}

thread_local! {
    static WINDOW: RefCell<Mesh> = RefCell::new(Mesh {
        vertices: Vec::with_capacity(100),
        indices: Vec::with_capacity(156),
        texture: Some(Texture2D::from_file_with_format(
            include_bytes!("../../tools/nano_banana/station-runtime.png"),
            Some(ImageFormat::Png),
        )),
    });
}

// Passenger glazing and the two inhabited courts are recessed behind the rail.
// Preserve the open sky over the sorting plant. Camera movement shifts the
// source within the overscan, never the actual end of a wall.
thread_local! {
    static GLASS: Texture2D = Texture2D::from_file_with_format(
        include_bytes!("../../assets/painted/arcade.png"), Some(ImageFormat::Png));
    static MARKET: Texture2D = Texture2D::from_file_with_format(
        include_bytes!("../../assets/painted/market-hall.png"), Some(ImageFormat::Png));
    static COURT: Texture2D = Texture2D::from_file_with_format(
        include_bytes!("../../assets/painted/courts.png"), Some(ImageFormat::Png));
}
fn backdrop(origin: Vec2, view: Rect, plane: Rect, tex: &Texture2D, src: Rect, tint: Color) {
    let Some(r) = view.intersect(plane) else {
        return;
    };
    let scale = src.size() / plane.size();
    let uv = src.point() + (r.point() - plane.point()) * scale;
    draw_texture_ex(
        tex,
        r.x - origin.x,
        r.y - origin.y,
        tint,
        DrawTextureParams {
            source: Some(Rect::new(uv.x, uv.y, r.w * scale.x, r.h * scale.y)),
            dest_size: Some(r.size()),
            ..Default::default()
        },
    );
}

// 지상 신호소 바로 아래는 같은 벽체의 안쪽이다. 양쪽 반출구의 하늘만 남긴다.
pub(super) fn print_hall(view: Rect) {
    section::undercroft(view);
    let room = Rect::new(760., 2160., 600., 240.);
    if !view.overlaps(&room) {
        return;
    }
    GLASS.with(|t| {
        backdrop(
            Vec2::ZERO,
            view,
            room,
            t,
            Rect::new(60., 288., 740., 195.),
            WHITE,
        )
    });
    MARKET.with(|t| {
        backdrop(
            Vec2::ZERO,
            view,
            Rect::new(794., 2160., 540., 240.),
            t,
            Rect::new(424., 270., 460., 210.),
            color_u8!(157, 159, 163, 255),
        )
    });
}
fn pan(view: Rect, center: f32) -> f32 {
    ((view.center().x - center) * 0.09).clamp(-54., 54.)
}

// 회랑 기둥 뒤로 지나가는 열차는 창이 열린 구간에서만 보인다.
pub(super) fn glass(view: Rect) {
    // 종에서 보이는 먼 유리 지붕과 지도 가게 뒤쪽의 주거 안뜰.
    // 상점 뒤로 지나는 골목은 거리와 같은 높이로 고정하고 유리 지붕만 시차를 준다.
    let court = Rect::new(1680., 1760., 840., 400.);
    if view.overlaps(&court) {
        MARKET.with(|t| {
            backdrop(
                view.point(),
                view,
                Rect::new(1680., 1760., 390., 400.),
                t,
                Rect::new(416. - pan(view, 1860.), 0., 314., 322.),
                color_u8!(210, 214, 219, 255),
            )
        });
        COURT.with(|t| {
            backdrop(
                view.point(),
                view,
                Rect::new(2070., 1760., 450., 400.),
                t,
                Rect::new(274., 32., 452., 400.),
                color_u8!(190, 182, 177, 255),
            )
        });
    }

    if view.overlaps(&OPENING) {
        GLASS.with(|t| {
            backdrop(
                view.point(),
                view,
                Rect::new(40., 920., 78., 280.),
                t,
                Rect::new(319. - pan(view, 150.) * 0.1, 154., 64., 224.),
                color_u8!(226, 225, 220, 255),
            )
        });
    }
}
fn arcade(view: Rect) {
    let pan = |center| pan(view, center);
    // 같은 역사 동편 채광창. 승강로 벽 너머의 점검단을 맨 하늘과 분리한다.
    if view.overlaps(&TRANSOM) {
        GLASS.with(|t| {
            backdrop(
                view.point(),
                view,
                TRANSOM,
                t,
                Rect::new(60. - pan(1260.), 75., 888., 296.),
                color_u8!(171, 189, 199, 242),
            )
        });
    }
    // 수하물선 천장 위의 채광층은 맞은편 외벽까지 이어진다.
    let clerestory = Rect::new(1680., 920., 1360., 280.);
    if view.overlaps(&clerestory) {
        GLASS.with(|t| {
            backdrop(
                view.point(),
                view,
                clerestory,
                t,
                Rect::new(248. - pan(2360.), 18., 704., 146.),
                color_u8!(175, 190, 208, 255),
            )
        });
    }
    let freight = Rect::new(1680., 1200., 1360., 560.);
    if view.overlaps(&freight) {
        COURT.with(|t| {
            backdrop(
                view.point(),
                view,
                freight,
                t,
                Rect::new(60. - pan(2360.), 72., 838., 350.),
                color_u8!(160, 179, 202, 255),
            )
        });
    }
    // 하역장 아래의 긴 채광 틈은 신호소 위층으로 열린다.
    // 교각 사이에서 기존 시장 아치가 중간에 잘려 보이지 않게 같은 안뜰 색을 쓴다.
    let slots = Rect::new(960., 1720., 720., 80.);
    if view.overlaps(&slots) {
        COURT.with(|t| {
            backdrop(
                view.point(),
                view,
                slots,
                t,
                Rect::new(94. - pan(1320.), 357., 760., 84.),
                color_u8!(126, 146, 168, 255),
            )
        });
    }
    // Roof level and street level meet behind the continuous deck.
    // Keep the doors and laundry level with the street instead of cropping
    // out the inhabited floors below a single oversized roof.
    for (plane, source, tint) in [
        (
            Rect::new(40., 1240., 800., 454.),
            Rect::new(120. - pan(440.), 0., 760., 402.),
            color_u8!(205, 209, 221, 255),
        ),
        (
            Rect::new(40., 1694., 1000., 466.),
            Rect::new(62. - pan(540.), 28., 890., 404.),
            color_u8!(184, 186, 200, 255),
        ),
    ] {
        if view.overlaps(&plane) {
            COURT.with(|t| backdrop(view.point(), view, plane, t, source, tint));
        }
    }
}

// These fasciae dress *solid* runs only. Caps, cracks, planks and gameplay
// edges remain independent. Split on a missing cell rather than painting
// across a return lift, the drain or the opening in the freight track.
pub(super) fn facing(f: &Frame, left: Vec2, size: Vec2) {
    use crate::hook::{Cell, Tile};
    let map = &f.world.line.map;
    let view = Rect::new(left.x, left.y, size.x, size.y);
    let visible = |rect: Rect| view.overlaps(&rect);
    let enamel = color_u8!(252, 242, 234, 255);
    // The market viaduct and the western concourse have solid piers.
    // Never cover the counterweight hatch or the west shortcut.
    for (start, end, row) in [(3, 26, 54), (34, 42, 54), (24, 42, 40)] {
        let rect = Rect::new(
            start as f32 * 40.,
            row as f32 * 40. + 8.,
            (end - start) as f32 * 40.,
            112.,
        );
        if visible(rect) {
            let finish = if start == 3 { &COURT } else { &MARKET };
            finish.with(|tex| {
                let mut a = start;
                for x in start..=end {
                    if x == end || !(row..row + 3).all(|y| map.get(Cell(x, y)) == Tile::Stone) {
                        if a < x {
                            let part =
                                Rect::new(a as f32 * 40., rect.y, (x - a) as f32 * 40., rect.h);
                            let span = if start == 3 {
                                986.
                            } else if row == 54 {
                                310.
                            } else {
                                1004.
                            };
                            let u = (part.x - rect.x) / rect.w * span;
                            backdrop(
                                Vec2::ZERO,
                                view,
                                part,
                                tex,
                                if start == 3 {
                                    Rect::new(5. + u, 432., part.w / rect.w * span, 95.)
                                } else {
                                    Rect::new(2. + u, 325., part.w / rect.w * span, 149.)
                                },
                                color_u8!(108, 127, 152, 255),
                            );
                        }
                        a = x + 1;
                    }
                }
            });
        }
    }
    GLASS.with(|t| {
        if left.x < 40. {
            for y in [880., 1200., 1680., 2160.] {
                let h = if y == 1200. || y == 1680. { 480. } else { 320. };
                // 서쪽 벽의 상부는 채광창이다. 아래 불투명 난간과 끝 기둥은
                // 통행 범위를 그대로 보여 주며 렌즈는 건드리지 않는다.
                if y == 880. {
                    backdrop(
                        Vec2::ZERO,
                        view,
                        Rect::new(-340., 920., 340., 200.),
                        t,
                        Rect::new(32., 16., 242., 150.),
                        color_u8!(150, 164, 184, 255),
                    );
                    backdrop(
                        Vec2::ZERO,
                        view,
                        Rect::new(-340., 1120., 340., 80.),
                        t,
                        Rect::new(24., 379., 392., 104.),
                        WHITE,
                    );
                    continue;
                }
                let wall = Rect::new(-570., y, 610., h);
                if visible(wall) {
                    backdrop(
                        Vec2::ZERO,
                        view,
                        wall,
                        t,
                        Rect::new(24., 379., 290., 105.),
                        WHITE,
                    );
                }
            }
        }
        for (a, b, y) in [
            (24, 44, 40),
            (26, 42, 30),
            (42, 61, 30),
            (42, 61, 37),
            (21, 42, 45),
            (28, 36, 57),
        ] {
            let top = y as f32 * 40. + 9.;
            if top > view.bottom() || top + 28. < left.y {
                continue;
            }
            let mut first = a;
            for x in a..=b {
                if x == b || map.get(Cell(x, y)) != Tile::Stone {
                    if first < x {
                        let w = (x - first) as f32 * 40.;
                        backdrop(
                            Vec2::ZERO,
                            view,
                            Rect::new(first as f32 * 40. + 2., top, w - 4., 28.),
                            t,
                            Rect::new(3., 379., w * 0.84, 104.),
                            if (46..=48).contains(&y) {
                                color_u8!(213, 213, 219, 255)
                            } else {
                                enamel
                            },
                        );
                    }
                    first = x + 1;
                }
            }
        }
    });
    section::dress(f, view);
}
pub(super) fn layer(left: Vec2, size: Vec2, near: bool) {
    let view = Rect::new(left.x, left.y, size.x, size.y);
    if ![OPENING, HALL, STREET, TRANSOM]
        .iter()
        .any(|a| a.overlaps(&view))
    {
        return;
    }
    WINDOW.with(|cache| {
        let mut mesh = cache.borrow_mut();
        mesh.vertices.clear();
        mesh.indices.clear();
        for area in [HALL, STREET] {
            if !view.overlaps(&area) {
                continue;
            }
            let hall = area == HALL;
            let mut layer = |src: Rect, x: f32, bottom: f32, width: f32, rate: f32, tint: Color| {
                let h = width * src.h / src.w.abs();
                let dx = (left.x + 440. - x) * (1. - rate);
                let dst = Rect::new(x + dx - width * 0.5, bottom - h, width, h);
                if view.overlaps(&dst) {
                    bay(&mut mesh, left, area, src, dst, tint);
                }
            };
            if near {
                let stone = color_u8!(137, 155, 176, 255);
                if hall {
                    layer(ARCH, 441., 1680., 832., 1., color_u8!(152, 160, 178, 100));
                } else {
                    layer(ARCH, 1356., 2175., 730., 1., stone);
                }
            } else if hall {
                layer(
                    CLOUD,
                    741.,
                    1705.,
                    2350.,
                    SKY,
                    color_u8!(235, 238, 248, 222),
                );
                layer(
                    WHEEL,
                    209.,
                    1692.,
                    236.,
                    TOWER,
                    color_u8!(226, 230, 244, 188),
                );
            } else {
                // Use a mirrored pair with the same translation at the join.
                let dx = (left.x + 440. - 1250.) * (1. - SKY);
                for (src, x) in [
                    (CLOUD, 410.),
                    (Rect::new(CLOUD.right(), CLOUD.y, -CLOUD.w, CLOUD.h), 2090.),
                ] {
                    layer(src, x + dx, 2216., 1680., 1., color_u8!(225, 231, 239, 214));
                }
                for x in [525., 1780.] {
                    layer(WHEEL, x, 2174., 385., TOWER, color_u8!(215, 226, 246, 178));
                }
            }
        }
        if near && view.overlaps(&OPENING) {
            let mut part = |src: Rect, x: f32, y: f32, width: f32, factor: f32, tint: Color| {
                let h = width * src.h / src.w;
                let dx = (left.x + 200.) * (1. - factor);
                let dst = Rect::new(x - width * 0.5 + dx, y - h, width, h);
                append(&mut mesh, src, dst, tint, left);
            };

            part(CLOUD, 420., 1228., 1200., SKY, WHITE);
            part(
                WHEEL,
                413.,
                1227.,
                300.,
                TOWER,
                color_u8!(255, 255, 255, 245),
            );
        }
        if !mesh.indices.is_empty() {
            draw_mesh(&mesh);
        }
        if !near {
            arcade(view);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recessed_bays_keep_source_uvs_inside_their_own_floor() {
        let mut m = Mesh {
            vertices: vec![],
            indices: vec![],
            texture: None,
        };
        for area in [HALL, STREET] {
            for src in [
                CLOUD,
                Rect::new(CLOUD.right(), CLOUD.y, -CLOUD.w, CLOUD.h),
                ARCH,
                WHEEL,
            ] {
                let left = area.point() - vec2(13., 17.);
                let dst = Rect::new(area.x - 40., area.y - 100., area.w + 140., area.h + 175.);
                m.vertices.clear();
                m.indices.clear();
                bay(&mut m, left, area, src, dst, WHITE);
                assert_eq!(m.indices.len(), 18);
                for v in &m.vertices {
                    let p = v.position.truncate() + left;
                    assert!(p.y == area.y || p.y == area.bottom());
                    assert_eq!(
                        v.color[3],
                        if p.x == area.x || p.x == area.right() {
                            0
                        } else {
                            255
                        }
                    );
                    let source = (v.uv * 1024. - src.point()) / src.size();
                    assert!((dst.point() + source * dst.size()).distance(p) < 0.001);
                }
            }
        }
    }
    #[test]
    fn window_clips_uv_and_fades_before_the_lower_floor() {
        let mut m = Mesh {
            vertices: vec![],
            indices: vec![],
            texture: None,
        };
        let sky = Rect::new(4., 4., 1008., 336.);
        for camera in [0., 200., 1000.] {
            let dx = camera * (1. - SKY);
            m.vertices.clear();
            m.indices.clear();
            let left = vec2(-200. + camera, 899.);
            let dst = Rect::new(-180. + dx, 900., 1200., 400.);
            append(&mut m, sky, dst, WHITE, left);
            assert_eq!(m.indices.len(), 12);
            for (i, v) in m.vertices.iter().enumerate() {
                let world = v.position.truncate() + left;
                assert_eq!(world.x, [40., 800.][i % 2]);
                assert_eq!(world.y, [920., 1180., 1236.][i / 2]);
                assert_eq!(v.color[3], if i >= 4 { 0 } else { 255 });
                let expected = dst.point() + (v.uv * 1024. - sky.point()) / sky.size() * dst.size();
                assert!(expected.distance(world) < 0.001);
            }
            append(&mut m, sky, Rect::new(40., 1240., 600., 200.), WHITE, left);
            assert_eq!(m.vertices.len(), 6);
        }
    }
}
