//! 쳐내기의 규칙. 앞으로 피하는 몸이 적의 실제 공격을 언제 받아 내는가.
use crate::{
    collision::Aabb,
    combat::{Motion, Weapon},
    cue,
    enemy::{Kind, Pattern, Phase, Projectile},
    evade_tests::{dodge, duel, lands, push, step},
    input::Actions,
    tuning::{CLASH, DAZE, DEFLECT, GLINT},
    world::{Event, World},
};
const PARRIED: [(Kind, Pattern, [f32; 3]); 4] = [
    (Kind::Patrol, Pattern::Swipe, [40., 60., 88.]),
    (Kind::Leaper, Pattern::Leap, [60., 110., 160.]),
    (Kind::Boss, Pattern::Double, [60., 90., 125.]),
    (Kind::Boss, Pattern::Rush, [90., 160., 240.]),
];
#[derive(PartialEq, Debug, Clone, Copy)]
enum End {
    Deflected,
    Passed,
    Hurt,
}
/// `press` 틱마다 `axis`로 밀며 피한다.
fn play(mut w: World, axis: f32, press: &[i32]) -> (End, World) {
    for n in 0..110 {
        let held = press.iter().any(|p| (0..10).contains(&(n - p)));
        step(
            &mut w,
            Actions {
                dodge: press.contains(&n),
                ..push(if held { axis } else { 0. })
            },
        );
        if w.events.drain(..).any(|e| e == Event::Parry) {
            return (End::Deflected, w);
        }
        if w.player.hp < 6 {
            return (End::Hurt, w);
        }
        if w.enemies[0].phase == Phase::Recover {
            break;
        }
    }
    (End::Passed, w)
}
fn met(kind: Kind, pattern: Pattern, gap: f32, lead: i32, axis: f32) -> (End, World) {
    let w = duel(kind, pattern, gap, 480.);
    let press = i32::from(lands(&w)) - lead;
    play(w, axis, &[press])
}
/// 닿기 0.2초 앞부터 닿는 틱까지는 어느 적이든 쳐낸다. 더 이르면 다치지 않고 지나친다.
#[test]
fn a_forward_evade_just_before_the_blow_deflects_it() {
    for (kind, pattern, gaps) in PARRIED {
        for gap in gaps {
            for lead in 0..DEFLECT as i32 - 1 {
                let (end, w) = met(kind, pattern, gap, lead, 1.);
                assert_eq!(end, End::Deflected, "{pattern:?} {gap} {lead}");
                let (e, p) = (&w.enemies[0], &w.player);
                assert!(e.phase == Phase::Stagger && e.hp > 0 && p.hp == 6);
                assert!(p.dash == 0 && p.vx == 0.);
            }
            if pattern != Pattern::Rush && i32::from(lands(&duel(kind, pattern, gap, 480.))) > 25 {
                for lead in DEFLECT as i32 + 4..25 {
                    let end = met(kind, pattern, gap, lead, 1.).0;
                    assert_ne!(end, End::Deflected, "{pattern:?} {gap} {lead}");
                }
            }
        }
    }
}
/// 버튼만 누르면 물러날 뿐 쳐내지 않는다. 물러나는 쪽으로 밀어도 같다.
#[test]
fn backing_away_never_deflects() {
    for (kind, pattern, gaps) in PARRIED {
        for lead in 0..=4 {
            for axis in [0., -1.] {
                let end = met(kind, pattern, gaps[1], lead, axis).0;
                assert_ne!(end, End::Deflected, "{pattern:?} {axis} {lead}");
            }
        }
    }
}
/// 위에서 찍는 공격은 어느 때도 쳐내지 못한다. 앞으로 피하면 지나칠 뿐이다.
#[test]
fn the_slam_cannot_be_deflected() {
    for gap in [60., 90.] {
        for lead in 0..=20 {
            let end = met(Kind::Boss, Pattern::Slam, gap, lead, 1.).0;
            assert_ne!(end, End::Deflected, "{gap} {lead}");
        }
    }
}
/// 때를 보지 않고 마구 누르면 거의 쳐내지 못한다.
#[test]
fn mashing_hardly_ever_deflects() {
    for every in [6, 12, 20, 31, 40] {
        let (mut hits, mut all) = (0, 0);
        for (kind, pattern, gaps) in PARRIED {
            for off in 0..every {
                let press: Vec<_> = (0..20).map(|i| off - every + i * every).collect();
                // 적이 예고하기 한참 전부터 누르고 있었다.
                let mut w = duel(kind, pattern, gaps[1], 480.);
                let foes = std::mem::take(&mut w.enemies);
                let body = w.player.body;
                for n in 0..every * 4 {
                    let act = if n % every == off {
                        dodge(1.)
                    } else {
                        push(1.)
                    };
                    step(&mut w, act);
                    w.player.body = body;
                    w.cleared = false;
                }
                w.enemies = foes;
                let end = play(w, 1., &press).0;
                hits += i32::from(end == End::Deflected);
                all += 1;
            }
        }
        assert!(hits * 4 <= all, "{every}: {hits}/{all}");
    }
}
/// 쳐낸 적은 앞에 선 채 비틀거린다. 바로 베면 닿고, 베여도 먼저 깨지 않는다.
#[test]
fn a_deflected_foe_stays_open_to_a_full_combo() {
    for (kind, pattern) in [
        (Kind::Patrol, Pattern::Swipe),
        (Kind::Boss, Pattern::Double),
    ] {
        let (_, mut w) = met(kind, pattern, 88., 6, 1.);
        let hp = w.enemies[0].hp;
        let mut open = 0;
        for n in 0..DAZE {
            step(
                &mut w,
                Actions {
                    attack: n % 11 == 0,
                    ..Default::default()
                },
            );
            open += u8::from(w.enemies[0].phase == Phase::Stagger);
            assert_eq!(w.player.hp, 6);
        }
        assert!(hp - w.enemies[0].hp >= 3, "{pattern:?}");
        assert!(open >= DAZE - 2, "{pattern:?} {open}");
    }
}
/// 검으로 맞부딪치는 것은 때가 더 짧은 대신, 적이 더 오래 비틀거린다. 보통 맞은 것은 그대로 짧다.
#[test]
fn a_clash_of_blades_pays_more_than_a_deflect() {
    let daze = |attack: bool| {
        let mut w = duel(Kind::Patrol, Pattern::Swipe, 66., 480.);
        let press = lands(&w) - 3;
        for n in 0..press + 8 {
            step(
                &mut w,
                Actions {
                    attack: attack && n == press,
                    dodge: !attack && n == press,
                    ..push(if n >= press { 1. } else { 0. })
                },
            );
        }
        assert_eq!(w.enemies[0].phase, Phase::Stagger, "{attack}");
        w.enemies[0].daze
    };
    let (clash, deflect) = (daze(true), daze(false));
    assert!(clash > CLASH - 8 && deflect == DAZE);
    assert!(clash > deflect + 12);
}
/// 날아오는 탄은 앞으로 피해도 되돌아가 쏜 적을 맞힌다.
#[test]
fn a_forward_evade_sends_a_shot_back() {
    let mut w = duel(Kind::Flyer, Pattern::Shot, 260., 480.);
    w.enemies[0].phase = Phase::Recover;
    let y = w.player.body.y + 14.;
    w.projectiles.push(Projectile {
        body: Aabb::new(560., y, 14., 14.),
        vx: -6.,
        life: 90,
        reflected: false,
    });
    let mut back = false;
    for n in 0..30 {
        let act = if n == 4 { dodge(1.) } else { push(0.) };
        step(&mut w, act);
        back |= w.projectiles.iter().any(|s| s.reflected && s.vx > 0.);
    }
    assert!(back && w.player.hp == 6);
}
/// 별은 쳐낼 수 있는 공격에만, 누를 때보다 앞서 뜬다. 가시 테는 찍기에만 처음부터 뜬다.
#[test]
fn each_blow_shows_whether_it_can_be_deflected() {
    for (kind, pattern, gaps) in PARRIED {
        for gap in gaps {
            let mut w = duel(kind, pattern, gap, 480.);
            let hit = lands(&w);
            let mut first = None;
            for n in 0..hit {
                let ground = w.route.ground(&w.line.map);
                if cue::glint(&w.enemies[0], w.player.body, ground).is_some() {
                    first = first.or(Some(n));
                }
                assert_eq!(cue::dread(&w.enemies[0]), None);
                step(&mut w, Actions::default());
            }
            let ahead = hit - first.unwrap();
            assert!(
                (DEFLECT + 6..=GLINT + 8).contains(&ahead),
                "{pattern:?} {gap} {ahead}"
            );
        }
    }
    let mut w = duel(Kind::Boss, Pattern::Slam, 90., 480.);
    for n in 0..lands(&w) {
        let ground = w.route.ground(&w.line.map);
        assert!(cue::glint(&w.enemies[0], w.player.body, ground).is_none());
        assert!(cue::dread(&w.enemies[0]).is_some(), "{n}");
        step(&mut w, Actions::default());
    }
}
/// 별은 나를 칠 수 있는 적에게만 뜬다.
#[test]
fn a_blow_out_of_reach_stays_quiet() {
    for (kind, pattern, gap) in [
        (Kind::Patrol, Pattern::Swipe, 170.),
        (Kind::Boss, Pattern::Double, 220.),
    ] {
        let mut w = duel(kind, pattern, gap, 480.);
        for _ in 0..40 {
            let ground = w.route.ground(&w.line.map);
            assert!(cue::glint(&w.enemies[0], w.player.body, ground).is_none());
            step(&mut w, Actions::default());
        }
    }
    let mut w = duel(Kind::Patrol, Pattern::Swipe, 60., 480.);
    w.enemies[0].motion = Motion::Air;
    w.weapon = Weapon::Sword;
    let ground = w.route.ground(&w.line.map);
    assert!(cue::glint(&w.enemies[0], w.player.body, ground).is_none());
}
