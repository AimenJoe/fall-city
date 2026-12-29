use super::super::{
    board::tests::{Bench, Tongue, HANDS, SCREENS, TONGUES},
    corner, PLACES, SKILLS,
};
use super::*;
use crate::text::{
    tests::{clash, inside, letters, told},
    Scroll,
};

/// 놀이 중에 나올 수 있는 모든 안내. 안내를 고르는 함수들에 적힌 글을 그대로 읽어, 새 안내도 빠지지 않는다.
fn hints() -> Vec<&'static str> {
    let source = include_str!("../../interface.rs");
    let from = source.find("    fn goal(").unwrap();
    let to = source.find("    pub fn tilt(").unwrap();
    let mut all: Vec<&str> = source[from..to]
        .lines()
        .map(|l| l.split("//").next().unwrap())
        .flat_map(|l| l.split('"').skip(1).step_by(2))
        .filter(|s| s.chars().any(|c| c as u32 > 0x7f))
        .collect();
    all.sort_unstable();
    all.dedup();
    assert!(all.len() > 70, "{}", all.len());
    all
}
fn cues(width: f32) -> Cues {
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
    }
}
/// 안내, 기술 이름, 거점 알림, 저장 알림이 한꺼번에 떠도 서로와 체력과 버튼을 가리지 않는다.
#[test]
fn no_sign_covers_another_or_the_controls() {
    let hints = hints();
    for tongue in TONGUES {
        let bench = Bench::new(tongue);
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
                            skill: SKILLS[(n + k) % SKILLS.len()],
                            arrived: (n % 2 == 0).then(|| PLACES[(n + k) % PLACES.len()].1),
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
        for hint in hints() {
            let c = Cues {
                hint,
                key: Some(4),
                ..cues(960.)
            };
            let signs = bench.with(|m| compose(&c, m));
            // 아무 글이나 만든 것은 빈 글일 수도 있다.
            let s = signs.hint.unwrap();
            assert_eq!(told(s.pages.iter().flatten()), letters(&tongue.say(hint)));
            split += usize::from(s.pages.len() > 1);
        }
    }
    assert!(split > 10, "{split}");
}
/// 한국어 안내는 전처럼 모두 한 줄이고, 체력과 지도 버튼 사이의 같은 자리에 선다.
#[test]
fn the_korean_hints_stay_where_they_were() {
    let bench = Bench::new(Tongue::Plain);
    for hint in hints() {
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
/// 무기의 기술 이름은 전처럼 체력 위에 있다. 852×393에서 왼쪽 문 표지를 가리지 않는 자리다.
#[test]
fn the_korean_skill_names_stay_above_the_hearts() {
    let bench = Bench::new(Tongue::Plain);
    for skill in SKILLS {
        let c = Cues {
            skill,
            ..cues(960.)
        };
        let r = bench.with(|m| compose(&c, m)).skill.unwrap().plate;
        assert!(
            inside(r, Rect::new(114., 5., 154., 28.)) && r.w > 153.9,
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
/// 여러 장짜리 안내는 상황이 끝나도 마지막 장까지 남고, 장마다 3.5초씩 보인다.
#[test]
fn a_long_hint_stays_until_its_last_page_was_read() {
    let mut r = Reader::default();
    let (long, dt) = (("긴 안내", Some(1)), 0.1);
    let mut shown = [0.; 3];
    r.hear(long, 1, dt);
    for i in 0..200 {
        // 상황은 1초 만에 끝난다.
        r.hear(if i < 10 { long } else { ("", None) }, 3, dt);
        if r.hint == long {
            shown[r.page(3)] += dt;
        }
    }
    assert_eq!(r.hint.0, "");
    assert!(shown.iter().all(|t| (t - EACH).abs() < 0.25), "{shown:?}");
}
/// 싸우다 다른 안내가 급하면 바로 바뀐다. 밀려난 안내는 다음에 읽던 장부터 이어진다.
#[test]
fn a_hint_pushed_away_goes_on_from_its_page() {
    let mut r = Reader::default();
    let (long, cut) = (("긴 안내", Some(1)), ("지금 공격하세요", Some(0)));
    r.hear(long, 1, 0.);
    r.hear(long, 2, EACH + 0.2);
    assert_eq!(r.page(2), 1);
    r.hear(cut, 2, 0.1);
    assert_eq!((r.hint, r.page(1)), (cut, 0));
    r.hear(long, 1, 0.1);
    assert_eq!((r.hint, r.page(2)), (long, 1));
    // 한 장짜리는 상황과 함께 사라진다.
    r.hear(cut, 2, 0.1);
    r.hear(("", None), 1, 0.1);
    assert_eq!(r.hint.0, "");
}
