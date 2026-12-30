//! 몸이 딛고 부딪히는 땅. 한 화면 방은 네모 몇 개이고, 이어진 도시는 칸 지도다.
//! 몸과 적과 탄은 땅에게만 묻는다. 방의 너비나 바닥의 높이를 숫자로 알지 않는다.
use crate::{
    collision::{move_body, Aabb},
    hook::{Cell, Map, Tile, BODY, TILE},
};
use macroquad::math::{vec2, Vec2};

/// 막힌 것. 옆, 위아래, 그리고 바닥에 섰는가.
pub type Hit = (bool, bool, bool);

pub trait Ground {
    /// 적과 던진 몸을 옮긴다.
    fn carry(&self, b: &mut Aabb, v: Vec2) -> Hit;
    /// 주인공을 옮긴다. `hung`은 줄에 매달렸는가.
    fn walk(&self, b: &mut Aabb, v: Vec2, hung: bool) -> Hit {
        let _ = hung;
        self.carry(b, v)
    }
    /// 바닥에 발이 닿아 있는가.
    fn stands(&self, b: &Aabb) -> bool;
    /// 뚫고 내려갈 수 있는 널빤지에만 서 있는가.
    fn thin(&self, _: &Aabb) -> bool {
        false
    }
    /// 돌에 묻히지 않았는가.
    fn clear(&self, b: &Aabb) -> bool;
    /// 줄에 끌려오거나 들린 적이 돌에 묻혔으면 주인공 `by` 곁의 빈자리로 꺼낸다.
    fn settle(&self, b: &mut Aabb, by: &Aabb);
    /// 왼쪽과 오른쪽 끝.
    fn span(&self) -> (f32, f32);
    /// 몸이 이보다 위로 가지 않는다.
    fn top(&self) -> f32 {
        f32::NEG_INFINITY
    }
    /// `dir` 쪽으로 한 걸음 더 가면 떨어지는가.
    fn brink(&self, _: &Aabb, _dir: f32) -> bool {
        false
    }
    /// 두 자리 사이를 돌이 가리지 않는가. 한 화면 방에는 가릴 벽이 없다.
    fn sees(&self, _a: Vec2, _b: Vec2) -> bool {
        true
    }
    /// 나는 적이 `dir` 쪽으로 더 가도 되는가. `home`은 제자리의 x다.
    fn flies(&self, _: &Aabb, _dir: f32, _home: f32) -> bool {
        true
    }
    /// 옆으로 곧게 쏜 것이 닿을 높이인가. 한 화면 방에서는 늘 쏜다.
    fn level(&self, _foe: &Aabb, _hero: &Aabb) -> bool {
        true
    }
    /// 적이 사람을 알아보는가. 한 화면 방에서는 늘 서로 보인다.
    fn notices(&self, _foe: &Aabb, _hero: &Aabb) -> bool {
        true
    }
}
/// 한 화면 방.
impl<const N: usize> Ground for [Aabb; N] {
    fn carry(&self, b: &mut Aabb, v: Vec2) -> Hit {
        move_body(b, v.x, v.y, self)
    }
    fn stands(&self, b: &Aabb) -> bool {
        self.iter()
            .any(|s| b.x < s.right() && b.right() > s.x && (b.bottom() - s.y).abs() < 0.01)
    }
    fn clear(&self, b: &Aabb) -> bool {
        !self.iter().any(|s| s.overlaps(*b))
    }
    fn settle(&self, b: &mut Aabb, _: &Aabb) {
        if let Some(s) = self.iter().find(|s| s.overlaps(*b)) {
            b.y = s.y - b.h;
        }
    }
    fn span(&self) -> (f32, f32) {
        (0., 960.)
    }
    fn top(&self) -> f32 {
        84.
    }
}
fn corner(b: &Aabb, size: Vec2) -> Vec2 {
    vec2(b.mid() - size.x * 0.5, b.bottom() - size.y)
}
/// 줄에 매달려 모서리에 살짝 걸린 몸을 비켜 주는 만큼.
const NUDGE: [f32; 4] = [6., 12., 18., 24.];
const LEAN: [f32; 6] = [6., -6., 12., -12., 18., -18.];
/// 적이 사람을 알아보는 거리.
const SIGHT: Vec2 = vec2(430., 110.);
/// 나는 적이 제자리에서 벗어나는 거리. 도시 끝까지 따라오지 않는다.
const ROAM: f32 = 160.;
/// 나는 적이 쏘는 높이 차이. 살짝 뛰거나 내려가면 닿는 만큼만 넓다.
const LEVEL: f32 = 48.;
/// 처음 배우는 거리(칸). 돌이 무너지지 않고, 땅이 울리지 않고, 마지막 체력을 잃지 않는다.
const NURSERY: (Vec2, Vec2) = (vec2(0., 42.), vec2(66., 62.));
/// 종과 첫 문에서 이만큼은 쉼터다. 적이 걸어 들어오지 않고, 밖에서는 안의 사람을 알아보지 못한다.
const HAVEN: Vec2 = vec2(240., 160.);
fn mid(b: &Aabb) -> Vec2 {
    vec2(b.mid(), b.y + b.h * 0.5)
}
/// `p`를 품은 쉼터의 가운데.
fn haven(m: &Map, p: Vec2) -> Option<Vec2> {
    let near = |c: &Vec2| (p - *c).abs().cmplt(HAVEN).all();
    m.bells.iter().copied().chain([m.start]).find(near)
}

