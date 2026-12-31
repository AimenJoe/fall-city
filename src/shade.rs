//! 되감는 동안 그림자가 남아, 내가 맞힌 베기를 적에게 다시 한다. docs/decisions/0016-echo-combo.md
//! 규칙만 있다. 그림은 내가 벨 때 찍힌 장면(Imprint)을 자리만 옮겨 다시 쓴다.
use crate::{
    collision::Aabb,
    combat::{Motion, Move},
    echo::Pose,
    enemy::Enemy,
    tuning::Tuning,
    world::{Event, World},
};
use macroquad::math::{vec2, Vec2};
/// 그림자가 기억하는 베기의 수.
pub const MARKS: usize = 3;
/// 마지막으로 맞힌 뒤 이만큼 지나면 잊는다.
const FORGET: u16 = 240;
/// 이어 베는 간격. 그림자가 겹쳐 보일 만큼 짧다.
const BEAT: usize = 5;
/// 쫓아가는 거리. 갈고리가 닿는 거리와 비슷하다.
const CHASE: f32 = 470.;
/// 마지막에 띄운 적이 내 앞에 닿기까지의 틱과, 멀 때 날아오는 빠르기.
const RETURN: f32 = 20.;
const FLY: f32 = 20.;
/// 맞힌 베기 하나. `gap`은 맞는 순간 내 몸에서 적까지.
#[derive(Clone)]
struct Mark {
    poses: Vec<Pose>,
    gap: Vec2,
    foe: usize,
}
#[derive(Clone)]
struct Cut {
    mark: Mark,
    wait: usize,
    at: usize,
    shift: Vec2,
    was: Option<Aabb>,
    first: bool,
    last: bool,
}
pub struct Shade {
    /// 기억할 베기의 수. 0이면 되감기만 한다. 시험이 견줄 때만 바꾼다.
    pub(crate) cap: usize,
    /// 이번 틱에 보이는 그림자들과, 앞 틱에 그린 자리.
    pub ghosts: Vec<(Pose, Option<Aabb>)>,
    /// 이번 틱에 내 몸에서 튀어나간 길.
    pub leap: Option<(Vec2, Vec2)>,
    marks: Vec<Mark>,
    take: Vec<Pose>,
    hit: Option<(Vec2, usize)>,
    pack: Vec<Cut>,
    age: u16,
    /// 누른 자리와, 적을 돌려보낼 자리.
    from: Vec2,
    home: Vec2,
}
impl Default for Shade {
    fn default() -> Self {
        Self {
            cap: MARKS,
            ghosts: vec![],
            leap: None,
            marks: vec![],
            take: vec![],
            hit: None,
            pack: vec![],
            age: 0,
            from: Vec2::ZERO,
            home: Vec2::ZERO,
        }
    }
}
impl Shade {
    pub fn paint(&mut self, frame: crate::hook::Imprint) {
        if let Some(p) = self.take.last_mut() {
            p.frame = Some(frame);
        }
    }
    pub fn marks(&self) -> usize {
        (self.marks.len() + self.hit.is_some() as usize).min(self.cap)
    }
    /// 내 검이 닿은 것을 적어 둔다. 한 번 휘두르는 동안 처음 것만 남긴다.
    pub fn struck(&mut self, from: Aabb, to: Aabb, foe: usize) {
        if self.hit.is_none() {
            self.hit = Some((mid(to) - mid(from), foe));
            self.age = 0;
        }
    }
    /// 휘두르기가 끝났거나 끊겼다. 맞혔으면 기억한다.
    fn keep(&mut self) {
        let poses = std::mem::take(&mut self.take);
        let Some((gap, foe)) = self.hit.take() else {
            return;
        };
        // 드는 동작 앞은 줄이고 거두는 동작은 버린다.
        let first = poses.iter().position(|p| p.hit.is_some());
        let end = poses.iter().rposition(|p| p.hit.is_some());
        if let (Some(a), Some(b)) = (first, end) {
            let poses = poses[a.saturating_sub(4)..(b + 4).min(poses.len())].to_vec();
            self.marks.push(Mark { poses, gap, foe });
            if self.marks.len() > self.cap {
                self.marks.remove(0);
            }
        }
    }
}
fn mid(b: Aabb) -> Vec2 {
    vec2(b.mid(), b.y + b.h * 0.5)
}
/// 그림자의 한 대. 가벼운 적은 띄운 채로 두고, 체력이 다해도 내가 마무리할 때까지 남긴다.
fn nick(e: &mut Enemy) {
    e.damage();
    if e.light() && e.hp == 0 {
        e.hp = 1;
        e.doomed = true;
    }
    e.juggled = 0;
}
impl World {
    /// 두 자리 사이를 벽이나 땅이 막지 않는가.
    fn open(&self, a: Vec2, b: Vec2) -> bool {
        let n = (a.distance(b) / 12.).ceil().max(1.) as usize;
        (0..=n).all(|i| {
            let q = a.lerp(b, i as f32 / n as f32);
            let dot = Aabb::new(q.x - 4., q.y - 4., 8., 8.);
            self.route.ground(&self.line.map).clear(&dot)
        })
    }
    /// 그림자가 쫓을 적. 벤 적이 먼저고, 없으면 가장 가까운 적이다.
    /// 들렸거나 끌려오는 적과 벽 너머의 적은 쫓지 않는다.
    fn quarry(&self, from: Vec2, mine: Option<usize>) -> Option<usize> {
        let near = |i: usize| mid(self.enemies[i].body).distance(from);
        let ok = |i: usize| {
            let e = &self.enemies[i];
            e.hp > 0
                && !matches!(e.motion, Motion::Held | Motion::Pulled)
                && near(i) < CHASE
                && self.open(from, mid(e.body))
        };
        let all = 0..self.enemies.len();
        mine.filter(|i| all.contains(i) && ok(*i)).or_else(|| {
            all.filter(|&i| ok(i))
                .min_by(|&a, &b| near(a).total_cmp(&near(b)))
        })
    }
    /// 지금 잔상을 쓰면 맞힌 베기를 이어 줄 적이 있는가.
    pub fn echo_hunts(&self) -> bool {
        self.echo.ready()
            && self.echo.shade.marks() > 0
            && self.quarry(mid(self.player.body), None).is_some()
    }
    /// 기억한 베기를 그림자에게 맡긴다. 되감아 닿을 자리가 `home`이다. 맡긴 것이 있으면 참.
    pub fn send_shade(&mut self, home: Aabb) -> bool {
        self.echo.shade.keep();
        let me = self.player.body;
        // 쫓을 적이 없으면 맡기지 않는다. 그때는 잔상이 제 박자로 종이라도 친다.
        let prey = self.quarry(mid(me), None).is_some();
        let s = &mut self.echo.shade;
        if !prey {
            s.marks.clear();
        }
        let n = s.marks.len();
        (s.from, s.home) = (mid(me), mid(home));
        s.pack = std::mem::take(&mut s.marks)
            .into_iter()
            .enumerate()
            .map(|(i, mark)| Cut {
                mark,
                wait: i * BEAT,
                at: 0,
                shift: Vec2::ZERO,
                was: None,
                first: i == 0,
                last: i + 1 == n,
            })
            .collect();
        n > 0
    }
    pub fn shade_step(&mut self, t: Tuning, back: bool) {
        let now = self.echo.newest().filter(|_| !back);
        let swinging = self.player.attack_age.is_some();
        let face = self.player.face;
        let s = &mut self.echo.shade;
        s.ghosts.clear();
        s.leap = None;
        s.age = s.age.saturating_add(1);
        // 하던 베기를 찍는다. 새 베기로 넘어갔으면 앞의 것을 마무리한다.
        if let Some(now) = now {
            if s.take.last().is_some_and(|p| p.id != now.id) || !swinging {
                s.keep();
            }
            if swinging {
                s.take.push(now);
            }
        }
        if s.age > FORGET {
            s.marks.clear();
        }
        let (from, home) = (s.from, s.home);
        let mut pack = std::mem::take(&mut s.pack);
        for c in &mut pack {
            if c.wait > 0 {
                c.wait -= 1;
                continue;
            }
            let strike = c.mark.poses.iter().position(|p| p.hit.is_some());
            let strike = strike.unwrap_or(0);
            // 닿기 전까지는 쫓아가고, 벤 뒤에는 그 자리에 남는다.
            if c.at <= strike {
                let foe = self.quarry(from, Some(c.mark.foe));
                if let Some(i) = foe {
                    let goal = mid(self.enemies[i].body) - c.mark.gap;
                    c.shift = goal - mid(c.mark.poses[strike].body);
                    if c.first && c.at < strike {
                        // 첫 그림자는 누른 자리의 내 몸에서 튀어나간다.
                        let start = from - mid(c.mark.poses[c.at].body);
                        let k = (c.at + 1) as f32 / (strike + 1) as f32;
                        c.shift = start + (c.shift - start) * k;
                        let to = mid(c.mark.poses[c.at].body) + c.shift;
                        self.echo.shade.leap = Some((from, to));
                    }
                }
                if c.at == strike {
                    if let Some(i) = foe {
                        let clear = self.open(mid(self.enemies[i].body), home);
                        let e = &mut self.enemies[i];
                        nick(e);
                        self.events.push(Event::Hit);
                        let at = mid(e.body);
                        self.line.events.push(crate::hook::Event::Hit(at, c.last));
                        // 되감는 몸이 덜컥거리지 않게, 그동안은 마지막 한 대에서만 멈춘다.
                        if !back || c.last {
                            self.freeze = self.freeze.max(t.hitstop);
                        }
                        if c.last {
                            self.fight.show(Move::Shade, e.body);
                        }
                        if e.light() {
                            // 돌아올 길이 막혔으면 그 자리에서 뜨기만 한다.
                            let v = if c.last && clear {
                                // 돌아온 내 앞 한 걸음, 검이 닿는 높이로 온다.
                                let to = home + vec2(face * 48., 0.);
                                let n = RETURN.max((to.x - at.x).abs() / FLY);
                                (to - at) / n - vec2(0., 0.25 * (n + 1.))
                            } else {
                                vec2(0., -2.5)
                            };
                            e.send(Motion::Air, v.x, v.y);
                        }
                    }
                }
            }
            if let Some(p) = c.mark.poses.get(c.at) {
                let p = p.moved(c.shift);
                self.echo.shade.ghosts.push((p, c.was));
                c.was = Some(p.body);
            }
            c.at += 1;
        }
        pack.retain(|c| c.at < c.mark.poses.len());
        self.echo.shade.pack = pack;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{input::Actions, scene::Scene};
    fn go(w: &mut World, n: usize, a: Actions) {
        for i in 0..n {
            w.step(
                Actions {
                    attack: a.attack && i == 0,
                    echo: a.echo && i == 0,
                    ..a
                },
                Tuning::default(),
            );
        }
    }
    fn fight(hp: u8) -> World {
        let mut w = World::new(Scene::Patrol);
        w.player.body.x = 300.;
        for _ in 0..90 {
            w.enemies[0].body.x = 700.;
            go(&mut w, 1, Actions::default());
        }
        w.enemies[0].hp = hp;
        w.enemies[0].body.x = 350.;
        let cut = Actions {
            attack: true,
            ..Default::default()
        };
        for _ in 0..3 {
            go(&mut w, 17, cut);
        }
        w
    }
    const CALL: Actions = Actions {
        use_near: None,
        axis: 0.,
        vertical: 0,
        aim: 0,
        drop: false,
        jump: false,
        jump_held: false,
        attack: false,
        dodge: false,
        echo: true,
        hook: false,
        hook_held: false,
        lean: Vec2::ZERO,
    };
    /// 맞힌 셋이 셋으로 돌아온다. 그림자가 벤 것은 다시 기억하지 않고, 제 박자의 재현도 겹치지 않는다.
    #[test]
    fn three_hits_come_back_as_three_and_bring_the_foe_home() {
        let mut w = fight(20);
        assert_eq!((w.enemies[0].hp, w.echo.shade.marks()), (17, 3));
        go(&mut w, 44, CALL);
        assert_eq!((w.enemies[0].hp, w.echo.shade.marks()), (14, 0));
        let gap = w.enemies[0].body.mid() - w.player.body.mid();
        assert!((20. ..90.).contains(&gap), "{gap}");
        assert_eq!(w.player.face, 1.);
        go(&mut w, 120, Actions::default());
        assert_eq!(w.enemies[0].hp, 14);
    }
    /// 스틱을 놓고 그림자를 부른 뒤 공격만 눌러도 이어지고, 보던 쪽은 뒤집히지 않는다.
    #[test]
    fn the_combo_goes_on_without_the_stick() {
        for back in 27..40 {
            let mut w = fight(20);
            go(&mut w, back, CALL);
            let hp = w.enemies[0].hp;
            go(
                &mut w,
                12,
                Actions {
                    attack: true,
                    ..Default::default()
                },
            );
            assert_eq!((w.enemies[0].hp, w.player.face), (hp - 1, 1.), "{back}");
        }
    }
    /// 하나로 끝없이 이을 수 없다. 다시 쓰려면 새 자취가 다 차야 한다.
    #[test]
    fn the_shade_waits_for_a_new_trail() {
        let mut w = fight(20);
        assert!(w.echo_hunts());
        go(&mut w, 60, CALL);
        assert_eq!(w.echo.uses, 1);
        go(&mut w, 10, CALL);
        assert!(!w.echo_hunts() && w.echo.uses == 1);
    }
    /// 체력이 다한 적도 내 앞까지 와서 마무리를 기다리고, 그냥 두면 떨어지며 쓰러진다.
    #[test]
    fn a_dying_foe_still_comes_back_for_the_finish() {
        let mut w = fight(4);
        go(&mut w, 34, CALL);
        assert!(w.enemies[0].doomed && w.enemies[0].motion == Motion::Air);
        go(&mut w, 60, Actions::default());
        assert_eq!(w.enemies[0].hp, 0);
    }
    /// 쫓을 적이 없으면 되감은 뒤 잔상이 제 박자로 다시 벤다. 종은 그렇게 친다.
    #[test]
    fn with_no_foe_left_the_echo_replays_as_before() {
        for motion in [None, Some(Motion::Pulled)] {
            let mut w = fight(20);
            assert_eq!(w.echo.shade.marks(), 3);
            match motion {
                Some(m) => w.enemies[0].send(m, 0., 0.),
                None => w.enemies[0].body.x = 900.,
            }
            assert!(!w.echo_hunts());
            go(&mut w, 30, CALL);
            assert!(w.echo.ghost.is_some() && w.echo.shade.ghosts.is_empty());
        }
    }
    /// 닫힌 문 너머의 적은 쫓지 않는다.
    #[test]
    fn a_wall_hides_the_foe() {
        let mut w = World::new(Scene::EchoGate);
        let gate = crate::route::GATE;
        let foe = |x: f32| Enemy::new(crate::enemy::Kind::Patrol, x);
        w.enemies = vec![foe(gate.right() + 20.)];
        let me = vec2(gate.x - 60., 440.);
        assert_eq!(w.quarry(me, Some(0)), None);
        w.enemies.push(foe(gate.x - 200.));
        assert_eq!(w.quarry(me, Some(0)), Some(1));
        w.route.gate = true;
        assert_eq!(w.quarry(me, Some(0)), Some(0));
    }
    /// 들고 있던 적은 놓이고, 그림자가 그 적을 벤다.
    #[test]
    fn a_held_foe_is_let_go_and_cut() {
        let mut w = fight(20);
        w.enemies[0].send(Motion::Held, 0., 0.);
        go(&mut w, 44, CALL);
        assert_eq!(w.enemies[0].hp, 14);
        assert!(!w.holding());
    }
    /// 문지기는 날아오지 않고 맞기만 한다.
    #[test]
    fn the_gatekeeper_only_takes_the_cuts() {
        let mut w = World::new(Scene::Boss);
        w.player.body.x = 300.;
        for _ in 0..90 {
            w.enemies[0].body.x = 800.;
            w.enemies[0].phase = crate::enemy::Phase::Recover;
            go(&mut w, 1, Actions::default());
        }
        w.enemies[0].body.x = 340.;
        w.enemies[0].age = 0;
        go(
            &mut w,
            17,
            Actions {
                attack: true,
                ..Default::default()
            },
        );
        let hp = w.enemies[0].hp;
        go(&mut w, 30, CALL);
        assert_eq!(
            (w.enemies[0].hp, w.enemies[0].motion),
            (hp - 1, Motion::Free)
        );
    }
    /// 돌아올 길이 벽에 막힌 적은 벽으로 던지지 않고 그 자리에서 띄우기만 한다.
    #[test]
    fn a_foe_cut_off_from_home_only_pops_up() {
        for gate in [false, true] {
            let mut w = fight(20);
            let home = w.player.body;
            // 문이 있는 방의 오른쪽에서 부르고, 닿을 자리는 문 왼쪽이다.
            w.route.room = crate::route::Room::F;
            w.route.gate = gate;
            w.player.body.x = crate::route::GATE.right() + 30.;
            w.enemies[0].body.x = w.player.body.x + 50.;
            assert!(w.send_shade(home));
            for _ in 0..30 {
                w.shade_step(Tuning::default(), true);
            }
            let e = &w.enemies[0];
            assert_eq!((e.hp, e.motion), (14, Motion::Air));
            assert!(e.vy < 0. && (e.vx < 0.) == gate, "{gate} {}", e.vx);
        }
    }
    /// 방을 옮기거나 되살아나면 적의 차례가 바뀐다. 기억한 베기와 하던 추격을 함께 버린다.
    #[test]
    fn a_new_room_forgets_the_cuts() {
        for called in [false, true] {
            let mut w = fight(20);
            if called {
                go(&mut w, 3, CALL);
                assert!(!w.echo.shade.pack.is_empty());
            } else {
                assert_eq!(w.echo.shade.marks(), 3);
            }
            w.respawn();
            let s = &w.echo.shade;
            assert!(s.marks() == 0 && s.pack.is_empty() && s.ghosts.is_empty());
            assert!(w.echo.rewind().is_none() && !w.echo_hunts());
        }
    }
    /// 때리는 중이던 적도 그림자에게 맞으면 공격이 끊기고, 쓰러지든 살든 나를 때리지 못한다.
    #[test]
    fn a_foe_cut_mid_attack_does_not_hit_back() {
        use crate::enemy::{Kind, Phase};
        for kind in [Kind::Patrol, Kind::Leaper, Kind::Boss] {
            for (hp, age) in (1..=4).flat_map(|hp| (0..7).map(move |age| (hp, age))) {
                let mut w = fight(20);
                let x = w.player.body.x + 40.;
                w.enemies = vec![Enemy::new(kind, x)];
                w.enemies[0].hp = hp;
                w.enemies[0].phase = Phase::Attack;
                w.enemies[0].age = age;
                let was = w.player.hp;
                go(&mut w, 1, CALL);
                for n in 1..60 {
                    let e = &w.enemies[0];
                    // 가벼운 적은 첫 타부터, 문지기는 이긴 뒤부터 때리지 못한다.
                    let safe = n > 8 && e.light() || e.hp == 0;
                    assert!(!safe || e.hp == 0 || e.danger().is_none(), "{kind:?} {n}");
                    if e.light() || e.hp == 0 {
                        assert_eq!(w.player.hp, was, "{kind:?} hp{hp} age{age} {n}");
                    }
                    go(&mut w, 1, Actions::default());
                }
                assert!(hp > 3 || w.enemies[0].hp == 0, "{kind:?} hp{hp}");
            }
        }
    }
    /// 돌아온 적은 떠 있다. 스틱을 위로 둔 채 띄우고 어느 때 뛰어도 공중에서 이어 벤다.
    #[test]
    fn a_returned_foe_can_be_launched_and_chased() {
        for back in 31..45 {
            for jump in 2..14 {
                let mut w = fight(20);
                go(&mut w, back, CALL);
                let hp = w.enemies[0].hp;
                let mut cut = 0;
                for n in 0..70 {
                    let a = Actions {
                        attack: n == 0 || n >= jump + 6 && (n - jump - 6) % 12 == 0,
                        aim: -1,
                        jump: n == jump,
                        jump_held: n >= jump,
                        ..Default::default()
                    };
                    go(&mut w, 1, a);
                    cut = cut.max(hp - w.enemies[0].hp);
                    if w.enemies[0].motion == Motion::Free
                        && w.enemies[0].phase != crate::enemy::Phase::Stagger
                    {
                        break;
                    }
                }
                assert_eq!(cut, 4, "{back} {jump}");
                assert_eq!(w.player.face, 1., "{back} {jump}");
            }
        }
    }
}
