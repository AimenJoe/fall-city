use super::super::{
    board::tests::{Bench, HANDS, SCREENS, TONGUES},
    signs::{
        compose as write,
        tests::{cues, hints},
        Cues,
    },
};
use super::*;
use crate::text::tests::Dice;
use std::collections::BTreeSet;

fn gauge(width: f32) -> Gauge {
    Gauge {
        chapter: Default::default(),
        lent: false,
        echo_open: true,
        deaf: [false; 2],
        width,
        inset: [0.; 2],
        touch: true,
        large: false,
        swapped: false,
        ticks: 0,
        hp: 4,
        charge: 0.3,
        ready: true,
        marks: 2,
        cooldown: 12,
        slip: -1.,
        held: [false; 5],
        stick: None,
        key: None,
        first_aims: false,
        first_move: true,
        aimed: None,
        paper: None,
        lead: None,
        page: 0,
        clock: 0.,
    }
}
/// 아무렇게나 섞은 순간 하나.
fn moment(
    d: &mut Dice,
    c: &Cues,
    (touch, pad): (bool, bool),
    large: bool,
    notch: f32,
) -> (Gauge, Cues) {
    let mut unit = || d.range(0., 1.);
    let at = |a: f32, b: f32| vec2(a * c.width, b * 540.);
    let on = |k: f32| k < 0.5;
    let stick = (at(unit() * 0.5, unit()), at(unit() - 0.5, unit() - 0.5));
    let g = Gauge {
        inset: [notch, notch],
        touch,
        large,
        swapped: on(unit()),
        ticks: (unit() * 1000.) as u64,
        hp: (unit() * 7.) as u8,
        marks: (unit() * 4.) as usize,
        cooldown: (unit() * 30.) as u8,
        held: [on(unit()); 5],
        stick: on(unit()).then_some(stick),
        key: c.key,
        first_aims: on(unit()),
        aimed: on(unit()).then(|| at(unit(), unit())),
        lead: Some(Lead {
            me: at(0.2 + 0.6 * unit(), 0.2 + 0.6 * unit()),
            // 화면 밖의 종.
            bell: vec2(-900., -900.),
            way: unit() * std::f32::consts::TAU,
        }),
        page: (unit() * 3.) as usize,
        clock: unit() * 30.,
        ..gauge(c.width)
    };
    let c = Cues {
        touch,
        pad,
        large,
        ..c.clone()
    };
    (g, c)
}
/// 화면에 붙은 어떤 것도 다른 것을 덮지 않고, 저마다 받은 자리 안에만 그린다.
/// 새로 그리는 것은 `Item`에 이름을 얻으므로 저절로 함께 견준다.
#[test]
fn nothing_on_the_screen_covers_another() {
    let mut met = BTreeSet::new();
    let mut d = Dice(11);
    for tongue in TONGUES {
        let bench = Bench::new(tongue);
        let (hints, t) = (hints(bench.words), bench.words);
        for (n, &hint) in hints.iter().enumerate() {
            for (k, (width, left, _)) in SCREENS.into_iter().enumerate() {
                for hand in HANDS {
                    for large in [false, true] {
                        let c = Cues {
                            hint: if n % 9 == 8 { "" } else { hint },
                            key: [None, Some((n + k) % 6), Some(1)][(n + k) % 3],
                            skill: if n % 4 == 3 {
                                ""
                            } else {
                                t.skills[(n + k) % t.skills.len()]
                            },
                            arrived: (n % 2 == 0).then(|| t.places[(n + k) % t.places.len()]),
                            warning: n % 3 == 0,
                            ..cues(width)
                        };
                        let (g, c) = moment(&mut d, &c, hand, large, left - 26.);
                        let signs = bench.with(|m| write(&c, m));
                        let sheet = compose(&g, &signs);
                        let what = || format!("{tongue:?} {hand:?} {large} {c:?} {g:?}");
                        if let Some((a, b)) = sheet.clashes().first() {
                            panic!(
                                "{:?} {:?} / {:?} {:?}\n{}",
                                a.item,
                                a.shape,
                                b.item,
                                b.shape,
                                what()
                            );
                        }
                        for s in sheet.seats() {
                            met.insert(format!("{:?}", s.item));
                            let room = s.shape;
                            for q in s.ink.iter().flat_map(|q| q.reach()) {
                                assert!(holds(room, q), "{:?} {room:?} {q:?}\n{}", s.item, what());
                            }
                        }
                        // 화살표는 늘 설 곳을 찾고, 노치 밑에 서지 않는다.
                        let arrow = sheet.seats().iter().find(|s| s.item == Item::Arrow);
                        {
                            let r = arrow.unwrap_or_else(|| panic!("{}", what())).shape.bounds();
                            assert!(r.right() > g.inset[0] + 27. && r.x < width - g.inset[1] - 27.);
                        }
                    }
                }
            }
        }
    }
    let all = 1 + 1 + 1 + 2 + 1 + 5 + 1 + 1 + 4;
    assert_eq!(met.len(), all, "{met:?}");
}
fn holds(room: Shape, q: Shape) -> bool {
    match (room, q) {
        (Shape::Disc(p, r), Shape::Disc(c, k)) => p.distance(c) + k <= r + 0.1,
        (Shape::Disc(p, r), Shape::Slab(b)) => {
            let far = (p - b.point()).abs().max((b.point() + b.size() - p).abs());
            far.length() <= r + 0.1
        }
        (Shape::Slab(b), q) => {
            let a = q.bounds();
            a.x >= b.x - 0.1
                && a.y >= b.y - 0.1
                && a.right() <= b.right() + 0.1
                && a.bottom() <= b.bottom() + 0.1
        }
    }
}
/// 화살표는 종을 따라 조금씩 움직인다. 비켜 설 때도 이리저리 튀지 않는다.
#[test]
fn the_arrow_slides_around_what_is_in_its_way() {
    let bench = Bench::new(TONGUES[0]);
    for (touch, pad) in HANDS {
        let c = Cues {
            hint: bench.words.next_bell,
            skill: bench.words.skills[2],
            touch,
            pad,
            ..cues(1170.)
        };
        let signs = bench.with(|m| write(&c, m));
        let at = |deg: f32| {
            let lead = Lead {
                me: vec2(560., 300.),
                bell: vec2(-900., -900.),
                way: deg.to_radians(),
            };
            let g = Gauge {
                touch,
                lead: Some(lead),
                ..gauge(1170.)
            };
            let sheet = compose(&g, &signs);
            let seat = sheet.seats().iter().find(|s| s.item == Item::Arrow);
            seat.map(|s| s.shape.bounds().center()).unwrap()
        };
        let mut jumps = vec![];
        for k in 0..3600 {
            let (a, b) = (at(k as f32 * 0.1), at((k + 1) as f32 * 0.1));
            if a.distance(b) > 14. {
                jumps.push((k, a, b));
            }
        }
        // 조이스틱의 모서리를 돌 때와, 글의 끝을 지날 때뿐이다.
        assert!(jumps.len() <= 4, "{touch} {jumps:?}");
    }
}

