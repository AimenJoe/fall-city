//! 글과 그림의 묶음. 화면은 무엇이 무엇 곁에 있는지만 적고, 크기는 글이 정한다.
//! 묶음 안의 것은 서로 겹치지 않고 받은 폭을 넘지 않는다. 묶음이 묶음을 품어도 같다.
use super::{extent, narrowest, widest, wrap, wrap_even, Line, Ruler, Side, Type, DUST};
use macroquad::prelude::{vec2, Rect, Vec2};

/// `T`는 화면이 붙이는 꼬리표다. 색이나 누를 칸의 번호처럼 배치가 몰라도 되는 것을 담는다.
#[derive(Clone, Debug)]
pub enum Node<T> {
    Text {
        say: String,
        ty: Type,
        side: Side,
        tag: T,
    },
    /// 크기가 정해진 그림. 버튼 그림, 마름모, 스위치의 손잡이.
    Spot { size: Vec2, tag: T },
    /// 위에서 아래로.
    Column {
        gap: f32,
        side: Side,
        kids: Vec<Node<T>>,
    },
    /// 왼쪽에서 오른쪽으로 놓다가 자리가 모자라면 다음 줄로.
    Shelf {
        gap: Vec2,
        side: Side,
        kids: Vec<Node<T>>,
    },
    /// 앞의 작은 그림과 뒤의 글. 글이 줄을 바꿔도 그림 밑으로 들어가지 않는다.
    Hang {
        gap: f32,
        head: Box<Node<T>>,
        body: Box<Node<T>>,
    },
    /// 이름은 왼쪽, 값은 오른쪽 끝. 나란히 못 서면 값이 아래로 내려간다.
    Split {
        gap: f32,
        name: Box<Node<T>>,
        value: Box<Node<T>>,
    },
    /// 너비가 같은 칸들. 가장 긴 낱말이 드는 만큼만 나란히 선다.
    Grid {
        wide: f32,
        gap: Vec2,
        kids: Vec<Node<T>>,
    },
    /// 누르거나 바탕을 칠할 네모. 안의 것이 자라면 함께 자란다.
    Cell {
        least: Vec2,
        pad: Vec2,
        side: Side,
        tag: T,
        body: Box<Node<T>>,
    },
}
/// 자리가 정해진 묶음. 왼쪽 위가 (0, 0)이다.
#[derive(Clone, Debug)]
pub struct Laid<T> {
    pub size: Vec2,
    pub lines: Vec<(Line, T)>,
    /// 그림과 칸. 품은 칸이 안의 것보다 앞에 온다.
    pub spots: Vec<(Rect, T)>,
}
impl<T> Laid<T> {
    fn empty() -> Self {
        Self {
            size: Vec2::ZERO,
            lines: vec![],
            spots: vec![],
        }
    }
    /// `other`를 `at`에 놓는다.
    fn put(&mut self, other: Self, at: Vec2) {
        self.size = self.size.max(at + other.size);
        self.lines
            .extend(other.lines.into_iter().map(|(l, t)| (l.moved(at), t)));
        self.spots
            .extend(other.spots.into_iter().map(|(r, t)| (r.offset(at), t)));
    }
    pub fn moved(self, by: Vec2) -> Self {
        let mut out = Self::empty();
        out.put(self, by);
        out
    }
    /// 첫 줄의 가운데 높이. 앞에 붙는 그림이 여기에 맞춘다.
    fn brow(&self) -> f32 {
        self.lines
            .first()
            .map_or(self.size.y * 0.5, |(l, _)| l.rect().center().y)
    }
}
impl<T: Clone> Node<T> {
    pub fn text(say: impl Into<String>, ty: Type, tag: T) -> Self {
        Node::Text {
            say: say.into(),
            ty,
            side: Side::Left,
            tag,
        }
    }
    /// 줄을 바꾸지 않고 한 줄로 늘어놓을 때의 너비.
    pub fn natural(&self, r: &dyn Ruler) -> f32 {
        let most = |kids: &[Self]| kids.iter().map(|k| k.natural(r)).fold(0., f32::max);
        match self {
            Node::Text { say, ty, .. } => widest(r, say, *ty),
            Node::Spot { size, .. } => size.x,
            Node::Column { kids, .. } => most(kids),
            Node::Shelf { gap, kids, .. } => {
                let sum: f32 = kids.iter().map(|k| k.natural(r)).sum();
                sum + gap.x * kids.len().saturating_sub(1) as f32
            }
            Node::Hang { gap, head, body } => head.natural(r) + gap + body.natural(r),
            Node::Split { gap, name, value } => name.natural(r) + gap + value.natural(r),
            Node::Grid { wide, gap, kids } => {
                let n = kids.len() as f32;
                most(kids).max(*wide) * n + gap.x * (n - 1.).max(0.)
            }
            Node::Cell {
                least, pad, body, ..
            } => (body.natural(r) + 2. * pad.x).max(least.x),
        }
    }
    /// 낱말을 자르지 않고 줄일 수 있는 너비.
    pub fn narrow(&self, r: &dyn Ruler) -> f32 {
        let most = |kids: &[Self]| kids.iter().map(|k| k.narrow(r)).fold(0., f32::max);
        match self {
            Node::Text { say, ty, .. } => narrowest(r, say, *ty),
            Node::Spot { size, .. } => size.x,
            Node::Column { kids, .. } | Node::Shelf { kids, .. } | Node::Grid { kids, .. } => {
                most(kids)
            }
            // 나란히 못 서면 위아래로 놓는다.
            Node::Hang { head, body, .. } => head.narrow(r).max(body.narrow(r)),
            Node::Split { name, value, .. } => name.narrow(r).max(value.narrow(r)),
            Node::Cell {
                least, pad, body, ..
            } => (body.narrow(r) + 2. * pad.x).max(least.x),
        }
    }
}
/// `room` 폭에 놓는다. 아래로는 얼마든지 자란다. 화면보다 길면 `Scroll`로 굴린다.
pub fn lay<T: Clone>(node: &Node<T>, room: f32, r: &dyn Ruler) -> Laid<T> {
    let mut out = Laid::empty();
    match node {
        Node::Text { say, ty, side, tag } => {
            let lines = match side {
                Side::Left => wrap(r, say, *ty, room),
                _ => wrap_even(r, say, *ty, room),
            };
            out.size = extent(&lines);
            for l in lines {
                let by = side.shift(out.size.x - l.rect().w);
                out.lines.push((l.moved(vec2(by, 0.)), tag.clone()));
            }
        }
        Node::Spot { size, tag } => {
            out.size = *size;
            out.spots
                .push((Rect::new(0., 0., size.x, size.y), tag.clone()));
        }
        Node::Column { gap, side, kids } => {
            let kids: Vec<_> = kids.iter().map(|k| lay(k, room, r)).collect();
            stack(&mut out, kids, *gap, *side);
        }
        Node::Shelf { gap, side, kids } => {
            let kids: Vec<_> = kids
                .iter()
                .map(|k| lay(k, k.natural(r).min(room), r))
                .collect();
            let mut rows: Vec<Vec<Laid<T>>> = vec![];
            let mut x = 0.;
            for k in kids {
                match rows.last_mut() {
                    Some(row) if x + gap.x + k.size.x <= room + DUST => {
                        x += gap.x + k.size.x;
                        row.push(k);
                    }
                    _ => {
                        x = k.size.x;
                        rows.push(vec![k]);
                    }
                }
            }
            let rows = rows.into_iter().map(|row| abreast(row, gap.x)).collect();
            stack(&mut out, rows, gap.y, *side);
        }
        Node::Hang { gap, head, body } => {
            let first = lay(head, room, r);
            let rest = room - first.size.x - gap;
            if body.narrow(r) <= rest + DUST {
                let body = lay(body, rest, r);
                let (a, b) = (first.brow(), body.brow());
                let x = first.size.x + gap;
                out.put(first, vec2(0., (b - a).max(0.)));
                out.put(body, vec2(x, (a - b).max(0.)));
            } else {
                stack(&mut out, vec![first, lay(body, room, r)], *gap, Side::Left);
            }
        }
        Node::Split { gap, name, value } => {
            let value = lay(value, value.natural(r).min(room), r);
            let rest = room - value.size.x - gap;
            if name.narrow(r) <= rest + DUST {
                let name = lay(name, rest, r);
                let tall = name.size.y.max(value.size.y);
                let (a, b) = (name.size, value.size);
                out.put(name, vec2(0., (tall - a.y) * 0.5));
                out.put(value, vec2(room - b.x, (tall - b.y) * 0.5));
            } else {
                out.put(lay(name, room, r), Vec2::ZERO);
                let at = vec2(room - value.size.x, out.size.y + gap);
                out.put(value, at);
            }
        }
        Node::Grid { wide, gap, kids } => {
            let need = kids.iter().map(|k| k.narrow(r)).fold(*wide, f32::max);
            let many = ((room + gap.x + DUST) / (need + gap.x)).floor() as usize;
            let many = many.clamp(1, kids.len().max(1));
            let each = (room - gap.x * (many - 1) as f32) / many as f32;
            for row in kids.chunks(many) {
                let y = out.size.y + if out.size.y > 0. { gap.y } else { 0. };
                let tall = row.iter().map(|k| lay(k, each, r).size.y);
                let tall = tall.fold(0., f32::max);
                for (i, k) in row.iter().enumerate() {
                    let at = vec2(i as f32 * (each + gap.x), y);
                    out.put(stretch(k, each, tall, r), at);
                }
            }
        }
        Node::Cell { .. } => return stretch(node, room, 0., r),
    }
    out
}
/// 한 줄에 선 칸들의 높이를 맞춘다.
fn stretch<T: Clone>(node: &Node<T>, room: f32, tall: f32, r: &dyn Ruler) -> Laid<T> {
    let Node::Cell {
        least,
        pad,
        side,
        tag,
        body,
    } = node
    else {
        return lay(node, room, r);
    };
    let inner = room - 2. * pad.x;
    let body = lay(body, inner, r);
    let tall = (body.size.y + 2. * pad.y).max(least.y).max(tall);
    let mut out = Laid::empty();
    out.size = vec2(room, tall);
    out.spots.push((Rect::new(0., 0., room, tall), tag.clone()));
    let at = vec2(
        pad.x + side.shift(inner - body.size.x),
        (tall - body.size.y) * 0.5,
    );
    out.put(body, at);
    out
}
fn stack<T>(out: &mut Laid<T>, kids: Vec<Laid<T>>, gap: f32, side: Side) {
    let wide = kids.iter().map(|k| k.size.x).fold(0., f32::max);
    // 빈 글은 자리도 틈도 차지하지 않는다.
    for k in kids.into_iter().filter(|k| k.size.y > 0.) {
        let y = out.size.y + if out.size.y > 0. { gap } else { 0. };
        let x = side.shift(wide - k.size.x);
        out.put(k, vec2(x, y));
    }
}
fn abreast<T>(kids: Vec<Laid<T>>, gap: f32) -> Laid<T> {
    let tall = kids.iter().map(|k| k.size.y).fold(0., f32::max);
    let mut out = Laid::empty();
    let mut x = 0.;
    for k in kids {
        let (w, h) = (k.size.x, k.size.y);
        out.put(k, vec2(x, (tall - h) * 0.5));
        x += w + gap;
    }
    out
}
