//! 시장 종의 양쪽에서 서로 다른 높이로 돌아오는 두 길. 좌표는 도시 원점 기준이다.
use super::*;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Finds {
    pub ledger: bool,
    pub fold: bool,
    pub transfer: bool,
    pub ticket: bool,
    pub chart: bool,
    pub drained: bool,
    pub east: super::east::East,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Press,
    Attic,
    Ledger,
    Fold,
    Trap,
    Bridge,
    Letters,
}
/// 다락에서 빗장을 벗기면 종이 운반대가 배관 위 두 단을 잇는다.
/// (첫 열, 끝 열 제외, 높이). 충돌과 받침대 그림이 공유한다.
const GANTRY: [(i32, i32, i32); 2] = [(34, 39, 51), (39, 42, 52)];
impl Route {
    /// 개방 순간의 기존 카운트다운만 읽는다. 저장에서 돌아오면 이미 정차해 있다.
    pub(crate) fn freight_rise(&self, alpha: f32) -> f32 {
        if !self.continuous || !self.gate || self.ability || self.chapter != Echo {
            return 0.;
        }
        let elapsed = f32::from(OPENED.saturating_sub(self.news)) + alpha;
        let t = ((elapsed - 4.) / 64.).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }

    // 매듭을 풀면 권양기에 매달린 한 장만 걸린다. 다락 빗장은 전체 운반대를 연다.
    pub fn gantry(&self) -> &'static [(i32, i32, i32)] {
        if !self.side_paths() {
            &[]
        } else if self.finds.chart {
            &GANTRY
        } else if self.finds.transfer {
            &[(34, 37, 51)]
        } else {
            &[]
        }
    }
    pub fn side_paths(&self) -> bool {
        self.continuous && self.room.open() && self.slipped && self.bell.is_some()
    }
    pub(crate) fn paths(&self, map: &mut Map) {
        if !self.side_paths() {
            return;
        }
        let f = self.finds;
        // 인쇄실의 입구는 동쪽 널판. 안에서 서쪽 철문을 열면 바로 신호소로 나온다.
        for x in 26..34 {
            map.set(Cell(x, 54), if x >= 31 { Tile::Plank } else { Tile::Stone });
        }
        if f.ticket {
            for x in OUTLET {
                map.set(Cell(x, 54), Tile::Plank);
            }
        }
        if f.chart {
            // 빗장이 풀리면 운반대와 함께 관받침을 접는다.
            for y in 50..52 {
                map.set(Cell(37, y), Tile::Air);
            }
            // 시장 쪽에서 뛰어올 때 다락 끝에 한 칸의 착지 여유를 둔다.
            map.set(Cell(34, 49), Tile::Plank);
            for x in 31..34 {
                map.set(Cell(x, 52), Tile::Plank);
            }
        }
        for &(start, end, y) in self.gantry() {
            for x in start..end {
                map.set(Cell(x, y), Tile::Plank);
            }
        }
        if self.chapter == Hook && self.boss {
            // 화물칸이 떠나면 양 끝 턱만 남긴다. 위에 걸 곳, 아래에 다시 시도할 널을 남긴다.
            for x in 64..74 {
                map.set(
                    Cell(x, 54),
                    if x == 64 || x == 73 {
                        Tile::Plank
                    } else {
                        Tile::Air
                    },
                );
                map.set(Cell(x, 57), Tile::Plank);
            }
            for x in 67..71 {
                map.set(Cell(x, 49), Tile::Stone);
            }
        }
    }
}
impl World {
    pub fn place(&self) -> Option<Place> {
        use Place::*;
        let r = &self.route;
        if !r.side_paths() || !self.player.grounded {
            return None;
        }
        let b = self.player.body;
        let x = b.mid();
        let foot = b.bottom();
        let col = (x / TILE).floor() as i32;
        if (foot == PRESS.y && PRESS_BAY.contains(&col))
            || (foot == PRESS_FLOOR as f32 * TILE && PRESS_WELL.contains(&col))
        {
            return Some(Press);
        }
        if foot == 1960. && (920. ..1360.).contains(&x) {
            return Some(Attic);
        }
        if r.chapter == Hook
            && r.boss
            && r.news <= 115
            && (2550. ..3070.).contains(&x)
            && foot >= 2160.
        {
            return Some(Bridge);
        }
        if foot == 2160. && (1240. ..1360.).contains(&x) && !r.finds.ticket {
            return Some(Trap);
        }
        if foot == FABRIC.y && (x - FABRIC.x).abs() <= 68. {
            return Some(Ledger);
        }
        if foot == MAP_STALL.y && (x - MAP_STALL.x).abs() <= 66. {
            return Some(Fold);
        }
        if r.finds.ticket && r.finds.chart && (1010. ..1170.).contains(&x) && foot == 2080. {
            return Some(Letters);
        }
        None
    }
    pub fn press_lever(&self) -> bool {
        self.place() == Some(Place::Press)
            && (self.player.body.mid() - PRESS.x).abs() <= 48.
            && !self.route.finds.ticket
    }
    pub(crate) fn market_target(&self) -> Option<crate::opening::Target> {
        use crate::opening::Target;
        match self.place()? {
            Place::Ledger if !self.route.finds.ledger => Some(Target::Ledger),
            Place::Fold if !self.route.finds.fold => Some(Target::Fold),
            _ => None,
        }
    }
    pub(super) fn discover(&mut self, interact: bool) {
        if interact {
            use crate::opening::Target;
            match self.market_target() {
                Some(Target::Ledger) => self.route.finds.ledger = true,
                Some(Target::Fold) => self.route.finds.fold = true,
                _ => {}
            }
        }
        let print = interact && self.press_lever();
        let attic = !self.route.finds.chart
            && self.place() == Some(Place::Attic)
            && self
                .player
                .strike(self.weapon.tune(Default::default()))
                .is_some_and(|h| h.overlaps(Aabb::new(1270., 1895., 65., 65.)));
        if !print && !attic {
            return;
        }
        let r = &mut self.route;
        if print {
            r.press_tick = Some(self.ticks);
            r.finds.ticket = true;
        }
        r.finds.chart |= attic;
        // 어느 쪽의 단서든 검표구로 갈 근거가 된다. 원래 매듭 길도 남는다.
        r.shortcut = true;
        r.paths(&mut self.line.map);
        for x in 11..13 {
            for y in 52..54 {
                self.line.map.set(Cell(x, y), Tile::Air);
            }
        }
        self.staff_gate();
        self.events.push(Event::Lift);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_tests::{run, STILL};
    #[test]
    fn one_lift_per_gate_even_without_the_two_market_witnesses() {
        for (ticket, chart) in [(true, false), (false, true), (true, true)] {
            let mut w = market();
            w.route.chapter = Echo;
            w.route.shortcut = true;
            w.route.finds.ticket = ticket;
            w.route.finds.chart = chart;
            w.station();
            assert_eq!(w.route.freight_rise(0.), 0.);
            w.stand(vec2(SENSOR.mid(), 2160.));
            run(&mut w, STILL, 1);
            assert!(w.route.gate && !w.route.ability && !w.route.lending());
            assert_eq!(w.route.freight_rise(0.), 0.);
            assert_eq!(w.line.map.get(Cell(63, 53)), Tile::Air);
            w.stand(vec2(2090., 2160.));
            let mut last = 0.;
            for _ in 0..75 {
                let half = w.route.freight_rise(0.5);
                run(&mut w, STILL, 1);
                let now = w.route.freight_rise(0.);
                assert!(last <= half && half <= now && now <= 1.);
                assert_eq!(w.line.map.get(Cell(GAP.start, 54)), Tile::Stone);
                last = now;
            }
            assert_eq!(last, 1.);
            w.stand(vec2(SENSOR.mid(), 2160.));
            run(&mut w, STILL, 1);
            assert_eq!(w.route.freight_rise(0.), 1.);
            w.route.chapter = Hook;
            assert_eq!(w.route.freight_rise(0.), 0.);
            w.route.chapter = Echo;
            w.route.ability = true;
            assert_eq!(w.route.freight_rise(0.), 0.);
        }
    }
    #[test]
    fn one_watch_at_the_gate_then_a_different_warning() {
        use crate::{
            cue,
            enemy::{Pattern, Phase},
        };
        let mut w = market();
        assert!(w.enemies.is_empty());
        w.route.shortcut = true;
        w.route.chapter = Echo;
        w.station();
        w.stand(vec2(2199., 2160.));
        run(&mut w, STILL, 180);
        assert_eq!(w.place(), Some(Place::Fold));
        assert_eq!(w.enemies.len(), 1);
        assert_eq!(w.enemies[0].body.mid(), 2320.);
        assert_eq!(w.player.hp, 6);
        w.stand(vec2(2240., 2160.));
        run(&mut w, STILL, 6);
        let e = &w.enemies[0];
        assert_eq!(e.pattern, Pattern::Swipe);
        assert!(cue::glint(e, w.player.body, w.route.ground(&w.line.map)).is_some());
        assert_eq!(cue::dread(e), None);
        run(&mut w, Actions { axis: -1., ..STILL }, 12);
        run(&mut w, STILL, 24);
        assert_eq!(w.enemies[0].phase, Phase::Recover);
        assert_eq!(w.player.hp, 6);
        let age = w.enemies[0].age;
        w.stand(vec2(2380., 2160.));
        run(&mut w, STILL, 1);
        assert!(w.route.gate);
        assert_eq!(w.enemies[1].age, age + 1);
        w.stand(vec2(KEEPER - 100., 2160.));
        w.route.news = 0;
        run(&mut w, STILL, 4);
        let e = &w.enemies[0];
        assert_eq!(e.pattern, Pattern::Slam);
        assert!(cue::dread(e).is_some() && !e.parries());
        assert_eq!(w.enemies[1].phase, Phase::Recover);
    }
    #[test]
    fn gate_star_ends_where_the_forward_guard_no_longer_intersects() {
        for age in [17, 18] {
            for (x, possible) in [
                (2240.32, true),
                (2293.42, true),
                (2293.9, true),
                (2294., false),
                (2297.92, false),
            ] {
                let mut w = market();
                w.route.shortcut = true;
                w.route.chapter = Echo;
                w.station();
                w.stand(vec2(2240., 2160.));
                w.player.face = 1.;
                run(&mut w, STILL, age + 1);
                w.player.body.x = x;
                let guard = &w.enemies[0];
                assert_eq!(guard.age as usize, age);
                let star = crate::cue::glint(guard, w.player.body, w.route.ground(&w.line.map));
                assert_eq!(star.is_some(), possible, "{age} at {x}");
                w.step(
                    Actions {
                        axis: 1.,
                        dodge: true,
                        ..STILL
                    },
                    Default::default(),
                );
                assert_eq!(w.player.dash_invul, 10);
                run(&mut w, Actions { axis: 1., ..STILL }, 29 - age);
                assert_eq!(w.events.contains(&Event::Parry), possible);
                assert_eq!(w.player.hp, if possible { 6 } else { 5 });
            }
        }
    }
    #[test]
    fn swipe_can_be_parried_or_taken() {
        for parry in [false, true] {
            let mut w = market();
            w.route.shortcut = true;
            w.route.chapter = Echo;
            w.station();
            w.stand(vec2(2240., 2160.));
            w.player.face = 1.;
            run(&mut w, STILL, 30);
            assert_eq!(w.enemies[0].age, 29);
            w.step(
                Actions {
                    attack: parry,
                    ..STILL
                },
                crate::tuning::Tuning::default(),
            );
            assert_eq!(w.events.contains(&Event::Parry), parry);
            assert_eq!(w.player.hp, if parry { 6 } else { 5 });
        }
    }
    use macroquad::math::vec2;
    fn walk(w: &mut World, x: f32) {
        let sign = (x - w.player.body.mid()).signum();
        for _ in 0..160 {
            if (x - w.player.body.mid()) * sign <= 0. {
                break;
            }
            run(
                w,
                Actions {
                    axis: sign,
                    ..STILL
                },
                1,
            );
        }
        run(w, STILL, 18);
        assert!(
            (w.player.body.mid() - x).abs() < 38.,
            "{x} {:?}",
            w.player.body
        );
    }
    fn change_level(w: &mut World, down: bool, foot: f32) {
        run(
            w,
            Actions {
                jump: true,
                jump_held: true,
                drop: down,
                ..STILL
            },
            1,
        );
        run(
            w,
            Actions {
                jump_held: true,
                ..STILL
            },
            59,
        );
        assert_eq!(w.player.body.bottom(), foot, "{:?}", w.player.body);
    }
    fn market() -> World {
        let mut w = World::story();
        w.route.chapter = Dodge;
        w.route.slipped = true;
        w.route.bell = Some(chime());
        w.station();
        w.stand(vec2(1530., 2160.));
        run(&mut w, STILL, 5);
        w
    }
    #[test]
    fn returning_from_the_press_can_still_recover_the_transfer_without_resetting_the_gate() {
        let mut w = market();
        w.route.finds.ticket = true;
        w.route.shortcut = true;
        w.route.chapter = Echo;
        w.station();
        w.stand(vec2(1090., 2080.));
        run(&mut w, STILL, 3);
        assert!(!w.route.finds.transfer);
        let age = w.enemies[0].age;
        w.step(
            Actions {
                vertical: -1,
                aim: -1,
                attack: true,
                ..STILL
            },
            Default::default(),
        );
        run(&mut w, STILL, 16);
        assert!(w.route.finds.transfer && w.route.finds.ticket && !w.route.finds.chart);
        assert_eq!(w.line.map.get(Cell(35, 51)), Tile::Plank);
        assert_eq!(w.route.chapter, Echo);
        assert!(!w.route.gate);
        assert!(w.enemies[0].age >= age + 16);
    }
    #[test]
    fn landing_east_of_the_market_bell_counts_only_after_a_return_route() {
        for (bell, solved, slip, expected) in [
            (false, true, true, Dodge),
            (true, false, true, Dodge),
            (true, true, false, Dodge),
            (true, true, true, Echo),
        ] {
            let mut w = market();
            w.route.shortcut = solved;
            w.route.finds.chart = solved;
            w.route.slipped = slip;
            if !bell {
                w.route.bell = None;
            }
            w.stand(vec2(1891., 2080.));
            w.player.hp = 4;
            assert_eq!(w.line.bell_near(w.player.body), None);
            w.player.grounded = false;
            w.milestone();
            assert_eq!(w.route.chapter, Dodge);
            w.player.grounded = true;
            w.milestone();
            assert_eq!(w.route.chapter, expected);
            w.route.news = 12;
            w.milestone();
            assert_eq!(w.route.news, 12);
            assert_eq!(w.player.hp, 4);
            assert!(!w.route.gate && !w.route.ability);
        }
    }
    #[test]
    fn a_dash_over_the_bell_can_land_on_either_lower_step() {
        for (x, y) in [(1982.5, 2120.), (2018.5, 2120.), (2110., 2160.)] {
            let mut w = market();
            w.route.finds.chart = true;
            w.route.shortcut = true;
            assert_eq!(
                w.line.map.get(Cell((x / TILE) as i32, (y / TILE) as i32)),
                Tile::Stone
            );
            w.stand(vec2(x, y));
            w.milestone();
            assert_eq!(w.route.chapter, Echo);
            assert!(!w.route.gate && !w.route.ability);
        }
    }
    #[test]
    fn roof_is_fixed_before_steam_bell_and_reentry() {
        let mut w = World::arrival();
        let check = |w: &World| {
            for x in 20..42 {
                assert_eq!(w.line.map.get(Cell(x, 45)), Tile::Stone, "roof column {x}");
            }
        };
        check(&w);
        w.route.chapter = Dodge;
        w.station();
        check(&w);
        w.route.slipped = true;
        w.route.paths(&mut w.line.map);
        check(&w);
        assert_eq!(w.line.map.get(Cell(31, 54)), Tile::Stone);
        let fixed = |w: &World| {
            for x in 23..34 {
                assert_eq!(w.line.map.get(Cell(x, 49)), Tile::Plank);
            }
            for x in 31..34 {
                assert_eq!(w.line.map.get(Cell(x, 57)), Tile::Stone);
            }
        };
        fixed(&w);
        w.route.bell = Some(chime());
        w.route.paths(&mut w.line.map);
        check(&w);
        fixed(&w);
        assert_eq!(w.line.map.get(Cell(31, 54)), Tile::Plank);
        w.respawn();
        check(&w);
        fixed(&w);
    }
    #[test]
    fn street_below_the_ledger_is_a_clear_bypass() {
        let mut w = market();
        w.stand(vec2(CHIME, 2080.));
        run(&mut w, STILL, 4);
        walk(&mut w, FABRIC.x);
        assert_eq!(w.player.body.bottom(), 2120.);
        assert_eq!(w.place(), None);
        walk(&mut w, MAP_STALL.x);
        assert_eq!(w.place(), Some(Place::Fold));
        assert_eq!(w.route.finds, Finds::default());
    }

    #[test]
    fn market_clues_are_on_separate_floors() {
        let mut w = market();
        w.stand(vec2(CHIME, 2080.));
        run(&mut w, STILL, 4);
        walk(&mut w, 1940.);
        assert_eq!(w.place(), None);
        change_level(&mut w, false, FABRIC.y);
        walk(&mut w, FABRIC.x);
        run(&mut w, STILL, 56);
        assert_eq!(w.place(), Some(Place::Ledger));
        walk(&mut w, MAP_STALL.x);
        assert_eq!(w.place(), Some(Place::Fold));
        assert_eq!(w.route.finds, Finds::default());
        assert!(!w.route.shortcut);
    }

    #[test]
    fn hook_back_over_departed_car_without_echo() {
        let mut w = market();
        w.route.chapter = Hook;
        w.route.boss = true;
        w.route.news = 0;
        w.route.gate = true;
        w.route.shortcut = true;
        w.station();
        w.stand(vec2(2990., 2160.));
        w.enemies.clear();
        run(&mut w, STILL, 3);
        assert_eq!(w.place(), Some(Place::Bridge));
        let mut hung = false;
        for i in 0..140 {
            let jump = w.line.hanging() && w.player.body.mid() < 2790.
                || w.player.grounded && w.player.body.bottom() == 2280.;
            hung |= w.line.hanging();
            run(
                &mut w,
                Actions {
                    axis: -1.,
                    hook: i == 0,
                    hook_held: i < 10,
                    lean: vec2(-0.8, -0.6),
                    jump,
                    jump_held: true,
                    ..STILL
                },
                1,
            );
            if w.player.body.mid() < 2550. && w.player.grounded {
                break;
            }
        }
        assert!(
            hung && !w.route.ability && w.player.body.mid() < 2550. && w.player.grounded,
            "{hung} {:?}",
            w.player.body
        );
    }

    #[test]
    fn pump_round_trip() {
        let mut w = market();
        w.route.chapter = Hook;
        w.route.boss = true;
        w.route.gate = true;
        w.route.shortcut = true;
        w.station();
        w.stand(vec2(1290., 2160.));
        run(&mut w, STILL, 4);
        change_level(&mut w, true, 2280.);
        change_level(&mut w, true, 2400.);
        change_level(&mut w, true, pump::WALK);
        assert!(w.enemies.iter().any(|e| e.posted));
        run(
            &mut w,
            Actions {
                axis: -1.,
                dodge: true,
                ..STILL
            },
            1,
        );
        walk(&mut w, 1010.);
        for y in [2640., 2720.] {
            change_level(&mut w, true, y);
        }
        assert!(!w.route.finds.drained);
        for i in 0..40 {
            run(
                &mut w,
                Actions {
                    axis: if i == 0 { -1. } else { 0. },
                    lean: vec2(-1., 0.),
                    hook: i == 0,
                    hook_held: i < 10,
                    ..STILL
                },
                1,
            );
            if w.route.finds.drained {
                break;
            }
        }
        assert!(w.route.finds.drained && !w.route.ability);
        run(&mut w, STILL, 40);
        walk(&mut w, 340.);
        assert!(w.at_device(), "{:?}", w.player.body);
        run(
            &mut w,
            Actions {
                vertical: -1,
                ..STILL
            },
            18,
        );
        assert!(w.route.ability);
        run(&mut w, STILL, 100);
        run(&mut w, Actions { axis: 1., ..STILL }, 12);
        run(
            &mut w,
            Actions {
                echo: true,
                ..STILL
            },
            1,
        );
        assert!(w.echo.rewind().is_some());
        run(&mut w, STILL, 60);
        assert!(w.route.finds.drained && w.player.body.mid() < 360.);
        walk(&mut w, 95.);
        for y in [2760., 2640., 2520., 2400., 2280., 2160.] {
            change_level(&mut w, false, y);
        }
    }

    #[test]
    fn sleeve_releases_only_the_hoist_board_before_the_attic() {
        let mut w = market();
        w.stand(vec2(1090., 2080.));
        run(&mut w, STILL, 4);
        assert_eq!(w.line.map.get(Cell(35, 51)), Tile::Air);
        run(
            &mut w,
            Actions {
                vertical: -1,
                aim: -1,
                attack: true,
                ..STILL
            },
            1,
        );
        run(&mut w, STILL, 30);
        assert!(w.route.finds.transfer && !w.route.finds.chart && !w.route.finds.ticket);
        for x in 34..37 {
            assert_eq!(w.line.map.get(Cell(x, 51)), Tile::Plank);
        }
        assert_ne!(w.line.map.get(Cell(39, 52)), Tile::Plank);
        walk(&mut w, 1189.);
        let jump = Actions {
            axis: 1.,
            jump: true,
            jump_held: true,
            ..STILL
        };
        run(&mut w, jump, 1);
        run(
            &mut w,
            Actions {
                jump: false,
                ..jump
            },
            43,
        );
        run(&mut w, STILL, 20);
        assert_eq!(w.player.body.bottom(), 2040., "{:?}", w.player.body);
        walk(&mut w, 1440.);
        run(&mut w, jump, 1);
        run(
            &mut w,
            Actions {
                jump: false,
                ..jump
            },
            43,
        );
        run(&mut w, STILL, 24);
        assert!(
            w.player.body.mid() > 1580. && w.player.grounded,
            "{:?}",
            w.player.body
        );
        w.respawn();
        assert_eq!(w.line.map.get(Cell(35, 51)), Tile::Plank);
    }

    #[test]
    fn attic_unbolts_the_service_walk_above_the_spent_jet() {
        let mut w = market();
        let check = |w: &World, open: bool| {
            for (a, b, y) in GANTRY {
                for x in a..b {
                    assert_eq!(w.line.map.get(Cell(x, y)) == Tile::Plank, open);
                    if open {
                        assert!(!w.line.map.get(Cell(x, y + 1)).blocks());
                        assert!(!w.line.map.get(Cell(x, y - 1)).blocks());
                        assert_eq!(w.line.map.get(Cell(x, 45)), Tile::Stone);
                    }
                }
            }
        };
        check(&w, false);
        w.route.finds.ticket = true;
        w.station();
        check(&w, false);
        w.route.finds.chart = true;
        w.route.shortcut = true;
        w.station();
        check(&w, true);
        w.stand(vec2(1280., 1960.));
        run(&mut w, STILL, 5);
        walk(&mut w, 1470.);
        assert_eq!(w.player.body.bottom(), 2040.);
        walk(&mut w, 1620.);
        assert_eq!(w.player.body.bottom(), 2080.);
        change_level(&mut w, true, 2160.);
        w.respawn();
        check(&w, true);
        // 시장에서 돌아와 운반대 아래에서 바로 올라선다.
        w.stand(vec2(1500., 2160.));
        run(&mut w, STILL, 5);
        change_level(&mut w, false, 2040.);
        walk(&mut w, 1420.);
        run(
            &mut w,
            Actions {
                axis: -1.,
                jump: true,
                jump_held: true,
                ..STILL
            },
            1,
        );
        run(
            &mut w,
            Actions {
                axis: -1.,
                jump_held: true,
                ..STILL
            },
            42,
        );
        run(&mut w, STILL, 30);
        assert_eq!(w.place(), Some(Place::Attic), "{:?}", w.player.body);
    }

    fn climb_press(w: &mut World, axis: f32) {
        for tick in 0..56 {
            run(
                w,
                Actions {
                    axis: if tick < 28 { axis } else { 0. },
                    jump: tick == 0,
                    jump_held: tick < 28,
                    ..STILL
                },
                1,
            );
        }
        assert_eq!(w.player.body.bottom(), PRESS.y);
    }

    #[test]
    fn press_floor_is_sealed_but_the_east_stair_always_leads_back() {
        let mut w = market();
        for x in PRESS_WELL {
            for y in 55..PRESS_FLOOR {
                assert_eq!(w.line.map.get(Cell(x, y)), Tile::Air);
            }
            assert_eq!(w.line.map.get(Cell(x, PRESS_FLOOR)), Tile::Stone);
        }
        walk(&mut w, 1310.);
        change_level(&mut w, true, PRESS.y);
        walk(&mut w, 1100.);
        assert_eq!(w.place(), Some(Place::Press));
        assert!(!w.press_lever());
        walk(&mut w, 1210.);
        climb_press(&mut w, 1.);
        change_level(&mut w, false, 2160.);
        assert!(!w.route.finds.ticket);
    }

    #[test]
    fn either_way_around_the_signal_post() {
        for lower in [true, false] {
            let mut w = market();
            for press in [lower, !lower] {
                if press {
                    walk(&mut w, 1310.);
                    change_level(&mut w, true, 2280.);
                    walk(&mut w, 1100.);
                    assert!(!w.press_lever());
                    for x in OUTLET {
                        assert_eq!(w.line.map.get(Cell(x, 54)), Tile::Stone);
                    }
                    assert_eq!(w.player.body.bottom(), PRESS_FLOOR as f32 * TILE);
                    walk(&mut w, 986.);
                    climb_press(&mut w, -1.);
                    walk(&mut w, PRESS.x);
                    assert!(w.press_lever());
                    run(
                        &mut w,
                        Actions {
                            vertical: -1,
                            ..STILL
                        },
                        18,
                    );
                    assert!(w.route.finds.ticket);
                    for x in OUTLET {
                        assert_eq!(w.line.map.get(Cell(x, 54)), Tile::Plank);
                    }
                    change_level(&mut w, false, 2160.);
                    assert!(!w.press_lever());
                    change_level(&mut w, true, PRESS.y);
                    assert!(!w.press_lever());
                    change_level(&mut w, false, 2160.);
                } else {
                    walk(&mut w, 1110.);
                    change_level(&mut w, false, 2080.);
                    change_level(&mut w, false, 1960.);
                    walk(&mut w, 1240.);
                    run(
                        &mut w,
                        Actions {
                            attack: true,
                            ..STILL
                        },
                        1,
                    );
                    run(&mut w, STILL, 35);
                    assert!(w.route.finds.chart);
                    assert_eq!(w.line.map.get(Cell(36, 51)), Tile::Plank);
                    walk(&mut w, 1290.);
                    change_level(&mut w, true, 2080.);
                    change_level(&mut w, true, 2160.);
                }
                assert!(w.route.shortcut && !w.route.ability && !w.route.permits(4));
                walk(&mut w, 1530.);
            }
            walk(&mut w, 1640.);
            run(
                &mut w,
                Actions {
                    axis: 1.,
                    jump: true,
                    jump_held: true,
                    ..STILL
                },
                1,
            );
            run(
                &mut w,
                Actions {
                    axis: 1.,
                    jump_held: true,
                    ..STILL
                },
                23,
            );
            run(&mut w, STILL, 45);
            assert_eq!(w.route.chapter, Echo);
        }
    }
}
