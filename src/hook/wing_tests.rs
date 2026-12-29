//! 나는 적을 갈고리로 끌어오는 일. 끌어온 뒤 바로 벨 수 있는지, 끌리는 동안 쏘지 못하는지를 게임 전체의 틱으로 본다.
use super::*;
use crate::{
    combat::{Motion, Weapon},
    enemy::Phase,
    input::Actions,
    scene::Scene,
    tuning::{Tuning, FLAP},
    world::World,
};
fn idle() -> Actions {
    Actions::default()
}
fn cut() -> Actions {
    Actions {
        attack: true,
        ..idle()
    }
}
fn go(w: &mut World, n: u32, a: Actions) {
    for i in 0..n {
        w.step(if i == 0 { a } else { idle() }, Tuning::default());
        w.line.freeze = w.freeze;
    }
}
/// 나는 적의 한가운데를 겨눠 톡 쏜다.
fn shoot(w: &mut World) {
    let b = w.enemies[0].body;
    let to = vec2(b.mid(), b.y + b.h * 0.5) - w.line.hero.chest();
    let a = Actions {
        hook: true,
        lean: to.normalize(),
        ..idle()
    };
    go(w, 1, a);
}
/// `side`쪽 `far`만큼 떨어진 나는 적을 쏘아, 다 끌려온 틱까지 간다. `air`면 뛰어서 쏜다.
fn reeled(side: f32, far: f32, air: bool, weapon: Weapon) -> World {
    let mut w = World::new(Scene::Flyer);
    w.weapon = weapon;
    w.player.body.x = 480.;
    w.enemies[0].body.x = 480. + side * far;
    go(&mut w, 1, idle());
    if air {
        let jump = Actions {
            jump: true,
            ..idle()
        };
        go(&mut w, 9, jump);
    }
    shoot(&mut w);
    for _ in 0..60 {
        if w.enemies[0].motion == Motion::Air {
            return w;
        }
        go(&mut w, 1, idle());
    }
    panic!("{side} {far} {air}: 끌려오지 않았다");
}
/// 끌려온 적은 검이 닿는 앞에 떠 있다. 공중에서 끌었으면 세 번 이어 벤다.
#[test]
fn a_reeled_flyer_waits_for_the_blade() {
    for weapon in Weapon::ALL {
        for side in [-1., 1.] {
            for far in [90., 180., 300.] {
                for air in [false, true] {
                    // 바로 누른 손과 조금 늦은 손.
                    for late in [1, 6, 12] {
                        let tag = format!("{weapon:?} {side} {far} {air} {late}");
                        let mut w = reeled(side, far, air, weapon);
                        let full = w.enemies[0].hp;
                        let gap = (w.enemies[0].body.mid() - w.player.body.mid()) * side;
                        assert!((30. ..64.).contains(&gap), "{tag}: {gap}");
                        go(&mut w, late, idle());
                        go(&mut w, 14, cut());
                        assert!(w.enemies[0].hp < full, "{tag}: 첫 타");
                        if !air || weapon == Weapon::Hammer {
                            continue;
                        }
                        for _ in 0..4 {
                            go(&mut w, 14, cut());
                        }
                        let e = &w.enemies[0];
                        assert!(e.doomed || e.hp == 0, "{tag}: hp {}", e.hp);
                    }
                }
            }
        }
    }
}
/// 끌려오는 동안에는 쏘지 못하고, 겨누던 것도 끊긴다. 놓치면 제 높이로 돌아가 다시 겨눈다.
#[test]
fn a_reeled_flyer_cannot_shoot_and_flies_home() {
    for wait in 0..40 {
        let mut w = World::new(Scene::Flyer);
        w.player.body.x = 300.;
        w.enemies[0].body.x = 560.;
        let home = w.enemies[0].body.y;
        go(&mut w, wait + 1, idle());
        w.projectiles.clear();
        shoot(&mut w);
        let (mut held, mut back) = (false, None);
        for n in 0..400 {
            // 다치지 않되, 다친 몸이 줄을 못 거는 때는 아니다.
            w.player.hurt = 40;
            let shots = w.projectiles.len();
            go(&mut w, 1, idle());
            let e = &w.enemies[0];
            held |= e.motion == Motion::Pulled;
            if !held {
                continue;
            }
            let low = e.body.y - home > 1.;
            if e.motion != Motion::Free {
                assert_eq!(e.phase, Phase::Stagger, "{wait}");
                assert!(w.projectiles.len() <= shots, "{wait}: 끌리며 쐈다");
            } else if low {
                assert_ne!(e.phase, Phase::Tell, "{wait}: 낮은 데서 겨눈다");
            } else {
                back.get_or_insert(n);
            }
            if back.is_some() && e.phase == Phase::Attack {
                break;
            }
        }
        assert!(held, "{wait}");
        let late = 80 + u32::from(FLAP);
        assert!(back.is_some_and(|n| n < late), "{wait} {back:?}");
        assert_eq!(w.enemies[0].phase, Phase::Attack, "{wait}: 다시 쏜다");
    }
}
/// 끌어와 세 번 벤 뒤 그림자를 부르면, 그림자가 쫓아가 다시 베고 내 앞으로 돌려보낸다.
#[test]
fn the_shade_chases_a_reeled_flyer() {
    for side in [-1., 1.] {
        for wait in [0, 6, 12, 24] {
            let mut w = World::new(Scene::Flyer);
            w.player.body.x = 480.;
            w.enemies[0].hp = 20;
            for _ in 0..90 {
                w.enemies[0].body.x = 480. + side * 300.;
                w.player.hurt = 40;
                go(&mut w, 1, idle());
            }
            w.projectiles.clear();
            let jump = Actions {
                jump: true,
                ..idle()
            };
            go(&mut w, 9, jump);
            shoot(&mut w);
            for _ in 0..40 {
                if w.enemies[0].motion == Motion::Air {
                    break;
                }
                go(&mut w, 1, idle());
            }
            for _ in 0..3 {
                go(&mut w, 14, cut());
            }
            let hp = w.enemies[0].hp;
            assert_eq!(w.echo.shade.marks(), 3, "{side} {wait}");
            go(&mut w, wait, idle());
            let call = Actions {
                echo: true,
                ..idle()
            };
            go(&mut w, 44, call);
            let e = &w.enemies[0];
            assert!(e.hp <= hp - 3, "{side} {wait}: {}", e.hp);
            let gap = (e.body.mid() - w.player.body.mid()) * side;
            assert!((0. ..90.).contains(&gap), "{side} {wait}: {gap}");
        }
    }
}
