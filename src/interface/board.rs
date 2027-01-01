//! 메뉴 화면마다 무엇이 어디에 놓이는가. 엔진을 부르지 않는 함수라 모든 화면을 시험이 돌며 본다.
//! 글은 `src/text`의 묶음으로만 놓는다. 그리는 쪽은 여기서 나온 줄과 네모만 읽는다.
use super::{
    letters::Grain,
    menu::{Go, Item},
    tells,
    town::{self, Label},
    whereat, Page, PLACES,
};
use crate::{
    combat::Weapon,
    hook::TILE,
    text::{Level, Node, Pad, Pane, Ruler, Scroll, Side, Type},
    words::{fill, Hands, Say, Words},
    world::World,
};
use macroquad::prelude::{vec2, Rect, Vec2};
use Page::*;
#[cfg(test)]
pub(super) mod tests;

/// 글의 색. 뜻이 같으면 같은 색을 쓴다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Tone {
    Cream,
    White,
    Pale,
    /// 덜 중요한 풀이.
    Faint,
    Ice,
    Brass,
    Ember,
    Lilac,
}
/// 놓인 것이 무엇인가. 그리는 쪽이 이것을 보고 색과 그림을 고른다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Part {
    /// 자리만 잡는 것.
    Blank,
    Say(Tone),
    Head,
    /// 멈춘 곳과 할 일의 바탕.
    Where,
    Dot(Tone, f32),
    Rule(Tone),
    /// 누를 칸과 그 이름.
    Row(usize),
    Name(usize),
    /// 이름 곁의 작은 글과 마름모.
    Beside(usize),
    Worn(usize),
    /// 두 값 가운데 하나. 칸의 번호와 몇째 값인지.
    Choice(usize, usize),
    Chosen(usize, usize),
    /// 칸들 밑의 한 줄.
    Aside,
    /// 버튼 그림. `usize::MAX`는 움직이기.
    Key(usize),
    /// 끝난 화면의 기술 칸과 그 안의 마름모와 이름.
    Chip(usize),
    Skill(usize),
    SkillName(usize),
    /// 그림 속 터치 버튼의 이름.
    Button(usize),
    /// 옛 방의 지도.
    Place(usize),
    PlaceName(usize),
    Short,
    /// 도시 지도의 풀이에 놓는 표시.
    Mark(Mark),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Mark {
    Here,
    Rung,
    Left,
    Next,
    Home,
    Gate,
    Been,
    /// 지도에 자리가 없어 번호로 적은 동네.
    Number,
}
/// 월드에서 메뉴가 읽는 것.
#[derive(Clone, PartialEq, Default, Debug)]
pub(super) struct News {
    pub book: super::journal::Book,
    pub station: bool,
    pub place: Say,
    pub goal: Say,
    pub open: bool,
    /// 옛 방의 지도를 볼 수 있는가.
    pub charted: bool,
    pub here: usize,
    pub seen: [bool; PLACES.len()],
    pub shortcut: bool,
    pub home: Say,
    pub cleared: bool,
    pub reward: bool,
    pub boss: bool,
    pub visited: u32,
    pub deaths: u32,
    pub skills: u32,
    /// 가 본 곳의 몫(백분율)과 종.
    pub share: u32,
    pub rung: u32,
    /// 종의 자리(칸).
    pub bells: Vec<Vec2>,
    /// 화살표가 가리키는, 아직 안 울린 종.
    pub next: Option<usize>,
    /// 도시에서 지금 선 칸.
    pub me: Option<Vec2>,
    /// 이름을 아는 동네.
    pub towns: [bool; 6],
}
impl News {
    pub fn of(w: &World, town: &town::Town, t: &Words) -> Self {
        let (reach, towns) = town.known();
        let r = &w.route;
        let here = PLACES.iter().position(|p| *p == r.room);
        let b = &w.player.body;
        let me = vec2(b.mid(), b.y + b.h * 0.5) / TILE;
        let mut seen = [false; PLACES.len()];
        for (s, p) in seen.iter_mut().zip(PLACES) {
            *s = w.visited & (1 << p as u16) != 0;
        }
        let book = super::journal::Book::of(w);
        Self {
            book,
            station: r.continuous
                && (r.chapter < crate::station::Chapter::Hook || (me.x < 85. && me.y < 74.)),
            place: whereat(w, r.room, t),
            goal: if book.pending() == Some(super::journal::Entry::Pickup) {
                t.opening[7]
            } else if r.continuous && r.room.open() {
                book.pending()
                    .or_else(|| book.latest())
                    .map_or("", |e| t.subjects[e.index()])
            } else {
                tells::goal(w, t)
            },
            open: r.room.open(),
            charted: here.is_some(),
            here: here.unwrap_or(0),
            seen,
            shortcut: r.shortcut,
            home: super::place_name(r.checkpoint, t),
            cleared: w.cleared,
            reward: r.reward,
            boss: r.boss,
            visited: w.visited.count_ones(),
            deaths: r.deaths,
            skills: w.fight.seen,
            share: (r.trail.count() as f32 / reach as f32 * 100.).round() as u32,
            rung: r.rang.count_ones(),
            bells: w.line.bells.iter().map(|b| b.at / TILE).collect(),
            next: (0..w.line.bells.len())
                .find(|&i| r.rang & (1 << i) == 0 && town.next == Some(w.line.bells[i].at)),
            me: r.room.open().then_some(me),
            towns,
        }
    }
}
/// 화면 하나를 놓는 데 드는 모든 것. 이것이 같으면 자리도 같다.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Facts {
    pub words: &'static Words,
    pub page: Page,
    pub items: Vec<Item>,
    pub focus: usize,
    pub width: f32,
    pub left: f32,
    pub right: f32,
    pub grain: Grain,
    pub touch: bool,
    pub pad: bool,
    pub practice: bool,
    /// 첫 화면에서 열었는가.
    pub titled: bool,
    pub resume: Option<Say>,
    pub weapon: Weapon,
    pub aside: Say,
    /// 도시 지도의 크기(칸).
    pub town: Vec2,
    /// 터치 버튼의 자리와 반지름과 하는 일.
    pub keys: Vec<(Vec2, f32, usize)>,
    pub build: &'static str,
    pub news: News,
}
impl Facts {
    pub fn held(&self, h: Hands) -> Say {
        match (self.touch, self.pad) {
            (true, _) => h[0],
            (_, true) => h[1],
            _ => h[2],
        }
    }
    fn wide(&self) -> f32 {
        self.right - self.left
    }
    fn go(&self) -> Option<Go> {
        self.items.get(self.focus).map(|i| i.0)
    }
}
/// 놓인 화면.
pub(super) struct Board {
    pub head: Option<Pane<Part>>,
    /// 제목 뒤의 장식 줄. 오른쪽에 글이 있으면 그 앞에서 끝난다.
    pub rule: Option<Rect>,
    /// 가운데. 길면 굴러간다.
    pub body: Pane<Part>,
    /// 늘 보이는 아래쪽.
    pub foot: Option<Pane<Part>>,
    /// 도시 지도의 풀이나 무기의 쓰임. 길면 따로 굴러간다.
    pub side: Option<Pane<Part>>,
    /// 첫 화면 구석의 판 번호.
    pub stamp: Option<Pane<Part>>,
    /// 도시 지도를 그릴 네모와, 그 안에 이름을 못 놓아 풀이에 적은 동네.
    pub map: Rect,
    pub listed: Vec<usize>,
    /// 터치 버튼의 자리를 보이는 그림과 그 안의 글.
    pub sketch: Option<Sketch>,
    /// 왼쪽 칸들의 너비.
    pub column: f32,
}
/// 버튼의 이름을 다 못 놓으면 이름 대신 버튼 그림을 그린다.
pub(super) struct Sketch {
    pub frame: Rect,
    pub title: Pane<Part>,
    pub names: Option<Vec<Pane<Part>>>,
}
/// 굴러갈 수 있는 두 창. 저마다 굴린 자리를 따로 기억한다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Well {
    Body,
    Side,
}
impl Board {
    pub fn panes(&self) -> impl Iterator<Item = (Option<Well>, &Pane<Part>)> {
        [
            (None, self.head.as_ref()),
            (Some(Well::Body), Some(&self.body)),
            (Some(Well::Side), self.side.as_ref()),
            (None, self.foot.as_ref()),
            (None, self.stamp.as_ref()),
        ]
        .into_iter()
        .filter_map(|(w, p)| Some((w, p?)))
    }
    pub fn well(&self, w: Well) -> Option<&Pane<Part>> {
        let pane = match w {
            Well::Body => Some(&self.body),
            Well::Side => self.side.as_ref(),
        };
        pane.filter(|p| p.rolls())
    }
    /// 누를 칸이 화면의 어디인가. `rolls`는 두 창이 굴러간 자리다.
    pub fn rows(&self, rolls: [Scroll; 2]) -> Vec<Rect> {
        let mut out = vec![];
        for (well, pane) in self.panes() {
            let at = match well {
                Some(w) if pane.rolls() => rolls[w as usize].at,
                _ => 0.,
            };
            let by = pane.window().point() - vec2(0., at);
            for (r, part) in pane.within() {
                if let Part::Row(i) = part {
                    out.push((*i, r.offset(by)));
                }
            }
        }
        out.sort_by_key(|r| r.0);
        out.into_iter().map(|r| r.1).collect()
    }
    /// 글과 칸과 그림이 차지한 곳.
    pub fn taken(&self, rolls: [Scroll; 2]) -> Vec<Rect> {
        let mut all = self.rows(rolls);
        for (well, pane) in self.panes() {
            let roll = well.map_or(Scroll::default(), |w| rolls[w as usize]);
            all.extend(pane.lines(roll).map(|(l, _)| l.rect()));
        }
        all.extend(self.sketch.as_ref().map(|s| s.frame));
        all.push(self.map);
        all
    }
    /// 칸이 굴러가는 창 안에 있으면 그 창 안에서의 자리.
    pub fn inner(&self, row: usize) -> Option<(&Pane<Part>, Rect)> {
        let pane = self.well(Well::Body)?;
        let found = pane.within().iter().find(|s| s.1 == Part::Row(row))?;
        Some((pane, found.0))
    }
}
/// 화면의 위아래에서 비워 두는 끝.
const TOP: f32 = 12.;
const LOW: f32 = 528.;
/// 제목의 가운데 높이.
const BROW: f32 = 58.;

