//! CEL 길잡이의 그림 선택과 접점. 시뮬레이션에는 쓰지 않는다.
use super::{Mark, Rope, Stage, BODY, T};
use crate::combat::Weapon;
use crate::hook::{
    cel_map,
    map::{Cell, Map, Tile, TILE},
};
use crate::tow::{Feat, Trick};
use macroquad::prelude::*;
use std::f32::consts::TAU;

fn palm_frame(chain: u8, age: u8) -> Option<usize> {
    (chain == 1 && age < 17).then_some(age as usize)
}

fn followup_frame(chain: u8, age: u8) -> Option<usize> {
    match chain {
        2 if age < 17 => Some(age as usize),
        3 if age < 24 => Some(17 + age as usize),
        _ => None,
    }
}

/// 줄을 쥔 몸. 줄은 왼손이 쥐고 검은 오른손에 남는다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hold {
    /// 발을 디디고 앞으로 당긴다.
    Tow,
    /// 공중에서 옆이나 아래로 팔을 뻗는다.
    Reach,
    /// 머리 위의 줄에 매달린다.
    Hang,
}
/// 매달린 몸이 기우는 축. 발에서 잰다.
pub(super) const CORE: Vec2 = vec2(0., -31.);
/// 그림 속 왼주먹. 매달릴 때는 축에서, 나머지는 발에서 잰다.
const FIST: Vec2 = vec2(3., -51.);
pub(super) const REACH: Vec2 = vec2(25., -47.);
/// 머리 위의 주먹이 앞으로 내려오는 동안의 두 칸과 그 왼주먹. 올라갈 때는 거꾸로 쓴다.
const LOWER: [(usize, Vec2); 2] = [(187, vec2(17., -67.)), (188, vec2(21., -55.))];
/// 땅에 발을 디딘 채 같은 자리로 팔을 내리는 두 칸.
const PLANT: [usize; 2] = [225, 226];
/// 줄을 쥔 주먹은 머리 위에 둔 채 발끝으로 선 칸.
const TOES: usize = 224;
/// 줄을 쥔 채 바닥에 선 몸. 다음 열두 칸은 그 다리로 도는 매달려 베기다.
const STANDS: usize = 268;
/// 공중에서 도는 두 칸에서 줄을 쥔 손. 앞을 보는 칸에서는 줄이 배 앞을 지난다.
const ABOUT: [Vec2; 2] = [vec2(24., -44.), vec2(0., -40.)];
/// 벽으로 다가가는 칸의 주먹.
const NEARS: Vec2 = vec2(27., -54.);
/// 공중제비로 베는 동안 검을 안 쥔 손. 리그의 왼 손목에서 잰 값이다.
#[rustfmt::skip]
const FREE: [[f32; 2]; 17] = [
    [14.4, -38.8], [12.4, -40.1], [9.2, -39.3], [3.4, -31.6], [4.6, -33.7], [2.1, -29.4],
    [-2.5, -29.8], [-4.4, -33.6], [-2.7, -37.4], [0.5, -39.5], [4.2, -40.3], [7.2, -40.3],
    [9.5, -40.], [11.5, -39.6], [13., -39.1], [13.9, -38.9], [14.2, -38.8],
];
/// 등에 줄이 감기는 자리.
const SPOOL: Vec2 = vec2(-11., -42.);
/// 겨누는 동안 남은 줄이 걸린 허리. 몸에 가린다.
const BELT: Vec2 = vec2(1., -34.);

fn line(s: &Stage) -> Option<Vec2> {
    let tip = match s.rope {
        Rope::Idle => return None,
        Rope::Back { tip } => tip,
        Rope::Fly { aim, .. } => aim.at,
        Rope::Yank { foe, .. } => s.foes[foe].mid(),
        Rope::Stuck { at, foe, .. } => foe.map_or(at, |i| s.foes[i].mid()),
    };
    Some(tip - s.hero.at - vec2(BODY.x * 0.5, BODY.y) - CORE)
}

pub(super) fn hold(s: &Stage, footing: &Footing) -> Hold {
    if !s.hero.ground && footing.cut.or(footing.coast).is_some_and(|c| c.0) {
        return Hold::Hang;
    }
    footing.kept.map_or_else(|| reach(s, footing), |k| k.0)
}
/// 몸 가운데에서 `side` 쪽 벽까지. 발에서 잰 높이마다 보고, 멀면 60에서 그친다.
fn gap(s: &Stage, side: f32, heights: &[f32]) -> f32 {
    let foot = s.hero.at + vec2(BODY.x * 0.5, BODY.y);
    let wall = |y: &f32| {
        let cells = (0..5).map(|i| Cell::at(foot + vec2(i as f32 * 15. * side, -y)));
        let hit = cells.into_iter().find(|c| s.map.get(*c).blocks())?;
        // 그 칸에서 몸 쪽을 보는 면까지.
        let face = (hit.0 as f32 + if side > 0. { 0. } else { 1. }) * TILE;
        Some(((face - foot.x) * side).clamp(0., 60.))
    };
    heights.iter().filter_map(wall).fold(60., f32::min)
}

/// 앞의 벽에 걸고 바짝 당겨져 짧은 줄을 쥐었는가. 그때는 벽까지의 거리를 준다.
/// 두 발로 벽을 딛고 손은 고리 옆을 짚는다.
fn braced(s: &Stage, was: bool) -> Option<f32> {
    // 한 번 짚은 벽은 조금 멀어져도 놓지 않는다.
    let spare = if was { 12. } else { 0. };
    let ring = line(s).filter(|d| d.y > -34. && d.y < 34. + spare && d.x * s.hero.face > 8.)?;
    let bitten = matches!(s.rope, Rope::Stuck { foe: None, .. });
    if !bitten || s.hero.ground || s.hero.swing.is_some() {
        return None;
    }
    let far = |heights: &[f32]| gap(s, s.hero.face, heights);
    // 발과 손이 모두 닿을 벽이라야 한다.
    let (low, high) = (far(&[14.]), far(&[50.]));
    // 고리가 박힌 벽이 바로 그 벽이라야 한다. 더 먼 벽의 고리는 짚은 손에서 떨어져 보인다.
    let same = (ring.x * s.hero.face - high).abs() < 10.;
    (same && low.max(high) < 36. + spare).then_some(low.min(high))
}

/// 벽을 짚은 자세로 그리는 동안의 벽까지 거리.
fn braces(s: &Stage, footing: &Footing) -> Option<f32> {
    braced(s, footing.brace).filter(|_| hold(s, footing) == Hold::Reach)
}
/// 지금 틱만 보고 고른 자세.
fn reach(s: &Stage, footing: &Footing) -> Hold {
    if footing.planted(s) {
        return Hold::Tow;
    }
    if footing.brace {
        return Hold::Reach;
    }
    // 줄을 타고 고리보다 조금 높이 솟을 때까지는 매달린 자세를 지킨다. 고리로 날아가는
    // 줄도 걸린 뒤와 같은 자로 재야, 걸리는 틱에 자세가 바뀌지 않는다.
    let bound = match s.rope {
        Rope::Fly { aim, .. } => {
            !s.hero.ground && matches!(aim.mark, Mark::Wall | Mark::Crack | Mark::Bell(_))
        }
        _ => s.hanging(),
    };
    let low = if bound { 0.5 } else { -0.2 };
    match line(s) {
        Some(d) if d.y > d.length() * low => Hold::Reach,
        _ => Hold::Hang,
    }
}

/// 줄에 매달려 있는가. 줄이 없으면 어떤 자세로도 쥐지 않는다.
pub(super) fn hangs(s: &Stage, footing: &Footing) -> bool {
    let hung = || !matches!(s.rope, Rope::Idle) && hold(s, footing) == Hold::Hang;
    match footing.cut.or(footing.coast) {
        Some((true, _)) => !s.hero.ground || hung(),
        Some((false, _)) => false,
        None => hung(),
    }
}

/// 떠 있는 몸처럼 그리는가. 줄에 매달린 채 바닥을 스치는 몸은 아직 디디지 않았으니
/// 가운데를 축으로 기운다. 발을 축으로 돌리면 주먹이 줄에서 떨어진다.
pub(super) fn aloft(s: &Stage, footing: &Footing) -> bool {
    !s.hero.ground || hangs(s, footing)
}

/// 땅에서 줄에 끌려 앞으로 미끄러지는가. 발이 따라갈 수 없는 빠르기라 뛰지 않는다.
pub(super) fn towed(s: &Stage) -> bool {
    let h = &s.hero;
    h.ground && matches!(s.rope, Rope::Stuck { .. }) && h.v.x * h.face > 5.5
}

/// 던진 자세에서 두 틱씩 뒤로 누우며 앞에 든 검을 등 뒤로 넘긴다. 칸과 그 칸이 시작하는 틱.
pub(super) const DRAG: [(u8, usize); 5] = [(1, 100), (3, 220), (5, 221), (7, 222), (12, 223)];
/// 다 누운 뒤에는 마지막 두 장을 오가며 버틴다.
pub(super) fn drag_cell(n: u8) -> Option<usize> {
    DRAG.iter().rev().find(|d| d.0 <= n).map(|d| d.1)
}

/// 땅에서 갈고리를 지나쳐 줄이 등 뒤로 넘어갔는가. 앞으로 뻗은 손에서 줄이 나오면
/// 몸을 꿰뚫어 보이므로 등에서 끌고 간다.
pub(super) fn trails(s: &Stage, footing: &Footing) -> bool {
    let past = if footing.drag > 0. { -4. } else { -14. };
    hold(s, footing) == Hold::Tow && line(s).is_some_and(|d| d.x * s.hero.face < past)
}

/// 줄을 쥔 자세의 표에 없는 칸. 벽을 짚거나 팔을 옮긴다.
pub(super) fn held_cell(footing: &Footing) -> Option<usize> {
    if footing.wound {
        return Some(152);
    }
    let arm = footing.elbow().map(|a| match footing.on {
        0 => LOWER[a].0,
        _ => PLANT[a],
    });
    arm.or(wall_cell(footing))
}

/// 매달린 채 바닥에 내려앉은 칸. 닿는 틱에는 발끝으로, 다음 틱부터는 발바닥으로 선다.
pub(super) fn on_toes(footing: &Footing) -> Option<usize> {
    let cell = if footing.on > 1 { STANDS } else { TOES };
    (footing.on > 0 && matches!(footing.kept, Some((Hold::Hang, _)))).then_some(cell)
}

/// 발이 바닥에 닿지 않게 매달렸는가. 발끝으로 선 몸은 고리를 등에서 꺼내지 않는다.
/// 그 칸에는 디딘 발이 없다.
pub(super) fn dangles(s: &Stage, footing: &Footing) -> bool {
    hangs(s, footing) && on_toes(footing).is_none()
}

/// 매달렸던 줄을 놓은 뒤 팔이 내려오는 칸.
pub(super) fn letting_go(footing: &Footing) -> Option<usize> {
    footing.freed.map(|a| LOWER[a].0)
}

/// 벽을 짚은 자세의 칸. 두 발과 주먹이 한 벽면에 닿는다.
pub(super) fn wall_cell(footing: &Footing) -> Option<usize> {
    match footing.near {
        0 => None,
        1..=3 => Some(204),
        _ => Some(37),
    }
}

/// 공중에서 앞으로 뻗은 손의 줄이 몸을 가로질러 발아래로 가는가.
pub(super) fn crosses(s: &Stage, footing: &Footing) -> bool {
    if s.hero.ground || hangs(s, footing) {
        return false;
    }
    if footing.cuts(s).is_some() {
        // 도는 몸에 가린 손을 줄이 대신 보여 준다. 뒤에 그리면 다리 사이에서 솟는다.
        return !matches!(s.rope, Rope::Idle);
    }
    // 벽을 짚은 주먹은 고리를 덮는다.
    hold(s, footing) == Hold::Reach
        && footing.near == 0
        && (footing.flip > 0 || line(s).is_some_and(|d| d.y > d.x.abs() * 0.5))
}

/// 발에서 바로 아래 바닥까지. 멀면 80에서 그친다.
pub(super) fn clearance(s: &Stage) -> f32 {
    let foot = s.hero.at + vec2(BODY.x * 0.5, BODY.y);
    let tile = (0..20)
        .map(|i| i as f32 * 4.)
        .find(|d| s.map.get(Cell::at(foot + vec2(0., *d + 1.))).blocks())
        .unwrap_or(80.);
    let over = |b: &crate::collision::Aabb| b.y >= foot.y && (b.x..b.right()).contains(&foot.x);
    s.ledge
        .filter(over)
        .map_or(tile, |b| tile.min(b.y - foot.y))
}

/// 주먹의 가운데에서 장갑 끝까지.
const GLOVE: f32 = 7.;
/// 머리에서 바로 위 천장까지. `off`는 발에서 잰 옆자리다. 멀면 60에서 그친다.
fn headroom(s: &Stage, off: f32) -> f32 {
    let head = s.hero.at + vec2(BODY.x * 0.5 + off, 0.);
    let shut = |dx: f32, up: f32| s.map.get(Cell::at(head + vec2(dx, -up))).blocks();
    // 옆 벽 속의 기둥은 천장이 아니다.
    let sides = [-5., 5.].into_iter().filter(|dx| !shut(*dx, -4.));
    let gap = sides.filter_map(|dx| (1..=30).map(|i| i as f32 * 2.).find(|up| shut(dx, *up)));
    gap.fold(60., f32::min) - 2.
}

/// 다음 틱의 기울기. 줄이 늘어지면 몸이 다시 곧게 처진다.
pub(super) fn sway(s: &Stage, footing: &Footing, now: f32, reach: f32) -> f32 {
    let goal = match line(s) {
        Some(d) if hold(s, footing) == Hold::Hang => {
            let taut = match s.rope {
                Rope::Stuck { len, .. } => (1.2 - (len - d.length()) / 70.).clamp(0., 1.),
                _ => 0.6,
            };
            // 바닥이 가까우면 몸을 눕히지 않는다. 다리와 검이 땅에 묻힌다.
            let room =
                if footing.on > 0 { 0.06 } else { 0.22 } + 0.88 * (clearance(s) / 70.).min(1.);
            d.x.atan2((-d.y).max(1.)).clamp(-room, room) * taut
        }
        // 벽을 짚은 몸은 곧게 선다.
        Some(_) if braces(s, footing).is_some() => -0.06 * s.hero.face,
        _ => 0.,
    };
    // 벽이 가까우면 그쪽으로 눕지 않는다. 투구와 주먹이 돌 속에 묻힌다. 곧 닿을 벽도 미리 본다.
    let lean = |side: f32| {
        let far = gap(s, side, &[40., 56., 72.]) - (s.hero.v.x * side * 2.).max(0.);
        ((far - 17.) / 28.).min(far / 51.).clamp(0.05, 0.9).asin()
    };
    let (left, right) = (-lean(-1.), lean(1.));
    let goal = goal.clamp(left, right);
    let rate = if (left..=right).contains(&now) {
        0.24
    } else {
        0.5
    };
    // 줄을 감아 오를 때는 한 번 당길 때마다 몸이 살짝 튕긴다.
    now + (goal + reach * 0.1 - now) * rate
}

/// 고리에 바짝 당겨지면 주먹이 고리를 뚫지 않을 만큼 몸을 조금 낮춰 그린다.
pub(super) fn sink(s: &Stage, footing: &Footing) -> Vec2 {
    let near = match line(s) {
        Some(d) if s.hanging() && hold(s, footing) == Hold::Hang => {
            let short = (FIST.length() - d.length()).clamp(0., 22.);
            short.max(footing.stoop)
        }
        Some(_) if s.hero.ground => 0.,
        Some(_) => match braces(s, footing) {
            Some(_) => {
                // 매달려 처져 있던 몸은 다가가며 제 높이로 올라온다.
                let low = 22. * (0.8 - 0.25 * f32::from(footing.near.max(1) - 1)).max(0.);
                return vec2(footing.shy, low);
            }
            None => return footing.settle(),
        },
        None => return footing.settle(),
    };
    vec2(0., near)
}

/// 줄이 시작하는 손. 발에서 잰 자리다.
pub(super) fn hand(s: &Stage, footing: &Footing, sway: f32) -> Vec2 {
    let turn = Vec2::from_angle(sway);
    let side = vec2(s.hero.face, 1.);
    if strikes(s) {
        return footing.from.lerp(CORE, footing.belt) * side;
    }
    if let Some(age) = footing.cuts(s).filter(|_| !hangs(s, footing)) {
        // 공중제비 중에는 빈손이 줄을 쥔다. 땅의 베기에서는 줄이 허리에 걸린다.
        return if s.hero.ground {
            footing.from.lerp(CORE, footing.belt) * side
        } else {
            footing.settle() + Vec2::from(FREE[usize::from(age).min(16)]) * side
        };
    }
    let at = match (hold(s, footing), footing.flip, footing.elbow()) {
        (Hold::Tow, _, Some(arm)) => return LOWER[arm].1 * side,
        (Hold::Tow, ..) => {
            let front = REACH.lerp(SPOOL, footing.drag);
            return front.lerp(CORE, footing.belt) * side;
        }
        (Hold::Reach, 3, _) => ABOUT[0] * vec2(-1., 1.),
        (Hold::Reach, 2, _) => ABOUT[1],
        (Hold::Reach, 1, _) => ABOUT[0],
        (.., Some(arm)) => LOWER[arm].1,
        (Hold::Reach, ..) if (1..=3).contains(&footing.near) => NEARS,
        (Hold::Reach, ..) => REACH,
        (Hold::Hang, ..) => CORE + FIST,
    };
    CORE + sink(s, footing) + turn.rotate(at * side - CORE)
}

/// 매달린 채 베는 열두 장은 공중 베기와 같은 틱에 넘어간다.
fn hang_cell(legs: u8, swing: Option<u8>, ground: bool) -> usize {
    match swing {
        // 바닥에 닿은 채 돌아 베는 몸은 발로 선다.
        Some(age) => {
            let first = if ground { STANDS + 1 } else { 147 };
            first + cel_map::ARCS[usize::from(age).min(16)]
        }
        None => 141 + usize::from(legs.min(5)),
    }
}

/// 앞 타를 거두던 중이나 다 거둔 뒤에 늦게 이으면, 거두던 그림을 두 틱 되감아 검을 다시 가져간다.
/// 셋째 타는 셋째 틱에 뛰어오르는 칸으로 넘어가야 몸이 한 번에 솟지 않는다.
/// `from`은 이은 틱에 보이던 앞 타의 칸이다.
pub(super) fn rewind(chain: u8, age: u8, from: u8) -> Option<usize> {
    let back = from.checked_sub(12)?;
    let left = if chain == 2 {
        back * 2u8.checked_sub(age)? / 3
    } else {
        back * 1u8.checked_sub(age)? / 2
    };
    (chain > 1 && age < 2).then(|| usize::from(12 + left))
}

pub(super) fn painted_cell(index: usize, legs: u8) -> usize {
    cel_map::CELLS[index]
        + if (96..128).contains(&index) {
            legs as usize
        } else {
            0
        }
}

