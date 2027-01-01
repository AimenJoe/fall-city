//! 튀는 조각, 불꽃, 먼지, 고리. 그림일 뿐이라 규칙은 이것을 모른다.
use super::{fade, mix, INK};
use crate::hook::map::{Cell, Map, Tile, TILE};
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// 한꺼번에 떠 있는 조각의 끝.
const MOST: usize = 420;
/// 멈춘 조각이 바닥에 머무는 틱과, 작아지며 사라지는 틱.
const STAY: f32 = 26.;
const SHRINK: f32 = 14.;
/// 한 칸에 누워 있을 수 있는 조각의 수. 넘치면 눕자마자 사라져, 바닥이 발판처럼 메워지지 않는다.
/// 한꺼번에 `MANY`개 넘게 누웠으면 두 칸에 하나만 남긴다.
const CROWD: usize = 3;
const MANY: usize = 20;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Look {
    Chunk,
    Spark,
    Dust,
    Ring,
}
#[derive(Clone, Copy)]
pub(super) struct Bit {
    was: Vec2,
    at: Vec2,
    v: Vec2,
    age: f32,
    life: f32,
    size: f32,
    color: Color,
    look: Look,
    turn: f32,
    /// 바닥에 누웠다.
    lies: bool,
    /// 한 번이라도 누웠다.
    lain: bool,
    /// 먼지가 깔린 바닥의 높이. 그 아래로는 그리지 않는다.
    floor: f32,
}
impl Bit {
    pub fn new(at: Vec2, v: Vec2, life: f32, size: f32, color: Color, look: Look) -> Self {
        Self {
            was: at,
            at,
            v,
            age: 0.,
            life,
            size,
            color,
            look,
            turn: 0.,
            lies: false,
            lain: false,
            floor: f32::MAX,
        }
    }
    /// 단단한 조각은 벽과 바닥에서 튀고, 구르다 눕는다.
    fn fall(&mut self, map: &Map) {
        let solid = |p: Vec2| map.get(Cell::at(p)).blocks();
        let r = self.size * 0.4;
        // 벽 속에서 태어난 조각은 빠져나올 때까지 그냥 떨어진다.
        let free = !solid(self.at);
        self.v *= 0.985;
        self.v.y += 0.42;
        let next = vec2(self.at.x + self.v.x, self.at.y);
        if free && solid(next + vec2(self.v.x.signum() * r, 0.)) {
            self.v.x *= -0.4;
        } else {
            self.at = next;
        }
        let low = self.at.y + self.v.y;
        let cell = Cell::at(vec2(self.at.x, low + r));
        let top = cell.1 as f32 * TILE;
        let tile = map.get(cell);
        let floor = tile.blocks() || tile == Tile::Plank;
        self.lies = false;
        if free && self.v.y > 0. && floor && self.at.y + r <= top + 1. {
            self.at.y = top - r;
            if self.v.y < 1.6 {
                self.lies = true;
                self.v = vec2(self.v.x * 0.7, 0.);
            } else {
                self.v = vec2(self.v.x * 0.62, self.v.y * -0.36);
            }
        } else if free && self.v.y < 0. && solid(vec2(self.at.x, low - r)) {
            self.v.y *= -0.3;
        } else {
            self.at.y = low;
        }
        self.turn += self.v.x * if self.lies { 0. } else { 0.06 };
    }
}