/// 글을 묶음으로 엮는다.
pub(super) struct Loom<'a> {
    pub ruler: &'a dyn Ruler,
    pub words: &'static Words,
    /// 지나간 글. 시험이 화면에서 사라진 글이 없는지 본다.
    #[cfg(test)]
    pub said: Option<&'a std::cell::RefCell<std::collections::BTreeSet<String>>>,
}
pub(super) type Knot = Node<Part>;
impl Loom<'_> {
    pub fn say(&self, s: &str) -> String {
        #[cfg(test)]
        if let Some(said) = self.said {
            said.borrow_mut().insert(s.into());
        }
        s.into()
    }
    pub fn text(&self, s: &str, ty: Type, part: Part) -> Knot {
        Node::text(self.say(s), ty, part)
    }
    fn middle(&self, s: &str, ty: Type, tone: Tone) -> Knot {
        Node::Text {
            say: self.say(s),
            ty,
            side: Side::Middle,
            tag: Part::Say(tone),
        }
    }
    fn body(&self, s: &str, size: u16, tone: Tone) -> Knot {
        self.text(s, Type::body(size), Part::Say(tone))
    }
    fn serif(&self, s: &str, size: u16, tone: Tone) -> Knot {
        self.text(s, Type::serif(size), Part::Say(tone))
    }
}
fn spot(w: f32, h: f32, tag: Part) -> Knot {
    Node::Spot {
        size: vec2(w, h),
        tag,
    }
}
fn gap(h: f32) -> Knot {
    spot(1., h, Part::Blank)
}
fn column(side: Side, gap: f32, kids: Vec<Knot>) -> Knot {
    Node::Column { gap, side, kids }
}
fn shelf(side: Side, gap: Vec2, kids: Vec<Knot>) -> Knot {
    Node::Shelf { gap, side, kids }
}
fn hang(gap: f32, level: Level, head: Knot, body: Knot) -> Knot {
    Node::Hang {
        gap,
        level,
        head: Box::new(head),
        body: Box::new(body),
    }
}
fn split(gap: f32, name: Knot, value: Knot) -> Knot {
    Node::Split {
        gap,
        name: Box::new(name),
        value: Box::new(value),
    }
}
fn cell(least: Vec2, pad: Pad, side: Side, tag: Part, body: Knot) -> Knot {
    Node::Cell {
        least,
        pad,
        side,
        tag,
        body: Box::new(body),
    }
}
/// 앞에 작은 마름모가 붙는 글.
fn dotted(tone: Tone, r: f32, gap: f32, body: Knot) -> Knot {
    let dot = spot(r * 2., r * 2., Part::Dot(tone, r));
    hang(gap, Level::First, dot, body)
}

