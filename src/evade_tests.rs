//! 회피의 규칙. 물러나고, 지나치고, 되받아치는 것을 적의 실제 공격 시간에 견준다.
use crate::{
    combat::{Motion, Weapon},
    enemy::{Enemy, Kind, Pattern, Phase},
    input::Actions,
    player::Evade,
    scene::Scene,
    tuning::Tuning,
    world::World,
};
const GROUND: [(Kind, Pattern, [f32; 3]); 5] = [
    (Kind::Patrol, Pattern::Swipe, [50., 70., 88.]),
    (Kind::Leaper, Pattern::Leap, [60., 110., 160.]),
    (Kind::Boss, Pattern::Slam, [60., 90., 200.]),
    (Kind::Boss, Pattern::Double, [60., 90., 125.]),
    (Kind::Boss, Pattern::Rush, [90., 160., 240.]),
];
pub(crate) fn dodge(axis: f32) -> Actions {
    Actions {
        dodge: true,
        axis,
        ..Default::default()
    }
}
pub(crate) fn push(axis: f32) -> Actions {
    Actions {
        axis,
        ..Default::default()
    }
}
/// 멈춘 틱을 건너뛰고 한 틱.
pub(crate) fn step(w: &mut World, a: Actions) {
    w.step(a, Tuning::default());
    while w.freeze > 0 {
        w.step(push(a.axis), Tuning::default());
    }
}
/// `x`에 선 나와, `gap`만큼 떨어져 막 예고를 시작한 적 하나.
pub(crate) fn duel(kind: Kind, pattern: Pattern, gap: f32, x: f32) -> World {
    let mut w = World::new(Scene::Patrol);
    w.player.body.x = x - w.player.body.w * 0.5;
    let mut e = Enemy::new(kind, 0.);
    e.body.x = x + gap - e.body.w * 0.5;
    e.phase = Phase::Tell;
    e.pattern = pattern;
    e.hp = e.max_hp.max(9);
    let far = match pattern {
        Pattern::Slam => 96.,
        Pattern::Leap => 168.,
        _ => 960.,
    };
    e.target = e.body.mid() + (x - e.body.mid()).clamp(-far, far);
    w.enemies = vec![e];
    w
}
/// 가만히 서 있으면 맞는 틱.
pub(crate) fn lands(w: &World) -> u8 {
    let e = &w.enemies[0];
    let mut w = duel(
        e.kind,
        e.pattern,
        e.body.mid() - w.player.body.mid(),
        w.player.body.mid(),
    );
    (0..=255)
        .find(|_| {
            step(&mut w, Actions::default());
            w.player.hp < 6
        })
        .unwrap()
}
/// 닿기 `lead`틱 앞에 `axis`로 밀며 피한다. 공격이 끝날 때까지 다치지 않으면 참.
fn survives(mut w: World, axis: f32, lead: u8) -> bool {
    let press = lands(&w) - lead;
    let e = &w.enemies[0];
    for n in 0..e.tell_ticks() + e.attack_ticks() {
        let held = n >= press && n < press + 8;
        step(
            &mut w,
            Actions {
                dodge: n == press,
                ..push(if held { axis } else { 0. })
            },
        );
    }
    w.player.hp == 6
}

