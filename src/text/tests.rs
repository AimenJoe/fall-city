//! 글마다가 아니라 배치의 약속을 시험한다. 어떤 글, 어떤 폭, 어떤 글꼴에서도
//! 받은 자리를 넘지 않고, 서로 겹치지 않고, 한 글자도 사라지지 않는다.
use super::*;
use macroquad::prelude::vec2;

const BODY: Type = Type::body(22);
const SERIF: Type = Type::serif(32);

/// 씨앗이 같으면 같은 값이 나오는 난수.
pub struct Dice(pub u64);
impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.roll() >> 16) as usize % n
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * (self.below(10_000) as f32 / 10_000.)
    }
    fn pick(&mut self, s: &str) -> char {
        let all: Vec<char> = s.chars().collect();
        all[self.below(all.len())]
    }
    /// 열한 언어의 글자를 섞고, 있을 법하지 않은 것까지 넣은 글.
    pub fn text(&mut self, most: usize) -> String {
        const LETTERS: [&str; 7] = [
            "가나다람쥐갈고리로걸어당기세요",
            "abcdefghijklmnopqrstuvwxyzÅÉÑßœłżĄ",
            "абвгдежзийклмнопрстуфхцчшщъыьэюяЁ",
            "鉤爪飛簷走壁攻擊跳躍閃避鐘樓",
            "かぎづめをのばしてジャンプっゃー々",
            "0123456789",
            "WMＷ＠%",
        ];
        const SIGNS: &str =
            "、。！？）」（「…—,.:;!?()«»„“”/·-–'\u{301}\u{ad}\u{200b}\u{2060}\u{a0}\u{202f}";
        let mut s = String::new();
        for _ in 0..self.below(most + 1) {
            let set = LETTERS[self.below(LETTERS.len())];
            // 가끔은 띄어쓰기 없이 서른 글자가 넘는 낱말.
            let long = if self.below(12) == 0 { 40 } else { 9 };
            for _ in 0..self.below(long) + 1 {
                s.push(self.pick(set));
            }
            match self.below(10) {
                0 | 1 => s.push(self.pick(SIGNS)),
                2 => s.push_str("  /  "),
                3 if self.below(3) == 0 => s.push('\n'),
                4 => {}
                _ => s.push(' '),
            }
        }
        s
    }
}
/// 글자마다 너비가 다른 자. `k`로 글꼴이 바뀐 것처럼 만든다.
fn uneven(k: u32) -> impl Fn(char, Type) -> f32 {
    move |c, t| {
        let wide = match c {
            ' ' => 0.3,
            '\u{301}' => 0.,
            'W' | 'M' => 1.1,
            _ if c as u32 >= 0x2e80 => 1.,
            _ => 0.3 + ((c as u32).wrapping_mul(2_654_435_761) ^ k) as f32 % 97. / 97. * 0.5,
        };
        wide * t.size() as f32
    }
}
/// 게임이 쓰는 글꼴의 진짜 너비.
fn real() -> impl Fn(char, Type) -> f32 {
    let load = |bytes: &[u8]| fontdue::Font::from_bytes(bytes, Default::default()).unwrap();
    let body = load(include_bytes!("../../assets/type/body.ttf"));
    let serif = load(include_bytes!("../../assets/type/serif.ttf"));
    move |c, t| {
        let font = if t.ornate() { &serif } else { &body };
        font.metrics(c, t.size() as f32).advance_width
    }
}
/// 눈에 보이는 글자만. 끊긴 자리의 빈칸과 보이지 않는 글자는 뺀다.
pub fn letters(s: &str) -> String {
    let hidden = |c: &char| !matches!(c, '\u{ad}' | '\u{200b}' | '\u{2060}');
    s.chars()
        .filter(hidden)
        .filter(|c| !c.is_whitespace())
        .collect()
}
pub fn told<'a>(lines: impl IntoIterator<Item = &'a Line>) -> String {
    lines
        .into_iter()
        .map(|l| {
            letters(
                l.text()
                    .strip_suffix('-')
                    .filter(|_| l.hyphen())
                    .unwrap_or(l.text()),
            )
        })
        .collect()
}
fn measure(r: &dyn Ruler, l: &Line) -> f32 {
    l.text().chars().map(|c| r.advance(c, l.ty())).sum()
}
pub fn clash(a: Rect, b: Rect) -> bool {
    a.intersect(b).is_some_and(|c| c.w > 0.05 && c.h > 0.05)
}
pub fn inside(a: Rect, b: Rect) -> bool {
    a.x >= b.x - 0.05
        && a.y >= b.y - 0.05
        && a.right() <= b.right() + 0.05
        && a.bottom() <= b.bottom() + 0.05
}

