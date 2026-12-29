use super::*;
use crate::{
    ground::Ground,
    hook::{Cell, BODY, TILE},
    open_tests::Dice,
    scene::Scene,
};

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
    if kind == Kind::Flyer {
        // 톡 쏜 줄이 닿는 높이에 띄운다.
        let e = &mut w.enemies[0];
        e.body.y = w.player.body.y;
        e.roost = e.body.y;
    }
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

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// 걸어가 벤다.
    Cut,
    /// 걸고 벤다. 참이면 닿을 때에 맞춰 누른다.
    Hook(bool),
    /// 걸고 마구 누른다.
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
            Way::Cut => {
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
/// 예순 판의 가운데 시간(초).
fn median(kind: Kind, weapon: Weapon, way: Way) -> f32 {
    let mut all: Vec<_> = (1..=60).map(|s| kill(kind, weapon, way, s).0).collect();
    all.sort();
    let secs = all[30] as f32 / 60.;
    println!("{kind:?} {weapon:?} {way:?}: {secs:.2}초");
    secs
}
/// 때를 맞추면 걸어가 베기보다 훨씬 빠르고, 일찍 눌러도 손해가 없다. 마구 누르는 것은 맞추는 것만 못하다.
#[test]
fn a_ride_with_the_blade_beats_walking_up_and_never_costs_more() {
    for kind in [Kind::Patrol, Kind::Leaper, Kind::Boss] {
        let of = |way| median(kind, Weapon::Sword, way);
        let (cut, early, clean, mash) = (
            of(Way::Cut),
            of(Way::Hook(false)),
            of(Way::Hook(true)),
            of(Way::Mash),
        );
        assert!(early < cut * 1.1, "{kind:?}: {cut} {early}");
        assert!(
            clean < cut * 0.8 && clean < mash,
            "{kind:?}: {cut} {clean} {mash}"
        );
        assert!(clean > 0.4, "{kind:?}: 너무 쉽다 {clean}");
    }
}
/// 끌려온 적은 온 쪽으로 되날아가 뒤에 있던 적을 친다. 양쪽에서, 세 무기로, 일찍 누르든 딱 맞추든 같다.
#[test]
fn a_reeled_foe_flies_back_and_bowls_the_next() {
    for weapon in Weapon::ALL {
        for side in [-1., 1.] {
            for early in [true, false] {
                let tag = format!("{weapon:?} {side} {early}");
                let mut w = World::new(Scene::Patrol);
                w.weapon = weapon;
                w.player.body.x = 480.;
                w.player.face = side;
                w.enemies = [220., 330.]
                    .map(|d| Enemy::new(Kind::Leaper, 480. + side * d))
                    .to_vec();
                for e in &mut w.enemies {
                    (e.hp, e.max_hp) = (12, 12);
                }
                tick(&mut w, hook());
                let mut age = 0;
                while w.tow.feat.is_none() {
                    age += u32::from(matches!(w.line.rope, Rope::Yank { .. }));
                    let now = age == if early { 1 } else { 8 };
                    tick(&mut w, if now { hit() } else { Default::default() });
                    assert!(w.ticks < 60, "{tag}");
                }
                let f = w.tow.feat.unwrap();
                assert_eq!((f.trick, f.clean), (Trick::Swat, !early), "{tag}");
                assert!(f.dir.x * side > 0.8 && w.player.face == side, "{tag}");
                assert_eq!(w.enemies[0].motion, Motion::Thrown, "{tag}");
                let hp = w.enemies[1].hp;
                for _ in 0..40 {
                    tick(&mut w, Default::default());
                }
                assert!(w.enemies[1].hp < hp, "{tag}: 뒤의 적");
                assert_eq!(w.player.hp, 6, "{tag}");
            }
        }
    }
}
/// 줄이 걸린 뒤 어느 틱에 누르든 한 번만 나가고, 닿기 다섯 틱 앞부터만 딱 맞춘 것이다.
#[test]
fn a_press_waits_for_the_touch() {
    for (kind, gap) in [
        (Kind::Patrol, 260.),
        (Kind::Flyer, 260.),
        (Kind::Boss, 300.),
    ] {
        // 앞에 떠서 기다리는 나는 적에게 늦게 누르면 이어 베기가 된다.
        let late = if kind == Kind::Flyer { 0 } else { T.late };
        let span = u32::from(T.clean + late) + 1;
        // 맨 나중에 눌러도 되는 틱을 먼저 찾는다.
        let last = (0..60)
            .rev()
            .find(|&n| ride(&mut facing(kind, gap), Some(n)).is_some())
            .unwrap();
        let mut clean = 0;
        for n in 1..=last {
            let mut w = facing(kind, gap);
            ride(&mut w, Some(n));
            let f = w.tow.feat.unwrap_or_else(|| panic!("{kind:?} {n}/{last}"));
            assert!(f.trick != Trick::Bounce, "{kind:?} {n}");
            clean += u32::from(f.clean);
            assert!(f.clean == (last - n < span as usize), "{kind:?} {n}/{last}");
            for _ in 0..40 {
                tick(&mut w, Default::default());
                assert!(w.tow.feat.is_none_or(|g| g.id == f.id), "두 번 나갔다");
            }
        }
        assert_eq!(clean, span, "{kind:?}");
        // 처음부터 마구 두드리면 첫 누름만 세어 딱 맞지 않는다.
        let mut w = facing(kind, gap);
        tick(&mut w, hook());
        for n in 0..90 {
            tick(
                &mut w,
                if n % 3 == 1 {
                    hit()
                } else {
                    Default::default()
                },
            );
            if let Some(f) = w.tow.feat {
                assert!(!f.clean, "{kind:?}");
            }
        }
    }
}
/// 누르지 않으면 예전처럼 작은 적은 손에 잡히고, 큰 적 앞에는 내려선다.
#[test]
fn without_a_press_nothing_changes() {
    let mut w = facing(Kind::Patrol, 260.);
    assert_eq!(ride(&mut w, None), None);
    let mut w = facing(Kind::Patrol, 260.);
    tick(&mut w, hook());
    let held = (0..40).any(|_| {
        tick(&mut w, Default::default());
        w.enemies[0].motion == Motion::Held
    });
    assert!(held);
    let mut w = facing(Kind::Boss, 260.);
    let hp = w.enemies[0].hp;
    assert_eq!(ride(&mut w, None), None);
    assert_eq!(w.enemies[0].hp, hp);
}
/// 꿰뚫은 몸은 다치지 않고 적의 등 뒤에 돌아서서 선다. 달려드는 문지기도 뚫는다.
#[test]
fn a_pierce_ends_behind_the_foe_facing_it() {
    for weapon in Weapon::ALL {
        for gap in [120., 200., 320.] {
            for attack in [false, true] {
                let tag = format!("{weapon:?} {gap} {attack}");
                let mut w = facing(Kind::Boss, gap);
                w.weapon = weapon;
                let b = &mut w.enemies[0];
                b.face = -1.;
                if attack {
                    (b.phase, b.pattern, b.age) = (Phase::Attack, crate::enemy::Pattern::Rush, 0);
                }
                let hp = b.hp;
                tick(&mut w, hook());
                while w.tow.feat.is_none() {
                    // 닿기 바로 앞에서 누른다.
                    let left = (w.enemies[0].body.x - w.player.body.right())
                        / (w.line.hero.v.x - w.enemies[0].vx).max(1.);
                    let now = matches!(w.line.rope, Rope::Stuck { .. })
                        && left < 4.
                        && w.tow.press.is_none();
                    tick(&mut w, if now { hit() } else { Default::default() });
                    assert!(w.ticks < 80, "{tag}");
                }
                assert!(w.tow.feat.unwrap().clean, "{tag}");
                assert_eq!(w.tow.feat.unwrap().trick, Trick::Pierce, "{tag}");
                while w.tow.dash.is_some() {
                    tick(&mut w, Default::default());
                }
                let (p, e) = (&w.player, &w.enemies[0]);
                assert!(p.body.x > e.body.mid() && p.face == -1., "{tag}");
                assert!(e.hp < hp && p.hp == 6, "{tag}: {}", p.hp);
            }
        }
    }
}
/// 휘두르는 문지기의 앞은 느리게는 막혀 튕겨 나고, 빠르거나 딱 맞추면 뚫린다. 막혀도 다치지 않는다.
#[test]
fn a_swinging_guard_turns_a_slow_ride_aside() {
    let run = |v: f32, clean: bool| {
        let mut w = facing(Kind::Boss, 70.);
        let b = &mut w.enemies[0];
        (b.phase, b.pattern, b.face) = (Phase::Attack, crate::enemy::Pattern::Double, -1.);
        let hp = b.hp;
        w.run_through(0, vec2(v, 0.), clean, Tuning::default());
        let trick = w.tow.feat.unwrap().trick;
        // 두 번 휘두르기의 둘째까지, 그 공격이 다 끝나도록 가만히 있는다.
        while w.enemies[0].phase == Phase::Attack {
            tick(&mut w, Default::default());
        }
        assert_eq!(w.player.hp, 6, "{v} {clean}");
        (trick, hp - w.enemies[0].hp)
    };
    assert_eq!(run(13., false), (Trick::Bounce, 0));
    assert_eq!(run(13., true), (Trick::Pierce, 3));
    assert_eq!(run(19., false), (Trick::Pierce, 3));
    assert_eq!(run(19., true), (Trick::Pierce, 4));
}
/// 튕겨 난 몸은 그 공격이 어느 틱이었든 끝날 때까지 다치지 않는다. 다음 공격과 다른 적의 것은 맞는다.
#[test]
fn a_bounced_body_is_safe_from_that_swing_alone() {
    use crate::enemy::Pattern;
    let mut other = 0;
    for pattern in [Pattern::Rush, Pattern::Slam, Pattern::Double] {
        for age in 0..pattern.timing().attack {
            for near in [false, true] {
                let mut w = facing(Kind::Boss, 70.);
                let b = &mut w.enemies[0];
                (b.phase, b.pattern, b.face, b.age) = (Phase::Attack, pattern, -1., age);
                b.vx = if pattern == Pattern::Rush { -9. } else { 0. };
                if near {
                    // 등 뒤에서 막 휘두르기 시작하는 다른 적.
                    let mut e = Enemy::new(Kind::Patrol, 235.);
                    (e.phase, e.pattern, e.face) = (Phase::Tell, Pattern::Swipe, 1.);
                    w.enemies.push(e);
                }
                w.run_through(0, vec2(13., 0.), false, Tuning::default());
                assert_eq!(w.tow.feat.unwrap().trick, Trick::Bounce);
                while w.enemies[0].phase == Phase::Attack {
                    tick(&mut w, Default::default());
                    assert!(near || w.player.hp == 6, "{pattern:?} {age}");
                }
                if near {
                    (0..60).for_each(|_| tick(&mut w, Default::default()));
                    other += u32::from(w.player.hp < 6);
                } else {
                    // 다음 공격부터는 다시 맞는다.
                    let hurt = (0..400).any(|_| {
                        tick(&mut w, Default::default());
                        w.player.hp < 6
                    });
                    assert!(hurt, "{pattern:?} {age}");
                }
            }
        }
    }
    assert!(other > 20, "{other}");
}
/// 줄을 쏘아 문지기에게 끌려가다 튕기고 가만히 있어도, 그 공격이 끝날 때까지 다치지 않는다.
#[test]
fn an_early_press_into_a_swinging_guard_never_costs_a_heart() {
    use crate::enemy::Pattern;
    let mut bounced = 0;
    for pattern in [Pattern::Rush, Pattern::Slam, Pattern::Double] {
        for gap in (80..=260).step_by(12) {
            for lead in 0..40 {
                let mut w = facing(Kind::Boss, gap as f32);
                let b = &mut w.enemies[0];
                (b.phase, b.pattern, b.face) = (Phase::Tell, pattern, -1.);
                b.age = pattern.timing().tell.saturating_sub(lead);
                b.target = 300.;
                ride(&mut w, Some(1));
                let hit = w.player.hp < 6;
                if hit || w.tow.feat.is_none_or(|f| f.trick != Trick::Bounce) {
                    continue;
                }
                bounced += 1;
                while w.enemies[0].phase == Phase::Attack {
                    tick(&mut w, Default::default());
                }
                assert_eq!(w.player.hp, 6, "{pattern:?} {gap} {lead}");
            }
        }
    }
    assert!(bounced > 30, "{bounced}");
}
/// 꿰뚫린 가벼운 적은 나란히 떠서 세 번 더 베인다. 같은 공중에서 또 꿰뚫으면 날아가 버린다.
#[test]
fn a_pierced_flyer_can_be_cut_three_times_then_leaves() {
    for weapon in [Weapon::Sword, Weapon::Spear] {
        for side in [-1., 1.] {
            let mut w = World::new(Scene::Flyer);
            w.weapon = weapon;
            w.player.body.x = 480. - side * 60.;
            w.player.body.y = w.enemies[0].body.y;
            w.player.grounded = false;
            w.enemies[0].body.x = 480.;
            (w.enemies[0].hp, w.enemies[0].max_hp) = (30, 30);
            w.run_through(0, vec2(side * 15., -2.), false, Tuning::default());
            while w.tow.dash.is_some() {
                tick(&mut w, Default::default());
            }
            let hp = w.enemies[0].hp;
            for _ in 0..3 {
                tick(&mut w, hit());
                for _ in 0..13 {
                    tick(&mut w, Default::default());
                }
            }
            assert!(
                w.enemies[0].hp <= hp - 3,
                "{weapon:?} {side}: {}",
                w.enemies[0].hp
            );
        }
    }
    let mut w = World::new(Scene::Flyer);
    w.enemies[0].hp = 30;
    for want in [Motion::Air, Motion::Thrown] {
        w.run_through(0, vec2(15., 0.), true, Tuning::default());
        assert_eq!(w.enemies[0].motion, want);
    }
}
/// 도시에서 아무렇게나 걸고, 베고, 되감아도 몸은 돌에 묻히지 않고 줄의 상태도 남지 않는다.
#[test]
fn a_careless_blade_never_leaves_the_city() {
    let feats: u32 = std::thread::scope(|s| {
        let runs: Vec<_> = (0..16).map(|k| s.spawn(move || roam(k))).collect();
        runs.into_iter().map(|r| r.join().unwrap()).sum()
    });
    println!("도시에서 나온 새 공격 {feats}");
    assert!(feats > 100);
}
fn roam(seed: u32) -> u32 {
    let mut w = World::new(Scene::City);
    let (mut d, mut a) = (Dice(seed * 7919 + 5), Actions::default());
    let (mut feats, mut id) = (0, 0);
    let m = w.line.map.clone();
    let open: Vec<Vec2> = (6..m.h - 6)
        .flat_map(|y| (6..m.w - 6).map(move |x| Cell(x, y)))
        .map(|c| vec2(c.0 as f32 + 0.5, c.1 as f32 + 1.) * TILE)
        .filter(|&f| {
            let b = |k: f32| Aabb::new(f.x - BODY.x * 0.5 + k, f.y - BODY.y, BODY.x, BODY.y);
            m.stands(&b(0.)) && m.clear(&b(0.)) && m.clear(&b(120.)) && m.clear(&b(-120.))
        })
        .collect();
    for i in 0..60 * 60 {
        if i % 300 == 0 {
            // 곁에 작은 적과 큰 적과 나는 적을 세운다.
            let f = open[(d.unit() * open.len() as f32) as usize];
            w.let_go();
            w.stand(f);
            w.enemies = [
                (Kind::Patrol, -130.),
                (Kind::Boss, 125.),
                (Kind::Flyer, 118.),
            ]
            .map(|(k, x)| Enemy::at(k, f + vec2(x, if k == Kind::Flyer { -60. } else { 0. })))
            .to_vec();
        }
        (w.player.hp, w.route.wins) = (6, u16::MAX);
        if i % 9 == 0 {
            a.axis = (d.unit() * 3.).floor() - 1.;
            let r = d.unit() * std::f32::consts::TAU;
            a.lean = if d.unit() < 0.4 {
                Vec2::ZERO
            } else {
                Vec2::from_angle(r)
            };
            a.hook_held = d.unit() < 0.3;
        }
        a.hook = d.unit() < 0.06;
        a.attack = d.unit() < 0.12;
        a.jump = d.unit() < 0.03;
        a.dodge = d.unit() < 0.01;
        a.echo = d.unit() < 0.004;
        w.step(a, Tuning::default());
        w.line.freeze = w.freeze;
        w.line.events.clear();
        w.events.clear();
        let b = w.player.body;
        let hull = Aabb::new(b.mid() - BODY.x * 0.5, b.bottom() - BODY.y, BODY.x, BODY.y);
        assert!(w.line.map.clear(&hull), "{seed} {i} {b:?} {:?}", w.tow.feat);
        if let Some(f) = w
            .tow
            .feat
            .filter(|f| f.id != id && f.trick != Trick::Bounce)
        {
            id = f.id;
            feats += 1;
        }
    }
    feats
}
