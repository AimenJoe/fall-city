//! 그림자 방식 다섯을 같은 봇으로 견준다. `cargo test --release shade_bench -- --ignored --nocapture`
use crate::{
    combat::Motion,
    enemy::{Pattern, Phase},
    input::Actions,
    route::{Room, BELL, GATE},
    shade::Style,
    tuning::Tuning,
    world::World,
};
use macroquad::math::{vec2, Vec2};
const T: fn() -> Tuning = Tuning::default;
/// 없음까지 여섯.
fn cases() -> Vec<Option<Style>> {
    std::iter::once(None)
        .chain(Style::ALL.into_iter().map(Some))
        .collect()
}
fn name(s: Option<Style>) -> &'static str {
    match s {
        None => "그림자 없음",
        Some(Style::Rewind) => "되감기(지금)",
        Some(Style::Trail) => "제자리 재현",
        Some(Style::Twin) => "곁의 그림자",
        Some(Style::Post) => "세워 두기",
        Some(Style::Chase) => "쫓아 베기",
    }
}
fn world(scene: usize, s: Option<Style>) -> World {
    let mut w = World::new(scene);
    w.echo.shade.style = s.unwrap_or_default();
    w
}
fn ready(w: &World) -> bool {
    match w.echo.shade.style {
        Style::Rewind | Style::Trail => w.echo.ready(),
        _ => w.echo.shade.ready(),
    }
}
/// 멈춘 틱을 건너 규칙이 한 틱 갈 때까지.
fn live(w: &mut World, a: Actions) {
    let was = w.ticks;
    w.step(a, T());
    let rest = Actions {
        axis: a.axis,
        lean: a.lean,
        jump_held: a.jump_held,
        hook_held: a.hook_held,
        ..Default::default()
    };
    for _ in 0..30 {
        if w.ticks != was || w.player.hp == 0 || w.cleared {
            break;
        }
        w.step(rest, T());
    }
}
fn free(w: &World) -> bool {
    let e = &w.enemies[0];
    e.phase != Phase::Stagger && e.motion == Motion::Free
}
#[derive(Default, Debug, Clone, Copy)]
struct Spar {
    tries: u32,
    lands: u32,
    /// 첫 타부터 그림자의 마지막 타(없으면 그림자를 누른 뒤 60틱)까지.
    span: u32,
    loose: u32,
    /// 누른 뒤 내 다음 베기가 닿기까지.
    next: u32,
    hook: u32,
    runs: u32,
    damage: u32,
    slid: f32,
}
/// 순찰자 하나를 세 번 벤 다음 다시 베거나 갈고리로 당긴다. `when`번 벤 뒤 `late`틱에 그림자를 누른다.
fn spar(s: Option<Style>, start: f32, when: u32, late: u32, hook: bool, m: &mut Spar) {
    let mut w = world(1, s);
    let e = &mut w.enemies[0];
    (e.hp, e.max_hp) = (200, 200);
    e.body.x = start + 120.;
    w.player.body.x = start;
    // 되감기 계열은 1.5초가 차 있어야 한다. 가만히 기다린 것으로 친다.
    w.enemies[0].body.x = 940. - 36.;
    for _ in 0..95 {
        w.enemies[0].body.x = start + 330.;
        w.enemies[0].phase = Phase::Approach;
        live(&mut w, Actions::default());
        w.player.hp = 6;
    }
    w.enemies[0].body.x = start + 100.;
    let (mut presses, mut gap) = (0, 0u32);
    let mut called: Option<u32> = None;
    let mut first = None;
    let mut span_end = 0;
    let mut log = vec![];
    let mut next = None;
    let mut hooked = false;
    let hp0 = w.enemies[0].hp;
    let mut own = w.enemies[0].last_attack;
    let mut lands = 0;
    let mut last = 0;
    for i in 0..420u32 {
        w.player.hp = 6;
        let (p, e) = (&w.player, &w.enemies[0]);
        let dx = e.body.mid() - p.body.mid();
        // 검이 닿는 84보다 조금 안쪽.
        let near = dx.abs() < 70.;
        let mut a = Actions::default();
        gap = gap.saturating_sub(1);
        let holding = w.holding();
        if called.is_none() && presses == when {
            if i >= last + late {
                called = Some(i);
                gap = 14;
                if s.is_some() && ready(&w) {
                    let x = p.body.x;
                    a.echo = true;
                    live(&mut w, a);
                    m.slid += (w.player.body.x - x).abs();
                    log.push(free(&w));
                    continue;
                }
            }
        } else if presses < 3 {
            if !near && p.attack_age.is_none() {
                a.axis = dx.signum();
            } else if gap == 0 && near {
                a.attack = true;
                if p.face != dx.signum() {
                    a.axis = dx.signum();
                }
                presses += 1;
                gap = 14;
                last = i;
            }
        } else if i > called.unwrap().max(last) + 14 && next.is_none() && !hooked {
            // 엄지가 다시 돌아온 뒤.
            let to = vec2(dx, e.body.y - p.body.y);
            if hook {
                if holding {
                    hooked = true;
                } else if (i - called.unwrap().max(last)) % 30 == 15 {
                    a.hook = true;
                    a.lean = to.normalize_or(Vec2::X);
                }
            } else if !near {
                a.axis = dx.signum();
            } else if gap == 0 {
                let high = e.body.bottom() < p.body.y + 6.;
                a.attack = true;
                a.axis = dx.signum();
                a.jump = high && p.grounded;
                a.jump_held = high;
                a.aim = 0;
                gap = 14;
            }
        }
        live(&mut w, a);
        let e = &w.enemies[0];
        if e.last_attack != own {
            own = e.last_attack;
            first.get_or_insert(log.len());
            if let Some(c) = called.filter(|_| presses == 3 && i > last + 14) {
                next.get_or_insert(i - c.max(last));
            }
        }
        log.push(free(&w));
        if w.echo.shade.lands > lands {
            lands = w.echo.shade.lands;
            span_end = log.len();
        }
        if called.is_some_and(|c| i > c.max(last) + 150) {
            break;
        }
    }
    let Some(first) = first else {
        return;
    };
    if span_end == 0 {
        span_end = (called.unwrap_or(0) + 60).min(log.len() as u32) as usize;
    }
    let part = &log[first..span_end.max(first + 1)];
    m.runs += 1;
    m.tries += w.echo.shade.tries;
    m.lands += w.echo.shade.lands;
    m.span += part.len() as u32;
    m.loose += part.iter().filter(|f| **f).count() as u32;
    m.next += next.unwrap_or(150);
    m.hook += hooked as u32;
    m.damage += (hp0 - w.enemies[0].hp) as u32;
}
/// 문지기 혼자. world.rs의 시험 봇과 같은 읽기에, 준비되면 쉬는 틈에 그림자를 섞는다.
fn boss(s: Option<Style>, seed: u32) -> (u32, u32, bool) {
    let mut w = world(4, s);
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
        if s.is_some() && (busy == 0 || a.attack) && ready(&w) {
            let good = match s.unwrap() {
                Style::Rewind | Style::Trail => w.echo.next_strike(e.body).is_some(),
                Style::Twin => e.phase == Phase::Recover && d < 79.,
                // 자리를 바꾸는 것은 몸을 빼는 데 쓰지 않는다. 세우는 것만 잰다.
                Style::Post => !w.echo.shade.posted() && e.phase == Phase::Recover && d < 79.,
                Style::Chase => w.echo.shade.marks() == crate::shade::MARKS,
            };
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
/// 종을 울리고 문 쪽으로 달리다가 `late`틱 뒤에 그림자를 쓴다.
fn belfry(s: Style, late: u32) -> bool {
    let mut w = world(9, Some(s));
    let mut since: Option<u32> = None;
    for i in 0..900 {
        let x = w.player.body.x;
        let mut a = Actions::default();
        if let Some(n) = since {
            a.echo = n == late;
            a.axis = 1.;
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
fn shade_bench() {
    let starts: Vec<f32> = (0..24).map(|i| 120. + i as f32 * 17.).collect();
    println!("방식 | 맞음 | 자유 | 다음 타 | 피해 | 밀린 거리 | 갈고리");
    for s in cases() {
        for (when, lates) in [0, 1, 2, 3]
            .into_iter()
            .map(|n| (n, vec![12, 18, 24, 30]))
            .chain([12, 18, 24, 30].map(|n| (3, vec![n])))
        {
            if lates.len() == 1 && s != Some(Style::Chase) {
                continue;
            }
            let (mut cut, mut hook) = (Spar::default(), Spar::default());
            for &late in &lates {
                for &x in &starts {
                    spar(s, x, when, late, false, &mut cut);
                    spar(s, x, when, late, true, &mut hook);
                }
            }
            let n = cut.runs as f32;
            println!(
                "{} {when}번 뒤 {:?} | {}/{} = {:.0}% | {:.0}% of {:.0} | {:.0} | {:.1} | {:.0} | {:.0}% ({n})",
                name(s),
                lates,
                cut.lands,
                cut.tries,
                100. * cut.lands as f32 / cut.tries.max(1) as f32,
                100. * cut.loose as f32 / cut.span.max(1) as f32,
                cut.span as f32 / n,
                cut.next as f32 / n,
                cut.damage as f32 / n,
                cut.slid / n,
                100. * hook.hook as f32 / hook.runs.max(1) as f32,
            );
        }
    }
    println!("문지기: 방식 | 틱(가운데값) | 없음의 몇 배 | 맞은 횟수 | 이김");
    let mut base = 0.;
    for s in cases() {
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
    println!("종탑: 방식 | 되는 늦기(틱)");
    for s in Style::ALL {
        let ok: Vec<_> = (1..150).filter(|&n| belfry(s, n)).collect();
        println!(
            "{} | {:?}..{:?} {}개",
            name(Some(s)),
            ok.first(),
            ok.last(),
            ok.len()
        );
    }
    let _ = GATE;
}
/// 세 번 베고 `late`틱 뒤 그림자, 그 `back`틱 뒤에 스틱 없이 공격만 한 번. 적이 풀리기 전에 닿았는가.
fn catch(s: Option<Style>, late: u32, back: u32) -> bool {
    let mut w = world(1, s);
    let e = &mut w.enemies[0];
    (e.hp, e.max_hp) = (200, 200);
    e.body.x = 940. - 36.;
    w.player.body.x = 300.;
    for _ in 0..95 {
        w.enemies[0].body.x = 700.;
        live(&mut w, Actions::default());
    }
    w.enemies[0].body.x = 300. + 28. + 30.;
    for i in 0..29 + late + back + 14 {
        let attack = [0, 14, 28, 28 + late + back].contains(&i);
        let mine = w.enemies[0].last_attack;
        let was = free(&w);
        live(
            &mut w,
            Actions {
                attack,
                echo: s.is_some() && i == 28 + late,
                ..Default::default()
            },
        );
        if i > 28 + late + back && w.enemies[0].last_attack != mine {
            return !was;
        }
    }
    false
}
#[test]
#[ignore = "견주는 표를 찍는다"]
fn catch_window() {
    for s in cases() {
        for late in [12, 18, 24, 30] {
            let ok: String = (12..=70)
                .map(|b| if catch(s, late, b) { '#' } else { '.' })
                .collect();
            println!("{} {late:>2} | {ok}", name(s));
        }
    }
}
/// 진짜 체력의 적 셋. 가까운 적을 세 번 베고, 되면 그림자를 쓴다. 모두 쓰러뜨리기까지.
fn crowd(s: Option<Style>, seed: u32) -> (u32, u32) {
    let mut w = world(5, s);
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
        let good = match s {
            None => false,
            Some(Style::Rewind | Style::Trail) => w.echo.next_strike(e.body).is_some(),
            Some(Style::Twin) => dx.abs() < 80.,
            Some(Style::Post) => !w.echo.shade.posted() && dx.abs() < 80.,
            Some(Style::Chase) => w.echo.shade.marks() >= 2,
        };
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
#[test]
#[ignore = "견주는 표를 찍는다"]
fn crowd_time() {
    for s in cases() {
        let mut all: Vec<_> = (0..60).map(|n| crowd(s, n)).collect();
        all.sort();
        let lost: u32 = all.iter().map(|a| a.1).sum();
        println!("{} | {} | {:.1}", name(s), all[30].0, lost as f32 / 60.);
    }
}
