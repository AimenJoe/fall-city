//! 안내마다 그것이 정말로 뜨는 상황이 있다. 앞의 줄이 늘 이겨 한 번도 안 나오는 안내를 막는다.
//! `Tell`이나 `Goal`에 줄을 더하면 아래의 `scene`과 `place`에 상황을 적기 전에는 시험이 빌드되지 않는다.
use super::*;
use crate::{
    enemy::{Enemy, Pattern, Phase},
    guide::skill,
    hook::TILE,
    input::Actions,
    open_tests::STILL,
    route::{TO_CITY, TO_HALL},
    scene::Scene,
    words::KO,
};
use macroquad::math::{vec2, Vec2};
use std::collections::BTreeSet;

type Hand = fn(&World, usize) -> Actions;
/// 놀이의 한 토막. 준비한 월드에서 `hand`대로 움직인다.
struct Case {
    w: World,
    guide: Guide,
    hand: Hand,
}
impl Case {
    fn new(w: World) -> Self {
        Self {
            w,
            guide: Guide::default(),
            hand: |_, _| STILL,
        }
    }
    fn at(scene: Scene) -> Self {
        Self::new(World::new(scene))
    }
    /// 탐험하다 `room`의 `x`에 든 때.
    fn room(room: Room, x: f32) -> Self {
        let mut c = Self::at(Scene::Explore);
        c.w.enter(room, x);
        c.guide.learned = skill::ALL;
        c
    }
    fn facing(kind: Kind, gap: f32) -> Self {
        let mut c = Self::at(Scene::Patrol);
        c.w.player.body.x = 300.;
        c.w.player.face = 1.;
        c.w.enemies = vec![Enemy::new(kind, 300. + gap)];
        c
    }
    fn knows(mut self, bits: u8) -> Self {
        self.guide.learned = bits;
        self
    }
    fn did(mut self, all: &[Move]) -> Self {
        self.w.fight.seen = all.iter().map(|&m| 1 << m as u32).sum();
        self
    }
    fn hand(mut self, hand: Hand) -> Self {
        self.hand = hand;
        self
    }
    fn x(mut self, x: f32) -> Self {
        self.w.player.body.x = x;
        self
    }
    fn with(mut self, f: impl FnOnce(&mut World)) -> Self {
        f(&mut self.w);
        self
    }
    /// 1분까지 놀며 틱마다 보여 준다. `seen`이 참이면 멈춘다.
    fn play(mut self, mut seen: impl FnMut(&Sit) -> bool) -> bool {
        for i in 0..3600 {
            self.guide.observe(&self.w);
            if seen(&Sit::new(&self.w, &self.guide)) {
                return true;
            }
            let a = (self.hand)(&self.w, i);
            self.w.heed(&a, 1. / 60., false);
            self.w.step(a, Default::default());
            self.w.line.freeze = self.w.freeze;
            self.w.events.clear();
            self.w.line.events.clear();
        }
        false
    }
}
const HIT: Actions = Actions {
    attack: true,
    ..STILL
};
fn tap(lean: Vec2, i: usize) -> Actions {
    Actions {
        hook: i == 0,
        lean,
        ..STILL
    }
}
fn once(a: Actions, i: usize) -> Actions {
    if i == 0 {
        a
    } else {
        STILL
    }
}
/// 배운 자리마다 도시의 첫 거리에 세운다. `x`는 칸.
fn street(knows: u8, x: f32) -> Case {
    Case::new(World::fresh()).knows(knows).x(x * TILE)
}
/// 그 안내가 뜨는 상황. 새 안내를 넣으면 여기에도 적는다.
fn scene(t: Tell) -> Case {
    use skill::*;
    use Tell::*;
    let grab: Hand = |_, i| once(Actions { aim: 1, ..HIT }, i);
    let throws = [Move::Launch, Move::Grip, Move::Crash];
    let spar = |n: usize| {
        let mut c = Case::at(Scene::Training).did(&throws[..n]);
        c.w.training = true;
        c
    };
    let up: Hand = |_, i| once(Actions { aim: -1, ..HIT }, i);
    match t {
        Aiming => Case::at(Scene::Explore).hand(|_, i| Actions {
            hook_held: true,
            ..tap(vec2(0.34, -0.94), i)
        }),
        Eyed => Case::facing(Kind::Patrol, 260.)
            .with(|w| w.line.hooks = 3)
            .hand(|_, i| Actions {
                hook_held: true,
                ..tap(vec2(0.98, -0.2), i)
            }),
        Fallen => Case::room(B, 440.).with(|w| w.player.hp = 1),
        TowOut => Case::facing(Kind::Boss, 260.).hand(|_, i| tap(Vec2::ZERO, i)),
        LetGo => Case::facing(Kind::Dummy, 260.).hand(|_, i| tap(vec2(0.6, -0.8), i)),
        Holding => Case::facing(Kind::Patrol, 40.).hand(grab),
        Throw => Case::facing(Kind::Patrol, 40.)
            .did(&[Move::Throw])
            .hand(grab),
        Return => Case::room(B, 440.).with(|w| w.player.hp = 1),
        Shade => Case::facing(Kind::Dummy, 40.).hand(|_, i| Actions {
            attack: i % 30 == 0,
            ..STILL
        }),
        TowIn => Case::facing(Kind::Patrol, 260.).hand(|_, i| tap(Vec2::ZERO, i)),
        Strike => Case::at(Scene::Flyer)
            .did(&[Move::Swat])
            .x(400.)
            .hand(|w, i| {
                let b = w.enemies[0].body;
                let to = vec2(b.mid(), b.y + b.h * 0.5) - w.line.hero.chest();
                // 적이 선 자리를 한 틱 보고 나서 쏜다.
                tap(to.normalize(), i.abs_diff(1))
            }),
        Leap => Case::facing(Kind::Patrol, 50.).hand(up),
        AirCombo => Case::facing(Kind::Patrol, 50.).hand(|w, i| Actions {
            jump: i > 0 && w.enemies[0].motion == Motion::Air && w.player.grounded,
            jump_held: true,
            ..once(Actions { aim: -1, ..HIT }, i)
        }),
        Dread => Case::at(Scene::Boss).with(|w| w.player.hp = 200),
        Gleam => Case::at(Scene::Patrol),
        TryLaunch => spar(0),
        TryGrip => spar(1),
        TryThrow => spar(2),
        TryTow => spar(3),
        ShotJump => Case::at(Scene::Flyer).with(|w| w.training = true),
        ShotCut => Case::at(Scene::Flyer)
            .with(|w| w.training = true)
            .hand(|_, i| Actions {
                jump: i == 0,
                ..STILL
            }),
        BossChoice => Case::room(D, 540.),
        Latch => Case::room(F, 440.),
        High => Case::at(Scene::Explore),
        Gate => Case::at(Scene::Explore).x(TO_CITY - 14.),
        EchoNow => Case::at(Scene::EchoGate).hand(belfry),
        Chime => Case::at(Scene::EchoGate).x(150.),
        LearnMove => street(0, 3.),
        LearnJump => street(MOVE, 9.),
        LearnBrick => street(MOVE | JUMP, 14.),
        LearnCut => Case::at(Scene::Explore).knows(MOVE | JUMP).x(300.),
        LearnDodge => Case::room(B, 80.).knows(MOVE | JUMP | CUT),
        LearnEcho => Case::room(B, 80.).knows(MOVE | JUMP | CUT | EVADE),
        LearnHook => street(MOVE | JUMP | CUT, 20.),
        LearnAim => street(ALL & !AIM, 50.),
        Way => Case::room(A, 300.),
    }
}
/// 고리가 찬 뒤 종을 친다.
fn belfry(w: &World, _: usize) -> Actions {
    let left = w.player.body.x > crate::route::BELL.right() + 20. || w.player.face > 0.;
    Actions {
        axis: if left { -1. } else { 0. },
        attack: !left && w.echo.ready() && w.player.attack_age.is_none(),
        ..STILL
    }
}
/// 그 목표가 놀이 중에 뜨는 상황. 멈춘 화면에만 나오는 것은 `false`를 함께 준다.
fn place(g: Goal) -> (Case, bool) {
    use Goal::*;
    let city = |rang: u32| {
        Case::at(Scene::City).knows(skill::ALL).with(|w| {
            w.route.rang = rang;
            w.route.bell = Some(0);
        })
    };
    let away = |rang| city(rang).x(TO_HALL + 200.);
    let market = || Case::room(B, 80.).with(|w| w.enemies.clear());
    let hall = |x: f32| Case::room(A, x).with(|w| w.route.shortcut = true);
    let tower = || Case::room(F, 200.);
    let up = |w: &mut World| w.player.body.y = 200.;
    let shown = !matches!(g, RangAll | NextBell | FNow);
    let c = match g {
        ToCity => Case::at(Scene::Explore).x(TO_CITY - 14.),
        ToHall => city(1).x(TO_HALL - 14.),
        RingFirst => Case::new(World::fresh()).knows(skill::ALL),
        // 첫 종을 울린 뒤에는 화살표가 갈 곳을 말한다.
        RangAll => {
            let n = World::new(Scene::City).line.bells.len();
            away((1 << n) - 1)
        }
        NextBell => away(1),
        AUpper => hall(300.).with(up),
        ABounce => hall(300.),
        ALocked => Case::room(A, 30.),
        ABelfry => Case::room(A, 300.).with(|w| w.route.ability = true),
        AMarket => Case::room(A, 300.),
        BBelfry => market().with(|w| w.route.ability = true),
        BEngine => market(),
        CDevice => Case::room(C, 80.),
        CSpring => Case::room(C, 180.).hand(|w, _| Actions {
            axis: f32::from(!w.route.ability),
            ..STILL
        }),
        CBelfry => Case::room(C, 80.).with(|w| w.route.ability = true),
        FOpen => tower().with(|w| w.route.gate = true),
        FRun => Case::at(Scene::EchoGate).hand(|w, i| Actions {
            echo: w.route.chime > 0 && w.echo.ready(),
            ..belfry(w, i)
        }),
        FWait => Case::at(Scene::EchoGate).hand(|w, _| Actions {
            axis: if w.player.face > 0. { -1. } else { 0. },
            attack: w.player.face < 0. && !w.route.rung,
            ..STILL
        }),
        // 놀이 중에는 버튼 이름을 부르는 `EchoNow`가 같은 때를 말한다.
        FNow => Case::at(Scene::EchoGate).hand(belfry),
        FLatch => Case::room(F, 440.),
        FLatchBell => tower(),
        FBellLatch => tower(),
        DUpper => Case::room(D, 100.).with(up),
        DBack => Case::room(D, 600.).with(|w| (w.route.boss, w.enemies) = (true, vec![])),
        DBounce => Case::room(D, 100.),
        ELit => Case::room(E, 400.).with(|w| w.route.reward = true),
        EChoice => Case::room(E, 400.),
        LabSpring => Case::at(Scene::Shaft).knows(skill::ALL),
        Drill => Case::at(Scene::Footwork).knows(skill::ALL),
    };
    (c, shown)
}
/// 화면에 나올 안내와 빛날 버튼.
pub fn told(w: &World, guide: &Guide, t: &Words, hand: usize) -> (Say, Option<usize>) {
    let s = Sit::new(w, guide);
    Tell::pick(&s).map_or(("", None), |k| (k.say(&s, t, hand), k.key()))
}
#[test]
fn every_hint_has_its_moment() {
    let lost: Vec<_> = Tell::ALL
        .iter()
        .filter(|&&t| !scene(t).play(|s| Tell::pick(s) == Some(t)))
        .collect();
    assert!(lost.is_empty(), "다른 안내에 늘 가려 안 나온다: {lost:?}");
}
#[test]
fn every_goal_has_its_moment() {
    let lost: Vec<_> = Goal::ALL
        .iter()
        .filter(|&&g| {
            let (case, shown) = place(g);
            !case.play(|s| {
                let on = goal(s.w, &KO) == Tell::pick(s).map_or("", |t| t.say(s, &KO, 0));
                Goal::pick(s.w) == Some(g) && (on || !shown)
            })
        })
        .collect();
    assert!(lost.is_empty(), "다른 안내에 늘 가려 안 나온다: {lost:?}");
}
/// 표에 적은 안내의 글은 하나도 빠짐없이 언젠가 화면에 나온다. 부르는 곳이 없는 글이 남지 않는다.
#[test]
fn every_word_of_the_hints_is_said() {
    let mut said = BTreeSet::new();
    for &t in Tell::ALL {
        scene(t).play(|s| {
            let on = Tell::pick(s) == Some(t);
            if on {
                said.extend((0..3).map(|hand| t.say(s, &KO, hand)));
            }
            on
        });
    }
    for &g in Goal::ALL {
        place(g).0.play(|s| {
            said.insert(goal(s.w, &KO));
            Goal::pick(s.w) == Some(g)
        });
    }
    let all = super::super::signs::tests::hints(&KO);
    let left: Vec<_> = all.iter().filter(|s| !said.contains(*s)).collect();
    assert!(left.is_empty(), "{left:?}");
}
/// 어느 안내든 그 상황에서 눈에 들어올 만큼은 이어서 보인다. 상황이 그보다 짧은 줄은 `Stay::Read`여야 한다.
#[test]
fn every_hint_stays_long_enough_to_see() {
    use super::super::signs::Reader;
    let mut short = vec![];
    for &t in Tell::ALL {
        let (mut r, mut most, mut run, mut n) = (Reader::default(), 0, 0, 0);
        scene(t).play(|s| {
            r.hear(s, &KO, 0, 1, 1. / 60.);
            let on = !r.hint.0.is_empty() && r.hint.0 == t.say(s, &KO, 0);
            run = if on { run + 1 } else { 0 };
            most = most.max(run);
            n += 1;
            n > 1800
        });
        if most < LEAST {
            short.push((t, most));
        }
        if t.stay() == Stay::Read {
            assert!(most >= 88, "{t:?} {most}");
        }
    }
    assert!(short.is_empty(), "읽기 전에 사라진다: {short:?}");
}
/// 0.5초. 무슨 말인지는 몰라도 어느 버튼이 빛났는지는 보인다.
const LEAST: usize = 30;
/// 큰 적에게 처음 끌려가는 동안에는 공격하라는 말만 있고, 회피하라는 별은 뜨지 않는다.
#[test]
fn the_star_waits_while_a_first_tow_tells_to_cut() {
    use crate::cue::{beckons, glint};
    for known in [false, true] {
        let mut c = Case::facing(Kind::Boss, 200.).hand(|_, i| tap(Vec2::ZERO, i));
        if known {
            c = c.did(&[Move::Pierce]);
        }
        // 휘두르기 바로 앞에 건다.
        let e = &mut c.w.enemies[0];
        (e.pattern, e.phase, e.age) = (Pattern::Double, Phase::Tell, 0);
        let mut met = 0;
        c.play(|s| {
            let w = s.w;
            let e = &w.enemies[0];
            if s.towed() && glint(e, w.player.body, w.route.ground(&w.line.map)).is_some() {
                met += 1;
                assert_eq!(beckons(w, 0).is_some(), known);
            }
            w.ticks > 200
        });
        assert!(met > 0, "{known}");
    }
}
/// 겨눈 적이 크든 작든, 아직 안 해 본 공격을 걸기 전에 알린다.
#[test]
fn a_foe_in_the_sight_is_told_before_the_shot() {
    for (kind, skill) in [(Kind::Patrol, Move::Swat), (Kind::Boss, Move::Pierce)] {
        for known in [false, true] {
            let mut c = Case::facing(kind, 260.)
                .with(|w| w.line.hooks = 3)
                .hand(|_, i| Actions {
                    hook_held: true,
                    ..tap(vec2(1., 0.), i)
                });
            if known {
                c = c.did(&[skill]);
            }
            let told = c.play(|s| Tell::pick(s) == Some(Tell::Eyed));
            assert_eq!(told, !known, "{kind:?}");
        }
    }
}
/// 문 앞에 서면 어느 쪽에서든 들어가는 법을 알린다. 스쳐 지나갈 때는 띄우지 않는다.
#[test]
fn both_gates_say_how_to_go_through() {
    for (goal, text) in [(Goal::ToCity, KO.to_city), (Goal::ToHall, KO.to_hall)] {
        let (case, _) = place(goal);
        assert!(case.play(|s| {
            let t = Tell::pick(s);
            t.is_some_and(|t| (t, t.say(s, &KO, 0), t.key()) == (Tell::Gate, text, Some(5)))
        }));
    }
}