/// 뿜는 조각의 빠르기, 크기, 색, 모양, 남는 틱.
pub(super) struct Kind {
    pub speed: f32,
    pub size: f32,
    pub color: Color,
    pub look: Look,
    pub life: f32,
}
#[derive(Default)]
pub(super) struct Bits {
    list: Vec<Bit>,
    seed: u32,
}
impl Bits {
    pub fn clear(&mut self) {
        self.list.clear();
    }
    pub fn rnd(&mut self, a: f32, b: f32) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        a + (b - a) * (self.seed >> 8) as f32 / 16_777_216.
    }
    pub fn add(&mut self, b: Bit) {
        if self.list.len() > MOST {
            self.list.remove(0);
        }
        self.list.push(b);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn spray(
        &mut self,
        at: Vec2,
        n: usize,
        speed: f32,
        size: f32,
        color: Color,
        look: Look,
        life: f32,
    ) {
        for _ in 0..n {
            let d = Vec2::from_angle(self.rnd(0., TAU)) * self.rnd(0.25, 1.) * speed;
            let up = if look == Look::Chunk {
                speed * -0.35
            } else {
                0.
            };
            let (at, v) = (at + d * 0.8, d + vec2(0., up));
            let (life, size) = (life * self.rnd(0.7, 1.2), size * self.rnd(0.6, 1.25));
            let turn = self.rnd(0., TAU);
            self.add(Bit {
                turn,
                ..Bit::new(at, v, life, size, color, look)
            });
        }
    }
    /// `dir` 쪽으로 `wide`만큼 벌어지며 뿜는다.
    pub fn jet(&mut self, at: Vec2, dir: Vec2, wide: f32, n: usize, kind: &Kind) {
        for _ in 0..n {
            let turn = self.rnd(-1., 1.);
            let d = Vec2::from_angle(turn * wide).rotate(dir.normalize_or(Vec2::X));
            // 가운데로 갈수록 빠르다.
            let v = d * kind.speed * self.rnd(0.35, 1.) * (1. - 0.45 * turn.abs());
            let (life, size) = (
                kind.life * self.rnd(0.7, 1.2),
                kind.size * self.rnd(0.6, 1.25),
            );
            let turn = self.rnd(0., TAU);
            self.add(Bit {
                turn,
                ..Bit::new(at + v * 0.8, v, life, size, kind.color, kind.look)
            });
        }
    }
    /// 바닥 `at`에서 양옆으로 깔리는 먼지. `lean`이 있으면 그쪽으로 더 많이 간다.
    pub fn puff(&mut self, at: Vec2, lean: f32, n: usize, speed: f32, size: f32, color: Color) {
        for i in 0..n {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let v = vec2(
                side * speed * self.rnd(0.4, 1.) + lean * speed * 0.5,
                -self.rnd(0.05, 0.35) * speed,
            );
            let (life, size) = (self.rnd(15., 26.), size * self.rnd(0.7, 1.2));
            let from = at + vec2(side * self.rnd(3., 12.), -size * 0.3);
            self.add(Bit {
                floor: at.y,
                ..Bit::new(from, v, life, size, color, Look::Dust)
            });
        }
    }
    pub fn tick(&mut self, map: &Map) {
        let mut lying: Vec<Cell> = self
            .list
            .iter()
            .filter(|b| b.lies && b.life - b.age > SHRINK)
            .map(|b| Cell::at(b.at))
            .collect();
        for i in 0..self.list.len() {
            let stay = STAY * self.rnd(0.6, 1.7);
            let b = &mut self.list[i];
            b.was = b.at;
            b.age += 1.;
            if b.look == Look::Chunk {
                let lay = b.lies;
                b.fall(map);
                if b.lies && !lay && !b.lain {
                    b.lain = true;
                    let cell = Cell::at(b.at);
                    let full = if lying.len() < MANY {
                        lying.iter().filter(|c| **c == cell).count() >= CROWD
                    } else {
                        lying
                            .iter()
                            .any(|c| c.1 == cell.1 && (c.0 - cell.0).abs() < 2)
                    };
                    if !full {
                        lying.push(cell);
                        b.life = b.age + stay;
                    } else {
                        b.life = b.life.min(b.age + SHRINK * 0.5);
                    }
                }
                continue;
            }
            // 먼지는 벽과 바닥에서 멈춰 서고, 불꽃은 튕겨 나온다.
            let wall = |p: Vec2| map.get(Cell::at(p)).blocks();
            if b.look != Look::Ring && !wall(b.at) && wall(b.at + b.v) {
                b.v = if b.look == Look::Dust {
                    vec2(0., -0.3)
                } else if wall(b.at + vec2(b.v.x, 0.)) {
                    b.v * vec2(-0.5, 0.8)
                } else {
                    b.v * vec2(0.9, -0.5)
                };
            }
            b.at += b.v;
            b.v *= 0.88;
        }
        self.list.retain(|b| b.age < b.life);
    }
    pub fn draw(&self, map: &Map, alpha: f32) {
        for b in &self.list {
            let age = b.age + alpha - 1.;
            let k = (1. - age / b.life).clamp(0., 1.);
            let at = mix(b.was, b.at, alpha);
            match b.look {
                Look::Chunk => {
                    let r = b.size * 0.5 * ((b.life - age) / SHRINK).clamp(0., 1.);
                    if b.size >= 14. {
                        rock(at, r, b.turn, b.color);
                    } else {
                        draw_poly(at.x, at.y, 4, r + 1.6, b.turn.to_degrees(), INK);
                        draw_poly(at.x, at.y, 4, r, b.turn.to_degrees(), b.color);
                    }
                }
                Look::Spark => {
                    let d = b.v.normalize_or_zero() * b.size * k;
                    let wide = 1.4 + 2.4 * k;
                    draw_line(at.x, at.y, at.x - d.x, at.y - d.y, wide, fade(b.color, k));
                }
                Look::Dust => {
                    let r = b.size * (1.55 - 0.75 * k);
                    // 떠 있던 먼지도 바닥에 닿으면 그 위에서 납작해진다.
                    let own = Cell::at(at);
                    let floor = (own.1 + 1..=Cell::at(at + vec2(0., r)).1)
                        .find(|y| map.get(Cell(own.0, *y)).blocks())
                        .map_or(b.floor, |y| b.floor.min(y as f32 * TILE));
                    cloud(at, r, floor, fade(b.color, 0.55 * k));
                }
                Look::Ring => {
                    let r = b.size * (1. - k * k);
                    let wide = 1. + 5. * k;
                    let point = |i: usize| at + Vec2::from_angle(i as f32 * TAU / 44.) * r;
                    // 돌에 막힌 쪽으로는 퍼지지 않는다. 바닥에서 난 고리는 바로 위에서 내다본다.
                    let eye = if map.get(Cell::at(at)).blocks() {
                        at - vec2(0., 10.)
                    } else {
                        at
                    };
                    let free = map.get(Cell::at(eye)).blocks();
                    let clear = |p: Vec2| {
                        let steps = (r / 24.).ceil().max(1.);
                        (1..=steps as usize)
                            .all(|n| !map.get(Cell::at(mix(eye, p, n as f32 / steps))).blocks())
                    };
                    for i in 0..44 {
                        let (p, q) = (point(i), point(i + 1));
                        if free || clear((p + q) * 0.5) {
                            draw_line(p.x, p.y, q.x, q.y, wide, fade(b.color, k));
                        }
                    }
                }
            }
        }
    }
}