/// 줄을 쥔 채 발을 디뎠는가. 세 틱 이어서 디뎌야 디딘 자세가 되고, 바닥에서 살짝
/// 튀는 동안은 지킨다. 한두 틱마다 바꾸면 자세가 깜빡인다.
#[derive(Default)]
pub(super) struct Footing {
    on: u8,
    off: u8,
    set: bool,
    /// 줄을 쥔 자세와 그 자세로 지낸 틱.
    kept: Option<(Hold, u8)>,
    /// 공중에서 베기 시작할 때 매달려 있었는가, 그리고 그 베기의 나이. 도중에 줄을
    /// 걸거나 놓아도 휘두르던 검은 그 몸짓으로 끝난다.
    cut: Option<(bool, u8)>,
    /// 규칙이 도중에 그만둔 베기. 매달려 벤 것인가와 틱. 줄을 놓거나 던져도 돌던 몸은
    /// 마저 돌아 선다. 거꾸로 선 채 다른 몸짓으로 바꾸지 않는다.
    coast: Option<(bool, u8)>,
    /// 마저 돈 몸이 막 줄에 매달렸는가. 치켜든 검은 등 뒤를 지나 내려온다.
    wound: bool,
    /// 벽을 짚었는가. 놓은 줄이 돌아오는 동안에도 다시 매달리지 않는다.
    brace: bool,
    /// 짚은 자세로 그린 틱. 처음 세 틱은 무릎을 접으며 다가간다.
    near: u8,
    /// 짚을 벽이 이어진 틱. 모서리를 스치는 한두 틱에는 짚지 않는다.
    wall: u8,
    /// 머리 위와 앞 사이에서 팔을 옮기는 중인 칸.
    arm: Option<usize>,
    /// 줄을 놓고 팔이 내려오는 중인 칸.
    freed: Option<usize>,
    /// 앞 틱에 줄을 쥐었던 자세와 보던 쪽.
    last: Option<(Hold, f32)>,
    /// 뻗은 채 공중에서 돌아선 뒤 남은 틱.
    flip: u8,
    /// 줄이 앞의 손(0)에서 등(1)으로 넘어간 몫.
    drag: f32,
    /// 땅에서 베는 동안 줄이 허리에 걸린 몫.
    belt: f32,
    /// 앞 틱에 줄이 나오던 자리와, 허리로 옮겨 가기 시작한 자리. 보는 쪽이 앞이다.
    grip: Vec2,
    from: Vec2,
    /// 줄을 쥔 채 베던 자세.
    cuts: Option<Hold>,
    /// 머리 위의 주먹이 천장에 묻히지 않게 몸을 낮춰 그리는 만큼.
    stoop: f32,
    /// 뻗은 주먹이 앞의 벽에 묻히지 않게 몸을 물려 그리는 만큼.
    shy: f32,
    /// 위아래가 모두 좁아 팔을 굽혀 쥐었는가.
    bent: bool,
}
/// 벽을 짚기까지 이어져야 하는 틱.
const LEANS: u8 = 4;
/// 공중에서 한 번 잡은 자세를 지키는 틱.
const KEEP: u8 = 7;
impl Footing {
    pub(super) fn step(&mut self, s: &Stage) {
        if s.hero.ground {
            self.on = self.on.saturating_add(1);
            self.off = 0;
            // 매달린 채 바닥을 스치면 더 오래 디뎌야 당기는 자세로 바꾼다. 곧 다시 떠오른다.
            let hung = matches!(self.kept, Some((Hold::Hang, _)));
            // 바늘이 아직 날아가면 걸리자마자 떠오르므로 그대로 기다린다.
            let flies = matches!(s.rope, Rope::Fly { .. });
            self.set |= self.on > if hung { 6 } else { 2 } && !(hung && flies);
        } else {
            self.on = 0;
            self.off = self.off.saturating_add(1);
            // 달리다 낮은 천장에 걸면 여러 틱을 낮게 떠 간다.
            self.set &= self.off < 8 && s.hero.v.y.abs() < 3.;
        }
        self.wall = match braced(s, self.brace) {
            Some(_) => self.wall.saturating_add(1),
            None => 0,
        };
        // 한 번 짚으면 벽이 곧 끝나도 네 틱은 지킨다.
        let fresh = (1..LEANS).contains(&self.near)
            && s.hanging()
            && !s.hero.ground
            && s.hero.swing.is_none();
        self.brace =
            self.wall >= LEANS || fresh || self.brace && matches!(s.rope, Rope::Back { .. });
        let now = (!matches!(s.rope, Rope::Idle)).then(|| reach(s, self));
        self.kept = now.map(|now| match self.kept {
            Some((old, n)) if old == now => (old, n.saturating_add(1)),
            // 디디고 뛰는 것은 곧바로 바꾼다. 공중의 두 자세만 번갈아 튀지 않게 한다.
            Some((old, n)) if n < KEEP && old != Hold::Tow && now != Hold::Tow => (old, n + 1),
            _ => (now, 1),
        });
        let last = self.cut.take();
        self.cut = s.hero.swing.and_then(|age| {
            let same = last.filter(|(_, was)| *was <= age).map(|c| c.0);
            // 바닥을 한 틱 스치고 다시 떠도 몸짓을 새로 고르지 않는다.
            // 땅에서 이어 베면 줄이 머리 위에 있어도 다시 매달리지 않는다.
            let low = last.filter(|c| s.hero.ground && !c.0).map(|c| c.0);
            let hung = same
                .or(low)
                .or_else(|| (!s.hero.ground).then(|| hangs(s, self)))?;
            Some((hung, age))
        });
        let wheels = self.coast.is_some_and(|(hung, age)| !hung && age == 7);
        self.coast = self
            .coast
            .map(|(hung, age)| (hung, age + u8::from(s.freeze == 0)))
            .or(last
                .filter(|(hung, age)| if *hung { 2..=3 } else { 3..=6 }.contains(age))
                .map(|(hung, age)| (hung, age + 1)))
            .filter(|(hung, age)| *age < if *hung { 5 } else { 8 } && self.coasts(s, *hung));
        let hangs = !s.hero.ground && s.hero.swing.is_none() && self.coast.is_none();
        self.wound = wheels && hangs && matches!(self.kept, Some((Hold::Hang, _)));
        self.near = if self.brace && matches!(self.kept, Some((Hold::Reach, _))) {
            self.near.saturating_add(1)
        } else {
            0
        };
        // 매달려 벤 몸은 베고 난 뒤에도 잠깐 매달린 채다. 베는 동안 가려진 자세가 한두
        // 틱 튀어나왔다 돌아가지 않는다.
        if let (Some((true, _)), Some((Hold::Reach, _))) = (self.cut, self.kept) {
            self.kept = Some((Hold::Hang, 0));
        }
        if s.freeze == 0 {
            self.pass(s);
        }
    }
    /// 그만둔 베기를 마저 그려도 되는가. 새 몸짓이 있으면 그것이 먼저다.
    fn coasts(&self, s: &Stage, hung: bool) -> bool {
        let h = &s.hero;
        let busy = h.swing.is_some() || h.holding.is_some() || h.thrown > 0 || h.down > 0;
        let rope = match s.rope {
            Rope::Idle | Rope::Back { .. } => true,
            Rope::Fly { .. } | Rope::Stuck { .. } => !hung,
            Rope::Yank { .. } => false,
        };
        let plain = h.flurry == 0 && h.hurt <= 40 && feat(s).is_none();
        self.off > 1 && !busy && rope && plain
    }
    /// 피하는 몸은 돌던 것을 곧바로 그만둔다.
    pub(super) fn drops(&mut self) {
        self.coast = None;
    }
    pub(super) fn coast(&self) -> Option<u8> {
        self.coast.map(|c| c.1)
    }
    /// 그림에서 베는 중인 틱.
    pub(super) fn cuts(&self, s: &Stage) -> Option<u8> {
        s.hero.swing.or(self.coast.map(|c| c.1))
    }
    /// 이 틱에 바닥을 떠났는가.
    pub(super) fn lifts(&self) -> bool {
        self.off == 1
    }
    /// 줄을 쥐지 않았는가.
    pub(super) fn free(&self) -> bool {
        self.kept.is_none()
    }
    /// 겨누던 손은 앞이나 머리 앞에 있다. 던지며 머리 위로 뻗을 때 그 손에서 이어 간다.
    pub(super) fn readied(&mut self, high: bool, face: f32) {
        (self.last, self.arm) = if high {
            (Some((Hold::Hang, face)), Some(1))
        } else {
            (Some((Hold::Reach, face)), None)
        };
    }
    /// 두 자세 사이를 잇는다. 규칙의 움직임은 첫 틱부터 그대로고 그림만 두 틱 뒤따른다.
    fn pass(&mut self, s: &Stage) {
        let old = self.last.take();
        let spun = matches!(self.coast, Some((true, _)));
        let live = spun || !matches!(s.rope, Rope::Idle);
        let cuts = live && self.cuts(s).is_some();
        // 베고 난 손은 앞에서 다시 줄을 쥔다.
        let old = old.or(self.cuts.map(|h| (h, s.hero.face)));
        let hung = if hangs(s, self) {
            Hold::Hang
        } else {
            Hold::Reach
        };
        self.cuts = cuts.then_some(hung);
        let free = !s.hero.ground && self.cuts(s).is_none();
        let back = live && !cuts && trails(s, self);
        let now = (live && !cuts && !back).then(|| hold(s, self));
        // 줄이 등 뒤로 넘어가도 머리 위의 팔은 앞으로 내려온 뒤에 놓는다.
        let goal = now.or(back.then_some(Hold::Tow));
        self.arm = match (old, goal) {
            _ if self.near > 0 => None,
            (Some((Hold::Hang, _)), Some(Hold::Reach | Hold::Tow)) => Some(0),
            (Some((Hold::Reach | Hold::Tow, _)), Some(Hold::Hang)) => Some(1),
            (Some(_), Some(Hold::Reach | Hold::Tow)) => self.arm.filter(|a| *a == 0).map(|_| 1),
            (Some(_), Some(Hold::Hang)) => self.arm.filter(|a| *a == 1).map(|_| 0),
            _ => None,
        };
        self.freed = match old {
            _ if live || !free || s.hero.hurt > 40 => None,
            Some((Hold::Hang, _)) => Some(0),
            _ => self.freed.filter(|a| *a == 0).map(|_| 1),
        };
        self.flip = match (old, now) {
            (Some((_, face)), Some(Hold::Reach)) if free && face != s.hero.face => 3,
            (_, Some(Hold::Reach)) => self.flip.saturating_sub(1),
            _ => 0,
        };
        // 등 뒤로 끌던 줄도 쥐고 있던 줄이다. 다음에 매달릴 때 팔이 이어진다.
        self.last = now.or(back.then_some(Hold::Tow)).map(|h| (h, s.hero.face));
        let goal = if trails(s, self) { 1. } else { 0. };
        self.drag += f32::clamp(goal - self.drag, -0.34, 0.34);
        let low = cuts && s.hero.ground && hung != Hold::Hang || strikes(s);
        let goal = if low { 1. } else { 0. };
        if self.belt == 0. {
            // 머리 위의 줄도 손이 있던 자리에서부터 허리로 내려온다.
            self.from = if self.grip == Vec2::ZERO {
                REACH.lerp(SPOOL, self.drag)
            } else {
                self.grip
            };
        }
        self.belt += f32::clamp(goal - self.belt, -0.34, 0.34);
    }
    /// 이번 틱에 줄이 나온 자리를 적어 둔다.
    pub(super) fn grasped(&mut self, s: &Stage, sway: f32) {
        self.grip = if matches!(s.rope, Rope::Idle) {
            Vec2::ZERO
        } else {
            hand(s, self, sway) * vec2(s.hero.face, 1.)
        };
    }
    /// 천장까지 남은 틈에 맞춰 몸을 낮춘다. 세 틱 앞을 미리 보고 서너 틱에 걸쳐 내린다.
    pub(super) fn duck(&mut self, s: &Stage, sway: f32) {
        let short = if hangs(s, self) {
            let fist = CORE + Vec2::from_angle(sway).rotate(FIST * vec2(s.hero.face, 1.));
            let need = |t: f32| {
                let ahead = vec2(s.hero.v.x * t, (s.hero.v.y * t).min(0.));
                let gap = headroom(s, fist.x + ahead.x);
                -fist.y + GLOVE - BODY.y - (gap + ahead.y).max(0.)
            };
            need(0.).max(need(3.)).clamp(0., 24.)
        } else {
            0.
        };
        // 바닥이 가까우면 발이 묻히지 않을 만큼만 낮추고, 그래도 모자라면 팔을 굽힌다.
        let room = clearance(s);
        self.bent = s.hero.swing.is_none() && short - room > if self.bent { 2. } else { 7. };
        let spare = if self.bent {
            FIST.y + CORE.y - LOWER[0].1.y
        } else {
            0.
        };
        let goal = (short + spare).clamp(0., room.min(24.));
        let rate = if goal > self.stoop { 0.45 } else { 0.25 };
        self.stoop += ((goal - self.stoop) * rate).min(7.);
        self.stoop = self.stoop.min(room);
        if self.stoop < 0.3 {
            self.stoop = 0.;
        }
        let reaches = !s.hero.ground
            && s.hero.swing.is_none()
            && !matches!(s.rope, Rope::Idle)
            && hold(s, self) == Hold::Reach;
        let goal = if let Some(far) = braces(s, self) {
            // 뻗은 손과 디딘 발이 벽 면에 놓이게 몸을 조금 물린다.
            (far - 28.).clamp(-13., 8.)
        } else if reaches {
            // 다가가는 벽은 두 틱 앞서 본다.
            let near = gap(s, s.hero.face, &[44., 54.]) - (s.hero.v.x * s.hero.face * 2.).max(0.);
            (near.max(15.) - REACH.x - GLOVE).clamp(-13., 0.)
        } else {
            0.
        };
        self.shy += (goal * s.hero.face - self.shy) * 0.45;
    }
    /// 천장과 벽을 피해 옮겨 그린 몸은 줄을 놓은 뒤에도 몇 틱에 걸쳐 제자리로 온다.
    pub(super) fn settle(&self) -> Vec2 {
        vec2(self.shy, self.stoop)
    }
    /// 표에 없는 팔의 칸.
    fn elbow(&self) -> Option<usize> {
        self.arm.or(self.bent.then_some(0)).filter(|_| !self.wound)
    }
    fn planted(&self, s: &Stage) -> bool {
        self.set && !matches!(s.rope, Rope::Idle)
    }
}

/// 마지막 한 대를 맞고 날아가 눕는 몸. 규칙은 그 자리에 멈춘 채 다시 나올 때를
/// 기다린다. 여기서는 맞은 힘만큼 날려 보낸 그림자를 따로 움직인다.
pub(super) struct Fall {
    pub was: Vec2,
    pub at: Vec2,
    pub face: f32,
    v: Vec2,
    air: u8,
    floor: u8,
}
/// 누운 그림은 등이 발바닥보다 조금 낮게 그려져 있다.
const BED: f32 = 2.5;
/// 누운 몸의 가운데에서 머리나 발끝까지.
const LONG: i32 = 44;
fn over(b: crate::collision::Aabb, x: f32) -> bool {
    x < b.right() && x + BODY.x > b.x
}
impl Fall {
    fn new(s: &Stage) -> Self {
        let h = &s.hero;
        // 등 뒤에서 맞아도 얼굴이 맞은 쪽을 보게 뒤집어, 늘 뒤로 넘어간다.
        let face = if h.v.x == 0. { h.face } else { -h.v.x.signum() };
        Self {
            was: h.at,
            at: h.at,
            face,
            v: h.v * vec2(0.5, 1.),
            air: 0,
            floor: 0,
        }
    }
    /// 등이 바닥에 놓인 만큼. 엉덩이부터 닿는 동안은 0이다.
    pub(super) fn rests(&self) -> f32 {
        (f32::from(self.floor.saturating_sub(4)) / 8.).min(1.)
    }
    /// 규칙의 한 틱. 막 바닥에 닿았으면 참.
    pub(super) fn step(now: &mut Option<Self>, s: &Stage) -> bool {
        if s.hero.down == 0 {
            *now = None;
            return false;
        }
        let f = now.get_or_insert_with(|| Self::new(s));
        f.was = f.at;
        if s.freeze > 0 {
            return false;
        }
        // 꼭대기를 지나면 무겁게 떨어져, 높은 데서 맞아도 옅어지기 전에 눕는다.
        let heavy = if f.v.y < 0. { T.gravity_down } else { 1.1 };
        f.v.y = (f.v.y + heavy).min(24.);
        // 도시의 널빤지는 딛는 땅이다. 방의 가로줄은 머리 위를 지날 뿐이다.
        let planks = s.ruin.is_some();
        let (hx, hy, mut ground) = s.map.slide(&mut f.at, BODY, f.v, planks);
        if let Some(b) = s.ledge {
            let (was, now) = (f.was.y + BODY.y, f.at.y + BODY.y);
            if f.v.y >= 0. && was <= b.y && now >= b.y && over(b, f.at.x) {
                f.at.y = b.y - BODY.y;
                f.v.y = 0.;
                ground = true;
            }
        }
        if hx {
            f.v.x *= -0.3;
        }
        if hy {
            f.v.y = 0.;
        }
        if ground {
            f.floor = f.floor.saturating_add(1);
            f.v.x *= 0.84;
            f.settle(s);
        } else {
            // 다시 허공에 뜨면 눕지 않고 떨어지는 자세로 돌아간다.
            f.floor = 0;
            f.air = f.air.saturating_add(1);
        }
        f.floor == 1
    }
    /// 누운 몸은 부딪히는 네모보다 훨씬 길다. 미끄러져 설 자리 가까이에서 온몸이
    /// 바닥에 놓이고 벽에 겹치지 않는 자리를 찾아 그리로 끌려간다.
    fn settle(&mut self, s: &Stage) {
        let high = s.ledge.filter(|b| self.at.y + BODY.y == b.y);
        let stands = |x: f32| {
            if let Some(b) = high {
                return over(b, x);
            }
            let at = vec2(x, self.at.y);
            s.map.free(at, BODY) && !s.map.free(at + vec2(0., 2.), BODY)
                || Map::cover(vec2(x, at.y + BODY.y + 1.), vec2(BODY.x, 1.))
                    .any(|c| s.map.get(c) == Tile::Plank)
        };
        let fits = |x: f32| -> i32 {
            let foot = vec2(x + BODY.x * 0.5, self.at.y + BODY.y);
            let tile = |dx: i32, dy: f32| s.map.get(Cell::at(foot + vec2(dx as f32, dy)));
            (-LONG..=LONG)
                .step_by(4)
                .map(|dx| {
                    let under = tile(dx, 4.);
                    let floor = match high {
                        Some(b) => (b.x..b.right()).contains(&(foot.x + dx as f32)),
                        None => under.solid() || under == Tile::Plank,
                    };
                    let wall = [-10., -22.].iter().any(|dy| tile(dx, *dy).blocks());
                    i32::from(floor) - 3 * i32::from(wall)
                })
                .sum()
        };
        // 이대로 미끄러지면 멈출 자리.
        let rest = self.at.x + self.v.x * 0.84 / (1. - 0.84);
        let mut best = (fits(self.at.x), self.at.x);
        for side in [-1., 1.] {
            let spots = (1..30).map(|i| self.at.x + side * 4. * i as f32);
            for x in spots.take_while(|x| stands(*x)) {
                let fit = fits(x);
                let nearer = (x - rest).abs() < (best.1 - rest).abs();
                if fit > best.0 || fit == best.0 && nearer {
                    best = (fit, x);
                }
            }
        }
        let off = best.1 - rest;
        let push = (off * 0.2).clamp(-4., 4.);
        let next = vec2(self.v.x + push, 0.);
        if stands(self.at.x + next.x) {
            s.map.slide(&mut self.at, BODY, vec2(push, 0.), true);
        } else {
            self.v.x = 0.;
        }
    }
    pub(super) fn bed(&self) -> f32 {
        if self.floor > 0 {
            BED
        } else {
            0.
        }
    }
    pub(super) fn cell(&self) -> usize {
        match self.floor {
            0 => 159 + usize::from(self.air / 4).min(5),
            // 엉덩이가 먼저 닿고 등이 뒤따라 눕는다.
            n @ 1..=2 => 226 + usize::from(n),
            3..=5 => 165,
            6..=8 => 166,
            9..=10 => 167,
            n => 168 + usize::from((n - 11) / 6).min(3),
        }
    }
}

