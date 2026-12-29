//! 탐험에서 누르고 겨눠 떼는 조작. 화면과 틱을 main의 고리와 같은 차례로 돌린다.
use super::{focus::TICK, tests::Dice, *};
use crate::{
    combat::Motion,
    input::{Actions, Latch},
    route::Room,
    scene::Scene,
    tuning::Tuning,
    world::World,
};
pub(super) struct Live {
    pub(super) w: World,
    latch: Latch,
    acc: f32,
    left: u32,
    dt: f32,
}
impl Live {
    fn new(scenario: usize) -> Self {
        Self::of(Scene::ALL[scenario])
    }
    pub(super) fn of(scene: Scene) -> Self {
        Self {
            w: World::new(scene),
            latch: Latch::default(),
            acc: 0.,
            left: 0,
            dt: TICK,
        }
    }
    /// 화면 한 장. 간 틱 수를 돌려준다.
    fn raw(&mut self, mut a: Actions, cut: bool) -> u64 {
        if cut {
            self.latch.cut_hook();
            a.hook &= a.hook_held;
        }
        let from = self.w.ticks;
        self.latch.push(a);
        self.acc += self.w.heed(&a, self.dt, cut);
        while self.acc >= TICK {
            let was = self.w.ticks;
            self.w.step(self.latch.take(), Tuning::default());
            if was != self.w.ticks {
                // 그리는 쪽이 멈춤을 베껴 간다(play.rs).
                self.w.line.freeze = self.w.freeze;
            }
            self.acc -= TICK;
        }
        self.w.ticks - from
    }
    /// `press`를 주면 그만큼 누르고 있기 시작한다.
    pub(super) fn go(&mut self, stick: Vec2, press: Option<u32>, more: Actions) -> u64 {
        self.left = press.unwrap_or(self.left);
        let held = self.left > 0;
        self.left = self.left.saturating_sub(1);
        self.raw(
            Actions {
                axis: stick.x,
                vertical: if stick.y.abs() > 0.7 {
                    stick.y.signum() as i8
                } else {
                    0
                },
                lean: stick,
                hook: press.is_some(),
                hook_held: held,
                ..more
            },
            false,
        )
    }
    fn idle(&mut self, n: u32) -> u64 {
        (0..n)
            .map(|_| self.go(Vec2::ZERO, None, Default::default()))
            .sum()
    }
    /// 첫 방에서 처마에 매달려 흔들림이 잦아들 때까지.
    fn hung() -> Self {
        let mut l = Self::new(7);
        l.w.player.body.x = 440.;
        l.go(up(70., 1.), Some(1), Default::default());
        l.idle(400);
        assert!(l.w.line.hanging() && !l.w.player.grounded);
        l
    }
}
fn up(deg: f32, face: f32) -> Vec2 {
    let v = Vec2::from_angle(-deg.to_radians());
    vec2(v.x * face, v.y)
}
fn act(f: impl FnOnce(&mut Actions)) -> Actions {
    let mut a = Actions::default();
    f(&mut a);
    a
}
#[test]
fn a_tap_shoots_on_release_at_full_speed() {
    for hold in 1..=6 {
        let mut l = Live::new(7);
        let mut n = l.go(Vec2::ZERO, Some(hold), Default::default());
        for _ in 1..hold {
            n += l.idle(1);
        }
        assert_eq!(l.w.line.rope, Rope::Idle, "{hold}: 떼기 전에는 안 나간다");
        n += l.idle(1);
        assert_ne!(l.w.line.rope, Rope::Idle, "{hold}: 떼면 바로 나간다");
        assert_eq!(n, u64::from(hold) + 1);
    }
}
/// 조준 표시는 누른 첫 화면에 나와 떼거나 거두는 화면에 사라진다. 걷거나 매달린 동안에는 없다.
#[test]
fn the_sight_shows_only_while_the_button_is_held() {
    for mut l in [Live::new(7), Live::hung()] {
        for cut in [false, true] {
            for lean in [Vec2::ZERO, up(60., 1.)] {
                l.idle(90);
                assert!(!l.w.line.sighted());
                let hold = 40;
                l.go(lean, Some(hold), Default::default());
                assert!(l.w.line.sighted(), "누른 첫 화면");
                for _ in 1..hold {
                    l.go(lean, None, Default::default());
                    assert!(l.w.line.sighted());
                }
                l.left = 0;
                l.raw(Actions::default(), cut);
                assert!(!l.w.line.sighted(), "뗀 첫 화면");
            }
        }
    }
}
/// 적과 탄과 예고와 잔상 기록이 모두 같은 틱을 센다. 느려진 세상을 같은 틱까지 돌리면 그대로 같다.
#[test]
fn the_whole_street_slows_by_the_same_share() {
    for scenario in [1, 2, 3, 4, 5, 10] {
        let mut slow = Live::new(scenario);
        slow.go(Vec2::ZERO, Some(50), Default::default());
        slow.idle(14);
        let from = slow.w.ticks;
        slow.idle(30);
        let went = slow.w.ticks - from;
        assert!((8..=10).contains(&went), "{scenario}: 서른 장에 {went}틱");
        let mut fast = Live::new(scenario);
        while fast.w.ticks < slow.w.ticks {
            fast.idle(1);
        }
        for (a, b) in slow.w.enemies.iter().zip(&fast.w.enemies) {
            assert_eq!((a.body.x, a.body.y, a.age), (b.body.x, b.body.y, b.age));
            assert_eq!(a.phase, b.phase);
        }
        let shots = |w: &World| w.projectiles.iter().map(|p| p.body.x).collect::<Vec<_>>();
        assert_eq!(shots(&slow.w), shots(&fast.w));
        assert_eq!(slow.w.echo.charge(), fast.w.echo.charge());
        assert_eq!(slow.w.player.cooldown, fast.w.player.cooldown);
    }
}
#[test]
fn a_shot_in_the_air_slows_with_everything_else() {
    let mut l = Live::new(3);
    for _ in 0..600 {
        l.w.player.hurt = 30;
        l.idle(1);
        if l.w.projectiles.first().is_some_and(|p| p.body.x > 300.) {
            break;
        }
    }
    let x = |l: &Live| l.w.projectiles[0].body.x;
    let from = x(&l);
    l.idle(5);
    let pace = (x(&l) - from).abs() / 5.;
    l.go(Vec2::ZERO, Some(40), Default::default());
    l.idle(13);
    let from = x(&l);
    l.idle(20);
    let slow = (x(&l) - from).abs() / 20.;
    assert!((0.25..0.36).contains(&(slow / pace)), "{}", slow / pace);
}
/// 때리고, 맞고, 끌고, 던지고, 부딪친 멈춤이 겨누기와 어떻게 겹쳐도 떼면 제 속도다.
#[test]
fn no_stop_ever_leaves_the_street_slow() {
    let (mut stops, mut slowed) = (0, 0);
    // 잔상을 되감는 동안에는 맞지도 때리지도 않아 판마다 멈춤이 조금 적다. 그만큼 판을 더 돌린다.
    for seed in 0..272u32 {
        let mut d = Dice(seed * 7919 + 13);
        let mut l = Live::new([0, 1, 2, 3, 4, 5, 7, 10][seed as usize % 8]);
        let (mut stick, mut free, mut held) = (Vec2::ZERO, 0, 0);
        for i in 0..1500 {
            if i % 17 == 0 {
                stick = if d.unit() < 0.3 {
                    Vec2::ZERO
                } else {
                    Vec2::from_angle(d.pick(-3.1, 3.1))
                };
            }
            let press = (l.left == 0 && d.unit() < 0.05).then(|| d.pick(1., 90.) as u32);
            let more = act(|a| {
                a.attack = d.unit() < 0.08;
                a.aim = [-1, 0, 0, 1][(d.unit() * 3.99) as usize];
                a.jump = d.unit() < 0.04;
                a.dodge = d.unit() < 0.01;
                a.echo = d.unit() < 0.005;
            });
            let still = l.w.freeze;
            let n = l.go(stick, press, more);
            if l.w.player.hp == 0 && !l.w.route.active() || l.w.cleared {
                break;
            }
            let pressed = l.left > 0 || press.is_some();
            stops += u32::from(still == 0 && l.w.freeze > 0);
            if pressed {
                free = 0;
                held += 1;
                slowed += u32::from(n == 0 && still == 0);
                // 집중이 다하면 누르고 있어도 제 속도다. 땅과 새 줄이 채워 주는 만큼만 더 간다.
                assert!(l.w.line.focus.depth() <= 1. && held < 200);
            } else {
                held = 0;
                free += 1;
                // 멈춘 동안에는 뗌이 다음 틱까지 기다린다. 멈춤은 본디 늘이지 않는다.
                if free > 1 && l.w.freeze == 0 && !l.w.halted {
                    assert_eq!(l.w.line.focus.depth(), 0., "{seed} {i}");
                }
                // 되살아나 방에 다시 서는 한 장에는 틱이 없다.
                if free > 1 && still == 0 && l.w.ticks > 0 && l.w.route.deaths == 0 {
                    assert_eq!(n, 1, "{seed} {i}: 떼고 {free}장, 멈춤 {}", l.w.freeze);
                }
            }
        }
    }
    assert!(stops > 1500 && slowed > 5000, "멈춤 {stops} 느림 {slowed}");
}
/// 멈춤은 느려진 동안에도 제 길이로 끝난다.
#[test]
fn a_stop_is_never_stretched() {
    let stopped = |aim: bool| {
        let mut l = Live::new(0);
        l.w.player.body.x = 275.;
        l.idle(2);
        if aim {
            l.go(Vec2::ZERO, Some(80), Default::default());
            l.idle(12);
        }
        l.go(Vec2::ZERO, None, act(|a| a.attack = true));
        let (mut n, mut seen) = (0i32, false);
        for _ in 0..70 {
            if l.w.freeze > 0 {
                seen = true;
                n += 1;
            }
            l.idle(1);
        }
        assert!(seen && l.w.enemies[0].hp < 99);
        n
    };
    let (plain, aimed) = (stopped(false), stopped(true));
    assert!(plain > 0 && (plain - aimed).abs() <= 1, "{plain} {aimed}");
}
#[test]
fn a_broken_press_or_a_menu_drops_the_shot() {
    let mut l = Live::new(7);
    l.go(Vec2::ZERO, Some(300), Default::default());
    l.idle(20);
    assert!(l.w.line.focus.depth() > 0.9);
    let hold = act(|a| a.hook_held = true);
    l.raw(hold, true);
    assert_eq!(l.w.line.focus.depth(), 0.);
    for _ in 0..20 {
        l.raw(hold, false);
        assert_eq!(
            l.w.line.focus.depth(),
            0.,
            "아직 누르고 있어도 다시 느려지지 않는다"
        );
    }
    l.left = 0;
    l.idle(20);
    assert_eq!((l.w.line.hooks, l.w.line.rope), (0, Rope::Idle));
    // 한 장 안에서 눌리고 끊긴 것도 버린다.
    l.raw(act(|a| a.hook = true), true);
    l.idle(20);
    assert_eq!(l.w.line.hooks, 0);
}
/// 급할 때는 몸을 빼는 것이 먼저다.
#[test]
fn dodge_and_echo_break_the_aim_without_a_shot() {
    for echo in [false, true] {
        let mut l = Live::new(7);
        l.idle(100);
        l.go(Vec2::X, Some(60), Default::default());
        for _ in 0..20 {
            l.go(Vec2::X, None, Default::default());
        }
        l.go(
            Vec2::X,
            None,
            act(|a| {
                a.dodge = !echo;
                a.echo = echo;
            }),
        );
        for _ in 0..4 {
            l.go(Vec2::X, None, Default::default());
        }
        assert_eq!(l.w.line.focus.depth(), 0.);
        assert_eq!(l.w.echo.uses, u32::from(echo));
        assert!(echo || l.w.player.dash > 0);
        l.left = 0;
        l.idle(20);
        assert_eq!(l.w.line.hooks, 0);
    }
}
/// 회피와 맞은 뒤의 짧은 틈에 누른 갈고리도 살아 있다. 톡 친 것은 풀리는 때 나가고, 누른 것은 이어 겨눈다.
#[test]
fn a_press_while_busy_waits_for_its_turn() {
    for hurt in [false, true] {
        for late in 0..14 {
            for hold in [2, 45] {
                let mut l = Live::new(7);
                l.idle(5);
                if hurt {
                    assert!(l.w.player.hurt_by(500.));
                }
                for i in 0..late + hold + 30 {
                    let press = (i == late).then_some(hold);
                    l.go(up(60., 1.), press, act(|a| a.dodge = !hurt && i == 0));
                    if i == late + 25 && hold > 25 {
                        assert!(l.w.line.focus.depth() > 0.9, "{hurt} {late}: 이어 겨눈다");
                        assert_eq!(l.w.line.hooks, 0);
                    }
                }
                assert_eq!(l.w.line.hooks, 1, "{hurt} {late} {hold}");
            }
        }
    }
}
#[test]
fn hanging_and_aiming_moves_nothing_but_the_mark() {
    for deg in [0., 25., 45., 70., 90.] {
        for face in [-1., 1.] {
            let mut a = Live::hung();
            let mut b = Live::hung();
            for i in 0..40 {
                let press = (i == 0).then_some(60);
                a.go(up(deg, face), press, Default::default());
                b.go(Vec2::ZERO, press, Default::default());
            }
            let (p, q) = (a.w.player.body, b.w.player.body);
            assert_eq!((p.x, p.y), (q.x, q.y), "{deg}도 {face}");
            assert_eq!(a.w.player.look_ticks, 0);
        }
    }
}
/// 엄지가 버튼보다 조금 빨라도 몸이 끌려가지 않는다. 오래 밀면 줄은 그대로 감긴다.
#[test]
fn a_thumb_ahead_of_the_button_does_not_drag_the_body() {
    for (deg, face) in [0., 25., 45., 70., 90.]
        .into_iter()
        .flat_map(|deg| [(deg, 1.), (deg, -1.)])
    {
        for (lead, most) in [(3, 8.), (6, 14.), (9, 26.), (12, 60.)] {
            let mut a = Live::hung();
            let mut b = Live::hung();
            for i in 0..lead + 30 {
                let press = (i == lead).then_some(30);
                a.go(up(deg, face), press, Default::default());
                b.go(Vec2::ZERO, press, Default::default());
            }
            let (p, q) = (a.w.player.body, b.w.player.body);
            let far = vec2(p.x - q.x, p.y - q.y).length();
            assert!(far < most, "{face} {deg}도 {lead}장 앞섬: {far:.0}px");
        }
    }
    let mut l = Live::hung();
    let len = |l: &Live| match l.w.line.rope {
        Rope::Stuck { len, .. } => len,
        _ => 0.,
    };
    let from = len(&l);
    for _ in 0..10 {
        l.go(-Vec2::Y, None, Default::default());
    }
    assert!(from - len(&l) >= 60., "{from} {}", len(&l));
}
/// 떼자마자 누른 점프는 새 줄을 놓지 않는다. 걸린 뒤의 점프만 놓는다.
#[test]
fn a_jump_before_the_bite_keeps_the_new_line() {
    for wait in 0..=6 {
        for from_line in [false, true] {
            let mut l = if from_line {
                Live::hung()
            } else {
                let mut l = Live::new(7);
                l.go(Vec2::ZERO, None, act(|a| a.jump = true));
                l.idle(6);
                l
            };
            let hooks = l.w.line.hooks;
            l.go(up(50., 1.), Some(4), Default::default());
            for _ in 0..3 {
                l.go(up(50., 1.), None, Default::default());
            }
            let mut early = false;
            for i in 0..30 {
                let flying = matches!(l.w.line.rope, Rope::Fly { .. }) || i == 0;
                early |= i == wait && flying;
                l.go(up(50., 1.), None, act(|a| a.jump = i == wait && flying));
            }
            assert!(early || wait > 3);
            assert_eq!(
                l.w.line.hooks,
                hooks + 1,
                "{wait} {from_line} {:?} {}",
                l.w.line.rope,
                l.w.line.hero.at
            );
            assert!(l.w.line.hanging(), "{wait} {from_line}");
            l.go(Vec2::ZERO, None, act(|a| a.jump = true));
            assert!(!l.w.line.hanging());
        }
    }
}
/// 느려진 동안 몸도 조준점도 화면마다 조금씩 나아간다. 지난 자리로 되돌아가지 않는다.
#[test]
fn slow_motion_is_drawn_between_ticks() {
    let mut l = Live::hung();
    for _ in 0..14 {
        l.go(Vec2::X, None, Default::default());
    }
    let (mut last, mut mark) = (None::<Vec2>, None::<Aim>);
    let (mut way, mut tick) = (Vec2::ZERO, 0.);
    let (mut moved, mut jumps, mut steps) = (0, 0, 0);
    for i in 0..60 {
        l.go(up(55., 1.), (i == 0).then_some(60), Default::default());
        let alpha = l.w.alpha(l.acc / TICK);
        let b = l.w.seen_body(alpha);
        let at = vec2(b.x, b.y);
        let from = l.w.line.hero.chest() + at - vec2(l.w.player.body.x, l.w.player.body.y);
        let aim = l.w.line.aim_at(from);
        if let (Some(p), Some(m)) = (last, mark) {
            if l.w.line.focus.depth() > 0.99 {
                steps += 1;
                moved += u32::from((at - p).length() > 0.05);
                // 한 장에 한 틱의 삼분의 일쯤만 간다.
                let step = (l.w.line.hero.at - l.w.line.hero.was).length().max(tick);
                assert!((at - p).length() < step * 0.32 + 0.1, "{i}: {}", at - p);
                assert!((at - p).dot(way) > -0.01, "{i}: 물러섬");
                jumps += u32::from(aim.mark == m.mark && (aim.at - m.at).length() > 9.);
            }
        }
        way = l.w.line.hero.at - l.w.line.hero.was;
        tick = way.length();
        (last, mark) = (Some(at), Some(aim));
    }
    assert!(steps > 35 && moved * 10 > steps * 9, "{moved}/{steps}");
    assert!(jumps * 10 < steps, "조준점이 {steps}장 가운데 {jumps}번 뜀");
}
#[test]
fn full_speed_and_stops_are_drawn_exactly_where_the_rules_are() {
    let mut l = Live::new(0);
    l.w.player.body.x = 275.;
    for i in 0..60 {
        l.go(Vec2::ZERO, None, act(|a| a.attack = i == 5));
        assert_eq!(l.w.alpha(0.3), 1.);
    }
    // 느려진 채 멈췄다 풀리는 때에도 지난 자리로 물러서지 않는다.
    l.go(Vec2::ZERO, Some(80), act(|a| a.attack = true));
    let mut seen = 0;
    for _ in 0..70 {
        l.idle(1);
        if l.w.freeze > 0 || l.w.halted {
            seen += 1;
            assert_eq!(l.w.alpha(0.3), 1.);
        }
    }
    assert!(seen > 0);
}
/// 잔상은 틱으로 적는다. 느려진 때를 지나도 돌아갈 자리는 늘 아흔 틱 앞이고, 되풀이하는 길이도 같다.
#[test]
fn the_echo_counts_ticks_through_slow_time() {
    let run = |aim: bool| {
        let mut l = Live::new(7);
        let mut path = vec![];
        while l.w.ticks < 150 {
            let tick = l.w.ticks;
            // 달리다 멈춰 겨누고 다시 달린다. 겨누지 않는 쪽은 같은 틱에 그냥 선다.
            let still = (60..90).contains(&tick);
            let stick = if still { Vec2::ZERO } else { Vec2::X };
            let press = (aim && tick == 60 && l.left == 0).then_some(80);
            if aim && tick == 90 {
                l.w.line.focus.cancel();
                l.left = 0;
            }
            if l.go(stick, press, Default::default()) > 0 {
                path.push(l.w.player.body.x);
            }
        }
        let old = l.w.echo.anchor().unwrap().body.x;
        assert_eq!(old, path[path.len() - crate::echo::DELAY]);
        l.go(Vec2::ZERO, None, act(|a| a.echo = true));
        let from = l.w.ticks;
        while l.w.echo.ghost.is_some() {
            l.idle(1);
        }
        (path, old, l.w.ticks - from)
    };
    assert_eq!(run(true), run(false));
}
/// 종탑의 문은 느려진 동안에도 같은 틱 동안 열려 있다.
#[test]
fn the_belfry_gate_waits_the_same_ticks() {
    let open = |aim: bool| {
        let mut l = Live::new(9);
        l.idle(5);
        l.w.route.chime = Tuning::default().gate;
        let from = l.w.ticks;
        if aim {
            l.go(Vec2::ZERO, Some(70), Default::default());
        }
        let mut frames = 0;
        while l.w.route.chime > 0 {
            l.idle(1);
            frames += 1;
        }
        (l.w.ticks - from, frames)
    };
    let (plain, slow) = (open(false), open(true));
    assert_eq!(plain.0, slow.0);
    assert!(slow.1 > plain.1 + 30);
}
/// 문가에서 겨누는 동안 스틱을 밀어도 방을 나가지 않고, 막 들어온 문을 다시 열지도 않는다.
#[test]
fn aiming_at_a_door_neither_leaves_nor_unlocks_it() {
    let mut l = Live::new(7);
    l.w.player.body.x = 870.;
    l.go(Vec2::X, Some(50), Default::default());
    for _ in 0..40 {
        l.go(Vec2::X, None, Default::default());
    }
    assert_eq!(l.w.route.room, Room::A);
    let mut l = Live::new(7);
    l.w.player.body.x = 905.;
    l.w.land(1.);
    l.go(Vec2::X, Some(20), Default::default());
    for _ in 0..80 {
        l.go(Vec2::X, None, Default::default());
        assert_eq!(l.w.route.room, Room::A, "뗀 적 없는 손이다");
    }
}
#[test]
fn a_held_enemy_is_aimed_and_thrown_on_release() {
    let mut l = Live::new(1);
    l.w.enemies[0].body.x = 370.;
    l.go(Vec2::ZERO, Some(3), Default::default());
    for _ in 0..60 {
        l.idle(1);
        if l.w.holding() {
            break;
        }
    }
    assert!(l.w.holding());
    l.go(up(40., 1.), Some(30), Default::default());
    for _ in 0..29 {
        l.go(up(40., 1.), None, Default::default());
        assert!(l.w.holding(), "누르는 동안에는 들고 있다");
    }
    l.go(up(40., 1.), None, Default::default());
    assert_eq!(l.w.enemies[0].motion, Motion::Thrown);
    assert!(l.w.enemies[0].vx > 0. && l.w.enemies[0].vy < 0.);
    assert_eq!(l.w.line.focus.depth(), 0.);
}
#[test]
fn the_same_hand_gets_the_same_slow_time_at_any_frame_rate() {
    let mut all = vec![];
    for fps in [30u32, 60, 90, 120, 144] {
        let mut l = Live::new(7);
        l.dt = 1. / fps as f32;
        l.go(Vec2::ZERO, Some(fps * 5 / 4), Default::default());
        l.idle(fps * 3 / 2);
        all.push(l.w.ticks);
    }
    let (a, b) = (all.iter().min().unwrap(), all.iter().max().unwrap());
    assert!(b - a <= 4, "{all:?}");
}
/// 여섯 방의 땅과 줄에서 스틱을 1초에 `turn`도로 돌리며 겨눈다.
/// 표시가 30px 넘게 뛴 장, 그 가운데 곧 제자리로 돌아온 깜박임, 스틱과 벌어진 각도(평균, 늦은 5%)를 잰다.
fn jumpy(turn: f32) -> (u32, u32, f32, f32) {
    let (mut all, mut jumps, mut blinks, mut off) = (0, 0, 0, vec![]);
    let mut dice = Dice(77);
    for room in [Room::A, Room::B, Room::C, Room::D, Room::E, Room::F] {
        for run in 0..60 {
            let mut l = Live::new(7);
            l.w.route.room = room;
            l.w.enemies.clear();
            l.w.player.body.x = dice.pick(60., 880.);
            if run % 3 > 0 {
                // 줄에 매달려 흔들리는 중에.
                l.go(up(dice.pick(45., 135.), 1.), Some(1), Default::default());
                l.idle(dice.pick(25., 90.) as u32);
            }
            let start = dice.pick(-10., 190.);
            let way = if dice.unit() < 0.5 { -turn } else { turn };
            let mut seen: Vec<Vec2> = vec![];
            for i in 0..58 {
                let deg = start + way * i as f32 / 60. + dice.pick(-1.5, 1.5);
                l.go(up(deg, 1.), (i == 0).then_some(58), Default::default());
                if !l.w.line.focus.steady() || l.w.line.focus.depth() < 0.5 {
                    continue;
                }
                let b = l.w.seen_body(l.w.alpha(l.acc / TICK));
                let body = &l.w.player.body;
                let from = l.w.line.hero.chest() + vec2(b.x - body.x, b.y - body.y);
                let aim = l.w.line.aim_at(from);
                let dir = l.w.line.heading().0;
                if aim.mark != Mark::Empty {
                    // 떨어진 만큼은 벌어진 것이 아니라서, 던지는 쪽으로 잰다.
                    off.push(dir.angle_between(aim.shot.v).abs().to_degrees());
                }
                // 스틱이 바로 가리킨 곳에 걸리면 붙들지 않고 그 장에 옮겨 간다.
                let mut fresh = l.w.line.clone();
                fresh.focus.cancel();
                let free = fresh.aim_at(from);
                let same = fresh.heading().0 == dir;
                if same && free.mark == Mark::Wall && dir.angle_between(free.shot.v).abs() < 0.001 {
                    assert_eq!(aim.at, free.at);
                }
                seen.push(aim.at);
            }
            let far = |a: usize, b: usize| (seen[a] - seen[b]).length() > 30.;
            for i in 1..seen.len() {
                all += 1;
                if far(i - 1, i) {
                    jumps += 1;
                    blinks += u32::from((i + 1..seen.len().min(i + 10)).any(|k| !far(i - 1, k)));
                }
            }
        }
    }
    off.sort_by(f32::total_cmp);
    let mean = off.iter().sum::<f32>() / off.len() as f32;
    let late = off[off.len() * 95 / 100];
    println!("{turn}도/초: {all}장, 뜀 {jumps}, 깜박임 {blinks}, 벌어짐 {mean:.1}도, 늦은 5% {late:.1}도");
    (jumps, blinks, mean, late)
}
/// 걸 데의 끝이나 빈 곳 가까이를 겨눠도 표시가 오가지 않는다. 대신 스틱보다 늦어지지도 않는다.
/// 붙들기 전에는 뜀이 766·919·1789·2911장, 깜박임이 396·491·1142·339번이었다.
/// 갈고리가 떨어지면서는, 줄과 나란히 스치는 길에서 닿는 자리가 조금의 흔들림에도 멀리 옮겨 간다(36번에서 81번).
#[test]
fn a_still_thumb_keeps_its_mark() {
    for (turn, most, blink) in [
        (0., 310, 90),
        (25., 430, 90),
        (90., 750, 140),
        (240., 2800, 200),
    ] {
        let (jumps, blinks, mean, late) = jumpy(turn);
        assert!(jumps <= most && blinks <= blink, "{turn}: {jumps} {blinks}");
        assert!(mean < 9. && late < 46., "{turn}: {mean} {late}");
    }
}
/// 붙든 자리로도 보이던 대로 나간다. 다음 누름과 누르기 전 표시에는 남지 않는다.
#[test]
fn the_kept_mark_is_the_one_that_is_shot() {
    let mut dice = Dice(5);
    for _ in 0..200 {
        let mut l = Live::new(7);
        l.w.player.body.x = dice.pick(60., 880.);
        let deg = dice.pick(5., 175.);
        l.go(up(deg, 1.), Some(40), Default::default());
        for _ in 0..39 {
            l.go(up(deg + dice.pick(-1.5, 1.5), 1.), None, Default::default());
        }
        let shown = l.w.line.aim();
        l.go(up(deg, 1.), None, Default::default());
        if let Rope::Fly { aim, .. } = l.w.line.rope {
            assert!(
                (aim.at - shown.at).length() < 40.,
                "{deg} {aim:?} {shown:?}"
            );
        }
        assert!(l.w.line.kept(l.w.line.hero.chest()).is_none());
    }
}
/// 땅에 서서 `x`에서 `deg`도로 `n`장 누르고 있는다.
fn pressed(x: f32, deg: f32, face: f32, n: u32) -> Live {
    let mut l = Live::new(7);
    l.w.enemies.clear();
    l.w.player.body.x = x;
    l.idle(2);
    for i in 0..n {
        l.go(up(deg, face), (i == 0).then_some(n), Default::default());
    }
    l
}
/// 톡 치든 누르고 있든 보는 쪽으로 곧게 나간다. 위로 벌어지지 않고, 떼는 순간 보이던 자리에 걸린다.
#[test]
fn a_tap_and_a_press_both_go_straight_ahead() {
    for face in [1., -1.] {
        for x in (100..=840).step_by(20) {
            for deg in [None, Some(-20.), Some(-10.), Some(0.), Some(10.)] {
                let stick = deg.map_or(Vec2::ZERO, |deg| up(deg, face));
                for n in [1, 4, 6, 8, 10, 12, 30] {
                    let mut l = Live::new(7);
                    l.w.enemies.clear();
                    l.w.player.body.x = x as f32;
                    l.w.player.face = face;
                    l.idle(2);
                    for i in 0..n {
                        l.go(stick, (i == 0).then_some(n), Default::default());
                    }
                    let seen = l.w.line.aim();
                    l.go(stick, None, Default::default());
                    let Rope::Fly { aim, .. } = l.w.line.rope else {
                        panic!("{x} {deg:?} {face} {n}")
                    };
                    assert!((seen.at - aim.at).length() < 12., "{seen:?} {aim:?}");
                    let d = aim.at - l.w.line.hero.chest();
                    // 몸에 닿은 벽 앞에서만 위로 돌린다.
                    if (40. ..920.).contains(&(l.w.line.hero.chest().x + face * T.hug)) {
                        let tilt = (-d.y).atan2(d.x * face).to_degrees();
                        assert!(
                            (-10. ..=11.).contains(&tilt),
                            "{x} {deg:?} {face} {n}: {tilt}"
                        );
                    }
                }
            }
        }
    }
}
/// 앞으로 걸면 그쪽으로 빠르게 끌려가고, 닿으면 줄을 놓는다. 땅에서 되끌려오거나 줄에 묶이지 않는다.
#[test]
fn a_hook_ahead_pulls_along_the_ground_and_lets_go() {
    for face in [1., -1.] {
        for (from, keep) in [(120., 0.), (120., 1.), (300., 0.), (300., -1.)] {
            let x = if face > 0. { from } else { 930. - from };
            let mut l = pressed(x, 0., face, 30);
            let (start, mut top, mut far) = (l.w.player.body.x, 0f32, 0f32);
            let mut held = 0;
            l.go(vec2(face, 0.), None, Default::default());
            for _ in 0..60 {
                l.go(vec2(face * keep, 0.), None, Default::default());
                let gone = (l.w.player.body.x - start) * face;
                top = top.max(l.w.line.hero.v.x * face);
                far = far.max(gone);
                held += u32::from(l.w.line.hanging());
                assert!(keep < 0. || gone > far - 1., "{from} {keep} {gone} {far}");
            }
            assert!(top > 12. && far > 180., "{from} {keep} {top} {far}");
            assert!(!l.w.line.hanging() && held < 40, "{from} {keep} {held}");
        }
    }
}
/// 톡 쳐도 작은 적은 끌려와 손에 잡힌다. 줄은 수평으로 나가고, 그 길에서 조금 벗어난 적까지만 잡는다.
#[test]
fn a_tap_pulls_the_small_foe_in_front() {
    for face in [1., -1.] {
        for far in [70., 150., 250., 320.] {
            let mut l = Live::new(2);
            l.w.player.body.x = 465.;
            l.w.player.face = face;
            l.w.enemies[0].body.x = 465. + face * far;
            l.go(Vec2::ZERO, Some(4), Default::default());
            l.idle(40);
            assert!(l.w.holding(), "{far} {face}");
        }
    }
    let mut l = Live::new(2);
    l.idle(1);
    let mut s = l.w.line.clone();
    s.hero.ground = true;
    for (far, high, caught) in [
        (100., 40., true),
        (250., 30., true),
        (100., 60., false),
        (250., 90., false),
    ] {
        s.foes[0].at = s.hero.chest() + vec2(far, -high) - s.foes[0].size() * 0.5;
        assert_eq!(s.aim().mark == Mark::Crab(0), caught, "{far} {high}");
        assert_eq!(s.aim().shot.v, vec2(T.shot, 0.));
    }
}
/// 톡 쳐도 큰 적에게 걸리고, 내가 날아가 닿으면 줄을 놓는다. 지나치지 않고 칼이 닿는 데에 선다.
#[test]
fn a_tap_flies_to_the_big_foe_and_lets_go() {
    for face in [1., -1.] {
        for far in [120., 200., 300., 400.] {
            let mut l = Live::new(4);
            l.w.player.body.x = 465.;
            l.w.player.face = face;
            l.w.enemies[0].body.x = 465. + face * far;
            l.go(Vec2::ZERO, Some(4), Default::default());
            let mut flown = 0;
            while flown == 0 || l.w.line.hanging() {
                l.idle(1);
                if let Rope::Stuck { foe, .. } = l.w.line.rope {
                    assert_eq!(foe, Some(0));
                    flown += 1;
                }
                assert!(l.w.ticks < 60 && flown < 30, "{far} {face} {flown}");
            }
            l.idle(12);
            let gap = (l.w.player.body.mid() - l.w.enemies[0].body.mid()).abs();
            assert!(gap < 90., "{far} {face} {gap}");
        }
    }
}
/// 되감는 동안 톡 친 갈고리는 닿는 순간 나간다. 그때도 기록이 아니라 지금 보는 쪽이다.
#[test]
fn a_tap_while_rewinding_goes_the_way_i_look_now() {
    for face in [1., -1.] {
        for stick in [Vec2::ZERO, vec2(face, 0.)] {
            for n in [2, 6, 12] {
                let mut l = Live::new(7);
                l.w.player.body.x = 480.;
                // 반대쪽을 보며 지내다 돌아선다.
                l.go(vec2(-face, 0.), None, Default::default());
                while !l.w.echo.ready() {
                    l.idle(1);
                }
                l.go(vec2(face, 0.), None, Default::default());
                l.idle(1);
                assert_ne!(l.w.echo.anchor().unwrap().face, face);
                l.go(stick, None, act(|a| a.echo = true));
                for i in 1..60 {
                    l.go(stick, (i == n).then_some(3), Default::default());
                    if let Rope::Fly { aim, .. } = l.w.line.rope {
                        assert!(l.w.echo.rewind().is_none() && i > n);
                        let d = aim.at - l.w.line.hero.chest();
                        assert!(d.x * face > 60., "{face} {stick} {n}: {d}");
                        break;
                    }
                    assert!(i < 50, "{face} {stick} {n}: 나가지 않음");
                }
            }
        }
    }
}
/// 스틱을 위로 밀고 거는 손이 방의 문마다 나간다. 위 문은 발판에 올라 왼쪽 끝에서 나간다.
/// `at`에서 시작해 0.7초마다 `hold`장씩 누르고, 끌려 오른 뒤 점프로 놓는다. 나간 때를 돌려준다.
fn leave(room: Room, at: f32, face: f32, above: bool, hold: u32, seed: u32) -> Option<u32> {
    let mut d = Dice(seed * 7919 + 13);
    let mut l = Live::new(7);
    let r = &mut l.w.route;
    (r.room, r.ability, r.shortcut, r.reward, r.gate) = (room, true, true, true, true);
    l.w.enemies.clear();
    l.w.player.body.x = at;
    l.w.player.face = face;
    let phase = d.pick(0., 42.) as u32;
    let mut stick = up(45., face);
    for i in 0..900 {
        if i % 42 == 0 {
            stick = up(d.pick(35., 55.), face);
        }
        let p = &l.w.player;
        let landed = above && p.grounded && p.body.bottom() < 400.;
        if landed {
            l.go(vec2(face, 0.), None, Default::default());
        } else {
            let jump = i % 42 == (phase + hold + 14) % 42 && i > phase;
            let press = (i % 42 == phase).then_some(hold);
            l.go(stick, press, act(|a| a.jump = jump));
        }
        if l.w.route.room != room {
            return Some(i);
        }
    }
    None
}
#[test]
fn an_upward_hand_leaves_every_room_by_every_door() {
    use Room::*;
    for (room, at, face, above) in [
        (A, 60., 1., false),
        (A, 700., -1., true),
        (B, 60., 1., false),
        (B, 870., -1., false),
        (C, 60., 1., false),
        (C, 870., -1., false),
        (F, 60., 1., false),
        (F, 870., -1., false),
        (D, 870., -1., false),
        (D, 700., -1., true),
        (E, 870., -1., false),
    ] {
        for hold in [4, 30] {
            let mut t: Vec<_> = (0..60)
                .map(|seed| leave(room, at, face, above, hold, seed).unwrap_or(9999))
                .collect();
            t.sort();
            println!(
                "{room:?} {face} 위 문 {above} {hold}장: 가운데 {} 늦은 5% {}",
                t[30], t[57]
            );
            assert!(t[59] < 900, "{room:?} {face} {above} {hold}: {t:?}");
        }
    }
}
/// 화면의 점선은 갈고리가 실제로 지나는 길이고, 표시가 있는 데에 걸린다.
/// 방마다 땅과 줄에서, 사방으로, 떼는 틱의 길을 그대로 따라가 본다.
#[test]
fn the_hook_follows_the_dots_and_bites_the_mark() {
    let (mut dice, mut all, mut missed) = (Dice(99), 0, 0);
    for room in [Room::A, Room::B, Room::C, Room::D, Room::E, Room::F] {
        for n in 0..400 {
            let mut l = Live::new(7);
            l.w.route.room = room;
            l.w.enemies.clear();
            l.w.player.body.x = dice.pick(60., 880.);
            if n % 2 > 0 {
                l.go(up(dice.pick(50., 130.), 1.), Some(1), Default::default());
                l.idle(dice.pick(20., 90.) as u32);
            }
            let stick = up(dice.pick(0., 360.), 1.);
            l.go(stick, Some(3), Default::default());
            l.go(stick, None, Default::default());
            l.go(stick, None, Default::default());
            // 떼는 틱에 겨눈 길.
            l.go(stick, None, Default::default());
            // 스틱을 밀다 문으로 나갔으면 그 판은 끝이다.
            if l.w.route.room != room || l.w.cleared {
                continue;
            }
            let Rope::Fly { aim, .. } = l.w.line.rope else {
                // 한 틱에 닿을 만큼 가까운 데.
                continue;
            };
            all += 1;
            for t in 1..=60 {
                if let Rope::Fly { tip, age, .. } = l.w.line.rope {
                    assert!((tip - aim.shot.at(f32::from(age))).length() < 0.1);
                    assert!(f32::from(age) <= aim.time.ceil(), "{aim:?} {age}");
                } else {
                    match l.w.line.rope {
                        Rope::Stuck { at, .. } => {
                            assert!((at - aim.at).length() < 1., "{at} {aim:?}");
                        }
                        _ => {
                            assert_eq!(aim.mark, Mark::Empty, "{aim:?} {:?}", l.w.line.rope);
                            missed += 1;
                        }
                    }
                    break;
                }
                assert!(t < 60);
                l.go(Vec2::ZERO, None, Default::default());
            }
        }
    }
    println!("날린 {all}, 그 가운데 빗나간 {missed}");
    assert!(all > 1200);
}
/// 겨눈 적이 걷거나 뛰어도, 표시가 잡고 있던 그 적에 걸린다.
#[test]
fn a_marked_foe_is_caught_even_when_it_moves() {
    for vx in [-6., -2., 0., 2., 6.] {
        for (far, high) in [(120., 0.), (220., 20.), (320., 30.)] {
            let mut l = Live::new(2);
            l.w.player.body.x = 300.;
            l.w.player.face = 1.;
            l.w.enemies[0].body.x = 300. + far;
            l.w.enemies[0].body.y -= high;
            l.idle(1);
            let mut s = l.w.line.clone();
            s.stick = Vec2::ZERO;
            s.hero.ground = true;
            let aim = s.aim();
            assert_eq!(aim.mark, Mark::Crab(0), "{far} {high}");
            s.rope = Rope::Fly {
                tip: aim.shot.from,
                aim,
                age: 0,
            };
            while let Rope::Fly { tip, aim, age } = s.rope {
                s.foes[0].at.x += vx;
                s.soar(tip, aim, age);
            }
            assert!(
                matches!(s.rope, Rope::Yank { foe: 0, .. }),
                "{vx} {far} {high} {:?}",
                s.rope
            );
        }
    }
}
/// 톡은 손 높이에서 수평으로 나간다. 스틱을 놓았거나 땅에서 옆으로 밀었거나 같고, 어느 방의 어디서나 같다.
/// 떨어지는 것은 중력만큼이고, 바닥에는 떨어져 닿을 때만 걸린다.
#[test]
fn a_tap_leaves_the_hand_level_everywhere() {
    for room in [Room::A, Room::B, Room::C, Room::D, Room::E, Room::F] {
        for x in (60..=880).step_by(20) {
            for (face, stick) in [(1., 0.), (-1., 0.), (1., 0.9), (-1., 0.9)] {
                let mut l = Live::new(7);
                l.w.route.room = room;
                l.w.player.body.x = x as f32;
                l.w.player.face = face;
                l.idle(1);
                let mut s = l.w.line.clone();
                s.stick = vec2(face * stick, 0.);
                let aim = s.aim();
                let (from, hug) = (
                    s.hero.chest(),
                    (aim.at.x - s.hero.chest().x).abs() < T.climb,
                );
                if stick > 0. && hug && aim.shot.v.y < 0. {
                    // 벽에 붙어 그쪽으로 밀면 벽 위를 찾는다.
                    continue;
                }
                assert_eq!(aim.shot.v, vec2(face * T.shot, 0.), "{room:?} {x} {stick}");
                if aim.mark == Mark::Wall {
                    let fall = 0.5 * T.weight * aim.time * aim.time;
                    assert!(
                        (aim.at.y - from.y - fall).abs() < 1.,
                        "{room:?} {x} {aim:?}"
                    );
                }
            }
        }
    }
}
/// 앞의 벽에는 손 높이에서 떨어진 만큼만 아래에 걸린다. 낭떠러지 앞에서 아무 데도 안 닿으면 되돌아온다.
#[test]
fn a_tap_meets_a_wall_at_hand_height_and_comes_back_from_a_cliff() {
    for gap in [3, 5, 8, 10] {
        let mut rows = vec!["#".repeat(30)];
        rows.extend((0..10).map(|_| format!("#{}{}", ".".repeat(1 + gap), "#".repeat(28 - gap))));
        rows.push(format!("#P{}{}", ".".repeat(gap), "#".repeat(28 - gap)));
        rows.push("#".repeat(30));
        let mut s = Stage::with(&rows.join("\n"));
        s.hero.face = 1.;
        s.hero.ground = true;
        let (aim, from) = (s.aim(), s.hero.chest());
        assert_eq!(aim.mark, Mark::Wall, "{gap}");
        assert!((aim.at.x - (gap + 2) as f32 * 40.).abs() < 1. || aim.at.y > from.y + 30.);
        assert!((aim.at.y - from.y - 0.5 * T.weight * aim.time * aim.time).abs() < 1.);
    }
    // 발판 끝: 앞에도 아래에도 닿을 데가 없다.
    let mut rows = vec!["#".repeat(40)];
    rows.extend((0..14).map(|_| format!("#{}#", ".".repeat(38))));
    rows.push(format!("#..P{}#", ".".repeat(35)));
    rows.push(format!("#####{}#", ".".repeat(34)));
    rows.extend((0..20).map(|_| format!("#{}#", ".".repeat(38))));
    rows.push("#".repeat(40));
    for weight in [0, 1] {
        let mut s = Stage::with(&rows.join("\n"));
        s.hero.face = 1.;
        for _ in 0..5 {
            s.step(Default::default());
        }
        assert!(s.hero.ground);
        s.hero.at.x += weight as f32 * 20.;
        assert_eq!(s.aim().mark, Mark::Empty);
        let start = s.hero.at;
        s.step(crate::hook::Input {
            hook: true,
            ..Default::default()
        });
        let (mut far, mut back) = (0f32, 0);
        for t in 1..60 {
            s.step(Default::default());
            match s.rope {
                Rope::Fly { tip, .. } => far = far.max(tip.x - start.x),
                Rope::Idle if back == 0 && far > 0. => back = t,
                _ => {}
            }
        }
        // 다 풀린 줄이 반 초 안에 돌아오고, 몸은 그 자리다.
        assert!(far > 380. && (1..30).contains(&back), "{far} {back}");
        assert!((s.hero.at - start).length() < 1.);
    }
}
/// 땅에서 끌려가는 동안 몸은 바닥 높이 그대로고, 줄이 가팔라지기 앞에서 놓는다.
#[test]
fn a_tap_drags_level_and_lets_go_before_the_line_gets_steep() {
    for face in [1., -1.] {
        let mut l = Live::new(7);
        l.w.enemies.clear();
        l.w.player.body.x = 465. - face * 300.;
        l.w.player.face = face;
        l.idle(1);
        let floor = l.w.player.body.y;
        l.go(Vec2::ZERO, Some(4), Default::default());
        let mut steep = 0f32;
        for _ in 0..60 {
            l.idle(1);
            assert_eq!(l.w.player.body.y, floor);
            if let Rope::Stuck { at, .. } = l.w.line.rope {
                let d = (at - l.w.line.hero.chest()).abs();
                steep = steep.max(d.y.atan2(d.x).to_degrees());
            }
        }
        assert!(steep > 0. && steep < 35., "{steep}");
        println!("끌려가는 줄의 가장 가파른 각도 {steep:.0}도");
    }
}
/// 적이 있는 다섯 장면에서 적의 끝 가까이를 겨눈다. 표시가 적과 벽, 적과 적 사이를 옮겨 간 장과,
/// 그 가운데 열 장 안에 되돌아온 깜박임을 센다.
fn fickle(turn: f32) -> (u32, u32) {
    let foe = |m: Mark| match m {
        Mark::Crab(i) | Mark::Guard(i) => Some(i),
        _ => None,
    };
    let (mut moves, mut blinks, mut all) = (0, 0, 0);
    let mut dice = Dice(41);
    for scenario in [1, 2, 4, 5, 10] {
        for run in 0..120 {
            let mut l = Live::new(scenario);
            let at = l.w.enemies[dice.pick(0., l.w.enemies.len() as f32) as usize].body;
            l.w.player.body.x = (at.x + dice.pick(-330., 330.)).clamp(20., 900.);
            if run % 2 > 0 {
                l.go(up(dice.pick(45., 135.), 1.), Some(1), Default::default());
                l.idle(dice.pick(25., 60.) as u32);
            }
            l.idle(2);
            let me = l.w.line.hero.chest();
            let to = vec2(at.x + at.w * 0.5, at.y + at.h * 0.5) - me;
            let mid = (-to.y).atan2(to.x).to_degrees() + dice.pick(-22., 22.);
            let way = if dice.unit() < 0.5 { -turn } else { turn };
            let mut seen = vec![];
            for i in 0..58 {
                let deg = mid + way * (i as f32 / 60. - 0.5) + dice.pick(-1.5, 1.5);
                l.go(up(deg, 1.), (i == 0).then_some(58), Default::default());
                if !l.w.line.focus.steady() || l.w.line.focus.depth() < 0.5 {
                    continue;
                }
                seen.push(foe(l.w.line.aim().mark));
            }
            all += seen.len();
            for i in 1..seen.len() {
                if seen[i] != seen[i - 1] {
                    moves += 1;
                    let back = seen[i + 1..seen.len().min(i + 10)].contains(&seen[i - 1]);
                    blinks += u32::from(back);
                }
            }
        }
    }
    println!("적 {turn}도/초: {all}장, 옮김 {moves}, 깜박임 {blinks}");
    (moves, blinks)
}
/// 붙들기 전에는 옮김이 329·462·918·1268장, 깜박임이 147·126·100·273번이었다. 붙들면 235·363·874·1259장, 57·37·67·218번이다.
/// 나는 적도 걸리게 되자 겨눌 적이 늘어 옮김이 238·373·929·1428장이 되었고, 깜박임은 41·34·73·218번이다.
#[test]
fn a_foe_at_the_edge_does_not_flicker() {
    for (turn, most, blink) in [
        (0., 260, 70),
        (25., 390, 50),
        (90., 960, 80),
        (240., 1470, 240),
    ] {
        let (moves, blinks) = fickle(turn);
        assert!(moves <= most && blinks <= blink, "{turn}: {moves} {blinks}");
    }
}
/// 공중에서 헛쏜 뒤 언제 다시 쳐도 그 틱에 새 갈고리가 나간다. 줄이 돌아오기를 기다리지 않는다.
#[test]
fn a_miss_never_makes_the_next_shot_wait() {
    for wait in 1..=24 {
        let mut l = Live::new(7);
        l.w.player.body.x = 480.;
        l.w.player.body.y = 330.;
        l.w.player.vy = -6.;
        l.go(Vec2::ZERO, Some(1), Default::default());
        l.go(Vec2::ZERO, None, Default::default());
        for _ in 0..wait {
            l.go(up(80., 1.), None, Default::default());
        }
        l.go(up(80., 1.), Some(1), Default::default());
        l.go(up(80., 1.), None, Default::default());
        let Rope::Fly { aim, age, .. } = l.w.line.rope else {
            panic!("{wait} {:?}", l.w.line.rope);
        };
        assert!(age <= 2 && aim.shot.v.y < -30., "{wait} {age} {aim:?}");
    }
}
