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
            b.at += b.v;
            b.v *= 0.88;
        }
        self.list.retain(|b| b.age < b.life);
    }
    pub fn draw(&self, alpha: f32) {
        for b in &self.list {
            let age = b.age + alpha - 1.;
            let k = (1. - age / b.life).clamp(0., 1.);
            let at = mix(b.was, b.at, alpha);
            match b.look {
                Look::Chunk => {
                    let r = b.size * 0.5 * ((b.life - age) / SHRINK).clamp(0., 1.);
                    draw_poly(at.x, at.y, 4, r + 1.6, b.turn.to_degrees(), INK);
                    draw_poly(at.x, at.y, 4, r, b.turn.to_degrees(), b.color);
                }
                Look::Spark => {
                    let d = b.v.normalize_or_zero() * b.size * k;
                    let wide = 1.4 + 2.4 * k;
                    draw_line(at.x, at.y, at.x - d.x, at.y - d.y, wide, fade(b.color, k));
                }
                Look::Dust => {
                    let r = b.size * (1.2 - 0.6 * k);
                    draw_circle(at.x, at.y, r, fade(b.color, 0.42 * k));
                }
                Look::Ring => {
                    let r = b.size * (1. - k * k);
                    draw_circle_lines(at.x, at.y, r, 1. + 5. * k, fade(b.color, k));
                }
            }
        }
    }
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