impl Map {
    /// 처음 배우는 거리인가.
    pub fn nursery(&self, p: Vec2) -> bool {
        let p = p / TILE;
        p.cmpge(NURSERY.0).all() && p.cmplt(NURSERY.1).all()
    }
}
/// 쉼터 안으로 가는 걸음인가. 끌려 들어온 적이 나가는 것은 막지 않는다.
fn intrudes(m: &Map, toe: Vec2, from: f32, dir: f32) -> bool {
    haven(m, toe).is_some_and(|c| (c.x - from) * dir > 0.)
}
/// 이어진 도시.
impl Ground for Map {
    fn carry(&self, b: &mut Aabb, v: Vec2) -> Hit {
        let size = vec2(b.w, b.h);
        let mut at = vec2(b.x, b.y);
        let (x, y, landed) = self.slide(&mut at, size, v, true);
        (b.x, b.y) = (at.x, at.y);
        (x, y, landed || v.y >= 0. && self.stands(b))
    }
    /// 그림의 키만큼 머리 위를 비워 두고 옮긴다. 맞는 몸(28×48)은 그대로다.
    fn walk(&self, b: &mut Aabb, v: Vec2, hung: bool) -> Hit {
        let from = corner(b, BODY);
        let mut at = from;
        let (mut x, mut y, mut landed) = self.slide(&mut at, BODY, v, true);
        if x && !y && (hung || v.y >= 0. && !self.stands(b)) {
            let ahead = vec2(v.x.signum() * 6., 0.);
            let up = NUDGE.map(|n| from - vec2(0., n));
            if let Some(mut p) = up
                .into_iter()
                .find(|&p| self.free(p, BODY) && self.free(p + ahead, BODY))
            {
                self.slide(&mut p, BODY, vec2(v.x, 0.), true);
                (at, x, landed) = (p, false, false);
            }
        } else if y && v.y < -2. {
            let side = LEAN.map(|n| from + vec2(n, 0.));
            if let Some(mut p) = side
                .into_iter()
                .find(|&p| self.free(p, BODY) && self.free(p - vec2(0., 8.), BODY))
            {
                self.slide(&mut p, BODY, vec2(0., v.y), true);
                (at, y, landed) = (p, false, false);
            }
        }
        b.x = at.x + (BODY.x - b.w) * 0.5;
        b.y = at.y + BODY.y - b.h;
        (x, y, landed || v.y >= 0. && self.stands(b))
    }
    fn stands(&self, b: &Aabb) -> bool {
        let y = (b.bottom() / TILE).round() * TILE;
        (b.bottom() - y).abs() < 0.02
            && Self::cover(vec2(b.x, y), vec2(b.w, 1.)).any(|c| {
                let t = self.get(c);
                t.blocks() || t == Tile::Plank
            })
    }
    fn thin(&self, b: &Aabb) -> bool {
        self.stands(b)
            && Self::cover(
                vec2(b.mid() - BODY.x * 0.5, b.bottom() + 0.5),
                vec2(BODY.x, 1.),
            )
            .all(|c| !self.get(c).blocks())
    }
    fn clear(&self, b: &Aabb) -> bool {
        self.free(vec2(b.x, b.y), vec2(b.w, b.h))
    }
    fn settle(&self, b: &mut Aabb, by: &Aabb) {
        if self.clear(b) {
            return;
        }
        let low = by.bottom() - b.h;
        let high = (by.y - b.h - 5.).min(low);
        let rows = (0..).map(|n| high + n as f32 * 4.).take_while(|y| *y < low);
        for y in rows.chain([low]) {
            for x in [0., 5., -5., 10., -10.] {
                let to = Aabb::new(by.mid() - b.w * 0.5 + x, y, b.w, b.h);
                if self.clear(&to) {
                    *b = to;
                    return;
                }
            }
        }
    }
    fn span(&self) -> (f32, f32) {
        (0., self.size().x)
    }
    fn sees(&self, a: Vec2, b: Vec2) -> bool {
        Map::sees(self, a, b)
    }
    fn brink(&self, b: &Aabb, dir: f32) -> bool {
        let toe = vec2(b.mid() + dir * (b.w * 0.5 + 6.), b.bottom() + 1.);
        let t = self.get(Cell::at(toe));
        intrudes(self, vec2(toe.x, mid(b).y), b.mid(), dir) || !t.blocks() && t != Tile::Plank
    }
    fn flies(&self, b: &Aabb, dir: f32, home: f32) -> bool {
        let toe = vec2(b.mid() + dir * (b.w * 0.5 + 6.), mid(b).y);
        (b.x - home) * dir < ROAM && !intrudes(self, toe, b.mid(), dir)
    }
    fn level(&self, foe: &Aabb, hero: &Aabb) -> bool {
        (mid(foe).y - mid(hero).y).abs() < LEVEL
    }
    fn notices(&self, foe: &Aabb, hero: &Aabb) -> bool {
        let d = (mid(hero) - mid(foe)).abs();
        let calm = haven(self, mid(hero)).is_some() && haven(self, mid(foe)).is_none();
        !calm && d.x < SIGHT.x && d.y < SIGHT.y && self.sees(mid(foe), mid(hero))
    }
}
