//! 안내마다 그것이 정말로 뜨는 상황이 있다. 앞의 줄이 늘 이겨 한 번도 안 나오는 안내를 막는다.
//! `Tell`이나 `Goal`에 줄을 더하면 아래의 `scene`과 `place`에 상황을 적기 전에는 시험이 빌드되지 않는다.
use super::*;
use crate::{
    enemy::Enemy,
    guide::skill,
    hook::TILE,
    input::Actions,
    open_tests::STILL,
    route::{TO_CITY, TO_HALL},
    scene::Scene,
    station::Chapter,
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
        TowOut => Case::facing(Kind::Boss, 400.)
            .with(|w| w.line.hooks = 3)
            .hand(aimed),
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
        TowIn => Case::facing(Kind::Patrol, 260.)
            .with(|w| w.line.hooks = 3)
            .hand(aimed),
        // 톡 쏘아 손에 잡힌 적을 던지면, 저만치 떨어진 적에게 다시 해 보라고 한다.
        Retry => Case::facing(Kind::Patrol, 260.)
            .with(|w| w.enemies[0].hp = 9)
            .hand(|w, i| Actions {
                attack: w.holding() && i % 30 == 0,
                ..tap(Vec2::ZERO, i)
            }),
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
        LearnHook => street(MOVE | JUMP | CUT, 24.),
        LearnAim => street(ALL & !AIM, 50.),
        Way => Case::room(A, 300.),
    }
}
/// 반듯이 겨누다 놓는다.
fn aimed(_: &World, i: usize) -> Actions {
    Actions {
        hook_held: i < 45,
        ..tap(vec2(1., 0.), i)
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
/// 문지기를 이기고 아직 도시에 나가 보지 않았다.
fn freed(w: &mut World) {
    w.route.boss = true;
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
        CityOut => Case::room(A, 140.).with(freed),
        CityBack => market().with(freed),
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
        DGuard => Case::room(D, 100.).with(|w| w.route.chapter = Chapter::Echo),
        DUpper => Case::room(D, 100.).with(up),
        DBack => Case::room(D, 600.).with(|w| (w.route.boss, w.enemies) = (true, vec![])),
        DBounce => Case::room(D, 100.),
        ELit => Case::room(E, 400.).with(|w| w.route.reward = true),
        ERelease => Case::room(E, 100.).with(|w| {
            let left = Actions { axis: -1., ..STILL };
            for _ in 0..3 {
                w.step(left, Default::default());
            }
            assert!(w.route.reward);
        }),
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
/// 위를 누르고 있어도 같은 거리에서 신고를 듣는다.
#[test]
fn a_held_thumb_hears_naru_out() {
    use crate::station::FILED;
    let mut w = crate::opening::dragged();
    let mut g = Guide::default();
    let mut broadcast = 0;
    let up = Actions {
        vertical: -1,
        ..STILL
    };
    for tick in 0..FILED + 30 {
        if w.awaiting_report() {
            w.finish_report();
        }
        w.heed(&up, 1. / 60., false);
        w.step(up, Default::default());
        assert_eq!(w.route.room, City);
        assert_eq!(
            w.line.map.get(crate::hook::Cell(23, 53)).blocks(),
            tick + 1 < FILED - crate::station::HEARD
        );
        g.observe(&w);
        assert!(!w.telling() || g.depth(1.) == 0.);

        let line = station_hint(&w, &g, &KO, 0, false).map(|h| h.0);
        // 줄이 잘리고 집이 떨어지기 시작할 때까지는 아무 글도 가리지 않는다.
        if w.awaiting_report() {
            continue;
        } else if tick + 1 < crate::opening::CUT + 16 || w.telling() && w.route.news <= 175 {
            assert!(line.is_none());
        } else if w.telling() {
            assert_eq!(line, Some(KO.thread[0]));
            broadcast += 1;
        }
    }
    assert_eq!(w.route.room, City);
    assert!(broadcast >= 80);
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
    // 문지기가 길을 막는 동안에는 닫힌 윗길로 보내지 않고, 문지기가 선택이라고도 하지 않는다.
    use crate::station::Chapter as Ch;
    for (x, y) in [
        (100., 432.),
        (100., 200.),
        (540., 432.),
        (600., 200.),
        (700., 432.),
    ] {
        let mut c = Case::room(D, x).with(|w| w.route.chapter = Ch::Echo);
        c.w.player.body.y = y;
        let line = told(&c.w, &c.guide, &KO, 0).0;
        assert!(
            [KO.d_guard, KO.boss_fight].contains(&line),
            "{x} {y} {line}"
        );
        said.insert(line);
    }
    // 첫 장면. 보는 말이 차례로 나오고, 줄을 쥐면 당기는 법이 장치마다 나온다.
    let mut w = World::story();
    let guide = Guide::default();
    for _ in 0..1200 {
        let Some(o) = w.opening() else { break };
        let axis = match o.beat {
            crate::opening::Beat::Pull if o.age >= o.dan_left + 15 => -1.,
            crate::opening::Beat::Scarf if o.age > 160 => 1.,
            _ => 0.,
        };
        for (h, pull_hint) in KO.learn_pull.into_iter().enumerate() {
            for hide in [false, true] {
                let hint = station_hint(&w, &guide, &KO, h, hide).map(|v| v.0);
                if o.beat == crate::opening::Beat::Pull {
                    let expected = if o.age < o.dan_left {
                        KO.opening[0]
                    } else if o.pull > 0. {
                        KO.opening[1]
                    } else if o.age < o.dan_left + 12 {
                        ""
                    } else {
                        pull_hint
                    };
                    assert_eq!(hint, Some(expected));
                    if o.age == 0 {
                        assert_eq!(o.still, 0);
                    }
                }
                said.extend(hint);
            }
        }
        said.insert(goal(&w, &KO));
        if o.beat == crate::opening::Beat::Scarf && o.age == 160 {
            w.stand(vec2(514., 1680.));
        }
        w.step(
            Actions {
                axis,
                use_near: w.nearby().filter(|t| *t == crate::opening::Target::Grab),
                ..STILL
            },
            Default::default(),
        );
    }
    assert!(w.opening().is_none() && w.player.grounded);
    let mut guide = Guide::default();
    // 분리된 방에서만 신고 요약을 HUD로 표시한다. 연속 도시의 신고는 위 시험과 대화창 시험에서 다룬다.
    w.route.continuous = false;
    guide.learned = skill::BASIC;
    for (i, (room, chapter, news)) in [
        (City, Ch::Filed, 140),
        (City, Ch::Filed, 70),
        (City, Ch::Filed, 0),
        (A, Ch::Filed, 0),
        (B, Ch::Dodge, 180),
        (C, Ch::Echo, 180),
        (D, Ch::Hook, 180),
    ]
    .into_iter()
    .enumerate()
    {
        w.route.chapter = chapter;
        w.route.room = room;
        w.route.news = news;
        w.route.slipped = true;
        let (line, key) = station_hint(&w, &guide, &KO, 0, false).unwrap();
        let i = i + 3;
        assert_eq!(line, KO.station[i]);
        assert!(key.is_none_or(|k| chapter.permits(k)));
        said.insert(line);
        if i < 5 {
            assert_eq!(station_hint(&w, &guide, &KO, 0, true).unwrap().0, line);
        }
    }
    // 시장의 증기 앞. 조작 안내를 꺼도 지나는 법은 남는다.
    w.route.chapter = Ch::Dodge;
    w.route.room = B;
    w.route.slipped = false;
    for (h, say) in KO.learn_slip.into_iter().enumerate() {
        for (hide, key) in [(false, Some(2)), (true, None)] {
            let now = station_hint(&w, &guide, &KO, h, hide).unwrap();
            assert_eq!(now, (say, key));
            said.insert(now.0);
        }
    }
    w.route.room = City;
    w.route.continuous = true;
    w.route.ability = true;
    for (i, (ch, x, news)) in [
        (Ch::Filed, 220., 210),
        (Ch::Filed, 1050., 0),
        (Ch::Dodge, 1300., 90),
        (Ch::Dodge, 1600., 0),
        (Ch::Echo, 2000., 0),
        (Ch::Echo, 2390., 0),
        (Ch::Echo, 2550., 0),
        (Ch::Echo, 2750., 0),
        (Ch::Hook, 3000., 80),
        (Ch::Dodge, 1700., 0),
        (Ch::Dodge, 1100., 0),
        (Ch::Dodge, 1410., 0),
    ]
    .into_iter()
    .enumerate()
    {
        w.route.chapter = ch;
        w.route.slipped = i >= 3;
        w.player.body.y = 2112.;
        w.route.bell = (i >= 9).then_some(11);
        w.route.shortcut = i == 11;
        w.route.gate = (6..9).contains(&i);
        w.route.lent = true;
        w.player.body.x = x;
        w.route.news = news;
        if i == 9 {
            // 거점 도착 알림에 모루의 말을 겹치지 않는다. 목표는 지도와 일기에만 남는다.
            assert_eq!(station_hint(&w, &guide, &KO, 0, true), Some(("", None)));
            assert_eq!(goal(&w, &KO), KO.thread[9]);
            said.insert(KO.thread[9]);
            continue;
        }
        let line = station_hint(&w, &guide, &KO, 0, true).map_or_else(|| goal(&w, &KO), |v| v.0);
        assert_eq!(line, if i == 2 { KO.counter[9] } else { KO.thread[i] });
        said.insert(line);
    }
    w.player.body.x = 1080.;
    w.route.finds.transfer = true;
    let stub = station_hint(&w, &guide, &KO, 0, true).unwrap().0;
    assert_eq!(stub, KO.thread[14]);
    said.insert(stub);
    w.route.finds.transfer = false;
    // 신호소 발판 위. 위로 밀며 베라는 말이 장치마다 나온다. 바닥에서는 올라가라고 한다.
    w.route.chapter = Ch::Dodge;
    (w.route.slipped, w.route.bell, w.route.shortcut) = (true, Some(11), false);
    w.player.body.x = 1080.;
    let y = std::mem::replace(&mut w.player.body.y, 52. * 40. - w.player.body.h);
    for (h, say) in KO.learn_knot.into_iter().enumerate() {
        let now = station_hint(&w, &guide, &KO, h, false).unwrap();
        assert_eq!(now, (say, Some(0)));
        said.insert(say);
    }
    let quiet = station_hint(&w, &guide, &KO, 0, true);
    assert_eq!(quiet, Some((KO.thread[10], None)));
    w.route.finds.ticket = true;
    w.route.shortcut = true;
    assert_eq!(goal(&w, &KO), KO.thread[10]);
    assert_eq!(
        station_hint(&w, &guide, &KO, 0, false),
        Some((KO.learn_knot[0], Some(0)))
    );
    w.route.finds.transfer = true;
    assert_eq!(
        station_hint(&w, &guide, &KO, 0, false),
        Some((KO.thread[14], None))
    );
    w.route.finds.transfer = false;
    w.route.finds.ticket = false;
    w.route.shortcut = false;
    w.player.body.y = y;
    let low = station_hint(&w, &guide, &KO, 0, false);
    assert_eq!(low, Some((KO.thread[10], Some(1))));
    // 갈고리를 빌리는 자리. 기둥이 보이면 쏘는 법을, 안내를 껐으면 올의 말을 남긴다.
    w.route.chapter = Ch::Echo;
    w.route.gate = true;
    for (lent, news, line) in [(false, 0, KO.meet[1]), (true, 100, KO.thread[13])] {
        w.route.returning = lent;
        (w.route.lent, w.route.news, w.player.body.x) = (lent, news, 2450.);
        assert_eq!(station_hint(&w, &guide, &KO, 0, true), Some((line, None)));
        said.insert(line);
    }
    (w.route.lent, w.route.news) = (false, 0);
    for (h, say) in KO.learn_hook.into_iter().enumerate() {
        assert_eq!(
            station_hint(&w, &guide, &KO, h, false),
            Some((say, Some(4)))
        );
    }
    {
        use crate::opening::{Claim, Target};
        let mut w = World::arrival();
        w.stand(vec2(228., 2160.));
        w.player.grounded = true;
        w.step(
            Actions {
                use_near: Some(Target::Guest),
                ..Default::default()
            },
            Default::default(),
        );
        assert_eq!(
            station_hint(&w, &guide, &KO, 0, true).unwrap().0,
            KO.meet[0]
        );
        w.route.opening.claim = Claim::Asked;
        w.stand(vec2(crate::opening::GUEST + 132., 2160.));
        w.route.opening.still = 60;
        said.insert(station_hint(&w, &guide, &KO, 0, true).unwrap().0);
        w.stand(vec2(crate::opening::BASKET, crate::opening::DOCK));
        w.player.grounded = true;
        let line = station_hint(&w, &guide, &KO, 0, true).unwrap().0;
        said.insert(line);
        said.insert(super::touch_hint(Target::Basket, &KO, line));
        w.step(
            Actions {
                use_near: Some(Target::Basket),
                ..Default::default()
            },
            Default::default(),
        );
        assert_eq!(w.route.opening.claim, Claim::Paired);
        said.insert(station_hint(&w, &guide, &KO, 0, true).unwrap().0);
        w.route.opening.age = 60;
        w.stand(vec2(630., 1680.));
        let line = station_hint(&w, &guide, &KO, 0, true).unwrap().0;
        assert_eq!(line, KO.opening[2]);
        said.insert(line);
        w.route.opening.age = 180;
        w.stand(vec2(228., 2160.));
        w.player.grounded = true;
        said.insert(station_hint(&w, &guide, &KO, 0, true).unwrap().0);
        said.insert(super::use_label(Target::Return, &KO));
        said.insert(
            super::super::journal::Book::of(&w).note(super::super::journal::Entry::Pair, &KO),
        );
    }
    // 빈 승강장의 안내는 멈춰 선 뒤에만 보인다.
    let mut w = World::arrival();
    assert!(station_hint(&w, &guide, &KO, 0, false).is_none());
    w.route.opening.still = 150;
    w.player.body.y = 1632.;
    for h in 0..3 {
        let line = KO.walk_back;
        assert_eq!(station_hint(&w, &guide, &KO, h, false), Some((line, None)));
        said.insert(line);
    }
    for (i, (ch, gate, ability, x, y)) in [
        (Ch::Echo, false, false, 1980., 2112.),
        (Ch::Echo, true, false, 2390., 2112.),
        (Ch::Hook, true, true, 326., 2792.),
        (Ch::Hook, true, false, 74., 2112.),
    ]
    .into_iter()
    .enumerate()
    {
        (w.route.chapter, w.route.gate, w.route.ability, w.route.news) = (ch, gate, ability, 180);
        (w.player.body.x, w.player.body.y) = (x, y);
        let line = station_hint(&w, &guide, &KO, 0, false).unwrap().0;
        assert_eq!(line, KO.return_device[i]);
        said.insert(line);
    }
    w.route.ability = false;
    w.route.boss = true;
    w.route.finds.drained = true;
    w.player.grounded = true;
    w.route.news = 0;
    for (i, (chapter, x, y)) in [
        (Ch::Search, 180., 2112.),
        (Ch::Filed, 1300., 2112.),
        (Ch::Hook, 326., 2792.),
        (Ch::Search, 390., 2112.),
        (Ch::Search, 104., 2112.),
        (Ch::Search, 490., 2112.),
    ]
    .into_iter()
    .enumerate()
    {
        w.route.chapter = chapter;
        (w.player.body.x, w.player.body.y) = (x, y);
        let line = station_hint(&w, &guide, &KO, 0, true).unwrap().0;
        assert_eq!(line, KO.meet[i]);
        if i < 3 {
            w.player.grounded = true;
            let target = w.nearby().expect("guest, mechanic or device");
            said.insert(super::use_label(target, &KO));
            said.insert(super::touch_hint(target, &KO, line));
        }
        said.insert(line);
    }
    let mut w = World::story();
    w.route.chapter = Ch::Dodge;
    w.route.slipped = true;
    w.route.bell = Some(11);
    w.player.grounded = true;
    for (i, (x, y)) in [
        (1280., 2280.),
        (crate::station::PRESS.x, crate::station::PRESS.y),
        (crate::station::PRESS.x, crate::station::PRESS.y),
        (crate::station::PRESS.x, crate::station::PRESS.y),
        (1200., 1960.),
        (1200., 1960.),
        (1200., 1960.),
        (2000., 2000.),
        (2150., 2160.),
        (1290., 2160.),
        (3000., 2160.),
        (1100., 2080.),
    ]
    .into_iter()
    .enumerate()
    {
        w.route.finds.ticket = matches!(i, 2 | 3 | 6 | 11);
        w.route.finds.chart = matches!(i, 3 | 5 | 6 | 11);
        w.route.finds.ledger = false;
        w.route.finds.fold = false;
        w.route.boss = i == 10;
        w.route.chapter = if i == 10 { Ch::Hook } else { Ch::Dodge };
        w.stand(macroquad::math::vec2(x, y));
        if matches!(i, 7 | 8) {
            let target = w.nearby().unwrap();
            let label = station_hint(&w, &guide, &KO, 0, false).unwrap().0;
            said.extend([
                label,
                super::use_label(target, &KO),
                super::touch_hint(target, &KO, label),
            ]);
            w.engage(Actions {
                use_near: Some(target),
                ..STILL
            });
            w.milestone();
            assert!(!w.route.shortcut);
        }
        let line = station_hint(&w, &guide, &KO, 0, false).unwrap().0;
        assert_eq!(line, KO.paths[i]);
        if i == 1 {
            let target = w.nearby().expect("press");
            said.insert(super::use_label(target, &KO));
            said.insert(super::touch_hint(target, &KO, line));
        }
        said.insert(line);
    }

    w.route.boss = true;
    w.route.chapter = Ch::Hook;
    for (i, (x, y)) in [
        (1400., 2160.),
        (1290., 2280.),
        (1000., 2720.),
        (760., 2800.),
    ]
    .into_iter()
    .enumerate()
    {
        w.route.finds.drained = i == 3;
        w.stand(macroquad::math::vec2(x, y));
        w.player.grounded = true;
        let line = station_hint(&w, &guide, &KO, 0, false).unwrap().0;
        assert_eq!(line, KO.sluice[i]);
        said.insert(line);
    }
    use crate::station::east::East;
    w.route.ability = true;
    for (i, (state, x, y)) in [
        (East::Down, 570., 2800.),
        (East::Down, 730., 2800.),
        (East::Down, 730., 2800.),
        (East::Down, 730., 2800.),
        (East::Lit, 730., 2800.),
        (East::Bag, 730., 2800.),
        (East::Bag, 460., 2840.),
        (East::Sent, 460., 2840.),
        (East::Lit, 580., 2800.),
    ]
    .into_iter()
    .enumerate()
    {
        w.route.finds.east = state;
        w.route.service.pull = u8::from(i == 2);
        w.route.service.latch = u8::from(i == 3);
        w.route.service.motion = u8::from(i == 7);
        w.stand(macroquad::math::vec2(x, y));
        let line = station_hint(&w, &guide, &KO, 0, false).unwrap().0;
        assert_eq!(line, KO.east[i]);
        said.insert(line);
        if let Some(target) = w.nearby() {
            said.insert(super::use_label(target, &KO));
            said.insert(super::touch_hint(target, &KO, line));
        }
    }
    // 신고 창에서 길잡이가 하는 말은 안내 자리에 나오지 않는다.
    said.extend(KO.asked);
    let mut w = World::story();
    w.route.chapter = Ch::Echo;
    w.route.gate = true;
    w.route.lent = false;
    assert_eq!(goal(&w, &KO), KO.counter[10]);
    said.insert(goal(&w, &KO));
    said.extend(super::super::dialogue::dialogue_words(&KO));
    let mut door = World::new(crate::scene::Scene::Explore);
    door.player.body.x = crate::route::TO_CITY - 14.;
    crate::open_tests::run(&mut door, crate::open_tests::STILL, 3);
    said.insert(super::use_label(door.nearby().expect("door"), &KO));
    {
        use crate::opening::{Beat, Target};
        let mut w = World::arrival();
        w.stand(vec2(100., 2160.));
        w.player.grounded = true;
        w.player.vy = 0.;
        let mut check = |w: &World, expected: Target| {
            let target = w.nearby().unwrap();
            assert_eq!(target, expected);
            said.insert(super::use_label(target, &KO));
            said.insert(station_hint(w, &guide, &KO, 0, false).unwrap().0);
        };
        check(&w, Target::Lift);
        w.step(
            Actions {
                use_near: Some(Target::Lift),
                ..STILL
            },
            Default::default(),
        );
        for _ in 1..120 {
            w.step(STILL, Default::default());
        }
        check(&w, Target::Lower);
        w = World::story();
        w.route.opening.beat = Beat::Scarf;
        w.player.grounded = true;
        w.stand(vec2(540., 1680.));
        check(&w, Target::Grab);
        w.route.chapter = Ch::Filed;
        w.route.news = crate::station::HEARD + 1;
        w.stand(vec2(220., 2160.));
        check(&w, Target::Report);
        said.insert(goal(&w, &KO));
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
/// 화면의 말은 지난 일을 시키지 않고, 맞는다는 신호와 다투지 않는다.
/// 적이 어느 때에 있든 걸어 보고, 공격은 누르지 않는다.
#[test]
fn no_words_outlive_their_moment_or_argue_with_the_star() {
    use super::super::signs::Reader;
    use crate::cue::{dread, glint};
    let (mut starred, mut hurt, mut held, mut again) = (0, 0, 0, 0);
    for (kind, gap) in [
        (Kind::Boss, 140.),
        (Kind::Boss, 200.),
        (Kind::Boss, 300.),
        (Kind::Patrol, 200.),
    ] {
        for wait in (0..480).step_by(6) {
            // 톡 쏘기와 눌러 겨누기.
            for hold in [0, 30] {
                let mut c = Case::facing(kind, gap).with(|w| w.line.hooks = 3);
                for _ in 0..wait {
                    // 적만 제 차례를 산다. 나는 처음 자리에서 다치지 않는다.
                    let (me, ground) = (c.w.player.body, c.w.route.ground(&c.w.line.map));
                    let e = &mut c.w.enemies[0];
                    let x = e.body.x;
                    e.tick(me, ground);
                    e.body.x = x;
                }
                let (mut r, mut n) = (Reader::default(), 0);
                for i in 0..400 {
                    c.guide.observe(&c.w);
                    let s = Sit::new(&c.w, &c.guide);
                    r.hear(&s, &KO, 0, 1, 1. / 60.);
                    let w = &c.w;
                    let ours = r.hint.0 == KO.try_tow;
                    let star = |e: &Enemy| {
                        dread(e).is_some()
                            || glint(e, w.player.body, w.route.ground(&w.line.map)).is_some()
                    };
                    if s.towed() && w.enemies.iter().any(star) {
                        starred += 1;
                        assert!(
                            !ours,
                            "별이 떴는데 치라고 한다: {kind:?} {gap} {wait} {hold} {i}"
                        );
                    }
                    let winds = |e: &Enemy| e.parries() || dread(e).is_some();
                    let near = |e: &Enemy| (e.body.mid() - w.player.body.mid()).abs() < 320.;
                    if w.enemies.iter().any(|e| winds(e) && near(e)) {
                        assert!(
                            !ours,
                            "치려 드는데 권한다: {kind:?} {gap} {wait} {hold} {i}"
                        );
                    }
                    if w.player.hurt > 0 {
                        hurt += 1;
                        assert!(
                            !ours,
                            "맞은 뒤에도 남는다: {kind:?} {gap} {wait} {hold} {i}"
                        );
                    }
                    if w.holding() {
                        held += 1;
                        assert!(!ours, "이미 들었다: {kind:?} {gap} {wait} {hold} {i}");
                    }
                    let free = matches!(w.line.rope, Rope::Idle);
                    n += u32::from(ours && free && i > hold + 40);
                    let a = Actions {
                        hook: i == 0,
                        hook_held: i < hold,
                        lean: if i <= hold { vec2(1., 0.) } else { Vec2::ZERO },
                        axis: if i > hold + 30 { -1. } else { 0. },
                        ..STILL
                    };
                    c.w.heed(&a, 1. / 60., false);
                    c.w.step(a, Default::default());
                    c.w.line.freeze = c.w.freeze;
                    c.w.events.clear();
                    c.w.line.events.clear();
                }
                again += u32::from(n > 30);
            }
        }
    }
    assert!(
        starred > 0 && hurt > 0 && held > 0 && again > 0,
        "{starred} {hurt} {held} {again}"
    );
}
/// 점프로 줄을 세 번 놓아 보면 놓는 법을 그만 알리고, 다시 하기로 새 월드가 와도 잊지 않는다.
#[test]
fn letting_go_is_told_until_done_three_times() {
    let up = vec2(0.6, -0.8);
    let mut c = Case::facing(Kind::Dummy, 260.);
    for n in 0..5 {
        let old = std::mem::take(&mut c.guide);
        c = Case::facing(Kind::Dummy, 260.);
        c.guide = old;
        c.guide.restart();
        let mut told = false;
        for i in 0..90 {
            c.guide.observe(&c.w);
            told |= Tell::pick(&Sit::new(&c.w, &c.guide)) == Some(Tell::LetGo);
            let hung = c.w.line.hanging();
            let a = Actions {
                jump: hung && i > 30,
                ..tap(up, i)
            };
            c.w.step(a, Default::default());
            c.w.line.freeze = c.w.freeze;
        }
        assert_eq!(told, n < 3, "{n}");
    }
    assert!(c.guide.knows(skill::DROP));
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
/// 문지기가 가시 고리를 준비하다 쓰러져도 피하라는 글이 남아 갈 곳을 가리지 않는다.
#[test]
fn a_fallen_gatekeeper_leaves_no_warning() {
    for chapter in [Chapter::Echo, Chapter::Hook] {
        // 준비하는 틱마다 그때 쓰러뜨려 본다.
        for nth in 1..=30 {
            let Case {
                mut w, mut guide, ..
            } = Case::room(D, 140.).with(|w| w.route.chapter = chapter);
            let mut step = |w: &mut World| {
                w.player.hp = 6;
                w.step(STILL, Default::default());
                guide.observe(w);
                told(w, &guide, &KO, 0).0
            };
            let mut warned = 0;
            for _ in 0..60 * 60 {
                warned += i32::from(step(&mut w) == KO.dread);
                if warned == nth {
                    break;
                }
            }
            assert_eq!(warned, nth);
            w.enemies.iter_mut().for_each(|e| e.hp = 0);
            let said: Vec<_> = (0..240).map(|_| step(&mut w)).collect();
            assert!(!said.contains(&KO.dread), "{chapter:?} {nth}");
            assert_eq!(said.last(), Some(&KO.d_bounce));
        }
    }
}
/// 갈고리를 얻은 문지기 방에서 도시로 나갈 때까지, 안내만 따라가면 끊기지 않고 도시에 선다.
#[test]
fn the_hints_lead_from_the_gatekeeper_to_the_city() {
    let play = |learned: u8| {
        let mut w = World::fresh();
        w.step(STILL, Default::default());
        w.route.chapter = Chapter::Echo;
        w.route.ability = true;
        w.enter(D, 100.);
        w.enemies.iter_mut().for_each(|e| e.hp = 0);
        let mut g = Guide::default();
        g.learned = learned;
        let (mut said, mut read) = (vec![], 0);
        for i in 0..900 {
            let x = w.player.body.mid();
            let a = match w.route.room {
                // 갈고리 안내를 읽고 윗길로 나간다.
                D if i < 300 => STILL,
                D => Actions { axis: -1., ..STILL },
                A if i < 700 => STILL,
                A if x < TO_CITY - 8. => Actions { axis: 1., ..STILL },
                A => Actions {
                    vertical: -1,
                    ..STILL
                },
                _ => return (said, read),
            };
            if i == 300 {
                w.stand(vec2(300., 290.));
            }
            w.heed(&a, 1. / 60., false);
            w.step(a, Default::default());
            w.events.clear();
            g.observe(&w);
            let line = station_hint(&w, &g, &KO, 0, false)
                .unwrap_or_else(|| told(&w, &g, &KO, 0))
                .0;
            if w.route.room == A {
                read += i32::from(line == KO.city_out);
                // 회랑에서는 처음부터 끝까지 도시 이야기만 한다.
                assert!([KO.city_out, KO.to_city].contains(&line), "{i} {line}");
            }
            if said.last() != Some(&line) {
                said.push(line);
            }
        }
        panic!("도시에 나가지 못했다 {said:?}");
    };
    for learned in [skill::BASIC, skill::ALL & !skill::AIM, skill::ALL] {
        let (said, read) = play(learned);
        assert!(read > 300, "{read}");
        for line in [KO.station[9], KO.d_upper, KO.city_out, KO.to_city] {
            assert!(said.contains(&line), "{line} {said:?}");
        }
    }
    // 다른 방으로 가 버려도, 전망대에 먼저 올라도 회랑으로 돌아가라고 한다. 다녀온 뒤에는 방마다 하던 말로 돌아간다.
    for (room, x) in [(B, 80.), (C, 400.), (F, 200.), (E, 400.)] {
        let mut c = Case::room(room, x).with(freed);
        c.w.route.ability = true;
        c.w.route.gate = true;
        c.w.enemies.clear();
        assert_eq!(goal(&c.w, &KO), KO.city_back, "{room:?}");
        c.w.route.rang = 1;
        assert_ne!(goal(&c.w, &KO), KO.city_back, "{room:?}");
    }
}

#[test]
fn first_signals_take_the_route_line_only_during_danger() {
    let mut w = World::story();
    w.route.chapter = Chapter::Echo;
    w.route.shortcut = true;
    w.route.slipped = true;
    w.route.bell = Some(11);
    let read = |w: &World, hide| station_hint(w, &Guide::default(), &KO, 0, hide);
    for (gate, x, line) in [(false, 2240., KO.gleam), (true, 2980., KO.dread)] {
        w.route.gate = gate;
        w.route.lent = gate;
        w.route.news = 0;
        w.station();
        w.stand(vec2(x, 2160.));
        for _ in 0..6 {
            w.step(STILL, Default::default());
        }
        assert_eq!(read(&w, false), Some((line, Some(2))));
        assert_ne!(read(&w, true).map(|h| h.0), Some(line));
        w.enemies.iter_mut().for_each(|e| e.hp = 0);
        assert_ne!(read(&w, false).map(|h| h.0), Some(line));
    }
}

#[test]
fn ol_only_speaks_on_the_actual_return() {
    let speaks = |w: &World| {
        station_hint(w, &Guide::default(), &KO, 0, true).is_some_and(|(s, _)| s == KO.thread[13])
    };
    for loan in [false, true] {
        let mut w = World::story();
        w.route.chapter = Chapter::Echo;
        w.route.ability = loan;
        w.route.shortcut = true;
        w.route.gate = loan;
        w.station();
        w.stand(vec2(if loan { 2940. } else { 2400. }, 2160.));
        w.player.grounded = true;
        w.milestone();
        w.give_back();
        assert!(w.route.gate && w.route.lent);
        let mut starts = 0;
        let mut previous = false;
        for _ in 0..240 {
            let now = speaks(&w);
            starts += usize::from(now && !previous);
            previous = now;
            w.give_back();
            w.travel(STILL, 0.);
        }
        assert_eq!(starts, usize::from(loan));
        assert!(!previous);
        w.station();
        w.route.news = 100;
        assert!(!speaks(&w));
    }
}

#[test]
fn steam_help_tracks_failed_approaches_not_time_since_talking() {
    use crate::open_tests::run;
    let right = Actions { axis: 1., ..STILL };
    let left = Actions { axis: -1., ..STILL };
    for delay in [0, 400] {
        let mut w = World::story();
        w.route.chapter = Chapter::Filed;
        w.station();
        w.stand(vec2(1302., 2160.));
        w.player.grounded = true;
        run(
            &mut w,
            Actions {
                use_near: Some(crate::opening::Target::Mechanic),
                ..STILL
            },
            1,
        );
        let hint = |w: &World, h, hide| station_hint(w, &Guide::default(), &KO, h, hide);
        let quiet = Some(("", None));
        let help = Some((KO.learn_slip[0], Some(2)));
        assert_eq!(hint(&w, 0, false), Some((KO.counter[9], None)));
        if delay > 0 {
            run(&mut w, left, 38);
            run(&mut w, STILL, delay);
            assert_eq!(hint(&w, 0, false), quiet);
        }
        for _ in 0..110 {
            if w.route.steam_help.is_some() {
                break;
            }
            assert_ne!(hint(&w, 0, false), help);
            run(&mut w, right, 1);
        }
        assert_eq!((w.player.body.x, w.player.body.y), (1432., 2112.));
        for (h, line) in KO.learn_slip.into_iter().enumerate() {
            assert_eq!(hint(&w, h, false), Some((line, Some(2))));
            assert_eq!(hint(&w, h, true), quiet);
            let mut expert = Guide::default();
            expert.learned = skill::EVADE;
            assert_eq!(station_hint(&w, &expert, &KO, h, false), quiet);
        }
        run(&mut w, STILL, 180);
        assert_eq!(hint(&w, 0, false), help);
        run(&mut w, right, 360);
        assert_eq!(hint(&w, 0, false), quiet);
        run(&mut w, left, 2);
        run(&mut w, right, 10);
        assert_eq!(hint(&w, 0, false), quiet);
        run(&mut w, left, 30);
        assert_eq!(w.route.steam_help, None);
        run(&mut w, right, 45);
        assert_eq!(w.player.body.x, 1432.);
        assert_eq!(hint(&w, 0, false), help);
        run(
            &mut w,
            Actions {
                dodge: true,
                ..right
            },
            1,
        );
        assert!(w.route.slipped && w.route.steam_help.is_none());
        assert_eq!(hint(&w, 0, false), Some((KO.thread[3], Some(1))));
    }
}

#[test]
fn a_return_to_the_bell_does_not_hide_the_unread_transfer() {
    let mut w = World::story();
    w.route.chapter = Chapter::Dodge;
    w.route.bell = Some(11);
    w.route.slipped = true;
    w.route.finds.ticket = true;
    w.route.shortcut = true;
    w.station();
    let guide = Guide::default();
    for visit in 0..3 {
        if visit == 1 {
            w.stand(vec2(crate::station::CHIME, 2080.));
            crate::open_tests::run(&mut w, STILL, 5);
            assert_eq!(w.route.chapter, Chapter::Echo);
            assert_eq!(goal(&w, &KO), KO.return_device[0]);
        } else if visit == 2 {
            w.respawn();
        }
        w.stand(vec2(1090., 2080.));
        crate::open_tests::run(&mut w, STILL, 4);
        assert_eq!(goal(&w, &KO), KO.thread[10]);
        for (h, say) in KO.learn_knot.into_iter().enumerate() {
            assert_eq!(
                station_hint(&w, &guide, &KO, h, false),
                Some((say, Some(0)))
            );
            assert_eq!(
                station_hint(&w, &guide, &KO, h, true),
                Some((KO.thread[10], None))
            );
        }
    }
    w.route.gate = true;
    assert!(!w.pending_transfer_here());
    w.route.gate = false;
    w.route.ability = true;
    assert!(!w.pending_transfer_here());
    w.route.ability = false;
    w.route.finds.transfer = true;
    assert_eq!(
        station_hint(&w, &guide, &KO, 0, false),
        Some((KO.thread[14], None))
    );
}

#[test]
fn crossing_the_dock_before_the_notice_expires_never_teaches_echo() {
    let mut w = World::story();
    w.route.chapter = Chapter::Echo;
    w.route.shortcut = true;
    w.station();
    w.stand(vec2(2400., 2160.));
    w.player.grounded = true;
    w.milestone();
    assert!(w.route.gate && w.route.lent && !w.route.ability);
    let line = |w: &World| station_hint(w, &Guide::default(), &KO, 0, true).map(|(s, _)| s);
    assert_eq!(line(&w), Some(KO.return_device[1]));
    w.route.news = crate::station::OPENED - 68;
    assert_eq!(line(&w), Some(KO.thread[6]));
    w.stand(vec2(2690., 2160.));
    assert_ne!(line(&w), Some(KO.station[8]));
}

#[test]
fn naru_identifies_the_washing_in_the_report_only() {
    let mut w = World::story();
    w.route.chapter = Chapter::Filed;
    w.route.news = crate::station::HEARD;
    assert!(KO.report[3].contains("우리 빨래"));
    for x in [390., 610., 820.] {
        w.stand(vec2(x, 2160.));
        assert_eq!(goal(&w, &KO), KO.station[5]);
        for hide in [false, true] {
            let line = station_hint(&w, &Guide::default(), &KO, 0, hide).unwrap().0;
            assert_ne!(line, KO.station[5]);
            assert!(!line.contains("우리 빨래"));
        }
    }
}
