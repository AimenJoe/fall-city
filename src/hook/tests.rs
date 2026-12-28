//! 결정 0010의 통과 기준을 재는 시험. 재미는 사람이 본다.
use super::{pilot::Pilot, *};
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
        s.hero.ground = false;
        for k in 0..12 {
            let dir = Vec2::from_angle(0.6 + k as f32 * 0.5);
            s.stick = dir;
            let from = s.hero.chest();
            if let Some((p, _)) = s.map.ray(from, dir, T.range) {
                // 몸에 닿은 벽을 겨누면 위로 돌린다. 그것은 아래 시험이 본다.
                let hug = (p.x - from.x).abs() < T.hug;
                if (p - from).length() >= if hug { T.climb } else { 50. } {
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
/// 공중에서는 옆도 비스듬한 아래도, 떨리는 엄지로 겨눈 쪽에 걸린다.
#[test]
fn a_shaky_thumb_still_hits_what_it_means_in_the_air() {
    let mut d = Dice(5);
    let mut s = Stage::new();
    s.foes.clear();
    let (mut hit, mut all) = (0, 0);
    for at in places(&s) {
        s.hero.at = at;
        s.hero.ground = false;
        for k in -7..=7 {
            for side in [-1., 1.] {
                let to = |deg: f32| {
                    let v = Vec2::from_angle(deg.to_radians());
                    vec2(v.x * side, v.y)
                };
                let want = k as f32 * 5.;
                // 겨눈 쪽에 걸릴 데가 있을 때만 센다. 하늘에는 걸 데가 없다.
                let there = s.map.ray(s.hero.chest(), to(want), T.range);
                if there.is_none_or(|(p, _)| (p - s.hero.chest()).length() < T.climb) {
                    continue;
                }
                s.stick = to(want + (d.pick(-1., 1.) + d.pick(-1., 1.)) * 5.);
                let got = s.aim().at - s.hero.chest();
                hit += (got.angle_between(to(want)).abs() < 0.21) as i32;
                all += 1;
            }
        }
    }
    let rate = hit as f32 / all as f32;
    println!("옆으로 겨눈 뜻대로 {rate:.3}");
    assert!(rate > 0.95, "{rate}");
}
/// 한쪽으로만 밀고 0.7초마다 누르는 서툰 손. 첫 벽을 넘은 때와 1분 안에 울린 종.
fn stubborn(seed: u32, deg: f32, shake: f32) -> (Option<usize>, usize) {
    let mut d = Dice(seed * 7919 + 13);
    let mut s = Stage::new();
    let (mut face, mut tilt, mut last, mut over) = (1., 0f32, s.hero.at, None);
    for i in 0..3600 {
        if i % 42 == 0 {
            tilt = deg + (0..6).map(|_| d.pick(-1., 1.)).sum::<f32>() * shake;
        }
        if i % 120 == 119 {
            if (s.hero.at - last).length() < 60. || d.unit() < 0.1 {
                face = -face;
            }
            last = s.hero.at;
        }
        let v = Vec2::from_angle(-tilt.to_radians());
        s.step(Input {
            hook: i % 42 == 20,
            ..push(v.x * face, v.y)
        });
        if s.hero.at.x > 12. * TILE {
            over.get_or_insert(i);
        }
    }
    (over, s.rung())
}
/// 옆으로만 밀거나 비스듬히 위로만 미는 손도 첫 벽을 곧 넘고, 천장이나 구석에 갇히지 않아 1분 안에 종 하나는 울린다.
#[test]
fn pushing_one_way_only_still_travels() {
    // 옆은 조금 처진 채 평균 아홉 도쯤 흔들린다. 판이 많아 각도마다 나눠 함께 돌린다.
    std::thread::scope(|scope| {
        for (deg, shake) in [(-3., 6.4), (20., 3.), (30., 3.), (45., 3.), (60., 3.)] {
            scope.spawn(move || {
                let runs: Vec<_> = (0..300).map(|seed| stubborn(seed, deg, shake)).collect();
                let late = runs.iter().filter(|r| r.0.is_none_or(|t| t > 600)).count();
                let quiet = runs.iter().filter(|r| r.1 == 0).count();
                println!("{deg}도: 첫 벽 10초 넘긴 판 {late}, 종 못 울린 판 {quiet} / 300");
                assert!(late <= 3 && quiet <= 30, "{deg}도 {late} {quiet}");
            });
        }
    });
}
/// 방향을 한 번도 바꾸지 않고 위 구석으로만 밀어도, 그 구석에 매달려 멈추지 않는다.
#[test]
fn a_corner_never_holds_a_stubborn_hand() {
    for (deg, face) in [
        (30f32, 1.),
        (45., 1.),
        (60., 1.),
        (30., -1.),
        (45., -1.),
        (60., -1.),
    ] {
        let mut stuck = 0;
        for seed in 0..50 {
            let mut d = Dice(seed * 7919 + 13);
            let mut s = Stage::new();
            let mut tilt = 0f32;
            let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
            for i in 0..3600 {
                if i % 24 == 0 {
                    tilt = deg + d.pick(-5., 5.);
                }
                let v = Vec2::from_angle(-tilt.to_radians());
                s.step(Input {
                    hook: i % 24 == 12,
                    ..push(v.x * face, v.y)
                });
                if i > 1800 {
                    low = low.min(s.hero.at);
                    high = high.max(s.hero.at);
                }
            }
            stuck += ((high - low).length() < 120.) as i32;
        }
        println!("{deg}도 {face}: 뒤 30초를 한자리에서 보낸 판 {stuck} / 50");
        assert!(stuck <= 10, "{deg}도 {face} {stuck}");
    }
}
/// 하늘로 솟구친 동안에도 아래로 겨누면 걸린다. 위나 옆의 하늘에는 걸리지 않는다.
#[test]
fn from_the_sky_only_a_downward_shot_bites() {
    let mut s = Stage::new();
    s.foes.clear();
    let (mut n, mut hit) = (0, 0);
    for x in 1..s.map.w - 1 {
        for y in [-60., -140., -220.] {
            s.hero.at = vec2(x as f32 * TILE + 5., y);
            for side in [-1., 1.] {
                for deg in [30f32, 60., 90.] {
                    let v = Vec2::from_angle(deg.to_radians());
                    s.stick = vec2(v.x * side, v.y);
                    let aim = s.aim();
                    n += 1;
                    hit += (aim.mark != Mark::Empty) as i32;
                    let inside = aim.at.x >= 0. && aim.at.x <= s.map.size().x;
                    assert!(aim.mark == Mark::Empty || aim.at.y >= 0. && inside);
                }
                s.stick = vec2(0.7 * side, -0.7);
                let aim = s.aim();
                assert!(aim.mark == Mark::Empty || aim.at.y >= 0.);
            }
        }
    }
    let rate = hit as f32 / n as f32;
    println!("하늘에서 아래로 걸리는 비율 {rate:.3}");
    assert!(rate > 0.85, "{rate}");
}
/// 땅에서 벽에 막힌 채로도, 옆부터 가파른 위까지 어느 쪽으로 밀고 눌러도 첫 벽을 넘는다.
#[test]
fn a_wall_in_the_face_never_stops_the_hook() {
    for deg in (-20..=72).step_by(4) {
        let mut stuck = 0;
        for seed in 0..12 {
            let mut d = Dice(seed * 7919 + 13);
            let mut s = Stage::new();
            let phase = (d.unit() * 42.) as usize;
            let mut tilt = 0.;
            let over = (0..600).any(|i| {
                if i % 42 == 0 {
                    tilt = deg as f32 + d.pick(-3., 3.);
                }
                let v = Vec2::from_angle(-f32::to_radians(tilt));
                s.step(Input {
                    hook: i % 42 == phase,
                    ..push(v.x, v.y)
                });
                s.hero.at.x > 12. * TILE
            });
            stuck += !over as i32;
        }
        assert_eq!(stuck, 0, "{deg}도");
    }
}
/// 벽에 붙어 그 벽을 겨눠도 헛손질하지 않고, 제자리가 아니라 한참 위에 건다.
#[test]
fn hugging_a_wall_hooks_higher_up() {
    let mut s = Stage::with(&hall(30, 14, "P"));
    for y in [120., 240., 360.] {
        s.hero.at = vec2(TILE + 1., y);
        s.hero.ground = false;
        // 아래로 비스듬히 밀면 발밑 바닥에 걸려도 된다.
        for deg in (-40..=80).step_by(10) {
            let v = Vec2::from_angle(f32::to_radians(deg as f32));
            s.stick = vec2(-v.x, -v.y);
            let aim = s.aim();
            assert_eq!(aim.mark, Mark::Wall, "{y} {deg}도");
            assert!(deg < 0 || s.hero.chest().y - aim.at.y > 50., "{y} {deg}도");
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
        // 공중에서 다시 앞 위로 건다.
        s.step(Input {
            stick: vec2(0.72, -0.69),
            hook: true,
            ..hold
        });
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
    // 한 판의 넓이는 여덟 칸쯤 흔들린다. 판이 적으면 고친 것이 없어도 결과가 바뀐다.
    for seed in 0..40 {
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
    for row in &mut rows[1..3] {
        row.replace_range(15..16, "x");
        row.replace_range(21..22, "x");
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
/// 종 하나를 울릴 때까지 간다. 걸린 틱을 돌려준다.
fn travel(s: &mut Stage, bell: usize, limit: u32) -> Option<u32> {
    let mut pilot = Pilot::new(s, bell);
    for t in 0..limit {
        if s.bells[bell].rung {
            return Some(t);
        }
        let input = pilot.next(s);
        s.step(input);
    }
    println!("못 감: {:?} 체력 {}", s.hero.at / TILE, s.hero.hp);
    None
}
/// 기준 1과 6. 처음 자리에서 어느 차례로든 종 셋을 1분 남짓에 울릴 수 있다.
#[test]
fn the_three_bells_can_be_rung_in_any_order() {
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut s = Stage::new();
        let mut times = vec![];
        for i in order {
            let at = (s.bells[i].at / TILE).round();
            let t = travel(&mut s, i, 60 * 40).unwrap_or_else(|| panic!("{order:?} {at}"));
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

#[test]
fn held_crab_escapes_unless_thrown_on_the_last_tick() {
    let mut s = Stage::with(&hall(30, 11, "....P....c"));
    s.step(press(0., 0.));
    assert!(matches!(s.rope, Rope::Fly { .. }));
    for _ in 0..30 {
        if s.hero.holding.is_some() {
            break;
        }
        s.step(Input::default());
    }
    assert_eq!(s.hero.holding, Some(0));
    assert_eq!(s.foes[0].age, 1);
    s.freeze = 4;
    run(&mut s, 4, Input::default());
    assert_eq!(s.foes[0].age, 1);
    run(&mut s, (BREAK_FREE - 1) as usize, Input::default());
    assert_eq!(s.hero.holding, Some(0));
    for a in [
        press(1., 0.),
        Input {
            attack: true,
            ..Input::default()
        },
    ] {
        let mut last = s.clone();
        last.step(a);
        assert_eq!(last.throws, 1);
        assert_eq!(last.hero.holding, None);
    }
    s.step(Input::default());
    assert_eq!(s.hero.holding, None);
    assert_eq!(s.throws, 0);
    assert!(s.foes[0].alive() && s.foes[0].v.x < 0.);
    assert!(s.map.free(s.foes[0].at, s.foes[0].size()));
}
#[test]
fn small_aim_jitter_is_filtered_but_reversal_is_immediate() {
    let mut s = Stage::new();
    s.step(push(1., 0.));
    s.step(push(1., 0.1));
    assert!(s.stick.y > 0. && s.stick.y < 0.06);
    s.step(push(-1., 0.));
    assert_eq!(s.stick, -Vec2::X);
    s.step(Input::default());
    assert_eq!(s.stick, Vec2::ZERO);
}

#[test]
fn cut_contact_holds_then_accepts_a_buffered_jump() {
    let mut s = Stage::with(&hall(30, 11, "....P.c"));
    run(&mut s, 3, Input::default());
    s.step(Input {
        attack: true,
        ..Input::default()
    });
    run(&mut s, T.windup as usize, Input::default());
    assert_eq!(s.freeze, 5);
    assert_eq!(s.foes[0].hp, 2);
    let contact = (s.hero.at, s.foes[0].at, s.ticks, s.hero.swing);
    for k in 0..5 {
        s.step(Input {
            jump: k == 0,
            ..Input::default()
        });
        assert_eq!((s.hero.at, s.foes[0].at, s.ticks, s.hero.swing), contact);
    }
    assert_eq!(s.foes[0].was, s.foes[0].at);
    s.step(Input::default());
    assert!(s.hero.v.y < 0.);
    assert_eq!(s.foes[0].hp, 2);
}
#[test]
fn rush_contact_is_heavier_and_whiffs_do_not_freeze() {
    let mut s = Stage::with(&hall(30, 11, "....P.c"));
    s.hero.swing = Some(T.windup - 1);
    s.hero.swing_dir = Vec2::X;
    s.hero.swing_id = 1;
    s.hero.v.x = T.rush + 1.;
    s.blade(Vec2::X);
    assert_eq!((s.freeze, s.foes[0].hp), (8, 1));
    let mut empty = Stage::with(&hall(30, 11, "....P"));
    run(&mut empty, 10, push(1., 0.));
    empty.step(Input {
        attack: true,
        ..push(1., 0.)
    });
    run(&mut empty, 3, push(1., 0.));
    assert_eq!(empty.freeze, 0);
    assert!(empty.hero.v.x > 0. && empty.hero.v.x < T.run);
    run(&mut empty, 5, push(1., 0.));
    assert_eq!(empty.hero.v.x, T.run);
}

#[test]
fn combo_edges_during_contact_finish_three_distinct_cuts() {
    let mut s = Stage::with(&hall(30, 11, "....P.c"));
    run(&mut s, 3, Input::default());
    s.foes[0].mood = Mood::Tell;
    let mut stops = vec![];
    let mut tap = true;
    for _ in 0..90 {
        let before = s.freeze;
        s.step(Input {
            attack: tap,
            ..Input::default()
        });
        tap = false;
        if before == 0 && s.freeze > 0 {
            stops.push((s.hero.chain, s.freeze, s.foes[0].hp));
            tap = stops.len() < 3;
        }
    }
    assert_eq!(stops, [(1, 5, 2), (2, 6, 1), (3, 10, 0)]);
    assert_eq!(s.hero.swing_id, 3);
    assert!(s.hero.swing.is_none());
}
#[test]
fn combo_times_out_or_breaks_on_vertical_attack_and_hurt() {
    let tap = Input {
        attack: true,
        ..Default::default()
    };
    for (delay, expected) in [(18, 2), (25, 1)] {
        let mut s = Stage::with(&hall(30, 11, "....P"));
        s.step(tap);
        run(&mut s, delay, Input::default());
        assert_eq!(s.hero.swing_id, 1);
        s.step(tap);
        assert_eq!(s.hero.chain, expected);
        run(&mut s, 17, Input::default());
        s.step(Input {
            stick: -Vec2::Y,
            ..tap
        });
        assert_eq!((s.hero.chain, s.hero.swing_dir), (0, -Vec2::Y));
    }
    let mut s = Stage::with(&hall(30, 11, "....P"));
    s.step(tap);
    s.step(tap);
    s.hurt(Vec2::ZERO);
    run(&mut s, 24, Input::default());
    assert_eq!((s.hero.chain, s.hero.swing_id), (0, 1));
}

#[test]
fn cancel_cut_on_jump_or_hook_after_hitstop_consumes_queued_link() {
    let mut s = Stage::with(&hall(30, 11, "....P.c"));
    s.step(Input {
        attack: true,
        ..Default::default()
    });
    run(&mut s, 3, Input::default());
    assert_eq!(s.freeze, 5);
    s.step(Input {
        attack: true,
        ..Default::default()
    });
    for action in [
        Input {
            jump: true,
            ..push(-1., 0.)
        },
        press(0., -1.),
    ] {
        let mut t = s.clone();
        t.step(action);
        run(&mut t, 3, Input::default());
        assert!(t.strike().is_some());
        t.step(Input::default());
        assert_eq!(
            (t.hero.swing, t.hero.chain, t.hero.attack_buffer),
            (None, 0, 0)
        );
        if action.jump {
            assert!(t.hero.v.y < 0. && t.hero.face < 0.);
        } else {
            assert_ne!(t.rope, Rope::Idle);
        }
        run(&mut t, 20, Input::default());
        assert_eq!(t.hero.swing_id, 1);
    }
}
#[test]
fn cancel_cut_leaves_fresh_jump_slash_and_invalid_air_jump_alone() {
    let mut s = Stage::with(&hall(30, 11, "....P"));
    s.step(Input {
        jump: true,
        attack: true,
        ..Default::default()
    });
    assert_eq!((s.hero.swing, s.hero.chain), (Some(0), 0));
    run(&mut s, 3, Input::default());
    s.step(Input {
        jump: true,
        ..Default::default()
    });
    assert_eq!(s.hero.swing, Some(4));
}

#[test]
fn buffered_cut_remembers_flick_but_allows_retargeting() {
    for (now, expected) in [(Vec2::ZERO, -Vec2::Y), (-Vec2::X, -Vec2::X)] {
        let mut s = Stage::with(&hall(30, 11, "....P"));
        s.freeze = 5;
        s.step(Input {
            attack: true,
            ..push(0., -1.)
        });
        run(&mut s, 4, Input::default());
        s.step(Input {
            stick: now,
            ..Default::default()
        });
        assert_eq!(s.hero.swing_dir, expected);
        assert_eq!(s.hero.swing, Some(0));
    }
}
