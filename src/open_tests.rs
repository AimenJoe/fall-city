//! 이어진 도시를 탐험의 몸으로 다닌다(docs/decisions/0014-open-city.md).
use crate::{
    collision::Aabb,
    combat::Motion,
    enemy::{Kind, Phase},
    ground::Ground,
    hook::{Cell, Tile, BODY, TILE},
    input::Actions,
    route::{Room, TO_CITY, TO_HALL},
    scene::Scene,
    tuning::Tuning,
    world::World,
};
use macroquad::math::{vec2, Vec2};

const UP: Actions = Actions {
    vertical: -1,
    ..STILL
};
pub(crate) const STILL: Actions = Actions {
    use_near: None,
    axis: 0.,
    vertical: 0,
    drop: false,
    jump: false,
    jump_held: false,
    attack: false,
    dodge: false,
    aim: 0,
    echo: false,
    hook: false,
    hook_held: false,
    lean: Vec2::ZERO,
};
pub(crate) fn run(w: &mut World, a: Actions, n: usize) {
    for _ in 0..n {
        w.step(a, Tuning::default());
    }
}
pub(crate) struct Dice(pub u32);
impl Dice {
    pub(crate) fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}
/// 막 다루는 손. 1초마다 옆과 위를 섞어 걸고, 뛰고, 베고, 가끔 내려가고 회피한다.
pub(crate) struct Hand {
    dice: Dice,
    face: f32,
    tilt: f32,
    last: Vec2,
}
impl Hand {
    pub(crate) fn new(seed: u32) -> Self {
        Self {
            dice: Dice(seed * 7919 + 13),
            face: if seed.is_multiple_of(2) { 1. } else { -1. },
            tilt: 30.,
            last: Vec2::ZERO,
        }
    }
    pub(crate) fn next(&mut self, w: &World, i: usize) -> Actions {
        if i.is_multiple_of(60) {
            self.tilt = -15. + 90. * self.dice.unit();
            if self.dice.unit() < 0.08 {
                self.face = -self.face;
            }
        }
        let at = vec2(w.player.body.x, w.player.body.y);
        if i % 120 == 119 {
            if (at - self.last).length() < 60. {
                self.face = -self.face;
            }
            self.last = at;
        }
        let a = self.tilt.to_radians();
        let lean = vec2(a.cos() * self.face, -a.sin());
        Actions {
            axis: self.face,
            lean,
            hook: i % 60 == 10,
            hook_held: (10..15).contains(&(i % 60)),
            jump: i % 180 == 100 || w.player.grounded && i % 50 == 25,
            jump_held: true,
            drop: i % 400 < 50,
            attack: i % 40 == 5,
            dodge: i % 330 == 200,
            echo: i % 700 == 600,
            ..STILL
        }
    }
}
pub(crate) fn hull(w: &World) -> Aabb {
    let b = w.player.body;
    Aabb::new(b.mid() - BODY.x * 0.5, b.bottom() - BODY.y, BODY.x, BODY.y)
}
#[test]
fn the_hall_opens_to_the_city_and_back_only_on_a_fresh_look_up() {
    let mut w = World::new(Scene::Explore);
    w.player.body.x = TO_CITY - 14.;
    // 문 앞에서 잠깐 올려다보거나 겨누는 것으로는 나가지 않는다.
    run(&mut w, UP, 12);
    run(&mut w, STILL, 2);
    let aim = Actions {
        hook_held: true,
        lean: vec2(0., -1.),
        ..UP
    };
    run(&mut w, Actions { hook: true, ..aim }, 1);
    run(&mut w, aim, 60);
    assert_eq!(w.route.room, Room::A);
    let mut w = World::new(Scene::Explore);
    w.player.body.x = TO_CITY - 14.;
    run(&mut w, UP, 20);
    assert_eq!((w.route.room, w.route.checkpoint), (Room::City, Room::City));
    assert!((w.player.body.mid() - TO_HALL).abs() < 1.);
    // 누르고 있던 위로는 되돌아가지 않는다. 놓았다가 다시 눌러야 한다.
    run(&mut w, UP, 90);
    assert_eq!(w.route.room, Room::City);
    run(&mut w, STILL, 1);
    run(&mut w, UP, 20);
    assert_eq!(w.route.room, Room::A);
    assert!((w.player.body.mid() - TO_CITY).abs() < 1.);
}
/// 몸은 돌에 묻히거나 바닥 아래로 빠지지 않고, 다시 읽는 때도 없다.
#[test]
fn a_careless_hand_roams_for_minutes_without_a_seam() {
    let all: Vec<_> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..12)
            .map(|seed| scope.spawn(move || roam(seed)))
            .collect();
        hands.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut seen: Vec<_> = all.iter().map(|t| t.0).collect();
    seen.sort_by(f32::total_cmp);
    let speed = all.iter().map(|t| t.1).sum::<f32>() / all.len() as f32;
    let deaths: u32 = all.iter().map(|t| t.2).sum();
    println!("180초에 본 화면 {seen:.0?}, 속도 {speed:.1}, 되돌아감 {deaths}");
    assert!(seen[seen.len() / 2] >= 15. && speed > Tuning::default().speed);
}
fn roam(seed: u32) -> (f32, f32, u32) {
    let mut w = World::new(Scene::City);
    let (mut hand, size) = (Hand::new(seed), w.line.map.size());
    let mut seen = std::collections::HashSet::new();
    let mut far = 0.;
    for i in 0..60 * 180 {
        let was = vec2(w.player.body.x, w.player.body.y);
        let deaths = w.route.deaths;
        // 이 손은 문을 열지 않는다.
        let a = hand.next(&w, i);
        w.step(a, Tuning::default());
        w.line.events.clear();
        w.events.clear();
        assert_eq!(w.route.room, Room::City);
        let b = hull(&w);
        assert!(w.line.map.clear(&b), "{seed} {i} {b:?}");
        assert!(b.bottom() <= size.y && b.x >= 0. && b.right() <= size.x);
        for e in w.enemies.iter().filter(|e| e.hp > 0) {
            assert!(
                matches!(e.motion, crate::combat::Motion::Pulled) || w.line.map.clear(&e.body),
                "{seed} {i} {:?} {:?} {b:?}",
                e.motion,
                e.body
            );
            assert!(e.body.bottom() <= size.y);
        }
        if w.route.deaths == deaths {
            far += (vec2(w.player.body.x, w.player.body.y) - was).length();
        }
        if i % 6 == 0 {
            let c = Cell::at(vec2(b.mid(), b.y));
            for y in c.1 - 6..=c.1 + 6 {
                for x in c.0 - 11..=c.0 + 11 {
                    if (0..w.line.map.w).contains(&x) && (0..w.line.map.h).contains(&y) {
                        seen.insert((x, y));
                    }
                }
            }
        }
    }
    (
        seen.len() as f32 / (23. * 13.),
        far / (60. * 180.),
        w.route.deaths,
    )
}
/// 널빤지에는 아래에서 올라서고, 아래와 점프로 내려온다.
#[test]
fn planks_hold_from_above_and_let_go_downward() {
    let mut w = World::new(Scene::City);
    // 문 위의 널빤지.
    let map = &w.line.map;
    let top = (0..map.h)
        .rev()
        .find(|&y| map.get(Cell(3, y)) == crate::hook::Tile::Plank)
        .unwrap() as f32
        * TILE;
    w.player.body.x = 3.5 * TILE - 14.;
    w.player.body.y = top - 60.;
    run(&mut w, STILL, 40);
    assert!(w.player.grounded && w.player.body.bottom() == top);
    let down = Actions {
        jump: true,
        drop: true,
        ..STILL
    };
    run(&mut w, down, 1);
    run(&mut w, STILL, 60);
    assert!(w.player.grounded && w.player.body.bottom() > top + 40.);
}
/// 종은 체력을 채우고, 쓰러지면 그 곁에서 다시 선다.
#[test]
fn a_bell_is_where_you_stand_up_again() {
    let mut w = World::new(Scene::City);
    for i in 0..w.line.bells.len() {
        let foot = w.line.bells[i].at + vec2(0., TILE * 0.5);
        w.player.body.x = foot.x - 14.;
        w.player.body.y = foot.y - 48.;
        w.player.hp = 2;
        run(&mut w, STILL, 1);
        assert_eq!((w.route.bell, w.player.hp), (Some(i as u8), 6));
        assert!(w.line.bells[i].rung);
        w.player.hp = 0;
        // 쓰러지는 몸짓이 다 끝나야 선다.
        run(&mut w, STILL, usize::from(crate::tuning::FALL) + 30);
        assert_eq!((w.player.hp, w.route.checkpoint), (6, Room::City));
        assert!((w.player.body.mid() - foot.x).abs() < 1., "{i}");
        assert!(w.line.map.clear(&hull(&w)) && w.player.grounded, "{i}");
    }
}
/// 틀에 건 종은 모두 바닥 바로 위에 있고, 걸어 지나가기만 해도 울린다.
#[test]
fn a_framed_bell_rings_as_you_walk_by() {
    let w = World::new(Scene::City);
    let framed: Vec<usize> = (0..w.line.bells.len())
        // 그림이 틀을 세우는 셈과 같다.
        .filter(|&i| {
            let top = w.line.bells[i].at - vec2(0., 24.);
            w.line.map.ray(top, vec2(0., -1.), 360.).is_none()
        })
        .collect();
    assert_eq!(framed.len(), 5);
    for i in framed {
        for face in [1., -1.] {
            let mut w = World::new(Scene::City);
            w.enemies.clear();
            w.route.wins = u16::MAX;
            let c = Cell::at(w.line.bells[i].at);
            assert!(w.line.map.get(Cell(c.0, c.1 + 1)).blocks(), "{i}");
            let foot = w.line.bells[i].at + vec2(-80. * face, TILE * 0.5);
            (w.player.body.x, w.player.body.y) = (foot.x - 14., foot.y - 48.);
            let walk = Actions {
                axis: face,
                ..STILL
            };
            run(&mut w, walk, 40);
            assert!(w.line.bells[i].rung && w.route.bell == Some(i as u8), "{i}");
        }
    }
}
/// 적은 벼랑에서 걸어 떨어지지 않고, 벽 너머의 사람을 쫓지 않는다. 1분 내내 본다.
#[test]
fn dwellers_keep_to_their_own_ledge() {
    let mut w = World::new(Scene::City);
    let floor: Vec<_> = w.enemies.iter().map(|e| e.body.bottom()).collect();
    for i in 0..60 * 60 {
        run(&mut w, STILL, 1);
        for (e, y) in w.enemies.iter().zip(&floor) {
            assert_eq!(e.body.bottom(), *y, "{i} {:?}", e.body);
            assert_eq!(e.phase, crate::enemy::Phase::Approach, "{i} {:?}", e.body);
        }
        assert_eq!(w.player.hp, 6);
    }
}
fn flyers(w: &World) -> Vec<usize> {
    let all = w.enemies.iter().enumerate();
    all.filter(|(_, e)| e.kind == Kind::Flyer)
        .map(|(i, _)| i)
        .collect()
}
/// 나는 적은 처음 배우는 거리와 쉼터 밖에 뜨고, 아무도 없으면 제자리 곁을 돈다. 떨지 않는다.
#[test]
fn flyers_hover_near_home_and_away_from_the_first_street() {
    let mut w = World::new(Scene::City);
    let all = flyers(&w);
    assert!(all.len() >= 8, "{}", all.len());
    for &i in &all {
        let b = w.enemies[i].body;
        let at = vec2(b.mid(), b.y + b.h * 0.5);
        assert!(!w.line.map.nursery(at), "{at}");
        let bell = |b: &crate::hook::Bell| (b.at - at).abs();
        assert!(w
            .line
            .bells
            .iter()
            .map(bell)
            .all(|d| d.x > 340. || d.y > 200.));
    }
    let mut turns = vec![0; w.enemies.len()];
    for _ in 0..60 * 30 {
        let face: Vec<_> = w.enemies.iter().map(|e| e.face).collect();
        run(&mut w, STILL, 1);
        for &i in &all {
            let e = &w.enemies[i];
            assert!((e.body.x - e.home).abs() < 44., "{i} {:?}", e.body);
            turns[i] += u32::from(e.face != face[i]);
        }
    }
    for &i in &all {
        assert!((6..30).contains(&turns[i]), "{i} {}", turns[i]);
    }
}
/// 틈 곁의 턱에 선 자리. 나는 적과 같은 높이이고, 적이 보이는 가까운 바닥이다.
fn beside(w: &World, i: usize) -> Vec<Vec2> {
    let (e, m) = (&w.enemies[i], &w.line.map);
    let foot = Cell::at(vec2(e.body.mid(), e.body.bottom() - 1.));
    let free = |c: Cell| (0..2).all(|u| !m.get(Cell(c.0, c.1 - u)).blocks());
    let lands = |x: i32| {
        let c = Cell(foot.0 + x, foot.1);
        let down = m.get(Cell(c.0, c.1 + 1));
        let stands = down.blocks() || down == Tile::Plank;
        (free(c) && stands).then(|| vec2(c.mid().x, (c.1 + 1) as f32 * TILE))
    };
    let near = |side: i32| (3..=9).find_map(|n| lands(n * side));
    [near(-1), near(1)].into_iter().flatten().collect()
}
/// 틈 앞에 가만히 서면 예고를 보이고 쏜다. 예고부터 닿기까지 피할 틈이 있고, 갈고리로 끌어올 수 있다.
#[test]
fn a_flyer_over_a_gap_warns_shoots_and_can_be_reeled_from_the_ledge() {
    let count = flyers(&World::new(Scene::City)).len();
    let all = flyers(&World::new(Scene::City));
    let (mut spots, mut held) = (0, 0);
    for i in all {
        let sides = beside(&World::new(Scene::City), i);
        assert!(!sides.is_empty(), "{i}: 곁에 설 자리가 없다");
        for foot in sides {
            spots += 1;
            let set = || {
                let mut w = World::new(Scene::City);
                w.player.body.x = foot.x - 14.;
                w.player.body.y = foot.y - 48.;
                w.enemies = vec![w.enemies[i].clone()];
                w
            };
            let mut w = set();
            let (mut told, mut hit) = (None, None);
            for n in 0..60 * 8 {
                run(&mut w, STILL, 1);
                if w.enemies[0].phase == Phase::Tell {
                    told.get_or_insert(n);
                }
                if w.player.hp < 6 {
                    hit = Some(n);
                    break;
                }
            }
            let (Some(told), Some(hit)) = (told, hit) else {
                panic!("{i} {foot}: 서 있어도 쏘지 않는다 {told:?} {hit:?}");
            };
            assert!(hit - told >= 36, "{i} {foot}: {told} {hit}");
            let mut w = set();
            let e = w.enemies[0].body;
            let to = vec2(e.mid(), e.y + e.h * 0.5) - vec2(foot.x, foot.y - 36.);
            let shot = Actions {
                hook: true,
                lean: to.normalize(),
                ..STILL
            };
            run(&mut w, shot, 1);
            for _ in 0..60 {
                run(&mut w, STILL, 1);
                if w.enemies[0].motion == Motion::Pulled {
                    held += 1;
                    break;
                }
            }
        }
    }
    assert!(spots >= count && held * 10 >= spots * 9, "{held}/{spots}");
}
/// 쫓아오더라도 제자리에서 멀리 가지 않고, 높이가 다르면 헛쏘지 않는다.
#[test]
fn a_flyer_keeps_its_leash_and_holds_fire_off_its_level() {
    let base = World::new(Scene::City);
    for i in flyers(&base) {
        let mut seen = 0;
        for (dx, dy) in [(-300., 0.), (300., 0.), (120., -90.), (-120., 90.)] {
            let mut w = World::new(Scene::City);
            w.enemies = vec![w.enemies[i].clone()];
            let e = w.enemies[0].body;
            let hull = Aabb::new(e.x + dx - 1., e.y + dy - 14., BODY.x, BODY.y);
            if !w.line.map.clear(&hull) {
                continue;
            }
            seen += 1;
            for _ in 0..60 * 5 {
                // 줄에 매달린 듯 그 자리에 떠 있는 사람.
                (w.player.body.x, w.player.body.y) = (e.x + dx, e.y + dy);
                w.player.vy = 0.;
                run(&mut w, STILL, 1);
                let now = &w.enemies[0];
                assert!((now.body.x - now.home).abs() < 164., "{i} {:?}", now.body);
                assert!(dy == 0. || w.projectiles.is_empty(), "{i} {dx} {dy}");
            }
        }
        assert!(seen > 0, "{i}");
    }
}
/// 종 곁과 첫 문 앞에서는 1분을 서 있어도 적이 오지 않는다.
#[test]
fn nobody_hunts_you_at_a_shelter() {
    let n = World::new(Scene::City).line.bells.len();
    for i in 0..=n {
        let mut w = World::new(Scene::City);
        if i < n {
            let foot = w.line.bells[i].at + vec2(0., TILE * 0.5);
            w.player.body.x = foot.x - 14.;
            w.player.body.y = foot.y - 48.;
        }
        for k in 0..60 * 60 {
            run(&mut w, STILL, 1);
            assert_eq!(w.player.hp, 6, "거점 {i}, {k}");
        }
    }
}
/// 처음 하는 손. 1~4초마다 한 번, 걸으며 베거나 뛰거나 아무 위쪽으로 걸어 본다.
fn first_hand(seed: u32) -> f32 {
    let mut w = World::new(Scene::City);
    let mut d = Dice(seed * 7919 + 13);
    let (home, mut next, mut act, mut face) = (w.player.body.x, 30, 0, 1f32);
    let (mut lean, mut begun, mut last) = (Vec2::ZERO, 0, -1000.);
    for i in 0..60 * 120 {
        if i == next {
            next = i + 60 + (d.unit() * 180.) as usize;
            // 처음에는 오른쪽으로 가 보고, 막히면 돌아선다.
            let at = w.player.body.x;
            if (at - last).abs() < 40. && act < 2 || d.unit() < 0.1 {
                face = -face;
            }
            last = at;
            act = (d.unit() * 3.) as u32;
            let a = (20. + 100. * d.unit()).to_radians();
            (lean, begun) = (vec2(a.cos() * face, -a.sin()), i);
        }
        let n = i - begun;
        let a = Actions {
            axis: if act < 2 && n < 70 { face } else { 0. },
            attack: act == 0 && n % 30 == 20,
            jump: act == 1 && n == 20,
            jump_held: act == 1,
            lean: if act == 2 { lean } else { Vec2::ZERO },
            hook: act == 2 && n == 0,
            hook_held: act == 2 && n < 20,
            ..STILL
        };
        w.step(a, Tuning::default());
        w.line.events.clear();
        w.events.clear();
        w.enemies.iter_mut().for_each(|e| e.hp = 0);
        if (w.player.body.x - home).abs() > 400. {
            return i as f32 / 60.;
        }
    }
    120.
}
/// 안내를 읽지 않는 손도 뛰는 돌과 벽돌 벽을 곧 넘는다. 돌 하나 없는 맨땅에서도 90%는 20초쯤 걸리는 손이다. 읽는 손은 first_tests.rs에서 잰다.
#[test]
fn a_first_hand_leaves_the_gate_soon() {
    let mut all: Vec<f32> = (0..100).map(first_hand).collect();
    all.sort_by(f32::total_cmp);
    println!(
        "첫 자리에서 나간 초: 50% {:.1}, 90% {:.1}",
        all[50], all[90]
    );
    assert!(all[50] < 8. && all[90] < 40.);
}
/// 종 곁에 돌아오면 다시 체력이 차지만, 곁에 서 있는 동안 계속 차지는 않는다.
#[test]
fn coming_back_to_a_bell_heals_again() {
    let mut w = World::new(Scene::City);
    w.enemies.iter_mut().for_each(|e| e.hp = 0);
    let foot = w.line.bells[0].at + vec2(0., TILE * 0.5);
    let stand = |w: &mut World, x: f32| {
        (w.player.body.x, w.player.body.y) = (foot.x - 14. + x, foot.y - 48.);
        run(w, STILL, 1);
    };
    stand(&mut w, 0.);
    w.player.hp = 3;
    run(&mut w, STILL, 60);
    assert_eq!(w.player.hp, 3);
    stand(&mut w, 100.);
    stand(&mut w, 0.);
    assert_eq!(w.player.hp, 6);
}
/// 화살표는 벽 너머가 아니라 가는 길이 짧은 새 종을 고르고, 다 울리면 사라진다.
#[test]
fn the_pointer_leads_to_a_bell_you_can_reach() {
    let mut w = World::new(Scene::City);
    let bells: Vec<Vec2> = w.line.bells.iter().map(|b| b.at).collect();
    // 첫 자리의 바로 밑에도 종이 있지만, 바닥에 막혀 멀리 돌아야 한다.
    assert!(w.way(None).unwrap().bell.y < w.line.map.start.y);
    for _ in 0..bells.len() {
        let next = w.way(None).unwrap().bell;
        w.route.rang |= 1 << bells.iter().position(|b| *b == next).unwrap();
    }
    assert_eq!((w.way(None), w.route.rang), (None, 0xffff));
}
/// 가까운 종이 엇비슷할 때 화살표가 이쪽저쪽으로 뒤집히지 않는다.
#[test]
fn the_pointer_does_not_flip_between_two_bells() {
    let flips = |keep: bool| {
        let (mut n, mut back) = (0, 0);
        for seed in 0..24 {
            let mut w = World::new(Scene::City);
            let mut hand = Hand::new(seed);
            let (mut goal, mut last, mut rang) = (None, None, 0);
            for i in 0..60 * 60 {
                let a = hand.next(&w, i);
                w.step(a, Tuning::default());
                w.line.events.clear();
                w.events.clear();
                if i % 20 != 0 {
                    continue;
                }
                let now = w.way(goal.filter(|_| keep)).map(|g| g.bell);
                if w.route.rang == rang && now != goal {
                    n += 1;
                    back += i32::from(last == now);
                    last = goal;
                }
                if w.route.rang != rang {
                    last = None;
                }
                (goal, rang) = (now, w.route.rang);
            }
        }
        (n as f32 / 24., back as f32 / 24.)
    };
    let (free, held) = (flips(false), flips(true));
    println!("화살표가 바꾼 수와 도로 돌아간 수: 이전 {free:.1?}, 지금 {held:.1?}");
    assert!(held.0 * 2. < free.0 && held.1 * 4. < free.1);
}
/// 가 본 만큼만 지도에 드러난다. 갈 수 있는 곳을 다 가면 100%이고, 종은 모두 갈 수 있는 곳에 있다.
#[test]
fn the_map_opens_as_you_go() {
    use crate::{interface::town::reach, route::Trail};
    let mut w = World::new(Scene::City);
    let map = &w.line.map;
    assert_eq!((map.w, map.h), (Trail::COLS * Trail::STEP, 80));
    let all = reach(map);
    let bells: Vec<Vec2> = w.line.bells.iter().map(|b| b.at).collect();
    assert!(bells.iter().all(|b| all.been(Cell::at(*b))));
    run(&mut w, STILL, 30);
    let me = vec2(w.player.body.mid(), w.player.body.y);
    for y in 0..80 {
        for x in 0..240 {
            let far = (vec2(x as f32, y as f32) * TILE - me).abs() / TILE;
            let been = w.route.trail.been(Cell(x, y));
            assert!(!been || far.x < 16. && far.y < 11., "{x} {y}");
            assert!(been || far.x > 10. || far.y > 5., "{x} {y}");
        }
    }
    let before = w.route.trail.count();
    let far = bells.iter().find(|b| (**b - me).length() > 60. * TILE);
    let far = *far.unwrap();
    assert!(!w.route.trail.been(Cell::at(far)));
    (w.player.body.x, w.player.body.y) = (far.x, far.y - 60.);
    run(&mut w, STILL, 1);
    assert!(w.route.trail.been(Cell::at(far)) && w.route.trail.count() > before);
    // 손으로 돌아다닌 자취는 갈 수 있다고 센 곳을 넘지 않는다.
    for seed in 0..6 {
        let mut w = World::new(Scene::City);
        let mut hand = Hand::new(seed);
        for i in 0..60 * 60 {
            let a = hand.next(&w, i);
            w.step(a, Tuning::default());
        }
        for (row, all) in w.route.trail.0.iter().zip(all.0) {
            assert_eq!(row & !all, 0);
        }
    }
}
/// 종에 닿으면 그 동네의 이름이 나온다. 거리 밑은 지하다.
#[test]
fn every_bell_names_its_own_quarter() {
    use crate::interface::town::quarter;
    let w = World::new(Scene::City);
    let mut seen = std::collections::BTreeMap::new();
    for b in &w.line.bells {
        *seen.entry(quarter(b.at)).or_insert(0) += 1;
        assert_eq!(quarter(b.at) == 5, b.at.y > 55. * TILE);
    }
    assert_eq!((seen.len(), seen[&5]), (6, 4), "{seen:?}");
}

