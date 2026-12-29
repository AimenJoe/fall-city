use super::*;
use crate::scene::Scene;

fn go(w: &mut World, a: Actions) {
    w.step(a, Tuning::default());
}
fn hook() -> Actions {
    Actions {
        hook: true,
        ..Default::default()
    }
}
fn hit() -> Actions {
    Actions {
        attack: true,
        ..Default::default()
    }
}
/// 멈춘 틱을 빼고 간다.
fn tick(w: &mut World, a: Actions) {
    go(w, a);
    while w.freeze > 0 {
        go(w, Default::default());
    }
}
/// 앞에 `kind` 하나를 `gap`만큼 떨어뜨려 두고 톡 쏜다.
fn facing(kind: Kind, gap: f32) -> World {
    let mut w = World::new(Scene::Patrol);
    w.enemies = vec![Enemy::new(kind, 300. + gap), Enemy::new(Kind::Dummy, 900.)];
    w.player.body.x = 300.;
    w
}
/// 쏜 뒤 `press`틱째에 공격을 누르고, 몸짓이 나올 때까지 간다. 나온 틱을 돌려준다.
fn ride(w: &mut World, press: Option<usize>) -> Option<usize> {
    tick(w, hook());
    for n in 0..90 {
        tick(
            w,
            if Some(n) == press {
                hit()
            } else {
                Default::default()
            },
        );
        if w.tow.feat.is_some() {
            return Some(n);
        }
    }
    None
}

struct Dice(u32);
impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Cut,
    Jug,
    Hook(bool),
    Mash,
}
/// 앞의 적 하나를 쓰러뜨리는 데 걸리는 실제 틱(멈춤도 센다). 맞은 수도 돌려준다.
fn kill(kind: Kind, weapon: Weapon, way: Way, seed: u32) -> (u32, u8, u32, u32) {
    let mut d = Dice(seed * 7919 + 1);
    let mut w = World::new(Scene::Patrol);
    w.weapon = weapon;
    w.enemies = vec![
        Enemy::new(kind, 520. + d.unit() * 120.),
        Enemy::new(Kind::Dummy, 5000.),
    ];
    w.player.body.x = 300.;
    w.player.hp = 200;
    let (mut real, mut feats, mut clean, mut id) = (0, 0, 0, 0);
    let mut wait = 0i32;
    while w.enemies[0].hp > 0 && real < 6000 {
        let gap = w.enemies[0].body.mid() - w.player.body.mid();
        let mut a = Actions::default();
        let near = gap.abs() < 70.;
        match way {
            Way::Cut | Way::Jug => {
                a.axis = if near {
                    if gap.signum() == w.player.face {
                        0.
                    } else {
                        gap.signum()
                    }
                } else {
                    gap.signum()
                };
                a.attack = near && real % 8 == 0;
                if way == Way::Jug && w.player.chain == 2 {
                    a.aim = -1;
                }
            }
            Way::Hook(_) | Way::Mash => {
                wait -= 1;
                let riding = !matches!(w.line.rope, Rope::Idle);
                if !riding
                    && w.tow.feat.is_none()
                    && w.tow.dash.is_none()
                    && w.player.hurt < 40
                    && wait < 0
                {
                    // 돌아서서 다시 건다. 너무 가까우면 물러난다.
                    if gap.abs() < 150. {
                        a.axis = if w.player.body.x < 60. {
                            1.
                        } else if w.player.body.x > 860. {
                            -1.
                        } else {
                            -gap.signum()
                        };
                    } else if w.player.face != gap.signum() {
                        a.axis = gap.signum();
                    } else {
                        a.hook = true;
                        wait = 12;
                    }
                }
                if way == Way::Mash {
                    a.attack = riding && real % 5 == 0;
                } else if let Rope::Stuck { .. } = w.line.rope {
                    let left = (gap.abs() - 46.) / w.line.hero.v.x.abs().max(1.);
                    a.attack = w.tow.press.is_none()
                        && left < if way == Way::Hook(true) { 4. } else { 14. };
                } else if let Rope::Yank { age, .. } = w.line.rope {
                    a.attack =
                        w.tow.press.is_none() && age >= if way == Way::Hook(true) { 6 } else { 1 };
                }
            }
        }
        go(&mut w, a);
        real += 1;
        if let Some(f) = w.tow.feat {
            if f.id != id {
                id = f.id;
                feats += 1;
                clean += u32::from(f.clean);
            }
        }
    }
    (real, 200 - w.player.hp, feats, clean)
}
#[test]
fn zz_time() {
    for kind in [Kind::Patrol, Kind::Leaper, Kind::Flyer, Kind::Boss] {
        for weapon in Weapon::ALL {
            for way in [
                Way::Cut,
                Way::Jug,
                Way::Hook(false),
                Way::Hook(true),
                Way::Mash,
            ] {
                let r: Vec<_> = (1..=60).map(|s| kill(kind, weapon, way, s)).collect();
                let mut t: Vec<_> = r.iter().map(|r| r.0).collect();
                t.sort();
                let m =
                    |f: fn(&(u32, u8, u32, u32)) -> u32| r.iter().map(f).sum::<u32>() as f32 / 60.;
                println!(
                    "{kind:?} {weapon:?} {way:?}: {:.2}s hurt {:.1} feats {:.1} clean {:.1}",
                    t[30] as f32 / 60.,
                    m(|r| r.1.into()),
                    m(|r| r.2),
                    m(|r| r.3)
                );
            }
        }
    }
}
