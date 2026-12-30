//! 갈고리 구간의 지형. 한 칸 40, 글자 한 자가 한 칸이다(level.txt).
use macroquad::math::{vec2, Vec2};
pub const TILE: f32 = 40.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Air,
    /// 부서지지 않는 돌.
    Stone,
    /// 검과 던진 적으로 파이는 벽돌.
    Brick,
    /// 금 간 기둥. 걸고 당기면 뜯어진다.
    Crack,
    /// 금 간 기둥에 매달린 덩어리.
    Slab,
    /// 아래에서 위로 지나는 널빤지.
    Plank,
}
impl Tile {
    pub fn solid(self) -> bool {
        !matches!(self, Tile::Air | Tile::Plank)
    }
    /// 금 간 기둥은 몸을 막지 않는다. 지나다 걸리면 흐름이 끊긴다.
    pub fn blocks(self) -> bool {
        self.solid() && self != Tile::Crack
    }
    pub fn hookable(self) -> bool {
        self != Tile::Air
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell(pub i32, pub i32);
impl Cell {
    pub fn at(p: Vec2) -> Self {
        Self((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32)
    }
    pub fn mid(self) -> Vec2 {
        vec2(self.0 as f32 + 0.5, self.1 as f32 + 0.5) * TILE
    }
}
#[derive(Clone)]
pub struct Map {
    pub w: i32,
    pub h: i32,
    cells: Vec<Tile>,
    pub start: Vec2,
    /// 발이 닿는 자리.
    pub crabs: Vec<Vec2>,
    pub guards: Vec<Vec2>,
    /// 나는 적이 머무는 자리.
    pub flyers: Vec<Vec2>,
    pub bells: Vec<Vec2>,
    /// 바람이 불어 올리는 칸의 왼쪽과 오른쪽 x, 위 y.
    pub wind: Option<(f32, f32, f32)>,
}
impl Map {
    pub fn load(text: &str) -> Self {
        let rows: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
        let (w, h) = (rows[0].len() as i32, rows.len() as i32);
        let mut m = Self {
            w,
            h,
            cells: vec![],
            start: Vec2::ZERO,
            crabs: vec![],
            guards: vec![],
            flyers: vec![],
            bells: vec![],
            wind: None,
        };
        for (y, row) in rows.iter().enumerate() {
            assert_eq!(row.len() as i32, w, "{y}번째 줄의 길이가 다르다");
            for (x, c) in row.chars().enumerate() {
                let foot = vec2(x as f32 + 0.5, y as f32 + 1.) * TILE;
                let mut tile = Tile::Air;
                match c {
                    '#' => tile = Tile::Stone,
                    'b' => tile = Tile::Brick,
                    'x' => tile = Tile::Crack,
                    'S' => tile = Tile::Slab,
                    '=' => tile = Tile::Plank,
                    'P' => m.start = foot,
                    'c' => m.crabs.push(foot),
                    'G' => m.guards.push(foot),
                    'f' => m.flyers.push(foot),
                    'B' => m.bells.push(foot - vec2(0., TILE * 0.5)),
                    'w' => {
                        let (l, r, t) = m.wind.unwrap_or((foot.x, foot.x, y as f32 * TILE));
                        m.wind = Some((l.min(foot.x - 20.), r.max(foot.x + 20.), t));
                    }
                    '.' => {}
                    _ => panic!("모르는 글자 {c}"),
                }
                m.cells.push(tile);
            }
        }
        m
    }
    pub fn size(&self) -> Vec2 {
        vec2(self.w as f32, self.h as f32) * TILE
    }
    /// 바깥은 바닥과 하늘이 뚫려 있고 옆은 돌이다. 양 끝 벽만 하늘로 끝없이 이어진다.
    pub fn get(&self, c: Cell) -> Tile {
        if c.1 >= self.h {
            return Tile::Air;
        }
        if c.0 < 0 || c.0 >= self.w {
            return Tile::Stone;
        }
        if c.1 < 0 {
            return if c.0 == 0 || c.0 == self.w - 1 {
                Tile::Stone
            } else {
                Tile::Air
            };
        }
        self.cells[(c.1 * self.w + c.0) as usize]
    }
    pub fn set(&mut self, c: Cell, t: Tile) {
        if c.0 >= 0 && c.1 >= 0 && c.0 < self.w && c.1 < self.h {
            self.cells[(c.1 * self.w + c.0) as usize] = t;
        }
    }
    /// 네모(왼쪽 위, 크기)가 덮는 칸.
    pub fn cover(at: Vec2, size: Vec2) -> impl Iterator<Item = Cell> {
        let a = Cell::at(at);
        let b = Cell::at(at + size - Vec2::splat(0.01));
        (a.1..=b.1).flat_map(move |y| (a.0..=b.0).map(move |x| Cell(x, y)))
    }
    pub fn free(&self, at: Vec2, size: Vec2) -> bool {
        Self::cover(at, size).all(|c| !self.get(c).blocks())
    }
    /// 이어진 같은 칸을 모두 모은다.
    pub fn group(&self, from: Cell) -> Vec<Cell> {
        let kind = self.get(from);
        let mut all = vec![from];
        let mut i = 0;
        while i < all.len() {
            let c = all[i];
            for n in [
                Cell(c.0 - 1, c.1),
                Cell(c.0 + 1, c.1),
                Cell(c.0, c.1 - 1),
                Cell(c.0, c.1 + 1),
            ] {
                if self.get(n) == kind && n.1 < self.h && !all.contains(&n) {
                    all.push(n);
                }
            }
            i += 1;
        }
        all
    }
    /// 곧은 줄이 처음 닿는 칸과 그 자리.
    pub fn ray(&self, from: Vec2, dir: Vec2, range: f32) -> Option<(Vec2, Cell)> {
        let mut c = Cell::at(from);
        let step = |d: f32| if d > 0. { 1 } else { -1 };
        let first = |p: f32, i: i32, d: f32| {
            if d == 0. {
                f32::INFINITY
            } else {
                ((i + (d > 0.) as i32) as f32 * TILE - p) / d
            }
        };
        let mut tx = first(from.x, c.0, dir.x);
        let mut ty = first(from.y, c.1, dir.y);
        loop {
            let t;
            if tx < ty {
                t = tx;
                c.0 += step(dir.x);
                tx += TILE / dir.x.abs();
            } else {
                t = ty;
                c.1 += step(dir.y);
                ty += TILE / dir.y.abs();
            }
            if t > range || c.1 >= self.h {
                return None;
            }
            let hit = self.get(c).hookable();
            if c.1 < 0 {
                // 하늘의 벽에 걸리면 끝없이 올라간다. 내려다보고 쏠 때만 하늘을 지나 아래에 닿는다.
                if hit || dir.y <= 0. {
                    return None;
                }
                continue;
            }
            if hit {
                return Some((from + dir * t, c));
            }
        }
    }
    /// 돌과 벽돌이 가리지 않는가.
    pub fn sees(&self, a: Vec2, b: Vec2) -> bool {
        let d = b - a;
        let n = (d.length() / 14.).ceil().max(1.) as i32;
        (1..n).all(|i| !self.get(Cell::at(a + d * i as f32 / n as f32)).solid())
    }
    /// 축마다 따로 움직인다. 한 번에 한 칸을 넘지 않게 나눈다. 막힌 축과 땅에 섰는지를 돌려준다.
    pub fn slide(&self, at: &mut Vec2, size: Vec2, v: Vec2, planks: bool) -> (bool, bool, bool) {
        let n = (v.abs().max_element() / 16.).ceil().max(1.);
        let s = v / n;
        let (mut hx, mut hy, mut ground) = (false, false, false);
        for _ in 0..n as i32 {
            if !hx && s.x != 0. {
                let next = vec2(at.x + s.x, at.y);
                if self.free(next, size) {
                    at.x = next.x;
                } else {
                    hx = true;
                    at.x = if s.x > 0. {
                        ((next.x + size.x) / TILE).floor() * TILE - size.x
                    } else {
                        (next.x / TILE).floor() * TILE + TILE
                    };
                }
            }
            if !hy && s.y != 0. {
                let next = vec2(at.x, at.y + s.y);
                let edge = ((next.y + size.y) / TILE).floor() * TILE;
                let plank = planks
                    && s.y > 0.
                    && at.y + size.y <= edge + 0.01
                    && next.y + size.y > edge
                    && Self::cover(vec2(at.x, edge), vec2(size.x, 1.))
                        .any(|c| self.get(c) == Tile::Plank);
                if self.free(next, size) && !plank {
                    at.y = next.y;
                } else {
                    hy = true;
                    ground = s.y > 0.;
                    at.y = if s.y > 0. {
                        edge - size.y
                    } else {
                        (next.y / TILE).floor() * TILE + TILE
                    };
                }
            }
        }
        (hx, hy, ground)
    }
}