pub(super) fn compose(f: &Facts, m: &Loom) -> Board {
    let head = heading(f, m);
    let under = head.as_ref().map_or(0., |h| h.window().bottom() + 8.);
    let mut out = Board {
        rule: head.as_ref().and_then(|h| rule(f, h)),
        head,
        body: Pane::whole(&column(Side::Left, 0., vec![]), Vec2::ZERO, 0., m.ruler),
        foot: None,
        side: None,
        stamp: None,
        map: Rect::default(),
        listed: vec![],
        sketch: None,
        column: 0.,
    };
    let from = |y: f32| y.max(under);
    match f.page {
        Title | Pause | Settings | Armory => {
            let top = from(match f.page {
                Title => 248.,
                Settings => 104.,
                _ => 96.,
            });
            let (node, column) = rungs(f, m);
            out.column = column;
            let mut wide = f.wide();
            if f.page == Title {
                let stamp = stamp(f, m);
                wide = stamp.window().x - 20. - f.left;
                out.stamp = Some(stamp);
            }
            if f.page == Armory {
                wide = column;
                let x = f.left + column + 62.;
                let window = Rect::new(x, top, f.right - x, LOW - top);
                out.side = Some(Pane::new(&lesson(f, m, window.w), window, m.ruler));
            }
            let window = Rect::new(f.left, top, wide, LOW - top);
            out.body = Pane::new(&node, window, m.ruler);
            if f.page == Settings && f.touch {
                out.sketch = sketch(f, m, column, top + 8.);
            }
        }
        Guide => {
            let foot = footing(f, m);
            let top = from(97.);
            let window = Rect::new(f.left + 8., top, f.wide() - 8., foot.window().y - 6. - top);
            out.body = Pane::new(&manual(f, m), window, m.ruler);
            out.foot = Some(foot);
        }
        Map if f.news.book.page.is_some() => {
            let foot = footing(f, m);
            let top = from(100.);
            let height = foot.window().y - top - 18.;
            let t = f.words;
            let book = f.news.book;
            let entry = book.current().unwrap();
            let tag = usize::from(entry.done());
            let ink = if entry.done() { Tone::Ice } else { Tone::Brass };
            let count = format!("{:02}  /  {:02}", book.page.unwrap() + 1, book.len());
            let node = column(
                Side::Left,
                14.,
                vec![
                    hang(
                        20.,
                        Level::Middle,
                        m.body(&count, 21, Tone::Pale),
                        m.body(t.filing[tag], 23, ink),
                    ),
                    m.serif(t.subjects[entry.index()], 32, Tone::Cream),
                    spot(94., 2., Part::Rule(ink)),
                    m.body(&book.caption(entry, t), 26, Tone::White),
                ],
            );
            let width = (f.wide() * 0.5).min(500.);
            let area = Rect::new(f.right - width, top, width, height);
            out.side = Some(Pane::new(&node, area, m.ruler));
            out.map = Rect::new(f.left, top, area.x - f.left - 32., height);
            out.foot = Some(foot);
        }
        Map if f.news.open => {
            let foot = footing(f, m);
            // 이름을 지도에 다 못 놓으면 풀이에 적는데, 풀이가 길어지면 지도가 준다. 더 적을 것이 없을 때까지 다시 놓는다.
            loop {
                let (legend, map) = legend(f, m, &out.listed, from(92.), foot.window().y);
                (out.side, out.map) = (Some(legend), map);
                let labels = town::labels(f, m, map, None);
                let lost = labels.iter().filter_map(|(i, l)| match l {
                    Label::Here(_) => None,
                    Label::Listed(_) => Some(*i),
                });
                let old = out.listed.len();
                let lost: Vec<_> = lost.filter(|i| !out.listed.contains(i)).collect();
                out.listed.extend(lost);
                if out.listed.len() == old {
                    break;
                }
            }
            out.foot = Some(foot);
        }
        Map => {
            let foot = footing(f, m);
            let top = from(96.);
            let wide = f.wide().min(810.);
            // 좁으면 양 끝의 안쪽으로 들어온다.
            let x = (f.width * 0.5 - wide * 0.5).min(f.right - wide).max(f.left);
            let window = Rect::new(x, top, wide, foot.window().y - 6. - top);
            out.body = Pane::new(&chart(f, m, wide), window, m.ruler);
            out.foot = Some(foot);
        }
        Lab => {
            let window = Rect::new(f.width * 0.5 - 308., from(112.), 616., LOW - from(112.));
            out.body = Pane::new(&plates(f, m, 22), window, m.ruler);
        }
        Confirm => out.body = center(f, m, &question(f, m), 122.8),
        End => out.body = center(f, m, &results(f, m), 46.8),
        Play => {}
    }
    out.body = hem(out.body);
    if f.page == Armory {
        out.side = out.side.map(hem);
    }
    out
}
/// 굴러가는 창은 밑을 조금 비운다. 더 있다는 꺾쇠가 글을 가리지 않고 거기에 선다.
fn hem(pane: Pane<Part>) -> Pane<Part> {
    let tall = pane.window().h;
    if pane.rolls() && tall > HEM {
        pane.cut(tall - HEM)
    } else {
        pane
    }
}
pub(super) const HEM: f32 = 10.;
/// 가운데에 모은 화면. 길어지면 위로 자라고, 화면을 넘으면 굴러간다.
fn center(f: &Facts, m: &Loom, node: &Knot, top: f32) -> Pane<Part> {
    let all = cell(
        Vec2::ZERO,
        Pad::default(),
        Side::Middle,
        Part::Blank,
        node.clone(),
    );
    // 노치가 한쪽만 가려도 화면의 한가운데에 선다.
    let x = f.left.max(f.width - f.right);
    let pane = Pane::whole(&all, vec2(x, 0.), f.width - 2. * x, m.ruler);
    let y = top.min(LOW - pane.size().y).max(TOP);
    pane.moved(vec2(0., y)).cut(LOW - y)
}
fn title(f: &Facts) -> Say {
    let t = f.words;
    match f.page {
        Map if f.news.book.page.is_some() => t.notebook,
        Map => t.city_map,
        Settings => t.settings,
        Armory => t.armory,
        Guide => t.guide,
        Lab => t.lab,
        Confirm => t.sure,
        End if f.news.cleared && f.practice => t.drilled,
        End if f.news.cleared => t.done,
        End => t.fallen,
        _ => t.paused,
    }
}
/// 왼쪽 위의 제목과, 그 오른쪽 끝의 있는 곳과 할 일.
fn heading(f: &Facts, m: &Loom) -> Option<Pane<Part>> {
    let t = f.words;
    if matches!(f.page, Title | Confirm | End | Play) {
        return None;
    }
    let name = m.text(title(f), Type::serif(38), Part::Head);
    let mut told = vec![];
    let unsaved = t.unsaved;
    if f.practice && matches!(f.page, Map | Guide) {
        told.push(m.body(unsaved, 18, Tone::Lilac));
    }
    if f.page == Pause {
        // 연습에는 할 일이 없다. 그 자리에서 저장하지 않는다고 알린다.
        let (place, goal, tone) = if f.practice {
            (t.lab, unsaved, Tone::Lilac)
        } else {
            (f.news.place, f.news.goal, Tone::Ice)
        };
        let mut kids = vec![m.serif(place, 27, Tone::Cream)];
        if !goal.is_empty() {
            kids.push(dotted(tone, 5., 13., m.body(goal, 20, tone)));
        }
        let pad = Pad {
            left: 0.,
            right: 16.,
            y: 2.6,
        };
        let line = shelf(Side::Right, vec2(13., 0.), kids);
        told.push(cell(vec2(0., 42.), pad, Side::Right, Part::Where, line));
    }
    let node = if told.is_empty() {
        name
    } else {
        split(30., name, column(Side::Right, 2., told))
    };
    let pane = Pane::whole(&node, vec2(f.left, 0.), f.wide(), m.ruler);
    let y = (BROW - pane.size().y * 0.5).max(TOP);
    Some(pane.moved(vec2(0., y)))
}
fn rule(f: &Facts, head: &Pane<Part>) -> Option<Rect> {
    let still = Scroll::default();
    let (mut names, mut end) = (vec![], f.right);
    for (l, part) in head.lines(still) {
        match part {
            Part::Head => names.push(l.rect()),
            _ => end = end.min(l.rect().x - 40.),
        }
    }
    let [name] = names[..] else { return None };
    let x = name.right() + 22.;
    (end > x + 8.).then(|| Rect::new(x, name.center().y, (end - x).min(190.), 1.6))
}
/// 줄에 매달린 칸 하나. 고르면 오른쪽으로 조금 나가므로 그만큼 비운다.
fn rung(f: &Facts, m: &Loom, i: usize, least: Vec2, size: u16) -> Knot {
    let t = f.words;
    let (go, name, _) = f.items[i];
    let name = m.text(name, Type::serif(size), Part::Name(i));
    let mut right = 16.;
    let body = match go {
        Go::On if f.page == Title && f.resume.is_some() => {
            let place = f.resume.unwrap_or_default();
            let place = m.text(place, Type::body(20), Part::Beside(i));
            shelf(Side::Left, vec2(18., 0.), vec![name, place])
        }
        Go::Arm(w) if w == f.weapon => {
            right = 44.;
            let mark = spot(14., 14., Part::Worn(i));
            let worn = m.text(t.worn, Type::body(20), Part::Beside(i));
            split(14., name, hang(7., Level::First, mark, worn))
        }
        Go::Side | Go::Size | Go::Sound | Go::Tips => {
            right = 88.;
            let two = match go {
                Go::Side => f.words.sides,
                Go::Size => f.words.sizes,
                _ => f.words.off_on,
            };
            split(20., name, choice(m, i, two))
        }
        #[cfg(feature = "dev")]
        Go::Longer => {
            right = 88.;
            split(20., name, choice(m, i, f.words.off_on))
        }
        _ => name,
    };
    let pad = Pad {
        left: 34.,
        right,
        y: 8.,
    };
    cell(least, pad, Side::Left, Part::Row(i), body)
}
/// 나란한 두 값. 너비를 맞추고, 둘이 못 서면 위아래로 놓인다.
fn choice(m: &Loom, i: usize, two: [&str; 2]) -> Knot {
    let text = |k: usize| m.text(two[k], Type::body(19), Part::Chosen(i, k));
    let most = (0..2).map(|k| text(k).natural(m.ruler)).fold(0., f32::max);
    let seg = |k: usize| {
        let least = vec2((most + 16.).max(66.), 36.);
        let part = Part::Choice(i, k);
        cell(least, Pad::even(8., 4.), Side::Middle, part, text(k))
    };
    shelf(Side::Right, Vec2::ZERO, vec![seg(0), seg(1)])
}
/// 왼쪽의 칸들과, 그 오른쪽이나 아래에 붙는 글. 칸의 너비도 함께 돌려준다.
fn rungs(f: &Facts, m: &Loom) -> (Knot, f32) {
    let (least, most, pitch, spare) = match f.page {
        Title => (330., 470., 60., 8.),
        Pause => (330., 470., 60., 18.),
        Armory => (330., 380., 62., 0.),
        _ => (560., f.wide(), 66., 0.),
    };
    let first = matches!(f.page, Title | Pause);
    let row = |i: usize, wide: f32| {
        let (tall, size) = if first && i == 0 {
            (68., 32)
        } else {
            (pitch, 25)
        };
        rung(f, m, i, vec2(wide, tall), size)
    };
    let (feet, main): (Vec<usize>, Vec<usize>) = (0..f.items.len()).partition(|&i| f.items[i].2);
    let widest = main.iter().map(|&i| row(i, least).natural(m.ruler));
    let wide = widest.fold(least, f32::max).min(most).min(f.wide());
    let main = main.iter().map(|&i| row(i, wide)).collect();
    let mut list = vec![narrow(column(Side::Left, 0., main), wide)];
    if !feet.is_empty() {
        // 나란한 두 칸 사이는 눌러도 아무 일이 없는 틈이다.
        let foot = feet.iter().map(|&i| rung(f, m, i, vec2(150., 60.), 21));
        list.push(gap(spare));
        list.push(shelf(Side::Left, vec2(14., 0.), foot.collect()));
    }
    if first {
        let pad = Pad {
            left: 34.,
            ..Default::default()
        };
        let note = m.text(f.aside, Type::body(18), Part::Aside);
        list.push(gap(6.));
        list.push(cell(Vec2::ZERO, pad, Side::Left, Part::Blank, note));
    }
    (column(Side::Left, 0., list), wide)
}
fn stamp(f: &Facts, m: &Loom) -> Pane<Part> {
    let node = m.body(f.build, 18, Tone::Pale);
    let wide = node.natural(m.ruler);
    let pane = Pane::whole(&node, Vec2::ZERO, wide, m.ruler);
    let at = vec2(f.right - wide, 520. - pane.size().y * 0.5);
    pane.moved(at)
}
/// 버튼 자리를 바꾸는 설정은 말보다 그림이 빠르다.
fn sketch(f: &Facts, m: &Loom, column: f32, top: f32) -> Option<Sketch> {
    let t = f.words;
    let frame = Rect::new(f.right - 300., top, 300., 540. * SMALL);
    // 칸에서 켜고 끄는 값이 끝나는 자리.
    if frame.x < f.left + column - 70. {
        return None;
    }
    let put = |s: &str, tag, mid: Vec2| {
        let node = m.text(s, Type::body(18), tag);
        let pane = Pane::whole(&node, Vec2::ZERO, node.natural(m.ruler), m.ruler);
        let at = mid - pane.size() * 0.5;
        pane.moved(at)
    };
    let say = Part::Say(Tone::Pale);
    let title = put(t.pads, say, vec2(frame.center().x, frame.y + 20.));
    let names = f.keys.iter().map(|&(p, _, act)| {
        let at = small_at(f.width, frame, p);
        put(f.words.buttons[act], Part::Button(act), at)
    });
    let names: Vec<_> = names.collect();
    let all: Vec<Rect> = names.iter().chain([&title]).map(|p| p.window()).collect();
    let fits = |i: usize| {
        let r = all[i];
        // 동그라미 밖으로 나온 이름은 어느 버튼의 것인지 헷갈린다.
        let ring = r.w <= 2. * f.keys[i].1 * SMALL;
        let inside = r.x > frame.x + 4. && r.right() < frame.right() - 4.;
        ring && inside && all[..i].iter().all(|q| !r.overlaps(q))
    };
    let fits = title.window().w < frame.w - 12. && (0..names.len()).all(fits);
    let free = names.iter().all(|n| !n.window().overlaps(&title.window()));
    Some(Sketch {
        frame,
        names: (fits && free).then_some(names),
        title,
    })
}
/// 그림의 배율.
pub(super) const SMALL: f32 = 0.5;
/// 놀이 화면의 `p`가 그림의 어디인가.
pub(super) fn small_at(width: f32, frame: Rect, p: Vec2) -> Vec2 {
    vec2(
        frame.right() - (width - p.x) * SMALL,
        frame.bottom() - (540. - p.y) * SMALL,
    )
}
/// 고른 무기의 쓰임.
fn lesson(f: &Facts, m: &Loom, wide: f32) -> Knot {
    let pick = match f.go() {
        Some(Go::Arm(w)) => w,
        _ => f.weapon,
    };
    let t = f.words;
    let [name, text] = t.styles[pick as usize];
    // 망치는 공중 한 번에 날린다. 검과 창은 세 번 이어진다.
    let chase = f.held(t.chases[usize::from(pick != Weapon::Hammer)]);
    // 먼저 익힐 셋만 크게 둔다. 이 게임의 가운데인 갈고리가 맨 앞이다.
    // 이름은 싸울 때 뜨는 기술 이름이고, 갈고리의 설명은 놀이 중의 안내와 같은 말이다.
    let big = [(t.tow, t.try_tow), (t.chase, chase), (t.skills[3], t.parry)];
    let big = big.map(|(name, how)| {
        let two = vec![m.serif(name, 25, Tone::Cream), m.body(how, 20, Tone::White)];
        dotted(Tone::Brass, 6., 14., column(Side::Left, 0., two))
    });
    let small = [
        (t.skills[5], f.held(t.grip)),
        (t.skills[6], t.toss),
        (t.skills[7], t.crash),
        (t.skills[2], f.held(t.bounce)),
        (t.riposte, t.riposte_how),
    ];
    // 이름의 너비를 맞춰 풀이가 한 줄로 선다.
    let label = |s: &str| m.body(s, 18, Tone::Pale);
    let names = small.iter().map(|s| label(s.0).natural(m.ruler));
    let names = names.fold(118., f32::max).min(170.);
    let small = small.map(|(name, how)| {
        let pad = Pad {
            left: 26.,
            ..Default::default()
        };
        let name = cell(
            vec2(26. + names, 0.),
            pad,
            Side::Left,
            Part::Blank,
            label(name),
        );
        hang(12., Level::First, name, m.body(how, 18, Tone::Faint))
    });
    let [tow, launch, parry] = big;
    column(
        Side::Left,
        0.,
        vec![
            gap(5.),
            m.serif(name, 28, Tone::Brass),
            gap(1.),
            m.body(text, 20, Tone::White),
            gap(6.),
            spot(wide.min(400.), 1.6, Part::Rule(Tone::Brass)),
            gap(6.),
            m.body(t.first, 18, Tone::Brass),
            tow,
            launch,
            parry,
            gap(4.),
            spot(wide.min(400.), 1.2, Part::Rule(Tone::Pale)),
            gap(6.),
            column(Side::Left, 1., small.into()),
        ],
    )
}
/// 맨 아래에 늘 보이는 칸들.
fn footing(f: &Facts, m: &Loom) -> Pane<Part> {
    let journal = f.page == Page::Map && f.news.book.page.is_some();
    let width = if f.page == Page::Map && (f.items.len() == 3 || journal) {
        ((f.wide() - 106.) / 3.).min(330.)
    } else {
        330.
    };
    let mut rows: Vec<_> = (0..f.items.len())
        .map(|i| rung(f, m, i, vec2(width, 62.), 25))
        .collect();
    // 신고가 없는 장에서도 같은 자리에 앞장·뒷장을 둔다. 빈 자리는 입력을 받지 않는다.
    if journal && rows.len() == 3 {
        rows.push(spot(width, 62., Part::Blank));
    }
    let node = shelf(Side::Left, vec2(50., 4.), rows);
    let available = if journal {
        f.wide().min(width * 3. + 106.)
    } else {
        f.wide()
    };
    let pane = Pane::whole(&node, vec2(f.left, 0.), available, m.ruler);
    let y = 514. - pane.size().y;
    pane.moved(vec2(0., y))
}
/// 조작 안내.
fn manual(f: &Facts, m: &Loom) -> Knot {
    let t = f.words;
    let button = |i: usize| (i, t.buttons[i], f.held(t.button_how[i]));
    let keys = [
        (usize::MAX, t.walk, f.held(t.walk_how)),
        button(1),
        button(0),
        button(2),
        button(4),
        button(3),
    ];
    let keys = keys.map(|(act, name, how)| {
        let two = vec![m.serif(name, 22, Tone::Cream), m.body(how, 19, Tone::Ice)];
        let icon = spot(48., 48., Part::Key(act));
        hang(14., Level::Middle, icon, column(Side::Left, 0., two))
    });
    let tips = t
        .manual
        .map(|s| dotted(Tone::Brass, 4., 13., m.body(s, 21, Tone::White)));
    let half = ((f.wide() - 8.) * 0.5).min(440.);
    let grid = Node::Grid {
        wide: 300.,
        gap: vec2(0., 2.2),
        kids: keys.into(),
    };
    column(
        Side::Left,
        0.,
        vec![
            // 넓은 화면에서도 두 줄이 너무 벌어지지 않게 묶는다.
            narrow(grid, half * 2.),
            gap(12.),
            spot(half * 1.8, 1.6, Part::Rule(Tone::Brass)),
            gap(7.),
            column(Side::Left, 0.4, tips.into()),
        ],
    )
}
/// 받은 폭이 넓어도 `wide`까지만 쓴다.
fn narrow(body: Knot, wide: f32) -> Knot {
    Node::Within {
        wide,
        body: Box::new(body),
    }
}
/// 도시 지도의 풀이와, 그것이 비워 준 지도의 네모.
fn legend(f: &Facts, m: &Loom, listed: &[usize], top: f32, low: f32) -> (Pane<Part>, Rect) {
    let t = f.words;
    let n = &f.news;
    let mut all = vec![
        (Mark::Here, t.here.to_string()),
        (Mark::Rung, fill(t.rung, &[&n.rung, &n.bells.len()])),
        (Mark::Left, t.left.into()),
        (Mark::Next, t.next.into()),
        (Mark::Home, t.home.into()),
        (Mark::Gate, t.gate.into()),
        (Mark::Been, fill(t.been, &[&n.share])),
    ];
    all.retain(|(mark, _)| *mark != Mark::Next || n.next.is_some());
    if n.station {
        all.retain(|(mark, _)| *mark == Mark::Here || (*mark == Mark::Home && n.rung > 0));
    }
    let names = listed.iter().map(|&i| t.towns[i].to_string());
    all.extend(names.map(|s| (Mark::Number, s)));
    let first = all.len() - listed.len();
    let kids = all.into_iter().enumerate().map(|(i, (mark, s))| {
        let icon = match mark {
            Mark::Number => numbered(i - first),
            // 고리가 글에 닿지 않게.
            Mark::Home | Mark::Next => spot(32., 20., Part::Mark(mark)),
            _ => spot(20., 20., Part::Mark(mark)),
        };
        hang(11., Level::First, icon, m.body(&s, 23, Tone::White))
    });
    let mut kids: Vec<_> = kids.collect();
    if let Some(entry) = n.book.pending() {
        kids.push(dotted(
            Tone::Brass,
            5.,
            12.,
            m.body(t.subjects[entry.index()], 23, Tone::Brass),
        ));
    }
    let node = shelf(Side::Right, vec2(17., 0.), kids);
    let wide = Pane::whole(&node, Vec2::ZERO, f.wide(), m.ruler).size().x;
    let pane = Pane::whole(&node, Vec2::ZERO, wide, m.ruler);
    // 풀이가 길어지면 지도가 줄고, 지도가 너무 작아지면 풀이가 굴러간다.
    const LEAST: f32 = 150.;
    let tall = pane.size().y.min(low - 20. - top - LEAST).max(32.);
    let y = low - 12.3 - tall;
    let x = f.right - pane.size().x;
    let whole = f.town;
    let s = (f.wide() / whole.x).min((y - 8.4 - top) / whole.y).max(0.);
    let size = whole * s;
    let map = Rect::new(f.width * 0.5 - size.x * 0.5, top, size.x, size.y);
    (pane.moved(vec2(x, y)).cut(tall), map)
}
/// 지도와 풀이를 잇는 번호.
pub(super) fn numbered(i: usize) -> Knot {
    let n = Node::Text {
        say: (i + 1).to_string(),
        ty: Type::body(18),
        side: Side::Middle,
        tag: Part::Say(Tone::Cream),
    };
    let part = Part::Mark(Mark::Number);
    cell(vec2(26., 26.), Pad::even(3., 0.), Side::Middle, part, n)
}
/// 윗줄의 방에서 첫 방으로 내려오는 선. 두 칸의 가장자리에 닿는다.
pub(super) fn drop(from: Rect, to: Rect) -> (Vec2, Vec2) {
    let mid = to.center().x;
    let x = mid.clamp(from.x + 8., from.right() - 8.);
    (vec2(x, from.bottom()), vec2(mid, to.y))
}
/// 옛 방의 지도. 방의 차례는 `PLACES`와 같고, 전망대와 도시가 윗줄이다.
fn chart(f: &Facts, m: &Loom, wide: f32) -> Knot {
    let t = f.words;
    let n = &f.news;
    if !n.charted {
        let s = t.no_chart;
        return column(
            Side::Middle,
            0.,
            vec![
                spot(wide, 137., Part::Blank),
                m.middle(s, Type::body(23), Tone::White),
            ],
        );
    }
    let room = |i: usize| {
        let name = if n.seen[i] { t.places[i] } else { "?" };
        let name = Node::Text {
            say: m.say(name),
            ty: Type::body(22),
            side: Side::Middle,
            tag: Part::PlaceName(i),
        };
        // 다섯 방이 한 줄에 서는 너비.
        cell(
            vec2(130., 50.),
            Pad::even(8., 10.),
            Side::Middle,
            Part::Place(i),
            name,
        )
    };
    let upper = [(5, n.shortcut), (6, n.seen[6])];
    let last = upper.iter().rposition(|u| u.1);
    let top: Vec<Knot> = upper[..last.map_or(0, |i| i + 1)]
        .iter()
        .map(|&(i, on)| {
            if on {
                room(i)
            } else {
                spot(130., 50., Part::Blank)
            }
        })
        .collect();
    // 이름이 이어지는 말이라 하나로 적는다.
    let count = n.seen.iter().filter(|s| **s).count();
    let told = fill(
        t.chart,
        &[&t.places[n.here], &n.home, &count, &PLACES.len()],
    );
    let told = m.middle(&told, Type::body(20), Tone::Ice);
    let told = cell(
        vec2(0., 50.),
        Pad::default(),
        Side::Middle,
        Part::Blank,
        told,
    );
    let top = if top.is_empty() {
        told
    } else {
        let rooms = shelf(Side::Left, vec2(ROOMS, 8.), top);
        hang(20., Level::Middle, rooms, told)
    };
    let short = if n.shortcut {
        let s = m.middle(t.shortcut, Type::body(19), Tone::Brass);
        cell(
            vec2(150., 40.),
            Pad::even(12., 6.),
            Side::Middle,
            Part::Short,
            s,
        )
    } else {
        gap(40.)
    };
    column(
        Side::Middle,
        0.,
        vec![
            gap(29.),
            top,
            gap(55.),
            Node::Grid {
                wide: 130.,
                gap: vec2(ROOMS, 24.),
                kids: (0..5).map(room).collect(),
            },
            gap(31.),
            shelf(Side::Middle, Vec2::ZERO, vec![short]),
            gap(26.),
            m.middle(n.goal, Type::body(24), Tone::White),
        ],
    )
}
/// 방과 방 사이의 틈. 다섯 방이 810에 딱 든다.
const ROOMS: f32 = 40.;
/// 네모난 단추들.
fn plate(f: &Facts, m: &Loom, i: usize, least: Vec2, size: u16) -> Knot {
    let name = Node::Text {
        say: m.say(f.items[i].1),
        ty: Type::serif(size),
        side: Side::Middle,
        tag: Part::Name(i),
    };
    cell(least, Pad::even(14., 10.), Side::Middle, Part::Row(i), name)
}
fn plates(f: &Facts, m: &Loom, size: u16) -> Knot {
    Node::Grid {
        wide: 200.,
        gap: vec2(8., 12.),
        kids: (0..f.items.len())
            .map(|i| plate(f, m, i, vec2(0., 62.), size))
            .collect(),
    }
}
fn pair(f: &Facts, m: &Loom, least: Vec2) -> Knot {
    let each = |least| (0..f.items.len()).map(move |i| plate(f, m, i, least, 25));
    // 이름이 길어지면 둘 다 넓어진다.
    let wide = each(least).map(|p| p.natural(m.ruler)).fold(0., f32::max);
    let kids = each(vec2(wide.min(f.wide()), least.y));
    shelf(Side::Middle, vec2(20., 12.), kids.collect())
}
fn question(f: &Facts, m: &Loom) -> Knot {
    let t = f.words;
    let practice = f.practice && !f.titled;
    let (say, tone) = if practice {
        (t.wipe_lab, Tone::White)
    } else {
        (t.erases, Tone::Ember)
    };
    column(
        Side::Middle,
        0.,
        vec![
            m.middle(title(f), Type::serif(40), Tone::Cream),
            gap(21.),
            m.middle(say, Type::body(26), tone),
            gap(10.7),
            m.middle(t.wipe_keeps, Type::body(20), Tone::Ice),
            gap(44.4),
            pair(f, m, vec2(250., 66.)),
        ],
    )
}
/// 끝난 화면의 기술 칸에서 글의 양옆에 남기는 만큼.
const CHIP: f32 = 9.;
fn results(f: &Facts, m: &Loom) -> Knot {
    let t = f.words;
    let n = &f.news;
    let boss = match n.boss {
        _ if f.practice => "",
        true => t.boss_beaten,
        false => t.boss_left,
    };
    let note = if !n.cleared {
        t.end_fallen
    } else if f.practice {
        t.end_drill
    } else if n.reward {
        t.end_lit
    } else {
        t.end_unlit
    };
    let count = if f.practice {
        String::new()
    } else {
        fill(t.tally, &[&n.visited, &PLACES.len(), &n.deaths])
    };
    // 말할 것이 없는 줄도 자리는 남긴다.
    let line = |s: &str, size: u16, tone| match s {
        "" => gap(Type::body(size).tall()),
        _ => m.middle(s, Type::body(size), tone),
    };
    let skill = |j: usize| {
        let mark = spot(12., 12., Part::Skill(j));
        let name = m.text(t.skills[j], Type::body(20), Part::SkillName(j));
        hang(6., Level::First, mark, name)
    };
    let most = (0..t.skills.len()).map(|j| skill(j).natural(m.ruler));
    let most = most.fold(138., f32::max);
    let skills = (0..t.skills.len()).map(|j| {
        let least = vec2(most + 2. * CHIP, 0.);
        let pad = Pad::even(CHIP, 2.);
        cell(least, pad, Side::Left, Part::Chip(j), skill(j))
    });
    column(
        Side::Middle,
        0.,
        vec![
            m.middle(title(f), Type::serif(40), Tone::Cream),
            gap(17.),
            line(boss, 20, Tone::Brass),
            gap(18.),
            m.middle(note, Type::body(24), Tone::White),
            gap(18.),
            line(&count, 21, Tone::Ice),
            gap(32.7),
            pair(f, m, vec2(300., 64.)),
            gap(38.),
            m.middle(t.tried, Type::serif(20), Tone::Brass),
            gap(12.8),
            // 이름의 길이와 상관없이 같은 너비의 칸에 다섯씩 놓는다.
            narrow(
                shelf(Side::Left, vec2(6., 5.), skills.collect()),
                (most + 2. * CHIP) * 5. + 6. * 4. + 0.5,
            ),
        ],
    )
}
