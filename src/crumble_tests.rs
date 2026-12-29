//! 도시가 무너지는 기준(docs/decisions/0014-open-city.md)을 탐험의 몸으로 잰다.
use crate::{
    collision::Aabb,
    ground::Ground,
    hook::{
        crumble::{Ruin, State, STAY},
        Cell, Tile, BODY, TILE,
    },
    input::Actions,
    open_tests::{hull, run, Dice, Hand, STILL},
    scene::Scene,
    tuning::Tuning,
    world::World,
};
use macroquad::math::{vec2, Vec2};

fn city(ruined: bool) -> World {
    let mut w = World::new(Scene::City);
    if !ruined {
        w.line.ruin = None;
    }
    w
}
fn ruin(w: &World) -> &Ruin {
    w.line.ruin.as_ref().unwrap()
}
/// 발을 `foot`에 놓는다.
fn put(w: &mut World, foot: Vec2) {
    let b = &mut w.player.body;
    (b.x, b.y) = (foot.x - 14., foot.y - 48.);
    (w.player.vx, w.player.vy) = (0., 0.);
}
/// 1분에 몇 번인가. 발밑이 끊긴 것, 화면 안에서 떨어진 조각, 맞은 것.
#[derive(Debug, Default)]
struct Life {
    cut: f32,
    shown: f32,
    hit: f32,
    speed: f32,
    /// 쉼터 밖에서 한자리에 8초 넘게 있던 몫.
    still: f32,
}
const SECS: usize = 120;
/// `lazy`는 몸이 뜨거나 금이 절반 넘게 갔을 때만 한 번 거는 쉬는 손이다.
fn live(seed: u32, lazy: bool, ruined: bool) -> Life {
    let mut w = city(ruined);
    // 쉼터와 배우는 거리의 밖에서 시작한다.
    put(&mut w, vec2(86., 54.) * TILE);
    let (mut hand, mut dice) = (Hand::new(seed), Dice(seed * 7919 + 77));
    let (mut o, mut woke, mut face, mut tilt) = (Life::default(), 0, 1f32, 40f32);
    let (mut spot, mut since) = (Vec2::ZERO, 0);
    for i in 0..SECS * 60 {
        // 적이 아니라 도시만 잰다.
        w.enemies.iter_mut().for_each(|e| e.hp = 0);
        w.route.wins = u16::MAX;
        let on = w.line.ruin.as_ref().map_or(vec![], |r| r.touched(&w.line));
        let a = if lazy {
            let cracked = on.iter().any(|&k| ruin(&w).pieces[k].strain() > 0.5);
            let alarmed = !w.player.grounded && !w.line.hanging() || cracked;
            woke = if alarmed { woke + 1 } else { 0 };
            let press = woke % 60 == 18;
            if press {
                tilt = 20. + 60. * dice.unit();
                if dice.unit() < 0.3 {
                    face = -face;
                }
            }
            let r = tilt.to_radians();
            Actions {
                hook: press,
                hook_held: woke % 60 >= 18 && woke % 60 < 23,
                lean: vec2(r.cos() * face, -r.sin()),
                ..STILL
            }
        } else {
            hand.next(&w, i)
        };
        let falling = |w: &World| -> Vec<bool> {
            let all = w.line.ruin.iter().flat_map(|r| &r.pieces);
            all.map(|p| matches!(p.state, State::Falling { .. }))
                .collect()
        };
        let (before, hp, deaths) = (falling(&w), w.player.hp, w.route.deaths);
        let was = hull(&w);
        w.step(a, Tuning::default());
        w.line.events.clear();
        w.events.clear();
        let b = hull(&w);
        assert!(w.line.map.clear(&b), "{seed} {i} {b:?}");
        o.hit += f32::from(u8::from(w.player.hp < hp));
        for (k, now) in falling(&w).into_iter().enumerate() {
            if now && !before[k] {
                o.cut += f32::from(u8::from(on.contains(&k)));
                o.shown += f32::from(u8::from(ruin(&w).pieces[k].near_hero(&w.line)));
            }
        }
        if w.route.deaths == deaths {
            o.speed += vec2(b.x - was.x, b.y - was.y).length() / (SECS * 60) as f32;
        }
        let at = vec2(b.x, b.y);
        if (at - spot).length() > 260. || Ruin::sheltered(&w.line) || i + 1 == SECS * 60 {
            let k = (i - since) as f32 / 60.;
            if k > 8. {
                o.still += k / SECS as f32;
            }
            (spot, since) = (at, i);
        }
    }
    let m = SECS as f32 / 60.;
    Life {
        cut: o.cut / m,
        shown: o.shown / m,
        hit: o.hit / m,
        ..o
    }
}
fn mean(lazy: bool, ruined: bool) -> Life {
    const N: u32 = 24;
    let all: Vec<_> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..N)
            .map(|k| scope.spawn(move || live(k, lazy, ruined)))
            .collect();
        hands.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let of = |f: fn(&Life) -> f32| all.iter().map(f).sum::<f32>() / N as f32;
    let o = Life {
        cut: of(|l| l.cut),
        shown: of(|l| l.shown),
        hit: of(|l| l.hit),
        speed: of(|l| l.speed),
        still: of(|l| l.still),
    };
    println!("lazy {lazy}, 무너지면 {ruined}: {o:.2?}");
    o
}
/// 다니는 손은 끊기거나 다치는 일이 드물고, 등 뒤에서 도시가 무너지는 것을 본다.
#[test]
fn moving_hands_see_the_city_fall_and_are_rarely_cut_off() {
    let (calm, l) = (mean(false, false), mean(false, true));
    assert!(
        l.cut < 1. && l.hit < 1. && (5. ..30.).contains(&l.shown),
        "{l:?}"
    );
    assert!(l.speed > calm.speed * 0.95);
}
/// 쉼터 밖에서 쉬기만 하는 손도 오래 멈춰 있지 못한다.
#[test]
fn a_resting_hand_is_moved_on_outside_a_shelter() {
    let (calm, l) = (mean(true, false), mean(true, true));
    assert!(l.still < calm.still * 0.5, "{l:?}");
}
/// 종 곁과 첫 문 앞에서는 얼마든지 쉰다.
#[test]
fn shelters_never_shake() {
    let mut w = city(true);
    // 적이 건드리지 않게 비운다.
    w.enemies.clear();
    w.route.wins = u16::MAX;
    run(&mut w, STILL, 1200);
    assert!(w.player.grounded);
    for i in 0..w.line.bells.len() {
        let foot = w.line.bells[i].at + vec2(0., TILE * 0.5);
        put(&mut w, foot);
        run(&mut w, STILL, 30);
        let at = w.player.body.y;
        run(&mut w, STILL, 600);
        assert!(w.player.grounded && w.player.body.y == at, "{i}");
    }
}
/// 떠난 자리가 무너진 뒤 그림자로 되돌아와도, 몸은 묻히지 않고 다시 움직인다.
#[test]
fn a_rewind_into_a_fallen_place_leaves_the_body_free() {
    let count = ruin(&city(true)).pieces.len();
    let mut fell = 0;
    for k in 0..count {
        let mut w = city(true);
        let (low, high) = (ruin(&w).pieces[k].low, ruin(&w).pieces[k].high);
        let foot = vec2((low.x + high.x) * 0.5, low.y);
        put(&mut w, foot);
        if !w.line.map.clear(&hull(&w)) {
            continue;
        }
        run(&mut w, STILL, 95);
        // 되짚기 시작하는 틱에 디딘 조각을 떨어뜨린다.
        let r = w.line.ruin.as_mut().unwrap();
        for p in &mut r.pieces {
            p.state = State::Cracked {
                held: STAY,
                left: 0,
            };
        }
        let press = Actions {
            echo: true,
            ..STILL
        };
        run(&mut w, press, 1);
        for i in 0..240 {
            run(&mut w, STILL, 1);
            assert!(w.line.map.clear(&hull(&w)), "{k} {i}");
        }
        assert_eq!(w.echo.uses, 1);
        fell += u32::from(w.player.body.bottom() > foot.y + 20.);
        // 갇히지 않았다. 뛰어오를 수 있다.
        let y = w.player.body.y;
        let jump = Actions {
            jump: true,
            jump_held: true,
            ..STILL
        };
        let high = (0..90).fold(y, |low, i| {
            run(&mut w, if i % 30 == 0 { jump } else { STILL }, 1);
            low.min(w.player.body.y)
        });
        assert!(high < y - 4. || !w.player.grounded, "{k}");
    }
    println!("{count} / {fell}");
    assert!(fell * 2 > count as u32);
}
/// 되돌아오는 돌은 몸도, 되짚을 자취도 덮지 않는다.
#[test]
fn stone_never_grows_back_over_a_trail() {
    let mut w = city(true);
    let k = 0;
    let (low, high) = (ruin(&w).pieces[k].low, ruin(&w).pieces[k].high);
    put(&mut w, vec2((low.x + high.x) * 0.5, low.y));
    run(&mut w, STILL, 91);
    assert!(w.echo.passes(low - vec2(0., 20.), high));
    let far = vec2(low.x + 3000., low.y);
    assert!(!w.echo.passes(far, far + vec2(40., 40.)));
}
/// 검은 벽돌에 몸이 지날 길을 내고, 금 간 기둥은 베면 뜯어져 덩어리가 떨어진다.
#[test]
fn the_sword_opens_bricks_and_drops_a_slab() {
    let mut w = city(true);
    let map = &w.line.map;
    // 한쪽이 트인 벽돌 벽 앞.
    let wall = (1..map.h - 1)
        .flat_map(|y| (3..map.w - 3).map(move |x| Cell(x, y)))
        .find(|&Cell(x, y)| {
            let is = |dx: i32, dy: i32, t: Tile| map.get(Cell(x + dx, y + dy)) == t;
            is(0, 0, Tile::Brick)
                && is(0, -1, Tile::Brick)
                && [-1, -2]
                    .iter()
                    .all(|&d| is(d, 0, Tile::Air) && is(d, -1, Tile::Air))
                && map.get(Cell(x - 1, y + 1)).blocks()
        })
        .unwrap();
    put(&mut w, vec2(wall.0 as f32 - 0.5, wall.1 as f32 + 1.) * TILE);
    w.player.face = 1.;
    let cut = Actions {
        attack: true,
        ..STILL
    };
    run(&mut w, cut, 1);
    run(&mut w, STILL, 40);
    assert_eq!(w.line.map.get(wall), Tile::Air);
    assert_eq!(w.line.map.get(Cell(wall.0, wall.1 - 1)), Tile::Air);

    let mut w = city(true);
    let slabs = w.line.slabs.len();
    assert!(slabs > 0);
    let crack = (0..w.line.map.h * w.line.map.w)
        .map(|i| Cell(i % w.line.map.w, i / w.line.map.w))
        .filter(|&c| w.line.map.get(c) == Tile::Crack);
    for c in crack.collect::<Vec<_>>() {
        w.line.blast(c.mid(), 30.);
    }
    assert!(w.line.slabs.iter().any(|s| s.falling));
    for _ in 0..600 {
        run(&mut w, STILL, 1);
        assert!(w.line.map.clear(&hull(&w)));
    }
    assert!(w.line.slabs.iter().all(|s| !s.falling));
}
/// 모두 무너져도 위로 걸 데가 있고, 화면 밖에서 되돌아온다.
#[test]
fn a_fallen_city_still_holds_the_hook_and_grows_back() {
    let mut w = city(true);
    w.enemies.clear();
    w.route.wins = u16::MAX;
    let mut r = w.line.ruin.take().unwrap();
    let whole: Vec<Cell> = r.pieces.iter().flat_map(|p| p.cells.clone()).collect();
    for p in &mut r.pieces {
        p.state = State::Cracked {
            held: STAY,
            left: 0,
        };
    }
    w.line.ruin = Some(r);
    run(&mut w, STILL, 600);
    assert!(whole.iter().all(|&c| w.line.map.get(c) == Tile::Air));
    let s = &mut w.line;
    let home = s.hero.at;
    let (mut hit, mut all) = (0, 0);
    for y in 8..s.map.h - 2 {
        for x in 1..s.map.w - 1 {
            let at = vec2(x as f32, y as f32) * TILE + vec2(5., 4.);
            if !s.map.clear(&Aabb::new(at.x, at.y, BODY.x, BODY.y)) {
                continue;
            }
            s.hero.at = at;
            s.hero.ground = false;
            for deg in [30f32, 60., 90., 120., 150.] {
                let r = deg.to_radians();
                s.stick = vec2(r.cos(), -r.sin());
                hit += i32::from(s.aim().mark != crate::hook::Mark::Empty);
                all += 1;
            }
        }
    }
    s.hero.at = home;
    println!("모두 무너지면 걸리는 수 {:.3}", hit as f32 / all as f32);
    assert!(hit * 10 > all * 8);
    run(&mut w, STILL, 1300);
    let near = |c: &Cell| {
        let d = (c.mid() - home).abs();
        d.x < 900. && d.y < 700.
    };
    assert!(whole
        .iter()
        .filter(|c| !near(c))
        .all(|&c| w.line.map.get(c) == Tile::Stone));
}
/// 처음 하는 손. 1~4초마다 한 번, 걷거나 뛰거나 아무 위쪽으로 걸어 본다. 땅울림의 수와, 적이 곁에 있을 때의 수.
fn first_hand(seed: u32) -> (u32, u32) {
    let mut w = World::new(Scene::City);
    let mut d = Dice(seed * 7919 + 13);
    let foot = w.line.map.crabs[seed as usize % w.line.map.crabs.len()];
    (w.player.body.x, w.player.body.y) = (foot.x - 100., foot.y - 48.);
    w.unbury();
    let (mut next, mut begun, mut act, mut lean) = (30, 0, 9, Vec2::ZERO);
    let (mut tossed, mut fought) = (0, 0);
    for i in 0..60 * 120 {
        if i == next {
            next = i + 60 + (d.unit() * 180.) as usize;
            act = (d.unit() * 6.) as u32;
            let a = (20. + 140. * d.unit()).to_radians();
            (lean, begun) = (vec2(a.cos(), -a.sin()), i);
        }
        let n = i - begun;
        let hook = (2..9).contains(&act);
        let a = Actions {
            axis: if act < 2 && n < 40 {
                act as f32 * 2. - 1.
            } else {
                0.
            },
            jump: act == 1 && n == 20,
            lean: if hook { lean } else { Vec2::ZERO },
            hook: hook && n == 0,
            hook_held: hook && n < 20,
            attack: act == 0 && n % 20 == 5,
            ..STILL
        };
        w.player.hp = 6;
        let was = w.line.ruin.as_ref().unwrap().idle;
        let me = w.line.hero.at;
        w.step(a, Tuning::default());
        w.line.events.clear();
        w.events.clear();
        if was >= crate::hook::crumble::REST - 1 && w.line.ruin.as_ref().unwrap().idle == 0 {
            tossed += 1;
            let near = w
                .line
                .foes
                .iter()
                .any(|f| f.alive() && (f.mid() - me).abs().cmplt(vec2(240., 110.)).all());
            fought += u32::from(near);
        }
    }
    (tossed, fought)
}
/// 애쓰는 사람과 싸우는 사람은 땅울림에 덜 걸린다.
#[test]
fn a_trying_hand_is_seldom_tossed() {
    let all: Vec<_> = (0..60).map(first_hand).collect();
    let rate = |n: u32| n as f32 / 120.;
    let tossed = rate(all.iter().map(|t| t.0).sum());
    let fought: u32 = all.iter().map(|t| t.1).sum();
    println!("60초에 땅이 울린 수 {tossed:.2}, 적과 {fought}");
    // 규칙을 고치기 전에는 4.4번과 68번이었다.
    assert!(tossed < 3. && fought <= 4);
}
/// 땅이 울리기 전에는 늘 1초쯤 떨림으로 알린다. 떠 있는 곳이나 쉼터에서는 알리지도 울리지도 않는다.
#[test]
fn the_ground_warns_a_second_before_it_shakes() {
    let mut w = city(true);
    // 거리 한가운데. 종에서 멀고 단단하다.
    put(&mut w, vec2(86., 54.) * TILE);
    let mut warned = 0;
    for _ in 0..600 {
        w.enemies.iter_mut().for_each(|e| e.hp = 0);
        run(&mut w, STILL, 1);
        match ruin(&w).alarm {
            Some((at, k)) => {
                warned += 1;
                assert!((at - w.line.hero.at).length() < 80. && (0. ..=1.).contains(&k));
            }
            None if warned > 0 => break,
            None => {}
        }
    }
    assert!((55..=60).contains(&warned) && w.player.vy < -5., "{warned}");
}
/// 배우는 거리의 돌은 하나도 무너지지 않고, 오래 서 있어도 땅이 울리지 않는다.
#[test]
fn the_first_street_is_firm() {
    let w = city(true);
    assert!(w.line.map.nursery(w.line.map.start));
    for c in ruin(&w).pieces.iter().flat_map(|p| &p.cells) {
        assert!(!w.line.map.nursery(c.mid()), "{} {}", c.0, c.1);
    }
    for x in [5., 24., 40., 52.] {
        let mut w = city(true);
        put(&mut w, vec2(x, 54.) * TILE);
        for _ in 0..900 {
            run(&mut w, STILL, 1);
            assert!(ruin(&w).alarm.is_none() && w.player.vy >= 0., "{x}");
        }
    }
}
/// 예고가 뜬 채로 쓰러지면 떨림은 그치고, 떨어지던 돌은 마저 떨어진다.
#[test]
fn falling_down_ends_the_warning_but_not_the_stones() {
    let mut w = city(true);
    w.enemies.clear();
    w.route.wins = u16::MAX;
    put(&mut w, vec2(86., 54.) * TILE);
    for _ in 0..400 {
        run(&mut w, STILL, 1);
        if ruin(&w).alarm.is_some() {
            break;
        }
    }
    assert!(ruin(&w).alarm.is_some());
    w.line.ruin.as_mut().unwrap().pieces[0].state = State::Falling { drop: 0., v: 0. };
    w.player.hp = 0;
    run(&mut w, STILL, 12);
    assert!(w.line.hero.down > 0 && ruin(&w).alarm.is_none());
    assert!(!matches!(ruin(&w).pieces[0].state, State::Falling { drop, .. } if drop == 0.));
}
