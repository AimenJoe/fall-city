//! 화면의 자리는 끝이 있다. 다 못 놓을 때 글을 버리지 않는 길: 굴리기, 다음 장, 옮기기.
use super::{alarm, extent, wrap_even, Line, Ruler, Type, DUST};
use macroquad::prelude::{vec2, Rect, Vec2};

/// `band`를 가로지르며 `blocks`를 비키는 가장 넓은 자리.
pub fn lane(band: Rect, blocks: &[Rect]) -> Rect {
    let mut walls: Vec<(f32, f32)> = blocks
        .iter()
        .filter(|b| b.y < band.bottom() && b.bottom() > band.y)
        .map(|b| (b.x, b.right()))
        .collect();
    walls.push((band.right(), f32::MAX));
    walls.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut from, mut best) = (band.x, (band.x, 0.));
    for (a, b) in walls {
        let wide = a.min(band.right()) - from;
        if wide > best.1 {
            best = (from, wide);
        }
        from = from.max(b);
    }
    Rect::new(best.0, band.y, best.1, band.h)
}
/// 놀이를 멈추지 않는 안내. 한 장이면 늘 보이고, 여러 장이면 시간을 두고 넘긴다.
#[derive(Clone, Debug)]
pub struct Caption {
    /// 글의 바탕. 장이 바뀌어도 크기가 같아 흔들리지 않는다.
    pub plate: Rect,
    /// 바탕의 오른쪽에 붙는 버튼 그림의 자리.
    pub tail: Rect,
    pub pages: Vec<Vec<Line>>,
    /// 자리가 글자 하나나 버튼 그림보다 좁아 넘쳤는가.
    #[cfg_attr(not(any(test, feature = "dev")), allow(dead_code))]
    pub spilled: bool,
}
/// 안내를 놓을 때 화면이 정하는 것.
#[derive(Clone, Copy, Debug)]
pub struct Told {
    pub ty: Type,
    /// 바탕의 가장자리와 글 사이.
    pub pad: Vec2,
    /// 오른쪽에 붙는 버튼 그림의 크기. 없으면 0.
    pub tail: Vec2,
    pub rows: usize,
    /// 되도록 이 자리에 글의 가운데를 맞춘다.
    pub mid: f32,
    /// 바탕이 이보다 좁아지지 않는다.
    pub least: f32,
}
/// 앞의 자리부터 보고 `rows`줄 안에 다 드는 첫 자리에 놓는다.
/// 어디에도 다 못 들면 가장 많이 드는 자리에 여러 장으로 나눈다.
pub fn caption(r: &dyn Ruler, s: &str, t: Told, lanes: &[Rect]) -> Caption {
    let high = t.ty.tall();
    let room = |l: &Rect| l.w - 2. * t.pad.x - t.tail.x;
    let fits = |l: &Rect| (((l.h - 2. * t.pad.y + DUST) / high).max(1.) as usize).min(t.rows);
    let best = lanes
        .iter()
        .max_by(|a, b| (room(a) * fits(a) as f32).total_cmp(&(room(b) * fits(b) as f32)))
        .copied()
        .unwrap_or_default();
    let (at, pages) = lanes
        .iter()
        .find_map(|l| {
            let lines = wrap_even(r, s, t.ty, room(l));
            (lines.len() <= fits(l)).then(|| (*l, vec![lines]))
        })
        .unwrap_or_else(|| {
            (
                best,
                pages(super::wrap(r, s, t.ty, room(&best)), fits(&best)),
            )
        });
    let text = pages.iter().fold(Vec2::ZERO, |a, p| a.max(extent(p)));
    let size = vec2(
        (text.x + 2. * t.pad.x).max(t.least.min(at.w - t.tail.x)),
        text.y + 2. * t.pad.y,
    );
    let x = (t.mid - size.x * 0.5)
        .min(at.right() - size.x - t.tail.x)
        .max(at.x);
    // 한 줄이든 두 줄이든 자리의 가운데 높이에 선다.
    let y = at.y + ((at.h - size.y) * 0.5).max(0.);
    let plate = Rect::new(x, y, size.x, size.y);
    let pages = pages
        .into_iter()
        .map(|p| {
            let top = plate.y + (plate.h - extent(&p).y) * 0.5;
            let put = |l: Line| {
                let by = vec2(x + (plate.w - l.rect().w) * 0.5, top);
                l.moved(by)
            };
            p.into_iter().map(put).collect()
        })
        .collect();
    let tail = Rect::new(
        plate.right(),
        plate.center().y - t.tail.y * 0.5,
        t.tail.x,
        t.tail.y,
    );
    let wide = plate.w + tail.w <= at.w + DUST && text.x + 2. * t.pad.x <= plate.w + DUST;
    let spilled = !wide || plate.h > at.h + DUST || t.tail.y > at.h + DUST;
    let out = Caption {
        plate,
        tail,
        pages,
        spilled,
    };
    alarm(spilled, &out.plate);
    out
}
/// 줄들을 `rows`줄씩 나눈다. 장마다 첫 줄이 맨 위에서 다시 시작한다.
pub fn pages(lines: Vec<Line>, rows: usize) -> Vec<Vec<Line>> {
    let page = |p: &[Line]| {
        let top = p[0].rect().y;
        p.iter()
            .map(|l| l.clone().moved(vec2(0., -top)))
            .collect::<Vec<_>>()
    };
    let out: Vec<_> = lines.chunks(rows.max(1)).map(page).collect();
    if out.is_empty() {
        return vec![vec![]];
    }
    out
}
/// `age`만큼 떠 있던 안내가 지금 보일 장. 장마다 `each`씩 보이고 다시 처음으로 돈다.
pub fn page_at(many: usize, age: f32, each: f32) -> usize {
    (age / each).max(0.) as usize % many.max(1)
}
/// 화면보다 긴 묶음을 굴리는 창.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Scroll {
    /// 창의 위 끝에 온 자리.
    pub at: f32,
}
impl Scroll {
    /// 끝까지 굴린 자리.
    pub fn end(view: f32, full: f32) -> f32 {
        (full - view).max(0.)
    }
    /// 손가락이나 휠로 `by`만큼. 끝을 넘지 않는다.
    pub fn by(&mut self, by: f32, view: f32, full: f32) {
        self.at = (self.at + by).clamp(0., Self::end(view, full));
    }
    /// 고른 칸이 보이게 가장 적게 굴린다. 칸이 창보다 길면 그 첫머리를 보인다.
    pub fn show(&mut self, item: Rect, view: f32, full: f32) {
        self.at = self.at.max(item.bottom() - view).min(item.y);
        self.by(0., view, full);
    }
    /// 위와 아래에 더 있는가.
    pub fn more(self, view: f32, full: f32) -> [bool; 2] {
        [self.at > DUST, self.at < Self::end(view, full) - DUST]
    }
    /// 창에 온전히 들었는가. 가장자리에 걸린 줄은 반만 보이느니 다음에 보인다.
    /// 창이 줄보다도 낮으면 첫머리라도 보인다.
    pub fn whole(self, r: Rect, view: f32) -> bool {
        let top = r.y >= self.at - DUST;
        top && (r.bottom() <= self.at + view + DUST || r.h > view && r.y < self.at + view)
    }
}
/// 자리를 찾아 준 이름.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Here(Rect),
    /// 둘레에 빈 곳이 없다. 부르는 쪽이 번호를 찍고 목록에 적는다.
    Listed,
}
/// 지도의 이름처럼 가리키는 곳이 있는 글들. 앞의 것부터 바라는 자리에서 가장 가까운 빈 곳에 놓는다.
/// `wishes`는 바라는 가운데와 크기, `blocks`는 가리면 안 되는 것들이다.
pub fn scatter(wishes: &[(Vec2, Vec2)], within: Rect, blocks: &[Rect], reach: f32) -> Vec<Place> {
    let mut taken = blocks.to_vec();
    let clash = |a: &Rect, b: &Rect| {
        a.x < b.right() - DUST
            && b.x < a.right() - DUST
            && a.y < b.bottom() - DUST
            && b.y < a.bottom() - DUST
    };
    let mut out = vec![];
    for &(wish, size) in wishes {
        let free = |mid: Vec2| {
            let r = Rect::new(mid.x - size.x * 0.5, mid.y - size.y * 0.5, size.x, size.y);
            let inside = r.x >= within.x - DUST
                && r.y >= within.y - DUST
                && r.right() <= within.right() + DUST
                && r.bottom() <= within.bottom() + DUST;
            (inside && !taken.iter().any(|b| clash(&r, b))).then_some(r)
        };
        // 가까운 고리부터 넓혀 간다. 같은 거리면 위와 아래가 먼저다.
        const TURNS: [f32; 16] = [
            0., 8., 1., 15., 2., 14., 7., 9., 3., 13., 6., 10., 4., 12., 5., 11.,
        ];
        let rings = (0..=(reach / 6.) as usize).map(|i| i as f32 * 6.);
        let spot = rings
            .flat_map(|d| TURNS.map(|k| (d, k)))
            .find_map(|(d, k)| {
                let a = k / 16. * std::f32::consts::TAU;
                free(wish + vec2(a.sin(), -a.cos()) * d)
            });
        out.push(match spot {
            Some(r) => {
                taken.push(r);
                Place::Here(r)
            }
            None => Place::Listed,
        });
    }
    out
}
