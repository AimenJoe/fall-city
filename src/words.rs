//! 화면에 나오는 모든 글의 표. 언어마다 하나씩이고, 화면은 글이 아니라 이름으로 부른다.
//! 까닭은 docs/decisions/0023-text-layout.md.
//!
//! 표는 구조체라서 한 언어에 글을 빼먹으면 빌드되지 않는다. 언어를 더할 때는 `words/ko.rs`를 본떠
//! 파일 하나를 만들고 `ALL`에 넣는다. 값이 드는 자리는 `{0}`처럼 적는다. 말의 차례가 달라도 된다.
//! 글이 길어져도 화면을 고칠 일은 없다. 칸이 글을 따라간다.
mod ko;
pub use ko::KO;
use std::fmt::Display;

pub type Say = &'static str;
/// 손에 쥔 것마다 다른 글. 터치, 패드, 글쇠의 차례다. "X를"과 "검을"처럼 조사가 갈리는 말이 있어 통째로 적는다.
pub type Hands = [Say; 3];

/// 표의 칸 하나에 든 글을 모두 꺼내고, 모두 바꾼다.
trait Cell {
    fn every(&self, f: &mut dyn FnMut(Say));
    fn recast(&self, f: &dyn Fn(&str) -> String) -> Self;
}
impl Cell for Say {
    fn every(&self, f: &mut dyn FnMut(Say)) {
        f(self)
    }
    fn recast(&self, f: &dyn Fn(&str) -> String) -> Self {
        f(self).leak()
    }
}
impl<T: Cell, const N: usize> Cell for [T; N] {
    fn every(&self, f: &mut dyn FnMut(Say)) {
        self.iter().for_each(|c| c.every(f))
    }
    fn recast(&self, f: &dyn Fn(&str) -> String) -> Self {
        std::array::from_fn(|i| self[i].recast(f))
    }
}
macro_rules! words {
    ($($(#[$note:meta])* $name:ident: $kind:ty,)*) => {
        #[derive(Debug)]
        pub struct Words {
            $($(#[$note])* pub $name: $kind,)*
        }
        #[allow(unused_doc_comments, dead_code)]
        impl Words {
            /// 이름과 글을 하나씩 준다. 시험이 언어마다 글자와 `{0}`을 본다.
            pub fn every(&self, f: &mut dyn FnMut(&'static str, Say)) {
                $($(#[$note])* { self.$name.every(&mut |s| f(stringify!($name), s)); })*
            }
            /// 글을 모두 바꾼 표. 가짜 언어를 만든다.
            pub fn recast(&self, f: &dyn Fn(&str) -> String) -> Self {
                Self { $($(#[$note])* $name: self.$name.recast(f),)* }
            }
        }
    };
}
words! {
    // 이름
    /// 옛 방의 이름. `interface::PLACES`의 차례다.
    places: [Say; 7],
    /// 도시의 동네. `town::TOWNS`의 차례다.
    towns: [Say; 6],
    /// 기술. `combat::Move`의 차례다. 싸울 때, 무기와 기술, 끝난 화면이 같은 말을 쓴다.
    skills: [Say; 13],
    /// 버튼. 공격, 점프, 회피, 잔상, 갈고리.
    buttons: [Say; 5],
    /// 무기. `combat::Weapon`의 차례다.
    weapons: [Say; 3],
    lab: Say,

    // 메뉴의 칸
    resume: Say,
    start: Say,
    settings: Say,
    afresh: Say,
    go_on: Say,
    map: Say,
    armory: Say,
    guide: Say,
    title: Say,
    skip: Say,
    sound: Say,
    tips: Say,
    side: Say,
    size: Say,
    back: Say,
    cancel: Say,
    wipe: Say,
    again: Say,
    zoom_in: Say,
    zoom_out: Say,
    /// 끄고 켜는 값.
    off_on: [Say; 2],
    sides: [Say; 2],
    sizes: [Say; 2],
    worn: Say,

    // 화면의 제목
    paused: Say,
    city_map: Say,
    notebook: Say,
    replay_report: Say,
    leaf: [Say;2],
    filing: [Say;2],
    subjects: [Say;12],
    signal_deck: Say,
    evidence: [Say;3],
    notes: [Say;11],
    sure: Say,
    drilled: Say,
    done: Say,
    fallen: Say,

    // 칸 밑의 한 줄
    lab_apart: Say,
    saved: Say,
    autosave: Say,
    resumes: Say,
    tips_off: Say,
    settings_kept: Say,
    erases: Say,
    unsaved: Say,

    // 무기와 기술
    /// 무기마다의 제목과 한 줄.
    styles: [[Say; 2]; 3],
    first: Say,
    chase: Say,
    /// 망치로 띄우고 쫓기, 검과 창으로 띄우고 쫓기.
    chases: [Hands; 2],
    parry: Say,
    grip: Hands,
    toss: Say,
    crash: Say,
    /// 갈고리를 타고 오가며 치는 두 공격의 묶음.
    tow: Say,
    bounce: Hands,
    riposte: Say,
    riposte_how: Say,

    // 조작 안내
    walk: Say,
    walk_how: Hands,
    /// 버튼마다. `buttons`의 차례다.
    button_how: [Hands; 5],
    manual: [Say; 5],

    // 지도
    here: Say,
    rung: Say,
    left: Say,
    next: Say,
    home: Say,
    gate: Say,
    been: Say,
    no_chart: Say,
    chart: Say,
    shortcut: Say,
    /// 터치 버튼의 그림 위.
    pads: Say,

    // 묻는 창과 끝난 화면
    wipe_lab: Say,
    wipe_keeps: Say,
    boss_beaten: Say,
    boss_left: Say,
    end_fallen: Say,
    end_drill: Say,
    end_lit: Say,
    end_unlit: Say,
    tally: Say,
    tried: Say,

    // 놀이 중의 알림
    arrived: Say,
    save_failed: Say,
    turn: Say,
    turn_back: Say,

    // 할 일
    report: [Say; 11],
    to_city: Say,
    to_hall: Say,
    ring_first: Say,
    rang_all: Say,
    next_bell: Say,
    city_out: Say,
    city_back: Say,
    a_upper: Say,
    a_bounce: Say,
    a_locked: Say,
    a_belfry: Say,
    a_market: Say,
    b_belfry: Say,
    b_engine: Say,
    c_device: Say,
    c_spring: Say,
    c_belfry: Say,
    f_open: Say,
    f_run: Say,
    f_wait: Say,
    f_now: Say,
    f_latch: Say,
    f_latch_bell: Say,
    f_bell_latch: Say,
    d_guard: Say,
    d_upper: Say,
    d_back: Say,
    d_bounce: Say,
    e_lit: Say,
    e_release: Say,
    e_choice: Say,
    lab_spring: Say,
    drill: Say,

    // 싸움의 안내
    shot: Say,
    holding: Say,
    strike: Say,
    /// 작은 적이 끌려오는 동안과, 큰 적에게 끌려가는 동안.
    leap: Say,
    air_combo: Say,
    dread: Say,
    gleam: Say,
    try_launch: Say,
    try_grip: Say,
    try_throw: Say,
    try_tow: Say,
    boss_choice: Say,
    boss_fight: Say,

    // 조작의 안내
    aiming: Hands,
    reset: Say,
    let_go: Hands,
    throw: Hands,
    shade: Hands,
    high: Hands,
    echo_now: Hands,
    counter: [Say; 11],
    landing: [Say; 8],
    glove: [Say; 12],
    station: [Say; 10],
    /// 첫 장면의 나머지 말. 앞의 셋은 `station`에 있다.
    opening: [Say; 8],
    /// 나루의 신고에 길잡이가 되묻는 말. 이름, 하는 일, 말.
    asked: [Say; 3],
    learn_pull: Hands,
    thread: [Say; 15],
    paths: [Say; 12],
    meet: [Say; 6],
    use_button: [Say; 8],
    inspect: [Say;4],
    near_name: [Say; 7],
    east:[Say;9],
    sluice: [Say;4],
    return_device: [Say; 4],
    walk_back: Hands,
    learn_move: Hands,
    learn_jump: Hands,
    learn_brick: Hands,
    learn_cut: Hands,
    learn_dodge: Hands,
    /// 시장의 증기 앞에서 나루가 하는 말.
    learn_slip: Hands,
    learn_echo: Hands,
    learn_hook: Hands,
    learn_aim: Hands,
    /// 신호소 발판 위의 노란 매듭 앞에서.
    learn_knot: Hands,

    // 개발판에만 있는 글
    #[cfg(feature = "dev")]
    train: Say,
    #[cfg(feature = "dev")]
    scenes: [Say; 10],
    #[cfg(feature = "dev")]
    longer: Say,
}
/// 표가 같은지는 내용이 아니라 어느 표인지로 본다. 장마다 견주기 때문이다.
impl PartialEq for Words {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
/// 있는 언어. 시험이 모두 돌며 본다.
#[cfg(test)]
pub static ALL: [(&str, &Words); 1] = [("ko", &KO)];

/// `{0}`, `{1}`에 값을 넣는다. 말마다 차례가 달라도 되고, 없는 자리는 그대로 둔다.
pub fn fill(s: &str, values: &[&dyn Display]) -> String {
    let mut out = s.to_string();
    for (i, v) in values.iter().enumerate() {
        out = out.replace(&format!("{{{i}}}"), &v.to_string());
    }
    out
}
/// 낱말마다 `k`배로 늘린 글. 번역이 오기 전에 긴 말을 흉내 낸다. `{0}`은 그대로 둔다.
/// 뒤를 되풀이해 늘 원래의 끝으로 끝난다. "됩니다니다"가 "됩니다니"로 보이면 잘린 것이다.
#[cfg(any(test, feature = "dev"))]
pub fn stretch(s: &str, k: f32) -> String {
    let grow = |w: &str| {
        let all: Vec<char> = w.chars().filter(|c| c.is_alphabetic()).collect();
        let more = (all.len() as f32 * (k - 1.)).round() as usize;
        let more: Vec<char> = all.iter().rev().cycle().take(more).copied().collect();
        let end = w.rfind(char::is_alphabetic);
        let end = end.map_or(0, |i| i + w[i..].chars().next().map_or(0, char::len_utf8));
        let more: String = more.into_iter().rev().collect();
        format!("{}{more}{}", &w[..end], &w[end..])
    };
    s.split(' ').map(grow).collect::<Vec<_>>().join(" ")
}
/// 개발판의 설정에서 켜는 가짜 언어. 한국어를 1.6배로 늘려 긴 말에서 화면이 어떻게 되는지 본다.
#[cfg(feature = "dev")]
pub fn long() -> &'static Words {
    static LONG: std::sync::OnceLock<Words> = std::sync::OnceLock::new();
    LONG.get_or_init(|| KO.recast(&|s| stretch(s, 1.6)))
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    /// 글에 든 `{0}` 따위.
    fn slots(s: &str) -> BTreeSet<String> {
        let parts = s.split('{').skip(1);
        parts.map(|p| p.split('}').next().unwrap().into()).collect()
    }
    /// 무기 화면에서 묶어 가르치는 기술은 싸울 때 뜨는 이름을 그대로 단다. 말마다 같다.
    #[test]
    fn what_the_armory_teaches_is_named_as_in_a_fight() {
        use crate::combat::Move::*;
        for (_, w) in ALL {
            let name = |m| w.skills[m as usize - 1];
            for (title, both) in [(w.chase, [Launch, Follow]), (w.tow, [Swat, Pierce])] {
                for m in both {
                    assert!(title.contains(name(m)), "{title}: {}", name(m));
                }
            }
        }
    }
    fn all(w: &Words) -> Vec<(&'static str, Say)> {
        let mut out = vec![];
        w.every(&mut |name, s| out.push((name, s)));
        out
    }
    /// 값이 드는 자리는 어느 언어에서나 같다. 하나라도 빠지면 숫자가 화면에서 사라진다.
    #[test]
    fn every_language_keeps_the_slots() {
        let long = KO.recast(&|s| stretch(s, 2.));
        for (code, words) in ALL.into_iter().chain([("두 배", &long)]) {
            for ((name, ko), (_, s)) in all(&KO).into_iter().zip(all(words)) {
                assert_eq!(slots(s), slots(ko), "{code} {name}: {s}");
            }
        }
    }
    /// 빈 글, 앞뒤의 빈칸, 떨어진 자모와 악센트가 없다.
    #[test]
    fn every_text_is_clean() {
        for (code, words) in ALL {
            for (name, s) in all(words) {
                assert!(!s.is_empty() && s.trim() == s, "{code} {name}: {s:?}");
                let loose =
                    |c: char| matches!(c as u32, 0x300..=0x36f | 0x1100..=0x11ff | 0xfe00..=0xfe0f);
                assert!(!s.contains(loose), "{code} {name}: NFC로 적는다 {s:?}");
                assert!(
                    !s.contains(['\n', '\t', '\u{feff}']),
                    "{code} {name}: {s:?}"
                );
            }
        }
    }
    #[test]
    fn values_go_where_the_language_wants_them() {
        assert_eq!(fill("울린 종  {0} / {1}", &[&3, &16]), "울린 종  3 / 16");
        assert_eq!(fill("{1} of {0}", &[&"a", &"b"]), "b of a");
        assert_eq!(stretch("가 본 곳  {0}%", 2.), "가가 본본 곳곳  {0}%");
        assert_eq!(
            stretch("울리면, 거점이 됩니다", 1.6),
            "울리면리면, 거점이점이 됩니다니다"
        );
    }
}
