//! 놀이 화면의 자리표. 화면에 붙어 있는 것은 모두 여기서 자리를 받아야 그릴 수 있다.
//! 까닭은 docs/decisions/0024-nothing-covered.md.
//!
//! 자리를 받으면 붓(`Brush`)이 나오고, 붓이 그린 것은 그 자리에 적힌다. 엔진에 바로 그리는 길은 없다.
//! 그래서 새로 그리는 것도 시험이 저절로 다른 것과 견준다.
use crate::text::Line;
use macroquad::prelude::{vec2, Color, Rect, Vec2};

/// 놀이 화면에 붙어 있는 것들. 적은 차례대로 그린다.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum Item {
    /// 잔상의 시계.
    Dial,
    Life,
    /// 시계 밑의 잔상 마름모. 터치에서는 잔상 버튼 밑에 있다.
    Marks,
    /// 오른쪽 위의 멈춤과 지도.
    Corner(usize),
    Stick,
    Key(usize),
    Nearby,
    KeyMarks,
    /// 다음 종을 가리키는 화살표. 남은 자리에 선다.
    Arrow,
    // 여기부터는 글이다. 무엇보다 나중에 그려 아무것도 글을 덮지 못한다.
    Hint,
    Skill,
    Arrived,
    Warning,
}
impl Item {
    pub fn wordy(self) -> bool {
        self >= Self::Hint
    }
    /// 겹쳐도 되는 짝. 까닭이 있는 것만 여기에 적는다.
    #[cfg(any(test, feature = "dev"))]
    pub fn may_meet(self, other: Self) -> bool {
        let (a, b) = (self.min(other), self.max(other));
        // 조이스틱은 엄지를 댄 곳에 선다. 글 자리까지 올라가면 글이 그 위에 보인다. 체력과 버튼은 덮지 않는다.
        let thumb = a == Self::Stick && b.wordy();
        // 체력은 시계에 붙어 있는 한 덩어리다.
        thumb || (a, b) == (Self::Dial, Self::Life)
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Shape {
    Disc(Vec2, f32),
    Slab(Rect),
}
impl Shape {
    /// 두 자리 사이의 틈. 겹치면 0보다 작다.
    pub fn gap(self, other: Self) -> f32 {
        use Shape::*;
        match (self, other) {
            (Disc(p, r), Disc(q, k)) => p.distance(q) - r - k,
            (Disc(p, r), Slab(b)) | (Slab(b), Disc(p, r)) => {
                let away = p - p.clamp(b.point(), b.point() + b.size());
                if away == Vec2::ZERO {
                    let deep = (p - b.point()).min(b.point() + b.size() - p);
                    -deep.min_element() - r
                } else {
                    away.length() - r
                }
            }
            (Slab(a), Slab(b)) => {
                let x = (a.x - b.right()).max(b.x - a.right());
                let y = (a.y - b.bottom()).max(b.y - a.bottom());
                x.max(y)
            }
        }
    }
    /// 동그라미가 이 자리에서 가장 빨리 벗어나는 쪽.
    fn away(self, p: Vec2) -> Vec2 {
        match self {
            Shape::Disc(q, _) => (p - q).try_normalize().unwrap_or(Vec2::Y),
            Shape::Slab(b) => {
                let near = p.clamp(b.point(), b.point() + b.size());
                (p - near).try_normalize().unwrap_or_else(|| {
                    let c = b.center();
                    let deep = b.size() * 0.5 - (p - c).abs();
                    if deep.x < deep.y {
                        vec2((p.x - c.x).signum(), 0.)
                    } else {
                        vec2(0., (p.y - c.y).signum())
                    }
                })
            }
        }
    }
    #[cfg(any(test, feature = "dev"))]
    pub fn bounds(self) -> Rect {
        match self {
            Shape::Disc(p, r) => Rect::new(p.x - r, p.y - r, 2. * r, 2. * r),
            Shape::Slab(r) => r,
        }
    }
}
/// 붓질 하나. 그리는 일은 `paint.rs`가 한다.
#[derive(Clone, Debug)]
pub(super) enum Stroke {
    Disc(Vec2, f32, Color),
    /// 안쪽 반지름과 굵기.
    Ring(Vec2, f32, f32, Color),
    /// 가운데, 안쪽 반지름, 굵기, 시작하는 쪽(도). 반 바퀴를 돈다.
    Half(Vec2, f32, f32, f32, Color),
    Line(Vec2, Vec2, f32, Color),
    Wedge([Vec2; 3], Color),
    Diamond(Vec2, f32, Color),
    Slab(Rect, Color),
    /// 안쪽으로 두르는 테.
    Frame(Rect, f32, Color),
    /// 귀를 둥글린 바탕.
    Pill(Rect, f32, Color),
    Text(Line, Color),
}
impl Stroke {
    /// 원점에 그린 것을 `s`배로 `at`에 옮긴다.
    pub fn moved(self, at: Vec2, s: f32) -> Self {
        use Stroke::*;
        let to = |p: Vec2| at + p * s;
        let slab = |r: Rect| {
            let p = to(r.point());
            Rect::new(p.x, p.y, r.w * s, r.h * s)
        };
        match self {
            Disc(p, r, c) => Disc(to(p), r * s, c),
            Ring(p, r, w, c) => Ring(to(p), r * s, w * s, c),
            Half(p, r, w, a, c) => Half(to(p), r * s, w * s, a, c),
            Line(a, b, w, c) => Line(to(a), to(b), w * s, c),
            Wedge(p, c) => Wedge(p.map(to), c),
            Diamond(p, r, c) => Diamond(to(p), r * s, c),
            Slab(r, c) => Slab(slab(r), c),
            Frame(r, w, c) => Frame(slab(r), w * s, c),
            Pill(r, k, c) => Pill(slab(r), k * s, c),
            Text(l, c) => Text(l.moved(at), c),
        }
    }
    /// 붓이 닿은 가장 먼 곳들. 자리 안에 있는지 시험이 본다.
    #[cfg(test)]
    pub fn reach(&self) -> Vec<Shape> {
        use Stroke::*;
        let slab = |r: &Rect| vec![Shape::Slab(*r)];
        match self {
            Disc(p, r, _) | Diamond(p, r, _) => vec![Shape::Disc(*p, *r)],
            Ring(p, r, w, _) | Half(p, r, w, ..) => vec![Shape::Disc(*p, r + w)],
            Line(a, b, w, _) => [a, b].map(|p| Shape::Disc(*p, w * 0.5)).to_vec(),
            Wedge(p, _) => p.map(|p| Shape::Disc(p, 0.)).to_vec(),
            Slab(r, _) | Frame(r, ..) | Pill(r, ..) => slab(r),
            Text(l, _) => slab(&l.rect()),
        }
    }
}
pub(super) struct Seat {
    pub item: Item,
    pub shape: Shape,
    pub ink: Vec<Stroke>,
}
#[derive(Default)]
pub struct Sheet {
    seats: Vec<Seat>,
}
/// 자리를 받은 붓.
pub(super) struct Brush<'a>(&'a mut Vec<Stroke>);
impl<'a> Brush<'a> {
    /// 자리 없이 원점에 그려 두었다가 다른 붓으로 옮길 그림.
    pub fn on(ink: &'a mut Vec<Stroke>) -> Self {
        Self(ink)
    }
    pub fn put(&mut self, s: Stroke) {
        self.0.push(s);
    }
    pub fn disc(&mut self, p: Vec2, r: f32, c: Color) {
        self.put(Stroke::Disc(p, r, c));
    }
    pub fn ring(&mut self, p: Vec2, r: f32, w: f32, c: Color) {
        self.put(Stroke::Ring(p, r, w, c));
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, w: f32, c: Color) {
        self.put(Stroke::Line(a, b, w, c));
    }
    pub fn diamond(&mut self, p: Vec2, r: f32, c: Color) {
        self.put(Stroke::Diamond(p, r, c));
    }
    pub fn wedge(&mut self, p: [Vec2; 3], c: Color) {
        self.put(Stroke::Wedge(p, c));
    }
}
impl Sheet {
    /// 자리를 받는다. 그리는 길은 이것뿐이다.
    pub(super) fn take(&mut self, item: Item, shape: Shape) -> Brush<'_> {
        self.seats.push(Seat {
            item,
            shape,
            ink: vec![],
        });
        Brush(&mut self.seats.last_mut().unwrap().ink)
    }
    pub(super) fn seats(&self) -> &[Seat] {
        &self.seats
    }
    /// 이미 앉은 것을 비켜 `want`에서 가장 가까운, 반지름 `r`인 빈 자리의 가운데. `room`을 벗어나지 않는다.
    /// 막은 것마다 밖으로 밀려나므로 `want`가 조금 움직이면 자리도 조금 움직인다.
    pub(super) fn free(&self, want: Vec2, r: f32, room: Rect) -> Option<Vec2> {
        const AIR: f32 = 2.;
        let hold = |p: Vec2| p.clamp(room.point(), room.point() + room.size());
        let worst = |p: Vec2| {
            let all = self.seats.iter().map(|s| s.shape);
            all.map(|s| (s.gap(Shape::Disc(p, r + AIR)), s))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .filter(|(gap, _)| *gap < -0.01)
        };
        let mut p = hold(want);
        for _ in 0..12 {
            let Some((gap, s)) = worst(p) else {
                return Some(p);
            };
            p = hold(p - s.away(p) * gap);
        }
        // 둘 사이에 끼었으면 둘레를 넓혀 가며 찾는다.
        let want = hold(want);
        (1..60).find_map(|ring| {
            let far = ring as f32 * 6.;
            (0..24)
                .map(|k| hold(want + Vec2::from_angle(k as f32 * 0.2618) * far))
                .find(|p| worst(*p).is_none())
        })
    }
    /// 서로 덮은 자리들. 시험은 비어 있는지 보고, 개발판은 붉은 테를 두른다.
    #[cfg(any(test, feature = "dev"))]
    pub(super) fn clashes(&self) -> Vec<(&Seat, &Seat)> {
        let all = self.seats.iter().enumerate();
        let pairs = all.flat_map(|(i, a)| self.seats[..i].iter().map(move |b| (b, a)));
        pairs
            .filter(|(a, b)| !a.item.may_meet(b.item) && a.shape.gap(b.shape) < -0.1)
            .collect()
    }
}