/// 맞고 날아가는 몸.
#[derive(Clone, Copy, Default)]
pub(super) struct Blow {
    /// 맞는 순간 무기가 등 뒤나 아래에 있었는가. 날아가는 동안 그쪽에 그대로 든다.
    pub behind: bool,
    /// 등 뒤에서 맞아 보는 쪽으로 떠밀리는가.
    pub shoved: bool,
}
impl Blow {
    /// 앞에서 맞으면 허리가 꺾이고 고개와 팔이 늦게 따라온다. 쓰러질 때 날아가는 앞의 세
    /// 장을 쓰고, 뛰어오른 자세와 섞지 않는다. 등을 맞으면 허리가 먼저 떠밀려 젖혀진다.
    ///
    /// 맞은 첫 틱에 허리가 꺾인 장이 나온다. 화면이 멈춘 동안 보이는 것이 그 장이다.
    pub(super) fn cell(self, tossed: u8, righting: u8, index: usize) -> Option<usize> {
        if !matches!(index, 64..=95 | 208..=223) {
            return None;
        }
        let fold = match (tossed, righting) {
            (0, 0) => return None,
            _ if self.shoved => return Some(if self.behind { 284 } else { 285 }),
            (0, ..=2) => 0,
            (0, _) | (1..=7, _) => 1,
            _ => 2,
        };
        // 뒤에 두었던 무기는 몸만 젖혀지는 짝으로 그린다. 한 장에 앞으로 튀지 않는다.
        Some(if self.behind { 281 } else { 159 } + fold)
    }
    /// 아직 땅에 있는 틱에 발이 바닥에 닿게 내려 그리는 만큼.
    pub(super) fn sink(self) -> f32 {
        if self.shoved {
            3.5
        } else {
            11.
        }
    }
}

/// 줄을 놓은 힘으로 날아가는 몸. 빠를수록 가는 쪽으로 길게 눕고, 꼭대기 가까이에서 접는다.
#[derive(Clone, Copy, Debug)]
pub(super) struct Soar {
    age: u8,
    fold: u8,
    long: bool,
    /// 그림에 그려진 각에서 더 기울이는 각. 앞이 양수다.
    pub tilt: f32,
}
impl Soar {
    pub(super) fn new(v: Vec2, face: f32) -> Self {
        let mut f = Self {
            age: 0,
            fold: 0,
            long: v.length() > T.rush * 1.3,
            tilt: 0.,
        };
        f.lean(v, face);
        f
    }
    fn lean(&mut self, v: Vec2, face: f32) {
        // 뻗은 그림의 몸은 앞으로 0.6만큼 위를 향한다.
        let along = v.y.atan2((v.x * face).max(1.));
        let aim = if self.fold > 0 {
            0.
        } else {
            (along + 0.6).clamp(-0.45, 0.4)
        };
        self.tilt += (aim - self.tilt) * 0.22;
    }
    pub(super) fn step(mut self, v: Vec2, face: f32, still: bool) -> Option<Self> {
        if !still {
            self.age += 1;
            if self.fold > 0 || self.age > 5 && v.y > -2.5 || self.age > 26 || v.x * face < 0. {
                self.fold += 1;
            }
            self.lean(v, face);
        }
        (self.fold < 9).then_some(self)
    }
    pub(super) fn cell(&self) -> usize {
        201 + match (self.fold, self.age) {
            (0, 0..=2) => 0,
            (0, _) => usize::from(self.long),
            (1..=4, _) => 2,
            _ => 3,
        }
    }
}

/// 내려앉지 않고 달리다가 앞의 검을 든 채 멈추는 첫 틱.
pub(super) const GENTLE: u8 = 30;
/// 앞의 검을 든 채 웅크리는 틱으로 옮겨 가는가. 내려앉은 몸이 아니면 깊이 웅크리는 세 틱은
/// 지나가고, 쳐내는 동안 앞으로 온(`levels`) 검은 뒤에 끄는 칸으로 돌아가지 않는다.
pub(super) fn halts_ahead(age: u8, levels: bool) -> Option<u8> {
    match age {
        GENTLE => Some(34),
        1..=11 if levels => Some(34),
        _ => None,
    }
}
/// 달리다 멈추는 네 장. 앞의 둘은 미끄러지는 동안, 뒤의 둘은 일어서는 동안이다.
pub(super) fn halt(age: u8) -> Option<usize> {
    match age {
        1..=3 => Some(183),
        4..=8 => Some(184),
        9..=11 => Some(185),
        12..=15 => Some(186),
        // 던진 손이 칼자루를 쥔 뒤, 어깨 위로 뽑아 앞으로 내린다.
        16..=18 => Some(62),
        19..=20 => Some(63),
        21..=22 => Some(64),
        23..=25 => Some(68),
        26..=28 => Some(69),
        // 달리다 앞의 검을 든 채 멈추거나 돌아서면 선 키에서 조금만 숙인다.
        GENTLE => Some(186),
        // 검을 앞에 둔 채 내려앉아 멈출 때는 그대로 웅크렸다 일어선다.
        31..=33 => Some(30),
        34..=37 => Some(31),
        38..=40 => Some(186),
        _ => None,
    }
}

/// 몸은 새 쪽을 보는데 발은 아직 앞서 가던 쪽으로 미끄러질 때. 느려질수록 일어선다.
pub(super) fn skid(s: &Stage) -> Option<usize> {
    let h = &s.hero;
    let back = -h.v.x * h.face;
    let idle = h.swing.is_none() || spent(s);
    let free = idle && h.holding.is_none() && matches!(s.rope, Rope::Idle);
    (h.ground && free && back > 0.8).then_some(match back {
        b if b > 3.6 => 172,
        b if b > 1.9 => 173,
        _ => 174,
    })
}
/// 피하는 몸. 땅에서는 낮게 미끄러지고, 공중에서는 앞으로 길게 눕는다.
/// `age`는 피하기 시작하고 지난 틱, `left`는 남은 틱이다. 끝난 뒤 두 틱은 몸을 일으킨다.
pub(super) fn dodge(ground: bool, age: u8, left: u8) -> Option<usize> {
    let cell = match (ground, age, left) {
        (_, 0, _) => return None,
        (true, 1, _) => 71,
        (true, 2, _) => 72,
        (true, _, 5..) => 73,
        (true, _, 3..) => 74,
        (true, _, 2) => 75,
        (true, _, 1) => 76,
        (true, ..) => 77,
        (false, 1, _) => 201,
        (false, _, 3..) => 202,
        (false, _, 1..) => 203,
        (false, ..) => 204,
    };
    Some(cell)
}
/// 물러나기 시작하는 한두 틱의 칸. `turn`은 앞 틱의 무기 각도다. 앞에 낮게 든 검은 한 틱,
/// 등 뒤의 검은 아래를 지나 두 틱에 앞으로 오고, 머리 뒤로 넘긴 검은 위로 넘어온다.
pub(super) fn draws_back(turn: f32) -> [usize; 2] {
    match turn {
        t if (-1.6..-0.5).contains(&t) => [62, 63],
        t if (-2.9..-0.5).contains(&t) => [259, 63],
        t if t.abs() < 1.2 => [258, 63],
        _ => [256, 257],
    }
}
/// 앞으로 피하기 시작하는 두 틱의 칸. 앞에 든 검은 허리를 지나 뒤로 가고, 앞으로 뻗었거나
/// 치켜든 검은 한 틱 먼저 앞으로 내린다.
pub(super) fn draws_in(turn: f32) -> [usize; 2] {
    match turn {
        t if (-1.2..0.25).contains(&t) => [248, 260],
        t if (0.25..1.5).contains(&t) => [260, 291],
        _ => [71, 72],
    }
}
/// 물러난 몸이 일어서는 여섯 틱. 겨눈 검을 그대로 앞에 내린다.
pub(super) const RISES: [usize; 6] = [67, 67, 68, 68, 69, 69];
/// 물러나는 몸. 칼끝은 적에게 두고 윗몸을 젖힌 채 앞발을 들어 미끄러지고, 멈추며 자세를 낮춘다.
pub(super) fn retreat(ground: bool, age: u8, left: u8) -> Option<usize> {
    let cell = match (ground, age, left) {
        (_, 0, _) => return None,
        (true, 1, _) => 62,
        (true, _, 5..) => 63,
        (true, _, 3..) => 64,
        (true, _, 2) => 65,
        (true, _, 1) => 66,
        (true, ..) => 67,
        (false, 1, _) => 190,
        (false, _, 3..) => 28,
        (false, _, 1..) => 191,
        (false, ..) => 29,
    };
    Some(cell)
}
/// 공중에서 던지는 여덟 장. 땅의 던지기와 같은 틱에 넘어간다.
pub(super) fn hurl(s: &Stage, index: usize) -> Option<usize> {
    (!s.hero.ground && (200..208).contains(&index)).then(|| index - 200 + 175)
}

/// 땅에 선 채 줄을 던지거나 당길 때. 버티는 한 장과, 줄을 쥐고 달리는 16장.
/// 잡은 적은 앞에서 머리 위로 올라간다. 땅에서는 일어서는 칸과 같은 틱에 넘어간다.
pub(super) fn lift(grabbing: u8) -> usize {
    let index = 160 + 11_usize.saturating_sub(grabbing.into()) * 15 / 11;
    cel_map::CELLS[index].saturating_sub(38).min(7)
}

/// 고리를 던진 채 선 몸. 검은 달리던 그대로 뒤에 있다.
pub(super) const TRAILED: usize = 287;
pub(super) fn tow_cell(stride: Option<usize>) -> usize {
    stride.map_or(100, |i| 101 + i / 2)
}

fn arc_cell(ground: bool, y: f32, age: u8) -> usize {
    let cut = match ground {
        false => 2,
        true => usize::from(y > 0.),
    };
    cel_map::TICKS[cut][usize::from(age).min(16)]
}

/// 띄운 적을 공중에서 벨 때 한 타가 쓰는 칸. 틱마다 한 칸이다.
const FLURRY: usize = 51;
const BEATS: usize = 17;
/// 앞을 베는 세 타를 뺀 나머지 베기의 칸.
fn cut_cell(h: &crate::hook::Hero, age: u8) -> usize {
    match h.flurry {
        n @ 1.. if h.aloft() => {
            // 땅의 셋째 타는 세 틱 늦게 닿는다. 닿는 틱을 맞춘다.
            let beat = usize::from((age + T.windup).saturating_sub(h.windup()));
            FLURRY + BEATS * (usize::from(n) - 1) + beat.min(BEATS - 1)
        }
        _ => arc_cell(!h.aloft(), h.swing_dir.y, age),
    }
}
/// 줄을 탄 공격의 칸. 땅의 둘째와 셋째 타에서 빌려 쓴다. 끌려오는 적을 기다리는 동안은 검을 뒤로 뺀 칸이다.
pub(super) fn trick_cell(s: &Stage) -> Option<usize> {
    if spent(s) {
        return None;
    }
    let Some(f) = feat(s) else {
        return match s.rope {
            Rope::Yank { age, .. } if s.meet => Some(usize::from(age > 3)),
            _ => None,
        };
    };
    let cells: &[usize] = match f.trick {
        Trick::Swat => &[3, 4, 5, 5, 6, 6, 7, 7, 7, 8, 8, 9, 10, 11],
        Trick::Pierce => &[23, 23, 23, 24, 24, 24, 25, 25, 26, 27, 28, 29, 30, 31],
        Trick::Bounce => &[4, 5, 6, 6, 7, 7, 8, 8, 9, 10, 11],
    };
    Some(cells[usize::from(f.age).min(cells.len() - 1)])
}
/// 후려치거나 튕겨 나는 몸짓이 남아 있는가. 두 손이 바쁜 동안 새로 던진 줄은 허리에 걸린다.
fn strikes(s: &Stage) -> bool {
    feat(s).is_some() && !spent(s)
}
/// 지금 그릴 줄을 탄 공격. 새로 베기 시작한 틱에는 앞 공격의 기록이 한 틱 더 남아 있는데, 그
/// 기록은 새 베기의 것이 아니다.
pub(super) fn feat(s: &Stage) -> Option<Feat> {
    s.hero.feat.filter(|_| s.hero.swing != Some(0))
}
/// 줄을 탄 공격이 끝나 몸이 풀렸는가. 규칙은 몸짓이 다 보이기 전에 다시 움직이게 하므로, 풀린
/// 몸은 후려친 자세 그대로 달리거나 피하지 않고 곧바로 제 몸짓으로 돌아간다. 꿰뚫은 몸은
/// 나오는 틱부터 적을 돌아본다. 땅에서는 앞서 가던 쪽으로 미끄러지며 일어서고, 공중에서는
/// 도는 두 칸을 지난다.
pub(super) fn spent(s: &Stage) -> bool {
    let h = &s.hero;
    feat(s).is_some_and(|f| match f.trick {
        Trick::Pierce => !h.through,
        Trick::Swat | Trick::Bounce => h.swing.is_none(),
    })
}
/// 꿰뚫는 몸은 가는 쪽으로 눕는다. 나머지는 바로 선다.
pub(super) fn trick_turn(s: &Stage) -> f32 {
    match feat(s) {
        Some(f) if f.trick == Trick::Pierce && f.age < 9 => {
            let up = f.dir.y.atan2(f.dir.x.abs()).clamp(-1.2, 1.2);
            let up = if s.hero.ground { up.min(0.) } else { up };
            up * s.hero.face * (1. - f32::from(f.age.saturating_sub(5)) / 4.)
        }
        _ => 0.,
    }
}
/// 날리는 베기의 검끝이 몸 가운데를 도는 각도.
pub(super) fn wheel(age: u8) -> f32 {
    (cel_map::HURL[usize::from(age).min(BEATS - 1)] as f32).to_radians()
}

/// 위, 아래, 공중, 매달린 베기에서 검끝이 몸 가운데를 도는 각도. 오른쪽을 볼 때
/// 앞이 0이고 화면에서 시계 방향으로 는다. 그림을 구울 때 잰 값이다.
pub(super) fn edge(ground: bool, y: f32, hanging: bool, age: u8) -> f32 {
    let cut = match (ground, hanging) {
        (true, _) => usize::from(y > 0.),
        (false, false) => 2,
        (false, true) => 3,
    };
    // 휘두른 뒤 검을 거두는 동안 빛은 끝까지 간 자리에 머문다.
    let cell = cel_map::ARCS[usize::from(age).min(16)].min(8);
    (cel_map::TIPS[cut][cell] as f32).to_radians()
}

/// 땅에서 위아래로 벨 때 빛이 시작하는 곳과 그 틱의 머리. 라디안.
/// 맞는 네모의 앞쪽 끝에서 나와 뒤쪽 끝에서 멈춘다.
pub(super) fn sweep(y: f32, age: u8) -> (f32, f32) {
    // 첫 판정 틱부터 네모 한가운데를 넘고, 세 틱이면 뒤쪽 끝에 닿는다.
    let past = age.saturating_sub(T.windup).min(3) as f32 / 3.;
    let ease = 1. - (1. - past) * (1. - past);
    let tip = edge(true, y, false, age.min(T.windup + 5));
    if y > 0. {
        (0.5, tip + 0.85 + 0.45 * ease)
    } else {
        (-0.5, tip - 0.45 - 0.25 * ease)
    }
}

pub(super) struct Cel {
    moves: Texture2D,
    arc: Texture2D,
    palm: Texture2D,
    followups: Texture2D,
    /// 칼을 쥐기 전의 몸. `EMPTY`에 적힌 칸만 있다.
    gait: Texture2D,
    empty: Texture2D,
}

// 기존 빈손 시트의 마지막 줄, 기준 자세와 호흡 여섯 칸을 나란히 둔다.
const BARE_IDLE: usize = cel_map::EMPTY.len();
const BREATH_CELLS: usize = 6;
pub(super) fn breath_cell(tick: u32) -> usize {
    BARE_IDLE + 1 + ((tick % super::BREATH) as usize * BREATH_CELLS / super::BREATH as usize)
}
// 호흡으로 대체된 예전 대기 117..128번의 빈손 칸만 재활용한다.
const JUMP_FIRST: usize = 49;
const JUMP_CELLS: usize = 12;
const AIR: [usize; 29] = [
    0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 4, 4, 4, 5, 5, 6, 6, 7, 8, 8, 9, 9, 9, 10, 10, 10, 11, 11, 11,
];
fn jump_slot(index: usize) -> Option<usize> {
    AIR.get(index.checked_sub(67)?)
        .map(|cell| JUMP_FIRST + cell)
}
// 빈손 공중 반전의 197→198→197은 방향만 결정한다. 매달린 회전(199/200)은 제외.
fn bare_air(index: usize, turn: Option<usize>) -> Option<usize> {
    match turn {
        None | Some(197 | 198) => jump_slot(index),
        _ => None,
    }
}
#[derive(Clone, Copy, Default)]
pub(super) struct Flight {
    pub age: u8,
    pub remaining: u8,
}

impl Flight {
    pub(super) fn slot(self, index: usize, turn: Option<usize>, vy: f32) -> Option<usize> {
        let slot = bare_air(index, turn)?;
        if index >= 90 {
            return Some(slot);
        }
        // 짧은 탭의 감속으로 이륙 자세를 건너뛰지 않는다. 수평 입력과 무관하다.
        // J01 이륙 → J02 상승 → J03 정점. 걸어 떨어지면 J04부터 시작한다.
        let cell = if vy < 0. && self.age > 0 {
            if vy > -2. {
                4
            } else {
                (self.age.saturating_sub(1) / 4).min(3)
            }
        } else {
            // J05는 발이 실제 바닥에 가까워질 때만. 종단 속도는 착지 신호가 아니다.
            match self.remaining {
                0..=2 => 9,
                3..=5 => 8,
                6..=7 => 7,
                _ if vy < 4. => 5,
                _ => 6,
            }
        };
        Some(JUMP_FIRST + usize::from(cell))
    }
}
// empty-runtime.png는 정지 자세 중 12칸을 공중·착지에, 마지막 줄을 호흡에 쓴다.
// 반전 중에도 실제로 그린 칸의 투구와 목 기준을 쓴다.
const FLIGHT_CELLS: [usize; JUMP_CELLS] = [187, 25, 188, 26, 189, 27, 190, 28, 191, 29, 30, 31];
const BREATH_BROW: [[i16; 6]; BREATH_CELLS] = [
    [5, -159, 29, -160, 5, -177],
    [5, -160, 30, -160, 6, -177],
    [5, -160, 30, -160, 6, -177],
    [5, -159, 29, -160, 5, -177],
    [4, -159, 28, -160, 4, -176],
    [4, -159, 28, -160, 4, -176],
];
const BREATH_NECK: [[f32; 3]; BREATH_CELLS] = [
    [-4.7, -61.9, 0.03],
    [-4.6, -62.0, 0.05],
    [-4.5, -62.1, 0.05],
    [-4.7, -61.9, 0.03],
    [-4.9, -61.7, 0.02],
    [-4.9, -61.7, 0.02],
];

fn breath_index(slot: usize) -> Option<usize> {
    slot.checked_sub(BARE_IDLE + 1)
        .filter(|&i| i < BREATH_CELLS)
}

impl Cel {
    pub(super) fn load() -> Self {
        let load = |png: &[u8]| Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
        Self {
            moves: load(include_bytes!("../../../assets/hook/cels.png")),
            arc: load(include_bytes!("../../../assets/hook/arc.png")),
            palm: load(include_bytes!("../../../assets/hook/palm.png")),
            followups: load(include_bytes!("../../../assets/hook/followups.png")),
            gait: load(include_bytes!("../../../assets/hook/gait.png")),
            empty: load(include_bytes!("../../../assets/hook/empty-runtime.png")),
        }
    }
}

