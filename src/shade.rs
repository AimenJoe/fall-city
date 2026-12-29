//! 시안: 그림자가 때리는 방식 다섯. docs/study/echo-combo.md의 비교에 쓴다.
//! 규칙만 있다. 그림은 내가 벨 때 찍힌 장면(Imprint)을 자리만 옮겨 다시 쓴다.
use crate::{
    collision::Aabb,
    combat::Motion,
    echo::Pose,
    tuning::Tuning,
    world::{Event, World},
};
use macroquad::math::{vec2, Vec2};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// 지금 규칙. 1.5초 전 자리로 돌아가고 그림자가 그동안을 다시 한다.
    #[default]
    Rewind,
    /// 몸은 그대로 두고 그림자만 다시 한다.
    Trail,
    /// 잠깐 동안 내가 벤 것을 조금 늦게 따라 벤다.
    Twin,
    /// 세워 두면 함께 베고, 다시 누르면 자리를 바꾼다.
    Post,
    /// 맞힌 베기를 기억했다가 적을 쫓아가 이어서 다시 벤다.
    Chase,
}
impl Style {
    pub const ALL: [Self; 5] = [
        Self::Rewind,
        Self::Trail,
        Self::Twin,
        Self::Post,
        Self::Chase,
    ];
}
/// 그림자가 기억하는 베기의 수.
pub const MARKS: usize = 3;
/// 마지막으로 맞힌 뒤 이만큼 지나면 잊는다.
const FORGET: u16 = 240;
/// 이어 베는 간격. 그림자가 겹쳐 보일 만큼 짧다.
const BEAT: usize = 7;
/// 마지막에 띄운 적이 내 앞에 닿기까지. 엄지가 그림자에서 공격으로 돌아오는 시간이다.
const RETURN: f32 = 20.;
/// 쫓아가는 거리. 갈고리가 닿는 거리와 비슷하다.
const CHASE: f32 = 470.;
const TWIN_LAG: usize = 9;
const TWIN_TIME: u16 = 150;
const POST_TIME: u16 = 240;
const COOL: u16 = 240;
#[derive(Clone, Copy, Debug, PartialEq)]
enum Prey {
    Foe(usize),
    Bell,
}
/// 맞힌 베기 하나. `gap`은 맞는 순간 내 몸에서 맞은 것까지.
#[derive(Clone)]
struct Mark {
    poses: Vec<Pose>,
    gap: Vec2,
    prey: Prey,
}
#[derive(Clone)]
struct Cut {
    mark: Mark,
    wait: usize,
    at: usize,
    shift: Vec2,
    last: bool,
}
#[derive(Default)]
pub struct Shade {
    pub style: Style,
    /// 이번 틱에 보이는 그림자들.
    pub ghosts: Vec<Pose>,
    marks: Vec<Mark>,
    take: Vec<Pose>,
    hit: Option<(Vec2, Prey)>,
    pack: Vec<Cut>,
    age: u16,
    time: u16,
    cool: u16,
    post: Option<Pose>,
    id: u64,
    /// 그림자가 벤 횟수와 적에게 닿은 횟수.
    pub tries: u32,
    pub lands: u32,
    seen: u64,
    pub(crate) replayed: u64,
    pub(crate) landed: bool,
}
impl Shade {
    pub fn paint(&mut self, frame: crate::hook::Imprint) {
        if let Some(p) = self.take.last_mut() {
            p.frame = Some(frame);
        }
    }
    pub fn marks(&self) -> usize {
        self.marks.len() + self.hit.is_some() as usize
    }
    #[cfg(test)]
    pub fn posted(&self) -> bool {
        self.post.is_some()
    }
    pub fn busy(&self) -> bool {
        !self.pack.is_empty()
    }
    /// 내 검이 닿은 것을 적어 둔다. 한 번 휘두르는 동안 처음 것만 남긴다.
    fn struck(&mut self, from: Aabb, to: Aabb, prey: Prey) {
        if self.style == Style::Chase && self.hit.is_none() {
            self.hit = Some((mid(to) - mid(from), prey));
            self.age = 0;
        }
    }
    pub fn struck_foe(&mut self, from: Aabb, to: Aabb, i: usize) {
        self.struck(from, to, Prey::Foe(i));
    }
    pub fn struck_bell(&mut self, from: Aabb, to: Aabb) {
        self.struck(from, to, Prey::Bell);
    }
    /// 휘두르기가 끝났거나 끊겼다. 맞혔으면 기억한다.
    fn keep(&mut self) {
        let poses = std::mem::take(&mut self.take);
        if let Some((gap, prey)) = self.hit.take() {
            // 드는 동작 앞은 줄이고 거두는 동작은 버린다.
            let first = poses.iter().position(|p| p.hit.is_some());
            let end = poses.iter().rposition(|p| p.hit.is_some());
            if let (Some(a), Some(b)) = (first, end) {
                let poses = poses[a.saturating_sub(4)..(b + 4).min(poses.len())].to_vec();
                self.marks.push(Mark { poses, gap, prey });
                if self.marks.len() > MARKS {
                    self.marks.remove(0);
                }
            }
        }
    }
    pub fn ready(&self) -> bool {
        match self.style {
            Style::Chase => self.marks() > 0 && !self.busy(),
            Style::Post => self.post.is_some() || self.cool == 0,
            Style::Twin => self.cool == 0,
            _ => false,
        }
    }
    pub fn charge(&self) -> f32 {
        match self.style {
            Style::Chase => self.marks() as f32 / MARKS as f32,
            _ => 1. - self.cool as f32 / COOL as f32,
        }
    }
}
fn mid(b: Aabb) -> Vec2 {
    vec2(b.mid(), b.y + b.h * 0.5)
}
impl World {
    /// 되감기가 아닌 방식의 버튼. 처리했으면 참.
    pub fn call_shade(&mut self) -> bool {
        let style = self.echo.shade.style;
        if !matches!(style, Style::Twin | Style::Post | Style::Chase) {
            return false;
        }
        if !self.echo.shade.ready() || self.player.dash > 0 {
            return true;
        }
        let s = &mut self.echo.shade;
        match style {
            Style::Twin => (s.time, s.cool) = (TWIN_TIME, COOL),
            Style::Post => {
                if let Some(old) = s.post.take() {
                    let from = self.player.body;
                    self.player.body = old.body;
                    s.post = Some(Pose { body: from, ..old });
                    self.player.cancel();
                } else if let Some(p) = self.echo.newest() {
                    self.echo.shade.post = Some(p);
                    let s = &mut self.echo.shade;
                    (s.time, s.cool) = (POST_TIME, COOL);
                }
            }
            _ => {
                s.keep();
                let n = s.marks.len();
                s.pack = std::mem::take(&mut s.marks)
                    .into_iter()
                    .enumerate()
                    .map(|(i, mark)| Cut {
                        mark,
                        wait: i * BEAT,
                        at: 0,
                        shift: Vec2::ZERO,
                        last: i + 1 == n,
                    })
                    .collect();
                // 거두는 동작을 끊고 바로 다음 것을 할 수 있다.
                self.player.cancel();
            }
        }
        self.echo.uses += 1;
        self.events.push(Event::Lift);
        true
    }
    pub fn shade_step(&mut self, t: Tuning) {
        let Some(now) = self.echo.newest() else {
            return;
        };
        let s = &mut self.echo.shade;
        s.ghosts.clear();
        s.time = s.time.saturating_sub(1);
        s.cool = s.cool.saturating_sub(1);
        s.age = s.age.saturating_add(1);
        match s.style {
            Style::Twin if s.time > 0 => {
                if let Some(p) = self.echo.lagged(TWIN_LAG) {
                    self.echo.shade.ghosts.push(p);
                    self.sweep(p.hit, p.id, t);
                }
            }
            Style::Post => {
                if s.time == 0 {
                    s.post = None;
                }
                let Some(post) = s.post else {
                    return;
                };
                let near = self
                    .enemies
                    .iter()
                    .filter(|e| e.hp > 0)
                    .map(|e| e.body.mid() - post.body.mid())
                    .min_by(|a, b| a.abs().total_cmp(&b.abs()));
                let face = near.map_or(post.face, f32::signum);
                let hit = now.hit.map(|h| {
                    let x = if face > 0. {
                        post.body.right()
                    } else {
                        post.body.x - h.w
                    };
                    Aabb::new(x, post.body.y + h.y - now.body.y, h.w, h.h)
                });
                s.ghosts.push(Pose { hit, face, ..post });
                self.sweep(hit, now.id, t);
            }
            Style::Chase => self.chase(now, t),
            _ => {}
        }
    }
    /// 기록한 자리를 그대로 베는 그림자.
    fn sweep(&mut self, hit: Option<Aabb>, id: u64, t: Tuning) {
        let Some(hit) = hit else {
            return;
        };
        let s = &mut self.echo.shade;
        if s.seen != id {
            s.seen = id;
            s.tries += 1;
        }
        let mut landed = false;
        for e in &mut self.enemies {
            if hit.overlaps(e.body) && e.last_echo != id && e.hp > 0 {
                e.last_echo = id;
                e.damage();
                landed = true;
                self.events.push(Event::Hit);
                self.freeze = self.freeze.max(t.hitstop);
            }
        }
        self.echo.shade.lands += landed as u32;
    }
    fn chase(&mut self, now: Pose, t: Tuning) {
        let me = self.player.body;
        let s = &mut self.echo.shade;
        // 하던 베기를 찍는다. 새 베기로 넘어갔으면 앞의 것을 마무리한다.
        if s.take.last().is_some_and(|p| p.id != now.id) || self.player.attack_age.is_none() {
            s.keep();
        }
        if self.player.attack_age.is_some() {
            s.take.push(now);
        }
        if s.age > FORGET {
            s.marks.clear();
        }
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
                let ok = |i: usize| {
                    let e = &self.enemies[i];
                    e.hp > 0
                        && !matches!(e.motion, Motion::Held | Motion::Pulled)
                        && mid(e.body).distance(mid(me)) < CHASE
                };
                let prey = match c.mark.prey {
                    Prey::Foe(i) if i < self.enemies.len() && ok(i) => Some(Prey::Foe(i)),
                    Prey::Foe(_) => (0..self.enemies.len())
                        .filter(|&i| ok(i))
                        .min_by(|&a, &b| {
                            let d = |i: usize| mid(self.enemies[i].body).distance(mid(me));
                            d(a).total_cmp(&d(b))
                        })
                        .map(Prey::Foe),
                    Prey::Bell => Some(Prey::Bell),
                };
                let goal = match prey {
                    Some(Prey::Foe(i)) => Some(mid(self.enemies[i].body)),
                    Some(Prey::Bell) => Some(mid(crate::route::BELL)),
                    None => None,
                };
                if let Some(goal) = goal {
                    c.shift = goal - c.mark.gap - mid(c.mark.poses[strike].body);
                }
                if c.at == strike {
                    let s = &mut self.echo.shade;
                    s.tries += 1;
                    s.id += 1;
                    if let Some(Prey::Foe(i)) = prey {
                        s.lands += 1;
                        let e = &mut self.enemies[i];
                        e.damage();
                        self.events.push(Event::Hit);
                        let at = mid(e.body);
                        self.line.events.push(crate::hook::Event::Hit(at, c.last));
                        self.freeze = self.freeze.max(t.hitstop);
                        if e.light() && e.hp > 0 {
                            if c.last {
                                // 늘 같은 박자 뒤에 내 앞 한 걸음, 검이 닿는 높이로 온다.
                                let to = vec2(me.mid() + self.player.face * 48., mid(me).y);
                                let n = RETURN;
                                let v = (to - at) / n - vec2(0., 0.25 * (n + 1.));
                                e.send(Motion::Air, v.x, v.y);
                            } else {
                                e.send(Motion::Air, 0., -2.5);
                            }
                        }
                    }
                }
            }
            if let Some(p) = c.mark.poses.get(c.at) {
                self.echo.shade.ghosts.push(p.moved(c.shift));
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
    use crate::input::Actions;
    fn ring(style: Style) -> World {
        let mut w = World::new(1);
        w.echo.shade.style = style;
        (w.enemies[0].hp, w.enemies[0].max_hp) = (20, 20);
        w.player.body.x = 300.;
        w.enemies[0].body.x = 350.;
        w
    }
    fn go(w: &mut World, n: usize, a: Actions) {
        for i in 0..n {
            let edge = i == 0;
            w.step(
                Actions {
                    attack: a.attack && edge,
                    echo: a.echo && edge,
                    ..a
                },
                Tuning::default(),
            );
        }
    }
    fn cut() -> Actions {
        Actions {
            attack: true,
            ..Default::default()
        }
    }
    fn call() -> Actions {
        Actions {
            echo: true,
            ..Default::default()
        }
    }
    #[test]
    fn three_hits_come_back_as_three_and_never_feed_themselves() {
        let mut w = ring(Style::Chase);
        for _ in 0..3 {
            go(&mut w, 17, cut());
        }
        assert_eq!((w.enemies[0].hp, w.echo.shade.marks()), (17, 3));
        let (at, face) = (w.player.body.x, w.player.face);
        go(&mut w, 45, call());
        // 벽에 부딪힌 피해가 없으니 그림자의 셋뿐이다.
        assert_eq!(w.enemies[0].hp, 14);
        assert_eq!((w.echo.shade.tries, w.echo.shade.lands), (3, 3));
        assert_eq!(w.echo.shade.marks(), 0);
        assert_eq!((w.player.body.x, w.player.face), (at, face));
        go(&mut w, 1, call());
        assert_eq!(w.echo.uses, 1);
    }
    #[test]
    fn a_miss_is_not_remembered_and_old_hits_fade() {
        let mut w = ring(Style::Chase);
        w.enemies[0].body.x = 700.;
        go(&mut w, 17, cut());
        assert_eq!(w.echo.shade.marks(), 0);
        w.enemies[0].body.x = 350.;
        go(&mut w, 17, cut());
        assert_eq!(w.echo.shade.marks(), 1);
        w.enemies.clear();
        w.enemies
            .push(crate::enemy::Enemy::new(crate::enemy::Kind::Dummy, 900.));
        go(&mut w, FORGET as usize + 10, Actions::default());
        assert_eq!(w.echo.shade.marks(), 0);
    }
    /// 쓰러진 적의 몫은 곁의 다음 적에게 간다.
    #[test]
    fn spare_cuts_move_on_to_the_next_enemy() {
        let mut w = ring(Style::Chase);
        w.enemies
            .push(crate::enemy::Enemy::new(crate::enemy::Kind::Dummy, 600.));
        w.enemies[0].hp = 3;
        go(&mut w, 17, cut());
        go(&mut w, 17, cut());
        assert_eq!((w.enemies[0].hp, w.enemies[1].hp), (1, 99));
        go(&mut w, 45, call());
        assert_eq!((w.enemies[0].hp, w.enemies[1].hp), (0, 98));
    }
}
