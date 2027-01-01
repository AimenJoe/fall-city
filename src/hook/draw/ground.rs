//! 칸, 떠 있는 덩어리, 종, 적과 그 그림자.
use super::*;
impl Show {
    pub(super) fn tiles(&self, s: &Stage, a: Cell, b: Cell, alpha: f32, station: bool) {
        let m = &s.map;
        let mut grass = air::Grass::default();
        for y in a.1..=b.1 {
            for x in a.0..=b.0 {
                let c = Cell(x, y);
                let still = vec2(x as f32, y as f32) * TILE;
                let at = still + self.tremor(s, c);
                let t = m.get(c);
                if t == Tile::Air {
                    continue;
                }
                let local = station && masonry::covers(c);
                let surface = self.surface(local);
                let edge = |x, y, w, h, tint| {
                    if local {
                        surface.edge(x, y, w, h, tint);
                    } else {
                        draw_rectangle(x, y, w, h, tint);
                    }
                };
                let kit = surface.kit;
                if at != still && matches!(t, Tile::Stone | Tile::Brick) {
                    // 떨리는 칸 사이로 하늘이 비치지 않게 제자리에도 한 장 깐다.
                    let p = if t == Tile::Brick {
                        kit.brick
                    } else {
                        kit.stone
                    };
                    surface.cell(p, c, still, color_u8!(150, 160, 170, 255));
                }
                let near = |dx: i32, dy: i32| m.get(Cell(x + dx, y + dy));
                match t {
                    Tile::Air => {}
                    Tile::Plank => {
                        let mut p = kit.plank;
                        p.x += x.rem_euclid(2) as f32 * 96.;
                        p.w = 96.;
                        let board = |part: Part, pos: Vec2| {
                            surface.strip(part, pos);
                            if local {
                                // 얇은 황동 윗선만 휨을 따라간다. 아래는 비워 둔다.
                                let width = part.w / DENSE;
                                edge(pos.x, pos.y, width, 5., INK);
                                edge(pos.x, pos.y, width, 2.8, color_u8!(255, 211, 125, 255));
                            }
                        };
                        if !self.props.bent() {
                            board(p, at);
                            continue;
                        }
                        // 밟힌 자리가 휜다. 네 쪽으로 나눠 조금씩 내려 그린다.
                        p.w = 24.;
                        for i in 0..4 {
                            let q = at + vec2(i as f32 * 10., 0.);
                            let sag = self.props.sag(q + vec2(5., 0.), alpha);
                            board(p, q + vec2(0., sag));
                            p.x += 24.;
                        }
                    }
                    Tile::Crack => {
                        let mut p = kit.pillar;
                        p.x += (x + y).rem_euclid(2) as f32 * 96.;
                        p.w = 96.;
                        // 걸려서 뜯기는 동안 바늘이 박힌 곳부터 떨고 금이 벌어진다.
                        let k = self.crumble(s, c);
                        let off = k.as_ref().map_or(Vec2::ZERO, |k| k.off);
                        surface.strip(p, at + off);
                        if let Some(k) = k.filter(|k| k.open > 0.) {
                            split(at + off, c, k.open);
                        }
                    }
                    Tile::Slab => {
                        surface.cell(kit.stone, c, at, color_u8!(255, 244, 214, 255));
                    }
                    Tile::Stone => {
                        let (off, tone) = self.worn(s, c);
                        surface.cell(kit.stone, c, at + off, tone);
                    }
                    Tile::Brick => {
                        let tint = if local {
                            color_u8!(173, 193, 196, 255)
                        } else {
                            color_u8!(214, 206, 206, 255)
                        };
                        surface.cell(kit.brick, c, at, tint);
                    }
                }
                if local && t == Tile::Brick {
                    masonry::fracture(at, c);
                }
                if !t.blocks() {
                    continue;
                }
                // 드러난 모서리만 어둡게 두르고, 윗면에는 밝은 돌을 얹는다.
                let open = |t: Tile| !t.blocks();
                let e = 3.;
                if open(near(-1, 0)) && x > 0 {
                    edge(at.x - 1., at.y, e, TILE, INK);
                }
                if open(near(1, 0)) && x < m.w - 1 {
                    edge(at.x + TILE - e + 1., at.y, e, TILE, INK);
                }
                if open(near(0, 1)) {
                    edge(at.x, at.y + TILE - 11., TILE, 11., fade(INK, 0.42));
                    edge(at.x, at.y + TILE - e, TILE, e, INK);
                }
                if open(near(0, -1)) {
                    let cap = if t == Tile::Brick {
                        kit.cap_brick
                    } else {
                        kit.cap_stone
                    };
                    // 땅 밑의 윗면은 풀이 없고 차갑다. 그래도 벽보다는 훨씬 밝아 딛는 자리가 보인다.
                    let low = city::buried(s, c);
                    let tint = if low {
                        color_u8!(176, 196, 226, 255)
                    } else {
                        WHITE
                    };
                    surface.cap(cap, c, at, tint);
                    if local {
                        edge(at.x, at.y, TILE, 2.5, color_u8!(255, 227, 166, 255));
                        edge(at.x, at.y + 2.5, TILE, 2., INK);
                    }
                    // 황동 모서리 마개는 딛는 면이 실제로 끊길 때만 보인다.
                    if local && t == Tile::Stone {
                        for (dx, offset) in [(-1, 0.), (1, TILE - 6.)] {
                            if open(near(dx, 0)) {
                                let mut end = kit.cap_stone;
                                end.x += 32.;
                                end.w = 14.;
                                surface.strip(end, at + vec2(offset, -4.));
                            }
                        }
                    }
                    if !local && air::LIVELY && t == Tile::Stone && !low {
                        grass.add(c, self.time as f32 + alpha);
                    }
                }
                if t == Tile::Slab {
                    draw_circle(at.x + 20., at.y + 20., 6., INK);
                    draw_circle(at.x + 20., at.y + 20., 4.4, BRASS);
                }
            }
        }
        grass.draw();
    }
    pub(super) fn slab(&self, at: Vec2, size: Vec2) {
        for y in 0..(size.y / TILE) as i32 {
            for x in 0..(size.x / TILE) as i32 {
                let p = at + vec2(x as f32, y as f32) * TILE;
                self.cell(sheet::STONE, Cell(x, y), p, color_u8!(255, 244, 214, 255));
                draw_circle(p.x + 20., p.y + 20., 6., INK);
                draw_circle(p.x + 20., p.y + 20., 4.4, BRASS);
            }
        }
        draw_rectangle_lines(at.x, at.y, size.x, size.y, 6., INK);
        for i in 0..6 {
            let x = at.x + size.x * (i as f32 + 0.5) / 6.;
            draw_line(x, at.y - 12., x, at.y - 70., 3., fade(PALE, 0.4));
        }
    }
    /// 종의 고리가 놓이는 자리와, 줄이 매인 천장. 위가 하늘이면 발밑에 세운 종틀의 바닥이다.
    pub(super) fn peg(s: &Stage, b: &super::super::Bell) -> (Vec2, Result<Vec2, f32>) {
        let top = b.at - vec2(0., 24.);
        if let Some((up, _)) = s.map.ray(top, vec2(0., -1.), 360.) {
            return (top, Ok(vec2(top.x, up.y)));
        }
        let foot = s.map.ray(b.at, vec2(0., 1.), 200.);
        let foot = foot.map_or(b.at.y + 20., |r| r.0.y);
        (vec2(top.x, foot - kit::FRAME.drop()), Err(foot))
    }
    pub(super) fn bell(&self, s: &Stage, i: usize, b: &super::super::Bell, alpha: f32) {
        let turn = self.props.turn(i, alpha);
        let (top, hung) = Self::peg(s, b);
        let time = self.time as f32 + alpha;
        if !b.rung {
            kit::call(top, time);
        }
        let Ok(hook) = hung else {
            kit::FRAME.draw(top, 0., Vec2::ONE, WHITE);
            kit::bell(top, turn, b.rung, time);
            return;
        };
        // 줄도 함께 기운다. 긴 줄에서도 종이 제자리에서 멀리 벗어나지는 않는다.
        let long = top.y - hook.y;
        let lean = (turn * 0.45).clamp(-12. / long.max(12.), 12. / long.max(12.));
        let top = hook + Vec2::from_angle(lean).rotate(vec2(0., long));
        // 바닥에 닿는 종은 테두리와 추가 돌에 묻히지 않을 만큼 들린다.
        let (sin, cos) = (turn.sin().abs(), turn.cos());
        let deep = (kit::BELL.drop() * cos).max(52. * cos + 29. * sin);
        let lift = s
            .map
            .ray(b.at, vec2(0., 1.), 90.)
            .map_or(0., |r| (top.y + deep - r.0.y).max(0.));
        let top = top - vec2(0., lift);
        // 줄은 고리의 윗변을 감아 묶인다.
        let up = Vec2::from_angle(turn).rotate(vec2(0., -kit::LOOP));
        let tie = top + up * 0.6;
        let wood = color_u8!(186, 142, 74, 255);
        for (w, c) in [(7., INK), (3., wood)] {
            draw_line(hook.x, hook.y, tie.x, tie.y, w, c);
        }
        kit::bell(top, turn, b.rung, time);
        let knot = top + up * 1.45;
        for (w, c) in [(8., INK), (4.6, wood)] {
            draw_line(knot.x, knot.y, tie.x, tie.y, w, c);
        }
    }
    pub(super) fn foe(&self, f: &Foe, i: usize, alpha: f32) {
        let falling = f.kind == Kind::Guard && f.age as f32 <= guard::GONE;
        if f.mood == Mood::Held || f.mood == Mood::Dead && !falling {
            return;
        }
        let size = f.size();
        let at = mix(f.was, f.at, alpha);
        let foot = at + vec2(size.x * 0.5, size.y);
        let right = f.face > 0.;
        let tint = if f.flash > 0 {
            color_u8!(255, 150, 120, 255)
        } else {
            WHITE
        };
        let age = f.age as f32;
        match f.kind {
            Kind::Crab => {
                if let Some(crab) = self.crabs.get(i) {
                    crab.draw(&self.clamp, alpha, tint);
                }
                if f.mood == Mood::Stunned {
                    self.stars(foot - vec2(0., 52.));
                }
                if f.mood == Mood::Tell {
                    self.alarm(foot - vec2(0., 66.), age, f.tell() as f32);
                }
            }
            Kind::Guard => {
                let tell = f.tell() as f32;
                let p = foot;
                if let Some(guard) = self.guards.get(i) {
                    let (art, k) = self.sheet();
                    guard.draw(art, &self.guard_art, k == 1., alpha, tint);
                }
                // 찍는 공격은 느낌표 대신 가위표가 뜬다(cue.rs).
                if f.mood == Mood::Tell && f.way != Way::Drop {
                    self.alarm(p + vec2(f.face * 40., -158.), age, tell);
                }
                if f.mood == Mood::Tell && f.way == Way::Smash {
                    // 바닥을 타고 닿을 자리.
                    let x = if right {
                        at.x + size.x * 0.6
                    } else {
                        at.x + size.x * 0.4 - 150.
                    };
                    let k = (age / tell).min(1.);
                    draw_rectangle(x, foot.y - 7., 150., 7., Color::new(1., 0.9, 0.7, 0.35));
                    let w = 150. * k;
                    draw_rectangle(
                        if right { x } else { x + 150. - w },
                        foot.y - 7.,
                        w,
                        7.,
                        HOT,
                    );
                }
                if f.mood == Mood::Stunned {
                    let top = self.guards.get(i).map(|g| g.crown(alpha));
                    self.stars(top.unwrap_or(p - vec2(0., 158.)));
                }
                if f.hp < f.full() && f.alive() {
                    let w = 84.;
                    let q = foot - vec2(w * 0.5, 178.);
                    draw_rectangle(q.x - 2., q.y - 2., w + 4., 11., INK);
                    draw_rectangle(q.x, q.y, w * f.hp as f32 / f.full() as f32, 7., HOT);
                }
            }
        }
    }
    /// 그림자는 몸이 아니라 바닥에 붙는다. 높이 뜰수록 작고 옅다.
    pub(super) fn shadow(&self, s: &Stage, foot: Vec2, ground: bool, r: f32) {
        let c = Cell::at(foot + vec2(0., 1.));
        let floor = |y: &i32| {
            let at = Cell(c.0, *y);
            let t = s.map.get(at);
            // 지나가는 널빤지는 발이 그 위에 있을 때만 그림자를 받는다. 가로줄은 받지 못한다.
            let board = t == Tile::Plank && cable::strung(s, at).is_none();
            t.blocks() || board && *y as f32 * TILE >= foot.y - 3.
        };
        let tile = (c.1..c.1 + 6).find(floor).map(|y| y as f32 * TILE);
        // 탐험의 발판은 칸에 맞지 않아 지도에 없다.
        let over =
            |b: &crate::collision::Aabb| b.y >= foot.y - 3. && (b.x..b.right()).contains(&foot.x);
        let ledge = s.ledge.filter(over).map(|b| b.y);
        let y = match tile.into_iter().chain(ledge).reduce(f32::min) {
            _ if ground => foot.y,
            Some(y) => y.max(foot.y),
            None => return,
        };
        let k = 1. - (y - foot.y) / 240.;
        if k > 0. {
            draw_ellipse(
                foot.x,
                y,
                r * k,
                4.5 * k,
                0.,
                Color::new(0., 0., 0., 0.36 * k),
            );
        }
    }
    /// 적이 곧 친다는 표시. 톡 튀어나와 커지다가, 치기 직전에는 빠르게 떨며 번쩍인다.
    /// 보이는 틱은 규칙의 알림과 처음부터 끝까지 같다.
    pub(super) fn alarm(&self, at: Vec2, age: f32, tell: f32) {
        let k = age / tell;
        let last = (1. - (tell - age) / 9.).max(0.);
        let pop = match age as u8 {
            0 => 0.65,
            1 => 1.15,
            2 => 1.4,
            3 => 1.2,
            4 => 1.05,
            _ => 1. + 0.25 * k + 0.22 * last * (age * 1.6).sin().abs(),
        };
        let s = pop;
        let at = at - vec2(0., 5. * last);
        // 흰빛은 쳐낼 때를 알리는 별(cue.rs)만 쓴다. 느낌표는 커지고 떨기만 한다.
        let hot = HOT;
        draw_triangle(
            at + vec2(-9., -17.) * s,
            at + vec2(9., -17.) * s,
            at + vec2(0., 7.) * s,
            INK,
        );
        draw_triangle(
            at + vec2(-5.5, -15.) * s,
            at + vec2(5.5, -15.) * s,
            at + vec2(0., 2.) * s,
            hot,
        );
        draw_circle(at.x, at.y + 13. * s, 5. * s, INK);
        draw_circle(at.x, at.y + 13. * s, 3. * s, hot);
    }
    pub(super) fn stars(&self, at: Vec2) {
        for i in 0..3 {
            let a = self.time as f32 * 0.11 + i as f32 * TAU / 3.;
            let p = at + vec2(a.cos() * 28., a.sin() * 7.);
            draw_poly(p.x, p.y, 4, 8., 0., INK);
            draw_poly(p.x, p.y, 4, 5.5, 0., HOT);
        }
    }
}
