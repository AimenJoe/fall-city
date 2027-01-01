//! 글마다가 아니라 화면마다의 약속. 어떤 말로 바꿔도, 어느 화면에서도 글이 칸을 넘거나 겹치거나
//! 볼 수 없는 곳에 남지 않는다. 그래서 언어를 더할 때 화면을 하나씩 보며 잘린 글을 찾지 않아도 된다.
use super::super::{
    button,
    letters::tests::{Real, PLAIN},
    menu::{items, skippable},
    Page,
};
use super::*;
use crate::text::{
    tests::{clash, inside, letters, Dice},
    Line,
};
use crate::words::{stretch, KO};
use std::{cell::RefCell, collections::BTreeSet};

/// 실제로 뜨는 화면들의 너비와 양쪽 끝. 16:9와 태블릿, 19.5:9, 노치가 있는 19.5:9, 21:9.
pub const SCREENS: [(f32, f32, f32); 5] = [
    (960., 54., 906.),
    (1170., 54., 1116.),
    (1170., 108., 1062.),
    (1260., 120., 1206.),
    (1300., 54., 1246.),
];
/// 양쪽 노치가 큰 좁은 화면. 흔한 폰에는 없지만 여기서도 끝을 넘지 않는다.
const NARROW: (f32, f32, f32) = (960., 120., 840.);
/// 터치, 패드, 글쇠.
pub const HANDS: [(bool, bool); 3] = [(true, false), (false, true), (false, false)];