#[test]
fn no_text_leaves_its_width_or_loses_a_letter() {
    let mut d = Dice(7);
    for i in 0..6000 {
        let r = uneven(d.below(1000) as u32);
        let s = d.text(40);
        let room = d.range(60., 1300.);
        let ty = if i % 2 == 0 { BODY } else { SERIF };
        for lines in [wrap(&r, &s, ty, room), wrap_even(&r, &s, ty, room)] {
            assert_eq!(told(&lines), letters(&s), "{room} {s:?}");
            for (n, l) in lines.iter().enumerate() {
                assert!(l.rect().w <= room + 0.05, "{room} {l:?} {s:?}");
                assert!((l.rect().w - measure(&r, l)).abs() < 0.05, "{l:?} {s:?}");
                assert_eq!(l.rect().y, n as f32 * ty.tall());
                let hidden = ['\u{ad}', '\u{200b}', '\u{2060}', '\u{a0}', '\u{202f}'];
                assert!(!l.text().contains(hidden), "{l:?}");
            }
        }
    }
}
/// 한글은 글자 상자의 한가운데가 곧 줄의 한가운데다. 밑금은 어떤 글이 오든 같은 높이다.
#[test]
fn the_pen_starts_on_one_line_for_every_text() {
    let each = |_: char, t: Type| t.size() as f32;
    let at = |s: &str| {
        let pane = Pane::whole(&Node::text(s, BODY, ()), Vec2::ZERO, 900., &each);
        let line = pane
            .moved(vec2(54., 100.))
            .lines(Scroll::default())
            .next()
            .unwrap()
            .0;
        assert_eq!(line.rect().point(), vec2(54., 100.));
        line.pen()
    };
    assert_eq!(at("검"), at("Ågypq,"));
    let hangul = 0.4 * BODY.size() as f32;
    assert!((at("검").y - hangul - 100. - BODY.tall() * 0.5).abs() < 0.5);
}
/// 자로 준 너비가 자연 너비보다 넓으면 한 줄, 가장 좁은 너비면 낱말이 잘리지 않는다.
#[test]
fn the_two_widths_mean_what_they_say() {
    let mut d = Dice(11);
    for _ in 0..3000 {
        let r = uneven(d.below(1000) as u32);
        let s = d.text(20).replace('\n', " ");
        let one = wrap(&r, &s, BODY, widest(&r, &s, BODY).max(30.));
        assert!(one.len() <= 1, "{s:?}");
        let tight = wrap(&r, &s, BODY, narrowest(&r, &s, BODY).max(30.));
        let soft = s.matches('\u{ad}').count();
        let split = tight.iter().filter(|l| l.hyphen()).count();
        assert!(split <= soft, "{s:?} {tight:?}");
    }
}
fn said(s: &str, room: f32) -> Vec<String> {
    let each = |c: char, _: Type| if c == '\u{301}' { 0. } else { 1. };
    let lines = wrap(&each, s, BODY, room);
    lines.iter().map(|l| l.text().to_string()).collect()
}
#[test]
fn each_language_breaks_where_its_readers_expect() {
    // 한국어와 유럽 말은 띄어쓰기에서.
    assert_eq!(
        said("갈고리로 걸어 당기기", 7.),
        ["갈고리로 걸어", "당기기"]
    );
    // 줄 안의 넓은 띄어쓰기는 그대로 두고, 줄 끝에서는 버린다.
    assert_eq!(said("공격  /  회피", 9.), ["공격  /  회피"]);
    assert_eq!(said("공격  /  회피", 7.), ["공격  /", "회피"]);
    // 한자와 가나는 글자 사이에서. 마침표와 작은 글자는 줄 앞에 오지 않는다.
    assert_eq!(said("かぎづめ。のばす", 4.), ["かぎづ", "め。のば", "す"]);
    assert_eq!(said("あああっと", 3.), ["ああ", "あっと"]);
    // 여는 괄호는 줄 끝에 남지 않고, 라틴 낱말은 한자 곁에서도 쪼개지지 않는다.
    assert_eq!(said("攻撃（RT）で", 4.), ["攻撃", "（RT）", "で"]);
    // 프랑스어의 느낌표는 앞말을 떠나지 않는다.
    assert_eq!(said("Allez tirez !", 11.), ["Allez", "tirez !"]);
    assert_eq!(said("Allez tirez\u{202f}!", 11.), ["Allez", "tirez !"]);
    // 번역자가 알려 준 곳에서 먼저 끊고, 없으면 줄표를 붙여 끊는다.
    assert_eq!(said("Greif\u{ad}haken", 7.), ["Greif-", "haken"]);
    assert_eq!(said("Greif\u{ad}haken", 11.), ["Greifhaken"]);
    assert_eq!(said("Greifhaken", 7.), ["Greifh-", "aken"]);
    // 억지로 끊어도 한두 글자만 남기지 않는다.
    assert_eq!(said("прицелиться", 11.), ["прицелиться"]);
    assert_eq!(said("прицелиться", 10.), ["прицелит-", "ься"]);
    // 띄어 쓴 %와 줄표는 줄 앞에 서지 않는다.
    assert_eq!(said("щит 50 %", 6.), ["щит", "50 %"]);
    assert_eq!(said("город — дом", 8.), ["город —", "дом"]);
    // 보이지 않는 글자는 네모로 나오지 않고, 다른 줄바꿈 글자도 줄을 바꾼다.
    assert_eq!(said("\u{feff}하\u{200d}나\u{2028}둘", 9.), ["하나", "둘"]);
    assert_eq!(said("крюк-кошка", 7.), ["крюк-", "кошка"]);
    // 얹힌 부호는 제 글자를 떠나지 않는다.
    assert_eq!(
        said("a\u{301}b\u{301}c\u{301}", 1.),
        ["a\u{301}", "b\u{301}", "c\u{301}"]
    );
    assert_eq!(said("하나\n\n둘", 9.), ["하나", "", "둘"]);
    assert_eq!(said("", 9.), [""; 0]);
}
/// 자리가 글자 하나보다 좁아도 멈추지 않고, 넘쳤다고 알린다.
#[test]
fn a_room_too_small_is_told_not_hidden() {
    let each = |_: char, t: Type| t.size() as f32;
    for room in [-5., 0., 10.] {
        for s in ["가\n", "가 나", "", "\n\n"] {
            assert_eq!(told(&wrap(&each, s, BODY, room)), letters(s));
        }
    }
    let node = Node::text("가나", BODY, ());
    let tight = || Pane::whole(&node, Vec2::ZERO, 10., &each).spilled;
    assert!(std::panic::catch_unwind(tight).is_err());
}
#[test]
fn a_middle_text_never_leaves_one_word_alone() {
    let each = |_: char, _: Type| 1.;
    let s = "하나 둘 셋 넷 다섯 여섯 일곱";
    let plain = wrap(&each, s, BODY, 14.);
    let even = wrap_even(&each, s, BODY, 14.);
    assert_eq!((plain.len(), even.len()), (2, 2));
    assert_eq!(plain[1].text(), "일곱");
    assert!(even[1].rect().w >= 6., "{even:?}");
}

