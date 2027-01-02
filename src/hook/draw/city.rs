//! 한 화면을 넘어 이어진 도시를 그린다. 보이는 칸만 칠하므로 지도가 커도 그리는 양은 같다.
use super::*;
use crate::hook::crumble::{Piece, State};
/// 주인공은 화면 끝에서 이만큼 안쪽에 늘 있다. 위의 안내 글이 두 줄이면 그 밑이다. 되감거나 튕겨 날아가도 놓치지 않는다.
const KEEP: Vec2 = vec2(150., 96.);
/// 화면 밖이라도 이만큼까지는 그린다. 종틀과 적의 그림이 자리보다 크다.
const MARGIN: f32 = 220.;
/// 거리의 높이. 이 아래 빈 칸은 하늘이 아니라 땅속이다.
const STREET: i32 = 54;
/// 땅 밑에서 주인공 둘레를 밝히는 반지름.
const GLOW: f32 = 190.;
/// 버튼에서 적의 가운데까지 남기는 틈, 화면이 비켜 주는 적까지의 거리, 가장 많이 비키는 만큼.
const ASIDE: (f32, f32, f32) = (44., 420., 150.);
/// 이 칸에 햇빛도 풀도 닿지 않는가.
pub(super) fn buried(s: &Stage, c: Cell) -> bool {
    s.ruin.is_some() && c.1 > STREET + 2
}
impl Show {
    /// 종 곁에서 다시 서면 화면이 먼 길을 훑지 않고 바로 거기서 시작한다.
    pub fn follow(&mut self, s: &Stage) {
        if (s.hero.at + BODY * 0.5 - self.mid).length() > 400. {
            self.lens = lens::Lens::new(s.hero.at);
        }
    }
    /// 주인공을 따라가는 화면의 왼쪽 위와 크기. 빠를수록 조금 넓게 본다.
    pub fn view(&self, s: &Stage, screen: Vec2, alpha: f32) -> (Vec2, Vec2) {
        self.screen.set(screen);
        let zoom = self.lens.scale(alpha);
        let size = screen / zoom;
        let hero = mix(s.hero.was, s.hero.at, alpha);
        let (near, far) = self.edges(s, size, hero.y);
        let mid = hero + BODY * 0.5;
        let keep = vec2(KEEP.x, KEEP.y + self.brow - LINE);
        let slack = (size * 0.5 - keep).max(Vec2::ZERO);
        let c = self.lens.seen(alpha).clamp(mid - slack, mid + slack);
        let mut c = c.clamp(near, far) + self.shake(alpha);
        if self.touch {
            let (was, now) = self.aside;
            c.x = (c.x + was + (now - was) * alpha).min(far.x.max(c.x));
            // 화면 효과까지 더한 자리에서 엄지가 가리는 만큼을 비킨다.

            let x = (mid.x - c.x) * zoom + screen.x * 0.5;
            c.x += crate::interface::hook_shift(x, screen.x) / zoom;
        }
        (c - size * 0.5, size)
    }
    /// 곁의 적이나 아직 울리지 않은 종이 오른쪽 버튼 밑에 들면 화면이 그만큼 천천히 비킨다.
    /// 적이 치려는 몸짓과 지금 가야 할 곳을 엄지가 가리지 않게 한다.
    pub(super) fn step_aside(&mut self, s: &Stage) {
        let me = s.hero.at + BODY * 0.5;
        let screen = self.screen.get().x;
        let left = self.lens.seen(1.).x - screen * 0.5 / self.lens.zoom;
        let edge = crate::interface::thumb_edge(screen) - ASIDE.0;
        let near = |p: Vec2| (0. ..ASIDE.1).contains(&(p.x - me.x)) && (p.y - me.y).abs() < 100.;
        let foes = s.foes.iter().filter(|f| self.touch && f.solid());
        let bells = s.bells.iter().filter(|b| self.touch && !b.rung);
        let goal = foes
            .map(|f| f.mid())
            .chain(bells.map(|b| b.at))
            .filter(|p| near(*p) && s.map.sees(me, *p))
            .map(|p| ((p.x - left) * self.lens.zoom - edge).clamp(0., ASIDE.2))
            .fold(0., f32::max);
        self.aside = (self.aside.1, self.aside.1 + (goal - self.aside.1) * 0.06);
    }
    /// 먼 하늘. 지도를 다니는 동안 조금만 따라 움직인다.
    pub fn far(
        &self,
        s: &Stage,
        sky: &Texture2D,
        (left, size): (Vec2, Vec2),
        middle: impl FnOnce(),
    ) {
        let c = left + size * 0.5;
        let k = (c / s.map.size()).clamp(Vec2::ZERO, Vec2::ONE);
        // 왼쪽의 기운 탑은 가까운 물건이라 뺀다.
        let w = size.x * 1.72;
        let h = w * 9. / 16.;
        draw_texture_ex(
            sky,
            -(w * 0.3 + k.x * (w * 0.7 - size.x)),
            -k.y * (h * 0.8 - size.y).max(0.),
            color_u8!(176, 196, 214, 255),
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
        middle();
        air::veil(size, c.x, k.y, self.time as f32, color_u8!(8, 26, 48, 96));
    }
    /// 보이는 만큼의 땅과 종.
    pub fn land(&self, s: &Stage, (left, size): (Vec2, Vec2), alpha: f32, station: bool) {
        let a = Cell::at(left - vec2(0., 20.));
        self.under(s, a, Cell::at(left + size), station);
        self.tiles(s, a, Cell::at(left + size), alpha, station);
        let end = left.y + size.y;
        let deep = s.map.size().y;
        if end > deep {
            // 엄지 밑으로 더 비추는 자리에도 돌이 이어진다. 비우면 땅이 거기서 끊긴 것처럼 보인다.
            let b = Cell::at(left + size);
            for y in s.map.h..=b.1 {
                let k = 1. - 0.18 * (y - s.map.h + 1) as f32;
                for x in a.0..=b.0 {
                    let at = vec2(x as f32, y as f32) * TILE;
                    self.cell(sheet::STONE, Cell(x, y), at, Color::new(k, k, k, 1.));
                }
            }
        }
        let near = |p: Vec2| {
            let d = (p - left - size * 0.5).abs();
            d.cmple(size * 0.5 + Vec2::splat(MARGIN)).all()
        };
        for (i, b) in s.bells.iter().enumerate().filter(|(_, b)| near(b.at)) {
            self.bell(s, i, b, alpha);
        }
        for (p, k) in self.worked(s, left, size) {
            // 처음 1초에 눈에 띄도록 금은 먼저 빨리 자라고 나중에 천천히 자란다.
            let k = k.sqrt();
            if let State::Falling { drop, .. } = p.state {
                for c in &p.cells {
                    let at = c.mid() + vec2(-0.5 * TILE, drop - 0.5 * TILE);
                    self.cell(sheet::STONE, *c, at, WHITE);
                    fissure(at, *c, 1.);
                }
            } else {
                for c in &p.cells {
                    let (off, _) = self.worn(s, *c);
                    fissure(c.mid() - Vec2::splat(TILE * 0.5) + off, *c, k);
                }
            }
        }
        for q in s.slabs.iter().filter(|q| q.falling) {
            self.slab(mix(q.was, q.at, alpha), q.size);
        }
        for w in &self.wrecks {
            self.wreck(w, alpha);
        }
        self.waves(s);
    }
    /// 땅 밑. 하늘이 보이던 자리에 가라앉힌 돌벽을 세운다. 거리에서 내려갈수록 고르게 어두워지고,
    /// 딛는 돌과 헷갈리지 않게 벽돌 무늬는 흐리다.
    fn under(&self, s: &Stage, a: Cell, b: Cell, station: bool) {
        let solid = |x: i32, y: i32| s.map.get(Cell(x, y)).blocks();
        let (art, k) = self.sheet();
        let whole = art.size();
        // 남색 옷이 벽에 묻히지 않게 주인공의 뒤를 등불이 비추듯 밝힌다.
        let me = s.hero.at + BODY * 0.5;
        let lit = |at: Vec2| {
            let t = (1. - at.distance(me) / GLOW).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        for y in a.1.max(STREET)..=b.1.min(s.map.h - 1) {
            let (mut wall, mut stone) = (vec![], vec![]);
            let mut indices = vec![];
            for x in (a.0..=b.0).filter(|&x| !solid(x, y)) {
                let n = wall.len() as u16;
                indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
                for (dx, dy) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                    let (cx, cy) = (x + dx, y + dy);
                    let at = vec2(cx as f32, cy as f32) * TILE;
                    // 작업장 안에서는 지하 벽이 인쇄기의 동력축을 덮지 않도록
                    // 두 발코니 사이에서 감광을 늦춘다.
                    let well = crate::station::PRESS_WELL;
                    let workshop = station
                        && cy <= crate::station::PRESS_FLOOR
                        && (well.start..=well.end).contains(&cx);
                    let t = ((cy - STREET) as f32 / if workshop { 11. } else { 5. }).min(1.);
                    let deep = t * t * (3. - 2. * t);
                    // 점검로의 아치가 보이도록 뒷벽을 걷고 양끝과 수면에서 원래 암부로 잇는다.
                    let deep = if station && (60..=68).contains(&cy) {
                        let span = (cx - 16).min(42 - cx).clamp(0, 4) as f32 / 4.;
                        let depth = (68 - cy).min(4) as f32 / 4.;
                        deep * (1. - 0.75 * span * depth)
                    } else {
                        deep
                    };
                    // 모서리를 낀 네 칸 가운데 돌이 많을수록 어둡다.
                    let hug = [(-1, -1), (0, -1), (-1, 0), (0, 0)]
                        .iter()
                        .filter(|d| solid(cx + d.0, cy + d.1))
                        .count() as f32;
                    let dark = 1. - 0.16 * hug;
                    let glow = 1. + 1.5 * lit(at);
                    let tone = [0.045, 0.085, 0.135].map(|c| c * dark * glow);
                    let tone = Color::new(tone[0], tone[1], tone[2], deep);
                    wall.push(Vertex::new2(at.extend(0.), Vec2::ZERO, tone));
                    let u = (x.rem_euclid(4) * 96) as f32 + 0.5 + 95. * dx as f32;
                    let v = (y.rem_euclid(4) * 96) as f32 + 0.5 + 95. * dy as f32;
                    let uv = vec2(sheet::STONE.x + u, sheet::STONE.y + v) * k / whole;
                    let tone = Color::new(0.30 * dark, 0.38 * dark, 0.5 * dark, deep * 0.28);
                    stone.push(Vertex::new2(at.extend(0.), uv, tone));
                }
            }
            for (vertices, texture) in [(wall, None), (stone, Some(art.clone()))] {
                draw_mesh(&Mesh {
                    vertices,
                    indices: indices.clone(),
                    texture,
                });
            }
        }
    }
    /// 금이 갔거나 떨어지는, 화면 가까이의 조각.
    fn worked<'a>(
        &self,
        s: &'a Stage,
        left: Vec2,
        size: Vec2,
    ) -> impl Iterator<Item = (&'a Piece, f32)> {
        let mid = left + size * 0.5;
        let drop = |p: &Piece| match p.state {
            State::Falling { drop, .. } => vec2(0., drop),
            _ => Vec2::ZERO,
        };
        let pieces = s.ruin.iter().flat_map(|r| &r.pieces);
        pieces
            .map(|p| (p, p.strain()))
            .filter(move |(p, k)| *k > 0. && p.near(mid - drop(p), size.x * 0.5, size.y * 0.5))
    }
    /// 금 간 돌이 떨리는 만큼과 밝기. 성한 돌은 가만히 있다.
    pub(super) fn worn(&self, s: &Stage, c: Cell) -> (Vec2, Color) {
        let k = s.ruin.as_ref().map_or(0., |r| r.strain(c));
        let shake = ((k - 0.45) / 0.55).max(0.);
        let t = self.time as f32;
        let off = vec2((t * 1.9).sin(), (t * 2.7).cos()) * shake * 2.2;
        let light = |v: f32| (v + (255. - v) * k * 0.55) / 255.;
        (off, Color::new(light(196.), light(206.), light(216.), 1.))
    }
    /// 땅이 울리기 전 1초, 딛거나 걸린 자리의 둘레가 점점 크게 떨린다. 이웃한 칸이 엇갈려 들썩여 윗면이 들쭉날쭉해진다.
    pub(super) fn tremor(&self, s: &Stage, c: Cell) -> Vec2 {
        let Some((at, k)) = s.ruin.as_ref().and_then(|r| r.alarm) else {
            return Vec2::ZERO;
        };
        let near = 1. - (c.mid() - at).length() / 190.;
        let t = self.time as f32;
        let odd = if c.0.rem_euclid(2) == 0 { 1. } else { -1. };
        let hop = (t * 0.9).sin() * odd * (1.5 + 5.5 * k);
        vec2((t * 2.3).sin() * (0.8 + 1.6 * k), hop) * near.max(0.).sqrt()
    }
    /// 울리기 전의 떨림표. 발밑이나 갈고리의 양옆에 휜 줄이 하나, 둘, 셋으로 는다.
    fn waves(&self, s: &Stage) {
        let Some((at, k)) = s.ruin.as_ref().and_then(|r| r.alarm) else {
            return;
        };
        let c = at + vec2(0., if s.hanging() { 18. } else { -18. });
        let shown = 1 + (k * 3.) as i32;
        for i in 0..shown.min(3) {
            let r = 34. + 15. * i as f32 + (self.time as f32 * 1.1 + i as f32).sin() * 2.;
            for side in [-1., 1.] {
                let p = |j: i32| {
                    let a = j as f32 * 0.16;
                    c + vec2(side * a.cos(), a.sin()) * r
                };
                for (w, color) in [(8., INK), (4., color_u8!(240, 246, 248, 255))] {
                    for j in -3..3 {
                        let (a, b) = (p(j), p(j + 1));
                        draw_line(a.x, a.y, b.x, b.y, w, color);
                        draw_circle(b.x, b.y, w * 0.5, color);
                    }
                    draw_circle(p(-3).x, p(-3).y, w * 0.5, color);
                }
            }
        }
    }
    /// 울리기 전의 잔돌과 먼지. 땅에서는 튀어 오르고, 걸린 자리에서는 떨어진다. 갈수록 많고 크고 높다.
    fn quake(&mut self, s: &Stage) {
        let Some((at, k)) = s.ruin.as_ref().and_then(|r| r.alarm) else {
            return;
        };
        if !self.time.is_multiple_of(if k < 0.4 { 5 } else { 3 }) {
            return;
        }
        let (pale, dust) = (color_u8!(222, 234, 238, 255), color_u8!(178, 196, 204, 255));
        let (up, wide) = if s.hanging() {
            (Vec2::Y, 34.)
        } else {
            (-Vec2::Y, 78.)
        };
        for i in 0..1 + (k * 2.5) as i32 {
            let side = (self.time as f32 * 1.7 + i as f32 * 2.4).sin() * wide;
            let from = at + vec2(side, 0.);
            let (fast, big) = (4.5 + 5. * k, 7. + 6. * k);
            self.jet(from, up, 0.35, 1, fast, big, pale, Look::Chunk, 30.);
            self.jet(
                from,
                up,
                0.9,
                1,
                1.4 + k,
                13. + 7. * k,
                dust,
                Look::Dust,
                26.,
            );
        }
    }
    /// 떨어지기 직전의 돌 밑으로 먼지가 샌다.
    pub fn crumbs(&mut self, s: &Stage) {
        self.quake(s);
        if !self.time.is_multiple_of(5) {
            return;
        }
        let half = self.screen.get() * 0.5;
        let left = self.mid - half;
        let loose: Vec<Cell> = self
            .worked(s, left, half * 2.)
            .filter(|(p, k)| *k > 0.45 && !matches!(p.state, State::Falling { .. }))
            .map(|(p, _)| p.cells[self.time as usize * 7 % p.cells.len()])
            .collect();
        for c in loose {
            let from = c.mid() + vec2(0., TILE * 0.5);
            let stone = color_u8!(150, 170, 180, 255);
            self.jet(from, Vec2::Y, 0.3, 1, 2., 9., stone, Look::Dust, 26.);
            self.jet(from, Vec2::Y, 0.2, 1, 3., 4., stone, Look::Chunk, 34.);
        }
    }
}
/// 금은 짧게 시작해 칸을 가로지른다. 색이 아니라 길이로 읽는다.
fn fissure(at: Vec2, c: Cell, k: f32) {
    // 이웃한 칸이 한꺼번에 갈라지지 않게 조금씩 늦춘다.
    let late = (c.0 * 5 + c.1 * 3).rem_euclid(7) as f32 / 7.;
    let grown = (k * 1.6 - late * 0.6).clamp(0., 1.);
    let path = CRACKS[(c.0 + c.1).rem_euclid(2) as usize];
    let whole = (path.len() - 1) as f32 * grown;
    let w = 1.6 + 2.6 * grown;
    for (i, l) in path.windows(2).enumerate() {
        let part = (whole - i as f32).clamp(0., 1.);
        if part == 0. {
            break;
        }
        let [a, b] = [l[0], l[1]].map(|p| at + vec2(p.0, p.1));
        let b = mix(a, b, part);
        draw_line(a.x, a.y, b.x, b.y, w, INK);
        draw_circle(b.x, b.y, w * 0.5, INK);
    }
}
