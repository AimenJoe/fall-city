//! 결정 0010의 통과 기준을 재는 시험. 재미는 사람이 본다.
use super::*;
/// 천장과 양쪽 벽과 바닥이 있는 빈 방.
fn hall(w: usize, h: usize, floor: &str) -> String {
    let mut rows = vec!["#".repeat(w)];
    for _ in 1..h - 2 {
        rows.push(format!("#{}#", ".".repeat(w - 2)));
    }
    rows.push(format!("#{floor:.<0$}#", w - 2));
    rows.push("#".repeat(w));
    rows.join("\n")
}
fn press(x: f32, y: f32) -> Input {
    Input {
        stick: vec2(x, y),
        hook: true,
        hook_held: true,
        ..Default::default()
    }
}
fn push(x: f32, y: f32) -> Input {
    Input {
        stick: vec2(x, y),
        ..Default::default()
    }
}
/// 갈고리를 톡 치고 걸릴 때까지 기다린다.
fn catch(s: &mut Stage, x: f32, y: f32) -> bool {
    s.step(press(x, y));
    for _ in 0..14 {
        if s.hanging() {
            return true;
        }
        s.step(push(x, y));
    }
    false
}
fn run(s: &mut Stage, n: usize, a: Input) {
    for _ in 0..n {
        s.step(a);
    }
}
/// 몸이 들어가는 빈자리 가운데 구간에서 갈 수 있는 곳.
fn places(s: &Stage) -> Vec<Vec2> {
    let mut out = vec![];
    for y in 1..s.map.h - 4 {
        for x in 1..s.map.w - 1 {
            let at = vec2(x as f32, y as f32) * TILE + vec2(5., 4.);
            if s.map.free(at, BODY) {
                out.push(at);
            }
        }
    }
    out
}
/// 기준 2. 어디서나 위쪽 다섯 방향으로 쏘면 걸린다.
#[test]
fn something_is_in_reach_almost_everywhere() {
    let mut s = Stage::new();
    s.foes.clear();
    let (mut hit, mut all) = (0, 0);
    for at in places(&s) {
        s.hero.at = at;
        for k in 0..5 {
            let a = -std::f32::consts::PI * (0.14 + 0.18 * k as f32);
            s.stick = Vec2::from_angle(a);
            all += 1;
            hit += (s.aim().mark != Mark::Empty) as u32;
        }
    }
    let rate = hit as f32 / all as f32;
    println!("걸리는 비율 {rate:.3}");
    assert!(rate > 0.9, "{rate}");
}
/// 정확히 겨눈 곳에 걸 데가 있으면 자동 조준이 다른 데로 바꾸지 않는다.
#[test]
fn a_clear_shot_lands_exactly_where_it_points() {
    let mut s = Stage::new();
    s.foes.clear();
    for at in places(&s).into_iter().step_by(7) {
        s.hero.at = at;
        for k in 0..12 {
            let dir = Vec2::from_angle(0.6 + k as f32 * 0.5);
            if dir.y.abs() < 0.4 {
                continue;
            }
            s.stick = dir;
            let from = s.hero.chest();
            if let Some((p, _)) = s.map.ray(from, dir, T.range) {
                if (p - from).length() >= 50. {
                    let aim = s.aim();
                    if aim.mark == Mark::Crack {
                        // 금 간 기둥만 조금 끌어당긴다.
                        assert!((aim.at - from).angle_between(dir).abs() < 0.2);
                    } else {
                        assert!((aim.at - p).length() < 1.);
                    }
                }
            }
        }
    }
}
/// 기준 2. 벽, 천장, 발판, 적에 모두 걸린다.
#[test]
fn the_hook_bites_walls_ceilings_planks_and_foes() {
    let mut s = Stage::with(&hall(30, 11, "....P"));
    assert!(catch(&mut s, 0., -1.));
    s = Stage::with(&hall(30, 11, "....P"));
    assert!(catch(&mut s, -0.8, -0.6));
    let mut rows: Vec<String> = hall(30, 11, "....P").lines().map(Into::into).collect();
    rows[5].replace_range(1..12, "===========");
    s = Stage::with(&rows.join("\n"));
    assert!(catch(&mut s, 0., -1.));
    let Rope::Stuck { at, .. } = s.rope else {
        panic!()
    };
    assert!((at.y - 6. * TILE).abs() < 1.);
    s = Stage::with(&hall(30, 11, "....P......G"));
    s.hero.at.y -= 200.;
    assert!(catch(&mut s, 0.9, 0.5));
    assert!(matches!(s.rope, Rope::Stuck { foe: Some(0), .. }));
    s = Stage::with(&hall(30, 11, "....P....c"));
    s.step(press(0., 0.));
    run(&mut s, 24, push(0., 0.));
    assert_eq!(s.hero.holding, Some(0));
}
/// 기준 3. 놓는 순간 속도가 그대로 남고, 0.5초 뒤에도 가로 속도가 남는다.
#[test]
fn letting_go_keeps_the_speed() {
    for jump in [false, true] {
        let mut s = Stage::with(&hall(90, 12, "........P"));
        assert!(catch(&mut s, 1., 0.));
        let hold = Input {
            hook_held: true,
            ..push(1., 0.)
        };
        s.step(Input { hook: true, ..hold });
        run(&mut s, 24, hold);
        assert!(s.hanging());
        let v = s.hero.v;
        assert!(v.x > T.run, "{v}");
        s.step(if jump {
            Input { jump: true, ..hold }
        } else {
            push(1., 0.)
        });
        assert!(!s.hanging());
        assert!((s.hero.v.x - v.x).abs() < 0.5, "{v} {}", s.hero.v);
        run(&mut s, 30, push(0., 0.));
        assert!(s.hero.v.x > v.x * 0.85, "{v} {}", s.hero.v);
    }
}
/// 톡 치면 매달린 채 남고, 걸린 채 다시 누르면 곧바로 새 자리에 건다.
#[test]
fn a_tap_keeps_hanging_and_another_tap_rehooks() {
    let mut s = Stage::with(&hall(90, 12, "........P"));
    assert!(catch(&mut s, 1., 0.));
    run(&mut s, 60, push(0., 0.));
    assert!(s.hanging());
    let Rope::Stuck { at, .. } = s.rope else {
        panic!()
    };
    assert!(catch(&mut s, 0.7, -0.7));
    run(&mut s, 8, push(1., 0.));
    let Rope::Stuck { at: next, .. } = s.rope else {
        panic!()
    };
    assert!(next.x > at.x + 60.);
}
/// 기준 1. 스틱과 갈고리만으로 땅에 닿지 않고 다섯 번 넘게 잇는다.
#[test]
fn five_hooks_in_a_row_without_touching_the_ground() {
    let mut s = Stage::with(&hall(140, 12, "...P"));
    assert!(catch(&mut s, 1., 0.));
    let mut last = 0;
    for i in 0..400 {
        let again = i - last > 34 && s.hero.v.y > -4.;
        if again {
            last = i;
            s.step(press(1., 0.));
        } else {
            s.step(push(1., 0.));
        }
        if s.hero.ground || s.hooks >= 7 {
            break;
        }
    }
    println!("이은 수 {}  간 거리 {:.0}", s.hooks, s.hero.at.x);
    assert!(s.hooks >= 6);
}
/// 매달린 채로도 벤다.
#[test]
fn the_blade_works_while_hanging() {
    let mut s = Stage::with(&hall(30, 11, "....P"));
    assert!(catch(&mut s, 0., -1.));
    s.step(Input {
        attack: true,
        ..Default::default()
    });
    let mut cut = false;
    for _ in 0..12 {
        s.step(Input::default());
        cut |= s.strike().is_some() && s.hanging();
    }
    assert!(cut);
}
struct Dice(u32);
impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 16_777_216.
    }
    fn pick(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}