/// 억지로 끊은 낱말은 앞뒤에 세 글자씩 남긴다. 문장 부호는 글자로 세지 않는다.
#[test]
fn a_broken_word_keeps_three_letters_on_each_side() {
    let each = |_: char, _: Type| 1.;
    let word = "Trainingsraum";
    for s in [
        word.into(),
        format!("„{word}“"),
        format!("«{word}»."),
        format!("{word}?!"),
    ] {
        for room in 8..s.chars().count() {
            let lines = wrap(&each, &s, BODY, room as f32);
            for l in &lines {
                let n = l.text().chars().filter(|c| c.is_alphabetic()).count();
                assert!(n >= 3, "{room}: {lines:?}");
            }
        }
    }
}

/// 시험 묶음의 꼬리표. 번호와, 다른 것을 품는 칸인지.
type Tag = (usize, bool);
/// 아무렇게나 엮은 묶음과, 거기 넣은 글.
fn weave(d: &mut Dice, deep: usize, all: &mut Vec<String>) -> Node<Tag> {
    let sides = [Side::Left, Side::Middle, Side::Right];
    let side = sides[d.below(3)];
    let gap = d.range(0., 30.);
    let kind = if deep == 0 { d.below(3) } else { d.below(9) };
    let many = d.below(5) + 1;
    let mut kids =
        |d: &mut Dice, n: usize| -> Vec<_> { (0..n).map(|_| weave(d, deep - 1, all)).collect() };
    match kind {
        0 | 1 => {
            let say = d.text(14);
            all.push(say.clone());
            Node::Text {
                say,
                ty: [BODY, SERIF, Type::body(FLOOR)][d.below(3)],
                side,
                tag: (all.len() - 1, false),
            }
        }
        2 => Node::Spot {
            size: vec2(d.range(6., 130.), d.range(6., 60.)),
            tag: (usize::MAX, false),
        },
        3 => Node::Column {
            gap,
            side,
            kids: kids(d, many),
        },
        4 => Node::Shelf {
            gap: vec2(gap, gap * 0.5),
            side,
            kids: kids(d, many),
        },
        5 => Node::Hang {
            gap,
            level: [Level::First, Level::Middle][d.below(2)],
            head: Box::new(Node::Spot {
                size: vec2(d.range(6., 50.), d.range(6., 50.)),
                tag: (usize::MAX, false),
            }),
            body: Box::new(kids(d, 1).remove(0)),
        },
        6 => Node::Split {
            gap,
            name: Box::new(kids(d, 1).remove(0)),
            value: Box::new(kids(d, 1).remove(0)),
        },
        7 => Node::Grid {
            wide: d.range(100., 400.),
            gap: vec2(gap, gap * 0.5),
            kids: kids(d, many),
        },
        _ => Node::Cell {
            least: vec2(d.range(0., 150.), d.range(0., 70.)),
            pad: Pad {
                left: d.range(0., 20.),
                right: d.range(0., 20.),
                y: d.range(0., 20.),
            },
            side,
            tag: (usize::MAX, true),
            body: Box::new(kids(d, 1).remove(0)),
        },
    }
}
/// 화면을 새로 만들어도 이 묶음들로 엮는 한 따로 볼 것이 없다.
#[test]
fn whatever_a_screen_weaves_nothing_spills_collides_or_vanishes() {
    let mut d = Dice(23);
    for turn in 0..4000 {
        let r = uneven(d.below(1000) as u32);
        let mut all = vec![];
        let node = weave(&mut d, 3, &mut all);
        let room = d.range(300., 1250.);
        let laid = lay(&node, room, &r);
        let whole = Rect::new(0., 0., room, laid.size.y);
        // 글과 그림은 서로 겹치지 않는다.
        let cells = laid.spots.iter().filter(|s| s.1 .1).map(|s| s.0);
        let cells: Vec<Rect> = cells.collect();
        let spots = laid.spots.iter().filter(|s| !s.1 .1).map(|s| s.0);
        let solid: Vec<Rect> = laid.lines.iter().map(|l| l.0.rect()).chain(spots).collect();
        for (i, a) in solid.iter().enumerate() {
            assert!(inside(*a, whole), "{turn} {room} {a:?} {node:?}");
            for b in &solid[i + 1..] {
                assert!(!clash(*a, *b), "{turn} {room} {a:?} {b:?} {node:?}");
            }
            // 칸은 제 것을 온전히 품고 남의 것에 걸치지 않는다.
            for c in &cells {
                assert!(!clash(*a, *c) || inside(*a, *c), "{turn} {a:?} {c:?}");
            }
        }
        for (i, a) in cells.iter().enumerate() {
            assert!(inside(*a, whole), "{turn} {room} {a:?}");
            for b in &cells[i + 1..] {
                let apart = !clash(*a, *b) || inside(*a, *b) || inside(*b, *a);
                assert!(apart, "{turn} {a:?} {b:?}");
            }
        }
        for (i, s) in all.iter().enumerate() {
            let mine = laid.lines.iter().filter(|l| l.1 .0 == i).map(|l| &l.0);
            assert_eq!(told(mine), letters(s), "{turn} {s:?}");
        }
    }
}
/// 글이 짧으면 모습이 그대로다. 길어질 때만 자란다.
#[test]
fn a_row_grows_only_when_it_must() {
    let each = |_: char, t: Type| t.size() as f32;
    let row = |name: &str, value: &str| Node::Cell {
        least: vec2(150., 60.),
        pad: Pad::even(20., 8.),
        side: Side::Left,
        tag: 0,
        body: Box::new(Node::Split {
            gap: 12.,
            name: Box::new(Node::text(name, BODY, 1)),
            value: Box::new(Node::text(value, BODY, 2)),
        }),
    };
    let tall = |name, value| lay(&row(name, value), 330., &each).size.y;
    assert_eq!(tall("효과음", "켬"), 60.);
    // 이름이 줄을 바꾸고, 그래도 모자라면 값이 아래로 간다.
    assert!(tall("효과음 크기 바꾸기 그리고", "켬") > 60.);
    let laid = lay(&row("효과음크기바꾸기", "켜 두었습니다"), 330., &each);
    let (name, value) = (laid.lines[0].0.rect(), laid.lines[1].0.rect());
    assert!(value.y >= name.bottom() && (value.right() - 310.).abs() < 0.1);
}
/// 크기가 다른 글이 나란히 서면 밑금이 맞고, 글머리표는 첫 줄의 가운데에 선다.
#[test]
fn texts_of_two_sizes_share_a_baseline() {
    let each = |_: char, t: Type| t.size() as f32;
    let row = Node::Shelf {
        gap: vec2(10., 0.),
        side: Side::Left,
        kids: vec![
            Node::text("이어하기", SERIF, 0),
            Node::Spot {
                size: vec2(8., 8.),
                tag: 1,
            },
            Node::text("도시", BODY, 2),
        ],
    };
    let laid = lay(&row, 900., &each);
    let (big, small) = (&laid.lines[0].0, &laid.lines[1].0);
    assert!((big.pen().y - small.pen().y).abs() < 0.01);
    assert!((laid.spots[0].0.center().y - big.rect().center().y).abs() < 0.01);
}
#[test]
fn neighbours_in_a_grid_stay_as_tall_as_each_other() {
    let each = |_: char, t: Type| t.size() as f32;
    let cell = |s: &str| Node::Cell {
        least: vec2(150., 60.),
        pad: Pad::even(10., 10.),
        side: Side::Middle,
        tag: 0,
        body: Box::new(Node::text(s, BODY, 1)),
    };
    let grid = Node::Grid {
        wide: 200.,
        gap: vec2(8., 8.),
        kids: vec![cell("취소"), cell("하나 둘 셋 넷 다섯 여섯 일곱 여덟 아홉")],
    };
    let spots = lay(&grid, 500., &each).spots;
    assert!(spots[0].0.h > 80. && spots[0].0.h == spots[1].0.h);
    assert_eq!(spots[0].0.y, spots[1].0.y);
}

