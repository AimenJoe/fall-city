//! Observe successful actions on simulation ticks. Hints never consume input or block travel.
use crate::{
    combat::Move,
    enemy::{Enemy, Phase},
    hook::{Rope, TILE},
    route::{Room, STROLL},
    world::World,
};
use macroquad::math::{vec2, Vec2};

/// 해 본 조작. 기기의 설정에 비트로 남으므로 번호를 바꾸지 않는다.
pub mod skill {
    pub const MOVE: u8 = 1;
    pub const JUMP: u8 = 2;
    pub const CUT: u8 = 4;
    pub const HOOK: u8 = 8;
    /// 위로 겨누어 걸기.
    pub const AIM: u8 = 16;
    pub const EVADE: u8 = 32;
    pub const BASIC: u8 = MOVE | JUMP | CUT;
    /// 첫 거리에서 배우는 것 모두.
    pub const ALL: u8 = 63;
    /// 점프로 줄 놓기. 땅이 묻지 않으므로 `ALL`에 들지 않는다.
    pub const DROP: u8 = 64;
}
use skill::*;
/// 첫 거리에서 그 조작이 있어야 지나가는 자리(칸). 땅이 묻는 차례와 같다.
const SPOTS: [(u8, Step, f32, f32); 5] = [
    (MOVE, Step::Move, 0., 10.),
    (JUMP, Step::Jump, 7., 13.),
    (CUT, Step::Attack, 12., 17.),
    // 벽돌을 지나자마자 알려야 달리는 손도 읽는다. 던질 자리는 기둥(`POST`)이 짚는다.
    (HOOK, Step::Hook, 16.5, 34.),
    (AIM, Step::Aim, 45., 55.),
];
/// 첫 갈고리를 던지라고 기둥을 세운 칸. 여기부터는 가만히 톡 쏴도 틈 위의 매달린 돌(35칸)에 걸려 건너간다.
pub const POST: f32 = 26.;
/// 위를 이만큼 누르고 있어야 문으로 걷기 시작한다. 위로 겨누려고 잠깐 민 손에는 보이지 않는다.
const ENTER: i8 = 8;
/// 문에서 멀어질 때 한 틱에 돌아오는 깊이. 조작은 곧바로 듣고 그림만 몇 틱에 걸쳐 제 크기가 된다.
const BACK: f32 = 0.2;
/// 첫 회피에 성공한 뒤, 같은 버튼을 쓰는 쳐내기 안내가 나오기까지 쉬는 틱.
const BREATH: u16 = 60;

/// 점프로 줄을 이만큼 놓아 보면 놓는 법을 더 알리지 않는다. 겨누는 안내가 그치는 수와 같다.
const DROPS: u8 = 3;
/// 줄을 탄 공격을 놓친 뒤 다시 권하는 틱.
const RETRY: u16 = 150;

/// 이만큼을 벗어나지 못한 채 이 틱이 지나면 길을 못 찾는 것으로 본다.
const ROAM: f32 = 160.;
const LOST: u32 = 480;
/// 적이 치려 할 때 뜬 회피 안내를 읽을 만큼 남기는 틱.
const HEED: u16 = 120;

#[derive(Default)]
pub struct Guide {
    /// 해 본 조작의 비트. 이 비트가 있으면 그 안내는 다시 나오지 않는다.
    pub learned: u8,
    echoed: bool,
    /// 빈손으로 끝난 뒤 높은 곳으로 가는 법을 보일 남은 틱.
    missed: u16,
    /// 별을 보고 쳐내라는 안내가 뜬 뒤 남은 틱. 앞쪽에만 보이고 나머지는 쉰다.
    gleam: u16,
    /// 점프로 줄을 놓은 수와, 지난 틱에 줄이 센 수.
    drops: (u8, u32),
    /// 지금 줄을 위로 겨눠 쏘았는가. 앞으로 쏜 줄 밑으로 몸이 처진 것과 가른다.
    lofted: bool,
    /// 지난 틱에 줄에 걸려 있던 적에게 쓸 공격.
    tow: Option<Move>,
    /// 공격하지 않고 지나간 줄타기. 다음에는 해 보라고 권할 남은 틱.
    retry: Option<(Move, u16)>,
    room: Option<Room>,
    deaths: u32,
    returning: bool,
    elapsed: u32,
    emerging: bool,
    /// 문 안으로 얼마나 들어가 보이는가. 지난 틱과 이번 틱.
    depth: [f32; 2],
    /// 도시에서 맴돌기 시작한 자리와, 그 둘레에 머문 틱.
    spot: Vec2,
    stay: u32,
    /// 곁의 적이 칠 때 뜬 회피 안내가 남은 틱.
    threat: u16,
    /// 이번에 치는 것을 회피로 넘겼는가.
    slipped: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u32)]