#[test]
fn life_and_rewind_read_by_shape_without_colour() {
    let bench = Bench::new(TONGUES[0]);
    let signs = bench.with(|m| write(&cues(1170.), m));
    let mut g = gauge(1170.);
    g.inset[0] = 94.;
    for hp in 0..=6 {
        g.hp = hp;
        g.echo_open = false;
        let hud = compose(&g, &signs);
        assert!(!hud.seats().iter().any(|s| s.item == Item::Dial));
        let life = hud.seats().iter().find(|s| s.item == Item::Life).unwrap();
        assert!(life.shape.bounds().x > g.inset[0]);
        assert_eq!(
            life.ink
                .iter()
                .filter(|s| matches!(s,Stroke::Slab(r,_) if r.h==17.))
                .count(),
            usize::from(hp)
        );
    }
    g.echo_open = true;
    for (charge, ready) in [(0., false), (0.5, false), (1., false), (1., true)] {
        (g.charge, g.ready) = (charge, ready);
        let hud = compose(&g, &signs);
        let track = hud.seats().iter().find(|s| s.item == Item::Dial).unwrap();
        assert_eq!(
            track.ink.iter().any(|s| matches!(s, Stroke::Diamond(..))),
            ready
        );
        assert_eq!(
            track
                .ink
                .iter()
                .filter(|s| matches!(s, Stroke::Slab(..)))
                .count(),
            2 + usize::from(charge > 0.)
        );
    }
}

#[test]
fn market_paper_only_clears_the_idle_dodge_plate() {
    let mut g = gauge(844. * 540. / 390.);
    g.cooldown = 0;
    for swapped in [false, true] {
        g.swapped = swapped;
        let i = (0..5).find(|&i| action(swapped, i) == DODGE).unwrap();
        let (center, radius) = button(g.width, g.large, i);
        let opacity = |g: &Gauge| {
            let mut out = Sheet::default();
            touch(g, None, 0., i, &mut out);
            let seat = &out.seats()[0];
            assert!(matches!(seat.shape, Shape::Disc(p,r) if p == center && r == radius+3.));
            let Stroke::Disc(p, r, c) = seat.ink[0] else {
                panic!()
            };
            assert_eq!((p, r), (center, radius));
            c.a
        };
        g.paper = None;
        let normal = opacity(&g);
        g.paper = Some(center);
        assert!(opacity(&g) < normal);
        g.held[i] = true;
        assert!(opacity(&g) > normal);
        g.held[i] = false;
        g.cooldown = 12;
        assert_eq!(opacity(&g), normal);
        g.cooldown = 0;
    }
}