/// 어떤 글도 안내의 자리를 넘지 않는다. 끝까지 모자라면 장이 늘 뿐이다.
#[test]
fn a_caption_dodges_the_buttons_and_pages_the_rest() {
    let mut d = Dice(31);
    for _ in 0..3000 {
        let r = uneven(d.below(1000) as u32);
        let s = d.text(40);
        let width = d.range(960., 1300.);
        // 왼쪽 위의 체력과 오른쪽 위의 두 버튼.
        let blocks = [
            Rect::new(0., 0., 268., 97.),
            Rect::new(width - 181., 29., 181., 62.),
        ];
        let lanes = [
            lane(Rect::new(16., 8., width - 32., 86.), &blocks),
            lane(Rect::new(16., 100., width - 32., 86.), &blocks),
        ];
        let t = Told {
            ty: BODY,
            pad: vec2(24., 6.),
            tail: vec2([0., 56.][d.below(2)], 46.),
            least: [0., 154.][d.below(2)],
            rows: 2,
            mid: d.range(200., width - 60.),
        };
        let c: Caption = caption(&r, &s, t, &lanes);
        assert!(lanes.iter().any(|l| inside(c.plate, *l)), "{c:?}");
        assert!(blocks.iter().all(|b| !clash(c.plate, *b)), "{c:?}");
        assert!(lanes.iter().any(|l| inside(
            Rect {
                y: c.plate.y,
                h: 1.,
                ..c.tail
            },
            *l
        )));
        assert!(!clash(c.tail, c.plate));
        assert_eq!(told(c.pages.iter().flatten()), letters(&s));
        for l in c.pages.iter().flatten() {
            assert!(inside(l.rect(), c.plate), "{l:?} {:?}", c.plate);
        }
        assert!(c.pages.iter().all(|p| p.len() <= 2));
    }
    assert_eq!([0., 2.9, 3.1, 6.1].map(|t| page_at(2, t, 3.)), [0, 0, 1, 0]);
    assert_eq!(page_at(1, 99., 3.), 0);
}
#[test]
fn a_lane_is_the_widest_gap_between_the_blocks() {
    let band = Rect::new(10., 0., 500., 20.);
    assert_eq!(lane(band, &[]), band);
    let blocks = [
        Rect::new(100., 5., 50., 50.),
        Rect::new(0., 10., 60., 5.),
        // 띠에 닿지 않는 것은 막지 않는다.
        Rect::new(200., 40., 300., 9.),
    ];
    assert_eq!(lane(band, &blocks), Rect::new(150., 0., 360., 20.));
    let shut = lane(band, &[Rect::new(0., 0., 900., 90.)]);
    assert_eq!(shut.w, 0.);
}
/// 화면보다 긴 목록도 굴리면 모든 줄이 한 번은 온전히 보인다.
#[test]
fn scrolling_reaches_every_line_whole() {
    let mut d = Dice(41);
    for _ in 0..800 {
        let r = uneven(d.below(1000) as u32);
        let mut all = vec![];
        let node = weave(&mut d, 3, &mut all);
        let window = Rect::new(54., 90., 400., d.range(60., 420.));
        let pane = Pane::new(&node, window, &r);
        let mut roll = Scroll::default();
        let mut met = String::new();
        let mut last = f32::NEG_INFINITY;
        loop {
            // 창에 든 줄은 온전하고, 앞에서 본 줄 다음부터 이어진다.
            let mut new = vec![];
            for (l, (i, _)) in pane.lines(roll) {
                assert!(inside(l.rect(), window) || !pane.rolls());
                let y = l.rect().bottom() + roll.at;
                if y > last + 0.01 {
                    new.push((y, *i, l));
                }
            }
            last = new.iter().map(|n| n.0).fold(last, f32::max);
            new.sort_by_key(|n| n.1);
            met.extend(new.iter().map(|n| told([&n.2])));
            if !pane.more(roll)[1] {
                break;
            }
            pane.roll(&mut roll, window.h - SERIF.tall());
        }
        let sorted = |s: &str| {
            let mut c: Vec<char> = s.chars().collect();
            c.sort();
            c
        };
        assert_eq!(sorted(&met), sorted(&letters(&all.concat())));
        // 고른 칸을 따라가면 그 첫머리는 늘 보인다.
        for (spot, _) in pane.within() {
            pane.show(&mut roll, *spot);
            let y = spot.y - if pane.rolls() { roll.at } else { 0. };
            assert!(y >= -0.05 && (!pane.rolls() || y <= window.h));
            assert!(spot.h > window.h || !pane.rolls() || y + spot.h <= window.h + 0.05);
        }
    }
}
#[test]
fn a_long_speech_turns_the_page() {
    let mut d = Dice(43);
    for _ in 0..500 {
        let r = uneven(3);
        let s = d.text(60);
        let sheets = pages(wrap(&r, &s, BODY, 480.), 3);
        assert_eq!(told(sheets.iter().flatten()), letters(&s));
        for p in &sheets {
            assert!(p.len() <= 3 && extent(p).y <= 3. * BODY.tall() + 0.05);
        }
    }
}
/// 지도의 이름은 서로도, 가리면 안 되는 것도 덮지 않는다. 못 놓은 것은 숨기지 않고 알린다.
#[test]
fn map_names_find_free_ground_or_say_so() {
    let mut d = Dice(47);
    let within = Rect::new(54., 90., 850., 340.);
    let mut listed = 0;
    for _ in 0..600 {
        let blocks: Vec<Rect> = (0..5)
            .map(|_| Rect::new(d.range(54., 880.), d.range(90., 410.), 20., 20.))
            .collect();
        let wishes: Vec<(Vec2, Vec2)> = (0..7)
            .map(|_| {
                let at = vec2(d.range(54., 900.), d.range(90., 430.));
                (at, vec2(d.range(30., 260.), 30.))
            })
            .collect();
        let places = scatter(&wishes, within, &blocks, 160.);
        assert_eq!(places.len(), wishes.len());
        let mut here = vec![];
        for (p, (_, size)) in places.iter().zip(&wishes) {
            match p {
                Place::Here(r) => {
                    assert!((r.size() - *size).length() < 0.01 && inside(*r, within));
                    here.push(*r);
                }
                Place::Listed => listed += 1,
            }
        }
        for (i, a) in here.iter().enumerate() {
            assert!(here[i + 1..].iter().chain(&blocks).all(|b| !clash(*a, *b)));
        }
    }
    assert!(listed < 40, "{listed}");
    // 빈 곳이 없으면 겹쳐 놓지 않고 목록으로 보낸다.
    let full = scatter(
        &[(vec2(100., 100.), vec2(50., 30.))],
        within,
        &[within],
        160.,
    );
    assert_eq!(full, [Place::Listed]);
}

