//! 처음 하는 손이 도시의 첫 거리에서 무엇을 배우는가(docs/decisions/0014-open-city.md).
use crate::{
    enemy::{Enemy, Phase},
    guide::{skill, Guide, Step, POST},
    hook::{Cell, TILE},
    input::Actions,
    open_tests::{run, Dice, STILL},
    tuning::Tuning,
    world::World,
};
use macroquad::math::{vec2, Vec2};

/// 안내를 읽고 조금 뒤에 서툴게 따라 하는 손. 해 본 것만 스스로 다시 쓴다.
struct Novice {
    dice: Dice,
    /// 지금 읽는 안내와, 손이 움직이기까지 남은 틱.
    reads: Step,
    wait: i32,
    /// 하고 있는 조작과 남은 틱.
    now: Actions,
    left: i32,
    /// 다음에 손을 댈 때까지.
    rest: i32,
    face: f32,
    /// 화살표가 있으면 그쪽.
    lead: Vec2,
    last: Vec2,
    stuck: i32,
}
impl Novice {
    fn new(seed: u32) -> Self {
        Self {
            dice: Dice(seed * 7919 + 31),
            reads: Step::Route,
            wait: 0,
            now: STILL,
            left: 0,
            rest: 0,
            face: 1.,
            lead: Vec2::ZERO,
            last: Vec2::ZERO,
            stuck: 0,
        }
    }
    fn span(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.dice.unit()
    }
    /// 그 조작을 한 번 서툴게 한다.
    fn act(&mut self, bit: u8) {
        let face = self.face;
        let (a, n) = match bit {
            skill::JUMP => (
                Actions {
                    axis: face,
                    jump: true,
                    jump_held: true,
                    ..STILL
                },
                self.span(6., 26.),
            ),
            skill::CUT => (
                Actions {
                    axis: face * 0.3,
                    attack: true,
                    ..STILL
                },
                12.,
            ),
            skill::HOOK => (
                Actions {
                    axis: face,
                    hook: true,
                    hook_held: true,
                    ..STILL
                },
                self.span(3., 8.),
            ),
            skill::AIM => {
                let tilt = self.span(40., 100.).to_radians();
                let wide = self.span(-0.6, 0.6);
                let lean = if self.lead.y < -0.3 {
                    Vec2::from_angle(wide).rotate(self.lead)
                } else {
                    vec2(tilt.cos() * face, -tilt.sin())
                };
                (
                    Actions {
                        hook: true,
                        hook_held: true,
                        lean,
                        ..STILL
                    },
                    self.span(14., 40.),
                )
            }
            _ => (
                Actions {
                    // 둘에 하나는 스틱을 놓고 누른다. 그러면 뒤로 물러난다.
                    axis: if self.dice.unit() < 0.5 { face } else { 0. },
                    dodge: true,
                    ..STILL
                },
                14.,
            ),
        };
        (self.now, self.left) = (a, n as i32);
        self.rest = self.left + self.span(20., 70.) as i32;
    }
    fn next(&mut self, w: &World, g: &Guide, i: usize) -> Actions {
        let step = g.step(w);
        if step != self.reads {
            self.reads = step;
            self.wait = self.span(40., 130.) as i32;
        }
        self.wait -= 1;
        self.rest -= 1;
        let at = vec2(w.player.body.x, w.player.body.y);
        if i % 90 == 89 {
            self.stuck = if (at - self.last).length() < 50. {
                self.stuck + 1
            } else {
                0
            };
            self.last = at;
            // 오래 막히면 반대쪽도 가 본다.
            if self.stuck >= 6 {
                (self.face, self.stuck) = (-self.face, 0);
            } else if self.face < 0. && self.dice.unit() < 0.25 {
                self.face = 1.;
            }
            // 첫 종을 울린 뒤에는 세 번에 두 번쯤 화살표를 보고 간다.
            let way = w.way(None).filter(|_| w.route.rang != 0);
            self.lead = way.map_or(Vec2::ZERO, |g| (g.turn - at).normalize_or_zero());
            if self.lead.x.abs() > 0.2 && self.dice.unit() < 0.7 {
                self.face = self.lead.x.signum();
            }
        }
        if self.left > 0 {
            self.left -= 1;
            let a = self.now;
            (self.now.jump, self.now.hook) = (false, false);
            (self.now.attack, self.now.dodge) = (false, false);
            return Actions {
                hook_held: a.hook_held && self.left > 0,
                ..a
            };
        }
        if self.rest <= 0 && !w.line.hanging() {
            let told = match self.reads {
                Step::Jump => skill::JUMP,
                Step::Attack => skill::CUT,
                Step::Hook => skill::HOOK,
                Step::Aim => skill::AIM,
                Step::Dodge => skill::EVADE,
                _ => 0,
            };
            // 코앞의 적은 안내가 없어도 벤다. 서툴러서 열에 셋은 놓친다.
            let near = |e: &crate::enemy::Enemy| {
                let d = vec2(
                    e.body.mid() - w.player.body.mid(),
                    e.body.y - w.player.body.y,
                );
                e.hp > 0 && d.x.abs() < 100. && d.y.abs() < 60.
            };
            let foe = w.enemies.iter().find(|e| near(e)).map(|e| e.body.mid());
            let tells = |e: &crate::enemy::Enemy| near(e) && e.phase == Phase::Tell;
            let dodges = g.learned & skill::EVADE != 0 && w.enemies.iter().any(tells);
            if told != 0 && self.wait <= 0 {
                self.act(told);
            } else if let Some(x) = foe.filter(|_| g.learned & skill::CUT != 0) {
                self.face = (x - w.player.body.mid()).signum();
                if dodges && self.dice.unit() < 0.5 {
                    self.act(skill::EVADE);
                } else if self.dice.unit() < 0.7 {
                    self.act(skill::CUT);
                } else {
                    self.rest = 30;
                }
            } else if self.stuck > 0 || self.dice.unit() < 0.01 {
                let known: Vec<u8> = [skill::JUMP, skill::CUT, skill::HOOK, skill::AIM]
                    .into_iter()
                    .filter(|b| g.learned & b != 0)
                    .collect();
                if !known.is_empty() {
                    let k = self.dice.unit() * known.len() as f32;
                    self.act(known[k as usize % known.len()]);
                }
            }
        }
        // 매달리면 조금 있다가 뛰어내린다.
        if w.line.hanging() && self.rest <= 0 {
            self.act(skill::JUMP);
        }
        // 처음에는 안내를 읽고 나서야 걷는다.
        let walks = g.learned & skill::MOVE != 0 || self.reads == Step::Move && self.wait <= 0;
        Actions {
            axis: if walks { self.face } else { 0. },
            ..STILL
        }
    }
}
#[derive(Debug, Default)]
struct First {
    learned: u32,
    /// 여섯을 배운 때(초).
    when: [Option<f32>; 6],
    bell: Option<f32>,
    fell: u32,
    /// 네 칸 안에서 가장 오래 있던 시간(초).
    stay: f32,
    /// 화면 반쯤(열두 칸) 안에서 가장 오래 있던 시간(초).
    lost: f32,
    bells: u32,
    /// 거리와 그 위에서 보낸 몫.
    high: f32,
    low: u8,
}
fn first(seed: u32) -> First {
    let mut w = World::fresh();
    let mut g = Guide::default();
    let mut hand = Novice::new(seed);
    let mut o = First {
        low: 6,
        ..Default::default()
    };
    let (mut spot, mut since) = (Vec2::ZERO, 0);
    let mut home = (Vec2::ZERO, 0);
    let mut high = 0;
    for i in 0..180 * 60 {
        let now = i as f32 / 60.;
        w.step(hand.next(&w, &g, i), Tuning::default());
        w.line.events.clear();
        w.events.clear();
        g.observe(&w);
        for (k, t) in o.when.iter_mut().enumerate() {
            if g.learned & (1 << k) != 0 && t.is_none() {
                *t = Some(now);
            }
        }
        if w.route.rang != 0 && o.bell.is_none() {
            o.bell = Some(now);
        }
        let at = vec2(w.player.body.x, w.player.body.y);
        if (at - spot).length() > 4. * TILE {
            (spot, since) = (at, i);
        }
        o.stay = o.stay.max((i - since) as f32 / 60.);
        if (at - home.0).length() > 12. * TILE {
            home = (at, i);
        }
        high += usize::from(at.y < 56. * TILE);
        o.high = high as f32 / (i + 1) as f32;
        o.lost = o.lost.max((i - home.1) as f32 / 60.);
        if w.line.map.nursery(at) {
            o.low = o.low.min(w.player.hp);
        }
    }
    o.fell = w.route.deaths;
    o.bells = w.route.rang.count_ones();
    o.learned = (g.learned & skill::ALL).count_ones();
    o
}
fn middle(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}
#[test]
fn a_first_hand_learns_on_the_first_street() {
    let all: Vec<_> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..60).map(|k| scope.spawn(move || first(k))).collect();
        hands.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let bell = middle(all.iter().map(|f| f.bell.unwrap_or(180.)).collect());
    let learned = middle(all.iter().map(|f| f.learned as f32).collect());
    let six = all.iter().filter(|f| f.learned == 6).count();
    let stay = middle(all.iter().map(|f| f.stay).collect());
    let held = all.iter().filter(|f| f.stay > 40.).count();
    let fell: u32 = all.iter().map(|f| f.fell).sum();
    println!(
        "종 {}, 12x40 안 {:.0}초, 60초 {}/60, 거리 위 {:.2}",
        middle(all.iter().map(|f| f.bells as f32).collect()),
        middle(all.iter().map(|f| f.lost).collect()),
        all.iter().filter(|f| f.lost > 60.).count(),
        middle(all.iter().map(|f| f.high).collect())
    );
    for k in 0..6 {
        let t: Vec<f32> = all.iter().map(|f| f.when[k].unwrap_or(180.)).collect();
        let n = all.iter().filter(|f| f.when[k].is_some()).count();
        println!("{k}: {n}/60, 50% {:.0}초", middle(t));
    }
    println!("배운 수 {learned}, 모두 {six}/60, 첫 종 {bell:.0}초, 한 자리 {stay:.0}초, held {held}, fell {fell}");
    // 도시의 첫 자리에서 시작하되 배우는 거리가 없던 때는 셋, 84초였다.
    assert!(learned >= 5. && six >= 30 && bell <= 40. && held == 0);
    // 배운 뒤 곧장 땅 밑으로 떨어지지 않고 거리를 다닌다.
    let high = middle(all.iter().map(|f| f.high).collect());
    assert!(high > 0.4 && fell <= 15);
    assert!(all.iter().all(|f| f.low > 0));
}
/// 떨어지는 틈 밑에서는 걷기만 해도 나간다. 첫 자리에서는 왼쪽 샛길의 널을 아래로 내려서면 된다.
#[test]
fn walking_alone_leads_out() {
    for foot in [None, Some(vec2(30., 60.)), Some(vec2(20., 60.))] {
        let mut w = World::fresh();
        if let Some(p) = foot {
            (w.player.body.x, w.player.body.y) = (p.x * TILE - 14., p.y * TILE - 48.);
        }
        let out = (0..60 * 15).position(|i| {
            let down = foot.is_none() && i % 60 == 59;
            let a = Actions {
                axis: -1.,
                jump: down,
                drop: down,
                ..STILL
            };
            w.step(a, Tuning::default());
            !w.line
                .map
                .nursery(vec2(w.player.body.mid(), w.player.body.y))
        });
        assert!(out.is_some(), "{foot:?} {:?}", w.player.body);
    }
}
/// 배우는 거리에서는 적 곁에 1분을 서 있어도 쓰러지지 않는다. 거리를 나서면 여느 때와 같다.
#[test]
fn nobody_falls_on_the_first_street() {
    let mut w = World::fresh();
    let stand = |w: &mut World, x: f32| {
        (w.player.body.x, w.player.body.y) = (x * TILE, 54. * TILE - 48.);
        w.enemies[0].body.x = w.player.body.x + 60.;
        w.enemies[0].body.y = 54. * TILE - w.enemies[0].body.h;
    };
    let mut low = 6;
    for i in 0..60 * 60 {
        if i % 60 == 0 {
            stand(&mut w, 58.);
        }
        w.step(STILL, Tuning::default());
        low = low.min(w.player.hp);
    }
    assert_eq!((low, w.route.deaths), (1, 0));
    for i in 0..60 * 60 {
        if i % 60 == 0 {
            stand(&mut w, 86.);
        }
        w.step(STILL, Tuning::default());
    }
    assert!(w.route.deaths > 0);
}
/// 회피 안내는 곁의 적이 치려 할 때 뜨고, 그 공격을 피해 넘겨야 배운 것이다.
#[test]
fn evading_is_learned_by_getting_past_a_blow() {
    for (dodge, learns) in [(None, false), (Some(20), true)] {
        let mut g = Guide::default();
        let mut w = World::fresh();
        w.enemies.truncate(1);
        let foot = 54. * TILE;
        (w.player.body.x, w.player.body.y) = (58. * TILE, foot - 48.);
        w.player.face = 1.;
        w.enemies[0] = Enemy::at(crate::enemy::Kind::Patrol, vec2(58. * TILE + 80., foot));
        run(&mut w, STILL, 1);
        // 적이 다가오는 동안에는 눌러도 배우지 않고, 안내도 없다.
        let press = Actions {
            dodge: true,
            ..STILL
        };
        w.enemies[0].body.x += 150.;
        for i in 0..30 {
            w.step(if i == 0 { press } else { STILL }, Tuning::default());
            g.observe(&w);
            if w.enemies[0].phase == Phase::Approach {
                assert!(g.step(&w) != Step::Dodge && g.learned & skill::EVADE == 0);
            }
        }
        (w.player.body.x, w.player.dash, w.player.cooldown) = (58. * TILE, 0, 0);
        w.enemies[0] = Enemy::at(crate::enemy::Kind::Patrol, vec2(58. * TILE + 70., foot));
        let mut told = None;
        for i in 0..240 {
            let since = told.map_or(0, |t| i - t);
            let now = dodge.is_some_and(|d| told.is_some() && since == d);
            w.step(if now { press } else { STILL }, Tuning::default());
            g.observe(&w);
            if g.learned & skill::EVADE != 0 {
                break;
            }
            // 버튼이 같은 쳐내기 안내가 회피 안내 앞에서 번쩍이지 않는다.
            assert!(!g.parries(&w));
            let tells = w.enemies[0].phase == Phase::Tell;
            if tells {
                told = told.or(Some(i));
                assert_eq!(g.step(&w), Step::Dodge);
            }
        }
        assert!(told.is_some());
        assert_eq!(g.learned & skill::EVADE != 0, learns, "{dodge:?}");
    }
}
/// 이미 할 줄 아는 사람은 첫 거리에서 안내를 하나도 보지 않는다. 다시 시작해도 배운 것은 남는다.
#[test]
fn what_is_learned_is_never_taught_again() {
    let mut g = Guide::default();
    g.learned = skill::ALL;
    let mut w = World::fresh();
    assert!(!g.teaching(&w));
    for x in 0..64 {
        w.player.body.x = x as f32 * TILE;
        w.step(STILL, Tuning::default());
        g.observe(&w);
        assert!(g.step(&w) == Step::Route && !g.high(&w), "{x}");
    }
    g.learned = skill::MOVE | skill::JUMP;
    g.restart();
    let mut w = World::fresh();
    assert_eq!(g.step(&w), Step::Route);
    assert!(g.teaching(&w));
    // 땅이 묻는 차례대로 하나씩만 나온다. 디딤돌 밑에서는 먼저 뛰라고 한다. 회피는 적이 다가올 때 따로 나온다.
    w.enemies.clear();
    let mut told = vec![];
    for x in 1..56 {
        (w.player.body.x, w.player.body.y) = (x as f32 * TILE, 54. * TILE - 48.);
        let step = g.step(&w);
        if step != Step::Route && told.last() != Some(&step) {
            told.push(step);
        }
    }
    assert_eq!(told, [Step::Attack, Step::Jump, Step::Hook, Step::Aim]);
}
/// 화살표 쪽으로만 가는 손. 화살표 둘레 60도 안에서 걸리는 곳 하나를 눈으로 골라 걸고, 매달리면 뛰어 놓는다.
/// `from`번 종 곁을 떠나 새 종에 닿는 때(초).
fn follow(from: usize, seed: u32, corner: bool) -> Option<f32> {
    let mut w = World::fresh();
    let mut dice = Dice(seed * 7919 + 5);
    let foot = w.line.bells[from].at + vec2(0., TILE * 0.5);
    (w.player.body.x, w.player.body.y) = (foot.x - 14., foot.y - 48.);
    w.enemies.clear();
    w.route.wins = u16::MAX;
    w.route.rang = 1 << from;
    let mut goal = None;
    let mut aim = Vec2::ZERO;
    let mut hung = 0;
    for i in 0..120 * 60 {
        if i % 20 == 0 {
            goal = w.way(goal.map(|g: crate::way::Way| g.bell));
        }
        let g = goal?;
        let me = vec2(w.player.body.mid(), w.player.body.y + 20.);
        let d = (if corner { g.turn } else { g.bell } - me).normalize_or_zero();
        let down = d.y > 0.5;
        let beat = i % 50;
        if beat == 0 {
            let map = &w.line.map;
            let reach = |a: f32| {
                let v = Vec2::from_angle(a).rotate(d);
                let far = (2..36).find(|k| {
                    let c = crate::hook::Cell::at(me + v * *k as f32 * 10.);
                    map.get(c).hookable()
                })?;
                Some((far as f32 * a.cos(), v))
            };
            let far = (-6..=6).filter_map(|k| reach(k as f32 * 0.17 + dice.unit() * 0.1));
            aim = far
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .map_or(Vec2::ZERO, |b| b.1);
        }
        hung = if w.line.hanging() { hung + 1 } else { 0 };
        let throws = aim != Vec2::ZERO && !down;
        w.step(
            Actions {
                axis: if d.x.abs() > 0.2 { d.x.signum() } else { 0. },
                lean: aim,
                hook: beat == 2 && throws,
                hook_held: (2..14).contains(&beat) && throws,
                jump: hung == 30 || beat == 30 && hung == 0 && (d.y < 0.5 || down),
                drop: down,
                jump_held: true,
                attack: i % 40 == 5,
                ..STILL
            },
            Tuning::default(),
        );
        w.line.events.clear();
        w.events.clear();
        if w.route.rang != 1 << from {
            return Some(i as f32 / 60.);
        }
    }
    None
}
/// 첫 종 다음에는 땅 밑이 아니라 거리나 그 위로 이끈다. 널빤지 밑의 종은 내려서는 법을 아는 사람의 것이다.
#[test]
fn the_second_bell_is_not_under_the_floor() {
    let mut w = World::fresh();
    let i = w.line.bells.iter().position(|b| w.line.map.nursery(b.at));
    w.route.rang = 1 << i.unwrap();
    for x in [44., 50., 58., 62., 68., 72., 78., 90.] {
        (w.player.body.x, w.player.body.y) = (x * TILE, 54. * TILE - 48.);
        let next = w.way(None).unwrap().bell / TILE;
        assert!(next.y < 54., "{x} {next}");
    }
}
/// 화살표대로만 가도 새 종에 닿는다. 종을 곧게 가리키면 막힌 천장 밑에서 헤맨다.
#[test]
fn the_arrow_leads_to_the_next_bell() {
    let reach = |corner: bool| {
        std::thread::scope(|scope| {
            let hands: Vec<_> = (0..96)
                .map(|k| scope.spawn(move || follow(k % 16, k as u32, corner)))
                .collect();
            let all = hands.into_iter().map(|h| h.join().unwrap());
            let t: Vec<Option<f32>> = all.collect();
            t.iter().flatten().count()
        })
    };
    let (corner, bell) = (reach(true), reach(false));
    println!("다음 종까지 120초: 길 {corner}/96, 종 {bell}/96");
    assert!(corner >= 87);
}
/// 미리 눌러 봐서 배운 것으로 친 조작도, 그것을 묻는 자리에서 한참 막히면 다시 알려 준다. 다 배운 사람에게는 뜨지 않는다.
#[test]
fn a_stuck_hand_is_told_again() {
    use crate::guide::skill::{ALL, EVADE};
    for (x, step) in [
        (5.5, Step::Move),
        (10.2, Step::Jump),
        (15.3, Step::Attack),
        (24.5, Step::Hook),
        (52., Step::Aim),
    ] {
        for learned in [ALL & !EVADE, ALL] {
            let mut w = World::fresh();
            let mut g = Guide::default();
            g.learned = learned;
            (w.player.body.x, w.player.body.y) = (x * TILE - 14., 54. * TILE - 48.);
            let mut told = None;
            for i in 0..60 * 12 {
                w.step(STILL, Tuning::default());
                g.observe(&w);
                if g.step(&w) != Step::Route {
                    told.get_or_insert((i / 60, g.step(&w)));
                }
            }
            let want = (learned != ALL).then_some((8, step));
            assert_eq!(told, want, "{x}");
        }
    }
}
/// 한참 서 있다가 시키는 대로 처음 뛴 손에, 내려서자마자 같은 말을 되풀이하지 않는다.
#[test]
fn a_late_first_jump_is_not_asked_for_again() {
    use crate::guide::skill::MOVE;
    let mut w = World::fresh();
    let mut g = Guide::default();
    g.learned = MOVE;
    (w.player.body.x, w.player.body.y) = (10.2 * TILE - 14., 54. * TILE - 48.);
    for i in 0..60 * 12 {
        let jump = i == 60 * 9;
        let a = Actions {
            jump,
            jump_held: jump,
            ..STILL
        };
        w.step(a, Tuning::default());
        g.observe(&w);
        if i < 60 * 9 {
            assert_eq!(g.step(&w), Step::Jump);
        } else if w.player.grounded && i > 60 * 9 + 5 {
            assert_ne!(g.step(&w), Step::Jump, "{i}");
        }
    }
}
/// 첫 거리의 안내 사이에는 다른 글이 끼어들지 않고, 넷을 배우면 종으로 가라고 한다.
#[test]
fn nothing_cuts_in_between_the_first_lessons() {
    use crate::guide::skill::{CUT, HOOK, JUMP, MOVE};
    let w = World::fresh();
    let mut g = Guide::default();
    for bit in [MOVE, JUMP, CUT, HOOK] {
        assert!(g.between(&w));
        g.learned |= bit;
    }
    assert!(!g.between(&w));
}

