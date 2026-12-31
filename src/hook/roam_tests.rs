//! 큰 도시에서 집중 보상과 나는 적 걸기를 다시 잰다. 걸 데와 막힌 데가 방보다 훨씬 많다.
use super::{city_tests::Live, *};
use crate::{
    collision::Aabb,
    combat::Motion,
    enemy::{Enemy, Kind},
    ground::Ground,
    input::Actions,
    open_tests::Dice,
    scene::Scene,
    tuning::Tuning,
    world::World,
};
/// 누르는 길이와 쉬는 길이(화면 장)를 바꿔 가며 줄곧 겨눠 거는 손.
#[derive(Clone, Copy, Debug)]
struct Hand {
    hold: u32,
    rest: u32,
}
/// 실제 시간에서 느려진 몫, 바닥난 채 겨눈 몫, 공중에 있던 몫.
#[derive(Clone, Copy, Default, Debug)]
struct Share {
    slow: f32,
    dry: f32,
    air: f32,
}
fn roam(seed: u32, hand: Hand, bonus: bool) -> Share {
    const N: u32 = 90 * 60;
    let mut l = Live::of(Scene::City);
    l.w.enemies.clear();
    (l.w.player.body.x, l.w.player.body.y) = (17.5 * TILE - 14., 54. * TILE - 48.);
    let mut dice = Dice(seed * 7919 + 13);
    let (mut face, mut tilt) = (if seed.is_multiple_of(2) { 1. } else { -1. }, 40.);
    let (mut o, mut last) = (Share::default(), Vec2::ZERO);
    for i in 0..N {
        let k = i % (hand.hold + hand.rest);
        if k == 0 {
            tilt = 15. + 60. * dice.unit();
        }
        if i % 120 == 119 {
            let at = l.w.line.hero.at;
            if (at - last).length() < 60. {
                face = -face;
            }
            last = at;
        }
        if !bonus {
            l.w.line.focus.run = 0;
        }
        l.w.enemies.clear();
        l.w.route.wins = u16::MAX;
        let a = f32::to_radians(tilt);
        let lean = vec2(a.cos() * face, -a.sin());
        l.go(lean, (k == 0).then_some(hand.hold), Default::default());
        l.w.line.events.clear();
        l.w.events.clear();
        let f = l.w.line.focus;
        o.slow += f32::from(u8::from(f.depth() > 0.5));
        o.dry += f32::from(u8::from(f.steady() && f.left <= 0.));
        o.air += f32::from(u8::from(!l.w.player.grounded));
    }
    let n = N as f32;
    Share {
        slow: o.slow / n,
        dry: o.dry / n,
        air: o.air / n,
    }
}
fn mean(hand: Hand, bonus: bool) -> Share {
    const N: u32 = 16;
    let all: Vec<_> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..N)
            .map(|k| s.spawn(move || roam(k, hand, bonus)))
            .collect();
        hands.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let of = |f: fn(&Share) -> f32| all.iter().map(f).sum::<f32>() / N as f32;
    Share {
        slow: of(|s| s.slow),
        dry: of(|s| s.dry),
        air: of(|s| s.air),
    }
}
/// 잠시도 쉬지 않고 다시 겨눠도 제 속도로 가는 때가 4분의 1은 남는다. 0.2초만 쉬면 느려진 몫이 셋에 둘을 넘지 않는다.
/// 이어 걸어 더 차는 몫이 없으면 0.8초씩 겨누는 손이 바닥난 채 겨눈 몫이 0.13이었고, 있으면 0.02다.
#[test]
fn the_city_never_lets_a_hand_slow_time_for_good() {
    for hold in [24, 36, 48, 60, 90] {
        for (rest, most) in [(4, 0.75), (12, 0.66), (40, 0.5)] {
            let hand = Hand { hold, rest };
            let now = mean(hand, true);
            println!("{hand:?} {now:.2?}");
            assert!(now.slow < most && now.air > 0.7, "{hand:?} {now:?}");
        }
    }
    let hand = Hand { hold: 48, rest: 12 };
    let (now, before) = (mean(hand, true), mean(hand, false));
    println!("{now:.3?}, 더 차지 않으면 {before:.3?}");
    assert!(now.dry < 0.04 && before.dry > 0.09);
}
/// 넓은 빈자리의 한가운데. 도시 여기저기서 고른다.
fn skies(m: &Map) -> Vec<Vec2> {
    let open =
        |x: i32, y: i32| (-2..=2).all(|d| (-1..=1).all(|u| m.get(Cell(x + d, y + u)) == Tile::Air));
    (4..m.h - 4)
        .flat_map(|y| (4..m.w - 4).map(move |x| (x, y)))
        .filter(|&(x, y)| (x * 7 + y * 13) % 41 == 0 && open(x, y))
        .map(|(x, y)| vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE)
        .collect()
}
/// `sky`에 뜬 적을 `from`에서 쏜다. 줄이 닿으면 끌려와 앞에 서고, 곧 베이고, 돌에 묻히지 않고, 다시 제자리를 잡고 난다.
/// 돌려주는 값은 줄이 닿았는가, 베였는가, 끌려오며 좌우로 떤 틱의 수다.
fn reel(sky: Vec2, from: Vec2) -> (bool, bool, u32) {
    let go = |w: &mut World, a: Actions| {
        w.player.hurt = 40;
        w.step(a, Tuning::default());
        w.line.freeze = w.freeze;
    };
    let mut w = World::new(Scene::City);
    (w.player.body.x, w.player.body.y) = (from.x - 14., from.y - 48.);
    w.enemies = vec![Enemy::at(Kind::Flyer, sky + vec2(0., 14.))];
    (w.enemies[0].hp, w.enemies[0].max_hp) = (30, 30);
    w.route.wins = u16::MAX;
    go(&mut w, Actions::default());
    let b = w.enemies[0].body;
    let to = vec2(b.mid(), b.y + b.h * 0.5) - w.line.hero.chest();
    let shot = Actions {
        hook: true,
        lean: to.normalize(),
        ..Default::default()
    };
    go(&mut w, shot);
    let (mut held, mut served, mut cut) = (false, None, false);
    let (mut last, mut step, mut shakes) = (w.enemies[0].body.x, 0., 0);
    for i in 0..600 {
        let attack = served.is_some_and(|s| i == s + 2);
        go(
            &mut w,
            Actions {
                attack,
                ..Default::default()
            },
        );
        let (e, b) = (&w.enemies[0], w.enemies[0].body);
        let core = Aabb::new(b.x + 2., b.y + 2., b.w - 4., b.h - 4.);
        assert!(w.line.map.clear(&core), "{sky} {from}: 돌에 묻혔다");
        held |= e.motion == Motion::Pulled;
        let dx = b.x - last;
        shakes += u32::from(held && served.is_none() && dx * step < 0. && dx.abs() > 8.);
        (last, step) = (b.x, dx);
        if held && e.motion == Motion::Air {
            served.get_or_insert(i);
        }
        cut |= served.is_some_and(|s| i <= s + 24) && e.hp < 30;
        if !held && i > 60 {
            return (false, false, 0);
        }
        let home = e.motion == Motion::Free && (e.roost - b.y).abs() < 1.;
        if served.is_some_and(|s| i > s + 24) && home {
            return (true, cut, shakes);
        }
    }
    panic!("{sky} {from}: 제자리로 날아오르지 못한다");
}
/// 도시의 벽과 널빤지와 처마 사이에서도 나는 적이 끌려와 검에 닿는다.
#[test]
fn a_flyer_is_reeled_in_anywhere_in_the_city() {
    let m = World::new(Scene::City).line.map;
    let (mut shots, mut held, mut cuts, mut shakes) = (0, 0, 0, 0);
    for sky in skies(&m) {
        for (deg, far) in [
            (20f32, 160.),
            (50., 240.),
            (160., 160.),
            (130., 240.),
            (0., 300.),
            (-30., 200.),
        ] {
            let from = sky - Vec2::from_angle(-deg.to_radians()) * far;
            let size = vec2(BODY.x, BODY.y);
            let body = Aabb::new(from.x - size.x * 0.5, from.y - size.y, size.x, size.y);
            if !m.clear(&body) {
                continue;
            }
            let (hit, cut, shook) = reel(sky, from);
            shots += 1;
            held += u32::from(hit);
            cuts += u32::from(cut);
            shakes += u32::from(shook > 1);
        }
    }
    println!("쏨 {shots}, 끌려옴 {held}, 벰 {cuts}, 떪 {shakes}");
    assert!(shots > 500 && held * 10 > shots * 9 && cuts * 100 > held * 98 && shakes == 0);
}
