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
        Arena | Lab | Drill | City => return None,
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

use crate::hook::air;
use std::cell::{Cell, RefCell};

// 안개 색과 밀도는 정점에서 보간한다. 화면 복사와 추가 텍스처가 필요 없다.
const VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying highp vec2 uv;
varying lowp vec4 fog;
uniform mat4 Model;
uniform mat4 Projection;
void main(){
 gl_Position=Projection*Model*vec4(position,1.);
 uv=texcoord;
 fog=color0/255.;
}"#;
const FRAG: &str = r#"#version 100
varying highp vec2 uv;
varying lowp vec4 fog;
uniform sampler2D Texture;
void main(){
 gl_FragColor=vec4(mix(texture2D(Texture,uv).rgb,fog.rgb,fog.a),1.);
}"#;

/// 방을 옮긴 뒤 앞 방의 빛이 남아 있는 틱. 낮에서 비 오는 밤으로 한 장에 떨어지지 않는다.
const LINGER: f32 = 9.;
/// 지금 방과 앞 방, 그리고 옮긴 때.
#[derive(Clone, Copy, Default)]
struct Turn {
    room: Option<Room>,
    /// 앞 방과, 떠날 때 카메라가 가 있던 자리.
    left: Option<(Room, f32)>,
    since: f32,
    seen: f32,
    travel: f32,
}
impl Turn {
    fn step(&mut self, room: Room, travel: f32, time: f32) {
        // 새로 시작하거나 배경 없는 방에서 오면 이어 붙이지 않는다.
        if time < self.seen || self.room.is_none() {
            self.left = None;
        } else if self.room != Some(room) {
            self.left = self.room.map(|r| (r, self.travel));
            self.since = time;
        }
        (self.room, self.seen, self.travel) = (Some(room), time, travel);
    }
    /// 앞 방과 그 그림이 덮을 만큼. 다 지났으면 없다.
    fn over(&self) -> Option<(Room, f32, f32)> {
        let k = 1. - (self.seen - self.since) / LINGER;
        let (room, travel) = self.left.filter(|_| k > 0.)?;
        Some((room, travel, k * k * (3. - 2. * k)))
    }
}

pub struct Scene {
    pub(crate) sheet: Texture2D,
    material: Option<Material>,
    grid: RefCell<Mesh>,
    turn: Cell<Turn>,
}
impl Scene {
    pub fn new() -> Self {
        let sheet = Texture2D::from_file_with_format(
            include_bytes!("../assets/district.png"),
            Some(ImageFormat::Png),
        );
        let material = if cfg!(target_vendor = "apple") || !air::LIVELY {
            None
        } else {
            load_material(
                ShaderSource::Glsl {
                    vertex: VERT,
                    fragment: FRAG,
                },
                MaterialParams::default(),
            )
            .inspect_err(|e| {
                warn!("district fallback: {:?}", e);
            })
            .ok()
        };
        Self {
            grid: RefCell::new(air::bank(Some(sheet.clone()))),
            sheet,
            material,
            turn: Cell::default(),
        }
    }
}

fn set_uv(mesh: &mut Mesh, view: Vec2, src: Rect) {
    let factor = src.size() / view;
    for v in &mut mesh.vertices {
        v.uv = (src.point() + v.position.truncate() * factor) / vec2(1024., 1536.);
        v.position.y += (540. - view.y) * 0.5;
    }
}

