//! 누르고 겨눠 떼는 조작을 실제 시간으로 잰다. 톡톡 거는 손과 꾹 누르고 겨누는 손을 따로 본다.
use super::{
    focus::Feed,
    pilot::Pilot,
    tests::{hall, Dice},
    *,
};
/// 톡 치는 손과 눌러 겨누는 손이 버튼을 누르고 있는 화면 수.
const TAP: u32 = 5;
const HOLD: u32 = 30;
/// 1초에 예순 장을 보는 손. 게임과 같은 길로 입력을 넣는다.
struct Live {
    s: Stage,
    feed: Feed,
    left: u32,
    dt: f32,
    ticks: u32,
}
impl Live {
    fn new(s: Stage) -> Self {
        Self {
            s,
            feed: Feed::default(),
            left: 0,
            dt: 1. / 60.,
            ticks: 0,
        }
    }
    fn raw(&mut self, a: Input, cut: bool) {
        self.feed.frame(&mut self.s, a, self.dt, cut);
        while let Some(a) = self.feed.tick() {
            self.s.step(a);
            self.ticks += 1;
        }
    }
    /// 한 장. `press`를 주면 그만큼 누르고 있기 시작한다.
    fn frame(&mut self, stick: Vec2, press: Option<u32>, jump: bool) {
        self.left = press.unwrap_or(self.left);
        let held = self.left > 0;
        self.left = self.left.saturating_sub(1);
        self.raw(
            Input {
                stick,
                hook: press.is_some(),
                hook_held: held,
                jump,
                jump_held: true,
                ..Default::default()
            },
            false,
        );
    }
    fn wait(&mut self, n: u32, stick: Vec2) {
        for _ in 0..n {
            self.frame(stick, None, false);
        }
    }
}
fn up(deg: f32, face: f32) -> Vec2 {
    let v = Vec2::from_angle(-deg.to_radians());
    vec2(v.x * face, v.y)
}
/// 천장에 매달린 채.
fn hung() -> Live {
    let mut l = Live::new(Stage::with(&hall(90, 12, "............P")));
    l.frame(up(60., 1.), Some(TAP), false);
    l.wait(40, Vec2::ZERO);
    assert!(l.s.hanging());
    l
}
fn len(s: &Stage) -> (Vec2, f32) {
    match s.rope {
        Rope::Stuck { at, len, .. } => (at, len),
        _ => panic!("{:?}", s.rope),
    }
}
#[test]
fn a_tap_never_slows_and_shoots_on_release() {
    let mut l = Live::new(Stage::with(&hall(60, 12, "....P")));
    l.frame(up(45., 1.), Some(TAP), false);
    for _ in 1..TAP {
        l.frame(up(45., 1.), None, false);
        assert_eq!((l.s.pace(), l.s.rope), (1., Rope::Idle));
    }
    l.wait(2, up(45., 1.));
    assert!(matches!(l.s.rope, Rope::Fly { .. }), "{:?}", l.s.rope);
    assert!(l.ticks >= TAP);
}
#[test]
fn focus_slows_time_for_about_a_second_and_never_shoots_by_itself() {
    let mut l = hung();
    l.s.focus = Focus::default();
    let (at, _) = len(&l.s);
    l.frame(up(45., 1.), Some(400), false);
    let mut slow = 0;
    let mut least = 1f32;
    for _ in 1..399 {
        l.frame(up(45., 1.), None, false);
        slow += (l.s.pace() < 0.95) as i32;
        least = least.min(l.s.pace());
    }
    assert_eq!(least, T.slow);
    assert!((52..=68).contains(&slow), "{slow}");
    // 다 써도 겨누기는 이어지고 앞의 줄도 그대로다.
    assert!(l.s.pace() == 1. && l.s.focus.aiming());
    assert_eq!(len(&l.s).0, at);
    l.wait(4, up(45., 1.));
    assert!(matches!(l.s.rope, Rope::Fly { .. }));
}
#[test]
fn aiming_neither_reels_nor_swings_the_old_line() {
    // 겨누는 쪽이 달라도 몸은 똑같이 움직인다.
    let mut ends = vec![];
    for stick in [Vec2::ZERO, up(45., -1.), up(-60., 1.), up(5., 1.)] {
        let mut l = hung();
        let line = len(&l.s);
        l.frame(stick, Some(60), false);
        l.wait(50, stick);
        assert_eq!(len(&l.s), line);
        assert!(stick == Vec2::ZERO || l.s.hero.face == stick.x.signum());
        ends.push(l.s.hero.at);
    }
    assert!(ends.iter().all(|p| *p == ends[0]), "{ends:?}");
}
#[test]
fn a_line_is_let_go_only_by_a_jump() {
    let mut l = hung();
    l.frame(Vec2::ZERO, Some(3), false);
    l.wait(90, Vec2::ZERO);
    assert!(l.s.hanging());
    l.frame(Vec2::ZERO, None, true);
    assert!(!l.s.hanging());
}
#[test]
fn the_shot_follows_the_mark_even_when_both_thumbs_lift() {
    for lift in 0..8 {
        let mut l = hung();
        l.frame(up(35., -1.), Some(40), false);
        l.wait(39 - lift, up(35., -1.));
        l.wait(lift, Vec2::ZERO);
        let mark = l.s.aim();
        assert!(mark.at.x < l.s.hero.chest().x);
        l.frame(Vec2::ZERO, None, false);
        l.wait(1, Vec2::ZERO);
        let Rope::Fly { aim, .. } = l.s.rope else {
            panic!("{lift}")
        };
        assert!((aim.at - mark.at).length() < 24., "{lift} {aim:?} {mark:?}");
    }
    // 오래 놓고 있으면 보는 쪽으로 돌아온다.
    let mut l = hung();
    l.frame(up(10., -1.), Some(60), false);
    l.wait(20, up(10., -1.));
    l.wait(20, Vec2::ZERO);
    assert_eq!(l.s.stick, Vec2::ZERO);
}
#[test]
fn a_broken_press_is_dropped_without_a_shot() {
    let hold = Input {
        stick: up(45., 1.),
        hook_held: true,
        ..Default::default()
    };
    for after in [Input::default(), hold] {
        let mut l = Live::new(Stage::with(&hall(60, 12, "....P")));
        l.raw(Input { hook: true, ..hold }, false);
        for _ in 0..20 {
            l.raw(hold, false);
        }
        assert!(l.s.focus.steady());
        // 손가락이 끊기거나, 창을 벗어나 글쇠가 눌린 채 남거나.
        l.raw(after, true);
        for _ in 0..30 {
            l.raw(after, false);
        }
        l.raw(Input::default(), false);
        l.wait(3, Vec2::ZERO);
        assert_eq!((l.s.rope, l.s.pace()), (Rope::Idle, 1.));
        // 다시 누르면 된다.
        l.frame(up(45., 1.), Some(TAP), false);
        l.wait(TAP + 1, up(45., 1.));
        assert_ne!(l.s.rope, Rope::Idle);
    }
    // 같은 화면에 누르고 끊긴 것도 쏘지 않는다.
    let mut l = Live::new(Stage::with(&hall(60, 12, "....P")));
    l.dt = 0.004;
    l.raw(Input { hook: true, ..hold }, false);
    l.raw(Input::default(), true);
    l.wait(9, Vec2::ZERO);
    assert_eq!(l.s.rope, Rope::Idle);
}
#[test]
fn ground_fills_focus_and_a_new_hook_in_the_air_gives_half() {
    let mut l = Live::new(Stage::with(&hall(60, 12, "....P")));
    l.frame(up(45., 1.), Some(150), false);
    l.wait(148, up(45., 1.));
    // 땅에 선 채 눌러도 끝없이 느려지지 않는다.
    assert_eq!((l.s.focus.share(1.), l.s.pace()), (0., 1.));
    // 놓으면 줄에 끌려 뜨고, 걸린 몫만 찬다.
    l.s.hero.at.y -= 60.;
    l.s.hero.ground = false;
    l.wait(16, up(45., 1.));
    assert!(l.s.hanging() && !l.s.hero.ground);
    assert_eq!(l.s.focus.share(1.), T.regain);
    let mut s = Stage::with(&hall(60, 12, "....P"));
    s.focus = Focus::default();
    let mut l = Live::new(s);
    l.frame(up(45., 1.), Some(30), false);
    l.wait(32, up(45., 1.));
    assert!(l.s.focus.share(1.) == 1. || !l.s.hero.ground);
}
#[test]
fn a_held_crab_is_thrown_on_release() {
    let mut l = Live::new(Stage::with(&hall(30, 11, "....P....c")));
    l.frame(Vec2::ZERO, Some(TAP), false);
    l.wait(30, Vec2::ZERO);
    assert!(l.s.hero.holding.is_some());
    l.frame(up(0., -1.), Some(20), false);
    l.wait(19, up(0., -1.));
    assert_eq!(l.s.throws, 0);
    l.wait(2, up(0., -1.));
    assert_eq!((l.s.throws, l.s.hero.holding), (1, None));
    assert!(l.s.foes[0].v.x < 0.);
}
#[test]
fn the_same_hand_gets_the_same_time_at_any_frame_rate() {
    let mut all = vec![];
    for rate in [30u32, 60, 120] {
        let mut l = hung();
        (l.ticks, l.dt) = (0, 1. / rate as f32);
        l.frame(up(45., 1.), Some(rate * 3 / 2), false);
        l.wait(rate * 2 - 1, up(45., 1.));
        all.push((l.ticks as i32, l.s.hooks));
    }
    // 두 배로 끊어 봐도 두 틱 안에서 같다.
    assert!(
        all.iter()
            .all(|a| (a.0 - all[1].0).abs() <= 3 && a.1 == all[1].1),
        "{all:?}"
    );
}
#[test]
fn a_press_that_arrives_before_the_release_is_seen_shoots_and_aims_again() {
    let hold = Input {
        stick: up(45., 1.),
        hook_held: true,
        ..Default::default()
    };
    let mut s = Stage::with(&hall(60, 12, "....P"));
    s.step(Input { hook: true, ..hold });
    s.step(hold);
    s.step(Input { hook: true, ..hold });
    assert!(matches!(s.rope, Rope::Fly { .. }) && s.focus.aiming());
}
#[test]
fn the_clock_runs_in_real_time() {
    let mut l = Live::new(Stage::with(&hall(60, 12, "....P")));
    l.frame(up(45., 1.), Some(70), false);
    l.wait(120, up(45., 1.));
    assert!((l.s.clock as i32 - 121).abs() <= 3, "{}", l.s.clock);
}
/// 기준 1. 두 손 모두 땅에 닿지 않고 다섯 번 넘게 잇는다.
#[test]
fn both_hands_chain_more_than_five_hooks() {
    for hold in [TAP, HOLD] {
        let mut l = Live::new(Stage::with(&hall(200, 12, "...P")));
        l.frame(up(0., 1.), Some(TAP), false);
        let mut last = 0;
        for i in 1..1200 {
            // 오래 겨누는 손은 줄이 앞으로 흔들려 오를 때 미리 누른다.
            let again = i - last > 34 + hold && l.s.hero.v.y > -4. && l.s.hanging();
            if again {
                last = i;
            }
            l.frame(up(50., 1.), again.then_some(hold), false);
            if i > 30 && l.s.hero.ground {
                break;
            }
        }
        println!(
            "{hold}장 누르는 손: 이은 수 {} 간 거리 {:.0}",
            l.s.hooks, l.s.hero.at.x
        );
        assert!(l.s.hooks >= 6);
    }
}
/// 몇 초씩 한쪽으로 가며 옆과 위를 섞어 거는 손. 첫 벽을 넘은 때, 1분 안에 울린 종, 지나간 거리.
fn roam(seed: u32, every: u32, hold: u32) -> (Option<u32>, usize, f32) {
    let mut d = Dice(seed * 7919 + 13);
    let mut l = Live::new(Stage::new());
    let (mut face, mut tilt, mut last) = (1., 30., l.s.hero.at);
    let (mut over, mut path) = (None, 0.);
    for i in 0..3600 {
        if i % every == 0 {
            tilt = d.pick(-15., 75.);
            if d.unit() < 0.15 {
                face = -face;
            }
        }
        if i % 120 == 119 {
            if (l.s.hero.at - last).length() < 60. {
                face = -face;
            }
            last = l.s.hero.at;
        }
        let was = l.s.hero.at;
        l.frame(up(tilt, face), (i % every == 10).then_some(hold), false);
        l.s.events.clear();
        path += (l.s.hero.at - was).length();
        if l.s.hero.at.x > 12. * TILE {
            over.get_or_insert(i);
        }
    }
    (over, l.s.rung(), path / 3600.)
}
/// 기준 4와 7. 두 손 모두 첫 벽을 넘고, 걷기만큼은 빠르게 다니고, 1분 안에 종 하나는 울린다.
/// 빠른 손은 한계(8%)와 실제(6%)가 가까워, 판이 적으면 운에 따라 떨어진다. 그래서 세 배로 돌린다.
/// 갈고리가 떨어지지 않을 때는 3%였다.
#[test]
fn both_hands_get_over_the_wall_and_roam() {
    std::thread::scope(|scope| {
        for (every, hold, packs, dull) in
            [(42, TAP, 3, 0.08), (60, TAP, 1, 0.25), (60, HOLD, 1, 0.25)]
        {
            scope.spawn(move || {
                let work: Vec<_> = (0..packs)
                    .map(|n| scope.spawn(move || (n * 1000..(n + 1) * 1000).map(|k| roam(k, every, hold)).collect::<Vec<_>>()))
                    .collect();
                let runs: Vec<_> = work.into_iter().flat_map(|w| w.join().unwrap()).collect();
                let all = runs.len() as f32;
                let late = runs.iter().filter(|r| r.0.is_none()).count() as f32 / all;
                let quiet = runs.iter().filter(|r| r.1 == 0).count() as f32 / all;
                let speed = runs.iter().map(|r| r.2).sum::<f32>() / all;
                println!("{every}장마다 {hold}장({all}판): 벽 못 넘음 {late:.3}, 종 못 울림 {quiet:.3}, 속도 {speed:.1}");
                assert!(late <= 0.01 && quiet <= dull && speed > T.run, "{every} {hold} {late} {quiet} {speed}");
            });
        }
    });
}
/// 기준 6. 눌러 겨누는 조종사도 종 셋을 어느 차례로나 울린다.
#[test]
fn the_three_bells_ring_in_any_order_for_an_aiming_hand() {
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut s = Stage::new();
        let mut real = 0.;
        for i in order {
            let mut p = Pilot::aiming(&s, i);
            let mut n = 0;
            while !s.bells[i].rung {
                let a = p.next(&s);
                real += 1. / s.pace();
                s.step(a);
                s.events.clear();
                n += 1;
                assert!(n < 60 * 40, "{order:?} {i}");
            }
        }
        println!("{order:?} 실제 {:.0}초 갈고리 {}", real / 60., s.hooks);
        assert!(s.done.is_some());
    }
}
/// 땅에 내려서지 않고 이어 걸면 둘째부터 집중이 더 찬다. 땅에서 끌려간 것은 이어 건 것이 아니다.
#[test]
fn a_run_of_hooks_in_the_air_fills_more_focus() {
    let mut s = Stage::with(&hall(90, 12, "............P"));
    s.step(Input::default());
    let mut fill = |ground: bool| {
        s.hero.ground = ground;
        s.focus.left = 0.;
        s.refresh();
        s.focus.left
    };
    assert_eq!(fill(false), T.regain);
    assert_eq!(fill(false), T.regain + T.bonus);
    assert_eq!(fill(false), T.regain + T.bonus);
    s.hero.ground = true;
    s.rope = Rope::Idle;
    s.rest(false);
    s.focus.left = 0.;
    s.refresh();
    assert_eq!(s.focus.left, 0.);
    // 땅에서 건 줄로 떠올라 다시 걸면 이어 건 둘째다.
    s.hero.ground = false;
    s.refresh();
    assert_eq!(s.focus.left, T.regain + T.bonus);
}