impl Sheet {
    /// 말하는 사람의 머리와 버튼 사이에 빈 자리가 있을 때만 말풍선을 내린다.
    pub(super) fn street_hint(&mut self, width: f32, at: Vec2, tail: bool, rail: bool) {
        let Some(n) = self.seats.iter().position(|s| s.item == Item::Hint) else {
            return;
        };
        let Shape::Slab(old) = self.seats[n].shape else {
            return;
        };
        if old.w > width - 80. || !(0. ..width).contains(&at.x) {
            return;
        }
        let x = (at.x - old.w * 0.5).clamp(40., width - old.w - 40.);
        let y = if rail { old.y } else { at.y - old.h - 12. };
        if y < 12. || y + old.h > 528. {
            return;
        }
        let area = |x: f32| {
            let h = old.h + if tail { 11. } else { 0. };
            Shape::Slab(Rect::new(x, y, old.w, h))
        };
        let clear = |x: &f32| {
            let mut others = self.seats.iter().filter(|s| s.item != Item::Hint);
            others.all(|s| area(*x).gap(s.shape) >= 4.)
        };
        // 버튼에 걸리면 머리 위에 꼬리가 남는 만큼만 옆으로 비킨다. 화면이 움직여도 위로 튀지 않는다.
        let slide = if tail { old.w * 0.5 - 22. } else { 0. };
        let spots = (0..=20).flat_map(|i| {
            let d = slide * i as f32 / 20.;
            [x - d, x + d].map(|x| x.clamp(40., width - old.w - 40.))
        });
        let Some(x) = spots.into_iter().find(clear) else {
            return;
        };
        let r = Rect::new(x, y, old.w, old.h);
        let area = area(x);
        let seat = &mut self.seats[n];
        seat.shape = area;
        let shift = r.point() - old.point();
        seat.ink = std::mem::take(&mut seat.ink)
            .into_iter()
            .map(|stroke| stroke.moved(shift, 1.))
            .collect();
        if rail {
            seat.ink.insert(0, Stroke::Slab(r, super::INK));
            seat.ink.push(Stroke::Frame(r, 2., super::BRASS));
        } else if tail {
            let base = vec2(at.x.clamp(x + 22., r.right() - 22.), r.bottom());
            seat.ink.push(Stroke::Wedge(
                [
                    base - vec2(10., 0.),
                    base + vec2(10., 0.),
                    base + vec2(0., 11.),
                ],
                super::INK,
            ));
        }
    }
}
