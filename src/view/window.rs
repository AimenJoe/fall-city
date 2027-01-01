//! 중앙역 위층 창. tools/nano_banana/placement.json의 원화 좌표와 월드 좌표를 분리한다.
use super::*;
use std::cell::RefCell;

// 원화의 배치 기준은 유지하고, 창이 보이는 1000 단위에서 하늘이 왼쪽을 덮도록 한다.
const SKY: f32 = 0.80;
const TOWER: f32 = 0.90;
const OPENING: Rect = Rect::new(40., 1120., 760., 316.);
const FADE: f32 = 1380.;
const END: f32 = 1436.;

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
        vertices: Vec::with_capacity(18),
        indices: Vec::with_capacity(36),
        texture: Some(Texture2D::from_file_with_format(
            include_bytes!("../../tools/nano_banana/station-runtime.png"),
            Some(ImageFormat::Png),
        )),
    });
}

const BRACKET: Rect = Rect::new(244., 1406., 32., 32. * 87. / 84.);
/// 불투명한 승강장 옆면만 사용한다. y1400~1406의 황동선은 이 위에 덧그린다.
pub(super) fn bracket(left: Vec2, size: Vec2) {
    if !BRACKET.overlaps(&Rect::new(left.x, left.y, size.x, size.y)) {
        return;
    }
    WINDOW.with(|cache| {
        let m = cache.borrow();
        draw_texture_ex(
            m.texture.as_ref().unwrap(),
            BRACKET.x,
            BRACKET.y,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(612., 766., 84., 87.)),
                dest_size: Some(BRACKET.size()),
                ..Default::default()
            },
        );
    });
}

pub(super) fn layer(left: Vec2, size: Vec2, near: bool) {
    if !OPENING.overlaps(&Rect::new(left.x, left.y, size.x, size.y)) {
        return;
    }
    WINDOW.with(|cache| {
        let mut mesh = cache.borrow_mut();
        mesh.vertices.clear();
        mesh.indices.clear();
        let mut part = |src: Rect, x: f32, y: f32, width: f32, factor: f32, tint: Color| {
            let h = width * src.h / src.w;
            let dx = (left.x + 200.) * (1. - factor);
            let dst = Rect::new(x - width * 0.5 + dx, y - h, width, h);
            append(&mut mesh, src, dst, tint, left);
        };
        if near {
            part(
                Rect::new(4., 348., 600., 377.),
                418.,
                1640.,
                1180.,
                1.,
                WHITE,
            );
            for x in [474., 564.] {
                part(
                    Rect::new(352., 733., 168., 110.),
                    x,
                    1400.,
                    90.,
                    1.,
                    color_u8!(161, 182, 197, 228),
                );
            }
        } else {
            part(
                Rect::new(4., 4., 1008., 336.),
                420.,
                1500.,
                1200.,
                SKY,
                WHITE,
            );
            part(
                Rect::new(612., 348., 400., 410.),
                414.,
                1120. + 256. * 410. / 400.,
                256.,
                TOWER,
                color_u8!(225, 236, 249, 125),
            );
        }
        draw_mesh(&mesh);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_clips_uv_and_fades_before_the_lower_floor() {
        let side = Rect::new(40., 1406., 600., 34.);
        assert!(side.contains(BRACKET.point()));
        assert!(side.contains(BRACKET.point() + BRACKET.size()));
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
            let left = vec2(-200. + camera, 1099.);
            let dst = Rect::new(-180. + dx, 1100., 1200., 400.);
            append(&mut m, sky, dst, WHITE, left);
            assert_eq!(m.indices.len(), 12);
            for (i, v) in m.vertices.iter().enumerate() {
                let world = v.position.truncate() + left;
                assert_eq!(world.x, [40., 800.][i % 2]);
                assert_eq!(world.y, [1120., 1380., 1436.][i / 2]);
                assert_eq!(v.color[3], if i >= 4 { 0 } else { 255 });
                let expected = dst.point() + (v.uv * 1024. - sky.point()) / sky.size() * dst.size();
                assert!(expected.distance(world) < 0.001);
            }
            append(&mut m, sky, Rect::new(40., 1440., 600., 200.), WHITE, left);
            assert_eq!(m.vertices.len(), 6);
        }
    }
}
