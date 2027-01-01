use super::super::{
    board::tests::{Bench, Tongue, HANDS, SCREENS, TONGUES},
    corner,
};
use super::*;
use crate::text::{
    tests::{clash, inside, letters, told},
    Scroll,
};
use crate::words::Words;

/// 놀이 중에 나올 수 있는 모든 안내. 표에서 "할 일"부터 끝까지라 새 안내도 빠지지 않는다.
pub fn hints(words: &'static Words) -> Vec<Say> {
    let (mut all, mut on) = (vec![], false);
    words.every(&mut |name, s| {
        on = (on || name == "to_city") && !matches!(name, "train" | "scenes" | "longer");
        if on {
            all.push(s);
        }
    });
    assert!(all.len() > 75, "{}", all.len());
    all
}
pub fn cues(width: f32) -> Cues {
    Cues {
        width,
        grain: super::super::letters::tests::PLAIN,
        touch: true,
        pad: false,
        large: false,
        play: true,
        hint: "",
        key: None,
        skill: "",
        arrived: None,
        warning: false,
        taken: vec![],
    }
}
/// 안내, 기술 이름, 거점 알림, 저장 알림이 한꺼번에 떠도 서로와 체력과 버튼을 가리지 않는다.
#[test]
fn no_sign_covers_another_or_the_controls() {
    for tongue in TONGUES {
        let bench = Bench::new(tongue);
        let (hints, t) = (hints(bench.words), bench.words);
        for (n, &hint) in hints.iter().enumerate() {
            for (k, (width, ..)) in SCREENS.into_iter().enumerate() {
                for (touch, pad) in HANDS {
                    for large in [false, true] {
                        let c = Cues {
                            touch,
                            pad,
                            large,
                            hint,
                            key: [None, Some((n + k) % 6), Some(1)][(n + k) % 3],
                            skill: t.skills[(n + k) % t.skills.len()],
                            arrived: (n % 2 == 0).then(|| t.places[(n + k) % t.places.len()]),
                            warning: n % 3 == 0,
                            ..cues(width)
                        };
                        let signs = bench.with(|m| compose(&c, m));
                        check(
                            &c,
                            &signs,
                            &format!("{tongue:?} {width} {touch} {pad} {hint}"),
                        );
                    }
                }
            }
        }
    }
}
fn check(c: &Cues, signs: &Signs, what: &str) {
    let mut rings = vec![(vec2(80., 61.), 37.)];
    rings.extend((0..2).map(|i| corner(c.width, i)));
    let mut taken = vec![Rect::new(116., 37., 148., 28.)];
    if c.touch {
        rings.extend((0..5).map(|i| button(c.width, c.large, i)));
    } else {
        // 잔상이 이어 줄 베기의 수.
        taken.push(Rect::new(54., 102., 52., 18.));
    }
    for s in signs.captions() {
        assert!(!s.spilled, "{what}");
        let mut all = s.plate;
        if s.pages.len() > 1 {
            all.h = foot(s) - all.y;
        }
        for page in &s.pages {
            for (i, l) in page.iter().enumerate() {
                assert!(inside(l.rect(), s.plate), "{what} {l:?} {:?}", s.plate);
                assert!(
                    page[i + 1..].iter().all(|q| !clash(l.rect(), q.rect())),
                    "{what}"
                );
            }
        }
        for (p, r) in &rings {
            let near = p.clamp(all.point(), all.point() + all.size());
            assert!(near.distance(*p) > *r, "{what} {all:?} {p:?}");
        }
        for q in &taken {
            assert!(!clash(all, *q), "{what} {all:?} {q:?}");
        }
        assert!(
            inside(all, Rect::new(0., 0., c.width, 215.)),
            "{what} {all:?}"
        );
        taken.push(all);
        if s.tail.w > 0. {
            taken.push(s.tail);
            assert!(s.tail.right() <= c.width - 180., "{what} {:?}", s.tail);
        }
    }
    if let Some(cap) = &signs.cap {
        for (l, ()) in cap.lines(Scroll::default()) {
            assert!(inside(l.rect(), cap.window()), "{what} {l:?}");
        }
    }
}
/// 여러 장으로 나뉘어도 장을 모으면 처음의 글이다.
#[test]
fn the_pages_of_a_hint_add_up_to_the_whole() {
    let mut split = 0;
    for tongue in TONGUES {
        let bench = Bench::new(tongue);
        for hint in hints(bench.words) {
            let c = Cues {
                hint,
                key: Some(4),
                ..cues(960.)
            };
            let signs = bench.with(|m| compose(&c, m));
            // 아무 글이나 만든 것은 빈 글일 수도 있다.
            let Some(s) = signs.hint else { continue };
            assert_eq!(told(s.pages.iter().flatten()), letters(hint));
            split += usize::from(s.pages.len() > 1);
        }
    }
    assert!(split > 10, "{split}");
}
/// 한국어 안내는 전처럼 모두 한 줄이고, 체력과 지도 버튼 사이의 같은 자리에 선다.
#[test]
fn the_korean_hints_stay_where_they_were() {
    let bench = Bench::new(Tongue::Plain);
    for hint in hints(bench.words) {
        for (width, ..) in SCREENS {
            for key in [None, Some(1)] {
                let c = Cues {
                    hint,
                    key,
                    ..cues(width)
                };
                let s = bench.with(|m| compose(&c, m)).hint.unwrap();
                assert_eq!((s.pages.len(), s.pages[0].len()), (1, 1), "{hint}");
                let line = s.pages[0][0].rect();
                assert!((s.plate.center().y - 52.).abs() < 0.1 && (s.plate.h - 42.).abs() < 0.1);
                let half = line.w * 0.5;
                let (left, right) = (
                    292. + half + 27.,
                    width - 200. - half - if key.is_some() { 74. } else { 27. },
                );
                let old = (width * 0.5).clamp(left, right.max(left));
                // 가장 긴 안내까지 한 줄에 들게 자리를 양쪽으로 5씩 넓혔다.
                assert!((line.center().x - old).abs() < 5.1, "{hint} {width} {old}");
                assert!((s.tail.right() - 24. - (line.right() + 50.)).abs() < 0.6 || key.is_none());
            }
        }
    }
}
/// 무기의 기술 이름은 체력 바로 밑의 한 줄이다. 카메라 구멍이 있는 화면 끝을 피하고,
/// 852×393에서 왼쪽 문 표지(가운데 44.5, 반지름 24)를 가리지 않는다.
#[test]
fn the_korean_skill_names_sit_right_below_the_hearts() {
    let bench = Bench::new(Tongue::Plain);
    for skill in bench.words.skills {
        let c = Cues {
            skill,
            ..cues(960.)
        };
        let r = bench.with(|m| compose(&c, m)).skill.unwrap().plate;
        assert!(
            inside(r, Rect::new(120., 67., 154., 28.)) && r.w > 153.9 && r.x > 44.5 + 24.,
            "{r:?}"
        );
    }
}
#[test]
fn turning_the_phone_is_asked_in_any_tongue() {
    for tongue in TONGUES {
        let pane = Bench::new(tongue).with(|m| turned(960., m));
        let r = pane.window();
        // 세로로 선 화면은 아래위로 훨씬 길다.
        assert!(
            !pane.spilled && r.y > -300. && r.bottom() < 840.,
            "{tongue:?} {r:?}"
        );
    }
}
/// 여러 장짜리 안내도 상황이 끝나면 바로 사라진다. 이미 한 일을 하라는 말이 남지 않는다.
/// 상황이 1초씩만 이어져도 되풀이되면 모든 장이 3.5초씩 보인다.
#[test]
fn a_long_hint_leaves_with_its_moment_and_comes_back_to_its_page() {
    let mut r = Reader::default();
    let (long, dt) = ((Tell::LetGo, "긴 안내"), 0.1);
    let mut shown = [0.; 3];
    r.take(Some(long), true, 1, dt);
    for i in 0..208 {
        let now = (i % 20 < 10).then_some(long);
        r.take(now, true, 3, dt);
        assert_eq!(r.hint.0, now.map_or("", |n| n.1));
        if now.is_some() {
            shown[r.page(3)] += dt;
        }
    }
    assert!(shown.iter().all(|t| (t - EACH).abs() < 0.6), "{shown:?}");
}
/// 싸우다 다른 안내가 급하면 바로 바뀐다. 밀려난 안내는 다음에 읽던 장부터 이어진다.
#[test]
fn a_hint_pushed_away_goes_on_from_its_page() {
    let mut r = Reader::default();
    let (long, cut) = ((Tell::Throw, "긴 안내"), (Tell::Strike, "지금 공격하세요"));
    r.take(Some(long), true, 1, 0.);
    r.take(Some(long), true, 2, EACH + 0.2);
    assert_eq!(r.page(2), 1);
    r.take(Some(cut), true, 2, 0.1);
    assert_eq!((r.hint, r.page(1)), ((cut.1, Some(0)), 0));
    r.take(Some(long), true, 1, 0.1);
    assert_eq!((r.hint.0, r.page(2)), (long.1, 1));
    // 한 장짜리는 상황과 함께 사라진다.
    r.take(Some(cut), true, 2, 0.1);
    r.take(None, true, 1, 0.1);
    assert_eq!(r.hint.0, "");
}
/// 0.2초 만에 끝나는 상황의 안내도 1.5초는 남는다. 앞서는 안내나 피하라는 안내가 오거나,
/// 이미 지난 일이 되면 바로 비킨다.
#[test]
fn a_moment_too_short_to_read_leaves_its_words_behind() {
    let dt = 1. / 60.;
    let shot = (Tell::ShotCut, "정면으로 베기");
    let lasts = |after: Option<(Tell, Say)>, stands: bool| {
        let mut r = Reader::default();
        for _ in 0..11 {
            r.take(Some(shot), true, 1, dt);
        }
        let mut n = 11;
        while r.hint.0 == shot.1 {
            r.take(after, stands, 1, dt);
            n += 1;
        }
        n as f32 * dt
    };
    let read = |t: f32| (1.45..1.6).contains(&t);
    assert!(read(lasts(None, true)));
    assert!(read(lasts(Some((Tell::LearnDodge, "회피하세요")), true)));
    assert!(lasts(Some((Tell::Aiming, "떼면 걸립니다")), true) < 0.21);
    assert!(lasts(Some((Tell::Gleam, "회피해 쳐내기")), true) < 0.21);
    assert!(lasts(None, false) < 0.21);
    // 급하지 않은 말은 앞줄이라도 기다린다.
    assert!(read(lasts(Some((Tell::Eyed, "걸고 공격")), true)));
    // 쳐내기는 앞줄인 못 막는 공격의 남은 글도 밀어낸다.
    let mut r = Reader::default();
    r.take(Some((Tell::Dread, "뒤로")), true, 1, dt);
    r.take(Some((Tell::Gleam, "앞으로")), true, 1, dt);
    assert_eq!(r.hint.0, "앞으로");
}
/// 너무 짧은 상황은 같은 말이 떠 있을 때만 잇는다. 버튼은 바뀐다.
#[test]
fn a_tail_only_carries_on() {
    let dt = 1. / 60.;
    let mut r = Reader::default();
    let words = "닿는 순간 공격";
    r.take(Some((Tell::TowIn, words)), false, 1, dt);
    assert_eq!(r.hint, ("", Some(0)));
    for _ in 0..20 {
        r.take(Some((Tell::Eyed, words)), false, 1, dt);
    }
    r.take(Some((Tell::TowIn, words)), false, 1, dt);
    assert_eq!(r.hint, (words, Some(0)));
}
/// 급하지 않은 안내는 스치기만 할 때 뜨지 않는다. 뜬 뒤에는 상황과 함께 사라진다.
#[test]
fn a_calm_hint_never_flickers() {
    let dt = 1. / 60.;
    let mut r = Reader::default();
    let (go, way) = ((Tell::LetGo, "줄 놓기"), (Tell::Way, "오른쪽으로"));
    for _ in 0..5 {
        for _ in 0..30 {
            r.take(Some(go), true, 1, dt);
            assert_eq!(r.hint.0, go.1);
        }
        for _ in 0..12 {
            r.take(Some(way), true, 1, dt);
            assert_eq!(r.hint.0, "");
        }
    }
    for i in 0..60 {
        r.take(Some(way), true, 1, dt);
        assert_eq!(r.hint.0 == way.1, i > 14 || r.hint.0 == way.1);
    }
    assert_eq!(r.hint.0, way.1);
    // 차분한 말끼리는 사이를 비우지 않는다.
    let next = (Tell::Gate, "위를 누르고");
    for _ in 0..10 {
        r.take(Some(next), true, 1, dt);
        assert_eq!(r.hint.0, way.1);
    }
    for _ in 0..10 {
        r.take(Some(next), true, 1, dt);
    }
    assert_eq!(r.hint.0, next.1);
    r.take(None, true, 1, dt);
    assert_eq!(r.hint.0, "");
}

#[test]
fn a_short_remark_yields_to_danger_but_not_background_text() {
    let words = &crate::words::KO;
    let mut reader = Reader::default();
    reader.station((words.station[7], None), words, 0.);
    reader.station((words.thread[3], None), words, 0.5);
    assert_eq!(reader.hint.0, words.station[7]);
    reader.station((words.dread, Some(2)), words, 0.01);
    assert_eq!(reader.hint, (words.dread, Some(2)));
}