pub enum Step {
    Route,
    Move,
    Jump,
    Attack,
    Dodge,
    Echo,
    Return,
    Hook,
    Aim,
}

/// 쳐내기 안내를 보이는 틱과, 다른 안내에 자리를 내주고 쉬는 틱.
const GLEAM: u16 = 120;
const REST: u16 = 180;

/// 곁에 보이는 적이 치려 하거나 치는 중인가.
fn strikes(w: &World, e: &Enemy) -> bool {
    let b = &w.player.body;
    let (x, y) = (e.body.mid() - b.mid(), e.body.bottom() - b.bottom());
    let to = vec2(e.body.mid(), e.body.y + 8.);
    e.hp > 0
        && matches!(e.phase, Phase::Tell | Phase::Attack)
        && x.abs() < 200.
        && y.abs() < 90.
        && w.line.map.sees(vec2(b.mid(), b.y + 8.), to)
}
impl Guide {
    /// 배운 것은 두고 나머지를 처음으로 돌린다. 새 탐험을 열거나 이어 할 때 부른다.
    pub fn restart(&mut self) {
        *self = Self {
            learned: self.learned,
            drops: (self.drops.0, 0),
            ..Default::default()
        };
    }
    pub fn knows(&self, bit: u8) -> bool {
        self.learned & bit != 0
    }
    /// 첫 거리에서 아직 배울 것이 남았는가. 그동안만 한꺼번에 건너뛰는 칸을 보인다.
    pub fn teaching(&self, w: &World) -> bool {
        let mask = if w.route.chapter.permits(4) {
            ALL
        } else {
            BASIC
        };
        w.route.room.open() && w.route.rang == 0 && self.learned & mask != mask
    }
    /// 문 안쪽으로 걷는가(거짓), 바깥으로 나오는가(참), 그리고 얼마나 했는가. 틱 사이만 보간한다.
    pub fn passage(&self, w: &World, alpha: f32) -> Option<(bool, f32)> {
        let p = &w.player;
        if !p.grounded
            || p.hurt > 0
            || p.hp == 0
            || w.line.sighted()
            || !w.route.at_gate(&p.body, &w.line)
        {
            return None;
        }
        let span = crate::tuning::LOOK_HOLD as f32;
        if self.emerging {
            return Some((true, (self.elapsed as f32 - 1. + alpha) / span));
        }
        let held = -p.look_ticks;
        let start = f32::from(ENTER);
        (w.route.gate_armed() && held >= ENTER && p.vx.abs() < STROLL)
            .then_some((false, (f32::from(held) - start + alpha) / (span - start)))
    }
    /// 문 안으로 들어가 보이는 깊이. 0이면 평소 자리, 1이면 문 너머다.
    pub fn depth(&self, alpha: f32) -> f32 {
        self.depth[0] + (self.depth[1] - self.depth[0]) * alpha
    }
    pub fn observe(&mut self, w: &World) {
        if self.room != Some(w.route.room) || self.deaths != w.route.deaths {
            self.elapsed = 0;
            self.returning = self.room.is_some() && self.deaths != w.route.deaths;
            self.emerging = !self.returning
                && matches!(
                    (self.room, w.route.room),
                    (Some(Room::City), Room::A) | (Some(Room::A), Room::City)
                );
            self.room = Some(w.route.room);
            self.retry = None;
            self.deaths = w.route.deaths;
        }
        self.elapsed = self.elapsed.saturating_add(1);
        let p = &w.player;
        // 문에서 나오다가 움직인 순간부터 평소 동작. 이후 서도 나오기를 되풀이하지 않는다.
        self.emerging &= self.elapsed < crate::tuning::LOOK_HOLD as u32
            && p.vx.abs() < STROLL
            && p.grounded
            && p.attack_age.is_none()
            && p.hurt == 0
            && p.dash == 0
            && !w.line.sighted();
        let now = self.depth[1];
        let goal = match self.passage(w, 1.) {
            Some((out, t)) if out => 1. - t.min(1.),
            Some((_, t)) => t.min(1.),
            None => 0.,
        };
        self.depth = [now, goal.max(now - BACK)];
        // 도시에서는 앞으로 톡 친 갈고리도 조금 위에 걸린다. 머리 두 칸 위부터 겨눈 것으로 본다.
        let far = if w.route.room.open() { 80. } else { 10. };
        if let Rope::Fly { aim, .. } = &w.line.rope {
            let v = aim.shot.v;
            self.lofted = v.y < -0.3 * v.length();
        }
        let up = self.lofted && w.line.anchor().is_some_and(|at| at.y < p.body.y - far);
        let old = self.learned;
        for (bit, done) in [
            (MOVE, p.vx.abs() > 0.1 && p.hurt == 0 && p.dash == 0),
            (JUMP, p.jumping),
            (CUT, p.attack_age.is_some()),
            (HOOK, w.line.hooks > 0 && !self.short(w)),
            (AIM, up),
            (EVADE, self.evaded(w)),
        ] {
            if done {
                self.learned |= bit;
            }
        }
        let drops = w.line.drops;
        self.drops = (
            self.drops.0.saturating_add(u8::from(drops > self.drops.1)),
            drops,
        );
        if self.drops.0 >= DROPS {
            self.learned |= DROP;
        }
        self.rides(w);
        self.echoed |= w.echo.uses > 0;
        let at = vec2(p.body.x, p.body.y);
        self.stay += 1;
        // 장면을 보거나 신고를 듣는 시간은 길을 못 찾는 시간이 아니다. 방금 처음 해낸 손에 같은 말을 되풀이하지도 않는다.
        let moved = (at - self.spot).length() > ROAM || self.learned != old;
        if moved || w.opening().is_some() || w.telling() {
            (self.spot, self.stay) = (at, 0);
        }
        self.missed = if w.line.missed() {
            200
        } else {
            self.missed.saturating_sub(1)
        };
        // 어디서든 처음 쳐내 볼 때까지, 가까운 적이 쳐낼 수 있는 공격을 하면 띄운다.
        let near = |e: &Enemy| {
            let (x, y) = (
                e.body.mid() - p.body.mid(),
                e.body.bottom() - p.body.bottom(),
            );
            e.hp > 0 && e.parries() && x.abs() < 320. && y.abs() < 120.
        };
        self.gleam = if w.fight.knows(Move::Parry) {
            0
        } else if self.gleam == 0 && w.enemies.iter().any(near) {
            GLEAM + REST
        } else {
            self.gleam.saturating_sub(1)
        };
        if w.route.room.open() && self.learned & !old & EVADE != 0 {
            self.gleam = BREATH;
        }
    }
    /// 줄을 탄 공격을 놓쳤는가. 맞아 밀리거나 적을 들었거나 회피를 알리는 동안에는 기다렸다 권한다.
    fn rides(&mut self, w: &World) {
        let now = match w.line.rope {
            Rope::Stuck { foe: Some(_), .. } => Some(Move::Pierce),
            Rope::Yank { .. } => Some(Move::Swat),
            _ => None,
        };
        let over = self.tow.filter(|_| now.is_none());
        self.tow = now;
        if let Some(m) = over {
            self.retry = Some((m, RETRY));
        }
        if now.is_some() {
            self.retry = None;
        }
        self.retry = self
            .retry
            .filter(|(m, left)| *left > 0 && !w.fight.knows(*m));
        let busy = w.holding() || w.player.hurt > 0 || self.gleams();
        if let Some((_, left)) = self.retry.as_mut().filter(|_| !busy) {
            *left -= 1;
        }
    }
    /// 방금 놓친 줄을 탄 공격.
    pub fn missed_ride(&self) -> Option<Move> {
        self.retry.map(|r| r.0)
    }
    /// 첫 종 앞에서 다음에 배울 자리로 가는 중인가. 그사이에는 글을 비워 둔다.
    pub fn between(&self, w: &World) -> bool {
        self.teaching(w) && SPOTS[..4].iter().any(|s| !self.knows(s.0))
    }
    /// 쳐내기 안내를 보일 때인가. 한 번 뜨면 읽을 만큼 남는다.
    pub fn gleams(&self) -> bool {
        self.gleam > REST
    }
    /// 도시에서는 회피를 배운 뒤에야 쳐내기를 알린다. 버튼이 같아 회피 안내 앞에서 번쩍이면 헷갈린다.
    pub fn parries(&self, w: &World) -> bool {
        self.gleams() && (!w.route.room.open() || self.knows(EVADE))
    }