pub(super) struct Pose {
    pub walk: bool,
    pub index: usize,
    pub legs: u8,
    /// 공중에서 돌아서는 동안의 칸.
    pub turn: Option<usize>,
    /// 무기가 앞뒤로 넘어가는 동안 지나는 칸.
    pub pass: Option<usize>,
    pub hold: Hold,
    /// 벽을 짚거나 팔을 옮기는 중이면 그 칸.
    pub held: Option<usize>,
    pub stride: Option<usize>,
    pub face: f32,
    /// 표에 없는 자세(쓰러지기, 공중 던지기, 미끄러지며 돌기)의 칸.
    pub own: Option<usize>,
    pub foot: Vec2,
    pub pivot: Vec2,
    pub size: Vec2,
    /// 규칙이 그만둔 뒤에도 마저 도는 베기의 틱.
    pub coast: Option<u8>,
    /// 앞 타의 거두는 칸으로 되감는 중이면 그 칸.
    pub rewind: Option<usize>,
    /// 잡은 적이 머리 위로 올라간 만큼. 0에서 7까지.
    pub lift: usize,
    /// 줄에 끌려온 적이 손에 닿기까지 남은 거리.
    pub clasp: Vec2,
    /// 든 적의 각도, 좌우, 크기.
    pub grip: (f32, bool, Vec2),
    /// 몸짓을 잇느라 눌리고 늘어난 만큼.
    pub stretch: Vec2,
    pub swing: f32,
    pub tint: Color,
}

#[derive(Clone, Copy, PartialEq)]
enum Sheet {
    Moves,
    Arc,
    Palm,
    Followups,
}

/// 이 자세로 그릴 칸과 놓는 법.
#[derive(Clone, Copy)]
struct Frame {
    gait: Option<usize>,
    sheet: Sheet,
    cell: usize,
    size: Vec2,
    cols: usize,
    base: f32,
    scale: Vec2,
    swing: f32,
}

/// 무기가 닿을 수 있는 바닥. 뜨는 틱과 내리는 틱에도 무기가 한 번에 늘어나거나 줄지 않게 떠서도 본다.
/// 쓰러진 몸은 규칙의 몸과 떨어진 곳에 눕는다.
fn floor(s: &Stage, p: &Pose) -> Option<f32> {
    if s.hero.down > 0 {
        let lies = matches!(p.own, Some(165..=171 | 227..=228));
        return lies.then_some(p.foot.y + BED);
    }
    let foot = s.hero.at.y + BODY.y;
    if s.hero.ground {
        return Some(foot);
    }
    let gap = clearance(s);
    let ledge = s.ledge.map(|b| b.y).filter(|y| *y == foot + gap);
    (gap < 60.).then(|| ledge.unwrap_or(((foot + gap + 1.) / TILE).floor() * TILE))
}
/// `n`토막 가운데 가려지지 않은 토막을 이어 붙인 구간들.
fn open(veil: u16, n: u16) -> Vec<(f32, f32)> {
    let at = |k: u16| f32::from(k) / f32::from(n);
    let seen: Vec<_> = (0..n).filter(|k| veil >> k & 1 == 0).collect();
    seen.chunk_by(|a, b| a + 1 == *b)
        .map(|run| (at(run[0]), at(run[0] + run.len() as u16)))
        .collect()
}
/// 망치 머리의 반 너비와 반 두께.
const HEAD: Vec2 = vec2(13., 8.5);
/// A replay carries only the painted body, never a live rope or captured enemy.
#[derive(Clone, Copy)]
pub(crate) struct Imprint {
    frame: Frame,
    weapon: Weapon,
    foot: Vec2,
    pivot: Vec2,
    face: f32,
    /// 디디고 섰거나 발밑 가까이 있는 바닥의 높이. 높이 떠 있으면 없다.
    floor: Option<f32>,
    /// 그 틱에 검이 남긴 빛.
    light: Option<super::Trail>,
    /// 그 틱의 목도리. 되짚어 갈 자취에만 남긴다.
    pub(super) scarf: Option<super::cloth::Tails>,
}
impl Imprint {
    pub(super) fn light(&self) -> (Vec2, Option<super::Trail>) {
        (self.foot, self.light)
    }

    pub(super) fn new(s: &Stage, p: &Pose) -> Self {
        Self {
            frame: Frame::of(s, p),
            weapon: s.weapon,
            foot: p.foot,
            pivot: p.pivot,
            face: p.face,
            floor: floor(s, p),
            light: super::Trail::of(s),
            scarf: None,
        }
    }
    pub(super) fn stood(&self) -> (Vec2, f32) {
        (self.foot, self.face)
    }

    pub(crate) fn moved(self, d: Vec2) -> Self {
        Self {
            foot: self.foot + d,
            pivot: self.pivot + d,
            floor: self.floor.map(|y| y + d.y),
            ..self
        }
    }
    // Project the rig's right hand and blade through the same mirror, squash
    // and rope pivot as the baked CEL, including during an echo or rewind.
    pub(super) fn anchors(self) -> (Vec2, Vec2) {
        let f = self.frame;
        let [x, y, u, v] = match f.sheet {
            Sheet::Moves => f
                .gait
                .map_or_else(|| cel_map::GRIP[f.cell], |i| cel_map::GAIT_GRIP[i]),
            Sheet::Arc => cel_map::CUTGRIP[f.cell],
            Sheet::Palm => cel_map::COMBOGRIP[f.cell],
            Sheet::Followups => cel_map::COMBOGRIP[17 + f.cell],
        };
        (self.project(x, y), self.project(u, v))
    }

    fn project(self, x: i16, y: i16) -> Vec2 {
        let f = self.frame;
        let ppm = if f.sheet == Sheet::Moves { 42. } else { 56. };
        let offset = vec2(self.face * x as f32, y as f32) * f.scale * (ppm / 100.);
        self.pivot + Vec2::from_angle(f.swing).rotate(self.foot + offset - self.pivot)
    }

    // 회전 중에는 챙이 짧아진다. 실루엣 밖으로 정면 장식이 튀어나오지 않게 한다.
    fn brow(self) -> [Vec2; 3] {
        let f = self.frame;
        let [x, y, a, b, u, v] = match f.sheet {
            Sheet::Moves => f
                .gait
                .map_or_else(|| cel_map::BROW[f.cell], |i| cel_map::GAIT_BROW[i]),
            Sheet::Arc => cel_map::CUTBROW[f.cell],
            Sheet::Palm => cel_map::COMBOBROW[f.cell],
            Sheet::Followups => cel_map::COMBOBROW[17 + f.cell],
        };
        [self.project(x, y), self.project(a, b), self.project(u, v)]
    }

    /// 팔이나 검이 앞을 지나 가리는 자리. 0~7은 챙의 밑에서 끝, 8~11은 가운데 띠, 12는 귀다.
    fn veil(self) -> u16 {
        let f = self.frame;
        match f.sheet {
            Sheet::Moves => f
                .gait
                .map_or_else(|| cel_map::VEIL[f.cell], |i| cel_map::GAIT_VEIL[i]),
            Sheet::Arc => cel_map::CUTVEIL[f.cell],
            Sheet::Palm => cel_map::COMBOVEIL[f.cell],
            Sheet::Followups => cel_map::COMBOVEIL[17 + f.cell],
        }
    }

    fn helmet(self, tint: Color, breath: Option<usize>) {
        let [center, brim, crown] = breath.map_or_else(
            || self.brow(),
            |i| {
                let [x, y, a, b, u, v] = BREATH_BROW[i];
                [self.project(x, y), self.project(a, b), self.project(u, v)]
            },
        );
        let veil = if breath.is_some() { 0 } else { self.veil() };
        let rim = open(veil, 8);
        let stripe = open(veil >> 8, 4);
        let front = brim - center;
        let up = crown - center;
        let dye = |r, g, b| Color::new(tint.r * r, tint.g * g, tint.b * b, tint.a);
        let ink = dye(0.09, 0.065, 0.095);
        let gold = dye(1., 0.71, 0.26);
        let lit = dye(1., 0.94, 0.68);
        let line = |a: Vec2, b: Vec2, w, c| draw_line(a.x, a.y, b.x, b.y, w, c);
        for (a, b) in stripe {
            line(
                center + up * a,
                center + up * b,
                2.6,
                dye(0.72, 0.13, 0.065),
            );
        }
        if veil & 0b110 << 8 == 0 {
            line(
                center + up * 0.48 - front * 0.16,
                center + up * 0.48 + front * 0.16,
                1.2,
                ink,
            );
        }
        for (lift, wide, c) in [(0., 3.6, ink), (0., 2., gold), (0.12, 1., lit)] {
            for &(a, b) in &rim {
                let at = |k: f32| center + front * k + up * lift;
                line(at(a), at(b), wide, c);
            }
        }
        if veil >> 12 & 1 == 1 {
            return;
        }
        let ear = center - front * 0.31;
        for (radius, c) in [(4.2, ink), (3.2, gold), (2.2, ink), (1., lit)] {
            draw_circle(ear.x, ear.y, radius, c);
        }
    }

    /// 땅을 찌르는 그림 속 검이 바닥 아래로 들어가면, 다른 무기를 들었을 때는 그 아래를 그리지
    /// 않는다. 검은 박히지만 망치 머리와 창끝은 바닥에 얹히므로, 그 밑으로 칼끝이 나온다.
    /// 크게 기운 몸은 다리까지 잘리니 그대로 둔다.
    fn cropped(self) -> Option<f32> {
        let (_, tip) = self.anchors();
        let floor = self.floor.filter(|_| self.weapon != Weapon::Sword)?;
        let line = floor.max(self.foot.y.min(floor + 12.)) + 1.;
        (tip.y > floor && self.frame.swing.abs() < 0.2).then_some(line)
    }
    /// 창자루의 뒤끝과 창날의 밑과 끝. 칼보다 길게 뻗되, 땅을 딛고 있으면 끝이 바닥에서 멎는다.
    /// 모자라는 만큼은 손을 지나 뒤로 미끄러져, 창의 길이는 늘 같다.
    fn spear(self, hand: Vec2, tip: Vec2) -> [Vec2; 3] {
        let axis = tip - hand;
        let mut long = 1.04;
        if let Some(floor) = self.floor.filter(|_| axis.y > 0.) {
            let least = if self.cropped().is_some() { -0.8 } else { 0.12 };
            long = ((floor - tip.y) / axis.y).clamp(least, long);
        }
        let slid = 1.04 - long;
        [
            hand - axis * slid,
            tip + axis * (long - 0.52),
            tip + axis * long,
        ]
    }
    /// 망치의 뒤끝과 머리의 가운데. 머리가 바닥에 닿으면 자루가 손을 지나 뒤로 미끄러진다.
    fn hammer(self, hand: Vec2, tip: Vec2) -> [Vec2; 2] {
        let d = (tip - hand).normalize_or_zero();
        // 검보다 짧게 쥐어, 머리가 맞는 거리의 끝에 온다.
        let (back, end) = (hand, tip - (tip - hand) * 0.26);
        let low = end.y + HEAD.x * d.x.abs() + HEAD.y * d.y.abs();
        let deep = self.floor.map_or(0., |floor| (low - floor).max(0.));
        // 거의 누운 자루는 미끄러져도 올라오지 않으니 통째로 바닥 위에 얹는다.
        let up = if d.y > 0.4 {
            d * (deep / d.y)
        } else {
            vec2(0., deep)
        };
        [back - up, end - up]
    }
    /// 손 뒤로 나온 자루. 몸보다 먼저 그려, 얼굴을 가리지 않고 어깨 뒤로 나온다.
    fn butt(self, tint: Color) {
        let (hand, tip) = self.anchors();
        let spear = self.weapon == Weapon::Spear;
        let back = if spear {
            self.spear(hand, tip)[0]
        } else {
            self.hammer(hand, tip)[0]
        };
        let d = (tip - hand).normalize_or_zero();
        if (hand - back).dot(d) < 2. {
            return;
        }
        let paint = |r, g, b| Color::new(r * tint.r, g * tint.g, b * tint.b, tint.a);
        let line = |a: Vec2, b: Vec2, w, c| draw_line(a.x, a.y, b.x, b.y, w, c);
        line(hand, back - d * 2., 8., paint(0.04, 0.07, 0.14));
        let shaft = if spear {
            paint(0.25, 0.44, 0.59)
        } else {
            paint(1., 0.67, 0.22)
        };
        line(hand, back, 4., shaft);
        line(back, back + d * 4., 4., paint(1., 0.67, 0.22));
    }
    fn equipment(self, tint: Color) {
        let (hand, tip) = self.anchors();
        let axis = tip - hand;
        let d = axis.normalize_or_zero();
        let side = d.perp();
        let paint = |r, g, b| Color::new(r * tint.r, g * tint.g, b * tint.b, tint.a);
        let ink = paint(0.04, 0.07, 0.14);
        let gold = paint(1., 0.67, 0.22);
        let steel = paint(0.25, 0.44, 0.59);
        let edge = paint(0.87, 1., 1.);
        let line = |a: Vec2, b: Vec2, w, c| draw_line(a.x, a.y, b.x, b.y, w, c);
        // Reuse the painted glove and guard. Cover the blade with a ferruled shaft.
        let spear = self.weapon == Weapon::Spear;
        let (raised, end, point) = if spear {
            let [_, end, point] = self.spear(hand, tip);
            (Vec2::ZERO, end, point)
        } else {
            let [back, end] = self.hammer(hand, tip);
            ((back - hand).reject_from(axis), end, tip)
        };
        let start = hand + axis * 0.15 + raised;
        // 머리가 자루를 타고 밀려 올라간 만큼 자루 끝이 머리 앞으로 나와, 그림 속 칼끝을 덮는다.
        // 바닥에서 잘린 그림이면 바닥까지만 나온다.
        let past = match self.cropped() {
            _ if spear || raised.length() > 1. => end,
            Some(line) if d.y > 0.1 => {
                let reach = ((line - 5. - hand.y) / d.y).min(axis.length());
                hand + d * reach.max((end - hand).dot(d))
            }
            Some(_) => end,
            None => point,
        };
        line(start, past, 8., ink);
        line(start, past, 4., if spear { steel } else { gold });
        line(start + side, end + side, 1.4, edge);
        if spear {
            let base = end - d * 5.;
            for sign in [-1., 1.] {
                draw_triangle(base, end + side * 7. * sign, point, ink);
                draw_triangle(
                    base + d * 2.,
                    end + side * 5. * sign,
                    point - d * 2.,
                    if sign > 0. { edge } else { steel },
                );
            }
            line(base - side * 4., base + side * 4., 3., gold);
        } else {
            let bar = |half: f32, w, c| line(end - side * half, end + side * half, w, c);
            bar(13., 17., ink);
            bar(11., 13., steel);
            for sign in [-1., 1.] {
                let cap = end + side * 10. * sign;
                line(cap - d * 7., cap + d * 7., 3., edge);
            }
            bar(3., 14., gold);
            draw_circle(end.x, end.y, 2., ink);
        }
    }
}

impl Frame {
    fn of(s: &Stage, pose: &Pose) -> Self {
        let h = &s.hero;
        if let Some(cell) = trick_cell(s) {
            return Self {
                gait: None,
                sheet: Sheet::Followups,
                cell,
                size: vec2(288., 224.),
                cols: 6,
                base: 41.,
                scale: pose.stretch * 0.76,
                swing: pose.swing,
            };
        }
        let index = pose.index;
        // 무기가 지나는 칸은 베기 첫 틱에도 먼저 보인다.
        let pass = pose.pass.filter(|_| pose.turn.is_none());
        let now = h.swing.filter(|_| !spent(s)).or(pose.coast);
        let cut = now.filter(|_| (128..160).contains(&index) && pass.is_none());
        let level = cut.filter(|_| !h.aloft() && h.swing_dir.y == 0.);
        let roped = (96..128).contains(&index);
        let swing = if roped && pose.hold == Hold::Tow {
            0.
        } else {
            pose.swing
        };
        let back = pose.rewind.filter(|_| level.is_some());
        let combo = back
            .filter(|_| h.tier() == 2)
            .or(level.and_then(|t| palm_frame(h.tier(), t)))
            .map(|cell| (Sheet::Palm, cell, vec2(288., 192.), 41.))
            .or(back
                .or(level.and_then(|t| followup_frame(h.tier(), t)))
                .map(|cell| (Sheet::Followups, cell, vec2(288., 224.), 41.)))
            .or(cut.map(|age| {
                let cell = cut_cell(h, age);
                let base = if h.aloft() { 77. } else { 41. };
                (Sheet::Arc, cell, vec2(288., 224.), base)
            }));
        if let Some((sheet, cell, size, base)) = combo {
            return Self {
                gait: None,
                sheet,
                cell,
                size,
                cols: cel_map::COLS[sheet as usize],
                base,
                scale: pose.stretch * 0.76,
                swing,
            };
        }
        let cell = match pose.hold {
            _ if pose.turn.is_some() => pose.turn.unwrap_or_default(),
            _ if !roped => pass.or(pose.own).unwrap_or_else(|| painted_cell(index, 0)),
            _ if pose.held.is_some() && now.is_none() => pose.held.unwrap_or_default(),
            // 줄을 쥔 손이 같은 자리에 있는 칸만 지난다.
            Hold::Tow
                if pass.is_some_and(|c| {
                    matches!(c, 101..=116) || TAKES.contains(&c) || LETS_DOWN.contains(&c)
                }) =>
            {
                pass.unwrap_or_default()
            }
            Hold::Tow if pose.own == Some(TRAILED) => TRAILED,
            Hold::Tow => tow_cell(pose.stride),
            Hold::Reach => 32 + usize::from(pose.legs),
            Hold::Hang => hang_cell(pose.legs, now, h.ground),
        };
        Self {
            gait: if (8..24).contains(&cell)
                && (32..64).contains(&index)
                && !roped
                && pass.is_none()
                && pose.own.is_none()
                && h.ground
                && h.holding.is_none()
                && h.swing.is_none()
                && matches!(s.rope, Rope::Idle)
            {
                Some(cell - 8 + if pose.walk { 0 } else { 16 })
            } else {
                None
            },
            sheet: Sheet::Moves,
            cell,
            size: Vec2::splat(192.),
            cols: cel_map::COLS[Sheet::Moves as usize],
            base: 41.,
            scale: pose.size * 1.2 * pose.stretch,
            swing,
        }
    }
}

/// 몸짓의 갈래와 그 칸에서 목이 놓인 자리, 윗몸의 기울기.
pub(super) struct Body {
    pub kind: u8,
    pub face: f32,
    pub neck: Vec2,
    pub lean: f32,
    /// 검이 몸 앞에 있는가.
    pub ahead: bool,
}