/// 스틱 없이 누르면 보던 쪽을 그대로 보며 짧게 물러나 스스로 멈춘다.
#[test]
fn a_bare_evade_steps_back_and_keeps_facing() {
    for face in [-1., 1.] {
        let mut w = World::new(Scene::Dummy);
        w.enemies[0].body.x = 900.;
        w.player.body.x = 480.;
        w.player.face = face;
        assert_eq!(w.player.way(0., Tuning::default()).1, -face);
        step(&mut w, dodge(0.));
        for _ in 0..Tuning::default().back_ticks {
            assert_eq!(w.player.face, face);
            assert!(w.player.vx * face <= 0. && w.player.grounded);
            step(&mut w, Actions::default());
        }
        let gone = (480. - w.player.body.x) * face;
        assert!((95. ..=115.).contains(&gone), "{gone}");
        assert!(w.player.vx.abs() < 1.);
    }
}
/// 스틱을 밀면 어느 쪽이든 민 쪽으로, 예전 대시만큼 나간다.
#[test]
fn a_pushed_evade_goes_where_the_stick_points() {
    for (face, axis) in [(1., 1.), (1., -1.), (-1., 0.4)] {
        let mut w = World::new(Scene::Dummy);
        w.enemies[0].body.x = 900.;
        w.player.body.x = 480.;
        w.player.face = face;
        let (_, side) = w.player.way(axis, Tuning::default());
        step(&mut w, dodge(axis));
        assert_eq!(w.player.vx.signum(), side);
        assert_eq!((w.player.evade, w.player.dash), (Evade::Ahead, 11));
        for _ in 0..10 {
            step(&mut w, Actions::default());
        }
        assert!(((w.player.body.x - 480.) * axis.signum() - 132.).abs() < 0.1);
    }
}
/// 닿기 0.13초 앞부터 닿는 틱까지 언제 눌러도, 뒤로든 앞으로든 다치지 않는다.
/// 코앞에서 시작한 돌진만은 뒤로 피하기 어렵다. 앞으로 지나치거나 뛰어넘는 편이 쉽다.
#[test]
fn a_timely_evade_beats_every_blow() {
    for (kind, pattern, gaps) in GROUND {
        for gap in gaps {
            for lead in 0..=8 {
                let w = || duel(kind, pattern, gap, 480.);
                assert!(survives(w(), 1., lead), "앞 {pattern:?} {gap} {lead}");
                let back = survives(w(), 0., lead);
                if pattern != Pattern::Rush {
                    assert!(back, "뒤 {pattern:?} {gap} {lead}");
                }
            }
        }
    }
    // 코앞의 돌진은 뒤로 서두르면 따라잡히고, 닿기 직전이면 스쳐 보낸다.
    let back = |lead| survives(duel(Kind::Boss, Pattern::Rush, 90., 480.), 0., lead);
    assert!((0..=4).all(back) && !(5..=20).any(back));
}
/// 등이 벽이면 몸은 그대로여도, 피하는 동안 지나간 공격은 다시 맞지 않는다.
/// 두 번 휘두르는 공격은 둘째까지 흘려보낸다.
#[test]
fn a_wall_behind_still_lets_the_attack_pass() {
    for (kind, pattern, gap) in [
        (Kind::Patrol, Pattern::Swipe, 70.),
        (Kind::Boss, Pattern::Slam, 90.),
        (Kind::Boss, Pattern::Double, 60.),
        (Kind::Boss, Pattern::Double, 90.),
        (Kind::Boss, Pattern::Rush, 90.),
    ] {
        for lead in 0..=8 {
            assert!(
                survives(duel(kind, pattern, gap, 14.), 0., lead),
                "{pattern:?} {lead}"
            );
        }
    }
    let mut w = duel(Kind::Patrol, Pattern::Swipe, 70., 14.);
    for _ in 0..60 {
        step(&mut w, Actions::default());
    }
    assert_eq!(w.player.hp, 5);
}
/// 물러난 뒤 0.17초에서 0.65초 사이에 베면 어느 무기든 빈틈에 닿는다. 적을 지나쳐 가지 않는다.
#[test]
fn a_cut_after_backing_off_closes_the_gap() {
    for weapon in Weapon::ALL {
        for (kind, pattern, gaps) in [GROUND[0], GROUND[2]] {
            for gap in gaps
                .into_iter()
                .take(if kind == Kind::Boss { 2 } else { 3 })
            {
                for wait in 10..=39 {
                    let mut w = duel(kind, pattern, gap, 480.);
                    w.weapon = weapon;
                    let press = lands(&w) - 2;
                    let hp = w.enemies[0].hp;
                    for n in 0..press + wait + 24 {
                        step(
                            &mut w,
                            Actions {
                                dodge: n == press,
                                attack: n == press + wait,
                                ..Default::default()
                            },
                        );
                        let e = &w.enemies[0];
                        assert!(n < press || e.body.mid() > w.player.body.mid());
                    }
                    let what = format!("{weapon:?} {pattern:?} {gap} {wait}");
                    assert!(w.enemies[0].hp < hp, "{what}");
                    assert_eq!(w.player.hp, 6, "{what}");
                }
            }
        }
    }
}
/// 문지기가 두 번 휘두르는 것을 물러나 다 흘린 뒤에도 되받아칠 수 있다.
#[test]
fn backing_off_once_outlasts_the_double_swing() {
    for wait in 32..=39 {
        let mut w = duel(Kind::Boss, Pattern::Double, 90., 480.);
        let press = lands(&w) - 2;
        let hp = w.enemies[0].hp;
        for n in 0..press + wait + 24 {
            step(
                &mut w,
                Actions {
                    dodge: n == press,
                    attack: n == press + wait,
                    ..Default::default()
                },
            );
        }
        assert!(w.enemies[0].hp < hp && w.player.hp == 6, "{wait}");
    }
}
/// 지나친 적은 스틱을 아직 밀고 있어도 돌아서서 벤다.
#[test]
fn a_cut_after_passing_turns_to_the_foe() {
    for wait in 9..=20 {
        let mut w = duel(Kind::Patrol, Pattern::Swipe, 80., 480.);
        // 쳐내기에는 이르게 눌러 지나친다.
        let press = lands(&w) - 18;
        let hp = w.enemies[0].hp;
        for n in 0..press + wait + 22 {
            step(
                &mut w,
                Actions {
                    dodge: n == press,
                    attack: n == press + wait,
                    ..push(if n >= press && n < press + wait + 4 {
                        1.
                    } else {
                        0.
                    })
                },
            );
        }
        assert!(w.enemies[0].hp < hp && w.player.hp == 6, "{wait}");
    }
}
/// 등 뒤의 적만 때리려 하면 그 적을 돌아보며 물러난다. 앞의 적도 때리려 하면 보던 쪽을 지킨다.
#[test]
fn a_bare_evade_backs_away_from_the_one_attacking() {
    let ready = |front: bool| {
        let mut w = duel(Kind::Patrol, Pattern::Swipe, 70., 480.);
        w.player.face = -1.;
        if front {
            let mut e = Enemy::new(Kind::Patrol, 392.);
            (e.phase, e.face) = (Phase::Tell, 1.);
            w.enemies.push(e);
        }
        w
    };
    let mut w = ready(false);
    step(&mut w, dodge(0.));
    assert!(w.player.face == 1. && w.player.vx < 0.);
    let mut w = ready(true);
    step(&mut w, dodge(0.));
    assert!(w.player.face == -1. && w.player.vx > 0.);
}
/// 뒤는 보이지 않으니 발판 끝에서 멈춘다. 스틱을 밀면 전처럼 넘어간다.
#[test]
fn backing_off_stops_at_the_edge_of_a_ledge() {
    for axis in [0., -1.] {
        let mut w = World::new(Scene::Shaft);
        let ledge = w.route.ledge().unwrap();
        w.player.body.x = ledge.x + 40.;
        w.player.body.y = ledge.y - w.player.body.h;
        w.player.face = 1.;
        step(&mut w, Actions::default());
        assert!(w.player.grounded);
        step(&mut w, dodge(axis));
        for _ in 0..30 {
            step(&mut w, Actions::default());
        }
        let on = w.player.body.bottom() == ledge.y;
        assert_eq!(on, axis == 0., "{axis}");
        if on {
            assert!(w.player.body.x < ledge.x + 10.);
        }
    }
}
/// 줄에서 얻은 빠르기는 회피가 깎지 않는다. 오르던 몸은 계속 오르고, 거꾸로 밀 때만 돌아선다.
#[test]
fn an_evade_in_flight_keeps_the_speed_of_the_rope() {
    let fly = |axis: f32| {
        let mut w = World::new(Scene::Dummy);
        w.enemies[0].body.x = 60.;
        w.player.body.x = 300.;
        w.player.body.y = 300.;
        w.player.grounded = false;
        w.player.coyote = 0;
        w.player.rising = true;
        (w.player.vx, w.player.vy) = (16., -9.);
        let (_, side) = w.player.way(axis, Tuning::default());
        step(&mut w, dodge(axis));
        assert_eq!(w.player.vx.signum(), side);
        w
    };
    for axis in [0., 1.] {
        let mut w = fly(axis);
        assert!(!w.player.can_be_hit());
        assert!(w.player.vx >= 16. && w.player.vy < -8.);
        for _ in 0..8 {
            step(&mut w, push(axis));
            assert!(w.player.vx >= 16. && w.player.vy <= 0.);
        }
    }
    assert_eq!(fly(-1.).player.vx, -12.);
}
/// 회피를 다시 못 쓰는 동안 눌러도 하던 베기가 끊기지 않는다.
#[test]
fn a_spent_evade_does_not_cut_a_swing_short() {
    let mut w = World::new(Scene::Dummy);
    w.player.cooldown = 20;
    let cut = Actions {
        attack: true,
        ..Default::default()
    };
    step(&mut w, cut);
    step(&mut w, dodge(0.));
    assert!(w.player.attack_age.is_some() && w.player.dash == 0);
    // 쓸 수 있으면 전처럼 끊고 물러난다.
    w.player.cooldown = 0;
    step(&mut w, dodge(0.));
    assert!(w.player.attack_age.is_none() && w.player.dash > 0);
}
/// 가벼운 적은 되받아친 한 대에 날아가고, 큰 적은 그 자리에서 맞는다.
#[test]
fn the_riposte_throws_a_light_foe() {
    let mut w = duel(Kind::Patrol, Pattern::Swipe, 70., 480.);
    let press = lands(&w) - 2;
    let mut thrown = false;
    for n in 0..press + 40 {
        step(
            &mut w,
            Actions {
                dodge: n == press,
                attack: n == press + 14,
                ..Default::default()
            },
        );
        thrown |= w.enemies[0].motion == Motion::Thrown;
    }
    assert!(thrown);
}
/// 물러난 뒤에 띄우거나 뛰면 공중콤보가 그대로 이어진다. 되받아치기가 끼어들지 않는다.
#[test]
fn a_launch_or_a_jump_ends_the_riposte() {
    for up in [false, true] {
        let mut w = World::new(Scene::Dummy);
        w.enemies[0].body.x = 900.;
        w.player.body.x = 480.;
        step(&mut w, dodge(0.));
        for n in 1..34 {
            let cut = Actions {
                attack: n == 32 || up && n == 11,
                aim: if up && n == 11 { -1 } else { 0 },
                jump: n == 12,
                jump_held: true,
                ..Default::default()
            };
            step(&mut w, cut);
        }
        assert!(w.player.attack_age.is_some() && w.player.dash == 0, "{up}");
        assert_eq!(w.player.evade, Evade::Back);
    }
}
/// 버튼만 눌러 물러나는 동안에도 공격과 점프로 바로 이어진다.
#[test]
fn a_bare_evade_flows_into_a_cut_or_a_jump() {
    for wait in 0..9 {
        for jump in [false, true] {
            let mut w = World::new(Scene::Explore);
            for _ in 0..30 {
                step(&mut w, push(0.));
            }
            step(&mut w, dodge(0.));
            for _ in 0..wait {
                step(&mut w, push(0.));
            }
            step(
                &mut w,
                Actions {
                    attack: !jump,
                    jump,
                    ..Default::default()
                },
            );
            let done = (0..12).any(|_| {
                let p = &w.player;
                let cut = p.dash_cut && p.attack_age.is_some();
                let hop = !p.grounded && p.vy < 0.;
                step(&mut w, push(0.));
                if jump {
                    hop
                } else {
                    cut
                }
            });
            assert!(done, "{wait} {jump}");
        }
    }
}
/// 문지기의 예고를 보고 물러난 손은, 언제 베어도 아직 안 끝난 공격 속으로 파고들지 않는다.
/// 헛친 뒤에는 파고들어 벤다.
#[test]
fn a_riposte_waits_out_the_gatekeeper() {
    for pattern in [Pattern::Slam, Pattern::Double] {
        let mut cut = 0;
        for gap in [60., 90., 120.] {
            for react in [14, 20, 27] {
                for wait in 2..=40 {
                    let mut w = duel(Kind::Boss, pattern, gap, 480.);
                    let hp = w.enemies[0].hp;
                    for n in 0..90 {
                        step(
                            &mut w,
                            Actions {
                                dodge: n == react,
                                attack: n == react + wait,
                                ..Default::default()
                            },
                        );
                        if w.enemies[0].phase == Phase::Recover && w.player.attack_age.is_none() {
                            break;
                        }
                    }
                    assert_eq!(w.player.hp, 6, "{pattern:?} {gap} {react} {wait}");
                    cut += u32::from(w.enemies[0].hp < hp);
                }
            }
        }
        assert!(cut > 40, "{pattern:?} {cut}");
    }
}
/// 문지기의 예고를 보고 아무리 일찍 물러났어도, 헛친 바로 뒤에 베면 파고들어 맞힌다.
#[test]
fn an_early_retreat_still_earns_the_riposte() {
    for pattern in [Pattern::Slam, Pattern::Double] {
        for gap in [60., 90., 105.] {
            for react in 12..=if pattern == Pattern::Slam { 38 } else { 26 } {
                for late in [0, 10] {
                    let mut w = duel(Kind::Boss, pattern, gap, 480.);
                    let hp = w.enemies[0].hp;
                    let (mut n, mut open) = (0, 0);
                    while open < 30 {
                        let over = w.enemies[0].phase == Phase::Recover;
                        step(
                            &mut w,
                            Actions {
                                dodge: n == react,
                                attack: over && open == late,
                                ..Default::default()
                            },
                        );
                        n += 1;
                        open += i32::from(over);
                    }
                    let hit = w.enemies[0].hp < hp && w.player.hp == 6;
                    assert!(hit, "{pattern:?} {gap} {react} {late}");
                }
            }
        }
    }
}
/// 헛친 뒤의 빈틈까지 보내면 파고들 수 없다. 기다려 주는 것은 치는 동안뿐이다.
#[test]
fn the_riposte_does_not_wait_forever() {
    let mut w = duel(Kind::Boss, Pattern::Slam, 90., 480.);
    for n in 0..200 {
        step(&mut w, if n == 20 { dodge(0.) } else { push(0.) });
        if w.enemies[0].phase == Phase::Recover && w.enemies[0].age > 41 {
            assert!(!w.player.slips());
            return;
        }
    }
    panic!();
}
