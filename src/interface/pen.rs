//! 어느 화면에서나 가장자리가 매끈한 선과 면. 실제 화소 하나만큼만 번진다.
use macroquad::prelude::*;

/// 한 번에 넘기는 꼭짓점. 엔진이 한 묶음에 받는 만큼보다 작게 끊는다.
const FULL: usize = 1500;
pub struct Pen {
    /// 화소 하나의 크기.
    pub hair: f32,
    texture: Option<Texture2D>,
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}
/// 화소 하나가 화면의 자로 얼마인가. 태블릿은 너비가, 폰은 높이가 정한다.
fn grain() -> f32 {
    (540. / screen_height()).max(960. / screen_width()) / screen_dpi_scale()
}
impl Pen {
    pub fn new() -> Self {
        Self::with(None)
    }
    pub fn with(texture: Option<Texture2D>) -> Self {
        Self {
            hair: grain(),
            texture,
            vertices: vec![],
            indices: vec![],
        }
    }
    pub fn flush(&mut self) {
        if !self.indices.is_empty() {
            draw_mesh(&Mesh {
                vertices: std::mem::take(&mut self.vertices),
                indices: std::mem::take(&mut self.indices),
                texture: self.texture.clone(),
            });
        }
    }
    /// 볼록한 면. `skin`은 자리마다의 그림 자리와 색.
    pub fn face(&mut self, p: &[Vec2], skin: impl Fn(Vec2) -> (Vec2, Color)) {
        if self.vertices.len() + p.len() > FULL {
            self.flush();
        }
        let n = self.vertices.len() as u16;
        for &q in p {
            let (uv, c) = skin(q);
            self.vertices.push(Vertex::new(q.x, q.y, 0., uv.x, uv.y, c));
        }
        for i in 1..p.len() as u16 - 1 {
            self.indices.extend([n, n + i, n + i + 1]);
        }
    }
    pub fn fill(&mut self, p: &[Vec2], c: Color) {
        self.face(p, |_| (Vec2::ZERO, c));
    }
    /// 이어진 선. 꺾인 곳은 뾰족하게 맞물리고, 양옆은 화소 하나만큼 번져 계단이 없다.
    pub fn stroke(&mut self, p: &[Vec2], closed: bool, wide: f32, c: Color) {
        let n = p.len();
        if n < 2 {
            return;
        }
        let half = (wide * 0.5).max(self.hair * 0.5);
        let rows = [
            (-half - self.hair * 0.5, 0.),
            (-half + self.hair * 0.5, 1.),
            (half - self.hair * 0.5, 1.),
            (half + self.hair * 0.5, 0.),
        ];
        let normal = |i: usize| {
            let at = |j: isize| {
                let j = if closed {
                    j.rem_euclid(n as isize)
                } else {
                    j.clamp(0, n as isize - 1)
                };
                p[j as usize]
            };
            let i = i as isize;
            let (a, b) = (
                (at(i) - at(i - 1)).normalize_or_zero(),
                (at(i + 1) - at(i)).normalize_or_zero(),
            );
            let (a, b) = match (a == Vec2::ZERO, b == Vec2::ZERO) {
                (true, _) => (b, b),
                (_, true) => (a, a),
                _ => (a, b),
            };
            let m = (a.perp() + b.perp()).normalize_or_zero();
            m / m.dot(b.perp()).max(0.45)
        };
        let many = if closed { n + 1 } else { n };
        for i in 0..many - 1 {
            if self.vertices.len() + 8 > FULL {
                self.flush();
            }
            let base = self.vertices.len() as u16;
            for j in [i, (i + 1) % n] {
                let side = normal(j);
                for (off, a) in rows {
                    let q = p[j] + side * off;
                    let c = Color { a: c.a * a, ..c };
                    self.vertices.push(Vertex::new(q.x, q.y, 0., 0., 0., c));
                }
            }
            for r in 0..3 {
                let (a, b) = (base + r, base + r + 4);
                self.indices.extend([a, a + 1, b + 1, a, b + 1, b]);
            }
        }
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, wide: f32, c: Color) {
        self.stroke(&[a, b], false, wide, c);
    }
    /// 가장자리까지 매끈한 볼록한 도형.
    pub fn shape(&mut self, p: &[Vec2], c: Color) {
        self.fill(p, c);
        self.stroke(p, true, self.hair, c);
    }
    pub fn ring(&mut self, mid: Vec2, r: f32, wide: f32, c: Color) {
        let mut p = bow(mid, Vec2::splat(r), 0., std::f32::consts::TAU);
        p.pop();
        self.stroke(&p, true, wide, c);
    }
}
impl Drop for Pen {
    fn drop(&mut self) {
        self.flush();
    }
}
/// 타원의 한 토막.
pub fn bow(mid: Vec2, r: Vec2, from: f32, to: f32) -> Vec<Vec2> {
    (0..=28)
        .map(|i| {
            let a = from + (to - from) * i as f32 / 28.;
            mid + vec2(a.cos(), a.sin()) * r
        })
        .collect()
}