impl Body {
    pub(super) fn of(s: &Stage, pose: &Pose) -> Self {
        let f = Frame::of(s, pose);
        let (at, ..) = collar(s, pose);
        let (kind, spot) = match f.sheet {
            Sheet::Moves => (
                kind(f.cell),
                f.gait
                    .map_or_else(|| cel_map::NECK[f.cell], |i| cel_map::GAIT_NECK[i]),
            ),
            Sheet::Arc => {
                // 뒤에 덧붙은 열다섯 칸은 세 베기의 거두는 동작이다.
                let cut = match f.cell {
                    c @ FLURRY.. => 3 + (c - FLURRY) / BEATS,
                    c @ 36.. => (c - 36) / 5,
                    c => c / 12,
                };
                (20 + cut as u8, cel_map::CUTNECK[f.cell])
            }
            Sheet::Palm => (30, cel_map::COMBONECK[f.cell]),
            Sheet::Followups => (31, cel_map::COMBONECK[17 + f.cell]),
        };
        Self {
            kind,
            face: pose.face,
            neck: at - pose.foot,
            lean: spot[2] * pose.face + f.swing,
            ahead: match f.sheet {
                Sheet::Moves => front(f.cell),
                // 다 베고 검을 앞으로 거두는 칸들.
                Sheet::Arc => {
                    matches!(f.cell, 11 | 23 | 34 | 35 | 39 | 40 | 44 | 45 | 48..=50)
                        || f.cell >= FLURRY && (f.cell - FLURRY) % BEATS > 13
                }
                Sheet::Palm => f.cell > 13,
                Sheet::Followups => matches!(f.cell, 13..=16 | 23..),
            },
        }
    }
}

/// 베는 칸에서 손과 검끝을 잇는 각도.
#[cfg(test)]
pub(super) fn cut_blade(cell: usize) -> f32 {
    let [x, y, u, v] = cel_map::CUTGRIP[cell];
    f32::from(v - y).atan2(f32::from(u - x))
}
/// 그 칸에서 손과 검끝을 잇는 각도. 보는 쪽이 앞이다.
pub(super) fn blade(cell: usize) -> f32 {
    let [x, y, u, v] = cel_map::GRIP[cell];
    f32::from(v - y).atan2(f32::from(u - x))
}
/// 지금 든 무기의 끝.
pub(super) fn point(s: &Stage, pose: &Pose) -> Vec2 {
    let i = Imprint::new(s, pose);
    let (hand, tip) = i.anchors();
    match s.weapon {
        Weapon::Spear => i.spear(hand, tip)[2],
        Weapon::Hammer => i.hammer(hand, tip)[1],
        Weapon::Sword => tip,
    }
}
/// 지금 그린 무기의 각도와 몸짓의 칸. 베는 그림이면 칸이 없다.
pub(super) fn wielded(s: &Stage, pose: &Pose) -> (f32, Option<usize>) {
    let i = Imprint::new(s, pose);
    let (hand, tip) = i.anchors();
    (i.direction(hand, tip), i.cell())
}

impl Imprint {
    pub(super) fn cell(self) -> Option<usize> {
        (self.frame.sheet == Sheet::Moves).then_some(self.frame.cell)
    }
    pub(super) fn direction(self, hand: Vec2, tip: Vec2) -> f32 {
        let d = (tip - hand) * vec2(self.face, 1.);
        d.y.atan2(d.x)
    }
}

/// 검이 몸 앞에 있는 칸. 달리는 칸에서는 늘 뒤에 있다.
fn front(cell: usize) -> bool {
    matches!(
        cell,
        0..=7 | 28..=31 | 64..=69 | 100 | 106..=111 | 117..=140 | 185 | 186 | 191 | 218 | 220 | 226 | 229 | 232 | 240..=246 | 248..=254 | 257 | 258 | 288 | 290 | 292 | 293
    )
}

/// 앞에 든 검과 뒤로 넘긴 검 사이를 지나는 칸. 몸의 자세가 가까운 것끼리만 잇는다.
pub(super) fn between(cell: usize) -> &'static [usize] {
    match cell {
        0..=7 | 117..=140 => &[229, 230, 231],
        183..=186 => &[186, 185, 229, 230, 231],
        201..=204 => &[288, 289],
        24..=29 | 187..=191 | 232..=233 => &[24, 187, 25, 188, 26, 189, 27, 190, 28, 191, 29],
        _ => &[],
    }
}
/// 줄을 쥐고 달리는 칸. 검이 앞에서 뒤까지 고루 있다.
pub(super) const PULLS: &[usize] = &[103, 104, 105, 106, 112, 113, 114, 115];
/// 달리다 고리를 드는 몸. 다리는 줄을 쥐고 달리는 106~112칸이고, 등 뒤의 검은 허리를 지난다.
pub(super) const TAKES: [usize; 7] = [261, 262, 263, 264, 265, 266, 267];
/// 위로 벤 채 고리를 던진 몸이 무기를 내리는 칸. 줄은 그동안 허리에서 나간다.
pub(super) const LETS_DOWN: &[usize] = &[242, 241, 240, 243];
/// 줄을 쥐고 달리다 선 몸이 검을 앞으로 가져오며 딛는 두 걸음. 앞에 디딘 발에 따라 갈린다.
pub(super) const HALTS: [&[usize]; 2] = [&[104, 105, 106, 107], &[113, 112, 111]];
/// 머리 위의 검이 뒤로 넘어가기 전에 지나는 칸. 웅크려 앞에 든다.
pub(super) const LOWERS: &[usize] = &[239, 290, 31];
/// 뒤에 있던 검이 앞으로 올 때, 웅크린 몸이 지나는 칸.
pub(super) const STOOPS: &[usize] = &[174, 172, 173, 185];
/// 어깨 너머의 검이 등 뒤로 내려올 때 공중에서 지나는 칸.
pub(super) const SLINGS: &[usize] = &[217, 216, 234, 24, 25];
/// 머리 위의 검을 든 채 내려앉는 두세 틱. 뒤로 넘어가 있던 검은 한 틱 먼저 머리 위를 지난다.
pub(super) fn topples(landing: u8, was: Option<usize>, turn: f32) -> Option<usize> {
    match (landing, was) {
        (8, _) if turn < -1.4 => Some(286),
        (8, _) | (7, Some(286)) => Some(239),
        (6 | 7, Some(239)) => Some(290),
        _ => None,
    }
}
/// 베기 시작한 첫 틱에 지나는 칸.
pub(super) fn draws(ground: bool) -> &'static [usize] {
    if ground {
        &[230, 229, 231]
    } else {
        &[24, 25, 26, 27, 28, 29]
    }
}

/// 공중의 타로 들어가는 두 틱에 지나는 칸. 첫 타는 올려 벤 검을 머리 위에서 바로 등 뒤로
/// 넘기고, 둘째 타는 앞에 뻗은 검을 발아래로 돌려 당긴다.
pub(super) fn joins(flurry: u8) -> &'static [usize] {
    match flurry {
        1 => &[234],
        2 => &[235, 236],
        _ => &[],
    }
}

/// 이어서 도는 칸들은 한 갈래다.
fn kind(cell: usize) -> u8 {
    match cell {
        0..=7 | 117..=140 | 229..=231 => 0,
        8..=23 => 1,
        24..=29 | 187..=191 | 197..=198 | 218..=219 | 232..=233 | 238 => 2,
        30 | 31 | 239 | 286 | 290 => 3,
        32..=37 | 214..=217 => 4,
        38..=53 => 5,
        54..=61 => 6,
        62..=69 => 7,
        70..=77 => 8,
        78..=93 => 9,
        94..=99 | 192..=196 => 10,
        100..=116 | 220..=223 | 261..=267 | TRAILED => 11,
        141..=146 | 199..=200 => 12,
        147..=158 | 237 | 269..=280 => 13,
        159..=171 | 227..=228 | 281..=285 => 14,
        172..=174 => 15,
        175..=182 => 16,
        STOWED..=213 => 18,
        // 공중의 두 타와 한 갈래다.
        234 => 23,
        235 | 236 => 24,
        240..=243 => 25,
        244..=246 => 26,
        247 => 1,
        248..=255 | 260 | 291 => 8,
        256..=259 | 292..=293 => 7,
        _ => 17,
    }
}

/// 매달린 채 검을 등에 메는 칸. 다음 여덟 칸은 빈 오른손으로 고리를 내민 몸이고, 바로 위에서
/// 앞으로 40도씩 돈다.
pub(super) const STOWED: usize = 205;
/// 이 자세에서 고리를 들 손과, 남은 줄이 걸린 허리. 고리를 들 칸이 아니면 손은 없다.
pub(super) fn lead(s: &Stage, pose: &Pose) -> (Option<Vec2>, Vec2) {
    let f = Frame::of(s, pose);
    let place = |at: Vec2| {
        let at = pose.foot + at * vec2(pose.face, 1.) * pose.stretch;
        pose.pivot + Vec2::from_angle(f.swing).rotate(at - pose.pivot)
    };
    let fist = match f.cell {
        _ if f.sheet != Sheet::Moves => None,
        32..=37 | 100..=116 | 220..=223 | 261..=267 | TRAILED => Some(REACH),
        187 | 238 => Some(LOWER[0].1),
        188 => Some(LOWER[1].1),
        // 공중에서 돌아서는 동안에도 고리를 놓지 않는다.
        197 => Some(ABOUT[0]),
        198 => Some(ABOUT[1]),
        206..=213 => Some(Vec2::from(cel_map::GLOVE[f.cell - STOWED])),
        _ => None,
    };
    (fist.map(place), place(BELT))
}

/// 목도리가 매달린 자리와 윗몸의 기울기.
pub(super) fn collar(s: &Stage, pose: &Pose) -> (Vec2, f32) {
    let f = Frame::of(s, pose);
    collar_at(pose, f, None)
}
pub(super) fn actor_collar(s: &Stage, pose: &Pose, bare: Option<(u32, Flight)>) -> (Vec2, f32) {
    let mut f = Frame::of(s, pose);
    let breath = bare.and_then(|(tick, flight)| {
        if f.sheet != Sheet::Moves || f.gait.is_some() {
            return None;
        }
        if let Some(slot) = flight_slot(s, pose, flight) {
            f.cell = FLIGHT_CELLS[slot - JUMP_FIRST];
        } else if empty_cell(f.sheet, f.cell) == Some(BARE_IDLE) {
            return breath_index(breath_cell(tick));
        }
        None
    });
    collar_at(pose, f, breath)
}
fn collar_at(pose: &Pose, f: Frame, breath: Option<usize>) -> (Vec2, f32) {
    let neck = if let Some(i) = breath {
        BREATH_NECK[i]
    } else {
        match f.sheet {
            Sheet::Moves => f
                .gait
                .map_or_else(|| cel_map::NECK[f.cell], |i| cel_map::GAIT_NECK[i]),
            Sheet::Arc => cel_map::CUTNECK[f.cell],
            Sheet::Palm => cel_map::COMBONECK[f.cell],
            Sheet::Followups => cel_map::COMBONECK[17 + f.cell],
        }
    };
    // 목의 표는 규칙의 단위라 배율은 눌리고 늘어난 만큼만 곱한다.
    let squash = if f.sheet == Sheet::Moves {
        f.scale
    } else {
        pose.stretch
    };
    let at = pose.foot + vec2(neck[0] * pose.face, neck[1]) * squash;
    let at = pose.pivot + Vec2::from_angle(f.swing).rotate(at - pose.pivot);
    (at, neck[2] + f.swing * pose.face)
}

/// 손과 장비에 전용 자세가 필요하지 않은 빈손 비행에만 적용한다.
fn flight_slot(s: &Stage, pose: &Pose, flight: Flight) -> Option<usize> {
    let h = &s.hero;
    if h.holding.is_none()
        && h.swing.is_none()
        && h.down == 0
        && h.hurt == 0
        && !h.rolls()
        && matches!(s.rope, Rope::Idle)
        && matches!(pose.own,None | Some(24..=31|187..=191|232|233|239|286|290))
    {
        flight.slot(pose.index, pose.turn, h.v.y)
    } else {
        None
    }
}

fn empty_cell(sheet: Sheet, cell: usize) -> Option<usize> {
    if sheet == Sheet::Moves && matches!(cell, 0..=7 | 117..=140) {
        return Some(BARE_IDLE);
    }
    let known = || cel_map::EMPTY.iter().position(|c| *c == cell);
    (sheet == Sheet::Moves).then(known).flatten()
}

fn bare_slot(sheet: Sheet, cell: usize, tick: u32, jump: Option<usize>) -> Option<usize> {
    match jump.or_else(|| empty_cell(sheet, cell)) {
        Some(BARE_IDLE) => Some(breath_cell(tick)),
        selected => selected,
    }
}

