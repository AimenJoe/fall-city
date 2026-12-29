//! The room owns health, collision and saves. The tether owns aim, flight,
//! tension and the articulated CEL pose. Both advance on the same clock.
use super::*;
use crate::{
    combat::Motion,
    enemy::{Enemy, Phase},
    input::Actions,
    player::Player,
    route::Route,
    tuning::Tuning,
    world::World,
};

impl Stage {
    pub fn street() -> Self {
        let mut s =
            Self::with(&("........................\n".repeat(12) + "########################"));
        // Overhead cables are one-way targets, never invisible solid ceilings.
        for x in 0..24 {
            s.map.set(Cell(x, 4), Tile::Plank);
        }
        s
    }
    fn project(&mut self, p: &Player, enemies: &[Enemy], route: &Route) {
        let h = &mut self.hero;
        h.at = vec2(p.body.mid() - BODY.x / 2., p.body.bottom() - BODY.y);
        h.v = vec2(p.vx, p.vy);
        h.face = p.face;
        h.hp = p.hp;
        h.ground = p.grounded;
        h.hurt = p.hurt;
        h.holding = None;
        for y in 0..12 {
            self.map.set(
                Cell(17, y),
                if route.room == crate::route::Room::F && !route.gate && route.chime == 0 {
                    Tile::Stone
                } else if y == 4 {
                    Tile::Plank
                } else {
                    Tile::Air
                },
            );
        }
        self.foes.truncate(enemies.len());
        for (i, e) in enemies.iter().enumerate() {
            let foot = vec2(e.body.mid(), e.body.bottom());
            let light = e.light();
            let kind = if light { Kind::Crab } else { Kind::Guard };
            if i == self.foes.len() {
                self.foes.push(Foe::new(kind, foot));
            }
            let f = &mut self.foes[i];
            f.kind = kind;
            f.at = foot - f.size() * vec2(0.5, 1.);
            f.face = e.face;
            f.v = vec2(e.vx, e.vy);
            f.ground = e.body.bottom() >= 480.;
            f.age = e.age.into();
            f.mood = if e.hp == 0
                || matches!(
                    e.kind,
                    crate::enemy::Kind::Dummy | crate::enemy::Kind::Flyer
                ) {
                Mood::Dead
            } else if e.motion == Motion::Held {
                h.holding = Some(i);
                Mood::Held
            } else if e.motion == Motion::Pulled {
                Mood::Pulled
            } else if e.flung() {
                Mood::Flung
            } else {
                match e.phase {
                    Phase::Tell => Mood::Tell,
                    Phase::Attack => Mood::Strike,
                    Phase::Recover => Mood::Rest,
                    Phase::Stagger => Mood::Stunned,
                    _ => Mood::Walk,
                }
            };
        }
    }
    pub fn sync(
        &mut self,
        p: &Player,
        enemies: &[Enemy],
        route: &Route,
        weapon: crate::combat::Weapon,
        t: Tuning,
    ) {
        self.weapon = weapon;
        self.project(p, enemies, route);
        let h = &mut self.hero;
        h.chain = p.chain;
        h.swing_dir = if p.aim == 0 {
            vec2(p.face, 0.)
        } else {
            vec2(0., p.aim as f32)
        };
        // Keep each weapon's actual hit window aligned with the painted arc.
        h.swing = p.attack_age.map(|age| {
            let wind = p.windup(t);
            if age < wind {
                age * h.windup() / wind
            } else if age < wind + t.active {
                h.windup() + (age - wind) * T.active / t.active
            } else {
                let end = h.windup() + T.active;
                end + (age - wind - t.active) * (h.duration() - end) / p.recovery(t)
            }
        });
    }
}
impl World {
    pub fn tether(&mut self, a: &mut Actions) {
        let s = &mut self.line;
        s.events.clear();
        // Play copied the previous hit stop for display. Only new rope impacts can stop time.
        s.freeze = 0;
        let p = &mut self.player;
        s.project(p, &self.enemies, &self.route);
        s.hero.was = s.hero.at;
        s.hero.thrown = s.hero.thrown.saturating_sub(1);
        for f in &mut s.foes {
            f.was = f.at;
        }
        let raw = a.lean;
        s.stick = if !a.hook
            && raw.length() >= 0.35
            && s.stick.length() >= 0.35
            && s.stick.angle_between(raw).abs() < 0.2
        {
            s.stick.lerp(raw, 0.42).normalize_or_zero() * raw.length()
        } else {
            raw
        };
        if a.dodge || a.echo || p.dash > 0 || p.hurt > 40 {
            s.rope = Rope::Idle;
        } else {
            if a.hook {
                p.cancel();
                s.hero.hook_buffer = 1;
                a.attack = false;
            }
            s.hooks_tick(Input {
                stick: s.stick,
                hook: a.hook,
                hook_held: a.hook_held,
                #[cfg(test)]
                jump: false,
                #[cfg(test)]
                jump_held: false,
                #[cfg(test)]
                attack: false,
            });
            if s.hanging() && a.jump {
                s.release(true);
                p.cancel();
                a.jump = false;
                p.grounded = false;
                p.coyote = 0;
                p.rising = true;
            }
            if s.hanging() {
                s.tension(a.axis);
                p.rising = true;
            }
            p.vx = s.hero.v.x;
            p.vy = s.hero.v.y;
            if a.hook {
                p.face = s.hero.face;
            }
            self.freeze = self.freeze.max(std::mem::take(&mut s.freeze));
        }
        p.tethered = s.hanging();
        for (i, e) in self.enemies.iter_mut().enumerate() {
            let f = &s.foes[i];
            if matches!(s.rope, Rope::Yank { foe, .. } if foe == i) {
                if e.motion != Motion::Pulled {
                    e.send(Motion::Pulled, 0., 0.);
                }
                e.body.x = (f.mid().x - e.body.w / 2.).clamp(0., 960. - e.body.w);
                e.body.y = (f.at.y + f.size().y).min(480.) - e.body.h;
            } else if e.motion == Motion::Pulled {
                if s.hero.holding == Some(i) {
                    e.send(Motion::Held, 0., 0.);
                    self.fight.show(crate::combat::Move::Grip, e.body);
                } else {
                    e.send(Motion::Air, 0., 0.);
                }
            } else if e.motion == Motion::Held && f.mood == Mood::Flung {
                e.send(Motion::Thrown, f.v.x, f.v.y);
                self.fight.show(crate::combat::Move::Throw, e.body);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tick(w: &mut World, a: Actions) {
        w.step(a, Tuning::default());
    }
    fn fire() -> Actions {
        Actions {
            hook: true,
            ..Default::default()
        }
    }
    #[test]
    fn first_room_swing_release_and_exit() {
        let mut w = World::new(7);
        tick(&mut w, fire());
        for _ in 0..25 {
            tick(&mut w, Default::default());
        }
        assert!(w.line.hanging() && !w.player.grounded);
        assert_eq!(w.player.dash, 0);
        assert_eq!(w.echo.uses, 0);
        tick(
            &mut w,
            Actions {
                jump: true,
                ..Default::default()
            },
        );
        assert!(!w.line.hanging() && w.player.vy < 0.);
        for _ in 0..270 {
            tick(
                &mut w,
                Actions {
                    axis: 1.,
                    ..Default::default()
                },
            );
            if w.route.room == crate::route::Room::B {
                break;
            }
        }
        assert_eq!(w.route.room, crate::route::Room::B);
        assert_eq!(w.line.rope, Rope::Idle);
        assert_eq!(w.line.hero.at.x + 15., w.player.body.mid());
    }
    #[test]
    fn a_hook_does_not_bypass_the_belfry_or_outlive_recall() {
        let mut w = World::new(9);
        for i in 0..160 {
            tick(
                &mut w,
                Actions {
                    axis: 1.,
                    lean: Vec2::X,
                    hook: i % 40 == 0,
                    ..Default::default()
                },
            );
            assert!(w.player.body.right() <= crate::route::GATE.x);
            assert!(!w.route.gate);
        }
        tick(
            &mut w,
            Actions {
                echo: true,
                ..Default::default()
            },
        );
        assert_eq!(w.echo.uses, 1);
        assert_eq!(w.line.rope, Rope::Idle);
    }
    #[test]
    fn airborne_cut_and_dodge_breakout() {
        let mut w = World::new(7);
        tick(&mut w, fire());
        for _ in 0..23 {
            tick(&mut w, Default::default());
        }
        tick(
            &mut w,
            Actions {
                attack: true,
                aim: 1,
                ..Default::default()
            },
        );
        assert!(w.line.hanging());
        assert_eq!(w.line.hero.swing_dir, Vec2::Y);
        for _ in 0..23 {
            tick(&mut w, Default::default());
        }
        tick(
            &mut w,
            Actions {
                dodge: true,
                ..Default::default()
            },
        );
        assert_eq!(w.line.rope, Rope::Idle);
        assert!(w.player.dash > 0);
    }
    #[test]
    fn hit_stop_expires_with_the_presentation_clock_running() {
        let mut w = World::new(0);
        w.player.body.x = 275.;
        let advance = |w: &mut World, attack| {
            let before = w.ticks;
            tick(
                w,
                Actions {
                    attack,
                    ..Default::default()
                },
            );
            // main calls Play::tick on live steps only.
            if w.ticks != before {
                w.line.freeze = w.freeze;
            }
        };
        for n in 0..15 {
            advance(&mut w, n == 0);
            if w.enemies[0].hp < 99 {
                break;
            }
        }
        assert_eq!(w.enemies[0].hp, 98);
        assert!(w.freeze > 0);
        let hit = w.ticks;
        for _ in 0..60 {
            advance(&mut w, false);
        }
        assert!(w.ticks - hit > 50, "advanced {}", w.ticks - hit);
    }

    #[test]
    fn interrupted_yank_lands_inside_the_room() {
        for delay in 0..=3 {
            for dodge in [true, false] {
                let mut w = World::new(1);
                w.enemies[0].body.x = 370.;
                tick(&mut w, fire());
                for _ in 0..30 {
                    if w.enemies[0].motion == Motion::Pulled {
                        break;
                    }
                    tick(&mut w, Default::default());
                }
                let start = w.ticks;
                for _ in 0..15 {
                    if w.ticks == start + delay && w.freeze == 0 {
                        break;
                    }
                    tick(&mut w, Default::default());
                }
                assert_eq!(w.ticks, start + delay);
                assert_eq!(w.enemies[0].motion, Motion::Pulled);
                if !dodge {
                    assert!(w.player.hurt_by(370.));
                }
                tick(
                    &mut w,
                    Actions {
                        dodge,
                        ..Default::default()
                    },
                );
                assert_ne!(w.enemies[0].motion, Motion::Pulled);
                for _ in 0..30 {
                    let b = w.enemies[0].body;
                    assert!(
                        b.x >= 0. && b.right() <= 960. && b.bottom() <= 480.,
                        "delay {delay} dodge {dodge} foot {}",
                        b.bottom()
                    );
                    tick(&mut w, Default::default());
                }
                assert_eq!(w.enemies[0].body.bottom(), 480.);
            }
        }
    }

    #[test]
    fn market_yank_throw_or_escape() {
        for throw in [true, false] {
            let mut w = World::new(1);
            w.enemies[0].body.x = 370.;
            tick(&mut w, fire());
            for _ in 0..40 {
                tick(&mut w, Default::default());
                if w.holding() {
                    break;
                }
            }
            assert!(w.holding());
            while w.enemies[0].age < 107 {
                tick(&mut w, Default::default());
                assert!(w.holding());
            }
            tick(&mut w, if throw { fire() } else { Default::default() });
            assert!(!w.holding());
            assert_eq!(w.line.throws, u32::from(throw));
            assert_eq!(w.enemies[0].flung(), throw);
        }
    }
    #[test]
    fn three_buffered_cuts_align_with_painted_frames() {
        for weapon in crate::combat::Weapon::ALL {
            let mut w = World::new(7);
            w.weapon = weapon;
            let t = weapon.tune(Tuning::default());
            for n in 1..=3 {
                tick(
                    &mut w,
                    Actions {
                        attack: true,
                        ..Default::default()
                    },
                );
                for _ in 0..30 {
                    let p = &w.player;
                    let h = &w.line.hero;
                    if p.chain == n {
                        let age = h.swing.unwrap();
                        assert_eq!(
                            p.strike(t).is_some(),
                            age >= h.windup() && age < h.windup() + T.active
                        );
                        if p.attack_age == Some(p.windup(t) + t.active) {
                            break;
                        }
                    }
                    tick(&mut w, Default::default());
                }
                assert_eq!(w.line.hero.chain, n);
            }
        }
    }
}
