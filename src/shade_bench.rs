//! 되감기 위에서 그림자 방식을 같은 봇으로 견준다. `cargo test --release shade_bench -- --ignored --nocapture`
use crate::{
    collision::Aabb,
    combat::Motion,
    enemy::{Pattern, Phase},
    input::Actions,
    route::{Room, BELL},
    scene::Scene,
    shade::Style,
    tuning::Tuning,
    world::World,
};
const CASES: [Option<Style>; 5] = [
    None,
    Some(Style::Base),
    Some(Style::Tandem),
    Some(Style::After),
    Some(Style::Still),
];
fn name(s: Option<Style>) -> &'static str {
    match s {
        None => "그림자 없음",
        Some(Style::Base) => "되감기만",
        Some(Style::Tandem) => "되감는 동안 쫓아 베기",
        Some(Style::After) => "되감은 뒤 쫓아 베기",
        Some(Style::Still) => "되감지 않고 쫓아 베기",
    }
}
fn world(scene: Scene, s: Option<Style>) -> World {
    let mut w = World::new(scene);
    w.echo.shade.style = s.unwrap_or_default();
    w
}
fn ready(w: &World) -> bool {
    match w.echo.shade.style {
        Style::Still => w.echo.shade.marks() > 0,
        _ => w.echo.ready() && w.echo.rewind().is_none(),
    }
}
/// 봇이 지금 눌러 볼 만한가. 재현만 하는 방식은 재현이 이 적에게 닿을 때 누른다.
fn good(w: &World, s: Style, foe: Aabb, marks: usize) -> bool {
    match s {
        Style::Base => w.echo.next_strike(foe).is_some(),
        _ => w.echo.shade.marks() >= marks,
    }
}
/// 멈춘 틱을 건너 규칙이 한 틱 갈 때까지.
fn live(w: &mut World, a: Actions) {
    let was = w.ticks;
    w.step(a, Tuning::default());
    let rest = Actions {
        attack: false,
        jump: false,
        echo: false,
        hook: false,
        dodge: false,
        ..a
    };
    for _ in 0..30 {
        if w.ticks != was || w.player.hp == 0 || w.cleared {
            break;
        }
        w.step(rest, Tuning::default());
    }
}
fn free(w: &World) -> bool {
    let e = &w.enemies[0];
    e.phase != Phase::Stagger && e.motion == Motion::Free
}
/// 튼튼한 순찰자 하나 앞까지 걸어가 선다. 되감으면 `walk`만큼 돌아간다.
fn ring(s: Option<Style>, walk: f32) -> World {
    let mut w = world(Scene::Patrol, s);
    let e = &mut w.enemies[0];
    (e.hp, e.max_hp) = (200, 200);
    w.player.body.x = 300. - walk;
    for _ in 0..95 {
        w.enemies[0].body.x = 700.;
        w.enemies[0].phase = Phase::Approach;
        live(&mut w, Actions::default());
    }
    while w.player.body.x < 300. {
        w.enemies[0].body.x = 700.;
        w.enemies[0].phase = Phase::Approach;
        live(
            &mut w,
            Actions {
                axis: 1.,
                ..Default::default()
            },
        );
    }
    w.enemies[0].body.x = w.player.body.right() + 30.;
    w
}
#[derive(Default, Debug)]
struct Link {
    tries: u32,
    lands: u32,
    /// 세 번째 타부터 내 다음 타까지, 적이 풀려 있던 틱과 모든 틱.
    loose: u32,
    span: u32,
    /// 그 뒤 풀리지 않고 이어진 내 타수.
    more: u32,
    hit: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum Then {
    Once,
    Ground,
    /// 위 + 공격으로 띄우고 따라 뛰어 벤다.
    Launch,
}
/// 세 번 베고 `late`틱 뒤 그림자, `back`틱 뒤부터 공격.
fn link(s: Option<Style>, walk: f32, late: u32, back: u32, then: Then) -> Link {
    let mut w = ring(s, walk);
    let mut m = Link::default();
    let call = 28 + late;
    let mut own = 0;
    let mut mine = 0;
    let mut broke = false;
    for i in 0..call + back + if then == Then::Once { 16 } else { 90 } {
        w.player.hp = 6;
        let again = i >= call + back
            && (i - call - back).is_multiple_of(14)
            && (then != Then::Once || i == call + back);
        let up = then == Then::Launch;
        live(
            &mut w,
            Actions {
                attack: [0, 14, 28].contains(&i) || again,
                aim: if up && i == call + back { -1 } else { 0 },
                jump: up && i == call + back + 8,
                jump_held: up && i >= call + back + 8,
                echo: s.is_some() && i == call,
                ..Default::default()
            },
        );
        if w.enemies[0].last_attack != own {
            own = w.enemies[0].last_attack;
            if mine < 3 {
                mine += 1;
            } else if !m.hit {
                m.hit = true;
                broke = false;
                m.more = 1;
            } else if !broke {
                m.more += 1;
            }
        } else if mine == 3 && !m.hit {
            m.span += 1;
            m.loose += free(&w) as u32;
        }
        broke |= free(&w);
    }
    (m.tries, m.lands) = (w.echo.shade.tries, w.echo.shade.lands);
    m
}
#[test]
#[ignore = "견주는 표를 찍는다"]
fn windows() {
    println!("# 누른 뒤 12틱부터 100틱까지, 공격 한 번이 풀리기 전의 적에게 닿는 때");
    for s in CASES {
        for walk in [0., 120., 260.] {
            for late in [12, 30] {
                let ok: String = (12..=100)
                    .map(|b| {
                        let m = link(s, walk, late, b, Then::Once);
                        match (m.hit, m.loose) {
                            (true, 0) => '#',
                            (true, _) => '-',
                            _ => '.',
                        }
                    })
                    .collect();
                let m = link(s, walk, late, 60, Then::Once);
                println!(
                    "{:<12} {walk:>3} {late:>2} {}/{} {ok}",
                    name(s),
                    m.lands,
                    m.tries
                );
            }
        }
    }
    println!("# 뛰며 이어 벨 때 풀리지 않고 이어진 내 타수");
    for then in [Then::Ground, Then::Launch] {
        println!(
            "{}",
            if then == Then::Ground {
                "땅에서"
            } else {
                "띄워서"
            }
        );
        for (s, walk) in CASES[1..]
            .iter()
            .flat_map(|&s| [0., 120., 260.].map(|w| (s, w)))
        {
            let row: String = (20..=80)
                .map(|b| {
                    let m = link(s, walk, 18, b, then);
                    let n = if m.hit && m.loose == 0 { m.more } else { 0 };
                    char::from_digit(n.min(9), 10).unwrap()
                })
                .collect();
            println!("{:<12} {walk:>3} {row}", name(s));
        }
    }
}
/// 문지기 혼자. world.rs의 시험 봇과 같은 읽기에, 준비되면 쉬는 틈에 그림자를 섞는다.
fn boss(s: Option<Style>, seed: u32) -> (u32, u32, bool) {
    let mut w = world(Scene::Boss, s);
    for _ in 0..seed * 3 {
        live(&mut w, Actions::default());
    }
    w.player.hp = 6;
    let mut holding = false;
    let (mut busy, mut lost) = (0u32, 0u32);
    let start = w.ticks;
    for _ in 0..12000 {
        let (e, p) = (&w.enemies[0], &w.player);
        let dx = e.body.mid() - p.body.mid();
        let (dir, d) = (dx.signum(), dx.abs());
        let mut a = Actions::default();
        busy = busy.saturating_sub(1);
        match e.phase {
            Phase::Tell | Phase::Attack => match e.pattern {
                Pattern::Rush => {
                    if e.phase == Phase::Tell && e.age >= 19 && !holding && p.grounded {
                        a.jump = true;
                        holding = true;
                    }
                    a.jump_held = holding;
                    if e.phase == Phase::Attack
                        && p.can_be_hit()
                        && e.danger().is_some_and(|b| b.overlaps(p.body))
                    {
                        a.dodge = true;
                        a.axis = dir;
                    }
                }
                Pattern::Slam => {
                    let away = p.body.mid() - e.target;
                    if away.abs() < 120. {
                        a.axis = if away.abs() < 5. {
                            if p.body.mid() < 480. {
                                1.
                            } else {
                                -1.
                            }
                        } else {
                            away.signum()
                        };
                    }
                }
                Pattern::Double if d < 140. && -dx * e.face > 0. => a.axis = -dir,
                _ => {}
            },
            _ => {
                holding = false;
                if d > 58. {
                    a.axis = dir;
                } else if d < 43. {
                    a.axis = -dir;
                } else if p.face != dir {
                    a.axis = dir;
                }
                if e.phase == Phase::Recover && d > 43. && d < 79. && p.face == dir && busy == 0 {
                    a.attack = true;
                    busy = 14;
                }
            }
        }
        if let Some(s) = s
            && (busy == 0 || a.attack)
            && ready(&w)
        {
            let good = good(&w, s, e.body, crate::shade::MARKS);
            if good {
                a.echo = true;
                a.attack = false;
                busy = 14;
            }
        }
        let hp = p.hp;
        live(&mut w, a);
        if w.player.hp < hp {
            lost += (hp - w.player.hp) as u32;
            w.player.hp = 6;
        }
        if w.cleared {
            return ((w.ticks - start) as u32, lost, true);
        }
    }
    (12000, lost, false)
}
/// 진짜 체력의 적 셋. 가까운 적을 세 번 베고, 되면 그림자를 쓴다. 모두 쓰러뜨리기까지.
fn crowd(s: Option<Style>, seed: u32) -> (u32, u32) {
    let mut w = world(Scene::Mixed, s);
    let mut busy = seed % 13;
    let mut lost = 0;
    for _ in 0..seed * 2 {
        live(&mut w, Actions::default());
        w.player.hp = 6;
    }
    let start = w.ticks;
    for _ in 0..6000 {
        let p = &w.player;
        let Some(e) = w.enemies.iter().filter(|e| e.hp > 0).min_by(|a, b| {
            let d = |e: &crate::enemy::Enemy| (e.body.mid() - p.body.mid()).abs();
            d(a).total_cmp(&d(b))
        }) else {
            break;
        };
        busy = busy.saturating_sub(1);
        let dx = e.body.mid() - p.body.mid();
        let mut a = Actions::default();
        let high = e.body.bottom() < p.body.y + 8.;
        if dx.abs() > 66. {
            a.axis = dx.signum();
        } else if busy == 0 {
            a.attack = true;
            a.axis = dx.signum();
            a.jump = high && p.grounded;
            busy = 14;
        }
        a.jump_held = high;
        let good = s.is_some_and(|s| good(&w, s, e.body, 2));
        if good && ready(&w) && (busy == 0 || a.attack) {
            a.echo = true;
            a.attack = false;
            busy = 14;
        }
        let hp = p.hp;
        live(&mut w, a);
        if w.player.hp < hp {
            lost += (hp - w.player.hp) as u32;
            w.player.hp = 6;
        }
        if w.cleared {
            break;
        }
    }
    ((w.ticks - start) as u32, lost)
}

/// 종을 울리고 문 앞에 서서 `late`틱 뒤에 그림자를 쓴다. 문까지 갔다가 돌아와 종을 친 길이다.
fn belfry(s: Style, late: u32) -> bool {
    let mut w = world(Scene::EchoGate, Some(s));
    let mut since: Option<u32> = None;
    for i in 0..900 {
        let x = w.player.body.x;
        let mut a = Actions::default();
        if let Some(n) = since {
            a.echo = n == late;
            a.axis = if n > late { 1. } else { 0. };
            since = Some(n + 1);
        } else if i < 150 {
            a.axis = 1.;
        } else if x > BELL.right() + 30. || w.player.face > 0. {
            a.axis = -1.;
        } else if w.player.attack_age.is_none() {
            a.attack = true;
        }
        live(&mut w, a);
        if since.is_none() && w.route.chime > 0 {
            since = Some(0);
        }
        if w.route.gate {
            return true;
        }
        if since.is_some_and(|n| n > late + 200) || w.route.room != Room::F {
            return false;
        }
    }
    false
}
#[test]
#[ignore = "견주는 표를 찍는다"]
fn fights() {
    println!("# 문지기: 틱(가운데값), 없음의 몇 배, 맞은 횟수, 이김");
    let mut base = 0.;
    for s in CASES {
        let mut all: Vec<_> = (0..40).map(|n| boss(s, n)).collect();
        all.sort();
        let mid = all[20].0 as f32;
        if s.is_none() {
            base = mid;
        }
        let lost: u32 = all.iter().map(|a| a.1).sum();
        let won = all.iter().filter(|a| a.2).count();
        println!(
            "{} | {mid} | {:.2} | {:.1} | {won}/40",
            name(s),
            mid / base,
            lost as f32 / 40.
        );
    }
    println!("# 적 셋(진짜 체력): 틱(가운데값), 맞은 횟수");
    for s in CASES {
        let mut all: Vec<_> = (0..60).map(|n| crowd(s, n)).collect();
        all.sort();
        let lost: u32 = all.iter().map(|a| a.1).sum();
        println!("{} | {} | {:.1}", name(s), all[30].0, lost as f32 / 60.);
    }
    println!("# 종탑: 되는 늦기(틱)");
    for s in CASES.into_iter().flatten() {
        let ok: Vec<_> = (1..100).filter(|&n| belfry(s, n)).collect();
        println!("{} | {:?}..{:?}", name(Some(s)), ok.first(), ok.last());
    }
}
/// 끝없이 이어지는가. 3연격, 그림자, 공중 세 번을 되풀이하며 풀리지 않고 이어진 가장 긴 타수.
#[test]
#[ignore = "견주는 표를 찍는다"]
fn endless() {
    for s in CASES {
        let mut best = 0;
        for seed in 0..60 {
            let mut w = ring(s, 40.);
            let (mut run, mut busy, mut hp) = (0u32, 0, 200u8);
            for _ in 0..1500 {
                w.player.hp = 6;
                w.enemies[0].hp = 200;
                busy = u32::saturating_sub(busy, 1);
                let (p, e) = (&w.player, &w.enemies[0]);
                let dx = e.body.mid() - p.body.mid();
                let high = e.body.bottom() < p.body.y + 20.;
                let mut a = Actions::default();
                if dx.abs() > 66. && p.attack_age.is_none() {
                    a.axis = dx.signum();
                } else if busy == 0 {
                    a.attack = true;
                    a.axis = dx.signum();
                    a.jump = high && p.grounded;
                    busy = 13 + seed % 4;
                }
                a.jump_held = high;
                if let Some(s) = s {
                    let call = match s {
                        Style::Base => w.echo.next_strike(e.body).is_some(),
                        _ => w.echo.shade.marks() == 3 && e.flung(),
                    };
                    if call && ready(&w) {
                        a = Actions {
                            echo: true,
                            ..Default::default()
                        };
                        busy = 14 + seed % 7;
                    }
                }
                live(&mut w, a);
                if w.enemies[0].hp < 200 {
                    run += (200 - w.enemies[0].hp) as u32;
                    hp = w.enemies[0].hp;
                }
                if free(&w) {
                    run = 0;
                }
                best = best.max(run);
            }
            let _ = hp;
        }
        println!("{} | {best}", name(s));
    }
}

/// 세 번 베고 그림자를 쓴 뒤, 스틱 없이 갈고리만 눌러 그 적을 당겨 드는가.
#[test]
#[ignore = "견주는 표를 찍는다"]
fn hook_after() {
    for s in CASES {
        let (mut ok, mut all) = (0, 0);
        for walk in [0., 120., 260.] {
            for late in [12, 18, 24, 30] {
                for back in [16, 20, 24, 28, 32, 36, 40] {
                    let mut w = ring(s, walk);
                    let call = 28 + late;
                    all += 1;
                    for i in 0..call + back + 45 {
                        w.player.hp = 6;
                        live(
                            &mut w,
                            Actions {
                                attack: [0, 14, 28].contains(&i),
                                echo: s.is_some() && i == call,
                                hook: i == call + back,
                                ..Default::default()
                            },
                        );
                        if w.holding() {
                            ok += 1;
                            break;
                        }
                    }
                }
            }
        }
        println!("{} | {ok}/{all}", name(s));
    }
}

/// QA의 #55 의견 1. 적의 왼쪽에서 회피로 지나쳐 돌아선 뒤, 엄지를 떼고 베고 그림자를 쓴 다음 스틱 없이 벤다.
#[test]
#[ignore = "견주는 표를 찍는다"]
fn turned_around() {
    for s in CASES {
        for cuts in [1, 2, 3] {
            let (mut ok, mut flips) = (0, 0);
            for late in [12, 18, 24, 30] {
                for back in [26, 30, 34] {
                    let mut w = ring(s, 0.);
                    let mut own = 0;
                    let call = 40 + cuts * 14 + late;
                    for i in 0..call + back + 16 {
                        w.player.hp = 6;
                        let cut = i >= 40 && (i - 40) % 14 == 0 && (i - 40) / 14 < cuts;
                        if i < 40 {
                            // 돌아서는 동안 적은 가만히 있다고 친다.
                            w.enemies[0].body.x = 358.;
                            w.enemies[0].phase = Phase::Approach;
                            w.enemies[0].age = 0;
                        }
                        if i == call {
                            own = w.enemies[0].last_attack;
                        }
                        let x = w.player.body.x;
                        live(
                            &mut w,
                            Actions {
                                dodge: i == 0,
                                axis: if i < 14 {
                                    1.
                                } else if i > 22 && x > 404. && i < 40 {
                                    -1.
                                } else {
                                    0.
                                },
                                attack: cut || i == call + back,
                                echo: s.is_some() && i == call,
                                ..Default::default()
                            },
                        );
                        if i == call {
                            assert_eq!(w.player.face, -1.);
                        }
                    }
                    let hit = w.enemies[0].last_attack != own;
                    ok += hit as u32;
                    flips += (w.player.face != -1.) as u32;
                }
            }
            println!("{} | 벤 수 {cuts} | {ok}/12 | 뒤집힘 {flips}", name(s));
        }
    }
}
