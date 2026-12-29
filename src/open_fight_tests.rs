//! 방에서 재던 싸움의 규칙이 이어진 도시의 바닥과 벽에서도 그대로인가.
use crate::{
    combat::{Motion, Weapon},
    enemy::{Enemy, Kind},
    ground::Ground,
    hook::{Cell, Tile, TILE},
    input::Actions,
    open_tests::{run, STILL},
    scene::Scene,
    tuning::Tuning,
    world::World,
};
use macroquad::math::{vec2, Vec2};
/// 발을 `foot`에 놓고, 바로 앞에 가벼운 적 하나만 세운다.
fn spar(foot: Vec2, weapon: Weapon, hp: u8) -> World {
    let mut w = World::new(Scene::City);
    w.weapon = weapon;
    w.route.wins = u16::MAX;
    (w.player.body.x, w.player.body.y) = (foot.x - 14., foot.y - 48.);
    w.player.face = 1.;
    w.enemies = vec![Enemy::at(Kind::Patrol, foot + vec2(46., 0.))];
    w.enemies[0].hp = hp;
    w.enemies[0].max_hp = hp;
    run(&mut w, STILL, 2);
    w
}
/// 앞뒤로 네 칸이 평평하고 위로 여섯 칸이 빈 자리. 돌바닥과 널빤지를 고루 고른다.
fn floors(w: &World) -> Vec<(Vec2, Tile)> {
    let m = &w.line.map;
    let flat = |x: i32, y: i32| {
        (-2..5).all(|d| {
            let c = m.get(Cell(x + d, y));
            (c.blocks() || c == Tile::Plank)
                && (1..7).all(|u| m.get(Cell(x + d, y - u)) == Tile::Air)
        })
    };
    (8..m.h)
        .flat_map(|y| (3..m.w - 6).map(move |x| (x, y)))
        .filter(|&(x, y)| flat(x, y))
        .map(|(x, y)| (vec2(x as f32 + 0.5, y as f32) * TILE, m.get(Cell(x, y))))
        .collect()
}
const CUT: Actions = Actions {
    attack: true,
    ..STILL
};
/// 땅에서도 떠 있는 돌과 널빤지 위에서도, 띄운 적을 세 번 베고 세 번째에 날린다.
/// 체력이 다한 채 뜬 적은 어디에 떨어지든 다시 서지 않는다.
#[test]
fn the_air_combo_holds_on_every_kind_of_floor() {
    let all = floors(&World::new(Scene::City));
    let (mut stone, mut plank) = (0, 0);
    for (k, &(foot, tile)) in all.iter().enumerate() {
        if tile == Tile::Plank {
            plank += 1;
        } else if k % 2 == 0 {
            stone += 1;
        } else {
            continue;
        }
        for weapon in [Weapon::Sword, Weapon::Spear] {
            let mut w = spar(foot, weapon, 9);
            assert!(w.player.grounded, "{foot:?}");
            let up = Actions { aim: -1, ..CUT };
            run(&mut w, up, 1);
            run(
                &mut w,
                STILL,
                weapon.tune(Tuning::default()).windup as usize,
            );
            for n in 0..90 {
                let a = Actions {
                    attack: n % 8 == 0,
                    jump: n == 0,
                    jump_held: true,
                    ..STILL
                };
                run(&mut w, a, 1);
                assert!(w.line.map.clear(&w.enemies[0].body), "{foot:?} {n}");
                if w.enemies[0].hp <= 5 {
                    break;
                }
            }
            // 벽이 바로 앞이면 날아가다 같은 틱에 부딪혀 멈춘다.
            let e = &w.enemies[0];
            let thrown = matches!(e.motion, Motion::Thrown | Motion::Free) && !w.player.grounded;
            assert!(
                thrown && e.hp == 5,
                "{weapon:?} {foot:?} {:?} {}",
                e.motion,
                e.hp
            );

            let mut w = spar(foot, weapon, 1);
            run(&mut w, up, 1);
            run(&mut w, STILL, 8);
            assert!(w.enemies[0].doomed && w.enemies[0].motion == Motion::Air);
            run(&mut w, STILL, 70);
            assert_eq!(w.enemies[0].hp, 0, "{weapon:?} {foot:?}");
        }
    }
    println!("{stone} / {plank}");
    assert!(stone > 20 && plank > 3);
}
/// 되감을 때 남는 그림자는 도시의 벽과 바닥 너머의 적을 쫓지 않는다.
#[test]
fn the_shade_never_hunts_through_a_wall() {
    let foot = vec2(18.5, 54.) * TILE;
    let fought = || {
        let mut w = spar(foot, Weapon::Sword, 30);
        run(&mut w, STILL, 90);
        for _ in 0..3 {
            w.enemies[0].body.x = foot.x + 30.;
            run(&mut w, CUT, 1);
            run(&mut w, STILL, 16);
        }
        assert_eq!(w.echo.shade.marks(), 3);
        w
    };
    let mut w = fought();
    let me = vec2(w.player.body.mid(), w.player.body.y + 24.);
    let (mut seen, mut hidden) = (vec![], vec![]);
    for y in (-11..12).map(|d| 53 + d) {
        for x in 1..32 {
            let at = vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE;
            let far = (at - me).length();
            if w.line.map.get(Cell(x, y)) != Tile::Air || !(80. ..440.).contains(&far) {
                continue;
            }
            (w.enemies[0].body.x, w.enemies[0].body.y) = (at.x - 14., at.y - 14.);
            let e = w.enemies[0].body;
            let to = vec2(e.mid(), e.y + e.h * 0.5) - me;
            let wall = w.line.map.ray(me, to.normalize(), to.length()).is_some();
            assert!(!(wall && w.echo_hunts()), "{x} {y}");
            if wall { &mut hidden } else { &mut seen }.push((at, w.echo_hunts()));
        }
    }
    let hunted = seen.iter().filter(|s| s.1).count();
    println!("{} / {hunted} / {}", seen.len(), hidden.len());
    assert!(hunted * 10 > seen.len() * 8 && hidden.len() > 20);
    // 바닥 모서리 너머의 적은 다치지 않고, 같은 거리의 트인 적은 셋을 다 맞는다.
    for (at, hurt) in [(vec2(27., 58.), 0), (vec2(23.5, 53.), 3)] {
        let mut w = fought();
        (w.enemies[0].body.x, w.enemies[0].body.y) = (at.x * TILE, at.y * TILE - 8.);
        // 셋째 대에 날아가던 몸을 멈춘다.
        w.enemies[0].send(Motion::Free, 0., 0.);
        let hp = w.enemies[0].hp;
        run(
            &mut w,
            Actions {
                echo: true,
                ..STILL
            },
            1,
        );
        run(&mut w, STILL, 44);
        assert_eq!(hp - w.enemies[0].hp, hurt, "{at:?}");
    }
}
/// 도시의 땅과 떠 있는 돌과 널빤지에서도, 버튼만 누른 회피는 물러나되 떨어지지 않는다.
#[test]
fn backing_off_never_leaves_a_floor() {
    let all = floors(&World::new(Scene::City));
    let mut stopped = 0;
    for (foot, _) in all.into_iter().step_by(3) {
        for face in [-1., 1.] {
            let mut w = spar(foot, Weapon::Sword, 9);
            w.enemies.clear();
            w.player.face = face;
            let from = w.player.body;
            run(
                &mut w,
                Actions {
                    dodge: true,
                    ..STILL
                },
                1,
            );
            for _ in 0..30 {
                run(&mut w, STILL, 1);
                assert!(w.player.grounded, "{foot:?} {face}");
            }
            let b = w.player.body;
            let back = (from.x - b.x) * face;
            assert!(b.y == from.y && w.line.map.clear(&b), "{foot:?} {face}");
            assert!((-0.01..106.).contains(&back), "{foot:?} {face} {back}");
            stopped += u32::from(back < 90.);
        }
    }
    assert!(stopped > 0);
}
