//! 수하물선 아래 점검로. 닫힌 배수문과 서쪽 귀환구가 한 추에 물린다.
use super::*;
pub const WEIGHT: Cell = Cell(20, 67);
pub const DEVICE: macroquad::math::Vec2 = vec2(340., 2840.);
pub const WALK: f32 = 2520.;
pub const HATCH: std::ops::Range<i32> = 24..27;

impl Route {
    pub fn works_open(&self) -> bool {
        self.continuous
            && self.room.open()
            && self.chapter == Hook
            && self.boss
            && self.side_paths()
    }
    pub(super) fn waterway(&self, map: &mut Map) {
        if !self.continuous || !self.room.open() {
            return;
        }
        // 발권대 아래 정비로는 인쇄실 바닥과 겹치지 않는다.
        for x in 24..34 {
            for y in 61..63 {
                map.set(Cell(x, y), Tile::Air);
            }
            map.set(Cell(x, 63), Tile::Stone);
        }
        if self.works_open() {
            for x in 31..34 {
                map.set(Cell(x, 57), Tile::Plank);
                for y in 58..60 {
                    map.set(Cell(x, y), Tile::Air);
                }
                map.set(Cell(x, 60), Tile::Plank);
            }
        }
        for x in HATCH {
            for y in 63..68 {
                map.set(
                    Cell(x, y),
                    if matches!(y, 63 | 66) {
                        Tile::Plank
                    } else {
                        Tile::Air
                    },
                );
            }
        }
        // 추의 윗부분은 천장에 매달려 있고, 아래쪽 두 칸은 물이 빠지면 통로가 된다.
        for y in 65..68 {
            map.set(Cell(WEIGHT.0, y), Tile::Stone);
        }
        for x in 16..=22 {
            map.set(Cell(x, 70), Tile::Stone);
        }
        for x in 10..13 {
            map.set(Cell(x, 71), Tile::Stone);
        }
        for x in 22..28 {
            map.set(Cell(x, 68), if x == 22 { Tile::Air } else { Tile::Stone });
        }
        for y in 68..70 {
            map.set(
                Cell(WEIGHT.0, y),
                if self.finds.drained {
                    Tile::Air
                } else {
                    Tile::Stone
                },
            );
        }
        for x in 1..3 {
            map.set(
                Cell(x, 54),
                if self.works_open() && self.finds.drained {
                    Tile::Plank
                } else {
                    Tile::Stone
                },
            );
        }
    }
}

impl World {
    pub(super) fn draw_weight(&mut self) {
        if !self.route.works_open() || self.route.finds.drained {
            return;
        }
        let Rope::Stuck {
            at,
            len,
            foe: None,
            age,
            ..
        } = self.line.rope
        else {
            return;
        };
        // 달라붙기만 한 첫 프레임, 적 견인, 옆 기둥, 추 위에서 아래로 쏜 줄은 제외한다.
        let face = (WEIGHT.0 + 1) as f32 * TILE;
        if age < 2
            || self.line.hero.chest().distance(at) <= len
            || (at.x - face).abs() > 1.
            || !(2640. ..2720.).contains(&at.y)
            || self.player.body.mid() <= face
        {
            return;
        }
        self.route.finds.drained = true;
        self.route.sluice_tick = Some(self.ticks);
        self.route.waterway(&mut self.line.map);
        self.events.push(Event::Lift);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_tests::{run, STILL};

    #[test]
    fn only_a_taut_line_on_the_weight_opens_both_ends() {
        let mut w = World::story();
        w.route.slipped = true;
        w.route.bell = Some(11);
        w.route.chapter = Hook;
        w.route.boss = true;
        w.route.gate = true;
        w.station();
        w.stand(vec2(1010., 2720.));
        w.line.start(&w.player);
        let distance = w.line.hero.chest().distance(vec2(840., 2680.));
        assert!(distance < 180.);
        for (x, y, foe, age, len, open) in [
            (840., 2680., Some(0), 12, 120., false),
            (840., 2680., None, 1, 120., false),
            (840., 2720., None, 5, 120., false),
            (800., 2680., None, 5, 120., false),
            (840., 2680., None, 2, 180., false),
            (840., 2680., None, 2, distance, false),
            (840., 2680., None, 2, 120., true),
        ] {
            w.line.rope = Rope::Stuck {
                at: vec2(x, y),
                foe,
                age,
                crack: false,
                len,
            };
            w.draw_weight();
            assert_eq!(w.route.finds.drained, open);
            assert_eq!(
                w.line.map.get(Cell(1, 54)),
                if open { Tile::Plank } else { Tile::Stone }
            );
            assert_eq!(
                w.line.map.get(Cell(20, 69)),
                if open { Tile::Air } else { Tile::Stone }
            );
        }
        w.draw_weight();
        assert_eq!(w.events.iter().filter(|e| **e == Event::Lift).count(), 1);
        w.respawn();
        assert_eq!(w.line.map.get(Cell(20, 69)), Tile::Air);
        assert!(!w.route.ability);
    }

    #[test]
    fn pump_watch_warns_before_contact() {
        let mut w = World::story();
        w.route.slipped = true;
        w.route.bell = Some(11);
        w.route.chapter = Hook;
        w.route.boss = true;
        w.route.gate = true;
        w.station();
        w.stand(vec2(1290., WALK));
        run(&mut w, STILL, 70);
        assert_eq!(w.player.hp, 6);
        w.stand(vec2(1220., WALK));
        w.player.face = -1.;
        run(&mut w, STILL, 6);
        let guard = w.enemies.iter().find(|e| e.posted).unwrap();
        assert!(crate::cue::glint(guard, w.player.body, w.route.ground(&w.line.map)).is_some());
        run(&mut w, STILL, 24);
        run(
            &mut w,
            Actions {
                attack: true,
                ..STILL
            },
            1,
        );
        assert!(w.events.contains(&Event::Parry));
        assert_eq!(w.player.hp, 6);
    }
}
