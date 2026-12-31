//! 가만히 서 있어도 살아 있는 바람. 돌 위의 풀끝과 멀리 깔린 낮은 안개다. 규칙은 읽지
//! 않고, 겨누거나 피할 것에서 눈을 빼앗지 않게 아주 조금만 움직인다.
use super::{Cell, TILE};
use macroquad::prelude::*;

/// 끄려면 거짓으로 바꾼다. 풀도 안개도 그리지 않고 앞의 그림과 똑같아진다.
pub const LIVELY: bool = true;
/// 풀끝이 옆으로 움직이는 가장 먼 거리.
const SWAY: f32 = 1.7;
/// 안개의 가장 짙은 곳.
const MIST: f32 = 0.2;
/// 모서리 그림의 이끼가 놓인 자리에서만 자란다. 칸마다 왼쪽에서 잰 자리와 키.
const TUFTS: [&[(f32, f32)]; 4] = [
    &[(5., 7.), (9., 9.), (13., 6.), (31., 7.), (35., 5.)],
    &[(13., 6.), (17., 9.), (25., 7.), (29., 8.)],
    &[(4., 5.), (8., 8.), (28., 7.), (32., 9.)],
    &[(6., 7.), (10., 8.), (17., 6.)],
];

/// `x`에 부는 바람. -1에서 1까지. 큰 바람이 왼쪽에서 오른쪽으로 지나간다.
fn wind(x: f32, time: f32) -> f32 {
    (time * 0.021 - x * 0.011).sin() * 0.65 + (time * 0.049 - x * 0.031).sin() * 0.35
}
/// 풀을 모두 모아 한 번에 그린다.
#[derive(Default)]
pub struct Grass {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}
impl Grass {
    /// 윗면이 드러난 돌 칸 하나.
    pub fn add(&mut self, c: Cell, time: f32) {
        let top = vec2(c.0 as f32, c.1 as f32) * TILE;
        for (i, &(x, tall)) in TUFTS[c.0.rem_euclid(4) as usize].iter().enumerate() {
            // 칸마다 몇 포기는 비워 같은 무늬가 되풀이되지 않는다.
            let roll = (c.0 * 7 + c.1 * 13 + i as i32 * 5).rem_euclid(11);
            if roll > 6 || self.vertices.len() > 4_900 {
                continue;
            }
            let root = top + vec2(x, -1.);
            let tall = tall - roll as f32 * 0.4;
            let lean = (roll as f32 - 3.) * 0.7;
            let tip = root + vec2(lean + wind(root.x, time) * SWAY * tall / 9., -tall);
            let tint = if roll % 2 == 0 {
                color_u8!(92, 150, 104, 255)
            } else {
                color_u8!(54, 108, 92, 255)
            };
            let first = self.vertices.len() as u16;
            for p in [root - vec2(1.5, 0.), root + vec2(1.5, 0.), tip] {
                self.vertices.push(Vertex::new(p.x, p.y, 0., 0., 0., tint));
            }
            self.indices.extend([first, first + 1, first + 2]);
        }
    }
    pub fn draw(self) {
        if !self.indices.is_empty() {
            draw_mesh(&Mesh {
                vertices: self.vertices,
                indices: self.indices,
                texture: None,
            });
        }
    }
}

