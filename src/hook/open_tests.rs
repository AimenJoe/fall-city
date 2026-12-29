//! 결정 0014의 통과 기준을 재는 시험. 재미는 사람이 본다.
use super::{
    focus::{Feed, TICK},
    pilot::Pilot,
    *,
};
const CITY: &str = include_str!("open.txt");
/// 화면 한 장이 비추는 칸(23×13).
const VIEW: (i32, i32) = (11, 6);
struct Dice(u32);
impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}
/// 몇 초씩 한쪽으로 가며 옆과 위를 섞어 거는 손. `tilt`를 주면 그 각도로만 민다.
#[derive(Clone, Copy, Debug)]
struct Hand {
    every: usize,
    hold: u32,
    tilt: Option<f32>,
}
const TAP: Hand = Hand {
    every: 42,
    hold: 5,
    tilt: None,
};
const SLOW: Hand = Hand { every: 60, ..TAP };
const AIM: Hand = Hand { hold: 30, ..SLOW };
const STUBBORN: Hand = Hand {
    tilt: Some(45.),
    ..SLOW
};
#[derive(Default)]
struct Trip {
    /// 30초마다 본 화면 수.
    seen: Vec<f32>,
    speed: f32,
    falls: u32,
    /// 처음 자리에서 400px 밖으로 나간 때(초).
    out: Option<f32>,
}
fn roam(from: Option<Vec2>, seed: u32, hand: Hand, secs: usize) -> Trip {
    let mut d = Dice(seed * 7919 + 13);
    let mut s = Stage::with(CITY);
    if let Some(p) = from {
        s.hero = Hero::new(p);
    }
    let home = s.hero.at;
    let (mut feed, mut left, mut last) = (Feed::default(), 0, home);
    let (mut face, mut tilt) = (if seed.is_multiple_of(2) { 1. } else { -1. }, 30.);
    let (w, h) = (s.map.w, s.map.h);
    let (mut seen, mut n) = (vec![false; (w * h) as usize], 0);
    let mut o = Trip::default();
    for i in 0..secs * 60 {
        if let Some(t) = hand.tilt {
            tilt = t;
        } else if i % hand.every == 0 {
            tilt = -15. + 90. * d.unit();
            if d.unit() < 0.08 {
                face = -face;
            }
        }
        // 2초 동안 제자리면 돌아선다.
        if i % 120 == 119 {
            if (s.hero.at - last).length() < 60. {
                face = -face;
            }
            last = s.hero.at;
        }
        let press = i % hand.every == 10;
        if press {
            left = hand.hold;
        }
        let a = tilt.to_radians();
        let now = Input {
            stick: vec2(a.cos() * face, -a.sin()),
            hook: press,
            hook_held: left > 0,
            jump: i % 180 == 100 || s.hero.ground && i % 50 == 25,
            jump_held: true,
            attack: i % 40 == 5,
        };
        left = left.saturating_sub(1);
        let (was, down) = (s.hero.at, s.hero.down);
        feed.frame(&mut s, now, TICK, false);
        while let Some(a) = feed.tick() {
            s.step(a);
        }
        s.events.clear();
        o.falls += u32::from(down == 0 && s.hero.at.y > s.map.size().y);
        o.speed += (s.hero.at - was).length() / (secs * 60) as f32;
        if o.out.is_none() && (s.hero.at - home).length() > 400. {
            o.out = Some(i as f32 / 60.);
        }
        if i % 6 == 0 {
            let c = Cell::at(s.hero.chest());
            for y in (c.1 - VIEW.1).max(0)..=(c.1 + VIEW.1).min(h - 1) {
                for x in (c.0 - VIEW.0).max(0)..=(c.0 + VIEW.0).min(w - 1) {
                    n += i32::from(!std::mem::replace(&mut seen[(y * w + x) as usize], true));
                }
            }
        }
        if i % 1800 == 1799 {
            o.seen
                .push(n as f32 / ((VIEW.0 * 2 + 1) * (VIEW.1 * 2 + 1)) as f32);
        }
    }
    o
}
fn middle(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}
fn places(m: &Map, step: (usize, usize)) -> Vec<Vec2> {
    let mut out = vec![];
    for y in (1..m.h - 2).step_by(step.1) {
        for x in (1..m.w - 1).step_by(step.0) {
            let at = vec2(x as f32, y as f32) * TILE + vec2(5., 4.);
            if m.free(at, BODY) {
                out.push(at);
            }
        }
    }
    out
}
/// 기준 1과 2. 막 다루는 손으로 5분을 다녀도 아직 새 곳이 나온다. 떨어져도 쓰러지지 않는다.
#[test]
fn five_minutes_still_show_something_new() {
    std::thread::scope(|scope| {
        for hand in [TAP, SLOW, AIM] {
            scope.spawn(move || {
                let all: Vec<_> = (0..16).map(|k| roam(None, k, hand, 300)).collect();
                let at = |i: usize| middle(all.iter().map(|t| t.seen[i]).collect());
                let fresh = middle(all.iter().map(|t| t.seen[9] - t.seen[5]).collect());
                let speed = all.iter().map(|t| t.speed).sum::<f32>() / all.len() as f32;
                println!(
                    "{hand:?}: 본 화면 1분 {:.0}, 3분 {:.0}, 5분 {:.0}, 뒤 2분에 새로 {fresh:.1}, 속도 {speed:.1}",
                    at(1), at(5), at(9)
                );
                assert!(at(9) >= 25. && fresh >= 3. && speed > T.run);
                assert!(all.iter().all(|t| t.falls == 0));
            });
        }
    });
}
/// 기준 3. 도시 안 어디서나 위쪽 다섯 방향으로, 맨 위 여덟 칸(하늘)에서는 아래쪽 다섯 방향으로 쏘면 걸린다.
#[test]
fn something_is_in_reach_in_the_open_city() {
    let mut s = Stage::with(CITY);
    s.foes.clear();
    let rate = |s: &mut Stage, sky: bool| {
        let (mut hit, mut all) = (0, 0);
        for at in places(&s.map, (1, 1)) {
            if (at.y < 8. * TILE) != sky {
                continue;
            }
            s.hero.at = at;
            s.hero.ground = false;
            for deg in [30f32, 60., 90., 120., 150.] {
                let r = deg.to_radians();
                s.stick = vec2(r.cos(), if sky { r.sin() } else { -r.sin() });
                hit += i32::from(s.aim().mark != Mark::Empty);
                all += 1;
            }
        }
        hit as f32 / all as f32
    };
    let (city, sky) = (rate(&mut s, false), rate(&mut s, true));
    println!("걸리는 비율: 도시에서 위로 {city:.3}, 하늘에서 아래로 {sky:.3}");
    assert!(city > 0.9 && sky > 0.9);
}
/// 기준 4. 어디서 시작해도, 한쪽으로만 미는 손도 빠져나온다.
#[test]
fn no_place_keeps_a_careless_hand() {
    let all = places(&Stage::with(CITY).map, (8, 4));
    std::thread::scope(|scope| {
        for hand in [SLOW, AIM, STUBBORN] {
            let all = &all;
            scope.spawn(move || {
                let mut held = vec![];
                let mut out = vec![];
                for (k, &p) in all.iter().enumerate() {
                    match roam(Some(p + vec2(15., 62.)), k as u32, hand, 30).out {
                        Some(t) => out.push(t),
                        None => held.push(p / TILE),
                    }
                }
                println!(
                    "{hand:?}: {}곳, 가운데값 {:.1}초, 30초에 못 나온 곳 {held:?}",
                    all.len(),
                    middle(out)
                );
                assert!(held.len() * 100 <= all.len());
            });
        }
    });
}
/// 기준 5. 잘하는 손은 표지에서 표지로 모두 이어 가고, 맵 끝에서 끝까지 30초 안쪽이다.
#[test]
fn a_fluent_hand_links_every_landmark() {
    let s = Stage::with(CITY);
    let n = s.bells.len();
    let trips: Vec<_> = std::thread::scope(|scope| {
        let all: Vec<_> = (0..n)
            .map(|a| {
                let mut s = s.clone();
                s.foes.clear();
                scope.spawn(move || {
                    let from = s.bells[a].at;
                    let foot = (0..40)
                        .map(|k| from + vec2(-15., -42. + k as f32 * 4.))
                        .find(|p| s.map.free(*p, BODY))
                        .unwrap();
                    s.hero = Hero::new(foot + vec2(15., 62.));
                    (0..n)
                        .filter(|b| a != *b)
                        .map(|b| {
                            let mut s = s.clone();
                            let mut p = Pilot::new(&s, b);
                            let mut n = 0;
                            while !s.bells[b].rung && n < 60 * 60 {
                                let a = p.next(&s);
                                s.step(a);
                                s.events.clear();
                                n += 1;
                            }
                            (a, b, (from - s.bells[b].at).length(), n)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        all.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let lost: Vec<_> = trips.iter().filter(|t| t.3 >= 60 * 60).collect();
    let straight =
        trips.iter().map(|t| t.2).sum::<f32>() / trips.iter().map(|t| t.3 as f32).sum::<f32>();
    let across = s.map.size().x / straight / 60.;
    println!(
        "표지 {n}, 곧은 빠르기 {straight:.1}, 가로지르기 {across:.0}초, 1분에 못 간 짝 {lost:?}"
    );
    assert!(lost.len() * 50 <= trips.len() && (15. ..30.).contains(&across));
}
/// 하늘 길. 땅에 내려가지 않고도 양쪽 끝을 오간다.
#[test]
fn the_sky_road_goes_both_ways() {
    let mut s = Stage::with(CITY);
    s.foes.clear();
    let end = |left: bool| {
        let side = |x: f32| if left { -x } else { x };
        (0..s.bells.len())
            .filter(|&i| s.bells[i].at.y < 8. * TILE)
            .max_by(|&a, &b| side(s.bells[a].at.x).total_cmp(&side(s.bells[b].at.x)))
            .unwrap()
    };
    let ends = [end(true), end(false)];
    let all: Vec<_> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..12)
            .map(|k| {
                let mut s = s.clone();
                let (from, to) = (ends[k % 2], ends[1 - k % 2]);
                scope.spawn(move || {
                    let foot = s.bells[from].at + vec2(k as f32 * 6. - 30., TILE * 0.5);
                    s.hero = Hero::new(foot);
                    let mut p = Pilot::high(&s, to, 20);
                    let mut n = 0;
                    while !s.bells[to].rung && n < 60 * 90 {
                        let a = p.next(&s);
                        s.step(a);
                        s.events.clear();
                        n += 1;
                    }
                    (k % 2 == 0, n as f32 / 60.)
                })
            })
            .collect();
        runs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for right in [true, false] {
        let mut t: Vec<f32> = all.iter().filter(|r| r.0 == right).map(|r| r.1).collect();
        t.sort_by(f32::total_cmp);
        println!("하늘 길 오른쪽으로 {right}: {t:.0?}초");
        assert!(t[t.len() - 1] < 45.);
    }
}
/// 앞쪽 비스듬한 위의 가장 먼 데를 골라 거는 손이 틈 하나를 건너는 때(초).
fn cross(base: &Stage, from: i32, to: i32, seed: u32) -> Option<f32> {
    let face = if to > from { 1. } else { -1. };
    let mut d = Dice(seed * 7919 + 13);
    let mut s = base.clone();
    s.foes.clear();
    let c = from - (seed % 4) as i32 * face as i32;
    let y = (1..30)
        .find(|&y| {
            matches!(
                s.map.get(Cell(c, y)),
                Tile::Stone | Tile::Plank | Tile::Brick
            )
        })
        .unwrap();
    s.hero = Hero::new(vec2(c as f32 + 0.5, y as f32) * TILE);
    let (mut left, mut tilt) = (0, 45f32);
    let (mut stall, mut last) = (false, s.hero.at);
    for n in 0..60 * 15 {
        if (s.hero.at.x - to as f32 * TILE) * face > 0. {
            return Some(n as f32 / 60.);
        }
        if s.hero.at.y > 18. * TILE {
            break;
        }
        // 1초 동안 제자리면 놓고 위쪽으로 다시 건다.
        if n % 60 == 59 {
            stall = (s.hero.at - last).length() < 60.;
            last = s.hero.at;
        }
        let calm = (s.rope == Rope::Idle || stall) && s.hero.v.y > -3.;
        let press = calm && left == 0 && n % 6 == 0 && {
            let mut best = (40., 0.);
            for k in 0..7 {
                let t = 12. + 12. * k as f32 + 8. * d.unit();
                let r = t.to_radians();
                s.stick = vec2(face * r.cos(), -r.sin());
                let aim = s.aim();
                let to = aim.at - s.hero.chest();
                let far = if stall {
                    -to.y
                } else if to.length() < 120. {
                    0.
                } else {
                    to.x * face
                };
                if aim.mark != Mark::Empty && far > best.0 && aim.at.y < 15. * TILE {
                    best = (far, t);
                }
            }
            if best.1 > 0. {
                tilt = best.1;
            }
            best.1 > 0.
        };
        if press {
            left = 30;
            stall = false;
        }
        let r = tilt.to_radians();
        let a = Input {
            stick: vec2(face * r.cos(), -r.sin()),
            hook: press,
            hook_held: left > 24,
            jump: s.hero.ground && n % 40 == 20,
            jump_held: true,
            attack: false,
        };
        left = i32::max(left - 1, 0);
        s.step(a);
        s.events.clear();
    }
    None
}
/// 하늘 길의 틈마다, 앞만 보고 거는 손도 양쪽으로 건넌다.
#[test]
fn a_plain_hand_crosses_every_sky_gap() {
    let base = Stage::with(CITY);
    for (a, b) in [(79, 107), (110, 131), (134, 159)] {
        for (from, to) in [(a, b), (b, a)] {
            let ok: Vec<f32> = (0..60).filter_map(|k| cross(&base, from, to, k)).collect();
            println!(
                "가로 {from}에서 {to}까지: {}/60, {:.1}초",
                ok.len(),
                middle(ok.clone())
            );
            assert!(ok.len() >= 45);
        }
    }
}
