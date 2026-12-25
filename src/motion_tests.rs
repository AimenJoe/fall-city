use crate::{
    input::Actions,
    player::Player,
    tuning::Tuning,
    world::{World, TERRAIN},
};
fn input(axis: f32) -> Actions {
    Actions {
        axis,
        ..Default::default()
    }
}
fn travel(t: Tuning, start: f32, goal: f32, air: bool) -> (usize, usize, f32, f32) {
    let mut p = Player::new();
    p.vx = start;
    p.grounded = !air;
    if air {
        p.body.y -= 150.;
    }
    let mut first = 0;
    let mut distance = 0.;
    let mut response = 0.;
    for i in 1..=20 {
        p.tick(input(goal), t, &TERRAIN);
        if i == 1 {
            response = p.vx;
        }
        if p.vx * goal > 0. && first == 0 {
            first = i;
        }
        distance += p.vx;
        if (p.vx - t.speed * goal).abs() < 0.001 {
            return (i, first, response, distance);
        }
    }
    panic!("target not reached")
}
fn jump(t: Tuning, hold: usize) -> (f32, usize) {
    let mut p = Player::new();
    let mut rise = 0_f32;
    for i in 0..80 {
        p.tick(
            Actions {
                jump: i == 0,
                jump_held: i < hold,
                ..Default::default()
            },
            t,
            &TERRAIN,
        );
        rise = rise.max(432. - p.body.y);
        if p.grounded {
            return (rise, i + 1);
        }
    }
    panic!("missed floor")
}
#[test]
fn motion_table() {
    for new in [false, true] {
        let t = Tuning::default().motion(new);
        let run = travel(t, 0., 1., false);
        let stop = travel(t, t.speed, 0., false);
        let turn = travel(t, t.speed, -1., false);
        let air = travel(t, t.speed, -1., true);
        let tap = jump(t, 0);
        let short = jump(t, 4);
        let high = jump(t, 80);
        println!("new={new} start={run:?} stop={stop:?} turn={turn:?} air={air:?} tap={tap:?} four={short:?} high={high:?}");
        assert_eq!(run.1, 1);
        assert!(run.2 > 0.);
        assert_eq!(
            (run.0, stop.0, turn.0, turn.1, air.0, air.1),
            if new {
                (2, 2, 3, 1, 2, 1)
            } else {
                (4, 4, 7, 4, 7, 4)
            }
        );
        assert!(tap.0 < short.0 && short.0 < high.0 && high.0 < 160.);
        assert!(high.0 > 125.);
    }
}
#[test]
fn buffer_boundary_and_coyote() {
    for new in [false, true] {
        let t = Tuning::default().motion(new);
        for lead in 1..=10 {
            let mut p = Player::new();
            p.grounded = false;
            p.body.y -= 18. * lead as f32;
            p.vy = 18.;
            for i in 0..=lead {
                p.tick(
                    Actions {
                        jump: i == 0,
                        ..Default::default()
                    },
                    t,
                    &TERRAIN,
                );
            }
            assert_eq!(p.vy < 0., lead < t.jump_buffer);
        }
        for lag in 1..=9 {
            let mut w = World::new(8);
            w.player.body.x = 608.;
            w.player.body.y = 342.;
            w.player.vx = 4.5;
            for i in 0..=lag {
                w.step(
                    Actions {
                        jump: i == lag,
                        ..input(1.)
                    },
                    t,
                );
            }
            assert_eq!(w.player.vy < 0., lag < t.coyote, "lag={lag}");
        }
    }
}
#[test]
fn airborne_combat_and_no_extra_jump() {
    for modern in [true, false] {
        let t = Tuning::default().motion(modern);
        for attack in [true, false] {
            let mut p = Player::new();
            p.tick(
                Actions {
                    jump: true,
                    jump_held: true,
                    ..input(1.)
                },
                t,
                &TERRAIN,
            );
            let v = p.vy;
            p.tick(
                Actions {
                    jump: true,
                    jump_held: true,
                    attack,
                    dodge: !attack,
                    ..input(-1.)
                },
                t,
                &TERRAIN,
            );
            assert!(!p.grounded);
            assert!(p.vy > v);
            assert_eq!(p.attack_age.is_some(), attack);
            assert_eq!(p.dash > 0, !attack);
        }
    }
}

#[test]
fn running_jump_carries_speed_without_sacrificing_reversal() {
    let t = Tuning::default().motion(true);
    for dir in [-1., 1.] {
        for axis in [0., 0.5, 1., -1.] {
            let mut p = Player::new();
            p.body.x = 480.;
            for _ in 0..10 {
                p.tick(input(dir), t, &TERRAIN);
            }
            let start = p.body.x;
            for tick in 0..70 {
                p.tick(
                    Actions {
                        jump: tick == 0,
                        jump_held: true,
                        ..input(axis * dir)
                    },
                    t,
                    &TERRAIN,
                );
                if tick == 0 {
                    if axis < 0. {
                        assert!(dir * p.vx < 0.);
                    } else {
                        assert!(dir * p.vx > 4.);
                    }
                }
                if p.grounded {
                    break;
                }
            }
            assert!(p.grounded);
            let distance = (p.body.x - start) * dir;
            println!("axis={axis} net={distance}");
            if axis == 0. {
                assert!((58.0..65.0).contains(&distance));
            } else if axis == 0.5 {
                assert!((95.0..120.0).contains(&distance));
            } else {
                assert!(axis * distance > 170.);
            }
        }
    }
}

#[test]
fn jump_edge_never_locks_continuous_steering() {
    for axis in [0., -1., 1.] {
        let mut l = crate::input::Latch::default();
        l.push(Actions {
            jump: true,
            jump_held: true,
            ..input(1.)
        });
        l.push(Actions {
            jump_held: true,
            ..input(axis)
        });
        let first = l.take();
        assert!(first.jump && first.jump_held);
        assert_eq!(first.axis, axis);
        let next = l.take();
        assert!(!next.jump && next.jump_held);
        assert_eq!(next.axis, axis);
    }
}