    /// 첫 틈에 닿기 전의 돌에 걸었는가. 건너 보기 전에는 갈고리를 배운 것으로 치지 않는다.
    fn short(&self, w: &World) -> bool {
        let line = &w.line;
        let near = |at: Vec2| line.map.nursery(at) && at.x < POST * TILE;
        let body = &w.player.body;
        w.route.room.open()
            && !self.knows(HOOK)
            && !matches!(line.rope, Rope::Yank { .. })
            && near(line.anchor().unwrap_or(vec2(body.mid(), body.y)))
    }

    /// 위로 걸어 보기 전까지 높은 곳으로 가는 법을 보인다. 첫 방에서는 다른 안내와 번갈아,
    /// 어디서나 헛쏜 바로 뒤에. 첫 거리의 안내가 떠 있으면 그것이 먼저다.
    pub fn high(&self, w: &World) -> bool {
        let turn = w.ticks.checked_sub(100).is_some_and(|t| t % 480 < 240);
        let first = turn || w.ticks >= 100 && self.step(w) == Step::Route;
        // 도시로 가는 문을 알리는 동안에는 윗길로 오르라고 하지 않는다.
        let new = w.route.room == Room::A && first && !w.city_waits();
        let busy = w.route.room.open() && self.step(w) != Step::Route;
        // 앞으로 거는 법도 모르는 손에게 위로 겨누라고 하지 않는다.
        let missed = self.missed > 0 && self.knows(HOOK);
        !self.knows(AIM) && !self.returning && !busy && (missed || new)
    }
    /// 회피를 해 봤는가. 도시에서는 적이 칠 때 피해 맞지 않아야 배운 것이다. 아무 때나 누른 것은 치지 않는다.
    fn evaded(&mut self, w: &World) -> bool {
        let p = &w.player;
        if !w.route.room.open() {
            return p.dash > 0;
        }
        let struck = w.enemies.iter().any(|e| strikes(w, e));
        self.threat = if struck {
            HEED
        } else {
            self.threat.saturating_sub(1)
        };
        if struck {
            self.slipped = (self.slipped || p.dash > 0) && p.hurt == 0;
            return false;
        }
        std::mem::take(&mut self.slipped) && p.hurt == 0
    }
    /// 이어진 도시의 안내. 적이 칠 때는 피하는 법이 먼저고, 나머지는 그 조작이 쓰이는 자리에서만 나온다.
    fn street(&self, w: &World) -> Step {
        let b = &w.player.body;
        if !self.knows(EVADE) && self.threat > 0 {
            return Step::Dodge;
        }
        let (x, y) = (b.mid() / TILE, b.bottom() / TILE);
        // 틈에 빠졌으면 거는 법보다 올라오는 법이 먼저다.
        let pit = (55.5..61.).contains(&y) && (25. ..36.).contains(&x);
        if self.learned & ALL != ALL && w.route.rang == 0 && pit {
            return Step::Jump;
        }
        // 갈고리를 던지는 디딤돌에는 먼저 뛰어오른다.
        if !self.knows(HOOK) && (52.5..55.).contains(&y) && (17. ..POST).contains(&x) {
            return Step::Jump;
        }
        let level = (44. ..=61.).contains(&y);
        let here = |s: &(u8, Step, f32, f32)| level && (s.2..s.3).contains(&x);
        // 미리 눌러 본 조작이라도, 그것을 묻는 자리에서 한참 맴돌면 다시 알려 준다.
        if self.stay > LOST && self.learned & ALL != ALL {
            // 자리가 겹치면 앞에 있는 것을 묻는 쪽이다.
            if let Some(s) = SPOTS.iter().rev().find(|s| here(s)) {
                return s.1;
            }
        }
        // 어디서든 한참 맴돌면 위로 거는 법을 알려 준다. 도시의 길은 위로 열려 있다.
        if self.stay > LOST && !self.knows(AIM) && self.knows(HOOK) {
            return Step::Aim;
        }
        SPOTS
            .iter()
            .find(|s| !self.knows(s.0) && here(s))
            .map_or(Step::Route, |s| s.1)
    }
    pub fn lingering(&self) -> bool {
        self.stay > 82
    }
    pub fn step(&self, w: &World) -> Step {
        use Step::*;
        let r = &w.route;
        use crate::station::Chapter as Ch;
        match (r.room, r.chapter) {
            (Room::City, Ch::Search) => return Route,
            (Room::City, Ch::Filed) => {
                if w.telling() || !w.player.grounded || !self.teaching(w) {
                    return Route;
                }
                return match self.street(w) {
                    step @ (Move | Jump | Attack) => step,
                    _ => Route,
                };
            }
            (Room::City, Ch::Dodge) if w.steamed() => return Dodge,
            (Room::City, Ch::Echo) if r.lending() && w.player.body.x >= crate::station::REACH => {
                return Hook
            }
            (Room::City, Ch::Echo)
                if r.continuous && r.ability && !r.gate && w.player.body.x > 2200. =>
            {
                return Echo
            }
            (Room::City, Ch::Hook) if r.continuous => {
                return if !self.knows(AIM) && w.player.body.x > 2600. {
                    Aim
                } else {
                    Route
                }
            }
            (Room::City, ch) if ch < Ch::Hook => return Route,
            (Room::B, Ch::Dodge) if w.steamed() => return Dodge,
            (Room::C, Ch::Echo) if r.news > 0 && !self.echoed => return Echo,
            (Room::D, Ch::Hook) if r.news > 0 => return Hook,
            (_, ch) if ch < Ch::Echo => return Route,
            _ => (),
        }
        if self.returning && self.elapsed < 75 {
            return Return;
        }
        match r.room {
            Room::City => self.street(w),
            Room::A
                if !r.ability
                    && w.player.body.x < 820.
                    && w.player.body.x > 56.
                    && w.visited & !(1 << Room::City as u8) == 1 << (Room::A as u8) =>
            {
                if !self.knows(MOVE) {
                    Move
                } else if !self.knows(JUMP) && w.player.body.x < 650. {
                    Jump
                } else if !self.knows(CUT) {
                    Attack
                } else {
                    Route
                }
            }
            Room::B if w.enemies.iter().any(|e| e.hp > 0) => {
                if !self.knows(CUT) {
                    Attack
                } else if !self.knows(EVADE) && self.elapsed < 300 {
                    Dodge
                } else if !self.echoed && w.echo.ready() {
                    Echo
                } else {
                    Route
                }
            }
            _ => Route,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{input::Actions, scene::Scene, tuning::Tuning};
    #[test]
    fn follows_actions_without_gating_the_exit() {
        let mut g = Guide::default();
        let mut w = World::new(Scene::Explore);
        assert_eq!(g.step(&w), Step::Move);
        for (a, expected) in [
            (
                Actions {
                    axis: 1.,
                    ..Default::default()
                },
                Step::Jump,
            ),
            (
                Actions {
                    jump: true,
                    ..Default::default()
                },
                Step::Attack,
            ),
            (
                Actions {
                    attack: true,
                    ..Default::default()
                },
                Step::Route,
            ),
        ] {
            w.step(a, Tuning::default());
            g.observe(&w);
            assert_eq!(g.step(&w), expected);
        }
        w.player.body.x = 905.;
        assert_eq!(Guide::default().step(&w), Step::Route);
        w.route.shortcut = true;
        w.route.ability = true;
        w.player.body.x = 140.;
        assert_eq!(Guide::default().step(&w), Step::Route);
    }

    #[test]
    fn combat_and_return_follow_the_world() {
        let mut g = Guide::default();
        let mut w = World::new(Scene::Explore);
        w.route.checkpoint = Room::B;
        w.wake();
        g.observe(&w);
        assert_eq!(g.step(&w), Step::Attack);
        w.step(
            Actions {
                attack: true,
                ..Default::default()
            },
            Tuning::default(),
        );
        g.observe(&w);
        assert_eq!(g.step(&w), Step::Dodge);
        w.respawn();
        g.observe(&w);
        assert_eq!(g.step(&w), Step::Return);
        for _ in 0..75 {
            w.step(Actions::default(), Tuning::default());
            g.observe(&w);
        }
        assert_eq!(g.step(&w), Step::Dodge);
        w.step(
            Actions {
                dodge: true,
                ..Default::default()
            },
            Tuning::default(),
        );
        g.observe(&w);
        for _ in 0..20 {
            w.step(Actions::default(), Tuning::default());
            g.observe(&w);
        }
        assert_eq!(g.step(&w), Step::Echo);
        w.step(
            Actions {
                echo: true,
                ..Default::default()
            },
            Tuning::default(),
        );
        g.observe(&w);
        assert_eq!(g.step(&w), Step::Route);
    }
    /// 높은 곳으로 가는 법은 위에 걸어 보기 전까지 남고, 다른 안내와 번갈아 보인다.
    #[test]
    fn the_way_up_stays_until_a_hook_holds_me_up() {
        let mut g = Guide::default();
        let mut w = World::new(Scene::Explore);
        let wait = |g: &mut Guide, w: &mut World, n: u32, a: Actions| {
            let mut seen = 0;
            for _ in 0..n {
                w.step(a, Tuning::default());
                g.observe(w);
                seen += u32::from(g.high(w));
            }
            seen
        };
        let none = Actions::default;
        assert_eq!(wait(&mut g, &mut w, 99, none()), 0);
        // 1분을 서 있어도 절반은 보이고, 나머지 절반은 걷기 안내다.
        assert!((1700..=2100).contains(&wait(&mut g, &mut w, 3600, none())));
        // 앞으로 한 번 쳐서 땅을 끌려간 것으로는 사라지지 않는다.
        let tap = |up: f32| Actions {
            hook: true,
            lean: macroquad::math::vec2(0., up),
            ..none()
        };
        wait(&mut g, &mut w, 1, tap(0.));
        assert!(wait(&mut g, &mut w, 480, none()) > 200);
        assert!(w.line.hooks > 0);
        // 다른 방에서도, 공중에서 헛쏘면 바로 뒤에 보인다.
        w.route.room = Room::C;
        wait(&mut g, &mut w, 90, none());
        assert_eq!(wait(&mut g, &mut w, 30, none()), 0);
        w.player.body.x = 300.;
        w.player.body.y -= 200.;
        w.player.grounded = false;
        wait(&mut g, &mut w, 1, tap(0.));
        assert!(wait(&mut g, &mut w, 260, none()) > 180);
        assert_eq!(wait(&mut g, &mut w, 60, none()), 0);
        w.route.room = Room::A;
        wait(&mut g, &mut w, 1, tap(-1.));
        wait(&mut g, &mut w, 60, none());
        assert!(w.line.hanging());
        assert_eq!(wait(&mut g, &mut w, 600, none()), 0);
    }
    /// 쳐내기 안내는 문지기와 도시에서도 뜨고, 읽을 만큼 남았다가 쉬고, 한 번 쳐내면 다시 뜨지 않는다.
    #[test]
    fn the_deflect_tip_lingers_until_the_first_deflect() {
        use crate::enemy::{Enemy, Kind, Phase};
        for scene in [Scene::Boss, Scene::City] {
            let mut w = World::new(scene);
            let b = w.player.body;
            let mut e = Enemy::at(
                Kind::Patrol,
                macroquad::math::vec2(b.mid() + 80., b.bottom()),
            );
            e.phase = Phase::Tell;
            w.enemies = vec![e];
            let mut g = Guide::default();
            let mut seen = vec![];
            for n in 0..600 {
                // 순찰자는 1.2초마다 0.6초쯤 예고하고 친다.
                w.enemies[0].phase = if n % 72 < 38 {
                    Phase::Tell
                } else {
                    Phase::Recover
                };
                g.observe(&w);
                seen.push(g.gleams());
            }
            let runs: Vec<_> = seen.chunk_by(|a, b| a == b).map(<[bool]>::len).collect();
            assert!(seen[0] && runs.len() >= 4, "{runs:?}");
            for n in &runs[..runs.len() - 1] {
                assert!(*n >= 118, "{runs:?}");
            }
            w.fight.seen |= 1 << crate::combat::Move::Parry as u32;
            g.observe(&w);
            assert!(!g.gleams());
        }
    }
}