impl Cel {
    pub(super) fn print(&self, imprint: Imprint, tint: Color) {
        self.press(imprint, tint, None, None);
    }
    fn press(&self, imprint: Imprint, tint: Color, bare_tick: Option<u32>, jump: Option<usize>) {
        let unarmed = bare_tick.is_some();
        let Imprint {
            frame,
            weapon,
            foot,
            pivot,
            face,
            ..
        } = imprint;
        let Frame {
            gait,
            sheet,
            cell,
            size,
            cols,
            base,
            scale,
            swing,
        } = frame;
        let bare = bare_tick.and_then(|tick| bare_slot(sheet, cell, tick, jump));
        let (cell, cols) = if let Some(i) = gait {
            (i + 32 * usize::from(unarmed), 16)
        } else {
            bare.map_or((cell, cols), |k| (k, cel_map::EMPTY_ROW))
        };
        let sheet = match sheet {
            Sheet::Moves if gait.is_some() => &self.gait,
            Sheet::Moves if bare.is_some() => &self.empty,
            Sheet::Moves => &self.moves,
            Sheet::Arc => &self.arc,
            Sheet::Palm => &self.palm,
            Sheet::Followups => &self.followups,
        };
        if weapon != Weapon::Sword {
            imprint.butt(tint);
        }
        let top = foot.y - (size.y - base) * scale.y;
        let tall = imprint
            .cropped()
            .map_or(size.y, |y| ((y - top) / scale.y).min(size.y));
        draw_texture_ex(
            sheet,
            foot.x - size.x * 0.5 * scale.x,
            top,
            tint,
            DrawTextureParams {
                source: Some(Rect::new(
                    (cell % cols) as f32 * size.x,
                    (cell / cols) as f32 * size.y,
                    size.x,
                    tall,
                )),
                dest_size: Some(scale * vec2(size.x, tall)),
                rotation: swing,
                pivot: Some(pivot),
                flip_x: face < 0.,
                ..Default::default()
            },
        );
        let mut head = imprint;
        let breath = bare.and_then(breath_index);
        if let Some(slot) = jump {
            head.frame.cell = FLIGHT_CELLS[slot - JUMP_FIRST];
        }
        head.helmet(tint, breath);
        if weapon != Weapon::Sword {
            imprint.equipment(tint);
        }
    }
    pub(super) fn draw(
        &self,
        s: &Stage,
        clamp: &Texture2D,
        mut pose: Pose,
        bare_motion: Option<(u32, Flight)>,
    ) {
        let bare_tick = bare_motion.map(|m| m.0);
        let h = &s.hero;
        // 빈손 출발·제동 중에 검을 넘기는 옛 체형이 한두 틱 끼어들지 않게 한다.
        // 전환 시간과 발의 궤적은 두고, 그리기 직전의 사본에서만 칸을 고른다.
        if bare_tick.is_some()
            && pose.index < 64
            && h.ground
            && h.holding.is_none()
            && h.swing.is_none()
            && matches!(s.rope, Rope::Idle)
            && matches!(pose.own, None | Some(30 | 31 | 112..=115 | 172..=174 | 183..=186 | 239))
        {
            pose.own = None;
            pose.pass = None;
        }
        let tint = pose.tint;
        let jump = bare_motion.and_then(|(_, flight)| flight_slot(s, &pose, flight));
        if jump.is_some() {
            // 충격과 회복은 이미 그림에 들어 있다.
            if pose.index >= 90 {
                pose.size = Vec2::splat(1. / 1.2);
            }
            pose.pass = None;
        }
        self.press(Imprint::new(s, &pose), tint, bare_tick, jump);
        if let Some(i) = h.holding {
            let age = usize::from(s.foes[i].age);
            let beat = (age as f32 * (0.26 + 0.004 * age as f32)).sin();
            let center = grasp(s, &pose) + pose.clasp;
            draw_texture_ex(
                clamp,
                center.x - 40. * pose.grip.2.x,
                center.y - 32. * pose.grip.2.y + beat * 2.,
                tint,
                DrawTextureParams {
                    source: Some(Rect::new(((age / 2) % 8) as f32 * 160., 256., 160., 128.)),
                    dest_size: Some(vec2(80., 64.) * pose.grip.2),
                    rotation: beat * 0.19 + pose.grip.0,
                    flip_x: pose.grip.1,
                    ..Default::default()
                },
            );
        }
    }
}
/// 든 집게의 가운데.
pub(super) fn grasp(s: &Stage, pose: &Pose) -> Vec2 {
    let f = Frame::of(s, pose);
    let [x, y] = cel_map::GRASP[pose.lift];
    let at = vec2(pose.face * x as f32, -(y as f32 + heft(f.cell))) * f.scale;
    let at = pose.foot + at.rotate(Vec2::from_angle(f.swing));
    // 다 내리면 투구와 얼굴을 가린다. 다리가 돌에 조금 겹치더라도 얼굴이 먼저다.
    at + vec2(pose.face * 0.8, 1.) * low(s, at) * 0.4
}
/// 천장이 낮아 든 집게가 돌에 묻힐 만큼. 천장 끝에 다가가며 조금씩 는다.
fn low(s: &Stage, at: Vec2) -> f32 {
    let foot = s.hero.at.y + BODY.y;
    let shut = |x: f32, y: f32| s.map.get(Cell::at(vec2(x, y))).blocks();
    (-8..=8)
        .filter_map(|i| {
            let x = at.x + i as f32 * 10.;
            // 머리 높이까지 막힌 기둥은 벽이다.
            if shut(x, foot - 50.) {
                return None;
            }
            let gap = (0..12)
                .map(|i| foot - 50. - i as f32 * 5.)
                .find(|y| shut(x, *y))?;
            let under = ((gap / TILE).floor() + 1.) * TILE + CLAW;
            // 집게의 반 너비 밖에서는 멀수록 덜 낮춘다.
            let far = ((i as f32 * 10.).abs() - 30.).max(0.) / 50.;
            Some((under - at.y).clamp(0., 34.) * (1. - far).max(0.))
        })
        .fold(0., f32::max)
}
/// 든 집게의 가운데에서 등딱지 위까지. 다리는 조금 겹쳐도 된다.
const CLAW: f32 = 15.;
/// 머리 위의 집게가 두 손을 따라 오르내리는 만큼. 뛸 때는 한 박자 늦게 눌린다.
/// 리그가 엉덩이를 내리는 식과 같다.
fn heft(cell: usize) -> f32 {
    match cell {
        78..=93 => {
            let phase = (cell - 78) as f32 * TAU / 16.;
            42. * (-0.019 - 0.075 * (2. * phase - 1.35 - 0.7).cos())
        }
        94..=99 => [5.7, 2.4, 0.3, 0.6, 2.9, 4.][cell - 94],
        192..=196 => [4., 1., 0., 1.7, 3.6][cell - 192],
        _ => 0.,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::{draw::SwingLegs, T};
    #[test]
    fn short_tap_keeps_liftoff_and_waits_for_descent_even_during_a_turn() {
        for turn in [None, Some(197), Some(198)] {
            for (age, index, vy, cell) in [
                (1, 67, -12.58, 0),
                (2, 71, -7.56, 0),
                (5, 73, -5.7, 1),
                (9, 75, -3.2, 2),
                (14, 78, -0.12, 4),
                (15, 78, 0.49, 5),
                (18, 80, 3.0, 5),
                (26, 84, 9.7, 6),
            ] {
                assert_eq!(
                    Flight { age, remaining: 20 }.slot(index, turn, vy),
                    Some(JUMP_FIRST + cell)
                );
            }
            let drop =
                |remaining| Flight { age: 0, remaining }.slot(89, turn, 18.).unwrap() - JUMP_FIRST;
            assert_eq!([18, 12, 9, 6, 1].map(drop), [6, 6, 6, 7, 9]);
            for index in 90..=95 {
                assert_eq!(
                    Flight::default().slot(index, turn, 0.),
                    bare_air(index, turn)
                );
            }
        }
        assert_eq!(Flight::default().slot(76, Some(199), -1.), None);
    }
    #[test]
    fn both_halves_of_an_air_turn_keep_the_flight_sheet() {
        for index in 67..=89 {
            let flight = jump_slot(index).unwrap();
            for cell in [197, 198, 197] {
                assert_eq!(
                    bare_slot(Sheet::Moves, cell, 0, bare_air(index, Some(cell))),
                    Some(flight)
                );
            }
            assert_eq!(bare_air(index, Some(199)), None);
            assert_eq!(bare_air(index, Some(200)), None);
        }
        assert_eq!(bare_air(32, Some(197)), None);
    }
    #[test]
    fn bare_flight_separates_descent_and_lands_for_three_then_five_ticks() {
        assert_eq!(jump_slot(66), None);
        assert_eq!(jump_slot(96), None);
        for index in 67..=95 {
            assert_eq!(
                bare_slot(Sheet::Moves, painted_cell(index, 0), 0, jump_slot(index)),
                jump_slot(index)
            );
        }
        assert_ne!(jump_slot(84), jump_slot(85));
        for i in 0..12 {
            assert_eq!(
                empty_cell(Sheet::Moves, cel_map::EMPTY[JUMP_FIRST + i]),
                Some(BARE_IDLE)
            );
        }
        let landing =
            [90, 91, 92, 93, 94, 94, 95, 95].map(|index| jump_slot(index).unwrap() - JUMP_FIRST);
        assert_eq!(landing, [10, 10, 10, 11, 11, 11, 11, 11]);
    }
    #[test]
    fn six_even_breaths_use_the_measured_relaxed_poses() {
        for tick in 0..216 {
            assert_eq!(
                breath_index(breath_cell(tick)),
                Some((tick as usize / 18) % 6)
            );
        }
        assert_eq!(breath_index(BARE_IDLE), None);
    }
    fn empty_sheet() -> Image {
        Image::from_file_with_format(
            include_bytes!("../../../assets/hook/empty-runtime.png"),
            Some(ImageFormat::Png),
        )
        .unwrap()
    }
    #[test]
    fn idle_uses_spare_cells_without_replacing_interactions() {
        let sheet = empty_sheet();
        let old = Image::from_file_with_format(
            include_bytes!("../../../assets/hook/empty.png"),
            Some(ImageFormat::Png),
        )
        .unwrap();
        for i in 0..32 {
            assert_eq!(
                empty_cell(Sheet::Moves, painted_cell(i, 0)),
                Some(BARE_IDLE)
            );
        }
        for (i, &cell) in cel_map::EMPTY.iter().enumerate() {
            if !cel_map::CELLS[..32].contains(&cell) {
                assert_eq!(empty_cell(Sheet::Moves, cell), Some(i));
            }
        }
        for (i, (a, b)) in sheet
            .get_image_data()
            .iter()
            .zip(old.get_image_data())
            .enumerate()
        {
            let slot = i / sheet.width() / 192 * cel_map::EMPTY_ROW + i % sheet.width() / 192;
            if !(BARE_IDLE..=BARE_IDLE + BREATH_CELLS).contains(&slot)
                && !(JUMP_FIRST..JUMP_FIRST + JUMP_CELLS).contains(&slot)
            {
                assert_eq!(a, b);
            }
        }
    }
    #[test]
    fn runtime_poses_match_canonical_skin_and_anchors() {
        let game = empty_sheet();
        let canonical = Image::from_file_with_format(
            include_bytes!("../../../assets/hook/empty.png"),
            Some(ImageFormat::Png),
        )
        .unwrap();
        let row = |slot: usize, y: usize| {
            (slot / cel_map::EMPTY_ROW * 192 + y) * game.width() + slot % cel_map::EMPTY_ROW * 192
        };
        for (slot, c) in (JUMP_FIRST..)
            .zip(FLIGHT_CELLS)
            .chain((BARE_IDLE..).zip([0, 0, 5, 119, 125, 130, 136]))
        {
            let src = cel_map::EMPTY.iter().position(|&cell| cell == c).unwrap();
            for y in 0..192 {
                let (a, b) = (row(slot, y), row(src, y));
                assert!(
                    game.get_image_data()[a..a + 192] == canonical.get_image_data()[b..b + 192],
                    "slot {slot} C{c}"
                );
            }
        }
        let gait = Image::from_file_with_format(
            include_bytes!("../../../assets/hook/gait.png"),
            Some(ImageFormat::Png),
        )
        .unwrap();
        assert_eq!((gait.width(), gait.height()), (16 * 192, 4 * 192));
        for y in 0..4 {
            for x in 0..16 {
                assert!((0..192).any(|j| {
                    let a = (y * 192 + j) * gait.width() + x * 192;
                    gait.get_image_data()[a..a + 192].iter().any(|p| p[3] > 90)
                }));
            }
        }
    }
    #[test]
    fn equipped_hand_mirrors_and_rotates_with_every_painted_cell() {
        for (sheet, count) in [
            (Sheet::Moves, cel_map::GRIP.len()),
            (Sheet::Arc, 102),
            (Sheet::Palm, 17),
            (Sheet::Followups, 41),
        ] {
            for cell in 0..count {
                let mut pose = Imprint {
                    light: None,
                    scarf: None,
                    weapon: Weapon::Spear,
                    foot: vec2(20., 10.),
                    pivot: vec2(20., -15.),
                    floor: None,
                    face: 1.,
                    frame: Frame {
                        gait: None,
                        sheet,
                        cell,
                        size: Vec2::ZERO,
                        cols: cel_map::COLS[sheet as usize],
                        base: 41.,
                        scale: Vec2::ONE,
                        swing: 0.,
                    },
                };
                let brow = pose.brow();
                let (hand, tip) = pose.anchors();
                assert!(hand.distance(tip) > 8.);
                pose.face = -1.;
                pose.frame.swing = TAU / 4.;
                let (left, end) = pose.anchors();
                for (a, b) in [(hand, left), (tip, end)]
                    .into_iter()
                    .chain(brow.into_iter().zip(pose.brow()))
                {
                    let delta = a - pose.pivot;
                    assert!(b.distance(pose.pivot - vec2(delta.y, delta.x)) < 0.001);
                }
            }
        }
    }
    /// 올려 벨 때 얼굴 앞을 지나는 팔 위에는 챙을 그리지 않고, 가려지지 않은 토막만 그린다.
    #[test]
    fn an_arm_across_the_face_covers_the_brim() {
        assert_eq!(open(0, 8), [(0., 1.)]);
        assert_eq!(open(0xff, 8), []);
        assert_eq!(open(0b0001_1100, 8), [(0., 0.25), (0.625, 1.)]);
        let raised = (5..=11).map(|age| arc_cell(true, -1., age));
        assert!(raised.filter(|c| cel_map::CUTVEIL[*c] != 0).count() >= 4);
        // 서고 달리는 동안에는 가리는 것이 없다.
        assert!(cel_map::VEIL[..32].iter().all(|v| *v == 0));
    }
    /// 칸을 새로 더하면 챙의 자리도 함께 잰다. 끌려가는 네 장에서도 챙은 머리에 붙어 앞을 본다.
    #[test]
    fn every_painted_cell_knows_where_the_brim_sits() {
        assert_eq!(cel_map::BROW.len(), cel_map::GRIP.len());
        assert_eq!(cel_map::BROW.len(), cel_map::NECK.len());
        assert_eq!(cel_map::BROW.len(), cel_map::VEIL.len());
        let seat = |cell: usize| {
            // 챙은 1m의 백분의 일로, 목은 화면의 크기로 재어 있다.
            let [x, y, a, b, ..] = cel_map::BROW[cell].map(|n| f32::from(n) * 0.42 * 1.2);
            let [u, v, _] = cel_map::NECK[cell];
            (vec2(x - u, y - v), vec2(a - x, b - y))
        };
        let (still, front) = seat(DRAG[0].1);
        for (_, cell) in DRAG {
            let (at, brim) = seat(cell);
            // 몸통을 젖히면 목 위의 머리도 조금 뒤로 간다.
            assert!(at.distance(still) < 6., "{cell}: {at}");
            assert!(brim.distance(front) < 3., "{cell}: {brim}");
        }
    }
    /// 땅을 딛고 창을 끌거나 돌릴 때 창끝이 돌 속으로 들어가지 않는다. 손과 칼을 덮는 자리는 그대로다.
    #[test]
    fn a_long_spear_stops_at_the_floor() {
        let mut short = 0;
        for face in [-1., 1.] {
            for cell in 0..cel_map::GRIP.len() {
                let mut i = Imprint {
                    light: None,
                    scarf: None,
                    frame: Frame {
                        gait: None,
                        sheet: Sheet::Moves,
                        cell,
                        size: vec2(160., 128.),
                        cols: 16,
                        base: 10.,
                        scale: Vec2::splat(1. / 1.2),
                        swing: 0.,
                    },
                    weapon: Weapon::Spear,
                    foot: vec2(300., 480.),
                    pivot: vec2(300., 480.),
                    face,
                    floor: Some(480.),
                };
                let (hand, tip) = i.anchors();
                let [back, end, point] = i.spear(hand, tip);
                // 칼끝이 돌 속에 있으면 그 아래는 그리지 않으니, 창끝은 늘 바닥에서 멎는다.
                if tip.y < 474. || i.cropped().is_some() {
                    assert!(point.y <= 480.01, "{cell}: {point}");
                }
                let hides = i.cropped().is_some();
                assert!(hides || (point - hand).length() + 0.01 >= (tip - hand).length());
                assert!((end - hand).dot(tip - hand) > 0.);
                // 손을 지나 미끄러질 뿐, 길이는 한 틱에도 줄지 않는다.
                let whole = (tip - hand).length() * 2.04;
                assert!(((point - back).length() - whole).abs() < 0.01, "{cell}");
                i.floor = None;
                let long = i.spear(hand, tip)[2];
                short += u32::from((long - point).length() > 1.);
            }
        }
        assert!(short > 20, "{short}");
    }
    /// 망치 머리도 돌 속으로 들어가지 않는다. 자루의 길이는 그대로고, 바닥에서 뜬 망치는 움직이지 않는다.
    #[test]
    fn a_hammer_head_rests_on_the_floor() {
        let mut slid = 0;
        for face in [-1., 1.] {
            for cell in 0..cel_map::GRIP.len() {
                let mut i = Imprint {
                    scarf: None,
                    frame: Frame {
                        gait: None,
                        sheet: Sheet::Moves,
                        cell,
                        size: vec2(192., 192.),
                        cols: cel_map::COLS[Sheet::Moves as usize],
                        base: 41.,
                        scale: Vec2::splat(1.2),
                        swing: 0.,
                    },
                    weapon: Weapon::Hammer,
                    foot: vec2(300., 480.),
                    pivot: vec2(300., 480.),
                    face,
                    floor: Some(480.),
                    light: None,
                };
                let (hand, tip) = i.anchors();
                let d = (tip - hand).normalize();
                let [back, end] = i.hammer(hand, tip);
                let low = end.y + HEAD.x * d.x.abs() + HEAD.y * d.y.abs();
                assert!(low <= 480.01, "{cell}: {low}");
                i.floor = None;
                let [from, to] = i.hammer(hand, tip);
                assert_eq!(from, hand);
                assert!(((end - back) - (to - from)).length() < 0.01, "{cell}");
                // 손에서 빠져나갈 만큼 밀려 올라가지는 않는다.
                assert!((to - end).length() < 20., "{cell}");
                slid += u32::from(to != end);
            }
        }
        assert!(slid > 40, "{slid}");
    }
    #[test]
    fn a_rope_coming_back_stays_in_the_raised_fist() {
        let mut s = Stage::with("######\n#.P..#\n######");
        s.hero.ground = false;
        for face in [-1., 1.] {
            s.hero.face = face;
            s.rope = Rope::Back {
                tip: s.hero.at - vec2(0., 200.),
            };
            // 줄이 돌아오는 동안 몸도 매달린 자세라 줄 끝은 그 주먹에 있다.
            assert!(hangs(&s, &Footing::default()));
            let hand = hand(&s, &Footing::default(), 0.);
            assert_eq!(hand, CORE + FIST * vec2(face, 1.));
        }
    }
    #[test]
    fn followup_cells_cover_the_two_full_swings() {
        let duration = T.windup + T.active + T.recovery;
        let cells: Vec<_> = (0..duration)
            .map(|age| followup_frame(2, age).unwrap())
            .chain((0..duration + 7).map(|age| followup_frame(3, age).unwrap()))
            .collect();
        assert_eq!(cells, (0..41).collect::<Vec<_>>());
        assert_eq!(followup_frame(2, duration), None);
        assert_eq!(followup_frame(3, duration + 7), None);
        assert_eq!(followup_frame(0, 0), None);
        assert_eq!(followup_frame(1, 0), None);
        let strip = include_bytes!("../../../assets/hook/followups.png");
        assert_eq!(&strip[16..20], &1728u32.to_be_bytes());
        assert_eq!(&strip[20..24], &1568u32.to_be_bytes());
    }
    #[test]
    fn a_late_link_rewinds_the_recovery_it_interrupted() {
        for chain in [2, 3] {
            assert!((0..12).all(|from| rewind(chain, 0, from).is_none()));
            for from in 12..=16u8 {
                let cells: Vec<_> = (0..6).map_while(|t| rewind(chain, t, from)).collect();
                assert_eq!(cells.len(), 2);
                assert!(cells[0] <= from.into() && cells.is_sorted_by(|a, b| a >= b));
                assert!(cells.last().unwrap() - 12 <= 1);
            }
        }
        assert!(rewind(1, 0, 16).is_none());
        // 되감은 다음 틱은 뛰어오르는 칸이고, 그다음이 가장 높은 칸이다.
        assert_eq!([2, 3].map(|t| followup_frame(3, t)), [Some(19), Some(20)]);
    }
    #[test]
    fn palm_strip_is_locked_to_opener_age() {
        assert_eq!(T.windup, 3);
        assert_eq!(T.windup + T.active + T.recovery, 17);
        for age in 0..17 {
            assert_eq!(palm_frame(1, age), Some(age as usize));
            for other in [0, 2, 3] {
                assert_eq!(palm_frame(other, age), None);
            }
        }
        assert_eq!(palm_frame(1, 17), None);
        let strip = include_bytes!("../../../assets/hook/palm.png");
        assert_eq!(&strip[16..20], &1728u32.to_be_bytes());
        assert_eq!(&strip[20..24], &576u32.to_be_bytes());
    }
    #[test]
    fn the_light_turns_with_the_sword_tip() {
        // 위로 벨 때만 시계 반대 방향이다. 첫 판정 틱에 이미 맞는 자리에 가 있다.
        for (ground, y, hanging, way, reach) in [
            (true, -1., false, -1., 60.),
            (true, 1., false, 1., 40.),
            (false, 0., false, 1., 40.),
            (false, 0., true, 1., 40.),
        ] {
            let at = |age| edge(ground, y, hanging, age).to_degrees();
            for age in T.windup..16 {
                let step = (at(age + 1) - at(age)) * way;
                assert!((0. ..100.).contains(&step), "{y} {age} {step}");
            }
            let live = at(T.windup) * way;
            assert!(live.rem_euclid(360.) >= reach, "{y} {live}");
            assert!((at(T.windup) - at(T.windup - 1)) * way > 30.);
        }
    }
    #[test]
    fn a_turn_brakes_before_it_runs() {
        let mut s = Stage::with("####################\n#..................#\n#.........P........#\n####################");
        s.foes.clear();
        let run = |s: &mut Stage, x: f32, n: usize| {
            (0..n)
                .map(|_| {
                    let mut a = crate::hook::Input::default();
                    a.stick.x = x;
                    s.step(a);
                    skid(s)
                })
                .collect::<Vec<_>>()
        };
        assert!(run(&mut s, 1., 30).iter().all(Option::is_none));
        let turn: Vec<_> = run(&mut s, -1., 20).into_iter().flatten().collect();
        assert_eq!(turn.first(), Some(&172));
        assert!(turn.windows(2).all(|w| w[0] <= w[1]) && turn.len() < 12);
        assert_eq!(skid(&s), None);
    }
    /// 꿰뚫는 몸은 나온 뒤에야 돌아보고, 치는 동안 던진 줄은 손이 아니라 허리에서 나간다.
    #[test]
    fn a_pierce_turns_after_it_is_through_and_a_strike_belts_the_rope() {
        let mut s = Stage::with("######\n#.P..#\n######");
        let feat = |trick| crate::tow::Feat {
            trick,
            age: 4,
            clean: false,
            dir: vec2(1., 0.),
            at: Vec2::ZERO,
            id: 1,
        };
        (s.hero.ground, s.hero.v, s.hero.face) = (true, vec2(4., 0.), -1.);
        s.hero.swing = Some(9);
        s.hero.feat = Some(feat(Trick::Pierce));
        s.hero.through = true;
        assert!(trick_cell(&s).is_some() && skid(&s).is_none());
        s.hero.through = false;
        assert_eq!((trick_cell(&s), skid(&s)), (None, Some(172)));
        s.hero.feat = Some(feat(Trick::Swat));
        let mut feet = Footing::default();
        (0..4).for_each(|_| feet.step(&s));
        assert_eq!(hand(&s, &feet, 0.), CORE * vec2(-1., 1.));
        // 새로 베기 시작한 틱에는 앞 공격의 자세가 남지 않는다.
        s.hero.swing = Some(0);
        assert!(trick_cell(&s).is_none() && !strikes(&s));
        s.hero.swing = Some(9);
        // 다시 움직일 수 있는 몸은 후려친 자세로 미끄러지지 않는다.
        assert!(trick_cell(&s).is_some());
        s.hero.swing = None;
        assert_eq!(trick_cell(&s), None);
    }
    /// 공중에서 돌던 베기가 끊겨도 거꾸로 선 채 바뀌지 않고 마저 돌아 선다.
    #[test]
    fn a_dropped_spin_rolls_until_it_is_upright() {
        let mut s = Stage::with("######\n#....#\n#.P..#\n######");
        let mut feet = Footing::default();
        s.hero.ground = false;
        for age in 0..5 {
            s.hero.swing = Some(age);
            feet.step(&s);
        }
        s.hero.swing = None;
        let rest: Vec<_> = (0..5)
            .map(|_| {
                feet.step(&s);
                feet.coast()
            })
            .collect();
        assert_eq!(rest, [Some(5), Some(6), Some(7), None, None]);
    }
    /// 맞은 몸은 무기를 있던 쪽에 두고, 등을 맞으면 앞으로 젖혀진다.
    #[test]
    fn a_blow_leaves_the_weapon_on_its_side() {
        let ahead = |c: usize| blade(c).cos() > 0.;
        for tossed in 1..12 {
            for shoved in [false, true] {
                let cell = |behind| {
                    let blow = Blow { behind, shoved };
                    blow.cell(tossed, 0, 64).unwrap()
                };
                assert!(!ahead(cell(true)), "{tossed} {shoved}");
                assert_ne!(cell(true), cell(false));
            }
            assert_eq!(Blow::default().cell(tossed, 0, 0), None);
        }
    }
    /// 뒤로 넘어가 있던 검은 머리 위를 지나 내려앉는다.
    #[test]
    fn a_landing_carries_the_blade_over_the_head() {
        let first = topples(8, None, -1.7);
        assert_eq!((first, topples(7, first, -1.3)), (Some(286), Some(239)));
        assert_eq!(topples(8, None, -1.), Some(239));
        // 바로 웅크리지 않고 앞으로 다 내리기 바로 앞을 한 틱 지난다.
        assert_eq!(topples(7, Some(239), -0.4), Some(290));
        assert_eq!(topples(6, Some(290), 0.2), None);
        let path = [286, 239, 290, 31].map(blade);
        assert!(path.windows(2).all(|w| (0.3..1.).contains(&(w[1] - w[0]))));
    }
    #[test]
    fn a_throw_without_a_floor_keeps_both_boots_up() {
        let mut s = Stage::with("######\n#.P..#\n######");
        for (ground, cells) in [(true, None), (false, Some((175, 182)))] {
            s.hero.ground = ground;
            assert_eq!(hurl(&s, 200).zip(hurl(&s, 207)), cells);
            assert_eq!(hurl(&s, 199), None);
        }
    }
    #[test]
    fn the_light_spans_the_whole_box_it_cuts() {
        let mut s = Stage::with(&["#######", "#..P..#", "#######"].join("\n"));
        s.hero.ground = true;
        let mid = s.hero.at + BODY * 0.5;
        for y in [-1., 1.] {
            s.hero.swing_dir = vec2(0., y);
            s.hero.swing = Some(s.hero.windup());
            let (at, size) = s.strike().unwrap();
            let (front, back) = (at.x + size.x - mid.x, at.x - mid.x);
            let x = |a: f32| a.cos() * 78.;
            let (start, first) = sweep(y, T.windup);
            assert!(x(start) >= front);
            // 첫 판정 틱에 가운데를 넘고, 판정이 살아 있는 동안 뒤쪽 끝에 닿는다.
            assert!(x(first) < 0., "{y} {}", x(first));
            assert!(x(sweep(y, T.windup + T.active - 1).1) <= back);
            for age in T.windup..16 {
                let step = (sweep(y, age + 1).1 - sweep(y, age).1) * y;
                assert!((0. ..0.6).contains(&step), "{y} {age} {step}");
            }
        }
    }
    #[test]
    fn a_blade_on_its_way_back_moves_every_tick() {
        for (ground, y) in [(true, -1.), (true, 1.), (false, 0.)] {
            let cells: Vec<_> = (0..17).map(|age| arc_cell(ground, y, age)).collect();
            assert!(cells.windows(2).all(|w| w[0] != w[1]), "{cells:?}");
        }
        let sheet = include_bytes!("../../../assets/hook/arc.png");
        assert_eq!(&sheet[16..20], &(288u32 * 12).to_be_bytes());
        assert_eq!(&sheet[20..24], &(224u32 * 9).to_be_bytes());
    }
    #[test]
    fn the_last_blow_lays_the_body_on_its_back() {
        let mut rows = vec!["#".repeat(30)];
        rows.extend(vec![format!("#{}#", ".".repeat(28)); 8]);
        rows.push(format!("#{}P{}#", ".".repeat(12), ".".repeat(15)));
        rows.push("#".repeat(30));
        let mut s = Stage::with(&rows.join("\n"));
        s.foes.clear();
        for _ in 0..20 {
            s.step(Default::default());
        }
        let (floor, mut fall) = (s.hero.at.y, None);
        s.hero.hp = 1;
        // 등 뒤에서 맞아도 뒤로 넘어간다.
        s.hurt(s.hero.at + vec2(-200., 0.));
        let (rest, mut cells, mut landed) = (s.hero.at, vec![], 0);
        while s.hero.down > 0 {
            landed += Fall::step(&mut fall, &s) as u32;
            let f = fall.as_ref().unwrap();
            assert_eq!(f.face, -1.);
            assert!((f.at - f.was).length() < 13.);
            cells.push(f.cell());
            assert_eq!(s.hero.at, rest);
            s.step(Default::default());
        }
        assert_eq!(landed, 1);
        // 공중의 여섯 칸 다음에 엉덩이가 닿는 두 칸을 지나 눕는다.
        let order = |c: &usize| match c {
            227..=228 => 1640 + c - 226,
            c => c * 10,
        };
        assert!(cells.is_sorted_by_key(order), "{cells:?}");
        assert!(cells.contains(&227) && cells.contains(&228));
        assert_eq!((cells[0], *cells.last().unwrap()), (159, 171));
        let f = fall.as_ref().unwrap();
        assert!((f.at.y - floor).abs() < 0.1 && f.at.x > rest.x + 40.);
        Fall::step(&mut fall, &s);
        assert!(fall.is_none());
    }
    /// 줄곧 새로 눌러도 바닥에 닿아 등을 댄 것이 보인 뒤에 일어난다. 땅에서는 25틱 그대로다.
    #[test]
    fn a_body_that_dies_in_the_air_lies_down_before_it_stands() {
        use crate::{input::Actions, route::Room, scene::Scene, tuning::*, world::World};
        let mash = Actions {
            attack: true,
            ..Default::default()
        };
        // 한 화면 방에서도 이어진 큰 도시에서도 같다.
        for scene in [Scene::Explore, Scene::City] {
            let mut waits = vec![];
            for up in [0., 40., 80., 107., 140., 180., 260.] {
                let mut w = World::new(scene);
                if scene == Scene::Explore {
                    w.route.room = Room::B;
                    w.player.body.x = 480.;
                }
                w.enemies.clear();
                w.player.body.y -= up;
                w.player.grounded = up == 0.;
                w.player.hp = 1;
                assert!(w.player.hurt_by(0.));
                let (mut fall, mut n, mut floor) = (None, 0, 0);
                loop {
                    w.step(mash, Tuning::default());
                    if w.player.hp > 0 {
                        break;
                    }
                    Fall::step(&mut fall, &w.line);
                    n += 1;
                    floor = fall.as_ref().map_or(0, |f: &Fall| f.floor);
                }
                assert!(floor > 3, "{scene:?} {up}: {n} {floor}");
                waits.push(n);
            }
            let ends = waits[0] == LAID && waits[6] <= FALL;
            assert!(waits.is_sorted() && ends, "{scene:?} {waits:?}");
        }
    }
    /// 탐험의 발판은 칸에 맞지 않아도 그 위에 눕고, 가로줄은 지나 떨어진다.
    #[test]
    fn a_body_lies_on_a_ledge_and_falls_past_the_cable() {
        use crate::{route::Room, scene::Scene, world::World};
        for room in [Room::A, Room::C, Room::D, Room::Drill] {
            let mut w = World::new(Scene::Explore);
            w.route.room = room;
            let b = w.route.ledge().unwrap();
            for (x, up) in [
                (b.x + 4., 0.),
                (b.mid(), 60.),
                (b.right() - 34., 0.),
                (b.x - 120., 0.),
            ] {
                let mut p = crate::player::Player::new();
                (p.body.x, p.body.y) = (x, b.y - p.body.h - up);
                let push = if x < b.mid() { 5. } else { -5. };
                (p.vx, p.vy, p.hp) = (push, -5., 0);
                let mut s = Stage::street();
                s.sync(&p, &[], &w.route, w.weapon, Default::default());
                let mut fall = None;
                for left in (1..=crate::tuning::FALL).rev() {
                    s.hero.down = left;
                    Fall::step(&mut fall, &s);
                }
                let f = fall.unwrap();
                let foot = f.at + vec2(BODY.x * 0.5, BODY.y);
                if f.floor > 0 {
                    assert!([b.y, 480.].contains(&foot.y), "{room:?} {x} {foot}");
                }
                if foot.y == b.y {
                    assert!(
                        foot.x > b.x + 30. && foot.x < b.right() - 30.,
                        "{room:?} {x} {foot}"
                    );
                }
                assert_eq!(foot.y == b.y, x >= b.x, "{room:?} {x} {foot}");
            }
        }
    }
    /// 도시의 널빤지 위에서 쓰러지면 그 위에 눕는다.
    #[test]
    fn a_body_lies_on_the_planks_of_the_city() {
        let mut s = Stage::city();
        let plank = |c: &Cell| {
            let row = |y: i32| (-3..=3).map(move |x| Cell(c.0 + x, c.1 + y));
            row(0).all(|c| s.map.get(c) == crate::hook::Tile::Plank)
                && (1..4).all(|y| row(-y).all(|c| !s.map.get(c).blocks()))
        };
        let all = (0..s.map.w * s.map.h).map(|i| Cell(i % s.map.w, i / s.map.w));
        let all: Vec<Cell> = all.filter(plank).collect();
        assert!(all.len() > 10);
        for c in all {
            let top = c.1 as f32 * crate::hook::TILE;
            s.hero.at = vec2(c.mid().x - BODY.x * 0.5, top - BODY.y - 20.);
            s.hero.v = vec2(3., -4.);
            let mut fall = None;
            for left in (1..=crate::tuning::FALL).rev() {
                s.hero.down = left;
                Fall::step(&mut fall, &s);
            }
            let foot = fall.unwrap().at.y + BODY.y;
            assert!((foot - top).abs() < 0.1, "{c:?} {foot} {top}");
        }
    }
    #[test]
    fn a_body_at_the_brink_rests_on_the_floor_and_clear_of_walls() {
        let rows = [
            "####################",
            "#..................#",
            "#..................#",
            "#.....P............#",
            "#.....####.........#",
            "#..................#",
            "#..................#",
            "####################",
        ];
        for (x, from) in [(0., -1.), (0., 1.), (3., -1.), (3., 1.), (2., 1.)] {
            let mut s = Stage::with(&rows.join("\n"));
            s.foes.clear();
            s.hero.at.x += x * crate::hook::map::TILE;
            for _ in 0..20 {
                s.step(Default::default());
            }
            let floor = s.hero.at.y;
            s.hero.hp = 1;
            s.hurt(s.hero.at + vec2(from * 200., 0.));
            let mut fall = None;
            while s.hero.down > 0 {
                Fall::step(&mut fall, &s);
                let f = fall.as_ref().unwrap();
                // 허공에서는 누워 있지 않는다.
                assert!(f.floor < 2 || f.at.y - f.was.y < 1.);
                s.step(Default::default());
            }
            let f = fall.unwrap();
            let foot = f.at + vec2(BODY.x * 0.5, BODY.y);
            let under = |dx: f32| s.map.get(Cell::at(foot + vec2(dx, 4.))).solid();
            if (f.at.y - floor).abs() < 1. {
                assert!(under(-36.) && under(36.), "{x} {from} {foot}");
            }
        }
    }
    #[test]
    fn cel_actions_stay_in_their_own_rows() {
        for i in 0..32 {
            assert_eq!(painted_cell(i, 0), if i < 8 { i } else { 109 + i });
        }
        let sheet = include_bytes!("../../../assets/hook/cels.png");
        assert_eq!(&sheet[20..24], &(192u32 * 15).to_be_bytes());
        for i in 32..304 {
            // 줄을 쥔 칸(100~186)은 줄이 있을 때만 쓴다.
            let roped = (100..187).contains(&painted_cell(i, 5));
            assert_eq!(roped, (96..128).contains(&i));
        }
        for (ground, y, base) in [(true, -1., 0), (true, 1., 12), (false, 0., 24)] {
            assert_eq!(arc_cell(ground, y, T.windup), base + 3);
            assert_eq!(arc_cell(ground, y, 23), base + 11);
        }
        for (i, start) in [
            (160, 38),
            (176, 46),
            (200, 54),
            (208, 62),
            (224, 70),
            (256, 78),
            (288, 94),
        ] {
            assert_eq!(painted_cell(i, 0), start);
        }
    }
    #[test]
    fn one_stride_covers_both_contacts_without_skipping_art() {
        let mut frames: Vec<_> = (32..64).map(|i| painted_cell(i, 0)).collect();
        frames.dedup();
        assert_eq!(frames, (8..24).collect::<Vec<_>>());
    }
    #[test]
    fn a_blow_that_lifts_the_body_never_looks_like_a_jump() {
        let blow = |behind, shoved| Blow { behind, shoved };
        let front = blow(false, false);
        let cells: Vec<_> = (1..40).map(|n| front.cell(n, 0, 70).unwrap()).collect();
        assert!(cells.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!((cells[0], cells[38]), (160, 161));
        // 떠밀리기를 마치면 허리를 세우는 장을 거꾸로 거친다.
        let back: Vec<_> = (1..=4)
            .rev()
            .map(|n| front.cell(0, n, 70).unwrap())
            .collect();
        assert_eq!(back, [160, 160, 159, 159]);
        // 줄을 던지거나 베면 그 몸짓이 먼저다.
        let none = [
            front.cell(0, 0, 70),
            front.cell(9, 0, 100),
            front.cell(9, 2, 140),
        ];
        assert_eq!(none, [None; 3]);
        // 무기는 맞기 전에 있던 쪽에 남는다. 뒤는 등 뒤 아래, 앞은 앞이다.
        for shoved in [false, true] {
            for n in 1..12 {
                let tip = |behind| {
                    let [hand, _, tip, _] =
                        cel_map::GRIP[blow(behind, shoved).cell(n, 0, 215).unwrap()];
                    tip - hand
                };
                assert!(tip(true) < -40 && tip(false) > 40);
            }
        }
    }
    #[test]
    fn a_fast_release_stretches_out_and_folds_near_the_top() {
        let fly = |speed: f32| {
            let mut v = vec2(0.8, -0.6) * speed;
            let (mut f, mut cells) = (Soar::new(v, 1.), vec![]);
            loop {
                cells.push(f.cell());
                v.y += 0.55;
                match f.step(v, 1., false) {
                    Some(next) => f = next,
                    None => return cells,
                }
            }
        };
        let (slow, fast) = (fly(T.rush + 0.5), fly(20.));
        assert!([&slow, &fast]
            .iter()
            .all(|c| c.is_sorted() && c[c.len() - 1] == 204));
        assert!(fast.contains(&202) && !slow.contains(&202));
        assert!(fast.len() > slow.len());
        // 화면이 멈춘 동안에는 그대로다.
        let f = Soar::new(vec2(16., -9.), 1.);
        assert_eq!(f.step(vec2(16., -9.), 1., true).map(|f| f.age), Some(0));
    }
    #[test]
    fn a_stop_digs_in_and_then_stands_up() {
        let cells: Vec<_> = (1..=15).map(|n| halt(n).unwrap()).collect();
        assert!(cells.windows(2).all(|w| w[1] - w[0] <= 1));
        assert_eq!((cells[0], cells[14]), (183, 186));
        assert_eq!((halt(0), halt(29)), (None, None));
    }
    /// 피하는 몸은 한 칸씩만 넘어가고, 땅과 공중의 칸이 섞이지 않는다.
    #[test]
    fn a_dodge_never_skips_or_repeats_backwards() {
        for (ground, row) in [(true, 71..=77), (false, 201..=204)] {
            assert_eq!(dodge(ground, 0, 0), None);
            let cells: Vec<_> = (1..=11)
                .filter_map(|age| dodge(ground, age, 9_u8.saturating_sub(age)))
                .collect();
            assert!(cells.iter().all(|c| row.contains(c)), "{cells:?}");
            assert!(cells.windows(2).all(|w| w[1] - w[0] <= 1), "{cells:?}");
            assert_eq!((cells[0], cells[10]), (*row.start(), *row.end()));
        }
    }
    /// 검이 어디 있었든 물러나기 시작할 때와 일어설 때 한 장에 뒤집히지 않는다.
    #[test]
    fn a_retreat_brings_the_blade_round_in_steps() {
        use std::f32::consts::PI;
        let gap = |a: f32, b: f32| ((b - a + PI).rem_euclid(PI * 2.) - PI).abs();
        // 선 몸, 달리는 몸, 멈추는 몸, 베고 난 몸, 넘긴 검.
        for (from, pair) in [
            (0, [258, 63]),
            (12, [256, 257]),
            (16, [256, 257]),
            (183, [256, 257]),
            (186, [258, 63]),
            (241, [293, 62]),
            (242, [259, 292]),
            (247, [259, 292]),
        ] {
            for face in [-1., 1.] {
                for weapon in [Weapon::Sword, Weapon::Spear, Weapon::Hammer] {
                    let mut wield = super::super::wield::Wield::default();
                    let foot = vec2(130., 920.);
                    wield.remember(Imprint {
                        light: None,
                        scarf: None,
                        weapon,
                        foot,
                        pivot: foot,
                        floor: None,
                        face,
                        frame: Frame {
                            gait: None,
                            sheet: Sheet::Moves,
                            cell: from,
                            size: Vec2::ZERO,
                            cols: cel_map::COLS[0],
                            base: 41.,
                            scale: Vec2::ONE,
                            swing: 0.,
                        },
                    });
                    assert_eq!(wield.retreat(), pair, "C{from}");
                    assert!(wield.faces(-face));
                    let mirrored = wield.retreat();
                    assert!(!wield.faces(-face));
                    assert_eq!(wield.retreat(), mirrored);
                    assert!(wield.faces(face));
                    assert_eq!(wield.retreat(), pair);
                }
            }
            let mut turn = blade(from);
            for c in pair.into_iter().chain([63]) {
                assert!(gap(turn, blade(c)) < 1.35, "{from}: {c}");
                turn = blade(c);
            }
        }
        for w in [66]
            .iter()
            .chain(&RISES)
            .chain(&[0])
            .copied()
            .collect::<Vec<_>>()
            .windows(2)
        {
            assert!(gap(blade(w[0]), blade(w[1])) < 0.5, "{w:?}");
        }
    }
    /// 앞으로 피하는 몸의 검도 어디 있었든 한 장에 등 뒤로 넘어가지 않는다.
    #[test]
    fn a_dodge_carries_the_blade_past_the_hip() {
        use std::f32::consts::PI;
        let gap = |a: f32, b: f32| ((b - a + PI).rem_euclid(PI * 2.) - PI).abs();
        for from in [0, 12, 100, 172, 184, 186, 240, 243, 247] {
            let mut turn = blade(from);
            for c in draws_in(turn).into_iter().chain([73]) {
                assert!(gap(turn, blade(c)) < 1.3, "{from}: {c}");
                turn = blade(c);
            }
        }
    }
    /// 물러나는 몸도 한 칸씩 넘어가 멈춘다. 공중에서는 땅의 칸을 쓰지 않는다.
    #[test]
    fn a_retreat_leans_back_and_settles() {
        let film = |ground| -> Vec<usize> {
            (1..=12)
                .filter_map(|age| retreat(ground, age, 11_u8.saturating_sub(age)))
                .collect()
        };
        let mut cells = film(true);
        cells.dedup();
        assert_eq!(cells, (62..=67).collect::<Vec<_>>());
        assert!(film(false).iter().all(|c| [190, 28, 191, 29].contains(c)));
        assert_eq!(retreat(true, 0, 0), None);
    }
    #[test]
    fn towing_uses_only_the_grounded_rows() {
        assert_eq!(tow_cell(None), 100);
        let mut frames: Vec<_> = (0..32).map(|i| tow_cell(Some(i))).collect();
        frames.dedup();
        assert_eq!(frames, (101..117).collect::<Vec<_>>());
        let sheet = include_bytes!("../../../assets/hook/cels.png");
        assert_eq!(&sheet[16..20], &(192u32 * 20).to_be_bytes());
        assert!(frames.last().copied().unwrap() < painted_cell(8, 0));
    }
    #[test]
    fn a_skip_along_the_floor_does_not_flicker_the_pose() {
        let mut s = Stage::new();
        s.foes[0].at = s.hero.at + vec2(200., 0.);
        s.rope = Rope::Yank { foe: 0, age: 0 };
        let mut feet = Footing::default();
        let mut step = |s: &mut Stage, ground: bool, rise: f32| {
            s.hero.ground = ground;
            s.hero.v.y = rise;
            feet.step(s);
            hold(s, &feet)
        };
        assert_eq!(step(&mut s, true, 0.), Hold::Reach);
        assert_eq!(step(&mut s, true, 0.), Hold::Reach);
        assert_eq!(step(&mut s, true, 0.), Hold::Tow);
        // 살짝 튀었다 닿는 것은 그대로, 뛰어오르는 것은 곧바로.
        for _ in 0..3 {
            assert_eq!(step(&mut s, false, -1.), Hold::Tow);
        }
        assert_eq!(step(&mut s, true, 0.), Hold::Tow);
        assert_eq!(step(&mut s, false, -9.), Hold::Reach);
        assert_eq!(step(&mut s, true, 0.), Hold::Reach);
    }
    #[test]
    fn a_hanging_body_that_brushes_the_floor_still_leans_from_its_middle() {
        let mut s = Stage::new();
        let core = s.hero.at + vec2(BODY.x * 0.5, BODY.y) + CORE;
        s.rope = Rope::Back {
            tip: core + vec2(60., -90.),
        };
        let mut feet = Footing::default();
        // 떠 있다 바닥을 스치는 동안은 매달린 몸이고, 디디고 나면 발로 선다.
        let seen: Vec<_> = (0..14)
            .map(|t| {
                s.hero.ground = t >= 4;
                feet.step(&s);
                (hold(&s, &feet), aloft(&s, &feet))
            })
            .collect();
        assert!(seen.iter().all(|(h, up)| *up == (*h == Hold::Hang)));
        assert_eq!(
            (seen[4], seen[13]),
            ((Hold::Hang, true), (Hold::Tow, false))
        );
    }
    /// 줄에 매달려 내려앉은 몸은 빠르든 느리든 발로 서고, 디딘 채 팔을 내린다. 공중의 다리로 서지 않는다.
    #[test]
    fn a_body_let_down_on_the_rope_plants_its_feet() {
        for (tip, fast) in [(4., false), (-90., false), (60., true)] {
            let mut s = Stage::new();
            let core = s.hero.at + vec2(BODY.x * 0.5, BODY.y) + CORE;
            s.rope = Rope::Stuck {
                at: core + vec2(tip, -120.),
                len: 200.,
                foe: None,
                crack: false,
                age: 9,
            };
            s.hero.v.x = if fast { 9. } else { 0. };
            let mut feet = Footing::default();
            let seen: Vec<_> = (0..12)
                .map(|t| {
                    s.hero.ground = t >= 2;
                    feet.step(&s);
                    let cell = held_cell(&feet).or(on_toes(&feet));
                    // 디딘 동안에는 떠 있는 몸의 칸으로 고리를 꺼내지 않는다.
                    assert!(cell.is_none() || !dangles(&s, &feet), "{tip} {t}");
                    cell
                })
                .collect();
            // 닿은 틱에 발끝으로, 다음 틱부터는 발바닥으로 선다.
            assert_eq!(seen[..3], [None, None, Some(TOES)], "{tip}");
            assert_eq!(seen[3..8], [Some(STANDS); 5], "{tip}");
            assert_eq!(seen[8..10], PLANT.map(Some), "{tip}");
            assert_eq!(seen[10], None, "{tip}");
        }
    }
    #[test]
    fn an_air_pose_lasts_at_least_seven_ticks() {
        let mut s = Stage::new();
        s.hero.ground = false;
        let core = s.hero.at + vec2(BODY.x * 0.5, BODY.y) + CORE;
        let mut feet = Footing::default();
        let mut seen = vec![];
        // 고리가 옆과 위를 두 틱마다 오가도 몸은 일곱 틱보다 자주 바뀌지 않는다.
        for t in 0..40 {
            let dir = if t / 2 % 2 == 0 { -1. } else { 1. };
            s.rope = Rope::Back {
                tip: core + vec2(30., 160. * dir),
            };
            feet.step(&s);
            seen.push(hold(&s, &feet));
        }
        let runs: Vec<_> = seen.chunk_by(|a, b| a == b).map(<[_]>::len).collect();
        assert!(runs.len() > 2);
        assert!(runs[..runs.len() - 1].iter().all(|n| *n >= 7), "{runs:?}");
    }
    #[test]
    fn a_hanging_cut_does_not_flash_another_pose_when_it_ends() {
        let mut s = Stage::new();
        s.hero.ground = false;
        let core = s.hero.at + vec2(BODY.x * 0.5, BODY.y) + CORE;
        let mut feet = Footing::default();
        // 매달려 베는 동안 고리가 옆으로 갔다가, 베기가 끝나자마자 다시 위로 온다.
        let seen: Vec<_> = (0..30)
            .map(|t| {
                let aside = (4..14).contains(&t);
                s.hero.swing = (2..12).contains(&t).then(|| t - 2);
                s.rope = Rope::Back {
                    tip: core
                        + if aside {
                            vec2(90., 20.)
                        } else {
                            vec2(20., -90.)
                        },
                };
                feet.step(&s);
                hold(&s, &feet)
            })
            .collect();
        assert!(seen.iter().all(|h| *h == Hold::Hang), "{seen:?}");
    }
    #[test]
    fn a_fist_under_a_low_ceiling_stays_out_of_the_stone() {
        // 천장 밑으로 옆에서 흘러 들어갔다 나온다. 손은 돌 밖에 있고 몸은 한 번에 내려오지 않는다.
        let rows = [
            "####################",
            "#..................#",
            "#..................#",
            "#......######......#",
            "#.P................#",
            "#..................#",
            "#..................#",
            "#..................#",
            "####################",
        ];
        let mut s = Stage::with(&rows.join("\n"));
        s.foes.clear();
        (s.hero.ground, s.hero.v) = (false, vec2(5., 0.));
        s.hero.at.y = 4. * TILE + 1.;
        let (mut feet, mut lean, mut was, mut most) = (Footing::default(), 0., 0., 0f32);
        while s.hero.at.x < 16. * TILE {
            s.hero.at.x += s.hero.v.x;
            s.rope = Rope::Stuck {
                at: s.hero.at + vec2(80., -250.),
                len: 300.,
                foe: None,
                crack: false,
                age: 9,
            };
            feet.step(&s);
            lean = sway(&s, &feet, lean, 0.);
            feet.duck(&s, lean);
            let foot = s.hero.at + vec2(BODY.x * 0.5, BODY.y);
            let fist = foot + hand(&s, &feet, lean);
            assert!(!s.map.get(Cell::at(fist)).blocks(), "{fist}");
            let low = sink(&s, &feet).y;
            assert!((low - was).abs() <= 7., "{was} {low}");
            (was, most) = (low, most.max(low));
        }
        assert!(most > 15. && was < 1., "{most} {was}");
    }
    #[test]
    fn a_line_changes_hands_over_a_few_ticks() {
        let mut s = Stage::with("############\n#..........#\n#..........#\n#....P.....#\n#..........#\n#..........#\n#..........#\n############");
        (s.hero.ground, s.hero.face) = (false, 1.);
        let hang = |s: &mut Stage, d: Vec2| {
            s.rope = Rope::Stuck {
                at: s.hero.at + d,
                len: 200.,
                foe: None,
                crack: false,
                age: 9,
            }
        };
        let mut feet = Footing::default();
        hang(&mut s, vec2(60., 160.));
        for _ in 0..KEEP {
            feet.step(&s);
        }
        let mut was = hand(&s, &feet, 0.);
        // 돌아서고, 머리 위에 매달리고, 다시 앞으로 쥔다. 손은 어느 틱에도 멀리 건너뛰지 않는다.
        for (face, d) in [
            (-1., vec2(-60., 160.)),
            (-1., vec2(10., -160.)),
            (-1., vec2(-60., 160.)),
        ] {
            s.hero.face = face;
            hang(&mut s, d);
            for _ in 0..KEEP + 4 {
                feet.step(&s);
                let now = hand(&s, &feet, 0.);
                assert!((now - was).length() < 26., "{was} {now}");
                was = now;
            }
        }
        // 공중제비로 베는 동안에도 줄은 몸 앞의 빈손에 있다.
        for age in 0..17 {
            s.hero.swing = Some(age);
            feet.step(&s);
            assert!(!hangs(&s, &feet) && crosses(&s, &feet));
            let now = hand(&s, &feet, 0.);
            assert!((now - was).length() < 20. && now.y < -28., "{was} {now}");
            was = now;
        }
        // 베고 나서 매달렸다가 줄을 쥔 채 땅에 내려선다. 땅에서 베고 난 손도 앞으로 돌아온다.
        s.hero.swing = None;
        for (ground, d, cut) in [
            (false, vec2(-10., -160.), None),
            (true, vec2(-160., -20.), None),
            (true, vec2(-160., -20.), Some(3)),
            (true, vec2(-160., -20.), None),
        ] {
            (s.hero.ground, s.hero.swing) = (ground, cut);
            hang(&mut s, d);
            for _ in 0..KEEP + 4 {
                feet.step(&s);
                let now = hand(&s, &feet, 0.);
                assert!((now - was).length() < 26., "{was} {now}");
                was = now;
            }
        }
    }
    #[test]
    fn a_body_pulled_to_a_wall_braces_against_it_and_keeps_its_head_out() {
        let room = format!("########\n{}########", "#......#\n".repeat(6));
        for face in [-1., 1.] {
            let mut s = Stage::with(&room.replacen("#......#", "#P.....#", 1));
            let wall = if face > 0. { 7. } else { 1. } * TILE;
            s.hero.at = vec2(wall - BODY.x * 0.5 - face * 22., 130.);
            s.hero.ground = false;
            s.hero.face = face;
            let core = s.hero.at + vec2(BODY.x * 0.5, BODY.y) + CORE;
            assert_eq!(gap(&s, face, &[50.]), 22.);
            let hook = |s: &mut Stage, rise: f32| {
                s.rope = Rope::Stuck {
                    at: vec2(wall, core.y - rise),
                    len: 24.,
                    foe: None,
                    crack: false,
                    age: 9,
                };
            };
            // 고리가 가슴 높이면 다가가 벽을 짚는다.
            hook(&mut s, 6.);
            let mut feet = Footing::default();
            // 모서리를 스치는 짧은 동안에는 짚지 않는다.
            for _ in 1..LEANS {
                feet.step(&s);
                assert_eq!(wall_cell(&feet), None);
            }
            while hold(&s, &feet) != Hold::Reach {
                feet.step(&s);
                assert!(feet.wall < LEANS + KEEP);
            }
            let lean = (0..40).fold(0., |now, _| sway(&s, &feet, now, 0.));
            assert!(lean * face < 0.02, "{lean}");
            assert_eq!(wall_cell(&feet), Some(204));
            for _ in 0..3 {
                feet.step(&s);
            }
            assert_eq!(wall_cell(&feet), Some(37));
            // 고리가 높으면 매달리되 벽 쪽으로 눕지 않는다.
            hook(&mut s, 60.);
            let mut feet = Footing::default();
            feet.step(&s);
            assert_eq!(hold(&s, &feet), Hold::Hang);
            let lean = (0..40).fold(1.1 * face, |now, _| sway(&s, &feet, now, 0.));
            assert!((0. ..0.25).contains(&(lean * face)), "{lean}");
        }
    }
    #[test]
    fn a_sword_held_in_front_is_known_before_the_run_takes_it_back() {
        // 달리는 칸과 검을 뒤로 넘기는 칸에서는 검이 뒤에 있다.
        assert!((8..=23).chain(113..=115).all(|c| !front(c)));
        // 검을 앞에 든 채 멈출 때는 앞에 든 칸만 지난다.
        let cells: Vec<_> = (31..=40).map(|n| halt(n).unwrap()).collect();
        assert!(cells.iter().all(|c| front(*c)));
        assert_eq!((cells[0], cells[9], halt(41)), (30, 186, None));
        // 내려앉지 않은 몸은 한 틱만 푹 숙였다 일어나지 않는다.
        assert!(halt(GENTLE).is_some_and(|c| c == 186 && front(c)));
        assert_eq!(halts_ahead(GENTLE, false), Some(34));
        // 막는 동안 검이 앞으로 왔으면, 뒤에서 흐르던 멈춤이 검을 등 뒤로 되돌리지 않는다.
        assert_eq!(
            (halts_ahead(4, true), halts_ahead(4, false)),
            (Some(34), None)
        );
    }
    #[test]
    fn a_body_close_to_the_floor_does_not_lie_down() {
        let lean = |drop: &str| {
            let mut s = Stage::with(&format!("#.P..#\n{drop}######"));
            s.hero.ground = false;
            let from = s.hero.at + vec2(BODY.x * 0.5, BODY.y) + CORE;
            s.rope = Rope::Stuck {
                at: from + vec2(-160., -30.),
                len: 160.,
                foe: None,
                crack: false,
                age: 9,
            };
            let feet = Footing::default();
            assert_eq!(hold(&s, &feet), Hold::Hang);
            (0..60).fold(0., |now, _| sway(&s, &feet, now, 0.)).abs()
        };
        assert!(lean("") < 0.3);
        assert!(lean(&"#....#\n".repeat(4)) > 0.9);
    }
    #[test]
    fn the_rope_leaves_the_fist_of_a_hanging_body() {
        let mut s = Stage::with("#.P..#\n#....#\n#....#\n#....#\n#....#\n######");
        s.hero.ground = false;
        let core = s.hero.at + vec2(BODY.x * 0.5, BODY.y) + CORE;
        let feet = Footing::default();
        for dx in [-160., 0., 160.] {
            let at = core + vec2(dx, -160.);
            let len = (at - core).length();
            s.rope = Rope::Stuck {
                at,
                len,
                foe: None,
                crack: false,
                age: 9,
            };
            assert_eq!(hold(&s, &feet), Hold::Hang);
            let lean = (0..60).fold(0., |now, _| sway(&s, &feet, now, 0.));
            // 몸과 팔과 줄이 한 줄로 선다.
            let arm = hand(&s, &feet, lean) - CORE;
            assert!(arm.angle_between(at - core).abs() < 0.12, "{dx} {arm}");
        }
        // 고리가 옆 아래에 있으면 팔을 앞으로 뻗는다.
        s.rope = Rope::Fly {
            tip: core,
            aim: crate::hook::Aim {
                at: core + vec2(200., 60.),
                mark: crate::hook::Mark::Empty,
                shot: Default::default(),
                time: 5.,
            },
            age: 0,
        };
        assert_eq!(hold(&s, &feet), Hold::Reach);
    }
    /// 줄을 쥔 채 베다 땅에 내려서면 줄은 머리 위의 손에서 허리로 몇 틱에 걸쳐 내려온다.
    /// 땅에서 이어 베는 몸은 줄이 위에 있어도 다시 매달리지 않는다.
    #[test]
    fn the_rope_comes_down_to_the_waist_over_a_few_ticks() {
        let mut s = Stage::with("#.P..#\n#....#\n#....#\n#....#\n#....#\n######");
        s.hero.ground = false;
        let core = s.hero.at + vec2(BODY.x * 0.5, BODY.y) + CORE;
        s.rope = Rope::Stuck {
            at: core + vec2(0., -160.),
            len: 160.,
            foe: None,
            crack: false,
            age: 9,
        };
        let mut feet = Footing::default();
        let mut step = |s: &Stage| {
            feet.step(s);
            feet.grasped(s, 0.);
            (hand(s, &feet, 0.), hangs(s, &feet))
        };
        for _ in 0..9 {
            step(&s);
        }
        let mut last = step(&s).0;
        s.hero.ground = true;
        for (age, chain) in [(0..12, 1), (0..12, 2)]
            .into_iter()
            .flat_map(|(a, c)| a.map(move |a| (a, c)))
        {
            (s.hero.swing, s.hero.chain) = (Some(age), chain);
            let (now, hung) = step(&s);
            assert!((now - last).length() < 20., "{chain} {age} {last} {now}");
            assert!(chain == 1 || !hung);
            last = now;
        }
        assert_eq!(last, CORE);
    }
    /// 가로, 올려, 돌려 베기. 닿는 틱에 첫 타와 셋째 타는 검이 앞에 있고, 둘째 타는 이미 앞을
    /// 지나 머리 위에 있어 빛이 세로로 선다. 그다음에 저마다 딴 데로 간다.
    #[test]
    fn three_air_cuts_part_ways_after_the_blow() {
        let tip = |cut: usize, age: usize| {
            let [.., x, y] = cel_map::CUTGRIP[FLURRY + BEATS * cut + age];
            vec2(x.into(), y.into())
        };
        let hip = -80.;
        let blow = |cut| tip(cut, T.windup.into());
        for v in [blow(0), blow(2)] {
            assert!(v.x > 90. && (v.y - hip).abs() < 45., "{v}");
        }
        assert!(blow(1).x > 60. && blow(1).y < hip - 120., "{}", blow(1));
        // 등 뒤로 감고, 머리 위로 올라가고, 발밑으로 내려간다.
        assert!(tip(0, 6).x < -30. && (tip(0, 6).y - hip).abs() < 30.);
        assert!(tip(1, 5).y < hip - 100.);
        assert!(tip(2, 5).y > hip + 50.);
        // 날리는 베기는 한 바퀴를 더 돈다.
        let turns = cel_map::HURL;
        assert!(turns[16] - turns[2] > 420, "{turns:?}");
    }
    /// 머리가 아래인 채 내려앉으면 바로 설 때까지 공중의 칸으로 돈다.
    #[test]
    fn a_somersault_finishes_its_turn_on_the_ground() {
        let mut s = Stage::with("######\n#....#\n#..P.#\n######");
        s.hero.swing_dir = Vec2::X;
        for (flurry, first) in [(0, 24), (3, FLURRY + 2 * BEATS)] {
            for age in 0..17 {
                (s.hero.flurry, s.hero.chain, s.hero.swing) = (flurry, 0, Some(age));
                s.hero.ground = true;
                let turned = (4..9).contains(&age);
                assert_eq!(s.hero.aloft(), turned, "{flurry} {age}");
                if turned {
                    assert!((first..first + 27).contains(&cut_cell(&s.hero, age)));
                }
                // 땅에서 시작한 세 타는 돌지 않는다.
                s.hero.chain = 3;
                assert!(!s.hero.aloft());
                s.hero.ground = false;
                assert!(s.hero.aloft());
            }
        }
    }
    #[test]
    fn the_hanging_cut_turns_on_the_same_tick_as_the_air_cut() {
        let cells: Vec<_> = (0..17).map(|age| hang_cell(2, Some(age), false)).collect();
        let air: Vec<_> = (0..9).map(|age| arc_cell(false, 0., age) + 123).collect();
        assert_eq!(cells[..9], air);
        // 바닥에 닿으면 다리만 선다. 검과 줄을 쥔 팔은 그대로다.
        for (age, cell) in cells.into_iter().enumerate() {
            let stood = hang_cell(2, Some(age as u8), true);
            assert_eq!(stood - STANDS - 1, cell - 147);
            let gap = (blade(stood) - blade(cell)).abs();
            assert!(gap < 0.03, "{age} {gap}");
        }
        for legs in 0..6 {
            assert_eq!(hang_cell(legs, None, false), 141 + usize::from(legs));
        }
    }
    #[test]
    fn hanging_reverses_through_every_pose_and_ignores_jitter() {
        let mut legs = SwingLegs::default();
        let mut trace = vec![legs.frame];
        for speed in [18., -18.] {
            for _ in 0..12 {
                legs.step(true, speed);
                trace.push(legs.frame);
            }
        }
        trace.dedup();
        assert_eq!(trace, [0, 1, 2, 3, 4, 5, 4, 3, 2, 1, 0]);
        for _ in 0..10 {
            legs.step(true, 0.);
        }
        for speed in [1.8, 1.7, 1.9, -2.0] {
            legs.step(true, speed);
            assert_eq!(legs.frame, 2);
        }
        legs.step(false, 20.);
        assert_eq!(painted_cell(96, legs.frame), 141);
    }
}