/// 글을 바꾸는 말. 진짜 번역이 오기 전에 그보다 심한 글로 본다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tongue {
    /// 지금의 한국어.
    Plain,
    /// 낱말마다 이만큼 길다.
    Long(f32),
    /// 띄어쓰기 없이 이어 쓴다. 중국어와 일본어처럼.
    Joined,
    /// 두 낱말을 하나로 붙여 쓴다. 독일어처럼.
    Compound,
    /// 아무 글이나.
    Wild,
}
pub const TONGUES: [Tongue; 6] = [
    Tongue::Plain,
    Tongue::Long(1.4),
    Tongue::Long(2.),
    Tongue::Joined,
    Tongue::Compound,
    Tongue::Wild,
];
impl Tongue {
    pub fn say(self, s: &str) -> String {
        let longer = |k: f32| stretch(s, k);
        match self {
            Tongue::Plain => s.into(),
            Tongue::Long(k) => longer(k),
            Tongue::Joined => longer(1.3).replace(' ', "").replace(',', "、"),
            Tongue::Compound => {
                let s = longer(1.5);
                let mut out = String::new();
                for (i, w) in s.split(' ').enumerate() {
                    out.push_str(if i > 0 && i % 2 == 0 { " " } else { "" });
                    out.push_str(w);
                }
                out
            }
            Tongue::Wild => {
                let seed = s.chars().fold(7, |a: u64, c| a * 31 % 1_000_003 + c as u64);
                let mut out = Dice(seed).text(s.chars().count() / 4 + 2);
                // 값이 드는 자리는 어떤 말에도 있다.
                for i in (0..4).filter(|i| s.contains(&format!("{{{i}}}"))) {
                    out += &format!(" {{{i}}}");
                }
                out
            }
        }
    }
}
/// 한 말로 놓아 보는 틀. 지나간 글을 모아 둔다.
pub struct Bench {
    pub real: Real,
    pub words: &'static Words,
    pub said: RefCell<BTreeSet<String>>,
}
impl Bench {
    pub fn new(tongue: Tongue) -> Self {
        Self {
            real: Real::new(PLAIN),
            words: Box::leak(Box::new(KO.recast(&|s| tongue.say(s)))),
            said: Default::default(),
        }
    }
    pub fn with<T>(&self, f: impl FnOnce(&Loom) -> T) -> T {
        f(&Loom {
            ruler: &self.real,
            words: self.words,
            said: Some(&self.said),
        })
    }
}
pub fn facts(
    page: Page,
    items: Vec<Item>,
    (width, left, right): (f32, f32, f32),
    words: &'static Words,
) -> Facts {
    Facts {
        words,
        page,
        items,
        focus: 0,
        width,
        left,
        right,
        grain: PLAIN,
        touch: true,
        pad: false,
        practice: false,
        titled: false,
        resume: None,
        weapon: Weapon::Sword,
        aside: "",
        town: vec2(240., 80.),
        keys: (0..5)
            .map(|i| {
                let (p, r) = button(width, false, i);
                (p, r, i)
            })
            .collect(),
        build: "0.2.1   DEV",
        news: News {
            place: words.towns[4],
            goal: words.a_locked,
            home: words.places[5],
            bells: crate::hook::Stage::city()
                .bells
                .iter()
                .map(|b| b.at / TILE)
                .collect(),
            ..Default::default()
        },
    }
}
/// 글이 있는 다음 화면. 화면을 새로 만들고 여기에 잇지 않으면 빌드되지 않거나 아래의 시험이 막는다.
fn next(page: Page) -> Option<Page> {
    Some(match page {
        Play => Title,
        Title => Pause,
        Pause => Map,
        Map => Settings,
        Settings => Lab,
        Lab => Confirm,
        Confirm => End,
        End => Armory,
        Armory => Guide,
        Guide => return None,
    })
}
fn pages() -> impl Iterator<Item = Page> {
    std::iter::successors(next(Play), |p| next(*p))
}
/// 번호가 빈틈없이 이어지면 빠뜨린 화면이 없다.
#[test]
fn every_page_is_looked_at() {
    assert!(pages().map(|p| p as u32).eq(1..=pages().count() as u32));
}
/// 실제로 뜰 수 있는 화면을 모두 만든다.
pub fn every(screen: (f32, f32, f32), words: &'static Words) -> Vec<Facts> {
    let mut all = vec![];
    for page in pages() {
        for (touch, pad) in HANDS {
            for much in [false, true] {
                let mut list = items(page, much, touch, words);
                if page == Pause && much {
                    skippable(&mut list, words);
                }
                let mut f = facts(page, list, screen, words);
                (f.touch, f.pad) = (touch, pad);
                f.practice = much && matches!(page, Confirm | End);
                f.titled = !much;
                f.resume = much.then_some(words.towns[4]);
                f.news.cleared = much;
                f.news.skills = if much {
                    (2 << words.skills.len()) - 2
                } else {
                    0
                };
                match page {
                    Title | Pause => {
                        f.aside = words.saved;
                        all.push(f.clone());
                        f.practice = true;
                    }
                    Armory => {
                        for i in 0..3 {
                            f.focus = i;
                            f.weapon = [Weapon::Spear, Weapon::Hammer, Weapon::Sword][i];
                            all.push(f.clone());
                        }
                    }
                    Settings => {
                        for large in [false, true] {
                            for (i, key) in f.keys.iter_mut().enumerate() {
                                (key.0, key.1) = button(screen.0, large, i);
                            }
                            all.push(f.clone());
                        }
                    }
                    Map => {
                        // 옛 방의 지도: 아무 데도 안 갔을 때, 다 갔을 때, 연습 장면.
                        for (charted, seen) in [(true, false), (true, true), (false, false)] {
                            f.news.charted = charted;
                            f.news.seen = [seen; 7];
                            f.news.shortcut = seen;
                            all.push(f.clone());
                        }
                        f.news.open = true;
                        f.news.rung = 16;
                        f.news.share = 100;
                        f.news.towns = [much; 6];
                        f.news.next = much.then_some(2);
                        f.items.push((Go::Near, words.zoom_in, false));
                    }
                    End => {
                        for (practice, cleared, reward) in [
                            (false, false, false),
                            (false, true, false),
                            (false, true, true),
                        ] {
                            f.practice = practice;
                            f.news.cleared = cleared;
                            f.news.reward = reward;
                            f.news.boss = reward;
                            all.push(f.clone());
                        }
                        (f.practice, f.news.cleared) = (true, much);
                    }
                    _ => {}
                }
                all.push(f);
            }
        }
    }
    all
}
/// 겹치면 안 되는 것. 다른 것을 품는 바탕과 자리만 잡는 틈은 뺀다.
fn solid(part: Part) -> bool {
    !matches!(
        part,
        Part::Blank
            | Part::Chip(_)
            | Part::Where
            | Part::Row(_)
            | Part::Choice(..)
            | Part::Place(_)
            | Part::Short
            | Part::Mark(Mark::Number)
    )
}
/// 창 안의 글과 그림이 서로 겹치지 않고 창의 옆을 넘지 않는다. 굴리지 않는 창은 위아래도 넘지 않는다.
fn check(pane: &Pane<Part>, what: &str) {
    let window = pane.window();
    let all = Rect::new(0., 0., window.w, pane.size().y);
    let mut things: Vec<(Rect, String)> = vec![];
    for (l, _) in open(pane) {
        let r = l.rect().offset(-window.point());
        things.push((r, l.text().into()));
    }
    for (r, part) in pane.within() {
        assert!(inside(*r, all), "{what}: {part:?} {r:?} {all:?}");
        if solid(*part) {
            things.push((*r, format!("{part:?}")));
        }
    }
    // 기술 칸은 제 이름을 품으므로 저희끼리만 본다.
    let chips = pane
        .within()
        .iter()
        .filter(|(_, p)| matches!(p, Part::Chip(_)));
    let chips: Vec<_> = chips.map(|(r, p)| (*r, *p)).collect();
    for (i, (r, a)) in chips.iter().enumerate() {
        for (q, b) in &chips[i + 1..] {
            assert!(!clash(*r, *q), "{what}: {a:?} {r:?} / {b:?} {q:?}");
        }
    }
    for (i, (r, a)) in things.iter().enumerate() {
        assert!(inside(*r, all), "{what}: {a} {r:?} {all:?}");
        for (q, b) in &things[i + 1..] {
            assert!(!clash(*r, *q), "{what}: {a} {r:?} / {b} {q:?}");
        }
    }
    if !pane.rolls() {
        assert!(pane.size().y <= window.h + 0.2, "{what}");
        return;
    }
    // 조금씩 굴리면 모든 줄이 한 번은 온전히 보인다.
    let mut seen = BTreeSet::new();
    let mut roll = Scroll::default();
    loop {
        for (l, _) in pane.lines(roll) {
            let r = l.rect();
            assert!(inside(r, window) || r.h > window.h, "{what}: {l:?}");
            seen.insert(place(r.offset(vec2(0., roll.at))));
        }
        let was = roll;
        pane.roll(&mut roll, 12.);
        if roll == was {
            break;
        }
    }
    for (l, _) in open(pane) {
        assert!(seen.contains(&place(l.rect())), "{what}: 못 보는 줄 {l:?}");
    }
}
fn place(r: Rect) -> (i32, i32) {
    ((r.x * 10.).round() as i32, (r.y * 10.).round() as i32)
}
/// 창의 높이를 끝없이 늘려 모든 줄을 꺼낸다.
fn open(pane: &Pane<Part>) -> Vec<(Line, Part)> {
    let tall = pane.clone().stretch();
    let all: Vec<_> = tall
        .lines(Scroll::default())
        .map(|(l, p)| (l, *p))
        .collect();
    all
}
fn check_board(f: &Facts, board: &Board, what: &str) {
    let screen = Rect::new(0., 0., f.width, 540.);
    let panes = board.panes().map(|p| p.1);
    let panes: Vec<_> = panes.filter(|p| p.size().y > 0.).collect();
    for (i, pane) in panes.iter().enumerate() {
        let r = pane.window();
        assert!(inside(r, screen), "{what}: {i} {r:?}");
        assert!(
            r.x >= f.left - 0.1 && r.right() <= f.right + 0.1,
            "{what}: {i} {r:?}"
        );
        check(pane, what);
        for q in &panes[i + 1..] {
            assert!(!clash(r, q.window()), "{what}: {r:?} {:?}", q.window());
        }
    }
    for i in 0..f.items.len() {
        // 어느 칸이든 고르면 온전히 보인다.
        if let Some((pane, r)) = board.inner(i) {
            let mut roll = Scroll::default();
            pane.show(&mut roll, r);
            let seen = r.y >= roll.at - 0.1 && r.bottom() <= roll.at + pane.window().h + 0.1;
            assert!(seen || r.h > pane.window().h, "{what}: {i}");
        }
    }
    if let Some(s) = &board.sketch {
        assert!(inside(s.frame, screen));
        let all: Vec<_> = s.names.iter().flatten().chain([&s.title]).collect();
        for (i, a) in all.iter().enumerate() {
            assert!(inside(a.window(), s.frame), "{what}");
            let hit = all[i + 1..].iter().any(|b| clash(a.window(), b.window()));
            assert!(!hit, "{what}");
        }
        for r in board.rows(Default::default()) {
            // 칸의 끝에는 아무 글이 없어 그림이 조금 겹쳐도 된다.
            assert!(r.right() - 88. <= s.frame.x, "{what}");
        }
    }
    if board.map.w > 0. {
        let side = board.side.as_ref().unwrap().window();
        assert!(
            inside(board.map, screen) && !clash(board.map, side),
            "{what}"
        );
        assert!(board.map.h >= 120., "{what} {:?}", board.map);
    }
}
fn run(tongue: Tongue, fat: f32) {
    let mut bench = Bench::new(tongue);
    bench.real.fat = fat;
    for screen in SCREENS.into_iter().chain([NARROW]) {
        for f in every(screen, bench.words) {
            let what = format!(
                "{tongue:?} {fat} {screen:?} {:?} {:?}",
                f.page,
                (f.touch, f.pad)
            );
            let board = bench.with(|m| compose(&f, m));
            check_board(&f, &board, &what);
            // 굴리는 창도 칸 하나는 넉넉히 보인다. 아무 글이나 넣은 것은 빼고 본다.
            for (_, pane) in board.panes().filter(|p| p.1.rolls()) {
                let least = if f.page == Map { 60. } else { 120. };
                let tall = pane.window().h;
                assert!(tongue == Tongue::Wild || tall >= least, "{what} {tall}");
            }
        }
    }
}
#[test]
fn every_screen_holds_the_korean_of_today() {
    run(Tongue::Plain, 1.);
}
#[test]
fn every_screen_holds_words_half_as_long_again() {
    run(Tongue::Long(1.4), 1.);
    run(Tongue::Compound, 1.);
}
#[test]
fn every_screen_holds_words_twice_as_long() {
    run(Tongue::Long(2.), 1.);
}
#[test]
fn every_screen_holds_text_without_spaces_in_a_wider_font() {
    run(Tongue::Joined, 1.12);
}
#[test]
fn every_screen_holds_anything_at_all() {
    run(Tongue::Wild, 1.);
}
/// 화면이 쓰는 글은 모두 지금 글꼴에 있다. 없으면 빈 네모로 나온다.
#[test]
fn every_letter_on_a_screen_is_in_the_font() {
    let bench = Bench::new(Tongue::Plain);
    for f in every(SCREENS[0], bench.words) {
        let board = bench.with(|m| compose(&f, m));
        for (_, pane) in board.panes() {
            for (l, _) in open(pane) {
                for c in l.text().chars() {
                    assert!(bench.real.has(c, l.ty()), "{c} {:?}", l.text());
                }
            }
        }
    }
    assert!(bench.said.borrow().len() > 100);
}
/// 표의 모든 글이, 화면에 아직 뜨지 않은 것까지, 모든 언어에서 글꼴에 있다.
/// 언어마다 다른 글꼴을 쓰게 되면 `Real`이 그 글꼴을 읽게 한다.
#[test]
fn every_letter_of_every_language_is_in_the_font() {
    let real = Real::new(PLAIN);
    for (code, words) in crate::words::ALL {
        words.every(&mut |name, s| {
            for t in [Type::body(18), Type::serif(18)] {
                let lost: String = s.chars().filter(|c| !real.has(*c, t)).collect();
                assert!(lost.is_empty(), "{code} {name}: {lost}");
            }
        });
    }
}
/// 옛 방의 지도에서 윗줄과 첫 방을 잇는 선은 두 칸에 닿는다.
#[test]
fn the_lines_of_the_old_map_touch_both_rooms() {
    for tongue in [Tongue::Plain, Tongue::Long(1.4)] {
        let bench = Bench::new(tongue);
        for screen in SCREENS {
            for f in every(screen, bench.words) {
                let board = bench.with(|m| compose(&f, m));
                let spots: Vec<_> = board.body.spots(Scroll::default()).collect();
                let find = |i| spots.iter().find(|s| *s.1 == Part::Place(i)).map(|s| s.0);
                let Some(first) = find(0) else { continue };
                for r in [5, 6].into_iter().filter_map(find) {
                    let (a, b) = drop(r, first);
                    assert!(r.x < a.x && a.x < r.right() && a.y == r.bottom());
                    assert!(first.x < b.x && b.x < first.right() && b.y == first.y);
                    assert!(a.y < b.y, "{screen:?} {r:?} {first:?}");
                }
            }
        }
    }
}
/// 설정의 버튼 그림에서 이름은 제 동그라미 안에 있다. 넘치면 이름 대신 그림이 나온다.
#[test]
fn a_button_name_stays_in_its_ring() {
    for tongue in TONGUES {
        let bench = Bench::new(tongue);
        let mut named = 0;
        for screen in SCREENS {
            for f in every(screen, bench.words) {
                let board = bench.with(|m| compose(&f, m));
                let names = board.sketch.and_then(|s| s.names);
                for (pane, key) in names.iter().flatten().zip(&f.keys) {
                    named += 1;
                    assert!(pane.window().w <= key.1, "{tongue:?} {:?}", pane.window());
                }
            }
        }
        // 한국어는 지금처럼 이름으로 보인다.
        assert!(tongue != Tongue::Plain || named >= 50, "{named}");
    }
}
/// 배치를 옮기기 전의 자리. 한국어는 넘치지 않으므로 칸들이 그 자리에 그대로 있어야 한다.
#[test]
fn the_korean_rows_stay_where_they_were() {
    let bench = Bench::new(Tongue::Plain);
    for screen in SCREENS {
        let (width, left, _) = screen;
        for f in every(screen, bench.words) {
            let n = f.items.len();
            let feet = f.items.iter().filter(|i| i.2).count();
            let column = |top: f32, wide: f32, first: f32, pitch: f32, gap: f32| -> Vec<Rect> {
                let y = |i: usize| {
                    top + if i == 0 {
                        0.
                    } else {
                        first + (i - 1) as f32 * pitch
                    }
                };
                (0..n)
                    .map(|i| match i.checked_sub(n - feet) {
                        None => Rect::new(left, y(i), wide, if i == 0 { first } else { pitch }),
                        Some(j) => Rect::new(left + j as f32 * 164., y(n - feet) + gap, 150., 60.),
                    })
                    .collect()
            };
            let abreast = |y: f32, wide: f32, tall: f32| -> Vec<Rect> {
                let start = width * 0.5 - (wide + 20.) * n as f32 * 0.5 + 10.;
                let x = |i: usize| start + i as f32 * (wide + 20.);
                (0..n).map(|i| Rect::new(x(i), y, wide, tall)).collect()
            };
            let old = match f.page {
                Title => column(248., 330., 68., 60., 8.),
                Pause => column(96., 330., 68., 60., 18.),
                Armory => column(96., 330., 62., 62., 0.),
                Settings => column(104., 560., 66., 66., 0.),
                Map | Guide => (0..n)
                    .map(|i| Rect::new(left + i as f32 * 380., 452., 330., 62.))
                    .collect(),
                End => abreast(276., 300., 64.),
                Confirm => abreast(316., 250., 66.),
                _ => continue,
            };
            let board = bench.with(|m| compose(&f, m));
            let now = board.rows(Default::default());
            for (a, b) in old.iter().zip(&now) {
                let off = (a.point() - b.point()).abs().max_element();
                let grown = (a.size() - b.size()).abs().max_element();
                assert!(off < 1.5 && grown < 1.5, "{:?} {a:?} {b:?}", f.page);
            }
            // 한국어는 어느 화면에서도 굴릴 것이 없고, 지도의 이름도 모두 지도 위에 있다.
            assert!(
                board.panes().all(|p| !p.1.rolls()),
                "{:?} {screen:?}",
                f.page
            );
            assert!(board.listed.is_empty());
        }
    }
}
/// 지도의 이름은 서로와 종을 가리지 않고 지도 안에 있다. 못 놓은 이름은 풀이에 있다.
#[test]
fn every_quarter_is_named_on_the_map_or_beside_it() {
    for tongue in TONGUES {
        let bench = Bench::new(tongue);
        for screen in SCREENS {
            let mut f = every(screen, bench.words)
                .into_iter()
                .rfind(|f| f.news.open)
                .unwrap();
            f.news.towns = [true; 6];
            let whole = f.town;
            f.news.me = Some(vec2(28., 50.));
            let board = bench.with(|m| compose(&f, m));
            let mut views = vec![None];
            for zoom in [1.7, 2.4, 3.1] {
                let half = whole / zoom * 0.5;
                for i in 0..=40 {
                    for y in [0., 0.5, 1.] {
                        let t = vec2(i as f32 / 40., y);
                        views.push(Some((zoom, half + (whole - half * 2.) * t)));
                    }
                }
            }
            for near in views {
                let labels = bench.with(|m| town::labels(&f, m, board.map, near));
                let here: Vec<Rect> = labels
                    .iter()
                    .filter_map(|(i, l)| match l {
                        Label::Here(p) => Some(p.window()),
                        Label::Listed(_) => {
                            let told = board.listed.contains(i);
                            assert!(told || tongue == Tongue::Wild, "{tongue:?} {near:?} {i}");
                            None
                        }
                    })
                    .collect();
                let (zoom, mid) = near.unwrap_or((1., whole * 0.5));
                let on = |p: Vec2| board.map.center() + (p - mid) * (board.map.w / whole.x * zoom);
                for (p, k) in town::marks(&f.news, near.is_some()) {
                    let m = Rect::new(on(p).x - k, on(p).y - k, 2. * k, 2. * k);
                    let clear = here.iter().all(|r| !clash(*r, m));
                    assert!(
                        clear || !board.map.contains(on(p)),
                        "{tongue:?} {near:?} {p}"
                    );
                }
                for (i, r) in here.iter().enumerate() {
                    assert!(inside(*r, board.map), "{tongue:?} {near:?} {r:?}");
                    assert!(here[i + 1..].iter().all(|q| !clash(*r, *q)));
                }
                if near.is_none() {
                    assert_eq!(here.len() + board.listed.len(), 6, "{tongue:?}");
                }
            }
        }
    }
}
/// 도시의 어디에 서 있어도 지금 자리가 동네의 이름을 덮지 않는다.
#[test]
fn where_i_stand_never_hides_a_name() {
    let bench = Bench::new(Tongue::Plain);
    let mut f = every(SCREENS[1], bench.words)
        .into_iter()
        .rfind(|f| f.news.open)
        .unwrap();
    f.news.towns = [true; 6];
    for i in 0..60 * 20 {
        let me = vec2((i % 60) as f32 * 4. + 2., (i / 60) as f32 * 4. + 2.);
        f.news.me = Some(me);
        let board = bench.with(|m| compose(&f, m));
        assert!(board.listed.is_empty(), "{me}");
        let at = board.map.point() + me * (board.map.w / f.town.x);
        let mine = Rect::new(at.x - 20., at.y - 20., 40., 40.);
        for (_, l) in bench.with(|m| town::labels(&f, m, board.map, None)) {
            if let Label::Here(p) = l {
                assert!(!clash(p.window(), mine), "{me}");
            }
        }
    }
}
/// 줄임표나 빈 글로 글을 줄이지 않는다. 화면에 놓인 글을 모으면 건넨 글이 그대로 나온다.
#[test]
fn no_screen_drops_a_letter() {
    for tongue in [Tongue::Long(2.), Tongue::Joined] {
        let bench = Bench::new(tongue);
        for f in every(SCREENS[0], bench.words) {
            bench.said.borrow_mut().clear();
            let board = bench.with(|m| compose(&f, m));
            let mut shown = String::new();
            for (_, pane) in board.panes() {
                shown += &crate::text::tests::told(open(pane).iter().map(|l| &l.0));
            }
            for s in bench.said.borrow().iter() {
                // 지도와 버튼 그림 위의 이름은 다른 시험이 본다.
                let drawn = f.words.buttons.contains(&s.as_str())
                    || f.words.towns.contains(&s.as_str())
                    || s == f.words.pads;
                assert!(drawn || shown.contains(&letters(s)), "{:?} {s}", f.page);
            }
        }
    }
}
/// 저장하지 못했다는 알림은 메뉴의 글과 칸을 덮지 않는다.
#[test]
fn the_save_warning_covers_nothing_in_a_menu() {
    use super::super::signs::{self, tests::cues, Cues};
    for tongue in TONGUES {
        let bench = Bench::new(tongue);
        for screen in SCREENS {
            for f in every(screen, bench.words) {
                let board = bench.with(|m| compose(&f, m));
                let mut taken = board.taken(Default::default());
                if f.page == Title {
                    taken.push(super::super::title::place(f.left));
                }
                let c = Cues {
                    play: false,
                    warning: true,
                    taken: taken.clone(),
                    ..cues(screen.0)
                };
                let s = bench.with(|m| signs::compose(&c, m)).warning.unwrap();
                let clear = taken.iter().all(|r| !clash(*r, s.plate));
                assert!(clear, "{tongue:?} {:?} {screen:?} {:?}", f.page, s.plate);
                assert!(!s.spilled && s.plate.bottom() < 540.);
            }
        }
    }
}