/// 줄 상자의 높이는 짐작이 아니라 글꼴의 모든 글자가 드는 높이다. 글꼴을 바꾸면 여기서 걸린다.
#[test]
fn every_glyph_stands_inside_its_line() {
    for bytes in [
        &include_bytes!("../../assets/type/body.ttf")[..],
        &include_bytes!("../../assets/type/serif.ttf")[..],
    ] {
        let font = fontdue::Font::from_bytes(bytes, Default::default()).unwrap();
        let em = 100.;
        assert!(font.chars().len() > 300);
        for c in font.chars().keys() {
            let m = font.metrics(*c, em);
            let top = (m.ymin + m.height as i32) as f32;
            assert!(
                top <= ABOVE * em + 1. && m.ymin as f32 >= -BELOW * em - 1.,
                "{c} {m:?}"
            );
            // 옆으로도 제 너비를 티 나게 벗어나지 않는다.
            let right = (m.xmin + m.width as i32) as f32;
            assert!(m.xmin >= -8 && right <= m.advance_width + 4., "{c} {m:?}");
            // 엔진은 잴 때 글자 사이 당김을 넣지 않고 그릴 때만 넣는다. 밀어내는 당김이 있으면 잰 것보다 길어진다.
            for next in ['A', 'V', 'o', '가', '.'] {
                assert!(font.horizontal_kern(*c, next, em).unwrap_or(0.) <= 0.);
            }
        }
    }
}
/// 진짜 글꼴로도 같은 약속을 지킨다. 지금 가장 긴 안내를 두 배로 늘려도 16:9 폰에서 버튼을 비킨다.
#[test]
fn todays_longest_hint_doubled_still_fits_the_smallest_phone() {
    let r = real();
    let blocks = [
        Rect::new(0., 0., 268., 97.),
        Rect::new(779., 29., 181., 62.),
    ];
    let lanes = [
        lane(Rect::new(16., 8., 928., 86.), &blocks),
        lane(Rect::new(16., 100., 928., 86.), &blocks),
    ];
    let t = Told {
        ty: BODY,
        pad: vec2(24., 6.),
        tail: vec2(56., 46.),
        least: 0.,
        rows: 2,
        mid: 480.,
    };
    let hint = "적이 빛나는 순간 적 쪽으로 회피해 쳐내기";
    let once = caption(&r, hint, t, &lanes);
    let twice = caption(&r, &format!("{hint} {hint}"), t, &lanes);
    for (c, rows) in [(&once, 1), (&twice, 2)] {
        assert_eq!((c.pages.len(), c.pages[0].len()), (1, rows));
        assert!(blocks.iter().all(|b| !clash(c.plate, *b)));
    }
}