#[test]
fn looking_up_on_the_run_never_enters_a_building() {
    let mut w = World::new(Scene::Explore);
    w.player.body.x = TO_CITY - 150.;
    for _ in 0..60 {
        w.step(Actions { axis: 1., ..UP }, Tuning::default());
        assert_eq!(w.route.room, Room::A);
    }
    assert!(w.player.body.mid() > TO_CITY);
}
/// 문턱은 조작을 잠그지 않는다. 위를 놓거나, 도착하자마자 뛰거나 베면 즉시 평소 자세다.
#[test]
fn depth_walk_follows_the_real_gate_and_never_owns_input() {
    use crate::guide::Guide;
    let mut w = World::fresh();
    let mut g = Guide::default();
    let step = |w: &mut World, g: &mut Guide, a: Actions| {
        w.step(a, Tuning::default());
        g.observe(w);
        g.passage(w, 0.5)
    };
    assert_eq!(step(&mut w, &mut g, STILL), None);
    for _ in 0..9 {
        step(&mut w, &mut g, UP);
    }
    assert!(matches!(g.passage(&w, 0.), Some((false, _))));
    assert_eq!(step(&mut w, &mut g, STILL), None);
    assert_eq!(w.route.room, Room::City);
    for room in [Room::A, Room::City] {
        let mut last = 0.;
        for _ in 1..crate::tuning::LOOK_HOLD {
            if let Some((out, t)) = step(&mut w, &mut g, UP) {
                assert!(!out && t > last);
                last = t;
            }
        }
        assert!(last > 0.9);
        assert!(matches!(step(&mut w, &mut g, UP), Some((true, _))));
        assert_eq!(w.route.room, room);
        if room == Room::A {
            for _ in 0..35 {
                step(&mut w, &mut g, UP);
            }
            assert_eq!(w.route.room, room);
            assert_eq!(step(&mut w, &mut g, STILL), None);
        } else {
            assert_eq!(
                step(
                    &mut w,
                    &mut g,
                    Actions {
                        jump: true,
                        ..STILL
                    }
                ),
                None
            );
            assert!(!w.player.grounded);
        }
    }
}
/// 터치 원의 가운데에서 위로 `up`만큼, 오른쪽으로 `side`만큼 민 엄지.
fn thumb(side: f32, up: f32) -> Actions {
    use crate::interface::{axis, gaze};
    Actions {
        axis: axis(side),
        vertical: gaze(-up) as i8,
        ..STILL
    }
}
/// 문은 똑바로 위로 민 엄지에만 열리지 않는다. 조금 기울거나, 달려와 떼지 않고 위로 돌려도 열린다.
#[test]
fn a_leaning_or_turning_thumb_opens_the_gate() {
    let opens = |mut w: World, hand: &dyn Fn(i32) -> Actions| {
        let from = w.route.room;
        let at = (0..60).find(|&i| {
            w.step(hand(i), Tuning::default());
            w.route.room != from
        });
        // 계속 누르고 있어도 되돌아가지 않는다.
        for i in 60..180 {
            w.step(hand(i), Tuning::default());
            assert!(at.is_none() || w.route.room != from);
        }
        at
    };
    let hall = |x: f32| {
        let mut w = World::new(Scene::Explore);
        run(&mut w, STILL, 5);
        w.player.body.x = x - 14.;
        w
    };
    for degrees in [0., 8., 12., 15.] {
        let (side, up) = f32::to_radians(degrees).sin_cos();
        let lean = |_| thumb(side * 60., up * 60.);
        let mut city = World::fresh();
        run(&mut city, STILL, 5);
        for w in [city, hall(TO_CITY)] {
            assert!(opens(w, &lean).is_some_and(|t| t < 30), "{degrees}");
        }
    }
    // 오른쪽으로 달려와 엄지를 떼지 않고 몇 틱에 걸쳐 위로 돌린다. 문 앞에 멈춰 서기만 하면 열린다.
    for turn in [0, 3, 6] {
        let hand = |i: i32| {
            let t = ((i - 24) as f32 / turn.max(1) as f32).clamp(0., 1.);
            let (up, side) = (t * std::f32::consts::FRAC_PI_2).sin_cos();
            thumb(side * 60., up * 60.)
        };
        // 문에서 먼 곳에서 얼마나 가서 멈추는지 재어, 문 앞에 멈추도록 출발한다.
        let from = TO_CITY - 300.;
        let mut w = hall(from);
        for i in 0..60 {
            w.step(hand(i), Tuning::default());
        }
        let runs = w.player.body.mid() - from;
        assert!(runs > 100. && w.route.room == Room::A, "{turn} {runs}");
        for off in [-25., 0., 25.] {
            let at = opens(hall(TO_CITY + off - runs), &hand);
            assert!(at.is_some(), "{turn} {off}");
        }
    }
}
/// 문턱을 지나는 그림은 곧게 물러났다가, 손을 떼면 몇 틱에 제자리로 돌아온다. 잠깐 위로 겨눈 손에는 보이지 않는다.
#[test]
fn the_depth_of_the_gate_never_jumps() {
    use crate::guide::Guide;
    let mut w = World::fresh();
    let mut g = Guide::default();
    let mut last = 0.;
    let mut most = 0f32;
    let mut go = |n: i32, a: Actions| {
        let mut deep = 0f32;
        for _ in 0..n {
            w.step(a, Tuning::default());
            g.observe(&w);
            assert!((g.depth(1.) - last).abs() < 0.21, "{last} {}", g.depth(1.));
            last = g.depth(1.);
            deep = deep.max(last);
        }
        most = most.max(deep);
        (deep, last)
    };
    go(10, STILL);
    assert_eq!(go(7, UP).0, 0.);
    go(3, STILL);
    // 반쯤 들어가다 놓는다.
    assert!(go(14, UP).0 > 0.4);
    assert_eq!(go(6, STILL).1, 0.);
    // 끝까지 들어가 회랑으로 나온다. 나오다 달려도 튀지 않는다.
    assert!(go(20, UP).0 > 0.9);
    let right = Actions { axis: 1., ..STILL };
    assert_eq!(go(12, right).1, 0.);
    assert_eq!(w.route.room, Room::A);
}