pub fn draw(scene: &Scene, room: Room, view: Vec2, travel: f32, time: f32) -> bool {
    let mut turn = scene.turn.get();
    let Some((light, dusk)) = light(room) else {
        scene.turn.set(Turn::default());
        return false;
    };
    turn.step(room, travel, time);
    scene.turn.set(turn);
    let top = (540. - view.y) * 0.5;
    let src = plate(light, view, travel);
    let mist_x = view.x * 0.5 + travel * 170.;
    let mut grid = scene.grid.borrow_mut();
    if let Some(material) = &scene.material {
        air::weave(&mut grid, view, mist_x, 0.5, time, dusk);
        set_uv(&mut grid, view, src);
        gl_use_material(material);
        draw_mesh(&grid);
        gl_use_default_material();
    } else {
        // 구형 기기와 별도 그래픽 백엔드는 같은 그림을 두 번에 합성한다.
        draw_texture_ex(
            &scene.sheet,
            0.,
            top,
            WHITE,
            DrawTextureParams {
                source: Some(src),
                dest_size: Some(view),
                ..Default::default()
            },
        );
        if air::LIVELY {
            air::weave(&mut grid, view, mist_x, 0.5, time, dusk);
            for v in &mut grid.vertices {
                v.position.y += top;
            }
            let sheet = grid.texture.take();
            draw_mesh(&grid);
            grid.texture = sheet;
        } else {
            draw_rectangle(0., top, view.x, view.y, dusk);
        }
    }
    if let Some((old, travel, k)) = turn.over() {
        linger(scene, old, view, travel, k);
    }
    weather(light, view, time, travel);
    trim(light, view, time, travel);
    true
}

/// 앞 방의 그림과 빛을 `k`만큼 덮는다.
fn linger(scene: &Scene, room: Room, view: Vec2, travel: f32, k: f32) {
    let Some((light, dusk)) = light(room) else {
        return;
    };
    let top = (540. - view.y) * 0.5;
    // 그림 위에 빛을 얹은 색이 통째로 k만큼 비치도록 두 겹의 짙기를 나눈다.
    let shade = k * dusk.a;
    let picture = (k - shade) / (1. - shade);
    draw_texture_ex(
        &scene.sheet,
        0.,
        top,
        Color::new(1., 1., 1., picture),
        DrawTextureParams {
            source: Some(plate(light, view, travel)),
            dest_size: Some(view),
            ..Default::default()
        },
    );
    let tint = Color::new(dusk.r, dusk.g, dusk.b, shade);
    draw_rectangle(0., top, view.x, view.y, tint);
}

// 가까운 처마 장식은 먼 도시보다 빨리 이동한다. 상단 고정점에서만 흔든다.
// 체력과 지도 버튼 사이에만 매달아 단추로 읽히지 않게 한다.
fn trim(light: Light, view: Vec2, time: f32, travel: f32) {
    let s = (view.y / 540.).min(view.x / 960.);
    let top = (540. - view.y) * 0.5;
    for (i, x) in [0.33, 0.655, 0.69].into_iter().enumerate() {
        let n = i as f32;
        let root = vec2(view.x * x - travel * 39. * s, top - 2.);
        let wave = (time * 0.037 + n).sin();
        let dir = vec2(0.07 * wave, 1.) * s;
        let tip = root + dir * [81., 64., 45.][i];
        let ink = color_u8!(38, 25, 32, 245);
        let gold = color_u8!(239, 165, 67, 255);
        draw_line(root.x, root.y, tip.x, tip.y, 2.4 * s, ink);
        let width = dir.perp() * 6.;
        match light {
            Light::Sun => {
                let end = tip + vec2(14. + wave * 12., 32. + wave * 3.) * s;
                draw_triangle(tip - width, tip + width, end, color_u8!(159, 45, 24, 255));
                draw_triangle(tip - width, tip, end, color_u8!(221, 84, 32, 255));
            }
            Light::Rain | Light::Bell => {
                let end = tip + dir * 23.;
                let col = if light == Light::Rain {
                    color_u8!(255, 180, 61, 255)
                } else {
                    gold
                };
                for sign in [-1., 1.] {
                    let edge = tip + dir * 10. + width * sign;
                    draw_triangle(tip, edge, end, ink);
                    draw_triangle(
                        tip + dir * 3.,
                        edge - width * sign * 0.28,
                        end - dir * 4.,
                        col,
                    );
                }
                draw_line(tip.x, tip.y + 6. * s, tip.x, tip.y + 13. * s, 2. * s, WHITE);
            }
        }
        draw_line(
            (tip - width).x,
            (tip - width).y,
            (tip + width).x,
            (tip + width).y,
            2. * s,
            gold,
        );
    }
}

