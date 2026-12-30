//! 첫 접수에서 문지기까지. 안내를 읽었는지와 실제로 얻었는지는 별개다.
use crate::{
    hook::{Cell, Tile},
    input::Actions,
    route::{Room, TO_HALL},
    world::{Event, World},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Chapter {
    Search,
    Carry,
    Filed,
    Dodge,
    Echo,
    /// 문지기 이후. 독립 연습 장면도 모든 조작을 쓴다.
    #[default]
    Hook,
}
use Chapter::*;
pub const GLOVE: f32 = 780.;
impl Chapter {
    pub fn read(s: &str) -> Option<Self> {
        [Search, Carry, Filed, Dodge, Echo, Hook]
            .get(s.parse::<usize>().ok()?)
            .copied()
    }
    pub fn permits(self, key: usize) -> bool {
        match key {
            2 => self >= Dodge,
            3 => self >= Echo,
            4 => self == Hook,
            _ => true,
        }
    }
}
impl World {
    pub fn story() -> Self {
        let mut w = Self::fresh();
        w.route.chapter = Search;
        w.station();
        w.player.body.y -= 264.;
        w.player.vy = 4.;
        w.player.grounded = false;
        w.line.start(&w.player);
        w
    }
    /// 첫 거리와 넓은 도시의 경계는 실제 벽이다. 되살아날 때도 같은 길을 만든다.
    pub(crate) fn station(&mut self) {
        let chapter = self.route.chapter;
        if chapter != Hook {
            self.enemies.clear();
            for y in 45..54 {
                self.line.map.set(Cell(23, y), Tile::Stone);
            }
        }
        if chapter != Search {
            for y in 51..54 {
                self.line.map.set(Cell(16, y), Tile::Air);
            }
        }
    }
    pub(crate) fn lesson_input(&self, mut a: Actions) -> Actions {
        let ch = self.route.chapter;
        if ch < Dodge {
            a.dodge = false;
            a.aim = 0;
            a.drop = false;
            a.attack &= self.player.attack_age.is_none();
        }
        if ch < Echo {
            a.echo = false;
        }
        if ch < Hook {
            a.hook = false;
            a.hook_held = false;
        }
        a
    }
    pub(crate) fn milestone(&mut self) {
        let r = &mut self.route;
        let p = &self.player;
        let x = p.body.mid();
        let floor = p.grounded && p.body.bottom() == self.line.map.start.y;
        let next = match (r.room, r.chapter) {
            (Room::City, Search) if floor && (x - GLOVE).abs() < 32. => Carry,
            (Room::City, Carry) if floor && (x - TO_HALL).abs() < 45. => Filed,
            (Room::B, Filed) if x >= 120. => Dodge,
            (Room::C, Dodge) if r.ability => Echo,
            (Room::D, Echo) if r.boss => Hook,
            _ => return,
        };
        r.chapter = next;
        r.news = if next == Filed { 270 } else { 180 };
        if next == Carry {
            self.station();
        }
        if next == Filed {
            self.player.look_ticks = 0;
        }
        if next != Echo {
            self.events.push(Event::Unlock);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        guide::{Guide, Step},
        route::Room::*,
        tuning::Tuning,
    };

    #[test]
    fn descent_and_skipping_do_not_bypass_the_station() {
        let mut w = World::story();
        let mut g = Guide::default();
        g.learned = u8::MAX;
        let floor = w.line.map.start.y;
        let mut contacts = 0;
        for tick in 0..150 {
            let before = w.player.body.bottom();
            let a = Actions {
                vertical: -1,
                aim: -1,
                dodge: true,
                hook: true,
                hook_held: true,
                echo: true,
                attack: tick > 40,
                ..Default::default()
            };
            assert_eq!(w.heed(&a, 1. / 60., false), 1. / 60.);
            w.step(a, Tuning::default());
            let p = &w.player;
            assert!(p.body.bottom() >= before && p.body.bottom() <= floor);
            if p.grounded && before < floor {
                contacts += 1;
            }
            assert_eq!((p.dash, p.aim, w.echo.uses), (0, 0, 0));
            assert!(p.chain <= 1 && !w.line.hanging() && !w.echo.ready());
            assert_eq!(g.step(&w), Step::Route);
        }
        assert_eq!(contacts, 1);
        assert_eq!((w.route.room, w.route.chapter), (City, Search));
        assert!(!w.route.at_gate(&w.player.body, &w.line));
    }
    #[test]
    fn street_to_gatekeeper_in_order() {
        let mut w = World::story();
        let mut back = false;
        for _ in 0..500 {
            let x = w.player.body.x;
            let jump = if back {
                (540. ..586.).contains(&x)
            } else {
                (360. ..395.).contains(&x)
            };
            let a = Actions {
                axis: if back { -1. } else { 1. },
                jump: jump && w.player.grounded,
                jump_held: true,
                attack: !back && x > 580.,
                ..Default::default()
            };
            w.step(a, Tuning::default());
            if !back && w.route.chapter == Carry {
                w.wake();
                assert_eq!(w.player.body.mid(), GLOVE);
                back = true;
            }
            if w.route.chapter == Filed {
                break;
            }
        }
        assert_eq!(w.route.chapter, Filed);
        w.wake();
        for tick in 0..100 {
            w.step(
                Actions {
                    vertical: if tick > 2 { -1 } else { 0 },
                    ..Default::default()
                },
                Tuning::default(),
            );
            if w.route.room == A {
                break;
            }
        }
        assert_eq!(w.route.room, A);
        for _ in 0..620 {
            w.step(
                Actions {
                    axis: 1.,
                    ..Default::default()
                },
                Tuning::default(),
            );
            let r = &w.route;
            assert!(!r.chapter.permits(4));
            if r.room == B && w.player.body.mid() >= 120. {
                assert_eq!(r.chapter, Dodge);
            }
            if r.room == F {
                break;
            }
        }
        assert_eq!((w.route.room, w.route.chapter), (F, Echo));
        crate::route::cross(&mut w, |_| {});
        assert_eq!(w.route.room, D);
        assert!(!w.route.chapter.permits(4));
        for foe in &mut w.enemies {
            foe.hp = 0;
        }
        w.step(Actions::default(), Tuning::default());
        assert!(w.route.boss && w.route.chapter.permits(4));
        w.respawn();
        assert!(w.route.chapter.permits(4));
        w.enter(City, 0.);
        assert_eq!(w.line.map.get(Cell(23, 53)), Tile::Air);
        assert!(!w.enemies.is_empty());
    }
}