#[test]
fn every_leaf_fits_beside_its_map() {
    let bench = Bench::new(Tongue::Plain);
    let mut w = World::story();
    w.route.chapter = crate::station::Chapter::Echo;
    w.route.finds.ticket = true;
    w.route.finds.chart = true;
    w.route.gate = true;
    w.route.finds.drained = true;
    w.route.finds.east = crate::station::east::East::Sent;
    w.route.ability = true;
    let mut book = super::super::journal::Book::of(&w);
    book.turn(0);
    for screen in SCREENS.into_iter().chain([NARROW]) {
        for (touch, pad) in HANDS {
            let rows = vec![
                (Go::Leaf(0), KO.city_map, false),
                (Go::Leaf(-1), KO.leaf[0], false),
                (Go::Leaf(1), KO.leaf[1], false),
                (
                    Go::Replay(super::super::journal::Record::Report),
                    KO.replay_report,
                    false,
                ),
                (
                    Go::Replay(super::super::journal::Record::Ledger),
                    KO.inspect[0],
                    false,
                ),
                (
                    Go::Replay(super::super::journal::Record::Fold),
                    KO.inspect[1],
                    false,
                ),
            ];
            let mut f = facts(Page::Map, rows, screen, &KO);
            f.touch = touch;
            f.pad = pad;
            f.news.open = true;
            for _ in 0..book.len() {
                f.news.book = book;
                let board = bench.with(|m| compose(&f, m));
                check_board(&f, &board, "journal");
                let replay = f.items.split_off(3);
                let plain = bench.with(|m| compose(&f, m));
                check_board(&f, &plain, "journal without replay");
                let top = [Scroll::default(); 2];
                assert_eq!(plain.rows(top), board.rows(top)[..3]);
                f.items.extend(replay);
                assert!(!clash(board.map, board.side.as_ref().unwrap().window()));
                assert_eq!(
                    board.side.as_ref().unwrap().more(Scroll::default()),
                    [false, false]
                );
                book.turn(1);
            }
        }
    }
}