/// 기준 4. 뜻 없이 눌러도 갇히지 않고 넓게, 걷기보다 빠르게 다닌다.
#[test]
fn careless_play_roams_wide_and_never_sticks() {
    let mut spread = vec![];
    for seed in 0..12 {
        let mut d = Dice(seed * 7919 + 13);
        let mut s = Stage::new();
        let (mut stick, mut seen) = (Vec2::X, std::collections::HashSet::new());
        let (mut path, mut still, mut worst) = (0., 0, 0);
        for i in 0..3600 {
            if i % 40 == 0 {
                // 몇 초씩 한쪽으로 가다 바꾼다. 위를 조금 더 겨눈다.
                if d.unit() < 0.3 {
                    stick.x = if d.unit() < 0.5 { 1. } else { -1. };
                }
                stick.y = if d.unit() < 0.4 { d.pick(-1., 0.4) } else { 0. };
            }
            let a = Input {
                stick,
                hook: d.unit() < 0.028,
                hook_held: false,
                jump: d.unit() < 0.014,
                jump_held: true,
                attack: d.unit() < 0.02,
            };
            s.step(a);
            let step = (s.hero.at - s.hero.was).length();
            path += step;
            still = if step < 0.5 { still + 1 } else { 0 };
            worst = worst.max(still);
            seen.insert(((s.hero.at.x / 200.) as i32, (s.hero.at.y / 200.) as i32));
            assert!(s.map.free(s.hero.at, BODY), "벽 속 {seed} {i}");
        }
        spread.push((seen.len(), path / 3600., worst, s.rung()));
    }
    println!("칸, 평균 속도, 가장 오래 멈춘 틱, 종 {spread:?}");
    let n = spread.len() as f32;
    let open = places(&Stage::new())
        .iter()
        .map(|p| ((p.x / 200.) as i32, (p.y / 200.) as i32))
        .collect::<std::collections::HashSet<_>>()
        .len();
    let area = spread.iter().map(|s| s.0 as f32).sum::<f32>() / n;
    let speed = spread.iter().map(|s| s.1).sum::<f32>() / n;
    println!(
        "평균 {area:.1}칸(모두 {open}) 속도 {speed:.2}(걷기 {})",
        T.run
    );
    assert!(speed > T.run);
    assert!(area > open as f32 * 0.5);
}
/// 기준 5에서 쓰는 싸움터. 집게 둘과 문지기 하나.
fn arena() -> Stage {
    Stage::with(&hall(34, 11, "....P......c...c......G"))
}
/// 스틱으로 다가가 검만 두드린다.
fn masher(s: &Stage, i: usize) -> Input {
    let me = s.hero.at.x;
    let foe = s
        .foes
        .iter()
        .filter(|f| f.alive())
        .min_by(|a, b| (a.at.x - me).abs().total_cmp(&(b.at.x - me).abs()));
    let Some(f) = foe else {
        return Input::default();
    };
    let d = f.mid().x - me - 15.;
    Input {
        attack: i.is_multiple_of(7),
        ..push(
            if d.abs() > 50. {
                d.signum()
            } else {
                d.signum() * 0.21
            },
            0.,
        )
    }
}
/// 집게를 걸어 던지고, 던질 것이 없으면 문지기를 타고 넘어 등을 벤다.
fn thrower(s: &Stage, i: usize) -> Input {
    let me = s.hero.at + BODY * 0.5;
    let near = |k: Kind| {
        s.foes
            .iter()
            .filter(|f| f.alive() && f.kind == k)
            .map(|f| f.mid().x - me.x)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
    };
    let mark = s.aim().mark;
    let tap = i.is_multiple_of(8);
    if s.hero.holding.is_some() {
        let d = near(Kind::Guard).or(near(Kind::Crab)).unwrap_or(1.);
        let aimed = matches!(mark, Mark::Crab(_) | Mark::Guard(_));
        return Input {
            hook: aimed && tap,
            ..push(d.signum(), 0.)
        };
    }
    let guard = s.foes.iter().find(|f| f.alive() && f.kind == Kind::Guard);
    if guard.is_some_and(|g| g.mood == Mood::Stunned) || guard.is_none() && s.hanging() {
        return Input {
            jump: s.hanging(),
            ..masher(s, i)
        };
    }
    if let Some(d) = near(Kind::Crab) {
        return Input {
            hook: matches!(mark, Mark::Crab(_)) && tap,
            jump: s.hanging(),
            ..push(d.signum(), 0.)
        };
    }
    let Some(g) = guard else {
        return Input::default();
    };
    let d = g.mid().x - me.x;
    if d * g.face > 0. {
        return Input {
            jump: s.hanging(),
            ..masher(s, i)
        };
    }
    Input {
        hook: d.abs() < 260. && s.rope == Rope::Idle && tap,
        jump: s.hanging() && d.abs() < 60.,
        ..push(d.signum(), 0.)
    }
}
fn fight(play: fn(&Stage, usize) -> Input) -> (usize, u32, u8, bool) {
    let mut s = arena();
    let (mut lost, mut last) = (0, HP);
    for i in 0..60 * 40 {
        s.step(play(&s, i));
        if s.hero.hp < last {
            lost += last - s.hero.hp;
        }
        last = s.hero.hp;
        if s.foes.iter().all(|f| !f.alive()) {
            return (i, s.throws, lost, true);
        }
        if s.hero.hp == 0 {
            return (i, s.throws, lost, false);
        }
    }
    (2400, s.throws, lost, false)
}
/// 기준 5. 연타는 지고 갈고리는 금방 이긴다.
#[test]
fn mashing_loses_and_the_hook_wins_fast() {
    let mash = fight(masher);
    let hook = fight(thrower);
    println!("(틱, 던진 수, 잃은 체력, 이김) 연타 {mash:?}  갈고리 {hook:?}");
    assert!(!mash.3);
    assert!(hook.3 && hook.0 < 60 * 14 && hook.2 <= 2);
}
/// 금 간 기둥을 걸고 있으면 뜯어지고, 덩어리가 떨어져 문지기를 덮친다.
#[test]
fn a_hooked_pillar_drops_the_slab_on_the_guard() {
    let mut rows: Vec<String> = hall(30, 11, ".....P...........G")
        .lines()
        .map(Into::into)
        .collect();
    for y in 1..3 {
        rows[y].replace_range(15..16, "x");
        rows[y].replace_range(21..22, "x");
    }
    rows[3].replace_range(15..22, "SSSSSSS");
    let mut s = Stage::with(&rows.join("\n"));
    for (x, side) in [(340., 0.86), (1105., -0.86)] {
        s.hero.at = vec2(x, 180.);
        s.hero.v = Vec2::ZERO;
        s.stick = vec2(side, -0.5);
        assert_eq!(s.aim().mark, Mark::Crack);
        assert!(!s.slabs[0].falling);
        assert!(catch(&mut s, side, -0.5));
        run(&mut s, 40, push(0., 0.));
        assert!(!s.hanging());
    }
    run(&mut s, 120, push(0., 0.));
    assert!(s.slabs[0].landed);
    assert!(!s.foes[0].alive());
    // 떨어진 것은 파낼 수 있는 돌무더기가 된다.
    assert_eq!(s.map.get(Cell(18, 9)), Tile::Brick);
}
/// 기준 6. 종은 저마다 다른 길로도 울린다.
#[test]
fn every_bell_rings_in_more_than_one_way() {
    let bell = |s: &Stage, x: f32| {
        s.bells
            .iter()
            .position(|b| (b.at.x / TILE - x).abs() < 1.)
            .unwrap()
    };
    // 묻힌 종: 위의 덩어리를 떨어뜨리거나, 옆에서 파고 들어간다.
    let mut s = Stage::new();
    let i = bell(&s, 28.5);
    s.collapse(Cell(23, 6));
    s.collapse(Cell(32, 6));
    run(&mut s, 240, Input::default());
    assert!(s.bells[i].rung, "{:?}", s.slabs);
    let mut s = Stage::new();
    s.foes.clear();
    s.hero.at = vec2(27., 11.) * TILE + vec2(5., -24.);
    for k in 0..240 {
        s.step(Input {
            attack: k % 18 == 0,
            ..push(0., 1.)
        });
    }
    assert!(s.bells[i].rung);
    // 문지기 방의 종: 바닥으로 달려가거나, 위의 벽돌을 파고 내려온다.
    let mut s = Stage::new();
    let i = bell(&s, 53.5);
    s.foes.clear();
    s.hero.at = vec2(51., 20.) * TILE + vec2(5., -24.);
    for k in 0..200 {
        s.step(Input {
            attack: k % 18 == 0,
            ..push(if k > 120 { 1. } else { 0. }, if k > 120 { 0. } else { 1. })
        });
    }
    assert!(s.bells[i].rung, "{:?}", s.hero.at / TILE);
    let mut s = Stage::new();
    s.foes.clear();
    s.hero.at = vec2(33., 31.) * TILE + vec2(5., -62.);
    for k in 0..300 {
        s.step(Input {
            attack: k % 18 == 0,
            ..push(1., 0.)
        });
    }
    assert!(s.bells[i].rung);
}
#[test]
fn the_wind_lifts_you_back_out_of_the_pit() {
    let mut s = Stage::new();
    s.hero.at = vec2(27., 26.) * TILE;
    let mut top = f32::MAX;
    let mut low = false;
    for _ in 0..240 {
        s.step(Input::default());
        low |= s.hero.at.y > 27. * TILE;
        if low {
            top = top.min(s.hero.at.y);
        }
    }
    assert!(low && s.hero.hp == HP);
    assert!(top < 25. * TILE, "{}", top / TILE);
}
#[test]
fn falling_down_costs_only_a_moment() {
    let mut s = Stage::new();
    s.fallen();
    run(&mut s, 60, Input::default());
    assert_eq!((s.hero.hp, s.hero.down), (HP, 0));
}
/// 종까지 남은 칸 수. 벽돌은 파며 갈 수 있어서 조금 멀게만 친다.
fn field(s: &Stage, to: Vec2) -> Vec<f32> {
    let m = &s.map;
    let mut far = vec![f32::INFINITY; (m.w * m.h) as usize];
    let mut next = std::collections::VecDeque::from([(Cell::at(to), 0.)]);
    while let Some((c, d)) = next.pop_front() {
        if c.0 < 0 || c.1 < 0 || c.0 >= m.w || c.1 >= m.h {
            continue;
        }
        let d = match m.get(c) {
            Tile::Air | Tile::Plank => d,
            Tile::Brick => d + 4.,
            _ => continue,
        };
        let old = &mut far[(c.1 * m.w + c.0) as usize];
        if d < *old {
            *old = d;
            for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                next.push_back((Cell(c.0 + x, c.1 + y), d + 1.));
            }
        }
    }
    far
}
/// 사람 손 빠르기로 0.4초에 한 번만 마음을 정하며 종으로 가 본다. 걸린 틱과 한 일을 돌려준다.
fn travel(s: &mut Stage, bell: usize, limit: u32) -> Option<(u32, Vec<(Input, usize)>)> {
    let mut log = vec![];
    let start = s.ticks;
    let slab = |s: &Stage| {
        let brick = |&c: &Cell| s.map.get(c) == Tile::Brick;
        (0..s.map.w * s.map.h)
            .filter(|i| brick(&Cell(i % s.map.w, i / s.map.w)))
            .count()
    };
    let mut far = field(s, s.bells[bell].at);
    let mut seen = slab(s);
    // 같은 자리에서 맴돌면 다른 길을 고른다.
    let mut been = vec![0f32; far.len()];
    while (s.ticks - start) < limit as _ {
        let mut best = (f32::INFINITY, Input::default());
        for turn in 0..9 {
            let stick = if turn == 8 {
                Vec2::ZERO
            } else {
                Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4)
            };
            for act in 0..4 {
                let input = Input {
                    stick,
                    hook: act == 1,
                    jump: act == 2,
                    jump_held: act == 2,
                    attack: act == 3,
                    ..Default::default()
                };
                let mut t = s.clone();
                run_once(&mut t, input, 44);
                let c = Cell::at(t.hero.chest());
                let k = (c.1 * t.map.w + c.0).max(0) as usize;
                let d = far.get(k).map_or(200., |d| d.min(200.) + been[k]);
                let dug = seen.saturating_sub(slab(&t)) as f32;
                let lost = s.hero.hp.saturating_sub(t.hero.hp) as f32;
                let mut score = d + lost * 5. + act as f32 * 0.1 - dug * 0.8;
                if t.bells[bell].rung {
                    score = -100.;
                }
                if score < best.0 {
                    best = (score, input);
                }
            }
        }
        run_once(s, best.1, 24);
        let c = Cell::at(s.hero.chest());
        if let Some(n) = been.get_mut((c.1 * s.map.w + c.0).max(0) as usize) {
            *n += 1.5;
        }
        log.push((best.1, 24));
        if s.bells[bell].rung {
            return Some(((s.ticks - start) as u32, log));
        }
        if slab(s) != seen {
            seen = slab(s);
            far = field(s, s.bells[bell].at);
        }
    }
    println!("못 감: {:?} 체력 {}", s.hero.at / TILE, s.hero.hp);
    None
}
/// 버튼은 한 번만 누르고 스틱은 그대로 둔다.
fn run_once(s: &mut Stage, input: Input, n: usize) {
    s.step(input);
    let hold = Input {
        hook: false,
        jump: false,
        attack: false,
        ..input
    };
    run(s, n - 1, hold);
}
/// 기준 1과 6. 처음 자리에서 어느 차례로든 종 셋을 1분 남짓에 울릴 수 있다.
#[test]
fn the_three_bells_can_be_rung_in_any_order() {
    for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let mut s = Stage::new();
        let mut times = vec![];
        for i in order {
            let at = (s.bells[i].at / TILE).round();
            let (t, _) = travel(&mut s, i, 60 * 40).unwrap_or_else(|| panic!("{order:?} {at}"));
            times.push((at, t / 60));
        }
        println!("{times:?} 체력 {} 갈고리 {}", s.hero.hp, s.hooks);
        assert!(s.done.is_some());
    }
}
#[test]
#[ignore = "눈으로 보는 싸움"]
fn watch() {
    let mut s = arena();
    for i in 0..900 {
        s.step(thrower(&s, i));
        for e in s.events.drain(..) {
            if !matches!(
                e,
                Event::Shoot | Event::Slash | Event::Land(..) | Event::Jump(_)
            ) {
                println!("{i} {e:?}");
            }
        }
        if i % 30 == 0 {
            println!(
                "{i} hero {:.0} {:.0} v {:.1} {:?} | {}",
                s.hero.at.x,
                s.hero.at.y,
                s.hero.v,
                std::mem::discriminant(&s.rope),
                s.foes
                    .iter()
                    .map(|f| format!(
                        "{:?} {:?} {:.0} f{} hp{}",
                        f.kind, f.mood, f.at.x, f.face, f.hp
                    ))
                    .collect::<Vec<_>>()
                    .join(" , ")
            );
        }
    }
}
