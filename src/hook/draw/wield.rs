//! 겨누거나 던지는 첫 틱에 검이 있던 자리. 벤 뒤 곧바로 던지면 등 뒤의 무기가 한 번에 앞으로 가므로,
//! 그 사이의 칸을 골라 두세 틱에 걸쳐 지나간다. 줄과 몸의 자리는 첫 틱부터 제자리다.
use super::cel;
use macroquad::math::{vec2, Vec2};
mod retreat;
use crate::hook::{Rope, Stage};
use std::f32::consts::{PI, TAU};

/// 이보다 적게 도는 무기는 그대로 둔다.
const NEAR: f32 = 1.05;
/// 한 틱에 이보다 크게 넘어가는 무기는 사이의 칸을 지난다.
const JUMP: f32 = 0.75;
const STEP: f32 = 0.68;
/// 줄에 매달린 팔은 천천히 움직여 이만큼만 넘어가도 튀어 보인다.
const HUNG: f32 = 0.5;
/// 앞에 든 검. 땅에서 끌려 오를 때 이 검은 뒤로 넘기지 않고 아래로 내린다.
const FRONT: f32 = 1.3;

#[derive(Clone, Copy)]
struct Last {
    /// 앞 틱에 그린 무기의 각도. 보는 쪽이 앞이다.
    turn: f32,
    /// 달리던 칸이었는가.
    ran: bool,
    guard: bool,
    edge: Option<[Vec2; 2]>,
    face: f32,
}
#[derive(Clone, Default)]
pub(super) struct Wield {
    last: Option<Last>,
    /// 앞 틱에 고리가 날고 있었는가. 매달린 채 다시 던져도 새로 던진 것이다.
    out: bool,
    /// 지나갈 칸. 끝에서부터 꺼낸다.
    plan: Vec<usize>,
    /// 앞에 든 검을 아래로 내리며 팔을 올리는 중인가.
    rise: bool,
    /// 앞뒤로 넘어가는 무기가 이번 틱에 지나는 칸.
    pass: Option<usize>,
    /// 돌아서는 데 남은 틱.
    about: u8,
    /// 앞 틱에도 베기의 첫 칸이었는가.
    drew: bool,
    /// 이번 틱에 돌아섰는가.
    turned: bool,
}
/// 던진 틱에 할 일.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way {
    Stay,
    /// 끌려가며 달리는 걸음을 이 칸에서 시작한다.
    Stride(usize),
}
impl Wield {
    /// 몸이 돌아서도 무기는 화면에서 있던 자리에 있다. 새로 보는 쪽에서 잰 각도로 고쳐 둔다.
    pub(super) fn faces(&mut self, face: f32) -> bool {
        self.turned = false;
        if let Some(last) = self.last.as_mut().filter(|l| l.face != face) {
            (last.turn, last.face) = (across(last.turn), face);
            if let Some(edge) = &mut last.edge {
                for p in edge {
                    p.x = -p.x;
                }
            }
            self.turned = true;
        }
        self.turned
    }
    /// `cell`은 이번 틱에 그릴 칸이다. 베는 중이거나 딴 그림이면 없다. `tilt`는 몸이 기울어
    /// 그 칸의 무기가 더 돈 각도다. 앞 틱의 각도에도 들어 있어 빼고 견준다.
    /// `aims`는 막 겨누기 시작한 틱인가다.
    pub(super) fn step(&mut self, rope: &Rope, aims: bool, cell: Option<usize>, tilt: f32) -> Way {
        let out = matches!(rope, Rope::Fly { .. });
        let was = std::mem::replace(&mut self.out, out);
        let threw = out && !was;
        // 다 지나온 틱에는 길을 다시 내지 않는다.
        let done = self.plan.len() == 1;
        self.plan.pop();
        let (Some(cell), Some(last)) = (cell, self.last) else {
            self.plan.clear();
            self.rise = false;
            return Way::Stay;
        };
        self.rise = match cell {
            24 | 25 | 187 | 188 => self.rise || last.turn.abs() < FRONT,
            218 | 219 | 232 | 233 => self.rise,
            _ => false,
        };
        let from = last.turn - tilt;
        let to = cel::blade(cell);
        let turn = gap(from, to);
        // 줄을 쥔 몸은 언제든, 나머지는 막 던지거나 겨눈 틱에만 고른다.
        // 돌아서는 세 틱은 도는 칸이 따로 있고, 기울기도 앞뒤가 뒤집혀 견줄 수 없다.
        self.about = if self.turned {
            3
        } else {
            self.about.saturating_sub(1)
        };
        let hung =
            matches!(cell, 32..=37 | 141..=146) && self.plan.is_empty() && !done && self.about == 0;
        if !(threw || aims || hung) || turn < if hung { HUNG } else { NEAR } {
            return Way::Stay;
        }
        let through = match cell {
            // 달리다 선 몸은 딛던 발에 맞는 칸을 따로 고른다.
            100 if !last.ran => 101..=116,
            141..=146 => 147..=158,
            // 돌아서는 몸에는 도는 칸이 따로 있다.
            32..=37 if !self.turned => 214..=217,
            187 | 188 if aims && !self.turned => 218..=219,
            // 달리던 다리는 제 걸음을 지킨다.
            101..=116 if !last.ran => {
                let near = |c: &usize| gap(from, cel::blade(*c));
                return (101..=116)
                    .min_by(|a, b| near(a).total_cmp(&near(b)))
                    .map_or(Way::Stay, Way::Stride);
            }
            _ => return Way::Stay,
        };
        // 매달려 검을 뽑아 내리는 칸도 허리로 가는 길이다.
        let drawn = matches!(cell, 141..=146).then_some(237);
        let cells: Vec<_> = through.chain(drawn).map(|c| (c, cel::blade(c))).collect();
        self.plan = path(
            from,
            to,
            &cells,
            match turn {
                t if t > 1.6 => 3,
                t if t > NEAR => 2,
                _ => 1,
            },
        )
        .1;
        Way::Stay
    }
    /// 무기가 앞뒤로 넘어가야 하면 가까운 칸을 골라 한두 틱 지나간다. `goal`은 이번 틱의
    /// 무기 각도고, `cells`는 그 몸으로 지날 수 있는 칸이다.
    pub(super) fn cross(&mut self, goal: f32, cells: &[usize]) {
        self.pass = self.last.and_then(|last| {
            let whole = gap(last.turn, goal);
            // 반대쪽까지 가는 무기도 세 틱이면 닿는다.
            let step = match cells {
                // 공중에서 당기는 검은 두 틱이면 닿는다.
                [24, ..] if whole > 1.4 => 1.15,
                // 두 틱에 당기는 검은 더 크게 돈다.
                // 머리 위로 넘기는 검은 앞에서부터 크게 돈다.
                [230 | 241, ..] => 1.4,
                // 치켜든 검은 바로 앞으로 내려온다.
                [29 | 240, ..] => 1.5,
                [239, 290, 31] => 1.2,
                [185, _] | [214, 215, 217] => 1.0,
                [248, 255, ..] => 1.3,
                [247] | [cel::TRAILED] => 1.6,
                [234] => 1.25,
                [242, ..] => 1.15,
                [235, ..] | [103 | 104 | 113, ..] | [229] | [261..=267] => 1.2,
                [174, ..] | [288, 289] | [289, 288] => 1.2,
                [217 | 229, ..] => 0.85_f32.max(whole / 3.),
                _ => STEP.max(whole / 3.),
            };
            let left = |c: &usize| gap(cel::blade(*c), goal);
            cells
                .iter()
                .copied()
                .filter(|c| whole > JUMP && left(c) < whole - 0.2)
                .filter(|c| gap(last.turn, cel::blade(*c)) <= step)
                .min_by(|a, b| left(a).total_cmp(&left(b)))
        });
    }
    /// 지상 첫 베기 준비 다섯 틱은 0, 0, 1, 1, 2로 그린다.
    /// 낮은 방어에서만 첫 세 칸을 빌리고 두 번째 1부터 원래 검을 따른다.
    pub(super) fn counter(&mut self, age: u8, first: bool) -> bool {
        let Some(last) = self.last.filter(|_| !self.turned) else {
            return false;
        };
        self.pass = Some(match (age, first, self.pass) {
            (0, true, _) if last.guard && last.edge.is_some_and(retreat::near_low_guard) => 258,
            (0, false, Some(258)) => 229,
            (1, false, Some(229)) => 231,
            _ => return false,
        });
        true
    }
    /// 베기 시작한 첫 틱인가. 멈춘 동안에는 부르지 않는다.
    pub(super) fn draws(&mut self, first: bool) -> bool {
        let was = std::mem::replace(&mut self.drew, first);
        first && !was
    }
    /// 막 어깨 위로 뽑아 든 검.
    pub(super) fn raise(&mut self) {
        if let Some(last) = &mut self.last {
            last.turn = -1.5;
        }
    }
    pub(super) fn pass(&self) -> Option<usize> {
        self.pass
    }
    /// 앞 틱에 그린 무기의 각도.
    pub(super) fn turn(&self) -> f32 {
        self.last.map_or(0., |l| l.turn)
    }
    /// 무기 끝이 앞보다 등 뒤에 가까운가.
    pub(super) fn behind(&self) -> bool {
        gap(self.turn(), 2.4) < gap(self.turn(), 0.)
    }
    /// 막 돌아선 몸인가.
    pub(super) fn turning(&self) -> bool {
        self.about > 0
    }
    /// 무기가 아래로 늘어지지 않고 멀리 뻗어 있는가.
    pub(super) fn reaches(&self) -> bool {
        gap(self.turn(), PI / 2.) > 1.35
    }
    /// 달리는 몸처럼 등 뒤에 끌고 있는가.
    pub(super) fn trails(&self) -> bool {
        gap(self.turn(), 2.4) < 0.9
    }
    /// 앞 틱에 달리고 있었는가.
    pub(super) fn ran(&self) -> bool {
        self.last.is_some_and(|l| l.ran)
    }
    /// 무기를 앞에 겨누고 있거나 머리 위에 치켜들고 있는가.
    pub(super) fn levels(&self) -> bool {
        self.last.is_some_and(|l| (-2.2..0.45).contains(&l.turn))
    }
    /// 무기를 머리 위에 치켜들고 있는가.
    pub(super) fn high(&self) -> bool {
        self.last.is_some_and(|l| (-2.2..-0.3).contains(&l.turn))
    }
    /// 무기를 머리 위에서 등 뒤로 넘겨 들고 있는가.
    pub(super) fn slung(&self) -> bool {
        self.last.is_some_and(|l| (-2.9..-1.2).contains(&l.turn))
    }
    /// 달리기 시작할 때 앞에 든 검을 뒤로 넘기는 데 드는 틱. 이미 뒤에 있으면 0이다.
    pub(super) fn tuck(&self) -> u8 {
        let turn = self.last.map_or(0., |l| l.turn);
        match turn {
            t if t < -1.6 => 0,
            t if t < 0.8 => 4,
            t if t < 1.3 => 3,
            t if t < 1.75 => 2,
            t if t < 1.95 => 1,
            _ => 0,
        }
    }
    /// 이번 틱에 그린 무기를 적어 둔다.
    pub(super) fn remember(&mut self, frame: cel::Imprint) {
        let (foot, face) = frame.stood();
        let (hand, tip) = frame.anchors();
        self.last = Some(Last {
            turn: frame.direction(hand, tip),
            ran: matches!(frame.cell(), Some(8..=23)),
            guard: matches!(frame.cell(), Some(63 | 64)),
            face,
            edge: Some([hand, tip].map(|p| (p - foot) * vec2(face, 1.))),
        });
    }
    pub(super) fn retreat(&self) -> [usize; 2] {
        let pair = cel::draws_back(self.turn());
        self.last
            .and_then(|l| l.edge)
            .map_or(pair, |edge| retreat::choose(edge, pair))
    }
    #[cfg(test)]
    fn keep(&mut self, turn: f32, ran: bool, face: f32) {
        self.last = Some(Last {
            turn,
            ran,
            face,
            guard: false,
            edge: None,
        });
    }
    /// 땅에서 줄에 끌려 미끄러진 틱. 0이면 끌려가지 않는다.
    /// 달리다 끌리면 검이 이미 등 뒤에 있어, 검이 가장 가까운 장에서 시작한다.
    pub(super) fn drag(&self, n: u8, s: &Stage) -> u8 {
        let front = cel::blade(cel::DRAG[0].1);
        let turn = self.last.map_or(front, |l| l.turn);
        match n {
            n if s.freeze > 0 => n,
            _ if !cel::towed(s) => 0,
            0 => cel::DRAG
                .into_iter()
                .min_by(|a, b| {
                    let near = |c: usize| gap(turn, cel::blade(c));
                    near(a.1).total_cmp(&near(b.1))
                })
                .map_or(1, |c| c.0),
            16.. => 7,
            n => n + 1,
        }
    }
    /// 지나가는 칸.
    pub(super) fn cell(&self) -> Option<usize> {
        self.plan.last().copied()
    }
    /// 뛰어오르는 칸. 앞에 들고 있던 검은 아래를 지나 뒤로 간다.
    pub(super) fn leap(&self, cell: usize) -> usize {
        match cell {
            24 | 187 if self.rise => 232,
            25 if self.rise => 233,
            _ => cell,
        }
    }
    /// 팔을 올리는 칸. 검을 앞에 들고 있었으면 검이 아래로 내려오는 짝을 쓴다.
    /// 줄에 매달리러 올라가는 팔이면(`lifts`) 검도 미리 허리 쪽으로 내린다.
    pub(super) fn arm(&self, cell: usize, lifts: bool) -> usize {
        match cell {
            187 if self.rise => 219,
            188 if self.rise => 218,
            187 if lifts => 238,
            _ => cell,
        }
    }
}
/// `n`칸을 지나는 길 가운데 가장 큰 걸음이 가장 작은 길. 칸은 거꾸로 담는다.
fn path(from: f32, to: f32, cells: &[(usize, f32)], n: usize) -> (f32, Vec<usize>) {
    let straight = (gap(from, to), vec![]);
    if n == 0 {
        return straight;
    }
    cells
        .iter()
        .map(|&(c, turn)| {
            let (rest, mut plan) = path(turn, to, cells, n - 1);
            plan.push(c);
            (rest.max(gap(from, turn)), plan)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .filter(|best| best.0 < straight.0)
        .unwrap_or(straight)
}
/// 반대쪽을 보고 잰 같은 각도.
fn across(turn: f32) -> f32 {
    (TAU - turn).rem_euclid(TAU) - PI
}
fn gap(a: f32, b: f32) -> f32 {
    ((b - a + PI).rem_euclid(TAU) - PI).abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::{Aim, Mark};
    use macroquad::prelude::*;

    fn thrown() -> Rope {
        let aim = Aim {
            at: vec2(300., 0.),
            mark: Mark::Wall,
            shot: Default::default(),
            time: 8.,
        };
        Rope::Fly {
            tip: Vec2::ZERO,
            aim,
            age: 0,
        }
    }
    /// 톡 쳐서 땅을 끌려가는 동안 다리는 뛰지 않고, 무기는 한 장에 크게 돌지 않는다.
    #[test]
    fn a_pulled_body_slides_and_never_flaps() {
        use crate::{input::Actions, scene::Scene, world::World};
        for start in 100..=116 {
            let mut w = World::new(Scene::Explore);
            let mut wield = Wield::default();
            wield.keep(cel::blade(start), start > 100, 1.);
            let (mut n, mut cells) = (0, vec![]);
            for t in 0..60 {
                w.step(
                    Actions {
                        hook: t == 0,
                        ..Default::default()
                    },
                    Default::default(),
                );
                n = wield.drag(n, &w.line);
                assert_eq!(n > 0, cel::towed(&w.line));
                cells.extend(cel::drag_cell(n));
            }
            assert!(cells.len() > 12, "{start} {}", cells.len());
            // 다 누운 뒤에는 누운 채로 버틴다.
            assert!(
                cells[6..].iter().all(|c| matches!(c, 222 | 223)),
                "{cells:?}"
            );
            let mut last = cel::blade(start);
            for c in cells {
                let turn = cel::blade(c);
                assert!(gap(last, turn) < 0.9, "{start} {c} {}", gap(last, turn));
                last = turn;
            }
        }
    }
    #[test]
    fn a_weapon_behind_comes_round_in_steps_when_the_hook_leaves() {
        // 등 뒤 위로 넘어간 검과, 땅에 선 몸과 매달리는 몸.
        for (from, to) in [(2.9, 100), (-2.4, 141), (-2.9, 143), (0.6, 33)] {
            let mut w = Wield::default();
            w.keep(from, false, 1.);
            assert_eq!(w.step(&thrown(), false, Some(to), 0.), Way::Stay);
            let mut last = from;
            let mut widest = 0_f32;
            for _ in 0..3 {
                let Some(c) = w.cell() else { break };
                widest = widest.max(gap(last, cel::blade(c)));
                last = cel::blade(c);
                w.keep(last, false, 1.);
                w.step(&thrown(), false, Some(to), 0.);
            }
            widest = widest.max(gap(last, cel::blade(to)));
            assert!(w.cell().is_none(), "늦어도 넷째 틱에는 제 칸이다");
            assert!(widest < gap(from, cel::blade(to)) * 0.6, "{to}: {widest}");
        }
    }
    /// 줄에 매달려 젖혀진 몸의 무기는 제 칸에 머문다. 기운 각도를 무기가 넘어간 것으로 보지 않는다.
    #[test]
    fn a_leaning_body_on_the_rope_keeps_its_cell() {
        let held = Rope::Stuck {
            at: Vec2::ZERO,
            len: 90.,
            foe: None,
            crack: false,
            age: 9,
        };
        for cell in (32..=37).chain(141..=146) {
            for tilt in [-1.9, -1.05, -0.75, 0.75, 1.05, 1.9] {
                let mut w = Wield::default();
                for t in 0..12 {
                    w.keep(cel::blade(cell) + tilt, false, 1.);
                    w.step(&held, false, Some(cell), tilt);
                    assert!(w.cell().is_none(), "{cell} {tilt} {t}: {:?}", w.cell());
                }
            }
        }
    }
    /// 줄로 팔을 올리는 검과 등에서 뽑는 검은 뒤로 되돌아가지 않고 한 쪽으로만 내려온다.
    #[test]
    fn a_blade_sinks_to_the_hip_without_kicking_back() {
        let w = Wield::default();
        assert_eq!((w.arm(187, true), w.arm(187, false)), (238, 187));
        let turns = [188, w.arm(187, true), 141].map(cel::blade);
        assert!(turns.is_sorted_by(|a, b| a > b), "{turns:?}");
        assert!(gap(cel::blade(237), cel::blade(141)) < 0.25);
        assert!(gap(cel::blade(237), cel::blade(cel::STOWED)) < 0.25);
    }
    /// 머리 위까지 벤 채 달리며 내려앉은 검은 앞을 지나 뒤로 간다. 한 장에 크게 넘어가지 않는다.
    #[test]
    fn a_blade_overhead_comes_down_through_the_front() {
        let mut w = Wield::default();
        for (turn, high) in [(-1.7, true), (-0.6, true), (0.6, false), (2.4, false)] {
            w.keep(turn, false, 1.);
            assert_eq!(w.high(), high, "{turn}");
        }
        let path = [239, 31, 112, 113, 114, 115].map(cel::blade);
        assert!(gap(-1.57, path[0]) < 1.25, "{path:?}");
        assert!(
            path.windows(2)
                .all(|p| p[0] < p[1] && gap(p[0], p[1]) < 1.15),
            "{path:?}"
        );
    }
    /// 겨누기 시작할 때도 앞에 든 검이 한 틱에 등 뒤로 가지 않는다.
    #[test]
    fn a_weapon_in_front_goes_back_in_steps_when_the_aim_starts() {
        for to in [32, 187, 188] {
            let mut w = Wield::default();
            w.keep(0.6, false, 1.);
            assert_eq!(w.step(&Rope::Idle, true, Some(to), 0.), Way::Stay);
            let c = w.cell().expect("사이의 칸을 지난다");
            assert!((214..=219).contains(&c));
            assert!(gap(0.6, cel::blade(c)) < 1.2);
            let mut n = 0;
            while let Some(c) = w.cell() {
                w.keep(cel::blade(c), false, 1.);
                w.step(&Rope::Idle, false, Some(to), 0.);
                n += 1;
            }
            assert!(n < 5, "{to}: {n}");
        }
        // 겨누지 않으면 그대로다.
        let mut w = Wield::default();
        w.keep(0.6, false, 1.);
        w.step(&Rope::Idle, false, Some(187), 0.);
        assert!(w.cell().is_none());
    }
    /// 무기는 앞뒤로 넘어갈 때 사이의 칸을 지난다. 두 틱을 넘기지 않아 몸짓이 늦지 않다.
    #[test]
    fn a_blade_never_flips_over_in_one_frame() {
        for (from, to) in [
            (0, 185),
            (2, 113),
            (31, 113),
            (186, 0),
            (197, 25),
            (219, 25),
        ] {
            let goal = cel::blade(to);
            let mut w = Wield::default();
            let (mut last, mut widest, mut n) = (cel::blade(from), 0_f32, 0);
            loop {
                w.keep(last, false, 1.);
                w.cross(goal, cel::between(to));
                let turn = w.pass().map_or(goal, cel::blade);
                widest = widest.max(gap(last, turn));
                last = turn;
                if w.pass().is_none() {
                    break;
                }
                n += 1;
            }
            assert!(n <= 2, "{from} {to}: {n}");
            assert!(widest < 1.1, "{from} {to}: {widest}");
        }
    }
    /// 위로 벤 채 내려앉아 곧바로 달려도 검이 한 장에 등 뒤로 가지 않는다.
    #[test]
    fn a_high_blade_comes_down_in_front_before_the_run() {
        let mut w = Wield::default();
        w.keep(cel::blade(239), false, 1.);
        assert!(w.high());
        w.cross(cel::blade(112), cel::LOWERS);
        assert_eq!(w.pass(), Some(31));
        assert!(gap(cel::blade(239), cel::blade(31)) < 1.2);
    }
    /// 줄을 쥐고 달리다 베어도 앞에 든 검이 한 장에 등 뒤로 가지 않는다.
    #[test]
    fn a_cut_on_the_rope_takes_the_blade_back_in_steps() {
        for from in [100, 107, 109, 111] {
            let mut w = Wield::default();
            let mut last = cel::blade(from);
            for goal in [165_f32, -144.].map(f32::to_radians) {
                w.keep(last, true, 1.);
                w.cross(goal, cel::PULLS);
                let turn = w.pass().map_or(goal, cel::blade);
                assert!(gap(last, turn) < 1.25, "{from}: {}", gap(last, turn));
                last = turn;
            }
        }
    }
    /// 공중의 타로 들어가는 무기도 닿기 전의 두 틱 안에 돌아 있다.
    #[test]
    fn an_air_cut_starts_from_where_the_last_one_left_the_blade() {
        // 올려 벤 뒤의 첫 타와, 첫 타가 닿은 뒤의 둘째 타. 뒤의 셋은 그 타의 앞 세 칸이다.
        for (flurry, from, cells) in [(1, 3, [51, 52, 53]), (2, 54, [68, 69, 70])] {
            let mut w = Wield::default();
            let mut last = cel::cut_blade(from);
            for (t, c) in cells.into_iter().enumerate() {
                let goal = cel::cut_blade(c);
                w.keep(last, false, 1.);
                w.cross(goal, cel::joins(if t < 2 { flurry } else { 0 }));
                let turn = w.pass().map_or(goal, cel::blade);
                assert!(gap(last, turn) < 1.1, "{flurry} {t}: {}", gap(last, turn));
                last = turn;
            }
        }
    }
    /// 돌아선 몸의 무기는 화면에서 있던 자리에 있다. 앞에 있던 것은 등 뒤가 된다.
    #[test]
    fn a_turned_body_keeps_its_weapon_where_it_was() {
        for turn in [0.4, 2.6, -1.4, -2.8] {
            let mut w = Wield::default();
            assert!(!w.faces(1.));
            w.keep(turn, false, 1.);
            assert!(!w.faces(1.) && w.faces(-1.) && !w.faces(-1.));
            assert!((w.turn().cos() + turn.cos()).abs() < 1e-5);
            assert!((w.turn().sin() - turn.sin()).abs() < 1e-5);
        }
    }
    #[test]
    fn running_legs_keep_their_step_and_others_start_where_the_blade_is() {
        let mut w = Wield::default();
        w.keep(0.6, true, 1.);
        assert_eq!(w.step(&thrown(), false, Some(101), 0.), Way::Stay);
        let mut w = Wield::default();
        w.keep(0.6, false, 1.);
        let Way::Stride(c) = w.step(&thrown(), false, Some(101), 0.) else {
            panic!("선 몸은 검 가까운 걸음에서 떠난다");
        };
        assert!(gap(0.6, cel::blade(c)) < 0.3);
        // 던진 뒤에는 다시 고르지 않는다.
        w.keep(3., false, 1.);
        assert_eq!(w.step(&thrown(), false, Some(101), 0.), Way::Stay);
        // 줄을 거두고 다시 던지면 새로 고른다.
        w.step(&Rope::Idle, false, Some(0), 0.);
        assert_ne!(w.step(&thrown(), false, Some(111), 0.), Way::Stay);
    }
}
