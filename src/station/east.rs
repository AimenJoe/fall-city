//! 집수장 동쪽 반사경. 태엽은 손잡이를 당긴 동작만 기억한다.
use super::*;
use crate::opening::Target;

pub const WINCH: f32 = 730.;
pub const BOX_X: f32 = 460.;
pub const BRAKE: std::ops::Range<f32> = 526. ..655.;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum East {
    #[default]
    Down,
    Lit,
    Bag,
    Sent,
}
impl East {
    pub fn code(self) -> &'static str {
        match self {
            Self::Down => "down",
            Self::Lit => "lit",
            Self::Bag => "bag",
            Self::Sent => "sent",
        }
    }
    pub fn read(s: &str) -> Self {
        match s {
            "lit" => Self::Lit,
            "bag" => Self::Bag,
            "sent" => Self::Sent,
            _ => Self::Down,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Service {
    pub pull: u8,
    pub latch: u8,
    pub motion: u8,
}
impl World {
    pub fn on_brake(&self) -> bool {
        let b = self.player.body;
        self.player.grounded && b.bottom() == 2800. && BRAKE.contains(&b.mid())
    }
    pub fn east_target(&self) -> Option<Target> {
        let r = &self.route;
        if !r.works_open() || !r.ability || !r.finds.drained || !self.player.grounded {
            return None;
        }
        let b = self.player.body;
        if b.bottom() == 2800. && (b.mid() - WINCH).abs() <= 62. {
            match r.finds.east {
                East::Down => Some(Target::Winch),
                East::Lit if r.service.motion == 0 => Some(Target::Bag),
                _ => None,
            }
        } else if r.finds.east == East::Bag && b.bottom() == 2840. && (b.mid() - BOX_X).abs() <= 50.
        {
            Some(Target::Send)
        } else {
            None
        }
    }
    pub(crate) fn service_mirror(&mut self, interact: bool) {
        if !self.route.works_open() || !self.route.ability || !self.route.finds.drained {
            return;
        }
        let target = if interact { self.nearby() } else { None };
        let on_brake = self.on_brake();
        let r = &mut self.route;
        let s = &mut r.service;
        s.motion = s.motion.saturating_sub(1);
        s.pull = s.pull.saturating_sub(1);
        s.latch = s.latch.saturating_sub(1);
        if r.finds.east == East::Down && self.echo.ghost.is_some_and(|g| g.pulled) {
            s.latch = 72;
        }
        let next = match (r.finds.east, target) {
            (East::Down, _) if on_brake && s.latch > 0 => {
                s.latch = 0;
                s.pull = 0;
                s.motion = 36;
                East::Lit
            }
            (East::Down, Some(Target::Winch)) => {
                s.pull = crate::echo::DELAY as u8;
                return;
            }
            (East::Lit, Some(Target::Bag)) => East::Bag,
            (East::Bag, Some(Target::Send)) => {
                s.motion = 144;
                East::Sent
            }
            _ => return,
        };
        r.finds.east = next;
        self.events.push(Event::Lift);
    }
    pub fn east_hint(&self) -> Option<usize> {
        let r = &self.route;
        if !r.works_open() || !r.ability || !r.finds.drained {
            return None;
        }
        let b = self.player.body;
        if !(400. ..820.).contains(&b.mid()) || b.bottom() < 2660. {
            return None;
        }
        match r.finds.east {
            East::Down if r.service.latch > 0 => Some(3),
            East::Down if r.service.pull > 0 => Some(2),
            East::Down if self.on_brake() => Some(0),
            East::Down if self.east_target().is_some() => Some(1),
            East::Lit if r.service.motion > 0 => None,
            East::Lit if self.east_target().is_some() => Some(4),
            East::Lit => Some(8),
            East::Bag if self.east_target().is_some() => Some(6),
            East::Bag => Some(5),
            East::Sent if (1..95).contains(&r.service.motion) => Some(7),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_tests::{run, STILL};
    #[test]
    fn market_canopy_before_or_after_east() {
        for e in [East::Down, East::Lit, East::Bag, East::Sent] {
            let mut w = setup();
            w.route.finds.east = e;
            w.route.ability = e != East::Down;
            w.route.finds.drained = e != East::Down;
            w.station();
            w.stand(vec2(1770., 2080.));
            run(&mut w, STILL, 4);
            let mut hooked = false;
            for i in 0..150 {
                hooked |= w.line.hanging();
                let jump = w.line.hanging() && w.player.body.bottom() < 1850.;
                run(
                    &mut w,
                    Actions {
                        hook: i == 0,
                        hook_held: i < 6,
                        lean: vec2(0., -1.),
                        jump,
                        jump_held: true,
                        ..STILL
                    },
                    1,
                );
                if w.player.grounded && w.player.body.bottom() <= 1720. {
                    break;
                }
            }
            assert!(
                hooked && w.player.grounded && w.player.body.bottom() <= 1720.,
                "{hooked} {:?}",
                w.player.body
            );
            assert_eq!(w.route.finds.east, e);
        }
    }
    fn setup() -> World {
        let mut w = World::story();
        let r = &mut w.route;
        r.chapter = Hook;
        r.slipped = true;
        r.bell = Some(11);
        r.gate = true;
        r.boss = true;
        r.ability = true;
        r.finds.drained = true;
        w.station();
        w.stand(vec2(570., 2800.));
        run(&mut w, STILL, 110);
        assert!(w.echo.ready() && w.on_brake());
        w
    }
    fn walk(w: &mut World, x: f32) {
        let axis = (x - w.player.body.mid()).signum();
        for _ in 0..80 {
            if (x - w.player.body.mid()) * axis <= 0. {
                break;
            }
            run(w, Actions { axis, ..STILL }, 1);
        }
        run(w, STILL, 10);
        assert!((w.player.body.mid() - x).abs() < 30.);
    }
    #[test]
    fn east_replays_a_real_pull_not_a_visit() {
        for touch in [false, true] {
            let mut w = setup();
            walk(&mut w, WINCH);
            assert_eq!(w.nearby(), Some(Target::Winch));
            run(
                &mut w,
                Actions {
                    use_near: Some(Target::Send),
                    ..STILL
                },
                1,
            );
            assert_eq!(w.route.service.pull, 0);
            if touch {
                run(
                    &mut w,
                    Actions {
                        use_near: Some(Target::Winch),
                        ..STILL
                    },
                    1,
                );
            } else {
                run(
                    &mut w,
                    Actions {
                        vertical: -1,
                        ..STILL
                    },
                    18,
                );
            }
            assert!(w.echo.newest().unwrap().pulled);
            assert_eq!(w.route.finds.east, East::Down);
            run(
                &mut w,
                Actions {
                    echo: true,
                    ..STILL
                },
                1,
            );
            run(&mut w, STILL, 145);
            assert!(w.route.finds.drained && w.on_brake());
            assert_eq!(w.route.finds.east, East::Lit);
            walk(&mut w, WINCH);
            run(
                &mut w,
                Actions {
                    use_near: Some(Target::Winch),
                    ..STILL
                },
                1,
            );
            assert_eq!(w.route.finds.east, East::Lit);
            run(
                &mut w,
                Actions {
                    use_near: Some(Target::Bag),
                    ..STILL
                },
                1,
            );
            assert_eq!(w.route.finds.east, East::Bag);
            walk(&mut w, BOX_X);
            run(
                &mut w,
                Actions {
                    use_near: Some(Target::Send),
                    ..STILL
                },
                1,
            );
            assert_eq!(w.route.finds.east, East::Sent);
            run(
                &mut w,
                Actions {
                    echo: true,
                    ..STILL
                },
                1,
            );
            run(&mut w, STILL, 135);
            assert_eq!(w.route.finds.east, East::Sent);
            assert!(w.route.finds.drained);
        }
    }

    #[test]
    fn east_missing_one_hand_and_retry() {
        let mut w = setup();
        walk(&mut w, WINCH);
        run(
            &mut w,
            Actions {
                echo: true,
                ..STILL
            },
            1,
        );
        run(&mut w, STILL, 165);
        assert_eq!(w.route.finds.east, East::Down);
        walk(&mut w, WINCH);
        run(&mut w, STILL, 100);
        run(
            &mut w,
            Actions {
                use_near: Some(Target::Winch),
                ..STILL
            },
            1,
        );
        run(
            &mut w,
            Actions {
                echo: true,
                ..STILL
            },
            1,
        );
        run(&mut w, STILL, 130);
        assert!(w.route.service.latch > 0);
        assert_eq!(w.route.finds.east, East::Down);
        run(&mut w, STILL, 90);
        walk(&mut w, 570.);
        assert_eq!(w.route.finds.east, East::Down);
        w.respawn();
        assert_eq!(w.route.service.latch, 0);
    }
}
