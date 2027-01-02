//! 서쪽 환승 승강판. 타일 지형을 덮지 않고 탑승한 동안만 발을 운반한다.
use super::{Actions, Opening, Target, World, GALLERY};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ride {
    #[default]
    Parked,
    Up,
    AtGallery,
    Down,
    Empty(u8),
}

impl Ride {
    pub fn carrying(self) -> bool {
        matches!(self, Self::Up | Self::AtGallery | Self::Down)
    }
    pub fn height(self, foot: f32) -> f32 {
        match self {
            Self::Parked => 2160.,
            Self::Empty(left) => 2160. - 8. * f32::from(left),
            _ => foot,
        }
    }
}

impl World {
    pub(super) fn ride_station(&mut self, o: &mut Opening, a: Actions) -> bool {
        use Ride::*;
        if let Empty(left) = o.ride {
            o.ride = if left > 1 { Empty(left - 1) } else { Parked };
            return false;
        }
        if o.ride == Parked {
            if o.engage != Some(18) || self.nearby() != Some(Target::Lift) {
                return false;
            }
            o.engage = None;
            o.ride = Up;
        }
        self.pending = Default::default();
        let p = &mut self.player;
        (p.vx, p.vy, p.grounded) = (0., 0., true);
        let dx = super::LIFT_X - p.body.mid();
        match o.ride {
            Up if dx.abs() > 34. => {
                // 손을 뻗어 부른 뒤 두 발이 올라오기 전에는 판이 출발하지 않는다.
                p.vx = dx.clamp(-4., 4.);
                p.face = p.vx.signum();
                p.body.x += p.vx;
            }
            Up => {
                p.body.x += dx.clamp(-4., 4.);
                p.body.y -= 4.;
                if p.body.bottom() <= GALLERY {
                    o.ride = AtGallery;
                }
            }
            AtGallery if o.engage == Some(18) => {
                o.engage = None;
                o.ride = Down;
            }
            Down => {
                p.body.x += dx.clamp(-4., 4.);
                if dx.abs() < 0.1 {
                    p.body.y += 4.;
                    if p.body.bottom() >= 2160. {
                        o.ride = Parked;
                    }
                }
            }
            AtGallery => {
                // 4열의 벽을 완전히 지난 뒤에만 판을 되돌린다.
                let x = (p.body.mid() + a.axis * 4.).max(80.);
                p.vx = x - p.body.mid();
                p.body.x = x - p.body.w * 0.5;
                if p.vx != 0. {
                    p.face = p.vx.signum();
                }
                if x >= 176. {
                    o.ride = Empty(60);
                }
            }
            Parked | Empty(_) => unreachable!(),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opening::{Beat, Claim, BACK, BASKET, DOCK, GRIP, SCARF};
    use macroquad::math::vec2;
    fn tick(w: &mut World, a: Actions) {
        w.step(a, Default::default());
        let b = w.player.body;
        assert!(w.line.map.free(vec2(b.x, b.y), vec2(b.w, b.h)));
        if w.opening().is_some_and(|o| o.beat == Beat::Pull) {
            assert_eq!(b.bottom(), GALLERY);
            for x in [b.x + 0.1, b.right() - 0.1] {
                assert!(!w.line.map.free(vec2(x, GALLERY), vec2(0.5, 0.5)));
            }
        }
    }
    fn press(w: &mut World, target: Target) {
        assert_eq!(w.nearby(), Some(target));
        tick(
            w,
            Actions {
                use_near: Some(target),
                ..Default::default()
            },
        );
    }
    fn go(w: &mut World, x: f32, jump: bool) {
        for t in 0..640 {
            let dx = x - w.player.body.mid();
            let axis = if dx.abs() < 6. { 0. } else { dx.signum() };
            tick(
                w,
                Actions {
                    axis,
                    jump: jump && t == 0,
                    jump_held: jump && t < 26,
                    ..Default::default()
                },
            );
            if t > 2 && w.player.grounded && w.player.vx == 0. && dx.abs() < 6. {
                return;
            }
        }
        panic!("missed {x} at {:?}", w.player.body)
    }
    fn rise(w: &mut World) {
        press(w, Target::Lift);
        for _ in 1..130 {
            if w.player.body.bottom() == GALLERY {
                break;
            }
            tick(w, Default::default());
        }
        assert_eq!(w.player.body.bottom(), GALLERY);
    }
    #[test]
    fn either_route_returns_the_pair_before_a_separate_collection_and_report() {
        for first in [false, true] {
            let mut w = World::arrival();
            go(&mut w, 74., false);
            go(&mut w, 335., false);
            go(&mut w, 804., true);
            if first {
                go(&mut w, 1620., true);
                assert_eq!(w.player.body.bottom(), 1600.);
                go(&mut w, BASKET, true);
                assert_eq!(w.player.body.bottom(), DOCK);
                press(&mut w, Target::Basket);
                assert_eq!(w.route.opening.claim, Claim::Found);
            }
            go(&mut w, 64., false);
            go(&mut w, 216., false);
            press(&mut w, Target::Guest);
            if !first {
                go(&mut w, 100., false);
                rise(&mut w);
                press(&mut w, Target::Lower);
                for _ in 0..120 {
                    tick(&mut w, Default::default());
                }
                assert_eq!(w.player.body.bottom(), 2160.);
                rise(&mut w);
                go(&mut w, 844., false);
                go(&mut w, 1620., true);
                assert_eq!(w.player.body.bottom(), 1600.);
                go(&mut w, BASKET, true);
                press(&mut w, Target::Basket);
                go(&mut w, 64., false);
                go(&mut w, 216., false);
            }
            for _ in 0..20 {
                tick(&mut w, Default::default());
            }
            assert_eq!(w.route.opening.claim, Claim::Paired);
            press(&mut w, Target::Return);
            for _ in 0..340 {
                tick(&mut w, Default::default());
            }
            assert_eq!(w.route.opening.beat, Beat::Scarf);
            rise(&mut w);
            go(&mut w, 705., false);
            go(&mut w, SCARF, false);
            press(&mut w, Target::Grab);
            for _ in 0..150 {
                tick(
                    &mut w,
                    Actions {
                        axis: -1.,
                        ..Default::default()
                    },
                );
                if w.telling() {
                    break;
                }
            }
            assert!(w.telling());
            assert_eq!(w.player.body.mid(), GRIP - BACK);
            for _ in 0..640 {
                tick(
                    &mut w,
                    Actions {
                        attack: true,
                        ..Default::default()
                    },
                );
            }
            assert!(w.awaiting_report() && w.unarmed() && w.nearby().is_none());
            go(&mut w, 64., false);
            go(&mut w, 219., false);
            assert_eq!(w.nearby(), Some(Target::Report));
            assert!(w.bricked() && w.telling());
            w.finish_report();
            assert!(!w.unarmed());
        }
    }
    #[test]
    fn no_idle_toss_while_waiting_for_the_scarf_or_watching_the_cut() {
        for wait in [0, 48, 150, crate::hook::crumble::REST + 1] {
            let mut w = World::arrival();
            w.stand(vec2(GRIP, GALLERY));
            w.player.grounded = true;
            w.route.opening.claim = Claim::Returned;
            w.route.opening.beat = Beat::Scarf;
            for _ in 0..wait {
                tick(&mut w, Actions::default());
                assert_eq!(w.player.body.bottom(), GALLERY);
            }
            press(&mut w, Target::Grab);
            for _ in 0..150 {
                tick(
                    &mut w,
                    Actions {
                        axis: -1.,
                        ..Default::default()
                    },
                );
                if w.telling() {
                    break;
                }
            }
            assert!(w.telling());
            for elapsed in 1..=420 {
                tick(&mut w, Actions::default());
                assert_eq!(
                    (w.player.body.bottom(), w.player.grounded, w.player.vy),
                    (GALLERY, true, 0.),
                    "wait={wait} elapsed={elapsed}"
                );
            }
            assert!(w.awaiting_report());
        }
    }

    #[test]
    fn loading_dock_has_a_walkable_return_and_an_optional_upper_crossing() {
        let mut w = World::arrival();
        w.stand(vec2(1140., 1600.));
        w.player.grounded = true;
        go(&mut w, 1310., true);
        assert_eq!(w.player.body.bottom(), DOCK);
        assert_eq!(w.nearby(), None);
        go(&mut w, 1500., false);
        go(&mut w, BASKET, true);
        assert_eq!(w.player.body.bottom(), DOCK);
        press(&mut w, Target::Basket);
        assert_eq!(w.route.opening.claim, Claim::Found);
        go(&mut w, 1310., false);
        assert_eq!(w.player.body.bottom(), 1600.);
        go(&mut w, 1030., false);
        assert_eq!(w.nearby(), None);
        assert_eq!(w.player.body.bottom(), 1600.);
        go(&mut w, 1665., false);
        assert_eq!(w.player.body.bottom(), 1600.);
        assert_eq!(w.nearby(), None);
        go(&mut w, BASKET, true);
        assert_eq!(w.player.body.bottom(), DOCK);
        assert_eq!(w.nearby(), None);
    }

    #[test]
    fn visible_blue_fingers_are_in_reach_from_the_left_on_the_quay_only() {
        let mut w = World::arrival();
        w.route.opening.beat = Beat::Walk;
        for (x, y, grounded) in [
            (BASKET - 66., DOCK, true),
            (BASKET - 65., DOCK, false),
            (BASKET - 65., 1600., true),
        ] {
            w.stand(vec2(x, y));
            w.player.grounded = grounded;
            assert_ne!(w.nearby(), Some(Target::Basket));
        }
        w.stand(vec2(BASKET - 65., DOCK));
        w.player.grounded = true;
        press(&mut w, Target::Basket);
        assert_eq!(w.route.opening.claim, Claim::Found);
        assert_ne!(w.nearby(), Some(Target::Basket));
    }

    #[test]
    fn another_floor_or_air_cannot_collect_even_with_stale_touch() {
        let mut dock = World::arrival();
        dock.stand(vec2(BASKET + 51., DOCK));
        dock.player.grounded = true;
        dock.route.opening.beat = Beat::Walk;
        assert_eq!(dock.nearby(), Some(Target::Basket));
        for (x, y, beat, target) in [
            (BASKET, 2160., Beat::Walk, Target::Basket),
            (SCARF, 2160., Beat::Scarf, Target::Grab),
            (SCARF, crate::opening::PLATFORM, Beat::Scarf, Target::Grab),
            (SCARF, GALLERY - 10., Beat::Scarf, Target::Grab),
        ] {
            let mut w = World::arrival();
            w.stand(vec2(x, y));
            w.player.grounded = y != GALLERY - 10.;
            w.route.opening.beat = beat;
            assert_ne!(w.nearby(), Some(target));
            w.step(
                Actions {
                    use_near: Some(target),
                    ..Default::default()
                },
                Default::default(),
            );
            assert_eq!(w.route.opening.beat, beat);
            assert_eq!(w.route.opening.claim, Claim::None);
        }
    }
}