/// 갈고리 안내는 벽돌을 지나자마자 나와 읽을 틈이 있고, 기둥 앞에서 가만히 톡 쏘면 걸린다. 그 앞에서 헛쏴도
/// 위로 겨누라는 어려운 말로 바뀌지 않는다.
#[test]
fn the_first_hook_prompt_comes_early_and_its_post_is_in_reach() {
    let tap = Actions {
        hook: true,
        hook_held: true,
        ..STILL
    };
    let shoot = |x: f32| {
        let mut w = World::fresh();
        let mut g = Guide::default();
        g.learned = skill::MOVE | skill::JUMP | skill::CUT;
        w.player.body.x = x * TILE - 14.;
        // 틈 앞의 디딤돌은 거리보다 두 칸 높다.
        w.player.body.y = if x > 18. { 52. } else { 54. } * TILE - 48.;
        g.observe(&w);
        let ask = if x > 18. { Step::Hook } else { Step::Jump };
        assert_eq!(g.step(&w), ask, "{x}");
        for i in 0..90 {
            w.step(if i == 0 { tap } else { STILL }, Tuning::default());
            g.observe(&w);
            assert!(g.knows(skill::HOOK) || g.step(&w) == ask && !g.high(&w));
        }
        // 걸기만 하면 저절로 틈을 건너 맞은편 거리에 선다.
        let b = w.player.body;
        let over = b.mid() > 34. * TILE && b.bottom() == 54. * TILE && w.player.grounded;
        (g.knows(skill::HOOK), over && !w.line.hanging())
    };
    for x in [POST - 0.5, POST, POST + 0.5, POST + 1.] {
        assert_eq!(shoot(x), (true, true), "{x}");
    }
    // 디딤돌 옆면에 건 것으로는 배웠다고 치지 않는다.
    assert_eq!(shoot(17.), (false, false));
}