/// 큰 돌 조각. 모가 고르지 않고, 위를 보는 면이 밝고 아래를 보는 면이 어둡다.
fn rock(at: Vec2, r: f32, turn: f32, color: Color) {
    const EDGE: [(f32, f32); 5] = [(0., 1.), (1.4, 0.78), (2.4, 1.), (3.7, 0.82), (5., 0.96)];
    let point = |i: usize, more: f32| {
        let (a, k) = EDGE[i % EDGE.len()];
        Vec2::from_angle(turn + a) * (r * k + more)
    };
    for i in 0..EDGE.len() {
        draw_triangle(at, at + point(i, 1.8), at + point(i + 1, 1.8), INK);
    }
    for i in 0..EDGE.len() {
        let (p, q) = (point(i, 0.), point(i + 1, 0.));
        let k = 0.82 - 0.2 * (p + q).normalize_or_zero().y;
        let face = Color::new(color.r * k, color.g * k, color.b * k, color.a);
        draw_triangle(at, at + p, at + q, face);
    }
}
/// 가장자리가 풀어지는 먼지 한 덩이. 겹쳐도 테두리가 보이지 않고, 바닥에서는 납작하다.
pub(crate) fn cloud(at: Vec2, r: f32, floor: f32, color: Color) {
    const N: u16 = 14;
    let faint = fade(color, 0.);
    let dot = |p: Vec2, c: Color| Vertex::new(p.x, p.y.min(floor), 0., 0., 0., c);
    let mut vertices = vec![dot(at, color)];
    let mut indices = vec![];
    for i in 0..N {
        let d = Vec2::from_angle(f32::from(i) * TAU / f32::from(N)) * r;
        vertices.push(dot(at + d * 0.55, fade(color, 0.8)));
        vertices.push(dot(at + d, faint));
        let (a, b) = (1 + i * 2, 1 + (i + 1) % N * 2);
        indices.extend([0, a, b, a, a + 1, b, b, a + 1, b + 1]);
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::Stage;

    #[test]
    fn chunks_stay_on_the_floor_and_then_go() {
        let s = Stage::with("########\n#......#\n#..P...#\n#......#\n########\n########");
        let mut bits = Bits::default();
        bits.spray(vec2(160., 90.), 60, 9., 12., WHITE, Look::Chunk, 46.);
        let mut lain = 0;
        for t in 0..100 {
            bits.tick(&s.map);
            for b in &bits.list {
                assert!(!s.map.get(Cell::at(b.at)).blocks(), "{t} {:?}", b.at);
            }
            lain = lain.max(bits.list.iter().filter(|b| b.lies).count());
        }
        assert!(lain > 20, "{lain}");
        assert!(bits.list.is_empty());
    }
    #[test]
    fn a_heap_of_chunks_does_not_pave_the_floor() {
        let s = Stage::with("########\n#......#\n#..P...#\n#......#\n########\n########");
        let mut bits = Bits::default();
        bits.spray(vec2(160., 90.), 400, 9., 12., WHITE, Look::Chunk, 46.);
        for _ in 0..55 {
            bits.tick(&s.map);
        }
        // 바닥 여섯 칸에 넉넉히 떨어져 눕는다.
        let left = bits.list.iter().filter(|b| b.lies).count();
        assert!((1..=36).contains(&left), "{left}");
    }
}
