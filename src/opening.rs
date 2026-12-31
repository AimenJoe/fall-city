//! 첫 장면(docs/story/scenario.md 1막). 장갑을 돌려주고, 줄을 당기고, 집이 따라온다.
//! 사고는 플레이어가 당긴 끝에 일어난다. 그 전에는 어디로 가라고도, 무엇을 구하라고도 하지 않는다.
use crate::{
    hook::Event as Scene,
    input::Actions,
    station::Chapter,
    world::{Event, World},
};
use macroquad::math::vec2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Beat {
    /// 창구에서 장갑의 짝을 맞추고 도장을 찍는다. 보는 장면이다.
    #[default]
    Match,
    /// 세탁소에서 목도리를 빨랫줄에 걸어 보낸다. 가서 잡는다.
    Scarf,
    /// 잡은 줄을 왼쪽으로 당긴다.
    Pull,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Opening {
    pub beat: Beat,
    /// 이 박자가 시작하고 지난 틱.
    pub age: u16,
    /// 줄을 당긴 몫(0~1).
    pub pull: f32,
    /// 줄을 잡은 자리.
    from: f32,
}
/// 장갑을 뒤집는 때, 도장을 찍는 때, 손님이 물러나는 때.
pub const TURN: u16 = 110;
pub const STAMP: u16 = 210;
const DONE: u16 = 270;
/// 눌러서 다음 때로 넘길 수 있기까지. 메뉴를 고른 손이 첫 줄을 지우지 않는다.
const HOLD: u16 = 30;
/// 목도리가 걸린 자리.
pub const SCARF: f32 = 330.;
/// 다 당기면 물러선 거리와, 그만큼 끌려온 집.
pub const BACK: f32 = 112.;
pub const DRAG: f32 = 86.;
/// 손이 목도리에 닿는 거리.
const GRASP: f32 = 26.;
/// 한 틱에 물러서는 걸음.
const STEP: f32 = 0.9;

impl Opening {
    fn turn(&mut self, beat: Beat) {
        (self.beat, self.age) = (beat, 0);
    }
    /// 줄을 쥐고 물러선 자리.
    pub fn stood(&self) -> f32 {
        self.from - BACK * self.pull
    }
    /// 다음 때.
    fn mark(&self) -> u16 {
        [TURN, STAMP, DONE]
            .into_iter()
            .find(|&m| m > self.age)
            .unwrap_or(DONE)
    }
}
impl World {
    /// 첫 장면이 아직 끝나지 않았는가.
    pub fn opening(&self) -> Option<Opening> {
        let r = &self.route;
        (r.continuous && r.room.open() && r.chapter == Chapter::Search).then_some(r.opening)
    }
    /// 첫 장면의 한 틱. 줄을 쥔 동안에는 몸을 여기서 움직이고 참을 돌려준다.
    pub(crate) fn open_scene(&mut self) -> bool {
        let Some(mut o) = self.opening() else {
            return false;
        };
        o.age = o.age.saturating_add(1);
        let a = self.pending;
        let mut held = false;
        match o.beat {
            Beat::Match => {
                self.pending = Actions::default();
                // 창구 너머 손님을 본다.
                self.player.face = -1.;
                let since = o.age
                    - [0, TURN, STAMP]
                        .into_iter()
                        .rfind(|&m| m <= o.age)
                        .unwrap_or(0);
                if (a.attack || a.jump) && since >= HOLD {
                    o.age = o.mark();
                }
                if o.age == STAMP {
                    self.events.push(Event::Unlock);
                }
                if o.age >= DONE {
                    o.turn(Beat::Scarf);
                }
            }
            Beat::Scarf => {
                self.pending.attack = false;
                let p = &mut self.player;
                // 손이 닿을 만큼 다가서면 잡는다. 지나쳐 가지는 못한다.
                if p.body.mid() >= SCARF - GRASP {
                    p.body.x = p.body.x.min(SCARF - p.body.w * 0.5);
                    self.pending.axis = self.pending.axis.min(0.);
                    p.vx = p.vx.min(0.);
                    if p.grounded {
                        // 걷던 몸은 손이 줄에 닿은 그 자리에서 멎는다.
                        o.from = p.body.mid();
                        o.turn(Beat::Pull);
                        self.pending = Actions::default();
                    }
                }
            }
            Beat::Pull => {
                held = true;
                // 이 틱은 줄의 규칙을 거치지 않으므로, 지난 틱에 울린 것을 여기서 비운다.
                self.line.events.clear();
                self.pending = Actions::default();
                let before = o.pull;
                let on = a.axis < -0.3;
                if on {
                    o.pull = (o.pull + STEP / BACK).min(1.);
                }
                let p = &mut self.player;
                p.body.x = o.stood() - p.body.w * 0.5;
                (p.vx, p.vy, p.face, p.grounded) = (if on { -STEP } else { 0. }, 0., 1., true);
                // 돌을 긁으며 끌려온다. 뒤로 갈수록 크게 울린다.
                let house = vec2(400. - DRAG * o.pull, p.body.bottom());
                for (at, jolt) in [(0.1, 0.25), (0.35, 0.35), (0.6, 0.5), (0.85, 0.7)] {
                    if before < at && o.pull >= at {
                        self.line.events.push(Scene::Crash(house, jolt));
                    }
                }
                if o.pull >= 1. {
                    self.route.chapter = Chapter::Filed;
                    self.route.news = crate::station::FILED;
                    self.player.vx = 0.;
                    self.player.look_ticks = 0;
                }
            }
        }
        self.route.opening = o;
        held
    }
}

/// 장갑을 돌려주고 줄을 끝까지 당긴 세계. 집이 막 떨어지려 한다.
#[cfg(test)]
pub(crate) fn dragged() -> World {
    let mut w = World::story();
    for _ in 0..900 {
        let Some(o) = w.opening() else { break };
        let a = Actions {
            axis: if o.beat == Beat::Pull { -1. } else { 1. },
            ..Default::default()
        };
        w.step(a, Default::default());
    }
    assert!(w.opening().is_none());
    w
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::Tuning;

    fn go(w: &mut World, a: Actions, n: usize) {
        for _ in 0..n {
            w.step(a, Tuning::default());
        }
    }
    /// 가만히 있어도 장갑은 돌아가지만, 줄은 당기는 손이 있어야 온다. 놓으면 그 자리에 멎는다.
    #[test]
    fn the_house_comes_only_as_far_as_it_is_pulled() {
        let mut w = World::story();
        let still = Actions::default();
        let left = Actions { axis: -1., ..still };
        let right = Actions { axis: 1., ..still };
        assert!(w.player.grounded || w.line.map.start.y == w.player.body.bottom());
        go(&mut w, right, 100);
        assert_eq!(w.player.body.mid(), w.line.map.start.x);
        go(&mut w, still, 200);
        assert_eq!(w.opening().unwrap().beat, Beat::Scarf);
        go(&mut w, still, 300);
        assert_eq!(w.opening().unwrap().beat, Beat::Scarf);
        go(&mut w, right, 120);
        assert_eq!(w.opening().unwrap().beat, Beat::Pull);
        go(&mut w, still, 200);
        assert_eq!(w.opening().unwrap().pull, 0.);
        go(&mut w, left, 60);
        let half = w.opening().unwrap().pull;
        go(&mut w, still, 60);
        assert!(half > 0.3 && w.opening().unwrap().pull == half);
        go(&mut w, left, 120);
        assert!(w.opening().is_none() && w.telling());
        assert_eq!((w.player.hp, w.player.grounded), (6, true));
    }
    /// 연타하는 손도 줄마다 반 초는 본다. 뛰어서 목도리를 넘어가지 못한다.
    #[test]
    fn a_mashing_hand_reaches_the_rope_without_passing_it() {
        let mut w = World::story();
        let mut ticks = 0;
        while w.opening().is_some_and(|o| o.beat != Beat::Pull) {
            let a = Actions {
                axis: 1.,
                jump: ticks % 7 == 0,
                jump_held: true,
                attack: ticks % 5 == 0,
                dodge: ticks % 11 == 0,
                ..Default::default()
            };
            w.step(a, Tuning::default());
            assert!(w.player.body.mid() <= SCARF + 9., "{}", w.player.body.mid());
            ticks += 1;
            assert!(ticks < 900);
        }
        assert!(ticks > 3 * i32::from(HOLD));
    }
}