fn weather(light: Light, view: Vec2, time: f32, travel: f32) {
    let top = (540. - view.y) * 0.5;
    // 비와 낙엽은 게임을 멈추면 함께 멎는다.
    for i in 0..if light == Light::Rain { 106 } else { 32 } {
        let n = i as f32;
        let seed = n * 137.51;
        let drift = if light == Light::Rain {
            0.
        } else {
            (time * 0.035 + seed).sin()
        };
        let shift = travel * (25. + n % 18.);
        match light {
            Light::Sun => {
                let x = (n * 227. - shift + time * (0.48 + 0.03 * (i % 5) as f32) + drift * 21.)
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
                let x = (n * 311. - shift - y * 0.12).rem_euclid(view.x);
                draw_line(x, y, x - 1.6, y + 13., 1., color_u8!(183, 217, 255, 62));
            }
            Light::Bell => {
                let x = (n * 317. - shift + drift * 13.).rem_euclid(view.x);
                let y = (seed - time * 0.27).rem_euclid(view.y) + top;
                let r = 1.5 + drift;
                let c = Color::new(1., 0.84, 0.45, 0.52 + drift * 0.32);
                let left = vec2(x - r, y);
                let right = vec2(x + r, y);
                draw_triangle(left, right, vec2(x, y - r), c);
                draw_triangle(right, left, vec2(x, y + r), c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_last_light_fades_in_nine_ticks_and_never_follows_a_new_run() {
        let mut t = Turn::default();
        t.step(Room::A, 0.9, 500.);
        assert!(t.over().is_none());
        t.step(Room::B, -0.9, 501.);
        let (room, travel, first) = t.over().unwrap();
        assert!(room == Room::A && travel == 0.9 && first == 1.);
        let mut last = first;
        for i in 1..9 {
            t.step(Room::B, -0.9, 501. + i as f32);
            let k = t.over().unwrap().2;
            assert!(k < last && last - k < 0.17);
            last = k;
        }
        t.step(Room::B, -0.9, 510.);
        assert!(t.over().is_none());
        // 처음부터 다시 하면 앞 판의 방이 비치지 않는다.
        t.step(Room::A, 0., 0.);
        assert!(t.over().is_none());
    }
    #[test]
    fn fog_moves_without_bending_the_city_or_reallocating() {
        let mut grid = air::bank(None);
        let storage = (grid.vertices.as_ptr(), grid.indices.as_ptr());
        for view in [vec2(844., 390.), vec2(1024., 768.), vec2(568., 320.)] {
            let (kind, dusk) = light(Room::B).unwrap();
            let src = plate(kind, view, 0.6);
            for tick in [0., 133., 900.] {
                air::weave(&mut grid, view, view.x * 0.5, 0.5, tick, dusk);
                set_uv(&mut grid, view, src);
                assert_eq!(storage, (grid.vertices.as_ptr(), grid.indices.as_ptr()));
                assert_eq!(grid.vertices.len(), 208);
                for v in &grid.vertices {
                    let p = (v.position.truncate() - vec2(0., (540. - view.y) * 0.5)) / view;
                    assert!(
                        (v.uv * vec2(1024., 1536.) - src.point() - src.size() * p).length() < 0.001
                    );
                }
                let area: f32 = grid
                    .indices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|tri| {
                        let pos = |i: usize| grid.vertices[tri[i] as usize].position.truncate();
                        (pos(1) - pos(0)).perp_dot(pos(2) - pos(0)).abs() * 0.5
                    })
                    .sum();
                assert!((area / (view.x * view.y) - 1.).abs() < 0.00001);
            }
        }
    }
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