#[test]
fn nearby_tap_commits_once_and_cannot_follow_a_departure() {
    use crate::opening::{Beat, Target};
    let mut w = World::arrival();
    w.stand(vec2(228., 2160.));
    w.player.grounded = true;
    assert_eq!(w.nearby(), Some(Target::Guest));
    let talk = Actions {
        axis: 1.,
        use_near: Some(Target::Guest),
        ..STILL
    };
    run(
        &mut w,
        Actions {
            use_near: Some(Target::Lever),
            ..STILL
        },
        1,
    );
    assert_eq!(w.route.opening.beat, Beat::Walk);
    w.player.vx = 140.;
    run(&mut w, talk, 1);
    assert_eq!(w.route.opening.claim, crate::opening::Claim::Asked);
    assert_eq!(w.nearby(), None);
    let again = Actions {
        use_near: Some(Target::Guest),
        ..STILL
    };
    run(&mut w, again, usize::from(crate::opening::RESPONSE) - 1);
    assert_eq!(w.nearby(), None);
    run(&mut w, STILL, 1);
    assert_eq!(w.nearby(), Some(Target::Guest));
    run(&mut w, again, 1);
    assert_eq!(w.route.opening.age, 0);
    let mut w = World::new(Scene::Explore);
    w.player.body.x = TO_CITY - 14.;
    run(&mut w, STILL, 3);
    assert_eq!(w.nearby(), Some(Target::Door));
    let mut latch = crate::input::Latch::default();
    latch.push(Actions {
        use_near: Some(Target::Door),
        ..STILL
    });
    latch.push(STILL);
    run(&mut w, latch.take(), 1);
    assert_eq!(w.route.room, Room::City);
    run(&mut w, latch.take(), 90);
    assert_eq!(w.route.room, Room::City);
    assert_eq!(w.nearby(), Some(Target::Door));
    run(
        &mut w,
        Actions {
            use_near: Some(Target::Door),
            ..STILL
        },
        1,
    );
    assert_eq!(w.route.room, Room::A);
}
