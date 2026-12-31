//! 글자로 적은 땅에서 지도의 윤곽을 뜬다. 한 칸씩 오르는 계단은 비탈로 잇고, 건물의 모서리는 남긴다.
use crate::{
    hook::{Cell, Map, Stage, Tile},
    route::Trail,
};
use macroquad::math::{vec2, Vec2};
use std::collections::HashMap;

/// 비탈로 이을 수 있는 디딤의 길이. 이보다 길면 바닥이다.
const STEP: f32 = 3.;
/// 거리의 높이. 그 아래는 땅속이다.
pub const STREET: f32 = 54.;

/// 윤곽 여럿과, 그 안을 채우는 볼록한 조각들. 단위는 칸이다.
#[derive(Default)]
pub struct Shape {
    pub edges: Vec<Vec<Vec2>>,
    pub faces: Vec<[Vec2; 4]>,
    pub tops: Vec<Vec<Vec2>>,
}
pub struct Plan {
    pub size: Vec2,
    pub stone: Shape,
    pub brick: Shape,
    pub slab: Shape,
    /// 발판. 이어진 것은 한 줄의 늘어진 다리다.
    pub ropes: Vec<Vec<Vec2>>,
    /// 금 간 기둥의 위와 아래.
    pub posts: Vec<[Vec2; 2]>,
    /// 돌 건물의 창이 들어갈 자리.
    pub panes: Vec<Vec2>,
    /// 벽돌집의 빈 방.
    pub rooms: Vec<Vec2>,
    /// 다 돌아다녔을 때 보이는 네모의 수. 갈 수 없는 돌 속은 세지 않는다.
    pub reach: u32,
}
impl Plan {
    pub fn new() -> Self {
        let map = Stage::city().map;
        let is = |t: Tile| {
            let map = &map;
            // 지도의 끝을 막는 한 칸짜리 벽은 그리지 않는다.
            move |x: i32, y: i32| {
                let side = (x == 0 || x == map.w - 1) && y < STREET as i32;
                x >= 0 && y >= 0 && x < map.w && y < map.h && !side && map.get(Cell(x, y)) == t
            }
        };
        let shape = |t| Shape::new(map.w, map.h, &is(t));
        let solid = is(Tile::Stone);
        let mut panes: Vec<Vec2> = vec![];
        let mut rooms: Vec<Vec2> = vec![];
        for y in 0..STREET as i32 {
            for x in 0..map.w {
                let at = vec2(x as f32 + 0.5, y as f32 + 1.);
                let all = |f: &dyn Fn(i32, i32) -> bool, l: i32, r: i32, u: i32, d: i32| {
                    (l..=r).all(|i| (u..=d).all(|j| f(x + i, y + j)))
                };
                let far = |v: &[Vec2], gap: Vec2| {
                    v.iter()
                        .all(|p| (p.x - at.x).abs() >= gap.x || (p.y - at.y).abs() >= gap.y)
                };
                if all(&solid, -1, 1, -1, 3) && far(&panes, vec2(3., 4.)) {
                    panes.push(at);
                }
                let air = |x: i32, y: i32| !map.get(Cell(x, y)).blocks();
                let inside = (198..234).contains(&x) && (14..51).contains(&y);
                if inside && all(&air, -2, 2, -1, 3) && far(&rooms, vec2(4., 6.)) {
                    rooms.push(at);
                }
            }
        }
        Self {
            size: vec2(map.w as f32, map.h as f32),
            stone: shape(Tile::Stone),
            brick: shape(Tile::Brick),
            slab: shape(Tile::Slab),
            ropes: ropes(&map),
            posts: posts(&map),
            panes,
            rooms,
            reach: reach(&map).count(),
        }
    }
}
/// 첫 자리에서 갈 수 있는 칸을 모두 디딘 자취. 벽돌은 부수고 지나간다.
pub fn reach(map: &Map) -> Trail {
    let mut trail = Trail::default();
    let mut seen = vec![false; (map.w * map.h) as usize];
    let mut next = vec![Cell::at(map.start - vec2(0., 40.))];
    while let Some(c) = next.pop() {
        let inside = c.0 >= 0 && c.1 >= 0 && c.0 < map.w && c.1 < map.h;
        if !inside || map.get(c).blocks() && map.get(c) != Tile::Brick {
            continue;
        }
        if !std::mem::replace(&mut seen[(c.1 * map.w + c.0) as usize], true) {
            trail.walk(c);
            next.extend([(1, 0), (-1, 0), (0, 1), (0, -1)].map(|d| Cell(c.0 + d.0, c.1 + d.1)));
        }
    }
    trail
}
impl Shape {
    fn new(w: i32, h: i32, inside: &dyn Fn(i32, i32) -> bool) -> Self {
        let loops: Vec<Vec<Vec2>> = trace(w, h, inside).iter().map(|l| ease(l)).collect();
        let faces = slice(&loops);
        let edges: Vec<Vec<Vec2>> = loops.iter().map(|l| soften(l, 0.32)).collect();
        Self {
            tops: edges.iter().flat_map(|e| tops(e)).collect(),
            faces,
            edges,
        }
    }
}
/// 윗면. 이어진 것은 한 줄로 잇는다.
fn tops(e: &[Vec2]) -> Vec<Vec<Vec2>> {
    let n = e.len();
    let up = |i: usize| {
        let d = e[(i + 1) % n] - e[i % n];
        d.x > 0.01 && d.y.abs() <= d.x * 1.2
    };
    let Some(start) = (0..n).find(|&i| !up(i)) else {
        return vec![];
    };
    let mut out: Vec<Vec<Vec2>> = vec![];
    let mut on = false;
    for i in start..start + n {
        if up(i) {
            if !on {
                out.push(vec![e[i % n]]);
            }
            out.last_mut().unwrap().push(e[(i + 1) % n]);
        }
        on = up(i);
    }
    out
}
/// 칸의 테두리를 따라 닫힌 고리를 모은다. 안쪽이 늘 가는 방향의 오른쪽이다.
fn trace(w: i32, h: i32, inside: &dyn Fn(i32, i32) -> bool) -> Vec<Vec<Vec2>> {
    let mut next: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();
    let mut starts = vec![];
    for y in 0..h {
        for x in (0..w).filter(|&x| inside(x, y)) {
            let sides = [
                ((0, -1), (x, y), (x + 1, y)),
                ((1, 0), (x + 1, y), (x + 1, y + 1)),
                ((0, 1), (x + 1, y + 1), (x, y + 1)),
                ((-1, 0), (x, y + 1), (x, y)),
            ];
            for (d, a, b) in sides {
                if !inside(x + d.0, y + d.1) {
                    next.entry(a).or_default().push(b);
                    starts.push(a);
                }
            }
        }
    }
    let mut loops = vec![];
    for first in starts {
        let mut at = first;
        let mut path = vec![];
        while let Some(to) = next.get_mut(&at).and_then(Vec::pop) {
            path.push(vec2(at.0 as f32, at.1 as f32));
            at = to;
            if at == first {
                break;
            }
        }
        if path.len() > 3 {
            loops.push(path);
        }
    }
    loops
}
/// 짧은 계단이 이어진 곳만 비탈로 잇는다. 긴 변의 끝은 건물의 모서리라 그대로 둔다.
fn ease(p: &[Vec2]) -> Vec<Vec2> {
    let n = p.len();
    let bend = |i: usize| (p[i] - p[(i + n - 1) % n]).perp_dot(p[(i + 1) % n] - p[i]) != 0.;
    let c: Vec<Vec2> = (0..n).filter(|&i| bend(i)).map(|i| p[i]).collect();
    let n = c.len();
    let side = |i: usize| c[(i + 1) % n] - c[i % n];
    // 앞뒤로 한 칸씩 같은 쪽으로 오르는 디딤이거나, 그 사이의 한 칸이다.
    let stair = |i: usize| {
        let (a, d, b) = (side(i + n - 1), side(i), side(i + 1));
        let small = |v: Vec2| v.length() <= STEP;
        small(a) && small(d) && small(b) && a.dot(b) > 0. && a.length().min(d.length()) <= 1.
    };
    let soft: Vec<bool> = (0..n).map(stair).collect();
    let mut out: Vec<Vec2> = vec![];
    for i in 0..n {
        match (soft[(i + n - 1) % n], soft[i]) {
            // 비탈의 한가운데. 디딤마다 가운데 점 하나만 지난다.
            (_, true) => out.push(c[i] + side(i) * 0.5),
            (true, false) => {}
            (false, false) => out.push(c[i]),
        }
    }
    // 거의 곧은 곳의 점은 던다.
    loop {
        let n = out.len();
        let flat = |i: usize| {
            let (a, b, c) = (out[(i + n - 1) % n], out[i], out[(i + 1) % n]);
            (b - a).perp_dot((c - a).normalize_or_zero()).abs() < 0.12
        };
        let Some(i) = (0..n).find(|&i| n > 4 && flat(i)) else {
            return out;
        };
        out.remove(i);
    }
}
/// 모서리를 `r`칸만큼 둥글린다.
fn soften(p: &[Vec2], r: f32) -> Vec<Vec2> {
    let n = p.len();
    let mut out = vec![];
    for i in 0..n {
        let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let cut = |q: Vec2| b + (q - b).normalize_or_zero() * r.min((q - b).length() * 0.4);
        let (s, e) = (cut(a), cut(c));
        for t in [0., 0.33, 0.67, 1.] {
            out.push(s.lerp(b, t).lerp(b.lerp(e, t), t));
        }
    }
    out
}
/// 고리들의 안쪽을 가로로 저며 사다리꼴로 나눈다. 구멍도 그대로 빈다.
fn slice(loops: &[Vec<Vec2>]) -> Vec<[Vec2; 4]> {
    let mut sides = vec![];
    let mut cuts = vec![];
    for l in loops {
        for (i, &a) in l.iter().enumerate() {
            let b = l[(i + 1) % l.len()];
            cuts.push(a.y);
            if a.y != b.y {
                sides.push(if a.y < b.y { (a, b) } else { (b, a) });
            }
        }
    }
    cuts.sort_by(f32::total_cmp);
    cuts.dedup();
    let mut out = vec![];
    for band in cuts.windows(2) {
        let (top, low) = (band[0], band[1]);
        let mut cross: Vec<[f32; 2]> = sides
            .iter()
            .filter(|(a, b)| a.y <= top && b.y >= low)
            .map(|(a, b)| [top, low].map(|y| a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y)))
            .collect();
        cross.sort_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1])));
        for pair in cross.as_chunks::<2>().0 {
            let [[a, d], [b, c]] = [pair[0], pair[1]];
            out.push([vec2(a, top), vec2(b, top), vec2(c, low), vec2(d, low)]);
        }
    }
    out
}
/// 한 칸 안팎으로 이어지는 발판을 한 줄로 엮는다.
fn ropes(map: &Map) -> Vec<Vec<Vec2>> {
    let mut runs: Vec<(i32, i32, i32)> = vec![];
    for y in 0..map.h {
        let mut x = 0;
        while x < map.w {
            let from = x;
            while x < map.w && map.get(Cell(x, y)) == Tile::Plank {
                x += 1;
            }
            if x > from {
                runs.push((from, x, y));
            }
            x += 1;
        }
    }
    runs.sort();
    let mut out = vec![];
    while !runs.is_empty() {
        let mut line = vec![runs.remove(0)];
        loop {
            let last = line[line.len() - 1];
            let near = |r: &(i32, i32, i32)| (r.0 - last.1).abs() <= 1 && (r.2 - last.2).abs() == 1;
            let Some(i) = runs.iter().position(near) else {
                break;
            };
            line.push(runs.remove(i));
        }
        let (first, last) = (line[0], line[line.len() - 1]);
        let mut p = vec![vec2(first.0 as f32, first.2 as f32)];
        if line.len() > 1 {
            let mid = |r: &(i32, i32, i32)| vec2((r.0 + r.1) as f32 * 0.5, r.2 as f32);
            p.extend(line[1..line.len() - 1].iter().map(mid));
        }
        p.push(vec2(last.1 as f32, last.2 as f32));
        out.push(sag(&p));
    }
    out
}
/// 점들을 지나는 부드러운 곡선.
fn sag(p: &[Vec2]) -> Vec<Vec2> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![p[0]];
    for i in 0..p.len() as isize - 1 {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        for k in 1..=6 {
            let t = k as f32 / 6.;
            let curve = b * 2.
                + (c - a) * t
                + (a * 2. - b * 5. + c * 4. - d) * t * t
                + (b * 3. - a - c * 3. + d) * t * t * t;
            out.push(curve * 0.5);
        }
    }
    out
}
fn posts(map: &Map) -> Vec<[Vec2; 2]> {
    let mut out = vec![];
    for x in 0..map.w {
        let mut y = 0;
        while y < map.h {
            let from = y;
            while y < map.h && map.get(Cell(x, y)) == Tile::Crack {
                y += 1;
            }
            if y > from {
                let mid = x as f32 + 0.5;
                out.push([vec2(mid, from as f32), vec2(mid, y as f32)]);
            }
            y += 1;
        }
    }
    out
}
