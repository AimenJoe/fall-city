//! 던지는 첫 틱에 검이 있던 자리. 벤 뒤 곧바로 던지면 등 뒤의 무기가 한 번에 앞으로 가므로,
//! 그 사이의 칸을 골라 두 틱에 걸쳐 지나간다. 줄과 몸의 자리는 첫 틱부터 제자리다.
use super::cel;
use crate::hook::Rope;
use std::f32::consts::{PI, TAU};

/// 이보다 적게 도는 무기는 그대로 둔다.
const NEAR: f32 = 1.05;

#[derive(Clone, Copy, Default)]
pub(super) struct Wield {
    /// 앞 틱에 그린 무기의 각도. 보는 쪽이 앞이고, 달리던 칸이었는가.
    last: Option<(f32, bool)>,
    /// 앞 틱에 고리가 날고 있었는가. 매달린 채 다시 던져도 새로 던진 것이다.
    out: bool,
    plan: [usize; 2],
    left: u8,
}
/// 던진 틱에 할 일.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way {
    Stay,
    /// 끌려가며 달리는 걸음을 이 칸에서 시작한다.
    Stride(usize),
}
impl Wield {
    /// `cell`은 이번 틱에 그릴 칸이다. 베는 중이거나 딴 그림이면 없다.
    pub(super) fn step(&mut self, rope: &Rope, cell: Option<usize>) -> Way {
        let out = matches!(rope, Rope::Fly { .. });
        let was = std::mem::replace(&mut self.out, out);
        let threw = out && !was;
        self.left = self.left.saturating_sub(1);
        let (Some(cell), Some((from, ran))) = (cell, self.last.filter(|_| threw)) else {
            return Way::Stay;
        };
        let to = cel::blade(cell);
        if gap(from, to) < NEAR {
            return Way::Stay;
        }
        let through = match cell {
            100 => 101..=116,
            141..=146 => 147..=158,
            // 달리던 다리는 제 걸음을 지킨다.
            101..=116 if !ran => {
                let near = |c: &usize| gap(from, cel::blade(*c));
                return (101..=116)
                    .min_by(|a, b| near(a).total_cmp(&near(b)))
                    .map_or(Way::Stay, Way::Stride);
            }
            _ => return Way::Stay,
        };
        // 세 걸음 가운데 가장 큰 걸음이 가장 작은 두 칸.
        let widest = |a: usize, b: usize| {
            let (a, b) = (cel::blade(a), cel::blade(b));
            gap(from, a).max(gap(a, b)).max(gap(b, to))
        };
        let pairs = through
            .clone()
            .flat_map(|a| through.clone().map(move |b| [a, b]));
        if let Some(plan) = pairs.min_by(|p, q| widest(p[0], p[1]).total_cmp(&widest(q[0], q[1]))) {
            (self.plan, self.left) = (plan, 2);
        }
        Way::Stay
    }
    /// 이번 틱에 그린 무기를 적어 둔다.
    pub(super) fn keep(&mut self, turn: f32, ran: bool) {
        self.last = Some((turn, ran));
    }
    /// 지나가는 칸.
    pub(super) fn cell(&self) -> Option<usize> {
        (self.left > 0).then(|| self.plan[usize::from(2 - self.left)])
    }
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
        };
        Rope::Fly {
            tip: Vec2::ZERO,
            aim,
        }
    }
    #[test]
    fn a_weapon_behind_comes_round_in_steps_when_the_hook_leaves() {
        // 등 뒤 위로 넘어간 검과, 땅에 선 몸과 매달리는 몸.
        for (from, to) in [(2.9, 100), (-2.4, 141), (-2.9, 143)] {
            let mut w = Wield::default();
            w.keep(from, false);
            assert_eq!(w.step(&thrown(), Some(to)), Way::Stay);
            let mut last = from;
            let mut widest = 0_f32;
            for _ in 0..2 {
                let c = w.cell().expect("두 틱은 지나가는 칸이 있다");
                widest = widest.max(gap(last, cel::blade(c)));
                last = cel::blade(c);
                w.step(&thrown(), Some(to));
            }
            widest = widest.max(gap(last, cel::blade(to)));
            assert!(w.cell().is_none(), "세 틱째에는 제 칸이다");
            assert!(widest < gap(from, cel::blade(to)) * 0.75, "{to}: {widest}");
        }
    }
    #[test]
    fn running_legs_keep_their_step_and_others_start_where_the_blade_is() {
        let mut w = Wield::default();
        w.keep(0.6, true);
        assert_eq!(w.step(&thrown(), Some(101)), Way::Stay);
        let mut w = Wield::default();
        w.keep(0.6, false);
        let Way::Stride(c) = w.step(&thrown(), Some(101)) else {
            panic!("선 몸은 검 가까운 걸음에서 떠난다");
        };
        assert!(gap(0.6, cel::blade(c)) < 0.3);
        // 던진 뒤에는 다시 고르지 않는다.
        w.keep(3., false);
        assert_eq!(w.step(&thrown(), Some(101)), Way::Stay);
        // 줄을 거두고 다시 던지면 새로 고른다.
        w.step(&Rope::Idle, Some(0));
        assert_ne!(w.step(&thrown(), Some(111)), Way::Stay);
    }
}
