//! 벽돌을 파고, 뜯긴 덩어리를 떨어뜨린다. 체력은 여기서 모르고, 누가 맞았는지만 알린다.
use super::{Bell, Event, Map, Stage, Tile, BODY, T, TILE};
use macroquad::math::{vec2, Vec2};

/// 무너지는 것이 몸과 적에게 한 일.
#[derive(Debug, Default)]
pub struct Blow {
    /// 주인공을 때린 자리.
    pub hurt: Option<Vec2>,
    /// 깔린 적과 울린 종의 번호.
    pub crushed: Vec<usize>,
    pub rung: Vec<usize>,
    /// 땅이 울려 몸이 뜨는 빠르기.
    pub toss: Option<f32>,
}
impl Blow {
    pub fn with(mut self, o: Self) -> Self {
        self.crushed.extend(o.crushed);
        self.rung.extend(o.rung);
        Self {
            hurt: self.hurt.or(o.hurt),
            toss: self.toss.or(o.toss),
            ..self
        }
    }
}
impl Stage {
    /// 지금 휘두르는 검이 벽돌을 판다. 겨눈 쪽만 파고, 빠르게 날면 지나는 쪽을 뚫는다.
    pub(super) fn carve(&mut self) {
        let mid = self.hero.at + BODY * 0.5;
        let rush = self.hero.v.length() > T.rush;
        let dir = if rush {
            self.hero.v.normalize()
        } else {
            self.hero.swing_dir
        };
        let dig = if dir.y.abs() > dir.x.abs() {
            vec2(BODY.x + 14., 56.)
        } else {
            vec2(56., BODY.y + 6.)
        };
        let reach = if rush { 40. } else { 34. };
        self.dig(mid + dir * reach - dig * 0.5, dig, 9.);
    }
    /// 네모에 `edge`보다 깊이 걸친 벽돌을 부순다.
    pub(super) fn dig(&mut self, at: Vec2, size: Vec2, edge: f32) -> bool {
        let e = Vec2::splat(edge);
        let mut any = false;
        for c in Map::cover(at + e, size - e * 2.) {
            if self.map.get(c) == Tile::Brick {
                self.map.set(c, Tile::Air);
                self.events.push(Event::Brick(c.mid()));
                any = true;
            }
        }
        any
    }
    /// 터진 둘레의 벽돌과 금 간 기둥을 부순다. 함께 울릴 종을 돌려준다.
    pub fn blast(&mut self, at: Vec2, r: f32) -> Vec<usize> {
        for c in Map::cover(at - Vec2::splat(r), Vec2::splat(r * 2.)) {
            if (c.mid() - at).length() > r {
                continue;
            }
            match self.map.get(c) {
                Tile::Brick => {
                    self.map.set(c, Tile::Air);
                    self.events.push(Event::Brick(c.mid()));
                }
                Tile::Crack => self.collapse(c),
                _ => {}
            }
        }
        let near = |b: &Bell| (b.at - at).length() < r + 20.;
        (0..self.bells.len())
            .filter(|&i| near(&self.bells[i]))
            .collect()
    }
    /// 뜯긴 덩어리가 떨어진다.
    pub(super) fn slabs_fall(&mut self) -> Blow {
        let mut blow = Blow::default();
        for k in 0..self.slabs.len() {
            if !self.slabs[k].falling {
                continue;
            }
            let (at, size) = (self.slabs[k].at, self.slabs[k].size);
            let v = (self.slabs[k].v + 0.75).min(18.);
            self.slabs[k].v = v;
            let next = at + vec2(0., v);
            let inside = |p: Vec2, s: Vec2| {
                p.x < next.x + size.x
                    && p.x + s.x > next.x
                    && p.y < next.y + size.y
                    && p.y + s.y > at.y
            };
            for i in 0..self.foes.len() {
                if self.foes[i].solid() && inside(self.foes[i].at, self.foes[i].size()) {
                    self.freeze = self.freeze.max(4);
                    blow.crushed.push(i);
                }
            }
            for (i, b) in self.bells.iter().enumerate() {
                if inside(b.at - Vec2::splat(20.), Vec2::splat(40.)) {
                    blow.rung.push(i);
                }
            }
            if self.hero.down == 0 && !self.slabs[k].hit && inside(self.hero.at, BODY) {
                self.slabs[k].hit = true;
                blow.hurt = Some(next + size * 0.5);
            }
            // 벽돌은 뚫고, 돌에 닿으면 멈춰 파이는 돌무더기가 된다.
            let (mut stone, mut brick) = (false, vec![]);
            for c in Map::cover(vec2(next.x, at.y), size + vec2(0., v)) {
                match self.map.get(c) {
                    Tile::Brick => brick.push(c),
                    Tile::Stone | Tile::Slab => stone = true,
                    _ => {}
                }
            }
            if !brick.is_empty() {
                for c in brick {
                    self.map.set(c, Tile::Air);
                    self.events.push(Event::Brick(c.mid()));
                }
                self.slabs[k].v *= 0.86;
                self.events.push(Event::Crash(next + size * 0.5, 0.4));
            }
            if next.y > self.map.size().y + 300. {
                self.slabs[k].falling = false;
                self.slabs[k].landed = true;
                continue;
            }
            if !stone {
                self.slabs[k].at = next;
                continue;
            }
            let row = (at.y / TILE).round();
            let y = [row + 1., row, row - 1.]
                .into_iter()
                .find(|y| {
                    Map::cover(vec2(at.x, y * TILE), size)
                        .all(|c| !matches!(self.map.get(c), Tile::Stone | Tile::Slab))
                })
                .unwrap_or(row);
            let rest = vec2(at.x, y * TILE);
            self.slabs[k].at = rest;
            self.slabs[k].falling = false;
            self.slabs[k].landed = true;
            for c in Map::cover(rest, size) {
                if self.map.get(c) == Tile::Air {
                    self.map.set(c, Tile::Brick);
                }
            }
            self.events
                .push(Event::Crash(rest + size * vec2(0.5, 1.), 1.));
            for i in 0..self.foes.len() {
                let p = self.foes[i].at;
                if self.foes[i].solid() && !self.map.free(p, self.foes[i].size()) {
                    blow.crushed.push(i);
                }
            }
            self.unstick();
        }
        blow
    }
    /// 돌무더기에 묻히면 가장 가까운 빈자리로 꺼낸다.
    pub(super) fn unstick(&mut self) {
        if self.map.free(self.hero.at, BODY) {
            return;
        }
        for r in 1..60 {
            for (x, y) in [
                (0., -1.),
                (1., 0.),
                (-1., 0.),
                (1., -1.),
                (-1., -1.),
                (0., 1.),
            ] {
                let p = self.hero.at + vec2(x, y) * r as f32 * 8.;
                if self.map.free(p, BODY) {
                    self.hero.at = p;
                    self.hero.was = p;
                    return;
                }
            }
        }
    }
}