/// 문지기 앞에 막 닿은 길잡이. 빗장이 풀렸고 올의 갈고리를 빌렸다.
fn borrower(x: f32) -> World {
    let mut w = World::story();
    let r = &mut w.route;
    r.chapter = crate::station::Chapter::Echo;
    (r.ability, r.slipped, r.shortcut, r.gate) = (true, true, true, true);
    r.bell = Some(0);
    r.news = 0;
    w.station();
    w.stand(vec2(x, 54.) * TILE);
    w.player.face = 1.;
    w
}
/// 끊긴 자리에서 무엇을 했는가. 건넌 때(초)를 돌려준다.
fn cross(seed: u32, hooks: bool, span: usize) -> Option<f32> {
    let mut w = borrower(58.5);
    let mut g = Guide::default();
    g.learned = skill::MOVE | skill::JUMP | skill::CUT | skill::EVADE;
    let mut hand = Novice::new(seed);
    let mut dice = Dice(seed * 7919 + 13);
    let mut a = Actions { axis: 1., ..STILL };
    for i in 0..60 * span {
        if hooks {
            a = hand.next(&w, &g, i);
        } else {
            let mut on = |k: f32| dice.unit() < k;
            a = Actions {
                axis: match (on(0.04), on(0.25)) {
                    (true, left) => 1. - 2. * f32::from(left),
                    _ => a.axis,
                },
                jump: on(0.06),
                jump_held: on(0.9),
                dodge: on(0.03),
                attack: on(0.05),
                echo: on(0.01),
                ..STILL
            };
        }
        w.step(a, Tuning::default());
        w.events.clear();
        w.line.events.clear();
        g.observe(&w);
        assert!(w.player.hp == 6 && w.route.deaths == 0);
        if w.route.lent {
            return Some(i as f32 / 60.);
        }
    }
    None
}
/// 빌린 갈고리는 안내대로 앞으로 톡 쏘는 서툰 손을 건네준다. 갈고리를 안 쓰면 거의 못 건너지만 다치거나 갇히지 않는다.
#[test]
fn a_borrowed_hook_carries_a_first_hand_across() {
    let all = |n: u32, hooks: bool, span: usize| -> Vec<Option<f32>> {
        std::thread::scope(|s| {
            let hands: Vec<_> = (0..n)
                .map(|k| s.spawn(move || cross(k, hooks, span)))
                .collect();
            hands.into_iter().map(|h| h.join().unwrap()).collect()
        })
    };
    let with = all(60, true, 90);
    let time = middle(with.iter().map(|t| t.unwrap_or(90.)).collect());
    let made = with.iter().flatten().count();
    let bare = all(40, false, 180).iter().flatten().count();
    println!("건넘 {made}/60, 중앙 {time:.0}초, 갈고리 없이 {bare}/40");
    assert!(made >= 55 && time <= 30. && bare <= 6);
}
/// 건너면 갈고리는 돌아가고 길이 메워진다. 저장하고 다시 열어도, 되살아나도 그대로다.
#[test]
fn the_hook_goes_back_and_the_way_stays_whole() {
    let mut w = borrower(74.5);
    assert!(w.route.permits(4) && !w.route.chapter.permits(4));
    let hole = |w: &World| w.line.map.get(Cell(68, 54)) == crate::hook::Tile::Air;
    assert!(hole(&w));
    // 문지기는 건너올 때까지 움직이지 않는다.
    let foe = w.enemies[0].body.x;
    run(&mut w, STILL, 5);
    assert!(w.route.lent && !w.route.permits(4) && !hole(&w));
    assert_eq!(w.enemies[0].body.x, foe);
    assert_eq!(w.line.map.get(Cell(73, 53)), crate::hook::Tile::Air);
    let shot = Actions {
        hook: true,
        hook_held: true,
        ..STILL
    };
    run(&mut w, shot, 1);
    assert_eq!(w.line.rope, crate::hook::Rope::Idle);
    w.respawn();
    assert!(w.route.lent && !hole(&w) && w.route.gate);
}
/// 틈에 빠지면 다치지 않고 이쪽 끝으로 돌아온다.
#[test]
fn a_fall_into_the_gap_is_hauled_back() {
    let mut w = borrower(66.);
    let ahead = Actions { axis: 1., ..STILL };
    run(&mut w, ahead, 60 * 3);
    let mut back = false;
    for _ in 0..60 * 6 {
        run(&mut w, STILL, 1);
        back |= w.player.grounded && w.player.body.right() < 64. * TILE;
    }
    assert!(back && w.player.hp == 6 && w.route.hoist.is_none());
}
/// 빌린 갈고리는 틈 곁에서만 나간다. 시장에서 뛰며 쏘아도 틈까지 끌려가지 않는다.
#[test]
fn a_borrowed_hook_stays_near_the_gap() {
    let mut w = borrower(50.);
    for i in 0..60 * 4 {
        let a = Actions {
            axis: if i < 60 { 0.3 } else { -0.3 },
            jump: i % 40 == 0,
            jump_held: true,
            hook: i % 40 == 15,
            hook_held: i % 40 >= 15,
            ..STILL
        };
        run(&mut w, a, 1);
        assert!(w.player.body.x < 2360. && w.line.rope == crate::hook::Rope::Idle);
    }
    assert!(!w.lent_here() && w.route.lending());
}
/// 빗장을 연 뒤 시장의 뜬 돌에서 높이 뛰어도 틈까지 끌려가지 않는다.
#[test]
fn a_high_leap_over_the_market_is_left_alone() {
    let mut w = borrower(50.);
    let p = &mut w.player;
    (p.body.x, p.body.y, p.grounded) = (1490., 45. * 40., false);
    run(&mut w, STILL, 60);
    assert!(w.route.hoist.is_none() && (w.player.body.x - 1490.).abs() < 40.);
}
/// 매듭을 베라는 말은 발판 위나 매듭 곁에서만 나온다. 먼 바닥에서 뛰어도 바뀌지 않는다.
#[test]
fn only_a_hand_near_the_knot_is_told_to_cut_it() {
    let mut w = World::fresh();
    for (x, bottom, grounded, near) in [
        (1090., 2080., true, true),
        (1000., 2080., true, true),
        (1090., 2060., false, true),
        (700., 2060., false, false),
        (1300., 2060., false, false),
        (1090., 2160., true, false),
    ] {
        let p = &mut w.player;
        (p.body.x, p.body.y, p.grounded) = (x - p.body.w / 2., bottom - p.body.h, grounded);
        assert_eq!(w.at_knot(), near, "{x} {bottom}");
    }
}
/// 땅에 서서 앞으로 톡 쏘면 어디서부터 건너가는가.
#[test]
fn a_tap_from_the_near_side_reaches_the_post() {
    for x in (2380..=2540).step_by(10) {
        for hold in [1, 4, 10] {
            let mut w = borrower(58.5);
            w.player.body.x = x as f32;
            run(&mut w, STILL, 5);
            let tap = Actions {
                hook: true,
                hook_held: true,
                ..STILL
            };
            run(&mut w, tap, 1);
            run(&mut w, Actions { hook: false, ..tap }, hold);
            run(&mut w, STILL, 90);
            let past = w.player.body.x > 72. * TILE && w.player.grounded;
            assert_eq!(w.route.lent && past, x >= 2400, "{x} {hold}");
        }
    }
}
/// 빌린 갈고리를 아무 데나 써도 지붕을 넘어 문지기를 건너뛰지 못하고, 어디에도 갇히지 않는다.
#[test]
fn a_borrowed_hook_never_skips_the_keeper() {
    for chart in [false, true] {
        check_keeper_roof(chart);
    }
}
fn check_keeper_roof(chart: bool) {
    std::thread::scope(|s| {
        for seed in 0..48 {
            s.spawn(move || {
                let mut w = borrower(58.5);
                if chart {
                    w.route.finds.chart = true;
                    w.station();
                }
                let mut dice = Dice(seed * 7919 + 13);
                let mut a = STILL;
                for _ in 0..60 * 120 {
                    let mut on = |k: f32| dice.unit() < k;
                    a = Actions {
                        axis: match (on(0.05), on(0.4)) {
                            (true, left) => 1. - 2. * f32::from(left),
                            _ => a.axis,
                        },
                        vertical: if on(0.3) { -1 } else { 0 },
                        jump: on(0.06),
                        jump_held: on(0.9),
                        dodge: on(0.03),
                        hook: on(0.04),
                        hook_held: on(0.8),
                        lean: vec2(on(0.5) as u8 as f32, -(on(0.7) as u8 as f32)),
                        ..STILL
                    };
                    w.step(a, Tuning::default());
                    w.events.clear();
                    w.line.events.clear();
                    let b = w.player.body;
                    if w.route.lent {
                        assert!(b.bottom() == 54. * TILE && b.right() < 80. * TILE);
                        return;
                    }
                    assert!(b.y >= 45. * TILE && b.right() <= 80. * TILE, "{seed} {b:?}");
                }
                panic!("{seed} {:?}", w.player.body);
            });
        }
    });
}