/// 먼 배경을 어둡게 덮는 `dusk` 한 장에 낮은 안개 두 겹을 함께 칠한다. 안개를 따로 덮어
/// 칠하지 않으므로 칠하는 넓이가 늘지 않는다. `down`은 지도에서 내려간 몫, `x`는 화면
/// 가운데의 자리다. 아래로 내려갈수록 짙다.
pub fn veil(size: Vec2, x: f32, down: f32, time: f32, dusk: Color) {
    let mut mesh = bank(None);
    weave(&mut mesh, size, x, down, time, dusk);
    // 화면의 세로 중심은 태블릿에서도 270이다.
    for v in &mut mesh.vertices {
        v.position.y += (540. - size.y) * 0.5;
    }
    draw_mesh(&mesh);
}
/// 어둠 위에 안개를 덮은 것과 같은 한 가지 색.
fn over(dusk: Color, thick: f32) -> Color {
    let (under, a) = (dusk.a * (1. - thick), dusk.a + thick * (1. - dusk.a));
    let blend = |d: f32, m: f32| (d * under + m * thick) / a;
    Color::new(
        blend(dusk.r, 0.62),
        blend(dusk.g, 0.78),
        blend(dusk.b, 0.84),
        a,
    )
}
/// 안개 한 겹을 이루는 가로줄. 위 끝에서 가운데를 지나 아래 끝까지의 자리(-1에서 1)와
/// 짙기다. 끝과 가운데가 모두 둥글어, 꺾인 자리가 밝은 줄로 보이지 않는다.
const BANK: [(f32, f32); 7] = [
    (-1., 0.),
    (-0.667, 0.25),
    (-0.333, 0.75),
    (0., 1.),
    (0.333, 0.75),
    (0.667, 0.25),
    (1., 0.),
];
const ROWS: usize = 2 + 2 * BANK.len();
const COLUMNS: u16 = 12;
pub fn bank(texture: Option<Texture2D>) -> Mesh {
    let vertices = Vec::with_capacity((COLUMNS as usize + 1) * ROWS);
    let mut indices = Vec::with_capacity(COLUMNS as usize * (ROWS - 1) * 6);
    let rows = ROWS as u16;
    for a in (0..COLUMNS).flat_map(|i| (0..rows - 1).map(move |j| i * rows + j)) {
        indices.extend([a, a + 1, a + rows, a + 1, a + rows + 1, a + rows]);
    }
    Mesh {
        vertices,
        indices,
        texture,
    }
}
pub fn weave(mesh: &mut Mesh, size: Vec2, x: f32, down: f32, time: f32, dusk: Color) {
    let vertices = &mut mesh.vertices;
    vertices.clear();
    for i in 0..=COLUMNS {
        let left = f32::from(i) / f32::from(COLUMNS) * size.x;
        let mut rows = [(0., 0.); ROWS];
        rows[ROWS - 1].0 = size.y;
        for layer in 0..2 {
            let n = layer as f32;
            let at = left + x * (0.05 + 0.03 * n) + time * (0.1 + 0.05 * n);
            let wave = (at * 0.006 + n * 2.1).sin() * 0.6 + (at * 0.0147 + n).sin() * 0.4;
            let mid = size.y * (0.6 + 0.24 * n - 0.1 * down + 0.015 * wave);
            let half = size.y * (0.085 + 0.015 * wave);
            let thick = MIST * (0.55 + 0.45 * down) * (0.55 + 0.45 * wave);
            for (j, (k, much)) in BANK.into_iter().enumerate() {
                let far = if k > 0. { half * 1.2 } else { half };
                rows[1 + layer * BANK.len() + j] = (mid + k * far, thick * much);
            }
        }
        for (y, thick) in rows {
            vertices.push(Vertex::new(left, y, 0., 0., 0., over(dusk, thick)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_grass_barely_moves_from_tick_to_tick() {
        for x in 0..200 {
            let x = x as f32 * 17.;
            for t in 0..400 {
                let (a, b) = (wind(x, t as f32), wind(x, t as f32 + 1.));
                assert!(a.abs() <= 1. && ((b - a) * SWAY).abs() < 0.06);
            }
        }
    }
    #[test]
    fn tufts_grow_only_inside_their_own_cell() {
        let mut g = Grass::default();
        for x in 0..40 {
            g.add(Cell(x, 5), 90.);
        }
        assert!(g.indices.len() % 3 == 0 && g.vertices.len() > 120);
        assert!(g.vertices.iter().all(|v| v.position.x > -4.
            && v.position.x < 40. * TILE
            && v.position.y < 5. * TILE
            && v.position.y > 5. * TILE - 12.));
    }
    #[test]
    fn the_mist_covers_the_screen_once() {
        let (size, dusk) = (vec2(960., 540.), color_u8!(8, 26, 48, 96));
        for t in 0..300 {
            let down = (t % 11) as f32 / 10.;
            let mut mesh = bank(None);
            weave(&mut mesh, size, t as f32 * 41., down, t as f32 * 37., dusk);
            let v = mesh.vertices;
            for column in v.chunks(ROWS) {
                // 줄이 서로 엇갈리면 같은 자리를 두 번 칠한다.
                assert!(column.windows(2).all(|w| w[0].position.y < w[1].position.y));
                assert!(column[0].position.y == 0. && column[ROWS - 1].position.y == size.y);
            }
        }
        assert!((over(dusk, 0.).a - dusk.a).abs() < 0.001);
        assert!((over(dusk, 0.).b - dusk.b).abs() < 0.001);
    }
}
